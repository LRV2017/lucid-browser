# Lucid Browser

Lucid is a Windows desktop browser with its own tabbed interface, workspaces, Calm/Cyberpunk themes, and browser services. It now uses **Chromium Embedded Framework (CEF)** for real website rendering, while Lucid retains control of the browser shell.

## Architecture

- **Lucid browser shell:** Rust + eframe/egui. Owns windows, tabs, workspaces, address/search navigation, bookmarks, history, downloads, appearance, and settings.
- **Website engine:** Chromium through CEF and `egui_webview`. Web pages use Chromium's Blink renderer, V8 JavaScript engine, networking, cookies, web storage, and supported browser APIs instead of the prototype page renderer.
- **Lucid Engine:** `crates/lucid-engine`. A separate experimental HTML/CSS/DOM/layout prototype, retained for the local `lucid://demo` page and standards-engineering experiments.
- **Lucid Script:** `crates/lucid-script`. A restricted JavaScript-like interpreter prototype. It is not used to execute scripts on normal websites.
- **Browser services:** local Lucid profile data, download UI, performance monitoring, and main-frame navigation protection. The existing filter-list blocker is not yet connected to CEF's subresource request pipeline, so page-wide ad/tracker filtering is not active for Chromium-rendered sites.

The Chromium profile (including cookies, localStorage and HTTP cache) is stored under `%APPDATA%/Lucid/ChromiumProfile`. CEF is installed into its per-user cache when first needed; the first visit to a website may show a CEF installation control and require a separate download.

## What this migration provides

- Modern website rendering and full Chromium JavaScript execution rather than Lucid's limited parser/interpreter.
- Chromium's layout, CSS, image, media, canvas, WebGL and web-platform implementations, subject to the CEF build and embedder configuration.
- Persistent Chromium cache, cookies and local web storage.
- Chromium's in-page link navigation and page history, reflected in Lucid's address bar and tab history.
- User-initiated `target="_blank"` / `window.open` requests opened in new Lucid tabs; unsolicited pop-ups are not automatically opened.
- Lucid's existing bookmarks, history, workspaces, themes and tab interface remain in place.

This is a rendering-engine migration, not a claim that every Chrome application feature is finished. See [STATUS.md](STATUS.md) and [docs/chromium-engine.md](docs/chromium-engine.md) for the verified feature matrix and limitations.

## Important Windows security limitation

The current `egui_webview` CEF integration documents that Chromium's helper-process sandbox is **not supported on Windows**. Lucid therefore starts CEF with its sandbox disabled. A compromised page may run with the rights of the Lucid user account. Until a supported Windows sandbox and related security controls are implemented and independently tested, do not use this experimental build for banking, payments, sensitive accounts, or other security-critical browsing.

## Build on Windows

Install Rust, the Visual Studio C++ build tools, CMake and Ninja. Then run:

```powershell
cargo test --workspace --all-targets
cargo clippy --workspace --all-targets
cargo build --release --package lucid-browser
```

The first native CEF build requires the CEF C++ wrapper toolchain. The packaged app downloads the matching CEF runtime on first use rather than embedding the large CEF binary archive in the ZIP.

GitHub Actions builds the Windows x64 artifact from [the Actions page](https://github.com/LRV2017/lucid-browser/actions).

## Engineering standards

Feature claims must follow tested behavior, not planned capability. Before claiming Chrome parity, Lucid needs repeatable Chrome-vs-Lucid page-load benchmarks, real-site compatibility tests, extension/download/PDF/password-manager feature work, and a supported Windows renderer sandbox.

## License

Lucid source is MIT. Chromium/CEF and other third-party components retain their respective licenses; see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) and the CEF distribution's included license files.
