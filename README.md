# Lucid Browser

Lucid is a Windows desktop browser with its own tabbed interface, workspaces, Calm/Cyberpunk themes, and browser services. It uses **Chromium Embedded Framework (CEF)** for real website rendering while Lucid retains control of the browser shell.

## Architecture

- **Lucid browser shell:** Rust + eframe/egui. Owns windows, tabs, workspaces, address/search navigation, bookmarks, history, downloads, appearance, and settings.
- **Website engine:** Chromium through CEF and `egui_webview`. Blink handles page rendering and V8 executes site JavaScript; Chromium supplies the networking, cookies, storage, and web APIs included in the selected CEF build.
- **Lucid Engine:** `crates/lucid-engine`. A separate experimental HTML/CSS/DOM/layout prototype retained for `lucid://demo`, not normal websites.
- **Lucid Script:** `crates/lucid-script`. A restricted JavaScript-like interpreter prototype, not used to run scripts on ordinary websites.
- **Browser services:** Lucid's profile data, navigation checks, bookmarks, history, downloads UI, themes, and performance monitoring.

The Chromium profile (cookies, localStorage and HTTP cache) is stored under `%APPDATA%/Lucid/ChromiumProfile`.

## What this migration provides

- Modern Chromium page parsing, layout and JavaScript execution instead of the limited Lucid prototype.
- Chromium's web-platform support, subject to the chosen CEF build and embedder limitations.
- Persistent Chromium cookies, local web storage and HTTP cache.
- Address-bar navigation, in-page navigation and basic session-history integration with Lucid tabs.
- User-initiated new-window requests opened as new Lucid tabs.

This is a website-engine migration, not complete Chrome feature parity. Extensions, browser-integrated downloads, PDF/printing UX, password manager/autofill/passkeys, sync, full permission UX, and performance testing remain unfinished. See [STATUS.md](STATUS.md) and [docs/chromium-engine.md](docs/chromium-engine.md).

## Build requirements and CEF distribution

The `egui_webview` CEF feature downloads roughly 1 GB of CEF binaries the first time the CEF dependency is built. On Windows it also compiles a small C++ wrapper requiring CMake and Ninja. Set `CEF_PATH` to reuse a CEF download across projects/builds.

A portable Windows package must include the matching CEF runtime DLLs and resources (including locales) alongside `lucid-browser.exe`; copying only the EXE is insufficient. The GitHub Actions distribution step must stage and verify these runtime files before its ZIP is considered runnable.

## Important performance limitation

This integration uses CEF's off-screen rendering path: Chromium paints each page on the CPU and uploads the result as a texture for egui to display. It does not use Chrome's native GPU compositor path. It may therefore be slower than Chrome, particularly with animation, video, high-DPI windows or complex pages. Chrome-equivalent speed has not been demonstrated and cannot be claimed from this integration alone. The next performance gate is a reproducible comparison and, if necessary, a native accelerated CEF window/compositor rather than the current texture path.

## Important Windows security limitation

The current `egui_webview` CEF integration documents that Chromium's helper-process sandbox is not supported on Windows. Lucid therefore sets `sandbox: false`. A compromised page may run with the rights of the Lucid user account. Do not use this experimental build for banking, payments, sensitive accounts or security-critical browsing. A supported Windows sandbox is a release blocker.

## Build on Windows

Install Rust, Visual Studio C++ build tools, CMake and Ninja. Then run:

```powershell
cargo test --workspace --all-targets
cargo clippy --workspace --all-targets
cargo build --release --package lucid-browser
```

See [GitHub Actions](https://github.com/LRV2017/lucid-browser/actions) for the Windows build.

## License

Lucid source is MIT. Chromium/CEF and other third-party components retain their respective licenses; see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) and the CEF distribution's included license files.
