# Voxen

**Your voice. Anywhere.**

Offline, system-wide voice typing for Windows, powered by [TinyASR](https://github.com/dkaraush/tinyasr). Speech recognition runs locally after model setup.

## Install

1. Open the [Windows preview build](https://github.com/amitsudhir/voxen/actions/runs/52904621332).
2. Sign in to GitHub, download the installer artifact, extract it and run the installer.
3. Open Voxen and select **Set up speech model**. Download an English or Hindi model, or manually import compatible TZF/TZF.GZ and Silero VAD ONNX files.

## Usage

Focus a text field and press **Ctrl + Shift + Space** to start dictation. Press again to stop in toggle mode, or release the shortcut in push-to-talk mode. Voxen transcribes the recording and can insert text into the focused application.

## Features

- Local English and Hindi speech recognition
- Global shortcuts and push-to-talk mode
- Floating recording waveform and system tray
- Microphone selection and model management
- Optional local transcription history
- Light, dark and system themes

## Development

Requires Node.js, Rust and [Tauri Windows prerequisites](https://v2.tauri.app/start/prerequisites/).

```sh
npm install
node scripts/icon.cjs
npm run tauri dev
```

Build an installer with `npm run tauri -- build`.

## Status

Early Windows preview. Windows CI and automated Rust tests pass. End-to-end dictation, model downloads and application compatibility are still being validated. Recognition currently uses one language per session; mixed Hindi-English recognition is not verified.

Built with Tauri, Rust, React, TypeScript and TinyASR.
