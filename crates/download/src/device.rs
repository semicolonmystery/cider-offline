//! Finds the device file the downloader needs, the first time a download
//! runs.
//!
//! Lookup order:
//! 1. a user-supplied `device.wvd` in the data folder;
//! 2. a copy fetched earlier and cached in the data folder;
//! 3. a fresh copy from [`DEVICE_SOURCE_URL`], validated and then cached.
//!
//! Log lines here stay neutral and never include file contents.

use std::future::Future;
use std::io::{ErrorKind, Write as _};
use std::path::{Path, PathBuf};

use base64::prelude::*;
use cider_offline_core::AppPaths;

use crate::cdm::Cdm;
use crate::error::DrmError;

/// Where the device is fetched from when neither the user's file nor a cached
/// copy is available: a Python module that embeds it as a base64 string.
pub const DEVICE_SOURCE_URL: &str =
    "https://raw.githubusercontent.com/glomatico/gamdl/refs/heads/4.0/src/gamdl/drm/default_wvd.py";

/// Name of the variable holding the base64 blob in [`DEVICE_SOURCE_URL`].
const SOURCE_VARIABLE: &str = "WVD";

/// Largest source file accepted from [`DEVICE_SOURCE_URL`] (the real one is
/// about 4 KiB).
const MAX_SOURCE_LEN: usize = 256 * 1024;

/// The two files in the data folder the lookup reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceFiles {
    /// Optional user-supplied file; always wins when present.
    pub user: PathBuf,
    /// Copy fetched earlier from [`DEVICE_SOURCE_URL`].
    pub cache: PathBuf,
}

impl DeviceFiles {
    /// The files for this run's data folder (portable or installed).
    pub fn from_paths(paths: &AppPaths) -> Self {
        Self {
            user: paths.device_override_file(),
            cache: paths.device_cache_file(),
        }
    }
}

/// Fetches the source text that embeds the device. A trait so tests can
/// replace the network.
pub(crate) trait SourceFetch: Sync {
    /// Returns the text of [`DEVICE_SOURCE_URL`].
    fn fetch(&self) -> impl Future<Output = Result<String, DrmError>> + Send;
}

/// [`SourceFetch`] over HTTP.
pub(crate) struct HttpFetch<'a> {
    pub(crate) client: &'a reqwest::Client,
}

impl SourceFetch for HttpFetch<'_> {
    async fn fetch(&self) -> Result<String, DrmError> {
        let response = self
            .client
            .get(DEVICE_SOURCE_URL)
            .timeout(std::time::Duration::from_secs(30))
            .send()
            .await
            // Keep the URL out of the error text: it ends up in logs.
            .map_err(reqwest::Error::without_url)?;
        let status = response.status();
        if !status.is_success() {
            return Err(DrmError::DeviceSource(format!("HTTP {}", status.as_u16())));
        }
        let body = response
            .bytes()
            .await
            .map_err(reqwest::Error::without_url)?;
        if body.len() > MAX_SOURCE_LEN {
            return Err(DrmError::DeviceSource(format!(
                "unexpectedly large response ({} bytes)",
                body.len()
            )));
        }
        String::from_utf8(body.to_vec())
            .map_err(|_| DrmError::DeviceSource("response is not text".into()))
    }
}

/// Finds the device: user file, then cache, then `fetcher` (whose result is
/// validated and cached).
///
/// # Errors
///
/// [`DrmError::UserDeviceInvalid`] when the user's file exists but can't be
/// used, [`DrmError::DeviceNotReady`] when nothing usable is on disk and the
/// fetch failed (the caller retries later).
pub(crate) async fn load<F: SourceFetch>(
    files: &DeviceFiles,
    fetcher: &F,
) -> Result<Cdm, DrmError> {
    match tokio::fs::read(&files.user).await {
        Ok(bytes) => {
            return Cdm::from_wvd(&bytes).map_or_else(
                |error| {
                    tracing::warn!(%error, "the device file in the data folder can't be used");
                    Err(DrmError::UserDeviceInvalid)
                },
                |cdm| {
                    tracing::info!("downloads use the device file from the data folder");
                    Ok(cdm)
                },
            );
        }
        Err(error) if error.kind() == ErrorKind::NotFound => {}
        Err(error) => {
            tracing::warn!(%error, "could not read the device file in the data folder; ignoring it");
        }
    }

    match tokio::fs::read(&files.cache).await {
        Ok(bytes) => match Cdm::from_wvd(&bytes) {
            Ok(cdm) => {
                tracing::debug!("download setup loaded from the data folder");
                return Ok(cdm);
            }
            Err(error) => {
                tracing::warn!(%error, "saved download setup is damaged; fetching it again");
            }
        },
        Err(error) if error.kind() == ErrorKind::NotFound => {}
        Err(error) => tracing::warn!(%error, "could not read the saved download setup"),
    }

    let bytes = match fetch_device(fetcher).await {
        Ok(bytes) => bytes,
        Err(error) => {
            tracing::warn!(%error, "could not set up downloads; will try again later");
            return Err(DrmError::DeviceNotReady);
        }
    };
    let cdm = match Cdm::from_wvd(&bytes) {
        Ok(cdm) => cdm,
        Err(error) => {
            tracing::warn!(%error, "fetched download setup is not usable; will try again later");
            return Err(DrmError::DeviceNotReady);
        }
    };
    match save_atomically(files.cache.clone(), bytes).await {
        Ok(()) => tracing::info!("download setup fetched and saved in the data folder"),
        // Still usable for this session; the next start fetches again.
        Err(error) => tracing::warn!(%error, "could not save the download setup"),
    }
    Ok(cdm)
}

async fn fetch_device<F: SourceFetch>(fetcher: &F) -> Result<Vec<u8>, DrmError> {
    let source = fetcher.fetch().await?;
    extract(&source)
}

/// Pulls the base64 blob assigned to [`SOURCE_VARIABLE`] out of the Python
/// source and decodes it. Accepts single, double and triple quotes.
pub(crate) fn extract(source: &str) -> Result<Vec<u8>, DrmError> {
    const BLANK: [char; 2] = [' ', '\t'];
    // Everything after `WVD =` on a line that starts with the name; a
    // triple-quoted literal may run over the following lines.
    let tail = source
        .match_indices(SOURCE_VARIABLE)
        .filter(|&(at, _)| {
            source[..at]
                .rsplit('\n')
                .next()
                .is_some_and(|indent| indent.chars().all(|c| BLANK.contains(&c)))
        })
        .find_map(|(at, name)| {
            let rest = source[at + name.len()..].trim_start_matches(BLANK);
            Some(rest.strip_prefix('=')?.trim_start_matches(BLANK))
        })
        .ok_or_else(|| DrmError::DeviceSource("no assignment found".into()))?;
    let quote = ["\"\"\"", "'''", "\"", "'"]
        .into_iter()
        .find(|q| tail.starts_with(q))
        .ok_or_else(|| DrmError::DeviceSource("value is not a string literal".into()))?;
    let body = &tail[quote.len()..];
    let end = body
        .find(quote)
        .ok_or_else(|| DrmError::DeviceSource("unterminated string literal".into()))?;
    let encoded: String = body[..end]
        .chars()
        .filter(|c| !c.is_ascii_whitespace())
        .collect();
    BASE64_STANDARD
        .decode(encoded)
        .map_err(|_| DrmError::DeviceSource("value is not valid base64".into()))
}

/// Writes `bytes` to `path` through a temporary file in the same folder, so a
/// crash never leaves a half-written file behind.
async fn save_atomically(path: PathBuf, bytes: Vec<u8>) -> std::io::Result<()> {
    tokio::task::spawn_blocking(move || {
        let dir = path.parent().unwrap_or(Path::new("."));
        std::fs::create_dir_all(dir)?;
        let mut file = tempfile::NamedTempFile::new_in(dir)?;
        file.write_all(&bytes)?;
        file.as_file().sync_all()?;
        file.persist(&path).map_err(|e| e.error)?;
        Ok(())
    })
    .await
    .map_err(std::io::Error::other)?
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::*;
    use crate::cdm::tests::test_device;

    /// [`SourceFetch`] that never touches the network.
    struct FakeFetch {
        source: Option<String>,
        calls: AtomicUsize,
    }

    impl FakeFetch {
        fn serving(source: String) -> Self {
            Self {
                source: Some(source),
                calls: AtomicUsize::new(0),
            }
        }

        fn failing() -> Self {
            Self {
                source: None,
                calls: AtomicUsize::new(0),
            }
        }

        fn calls(&self) -> usize {
            self.calls.load(Ordering::SeqCst)
        }
    }

    impl SourceFetch for FakeFetch {
        fn fetch(&self) -> impl Future<Output = Result<String, DrmError>> + Send {
            self.calls.fetch_add(1, Ordering::SeqCst);
            std::future::ready(
                self.source
                    .clone()
                    .ok_or_else(|| DrmError::DeviceSource("offline".into())),
            )
        }
    }

    /// A source shaped like the real one: a comment, then the base64 blob in
    /// a triple-quoted string wrapped over several lines.
    fn python_source(bytes: &[u8]) -> String {
        let encoded = BASE64_STANDARD.encode(bytes);
        let wrapped: Vec<&str> = encoded
            .as_bytes()
            .chunks(76)
            .map(|chunk| std::str::from_utf8(chunk).unwrap())
            .collect();
        format!(
            "# A comment\n\nWVD = \"\"\"\n{}\n\"\"\"\n",
            wrapped.join("\n")
        )
    }

    fn files_in(dir: &tempfile::TempDir) -> DeviceFiles {
        DeviceFiles {
            user: dir.path().join("device.wvd"),
            cache: dir.path().join("device-cache.bin"),
        }
    }

    #[test]
    fn extract_should_decode_a_multiline_triple_quoted_blob() {
        let bytes = b"some device bytes, long enough to wrap over several base64 lines!!".repeat(3);
        assert_eq!(extract(&python_source(&bytes)).unwrap(), bytes);
    }

    #[test]
    fn extract_should_decode_a_single_line_string() {
        let source = "WVD = 'aGVsbG8='\n";
        assert_eq!(extract(source).unwrap(), b"hello");
    }

    #[test]
    fn extract_should_skip_names_that_only_end_with_the_variable() {
        let source = "DEFAULT_WVD = \"Ym9ndXM=\"\nWVD = \"aGVsbG8=\"\n";
        assert_eq!(extract(source).unwrap(), b"hello");
    }

    #[test]
    fn extract_should_fail_without_the_assignment() {
        assert!(matches!(
            extract("OTHER = \"aGVsbG8=\"\n"),
            Err(DrmError::DeviceSource(_))
        ));
    }

    #[test]
    fn extract_should_fail_on_invalid_base64() {
        assert!(matches!(
            extract("WVD = \"not base64!\"\n"),
            Err(DrmError::DeviceSource(_))
        ));
    }

    #[test]
    fn extract_should_fail_on_an_unterminated_string() {
        assert!(matches!(
            extract("WVD = \"\"\"aGVsbG8=\n"),
            Err(DrmError::DeviceSource(_))
        ));
    }

    #[tokio::test]
    async fn load_should_prefer_the_user_file_over_cache_and_fetch() {
        let dir = tempfile::tempdir().unwrap();
        let files = files_in(&dir);
        std::fs::write(&files.user, test_device()).unwrap();
        std::fs::write(&files.cache, b"damaged").unwrap();
        let fetch = FakeFetch::failing();

        assert!(load(&files, &fetch).await.is_ok());
        assert_eq!(fetch.calls(), 0);
    }

    #[tokio::test]
    async fn load_should_reject_an_unusable_user_file_without_fetching() {
        let dir = tempfile::tempdir().unwrap();
        let files = files_in(&dir);
        std::fs::write(&files.user, b"not a device").unwrap();
        let fetch = FakeFetch::serving(python_source(test_device()));

        assert!(matches!(
            load(&files, &fetch).await,
            Err(DrmError::UserDeviceInvalid)
        ));
        assert_eq!(fetch.calls(), 0);
    }

    #[tokio::test]
    async fn load_should_use_the_cache_without_fetching() {
        let dir = tempfile::tempdir().unwrap();
        let files = files_in(&dir);
        std::fs::write(&files.cache, test_device()).unwrap();
        let fetch = FakeFetch::failing();

        assert!(load(&files, &fetch).await.is_ok());
        assert_eq!(fetch.calls(), 0);
    }

    #[tokio::test]
    async fn load_should_fetch_and_cache_when_nothing_is_on_disk() {
        let dir = tempfile::tempdir().unwrap();
        let files = files_in(&dir);
        let fetch = FakeFetch::serving(python_source(test_device()));

        assert!(load(&files, &fetch).await.is_ok());
        assert_eq!(fetch.calls(), 1);
        assert_eq!(std::fs::read(&files.cache).unwrap(), test_device());
    }

    #[tokio::test]
    async fn load_should_fetch_again_when_the_cache_is_damaged() {
        let dir = tempfile::tempdir().unwrap();
        let files = files_in(&dir);
        std::fs::write(&files.cache, b"damaged").unwrap();
        let fetch = FakeFetch::serving(python_source(test_device()));

        assert!(load(&files, &fetch).await.is_ok());
        assert_eq!(std::fs::read(&files.cache).unwrap(), test_device());
    }

    #[tokio::test]
    async fn load_should_report_not_ready_when_the_fetch_fails() {
        let dir = tempfile::tempdir().unwrap();
        let files = files_in(&dir);

        assert!(matches!(
            load(&files, &FakeFetch::failing()).await,
            Err(DrmError::DeviceNotReady)
        ));
        assert!(!files.cache.exists());
    }

    #[tokio::test]
    async fn load_should_not_cache_a_fetched_blob_that_is_not_a_device() {
        let dir = tempfile::tempdir().unwrap();
        let files = files_in(&dir);
        let fetch = FakeFetch::serving(python_source(b"not a device"));

        assert!(matches!(
            load(&files, &fetch).await,
            Err(DrmError::DeviceNotReady)
        ));
        assert!(!files.cache.exists());
    }

    /// Fetches the real source once and checks it yields a usable device.
    /// Needs the network, so it only runs on request:
    /// `cargo test -p cider-offline-download -- --ignored real_source`.
    #[tokio::test]
    #[ignore = "fetches from the network"]
    async fn real_source_should_yield_a_usable_device() {
        let client = reqwest::Client::new();
        let source = HttpFetch { client: &client }.fetch().await.unwrap();
        let device = extract(&source).unwrap();
        crate::cdm::tests::assert_private_key_matches_certificate(&device);
    }
}
