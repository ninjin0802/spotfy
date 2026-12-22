# Development guide

[README](../README.en.md) · [Specification (Japanese)](spec/index.html) · [日本語](development.md)

## How it works

The app draws its own screens, while data and playback are handled by [open.spotify.com](https://open.spotify.com) (the Spotify Web Player) running in the background.
It calls the same endpoints the Web Player itself uses (GraphQL, etc.), so it runs lighter than v1, which restyled the web page.

```mermaid
flowchart LR
    subgraph App["Android app"]
        UI["Compose UI<br/>NativeApp · Screens · Sheets"]
        Bridge["Bridge.kt"]
        Media["Notification & background playback<br/>MediaControls · PlaybackService"]
        subgraph WV["WebView (never shown)"]
            JS["bridge.js<br/>GraphQL · PlayerAPI · ad handling"]
            Poly["polyfill.js<br/>re-sends Connect requests"]
            WP["Spotify Web Player<br/>playback (incl. DRM)"]
        end
    end
    Spotify[("Spotify")]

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

## Development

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

## Signing key

The release signing key is read from `~/.config/spotfy/keystore.properties` (outside the repository).

```properties
storeFile=/path/to/release.jks
storePassword=...
keyAlias=...
keyPassword=...
```

## Releasing

The version lives only in the `VERSION` file at the repository root (`major.minor.patch`).
`versionName` is that value and `versionCode` is derived from it (`2.1.0` → `20100`), so there is nothing to edit by hand.

1. Bump `VERSION` (patch for fixes, minor for features)
2. Add a `## <version>` section at the top of [`CHANGELOG.md`](../CHANGELOG.md), split under ✨ / 🐛 / 🔧 headings (the format is at the top of CHANGELOG.md)
3. Point the download links (buttons and install steps) in `README.md` and `README.en.md` to the new version, only for the platform you are shipping
4. Open a PR from your branch and merge it into main once CI passes
5. Run `scripts/release.sh` on the latest main
   - Builds a signed APK, pushes a `v<version>` tag and publishes the APK with that changelog section to GitHub Releases (adding a download link and a compare link to the previous version)
   - To ship the Mac app too, run `MAC=1 scripts/release.sh` on an Apple silicon Mac (also uploads `spotfy-mac-<version>.zip`). For a Mac-only release use `MAC=only` (it is not marked as "Latest", which the Android updater follows)
   - Stops if the tag already exists, there are uncommitted changes, HEAD is not the latest main, or the changelog section is missing or has no `###` headings
   - Runs `scripts/smoke-test.sh` before tagging and stops on failure (`SKIP_SMOKE=1` only when in a hurry)

## CI and smoke tests

GitHub Actions ([`.github/workflows/ci.yml`](../.github/workflows/ci.yml)) runs on every PR and every push to main. Changes reach main only through PRs that pass CI.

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

## When a Spotify update breaks something

The app relies on internals of the Web Player, so a Spotify update can break some features.

- Shortly after launch the app checks that the internals it uses are present. If any are missing, "⚠ 一部の機能が使えません" appears at the top of Settings
- The health check result (`bridge.health`), failed calls (`bridge.error`, `bridge.timeout`), ad handling and page load errors are recorded in the debug log
- Ask users to send it via Settings → "デバッグログを共有", or pull it over adb:

```bash
adb shell am start -n com.ninjin.spotifyweb/.MainActivity --ez dumpDebugLog true
adb logcat -s spotfy-debug
```
