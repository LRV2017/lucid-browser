# Lucid Browser — Implementation Status

**Project direction:** Lucid owns its native browser shell and uses Chromium through CEF for ordinary HTTP(S) pages. The independent Lucid Engine remains an experimental local renderer for `lucid://demo`.

## Chromium integration — source added, build verification pending

- Added `egui_webview` with its published `cef` feature.
- HTTP(S) tabs are routed to Chromium rather than the restricted Lucid HTML/CSS/Script pipeline.
- Lucid retains its tab model, workspaces, themes, address bar, bookmarks, and browser panels.
- Chromium cookies, localStorage and HTTP cache use a persistent per-user profile directory.
- CEF navigation events update the Lucid tab URL, session history, address bar and page title.
- Back, forward and reload commands are routed to Chromium.
- Background webviews are kept alive when switching tabs.
- User-initiated new-window requests are opened as Lucid tabs; unsolicited pop-ups are ignored.
- CEF binaries are downloaded at build time (about 1 GB on first build), not at app launch.

A successful Windows CI build and real-site testing are still required. No Chrome-equivalent speed claim has been measured.

## Existing Lucid features

- Native eframe/egui desktop shell, tabs, workspaces, address/search navigation and Lucid Calm / Lucid Cyberpunk themes.
- Local profiles, bookmarks, history, saved sessions and downloads UI.
- Existing navigation protection and an initial ad/tracker filter service.
- Local process performance monitoring and tab memory controls.
- Experimental local HTML/CSS/layout renderer and restricted Lucid Script interpreter for `lucid://demo`.

## Not yet Chrome-equivalent

- Chrome Web Store extension installation and full Chrome extension API compatibility.
- Production password manager, passkeys, secure autofill, payment autofill and Chrome password import.
- Complete browser download handling integrated with CEF download callbacks.
- First-class PDF viewer, print preview and full print settings.
- Built-in translation, cross-device sync and profile sync.
- Full site-permission UI, certificate-warning UI and Safe Browsing/phishing protection.
- Browser task manager with per-tab/process metrics.
- JavaScript dialogs, file pickers and drag-and-drop are not supported by the current embedder.
- Full accessibility and assistive-technology validation.
- Chrome-equivalent native GPU compositing and measured page-load performance.
- CEF runtime deployment in the Windows portable ZIP: matching DLLs, resources and locales must be staged and verified.

Chromium supplies the web platform, but these browser-product features and packaging steps still need Lucid-specific integration.

## CEF performance limitation

The current `egui_webview` CEF backend renders pages off screen on the CPU and uploads them as textures. This differs from Chrome's native GPU compositor and may be slower, particularly for animation and video. A benchmark has not been completed. Chrome-speed parity is not established; a native accelerated CEF window/compositor may be required.

## Critical Windows security limitation

The current `egui_webview` CEF integration documents that Chromium's helper-process sandbox is not supported on Windows. Lucid currently launches CEF with `sandbox: false`. Renderer processes therefore do not have Chromium's sandbox boundary.

**Do not use these builds for banking, payments, sensitive accounts or security-critical browsing.** Windows sandbox support, process isolation validation, permission mediation, update verification, fuzzing and independent security review are release blockers.

## Next engineering gates

1. Build against the published `egui_webview` API and complete Windows CI.
2. Package and verify the full matching CEF runtime; a standalone EXE is insufficient.
3. Test real sites, media, login flows, downloads, new windows, history and session restoration.
4. Benchmark against Chrome under identical conditions and evaluate native accelerated rendering.
5. Integrate CEF subresource blocking, download events, PDF/printing, extensions, password/autofill and permissions.
6. Resolve the Windows sandbox limitation before general release.
