<div align="center">

<img src="docs/icon.png" width="120" alt="spotfy icon">

# spotfy

**The Spotify Web Player, with the feel of the official app.**

Unofficial Android and Mac apps powered by a native UI and the Web Player's playback engine

[![Release](https://img.shields.io/github/v/release/ninjin0802/spotfy?label=release&color=1ed760)](https://github.com/ninjin0802/spotfy/releases/latest)
[![CI](https://github.com/ninjin0802/spotfy/actions/workflows/ci.yml/badge.svg)](https://github.com/ninjin0802/spotfy/actions/workflows/ci.yml)
![Android](https://img.shields.io/badge/Android-8.0%2B-3ddc84?logo=android&logoColor=white)
![macOS](https://img.shields.io/badge/macOS-Apple%20silicon-000000?logo=apple&logoColor=white)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue)](LICENSE)

### [⬇ Download the latest version](https://github.com/ninjin0802/spotfy/releases/latest) ・ [📖 User guide](docs/manual.en.md)

[日本語](README.md) ・ **English**

</div>

> [!IMPORTANT]
> This is an **unofficial** personal project. It is not affiliated with, endorsed by, or sponsored by Spotify AB.
> "Spotify" and its logo are trademarks of Spotify AB. Use at your own risk.

<br>

## ✨ Highlights

<table>
<tr>
<td width="50%" valign="top">

### 📱 Native on your phone and your Mac
The screens are not web pages: Jetpack Compose draws them on Android, Rust (gpui) on the Mac.
Home, Search, Library and the player look and behave the way they should on each device.

</td>
<td width="50%" valign="top">

### ⏩ Ads end in 2–3 seconds
During an ad the app mutes it and plays it to the end at 16× speed.
A 30-second ad is over almost instantly (toggle in Settings).

</td>
</tr>
<tr>
<td width="50%" valign="top">

### 🪶 Light on the Mac
About 260 MB of memory with Home open. The official app measured about 820 MB on the same Mac.<br><sub>Measured in December 2026 on macOS 27. Varies with use</sub>

</td>
<td width="50%" valign="top">

### 🎨 Pick your look
Classic, in the style of Spotify, or Glass, in the style of Apple Music.
Plus 9 accent colors and AMOLED black.

</td>
</tr>
<tr>
<td width="50%" valign="top">

### 🔐 Privacy by design
You sign in on Spotify's own login page. The app talks to Spotify directly, with no relay server,
and never saves tracks to your device.

</td>
<td width="50%" valign="top">

### 🛟 Knows when it breaks
If a Spotify update breaks a feature, Settings on Android tells you which one.
The debug log is always close at hand.

</td>
</tr>
</table>

<br>

## 📦 Install

| | What you need | File to download |
|:--|:--|:--|
| 📱 **[Android](#android)** | Android 8.0 or later | `spotfy-<version>.apk` |
| 💻 **[Mac](#mac)** | Apple silicon (M1 or later), macOS 13 or later | `spotfy-mac-<version>.zip` |

The latest Android version is on [**Releases**](https://github.com/ninjin0802/spotfy/releases/latest); for Mac, take the newest one in the [**release list**](https://github.com/ninjin0802/spotfy/releases). A free Spotify account is enough.

### Android

1. Download `spotfy-<version>.apk`
2. Open it on your device to install (the first time you need to allow "unknown apps")
3. Open the app and sign in with your Spotify account

From then on, the app tells you about new versions and updates with one tap.

### Mac

1. Download the newest `spotfy-mac-<version>.zip` from the [release list](https://github.com/ninjin0802/spotfy/releases) (some releases are Mac-only and don't carry the "Latest" label) and double-click it
2. Move `spotfy.app` to your Applications folder
3. Open `spotfy.app`. macOS stops it because it can't verify the developer; click **Done**
4. Go to **System Settings → Privacy & Security**, scroll down to the message about "spotfy", and click **Open Anyway**
5. Sign in with your Spotify account in the window that opens

Steps 3 and 4 are needed only once. To update, replace `spotfy.app` with the new one (your sign-in and settings are kept).

> [!NOTE]
> macOS stops the app in step 3 because it is not notarized by Apple, which requires a paid developer account. If you'd rather not allow it, [build it yourself](#-development).
>
> It has only been tested on macOS 27. The Mac app does not announce new versions, so check Releases.

<details>
<summary><b>Keyboard shortcuts</b></summary>

<br>

| | Keys | Action |
|:--|:--|:--|
| Playback | `Space` | Play / pause |
| | `⌘→` / `⌘←` | Next / previous track |
| | `⇧→` / `⇧←` | Seek 5 seconds forward / back |
| | `⌘↑` / `⌘↓` | Volume up / down |
| | `⌘S` · `⌘R` · `⌥⇧B` | Shuffle · repeat · like |
| Navigation | `⌘F` or `⌘K` | Search |
| | `⌘1` · `⌘2` · `⌘3` · `⌘4` | Home · Search · Library · Browse (Glass only) |
| | `⌘[` or `Esc` | Back |
| | `⌘N` · `⌘,` | New playlist or folder · Settings |
| Window | `⌘W` · `⌘M` · `⌃⌘F` | Close (music keeps playing) · minimize · full screen |

</details>

<details>
<summary><b>Troubleshooting</b></summary>

<br>

| | Symptom | What to do |
|:--|:--|:--|
| 📱 | "Can't connect to Spotify" | Check your connection. The app reloads automatically once you're back online |
| 📱 | "This app needs a newer Android System WebView" | Update Android System WebView from the Play Store |
| 📱 | "⚠ Some features aren't working" in Settings | Probably caused by a Spotify update. Tap it to share a debug log |
| 💻 | No "Open Anyway" button | It appears only for about an hour after macOS stops the app. Open `spotfy.app` again, then look |
| 📱💻 | Anything else | Tell us in [Issues](https://github.com/ninjin0802/spotfy/issues) with the debug log from Settings |

</details>

<br>

## 🎵 Features

See the [user guide](docs/manual.en.md) for how to use the app and what each setting does (written for Android).

| | |
|:--|:--|
| 🏠 **Home** | All / Music / Podcasts (with Following), shortcuts, shelves, new releases |
| 🔎 **Search** | Genre tiles, recent searches, live results with type filters |
| 📚 **Library** | Filters, sorting, list / grid, pins, search in library, create playlists and folders |
| 🎧 **Player** | Mini and full-screen players tinted by the artwork, lyrics, About the artist, Next up |
| 📋 **Queue** | Drag to reorder, remove, shuffle / repeat, sleep timer |
| 🔀 **Playback** | Gapless playback, crossfade (1–12 s), background playback |
| ⏩ **Ad handling** | Disables the Web Player's ad managers, then mutes ads and plays them at 16× (an ad between songs plays silently while the next song keeps going) |
| 📡 **Cast** | Spotify Connect to PCs, speakers and TVs |
| 🧭 **Menu** | Recents (grouped by day), What's new (releases and episodes from what you follow) |
| 👥 **Social** | Edit your profile, followers / following, follow other users |
| 🌐 **Language** | English or Japanese, following your device or fixed in Settings |
| 🎚 **Audio quality** | Up to AAC 128 kbps on the free plan |
| 📱 **Android only** | In-app updates, separate audio quality for Wi-Fi and mobile data, switching between phone speaker and Bluetooth |
| 💻 **Mac only** | Media keys and Control Center, volume bar, playback that continues after you close the window |

> [!NOTE]
> Premium / official-app-only features such as lossless audio, Jam and downloads are not available.

<br>

## 🧩 How it works

The app draws its own screens, while data and playback are handled by [open.spotify.com](https://open.spotify.com) (the Spotify Web Player) running in the background.
It calls the same endpoints the Web Player itself uses (GraphQL, etc.), so it runs lighter than v1, which restyled the web page.

```mermaid
flowchart LR
    subgraph App["📱 Android app"]
        UI["Compose UI<br/>NativeApp · Screens · Sheets"]
        Bridge["Bridge.kt"]
        Media["Notification & background playback<br/>MediaControls · PlaybackService"]
        subgraph WV["WebView (never shown)"]
            JS["bridge.js<br/>GraphQL · PlayerAPI · ad handling"]
            Poly["polyfill.js<br/>re-sends Connect requests"]
            WP["Spotify Web Player<br/>playback (incl. DRM)"]
        end
    end
    Spotify[("☁️ Spotify")]

    UI <--> Bridge
    Bridge <-->|"WebMessageListener<br/>open.spotify.com only"| JS
    JS <--> WP
    Poly --> Spotify
    WP <--> Spotify
    UI --> Media
```

- The Mac app works the same way: a hidden WKWebView runs the Web Player, using the same `bridge.js` and `polyfill.js` as Android
- Android WebView adds an `X-Requested-With` header to every request, which stops Spotify Connect playback commands from being delivered. The app re-sends only those playback requests itself
- Search and history call the Web Player's own GraphQL loader and render the results natively (the same idea as [Myspoti](https://github.com/kota-zo/myspoti); no code is copied)

<br>

## 🛠 Development

```bash
./gradlew assembleDebug      # debug build
./gradlew assembleRelease    # release build (needs a signing key)
scripts/smoke-test.sh        # check startup flows on an emulator

(cd mac && cargo run --release)   # run the Mac app (needs Rust)
(cd mac && cargo test)            # Mac tests
scripts/mac-app.sh                # package spotfy.app (zip in build/)
```

| Item | Version |
|:--|:--|
| minSdk / targetSdk | 26 / 36 |
| Android Gradle Plugin | 9.4.1 |
| Kotlin | 2.4.21 |
| Dependencies | `androidx.webkit`, Jetpack Compose, Coil, Palette |

<details>
<summary><b>Signing key</b></summary>

<br>

The release signing key is read from `~/.config/spotfy/keystore.properties` (outside the repository).

```properties
storeFile=/path/to/release.jks
storePassword=...
keyAlias=...
keyPassword=...
```

</details>

<details>
<summary><b>Releasing</b></summary>

<br>

The version lives only in the `VERSION` file at the repository root (`major.minor.patch`).
`versionName` is that value and `versionCode` is derived from it (`2.1.0` → `20100`), so there is nothing to edit by hand.

1. Bump `VERSION` (patch for fixes, minor for features)
2. Add a `## <version>` section at the top of [`CHANGELOG.md`](CHANGELOG.md), split under ✨ / 🐛 / 🔧 headings (the format is at the top of CHANGELOG.md)
3. Open a PR from your branch and merge it into main once CI passes
4. Run `scripts/release.sh` on the latest main
   - Builds a signed APK, pushes a `v<version>` tag and publishes the APK with that changelog section to GitHub Releases (adding a download link and a compare link to the previous version)
   - To ship the Mac app too, run `MAC=1 scripts/release.sh` on an Apple silicon Mac (also uploads `spotfy-mac-<version>.zip`)
   - Stops if the tag already exists, there are uncommitted changes, HEAD is not the latest main, or the changelog section is missing or has no `###` headings
   - Runs `scripts/smoke-test.sh` before tagging and stops on failure (`SKIP_SMOKE=1` only when in a hurry)

</details>

<details>
<summary><b>CI and smoke tests</b></summary>

<br>

GitHub Actions ([`.github/workflows/ci.yml`](.github/workflows/ci.yml)) runs on every PR and every push to main. Changes reach main only through PRs that pass CI.

- Syntax checks for `bridge.js`, `polyfill.js` and the scripts
- Ad-handling tests (`scripts/ad-test.mjs`: plays ads through a fake Web Player and checks muting, 16× speed, the failsafe and the logs)
- Song-join tests (`scripts/seam-test.mjs`: a fake Web Player mimics the real media elements' quirks — lagging when sound starts, uneven seek times, the playing element stalling when DRM work piles up — and checks that crossfade and gapless joins never cut out, rewind or switch abruptly. It also covers the volume after a join, short songs, ads between songs, and pausing or seeking mid-join)
- A build with the release configuration (signed with the debug key, since CI has no signing key)
- Smoke tests on emulators (Android 15 and Android 8)
- Tests and a release build of the Mac app

What `scripts/smoke-test.sh` checks:

- First launch shows the login page
- Without a connection, "Spotify に接続できません" appears, and the login page comes back once online
- On a device without a usable WebView (the plain Android 8 image), the app shows the update notice instead of crashing

Locally, choose AVDs with `SMOKE_AVD` (default `keyboard-test`) and `SMOKE_AVD_OLD` (default `keyboard-test-api26`).
To use an emulator that is already running, set `SMOKE_SERIAL` and `SMOKE_CASES` (`modern` / `old`).

</details>

<details>
<summary><b>When a Spotify update breaks something</b></summary>

<br>

The app relies on internals of the Web Player, so a Spotify update can break some features.

- Shortly after launch the app checks that the internals it uses are present. If any are missing, "⚠ 一部の機能が使えません" appears at the top of Settings
- The health check result (`bridge.health`), failed calls (`bridge.error`, `bridge.timeout`), ad handling and page load errors are recorded in the debug log
- Ask users to send it via Settings → "デバッグログを共有", or pull it over adb:

```bash
adb shell am start -n com.ninjin.spotifyweb/.MainActivity --ez dumpDebugLog true
adb logcat -s spotfy-debug
```

</details>

<br>

## 📄 License

[MIT](LICENSE) · See [CHANGELOG.md](CHANGELOG.md) for release notes

## ⚠️ Disclaimer

This software is provided as is, without warranty of any kind. It may stop working without notice if Spotify changes its service.
Handling ads this way may violate Spotify's Terms of Use and may affect your account. Please use it in accordance with those terms.
