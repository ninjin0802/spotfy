<div align="center">

<img src="docs/readme/icon.svg" width="96" alt="">

# spotfy

**Spotify を、軽く、気持ちよく。**

Android と Mac で動く、非公式の Spotify プレーヤーです。無料アカウントで使えます。

<a href="https://github.com/ninjin0802/spotfy/releases/download/v2.8.0/spotfy-2.8.0.apk"><img src="docs/readme/download-android.svg" width="260" alt="Android 版をダウンロード"></a>&nbsp;&nbsp;<a href="https://github.com/ninjin0802/spotfy/releases/download/v2.9.2/spotfy-mac-2.9.2.zip"><img src="docs/readme/download-mac.svg" width="260" alt="Mac 版をダウンロード"></a>

[使い方](docs/manual.md) ・ [変更履歴](CHANGELOG.md) ・ [すべての版](https://github.com/ninjin0802/spotfy/releases)

**日本語** ・ [English](README.en.md)

<br>

<img src="docs/readme/hero.svg" width="100%" alt="Mac 版と Android 版のイメージ">

</div>

<br>

### Mac 版は、Rust 製。メモリは公式の約 3 分の 1

Mac 版は **Rust** で書いたネイティブアプリです。公式アプリのように Chromium を丸ごと積まず、macOS に入っている WebKit で再生します。
同じ Mac で測ったメモリは、公式アプリの約 820 MB に対して**約 270 MB。およそ 67% 少なく済みます**。<sup>1</sup>

<img src="docs/readme/memory.svg" width="100%" alt="Mac でのメモリ使用量：spotfy は約 270 MB、公式アプリは約 820 MB">

### 広告を、待たない
広告のあいだは音を消し、16 倍速で最後まで再生します。30 秒の広告も 2〜3 秒ほど。設定で切ることもできます。

### 曲が、途切れない
ギャップレス再生と、1〜12 秒のクロスフェード。画面を閉じても、音楽は続きます。

### 画面は、本物のアプリ
Web ページの使い回しではなく、Android は Jetpack Compose、Mac は Rust で、画面を一から描いています。

### 見た目を、選べる
Spotify らしい **Classic** と、Apple Music 風の **Glass**。アクセントカラーは 9 色あります。

### 曲も、パスワードも、預からない
ログインは Spotify 公式のページで行います。通信は Spotify と直接で、あいだに別のサーバーはありません。

<sub>1. 2026 年 12 月、macOS 27 で、どちらもホームを出したまま、裏で動くプロセスも合わせて測定。使い方で変わり、spotfy は使っているあいだ 300 MB ほどになることもあります。</sub>

<br>

## インストール

### Android

Android 8.0 以降で使えます。

1. **[spotfy-2.8.0.apk](https://github.com/ninjin0802/spotfy/releases/download/v2.8.0/spotfy-2.8.0.apk)** をダウンロードして開く
2. 「提供元不明のアプリ」の許可を求められたら、許可してインストールする
3. アプリを開き、Spotify アカウントでログインする

次からは、新しい版が出るとアプリの中でお知らせします。

### Mac

Apple シリコン（M1 以降）の Mac と、macOS 13 以降で使えます。

1. **[spotfy-mac-2.9.1.zip](https://github.com/ninjin0802/spotfy/releases/download/v2.9.2/spotfy-mac-2.9.2.zip)** をダウンロードして開き、出てきた `spotfy.app` を「アプリケーション」へ移す
2. `spotfy.app` を開く。止められたら「完了」を押す
3. **システム設定 → プライバシーとセキュリティ** の下のほうにある **このまま開く** を押す
4. Spotify アカウントでログインする

2 と 3 が要るのは最初だけです。更新は、新しい `spotfy.app` に置き換えてください。ログインと設定は残ります。

> [!NOTE]
> 最初に止められるのは、Apple の公証（有料の開発者登録が必要）を受けていないためです。気になる方は[自分でビルド](docs/development.md#開発)できます。
> 動作を確かめたのは macOS 27 だけです。Mac 版には更新のお知らせが無いので、ときどきこのページを見てください。

<details>
<summary><b>キーボードショートカット</b></summary>

<br>

| | キー | 動き |
|:--|:--|:--|
| 再生 | `スペース` | 再生／一時停止 |
| | `⌘→` ／ `⌘←` | 次の曲／前の曲 |
| | `⇧→` ／ `⇧←` | 5 秒進める／戻す |
| | `⌘↑` ／ `⌘↓` | 音量を上げる／下げる |
| | `⌘S` ・ `⌘R` ・ `⌥⇧B` | シャッフル・リピート・お気に入り |
| 画面 | `⌘F` または `⌘K` | 検索 |
| | `⌘1` ・ `⌘2` ・ `⌘3` ・ `⌘4` | ホーム・検索・ライブラリ・見つける（Glass だけ） |
| | `⌘[` または `Esc` | 戻る |
| | `⌘N` ・ `⌘,` | プレイリストやフォルダを作成・設定 |
| ウインドウ | `⌘W` ・ `⌘M` ・ `⌃⌘F` | 閉じる（音楽は止まりません）・しまう・フルスクリーン |

</details>

<details>
<summary><b>うまく動かないときは</b></summary>

<br>

| | 症状 | 対処 |
|:--|:--|:--|
| Android | 「Spotify に接続できません」と出る | 通信を確認してください。つながると自動で開き直します |
| Android | 「Android System WebView が必要です」と出る | Play ストアで Android System WebView を更新してください |
| Android | 設定に「⚠ 一部の機能が使えません」と出る | Spotify 側の更新が原因かもしれません。その項目を押してデバッグログを共有してください |
| Mac | 「このまま開く」が見つからない | 一度 `spotfy.app` を開いて止められたあと、1 時間ほどのあいだだけ出ます。もう一度開いてから見てください |
| 共通 | そのほかの不具合 | 設定のデバッグログを添えて、[Issues](https://github.com/ninjin0802/spotfy/issues) で教えてください |

</details>

<br>

## できること

- **聴く**：ギャップレス、クロスフェード、バックグラウンド再生、おやすみタイマー、歌詞
- **探す**：ホーム、ジャンル、検索と絞り込み、最近の再生、フォロー中の新着
- **まとめる**：ライブラリの並べ替えと検索、ピン、プレイリストとフォルダの作成、キューの並べ替え
- **つなぐ**：Spotify Connect で PC・スピーカー・テレビへ、プロフィール、フォロー
- **Android だけ**：アプリ内アップデート、Wi-Fi とモバイル通信で別々の音質、スピーカーと Bluetooth の切り替え
- **Mac だけ**：キーボードショートカット、メディアキーとコントロールセンター、音量バー

表示は日本語と英語です。音質は、無料プランでは AAC 128 kbps まで。
ロスレス・Jam・ダウンロードなど、Premium や公式アプリだけの機能は使えません。

<br>

## しくみ

画面はアプリが描き、データと再生は、裏で動かす [Spotify Web Player](https://open.spotify.com) に任せています。
くわしい構成・ビルドのしかた・リリースの手順は、[開発の手引き](docs/development.md)と[仕様書](docs/spec/index.html)にあります。

不具合を見つけたら、設定のデバッグログを添えて [Issues](https://github.com/ninjin0802/spotfy/issues) で教えてください。

<br>

## ご利用の前に

- これは**非公式**の個人プロジェクトです。Spotify AB とは関係がなく、承認や支援も受けていません。「Spotify」の名称とロゴは Spotify AB の商標です
- 広告の処理は Spotify の利用規約に反する可能性があり、アカウントに影響する場合があります。規約に従い、自己責任でご利用ください
- 動作の保証はありません。Spotify 側の変更で、予告なく動かなくなることがあります

<br>

<div align="center"><sub><a href="LICENSE">MIT License</a></sub></div>
