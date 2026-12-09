# Troubleshooting

Start with the Overview page. When something needs fixing, a line at the bottom of the page says what it is, and **Go to Settings** opens the part of Settings where you fix it. Most problems on this page show up there first.

Each entry below says what you see, why it happens and what to do. If your problem isn't here, look in the [logs](#logs), and if that doesn't help, [open an issue](https://github.com/semicolonmystery/cider-offline/issues).

## Cider shows network errors or loads nothing

**What you see:** Cider can't load pages, shows connection or network errors, or stays empty, as soon as it goes through the proxy.

**Why:** In Active mode the proxy reads Cider's encrypted connections to Apple Music. Cider only allows that when your system trusts the app's local certificate (see [Why it's needed](installation.md#why-its-needed)). If the certificate isn't trusted, Cider refuses the connections.

**What to do:**

1. Open **Settings > Certificate**. If the **Certificate** row says "Cider will reject the proxy's HTTPS traffic until the certificate is trusted", click **Install** (or **Fix**).
2. Confirm the prompt your system shows.
3. Quit Cider completely and start it again, so it picks up the change.

The app switches itself to Active once the certificate is trusted. If it stays in **Passthrough** after it starts, that is the reason: the certificate isn't trusted yet.

On Linux there are two extra cases:

- The row says `certutil` was not found. `certutil` is the tool the app uses to add the certificate. Install the NSS tools package (`libnss3-tools` on Debian and Ubuntu, `nss-tools` on Fedora, `nss` on Arch), then click **Install** again.
- You installed Cider as a Flatpak or Snap after you trusted the certificate. That Cider has its own certificate list, which doesn't have the certificate yet. Click **Check again**, then **Install**.

To find out whether the proxy causes the problem at all, click the big switch on the Overview page to change to **Passthrough**. In Passthrough the proxy forwards everything without reading it. If Cider works then, the problem is the certificate (or the app's cache), not your connection.

## The proxy doesn't start

**What you see:** The bottom of the Overview page says "Could not start the proxy: …", and **Settings > Proxy** says "Proxy stopped".

**Why:** The proxy needs a port, a numbered "door" on your computer that Cider connects to (8000 by default). The most common message is "could not listen on 127.0.0.1:8000": another program already uses that port, and two programs can't share one.

**What to do:**

1. In **Settings > Proxy**, type another number into **Port** (for example 8080 or 8888) and click **Apply**.
2. Point Cider at the new port. On Windows, turn **Route Cider through this proxy** in **Settings > Cider** off and on again; that writes the new port into Cider's settings. On macOS and Linux, quit Cider and start it with the command **Settings > Cider** shows now, which has the new port in it.

## Requests seen stays at 0

**What you see:** You use Cider, but the **Requests seen** counter in **Settings > Proxy** doesn't go up.

**Why:** Cider isn't sending its traffic through the proxy, so the app never sees anything.

**What to do:**

- **Windows:** check that **Route Cider through this proxy** in **Settings > Cider** is on. Cider reads its proxy setting only when it starts, so if you edited `client-options.yml` yourself, quit Cider and start it again.
- **macOS and Linux:** the `--proxy-server` option works only for a Cider started with it. A Cider started from the Dock, the app menu or a launcher doesn't use the proxy. Quit Cider completely and start it with the command shown in **Settings > Cider**. See [Connecting Cider](connecting-cider.md#macos-and-linux).
- If you changed the port, Cider must use the new one too (see [The proxy doesn't start](#the-proxy-doesnt-start), step 2).

## Windows: Cider's settings file was not found

**What you see:** The **Route Cider through this proxy** row in **Settings > Cider** says "Cider's settings file was not found. Choose it to continue.", and the switch can't be turned on.

**Why:** The app changes Cider's proxy setting by editing Cider's settings file. It looks for it at `%APPDATA%\sh.cider.dotnet\client-options.yml`. If Cider has never been started, or keeps the file somewhere else, the app can't find it.

**What to do:**

1. If you have never opened Cider on this computer, start it once and close it, so it creates the file. Then come back to the window; the app checks again.
2. If the row still says the file was not found, click **Choose config file…** and pick Cider's `client-options.yml`. The app remembers the choice.

If the row says "Cider did not close in time" instead: to change the setting, the app has to close Cider first, and Cider didn't exit. Close Cider yourself (check the system tray too), then turn the switch on again.

## The library is empty or out of date

**What you see:** The Library page has no albums or playlists, or misses ones you added recently.

**Why:** To sync your library, the app needs your Apple Music session: the sign-in details Cider sends with its requests. The app picks them up from Cider's traffic while Cider uses the proxy. Until it has them, **Settings > Proxy** shows **Apple Music session** as "Not captured yet". A sync also doesn't run while you're offline, and a sync that fails part way through changes nothing, so the old library stays until a full sync works.

**What to do:**

1. Make sure you're online, the app is in **Active** mode, and Cider is connected (see [Requests seen stays at 0](#requests-seen-stays-at-0)).
2. In Cider, open your library or play a song. **Apple Music session** in **Settings > Proxy** changes to "Captured".
3. In the Library page's menu, choose **Refresh library**.

The library also syncs on its own when the app starts and every 30 minutes.

## Songs are greyed out offline

**What you see:** Offline, Cider shows some songs as unavailable and skips them.

**Why:** Offline, only songs saved on your computer can play: songs you downloaded, and songs linked to a local file. Everything else would have to stream from Apple Music, which can't be reached.

**What to do:** While you're online, open the Library page, turn on the **Only songs missing audio** filter to see the songs that have no audio on your computer, and download the ones you want. **Download all missing audio** in the Library menu downloads all of them.

## Downloads fail

**What you see:** Rows in the **Downloads** panel show an error instead of finishing.

Temporary problems, like Apple turning requests away for a moment or a dropped network connection, are retried on their own; the row shows when the next attempt is. For the other messages:

- **"Apple Music sign-in expired: play a song in Cider while online, then retry"**: Apple no longer accepts the Apple Music session the app picked up from Cider. Play any song in Cider while you're online, so the app gets a fresh session, then click **Retry failed** in the Downloads panel.
- **"Can't download yet"**: Apple's answer for this song doesn't include audio the app can save. Retrying won't help, so the app doesn't retry it on its own.
- **Many downloads fail at once:** Apple turns requests away when too many arrive together. Lower **Settings > Downloads > Simultaneous downloads** to 2 or 1, then click **Retry failed**.
- **"Downloads aren't set up yet"**: downloads need an internet connection the first time they are used. Once you're online the app tries again on its own, or click **Retry failed**.
- **"The device file in the data folder can't be used"**: you can put your own `device.wvd` file in the data folder (**Settings > Storage > Data folder**) for downloads to use. It's optional; downloads work without it. This message means the file there can't be used. Remove or replace it, then click **Retry failed**.

## A downloaded song streams from Apple while online

**What you see:** You downloaded a song, but while you're online Cider still streams it from Apple Music instead of playing your file.

**Why:** Many songs have two versions: a normal stereo mix, and a spatial mix (Dolby Atmos for headphones). When spatial audio is on in Cider, Cider asks for the spatial mix of songs that have one. If you downloaded only the stereo mix, the spatial mix isn't on your computer, so Cider streams it from Apple. Offline it plays your stereo download.

**What to do**, any one of these:

- Turn on **Settings > Downloads > Play the other downloaded mix**. Cider then plays the mix you have instead of streaming the other one.
- Download the spatial mix too: set **Settings > Downloads > Download format** to **Stereo + Spatial**, then use **Download missing songs** on the album or playlist, or **Re-download…** on the song.
- Turn spatial audio off in Cider.

See [Stereo and spatial mixes](using.md#stereo-and-spatial-mixes) for the details.

## Lyrics are missing

**What you see:** A song shows no lyrics, or lyrics show online but not offline.

**Why:** Offline, Cider only gets lyrics the app saved. The app saves Apple's lyrics when Cider loads them online, and fetches lyrics from other providers when you ask it to (and after each download, unless you turned that off). Some songs have no lyrics anywhere.

**What to do:**

1. While online, choose **Fetch lyrics** in the song's menu, or **Fetch all missing lyrics** in the Library menu.
2. If a provider keeps failing because it's asked too often (a "rate limit"), go to **Settings > Lyrics**, set **When a lookup fails** to **Wait and retry**, or open **More options** and raise **LRCLIB request spacing**.
3. If no provider has lyrics for the song, you can add your own with **Choose lyrics file…** (TTML or LRC). Lyrics you choose this way always win over every other source.

## Starting the app again does nothing

**What you see:** You start Cider Offline, but no window appears.

**Why:** Only one copy of the app runs at a time. Starting it again shows the window of the copy that's already running. That copy may be hidden in the system tray (the menu bar on macOS).

**What to do:** Look for the Cider Offline icon in the tray or menu bar, and click it or choose **Open window** in its menu. On macOS, opening the app again from Finder or Spotlight doesn't bring the window back; use **Open window** in the menu bar icon.

On Linux without a tray (GNOME without the "AppIndicator and KStatusNotifierItem Support" extension), the app shows a hint about it, and closing the window quits the app.

## macOS: the portable copy uses my normal folders

**What you see:** The bottom of the Overview page says macOS is running this copy from a temporary read-only location, so its portable "data" folder isn't used.

**Why:** macOS marks apps that come from a downloaded zip as "quarantined", and runs them from a hidden copy. From there the app can't see the `data` folder next to it, so it uses your normal user folders instead.

**What to do:** Quit the app, run this in Terminal on the unzipped folder, and open the app again:

```sh
xattr -dr com.apple.quarantine "/path/to/unzipped folder"
```

See [Portable build on macOS](installation.md#portable-build-on-macos).

## Going back to an older version

**What you see:** After going back to an older version, the app doesn't work with your library.

**Why:** 0.1.1 upgrades the library database the first time it starts. 0.1.0 doesn't understand the upgraded database and doesn't work with it. From 0.1.1 on, an app that finds a database from a newer version refuses to open it, changes nothing, and logs "the database has schema version …, but this version of the app supports up to …; update the app".

**What to do:** Install 0.1.1 or newer again. Your library is still there.

## My settings were reset

**What you see:** The app starts with default settings, even though you changed them.

**Why:** If `config.toml` has a mistake in it (for example after you edited it by hand), the app can't read it. It starts with the defaults and logs `invalid config; using defaults` together with the reason. It doesn't touch the broken file at startup, but the next change you make on the Settings page saves the defaults over it.

**What to do:** Quit the app, then fix `config.toml` (the [log](#logs) says what is wrong) or delete it to start fresh. See [Configuration](configuration.md) for where the file is.

## Checking offline behaviour

To see what works offline without disconnecting from the internet:

1. Quit the app.
2. In `config.toml`, set `force_offline = true` under `[connectivity]`.
3. Start the app again. It now answers Cider as if Apple Music were unreachable.

Set it back to `false` when you're done.

## Logs

The app writes what it does to a log file, one per day, and keeps the last seven. They are in the `logs` folder of its cache folder:

- Windows: `%LOCALAPPDATA%\cider-offline\CiderOffline\cache\logs`
- macOS: `~/Library/Caches/sh.cider-offline.CiderOffline/logs`
- Linux: `~/.cache/cideroffline/logs`
- Portable: `data/cache/logs` next to the program

The default level is `info` (with the proxy library's own messages at `warn`). For more detail, set `RUST_LOG` before starting the app, for example `RUST_LOG=info,cider_offline_core=debug`. The targets are `cider_offline` (the app), `cider_offline_core` (proxy, library, lyrics, downloads queue), `cider_offline_trust` (certificate) and `cider_offline_download` (the downloader).

The app never logs token values, but logs can contain song titles, URLs and file paths. When you share logs in a bug report, paste only the relevant lines and remove anything that looks like a token, a cookie or an `Authorization` header. If the problem is in what Cider receives, a capture (**Settings > Storage > Capture Apple traffic to disk**) helps too; check it the same way before sharing.

Bugs go to the [issue tracker](https://github.com/semicolonmystery/cider-offline/issues). Report security problems privately through the repository's **Security** tab instead.
