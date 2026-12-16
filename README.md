# Lucid Browser

Lucid is an independent Windows desktop browser project. It does not embed Chromium, CEF, WebView2, Blink, WebKit or Gecko. Lucid owns its navigation shell and the experimental HTML, DOM, CSS, layout, resource and paint code used to display pages.

## Architecture

- **Native browser shell:** Rust + eframe/egui. Owns windows, tabs, workspaces, address/search navigation, profiles, bookmarks, downloads, appearance and settings. Browsing and search history are not saved.
- **Lucid Engine:** `crates/lucid-engine`. Owns the current HTML parser, DOM-related structures, CSS parsing, resource discovery, layout primitives and paint operations.
- **Lucid Script:** `crates/lucid-script`. An original, bounded JavaScript-like interpreter prototype. It currently supports a small language subset and is not ECMAScript-compliant.
- **Lucid Network:** the browser's HTTP(S) and resource-fetching path uses Rust networking/TLS libraries. Resource loading and page parsing are performed by Lucid code; no embedded browser engine is involved.
- **Browser services:** profile persistence, ad/tracker request filtering, downloads, performance monitoring and protection controls live in the Lucid application.

General-purpose libraries are used for the desktop UI, TLS/network transport, serialization and image decoding. They are not browser engines.

## Current verified scope

- Native browser window, tabs, workspaces and address/search navigation.
- HTTP(S) document fetching through Lucid's own page-loading path.
- A limited Lucid-owned HTML parser, mutable DOM node/document primitives, standalone event dispatch (capture/target/bubble), basic CSS parsing/cascade, vertical layout and native paint operations.
- Bounded raster image decoding and selected linked stylesheet loading.
- A small inline-script interpreter prototype with execution limits, basic variables/expressions/control flow, `console.log` and `document.title`.
- Initial tuple-origin and CORS response-policy primitives plus an HTTPS-to-HTTP active-subresource check; these are not yet a complete Same-Origin Policy, Fetch or CORS implementation.
- Initial filter-list-based network request blocking for top-level pages and the subresources currently loaded by the prototype.
- Local preferences, bookmarks, downloads, themes and basic performance controls.
- No Lucid analytics or telemetry; browsing history, search queries and open-tab URLs are not persisted. Per-tab back/forward state exists only in memory.
- Filter lists load from the local cache; remote filter-list refresh requires an explicit user action.

These foundations are experimental. They are not a modern, standards-complete browser engine.

## Privacy

Lucid's local data and network behavior are described in [docs/PRIVACY.md](docs/PRIVACY.md). No telemetry or browsing/search-history persistence is intended. Search providers and websites still receive ordinary network requests, so this does not make browsing anonymous.

## Not implemented yet

Lucid does not yet provide the complete WHATWG HTML tree-construction algorithm, standards-complete DOM/Web IDL and events, production CSS layout, full ECMAScript, DOM bindings, asynchronous event loop, browser APIs, cookies, origin-isolated storage, service workers, WebSockets, WebRTC, HTTP/2 and HTTP/3 policy integration, GPU compositor, WebGL/WebGPU, full audio/video playback, browser extensions, DevTools, PDF/printing, accessibility tree, site isolation or a production Windows renderer sandbox.

Complex, script-heavy websites are expected to render incorrectly or fail. The inline-script interpreter is a restricted prototype and must not be treated as a general JavaScript runtime. Do not use experimental Lucid builds for sensitive accounts, payments or security-critical browsing.

## Windows build

GitHub Actions builds and packages the native Lucid executable without downloading or bundling a browser-engine runtime.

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
