# Lucid Browser

Lucid is an independent Windows desktop browser project. It embeds the Servo web engine for HTTP(S) page rendering; it does not embed Chromium, CEF, Microsoft Edge WebView2, Blink, WebKit or Gecko. Lucid owns the native browser shell, tabs, workspaces, privacy controls and product experience.

## Architecture

- **Native browser shell:** Rust + eframe/egui. Owns windows, tabs, workspaces, address/search navigation, profiles, bookmarks, downloads, appearance and settings. Browsing and search history are not saved.
- **Servo renderer:** Servo 0.9.0 supplies the HTML, DOM, CSS, JavaScript, layout and page-painting engine for HTTP(S) sites. Lucid embeds the Rust library directly; it is not a Chromium or WebView wrapper.
- **Native Lucid shell:** Rust + eframe/egui owns windows, tabs, workspaces, address/search navigation, bookmarks, downloads, themes and settings.
- **Lucid internal renderer:** `crates/lucid-engine` and `crates/lucid-script` remain experimental prototypes for the built-in `lucid://demo` page and engine experiments; they are not used for ordinary HTTP(S) websites.
- **Browser services:** profile persistence, privacy defaults and ad/tracker request interception live in Lucid. Servo resource requests are passed through Lucid's filter service.

## Current verified scope

- Native browser window, tabs, workspaces and address/search navigation.
- Servo 0.9.0 is linked into the Lucid executable and is the renderer used for HTTP(S) documents.
- Servo WebViews are embedded inside Lucid tabs; mouse, keyboard and wheel input are forwarded into the page. Page zoom is controlled by Servo so CSS layout and device-pixel ratio update together.
- Servo is built with WebGL, WebGPU, WebXR, gamepad, clipboard and Brotli compression-stream features enabled where supported by the engine and host platform.
- Lucid's existing ad/tracker request filter is connected to Servo's web-resource interception callback.
- The former Lucid HTML/CSS/script prototype remains available for the internal `lucid://demo` page and experiments, not ordinary websites.
- Initial tuple-origin and CORS response-policy primitives plus an HTTPS-to-HTTP active-subresource check; these are not yet a complete Same-Origin Policy, Fetch or CORS implementation.
- Initial filter-list-based network request blocking for top-level pages and the subresources currently loaded by the prototype.
- Local preferences, bookmarks, downloads, themes and basic performance controls.
- No Lucid analytics or telemetry; browsing history, search queries and open-tab URLs are not persisted. Per-tab back/forward state exists only in memory.
- Filter lists load from the local cache; remote filter-list refresh requires an explicit user action.

Servo provides a much more complete web platform than Lucid's former prototype, but it is not a Chrome-equivalent browser engine. The current Lucid embedder uses GPU-backed offscreen rendering with a CPU readback bridge into egui, so throughput and animation performance are not yet representative of a hardware-accelerated browser. Windows builds use the native Surfman/WGL path rather than Servo’s optional ANGLE/EGL `no-wgl` build path.

## Privacy

Lucid's local data and network behavior are described in [docs/PRIVACY.md](docs/PRIVACY.md). No telemetry or browsing/search-history persistence is intended. Search providers and websites still receive ordinary network requests, so this does not make browsing anonymous.

## Not implemented yet

Lucid does not yet provide Chrome-level site compatibility or performance, a shared GPU surface between Servo and egui, production renderer/site isolation, a verified Windows sandbox, complete permission mediation, audited storage partitioning, extension support, built-in DevTools, PDF/printing, or full media/accessibility integration. Servo's web-platform support is evolving, and individual sites and APIs may still fail.

Complex, script-heavy websites are expected to render incorrectly or fail. The inline-script interpreter is a restricted prototype and must not be treated as a general JavaScript runtime. Do not use experimental Lucid builds for sensitive accounts, payments or security-critical browsing.

## Windows build

GitHub Actions builds the native Lucid executable with Servo linked in. It does not download or bundle a Chromium/WebView2 runtime.

1. Open [GitHub Actions](https://github.com/LRV2017/lucid-browser/actions).
2. Select the latest successful Windows build.
3. Download the `Lucid-Browser-Windows-x64` artifact.
4. Extract the ZIP and launch `lucid-browser.exe`.

## Build locally

Install Rust and the Windows build tools, then run:

```powershell
cargo test --workspace --all-targets
cargo clippy --workspace --all-targets
cargo build --release --package lucid-browser
```

## Engineering standards

The target capability matrix and release gates are documented in [docs/WEB_PLATFORM_SPEC.md](docs/WEB_PLATFORM_SPEC.md). The current implementation status is in [STATUS.md](STATUS.md). Feature claims must follow tested behavior, not planned capability.

## License

Lucid source is MIT. Third-party dependency notices are described in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
