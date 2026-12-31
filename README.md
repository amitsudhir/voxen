# Voxen

Offline Windows dictation powered by [TinyASR](https://github.com/dkaraush/tinyasr). Development preview; Windows build and runtime validation pending.

Install Node.js, Rust and Tauri Windows prerequisites. Run `npm install`, `node scripts/icon.cjs`, then `npm run tauri dev`.

Download compatible English or Hindi TZF (or TZF.GZ) and Silero VAD ONNX files from the [upstream model repository](https://huggingface.co/TelegramMessenger/TinyASR), then import their local paths in settings. Ctrl+Shift+Space toggles dictation or acts as push-to-talk. History is opt-in. Recognition uses one language per session.
