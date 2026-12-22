<div align="center">

<img src="docs/readme/icon.svg" width="96" alt="">

# spotfy

**Spotify, light and smooth.**

An unofficial Spotify player for Android and Mac. Works with a free account.

<a href="https://github.com/ninjin0802/spotfy/releases/download/v2.9.2/spotfy-2.9.2.apk"><img src="docs/readme/download-android.svg" width="260" alt="Download for Android"></a>&nbsp;&nbsp;<a href="https://github.com/ninjin0802/spotfy/releases/download/v2.9.2/spotfy-mac-2.9.2.zip"><img src="docs/readme/download-mac.svg" width="260" alt="Download for Mac"></a>

[User guide](docs/manual.en.md) · [Changelog (Japanese)](CHANGELOG.md) · [All releases](https://github.com/ninjin0802/spotfy/releases)

[日本語](README.md) · **English**

<br>

<img src="docs/readme/hero.svg" width="100%" alt="Illustration of the Mac and Android apps">

</div>

<br>

### Built in Rust for the Mac, with a third of the memory

The Mac app is a native app written in **Rust**. Instead of bundling all of Chromium like the official app, it plays through the WebKit that ships with macOS.
On the same Mac it uses **about 270 MB, against about 820 MB for the official app: roughly 67% less**.<sup>1</sup>

<img src="docs/readme/memory.en.svg" width="100%" alt="Memory use on the Mac: about 270 MB for spotfy, about 820 MB for the official app">

### Ads without the wait
Ads are muted and played to the end at 16× speed, so a 30-second ad takes about 2–3 seconds. You can turn this off in Settings.

### Music without the gaps
Gapless playback and a 1–12 second crossfade. Close the window and the music keeps going.

### Real app screens
Not a web page in a frame: every screen is drawn from scratch, with Jetpack Compose on Android and Rust on the Mac.

### Two looks
**Classic**, in the style of Spotify, and **Glass**, in the style of Apple Music, with 9 accent colors.

### Your music and password stay with Spotify
You sign in on Spotify's own page. The app talks to Spotify directly, with no server in between.

<sub>1. Measured in December 2026 on macOS 27 with Home open in both apps, including their background processes. Varies with use; spotfy can reach about 300 MB while you use it.</sub>

<br>

## Install

### Android

Requires Android 8.0 or later.

1. Download and open **[spotfy-2.9.2.apk](https://github.com/ninjin0802/spotfy/releases/download/v2.9.2/spotfy-2.9.2.apk)**
2. If asked, allow installing unknown apps, then install
3. Open the app and sign in with your Spotify account

After that, the app tells you when a new version is out.

### Mac

Requires Apple silicon (M1 or later) and macOS 13 or later.

1. Download and open **[spotfy-mac-2.9.2.zip](https://github.com/ninjin0802/spotfy/releases/download/v2.9.2/spotfy-mac-2.9.2.zip)**, then move `spotfy.app` to your Applications folder
2. Open `spotfy.app`. When macOS stops it, click **Done**
3. Go to **System Settings → Privacy & Security**, scroll down and click **Open Anyway**
4. Sign in with your Spotify account

Steps 2 and 3 are needed only once. To update, replace `spotfy.app` with the new one; your sign-in and settings are kept.

> [!NOTE]
> macOS stops the app because it is not notarized by Apple, which requires a paid developer account. You can also [build it yourself](docs/development.en.md#development).
> It has only been tested on macOS 27. The Mac app does not announce new versions, so check this page now and then.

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
| Android | "Can't connect to Spotify" | Check your connection. The app reloads automatically once you're back online |
| Android | "This app needs a newer Android System WebView" | Update Android System WebView from the Play Store |
| Android | "⚠ Some features aren't working" in Settings | Probably caused by a Spotify update. Tap it to share a debug log |
| Mac | No "Open Anyway" button | It appears only for about an hour after macOS stops the app. Open `spotfy.app` again, then look |
| Both | Anything else | Tell us in [Issues](https://github.com/ninjin0802/spotfy/issues) with the debug log from Settings |

</details>

<br>

## What it does

- **Listen**: Gapless playback, crossfade, background playback, sleep timer, lyrics
- **Discover**: Home, genres, search with filters, recently played, new releases from artists you follow
- **Organize**: Sort and search your library, pins, create playlists and folders, reorder the queue
- **Connect**: Spotify Connect to PCs, speakers and TVs, profiles, following
- **Android only**: In-app updates, separate audio quality for Wi-Fi and mobile data, switching between speaker and Bluetooth
- **Mac only**: Keyboard shortcuts, media keys and Control Center, volume bar

Available in English and Japanese. Audio quality is up to AAC 128 kbps on the free plan.
Features limited to Premium or the official app, such as lossless, Jam and downloads, are not available.

<br>

## How it works

The app draws its own screens and leaves data and playback to the [Spotify Web Player](https://open.spotify.com) running in the background.
See the [development guide](docs/development.en.md) for the architecture, building and releasing.

Found a bug? Tell us in [Issues](https://github.com/ninjin0802/spotfy/issues) with the debug log from Settings.

<br>

## Before you use it

- This is an **unofficial** personal project. It is not affiliated with, endorsed by or supported by Spotify AB. "Spotify" and its logo are trademarks of Spotify AB
- Handling ads this way may violate Spotify's Terms of Use and may affect your account. Follow those terms and use the app at your own risk
- There is no warranty. A change on Spotify's side can stop the app from working without notice

<br>

<div align="center"><sub><a href="LICENSE">MIT License</a></sub></div>
