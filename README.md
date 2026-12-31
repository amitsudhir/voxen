# Voxen

Offline system-wide voice dictation for Windows.

Development preview: native desktop shell, microphone selection and in-memory audio capture. Recognition and system-wide insertion are not connected yet.

## Development

Install Node.js, Rust and Tauri Windows prerequisites (MSVC build tools and WebView2).

```sh
npm install
node scripts/icon.cjs
npm run tauri dev
```
