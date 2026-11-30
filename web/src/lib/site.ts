// Site constants: the single source for metadata, the OG image and the sitemap.
// docs/theme/head.hbs repeats SITE_URL and SITE_DESCRIPTION for the book; keep them in sync.

export const SITE_URL = "https://cider-offline.podik.cz";
export const SITE_NAME = "Cider Offline";
export const SITE_TAGLINE = "Use Cider (Apple Music client) offline";
export const SITE_TITLE = `${SITE_NAME}: ${SITE_TAGLINE}`;
export const SITE_DESCRIPTION =
  "A local proxy that keeps a copy of your Apple Music library, saves songs and lyrics for offline playback, and plays them in Cider when you're offline.";
export const SITE_HOST = new URL(SITE_URL).host;
export const AUTHOR_NAME = "Lukáš Poddaný";
export const REPO_URL = "https://github.com/semicolonmystery/cider-offline";
export const SPONSOR_URL = "https://github.com/sponsors/semicolonmystery";
/** Every system's installers and portable builds are on the latest release. */
export const RELEASES_URL = `${REPO_URL}/releases/latest`;
/** The systems the app ships for. */
export const OPERATING_SYSTEMS = ["Windows", "macOS", "Linux"] as const;
/** The one-line promise under the name on the landing page. */
export const SITE_PROMISE = "Keeps Cider playing your Apple Music library when you're offline.";

/** The Open Graph / Twitter image, rendered by `app/og.png/route.tsx`. */
export const OG_IMAGE = {
  url: "/og.png",
  width: 1200,
  height: 630,
  type: "image/png",
  alt: SITE_TITLE,
} as const;

/** The mdBook, built into `out/docs` by the Pages workflow. */
export const DOCS_PATH = "/docs/";
export const DOCS_URL = `${SITE_URL}${DOCS_PATH}`;
