# Voxen

**Your voice. Anywhere.**

Offline, system-wide voice typing for Windows, powered by [TinyASR](https://github.com/dkaraush/tinyasr). Speech recognition runs locally after model setup.

## Download

- [GitHub Releases](https://github.com/amitsudhir/voxen/releases) — published signed installers when available.
- [Windows preview builds](https://github.com/amitsudhir/voxen/actions/workflows/windows.yml) — select the latest successful build, sign in, download the installer artifact and extract it.

Run the Windows setup executable, open Voxen, and download your preferred speech model from **Models**. Internet access is needed for initial model downloads and software updates.

## Usage

Focus a text field and press **Ctrl + Shift + Space** to start dictation. Press again to stop in toggle mode, or release the shortcut in push-to-talk mode.

## Features

- Local multilingual recognition using TinyASR language models
- Global shortcuts, push-to-talk and floating recording indicator
- Microphone selection, searchable language catalogue and model management
- Optional local transcription history
- Light, dark and system themes
- Signed in-app updates via **Settings → Check for updates** (requires a published release)

## Development

Requires Node.js, Rust and [Tauri Windows prerequisites](https://v2.tauri.app/start/prerequisites/).

```sh
npm install
node scripts/icon.cjs
npm run tauri dev
```

Signed distribution builds use GitHub Actions and repository signing secrets.

## Status

Development preview. Model downloads, end-to-end dictation and in-app updates are still being validated. Mixed Hindi-English recognition is not verified. The first stable public release is planned as v1.0.0.

Built with Tauri, Rust, React, TypeScript and TinyASR.
