# Lucid Browser — Implementation Status

**Project direction:** Lucid owns its native browser shell and uses Chromium through CEF for normal web pages. The independent Lucid Engine remains as an experimental local renderer for `lucid://demo`; it is no longer used to render ordinary HTTP(S) sites.

## Chromium integration added — build/verification pending

- Added the CEF-backed `egui_webview` integration to the existing eframe application.
- HTTP(S) tabs are routed to Chromium rather than the restricted Lucid HTML/CSS/Script pipeline.
- The Lucid shell continues to own tabs, tab IDs, workspaces, themes, the address bar, bookmarks and browser panels.
- Chromium cookies, localStorage and HTTP cache are configured to persist under the user's Lucid application-data directory.
- Chromium page loading/navigation events update the Lucid tab URL, session history, address bar and page title.
- Back, forward and reload commands are routed to the active Chromium page.
- Background Chromium tabs are kept alive when another tab is selected or a Lucid browser panel is open.
- User-initiated new-window requests are opened as new Lucid tabs; unsolicited pop-ups are ignored.
- CEF can be installed on first use through the webview's CEF download UI.
- Windows build dependencies now include the CMake/Ninja toolchain required by the CEF wrapper.

These are source-level implementation changes. A successful Windows CI build and real-world testing are still required before the integration is considered verified. No Chrome-equivalent speed claim has been measured yet.

## Existing Lucid features

- Native eframe/egui desktop shell, tabs, workspaces, address/search navigation and Lucid Calm / Lucid Cyberpunk themes.
- Local profiles, bookmarks, history, saved sessions and downloads UI.
- Initial ad/tracker filtering and navigation protection in the legacy loader. CEF main-frame navigation checks are retained, but the filter list is not yet connected to CEF's subresource request handler; comprehensive page-wide ad/tracker blocking is not active on Chromium pages.
- Local performance monitoring and tab memory controls.
- Experimental local HTML/CSS/layout renderer and restricted Lucid Script interpreter for `lucid://demo`.

## Not yet Chrome-equivalent

- Chrome Web Store extension installation and full Chrome extension API compatibility.
- A production password manager, passkeys, secure autofill, payment autofill and Chrome password import.
- Complete browser download handling integrated with Chromium's download callbacks.
- A first-class PDF viewer, print preview and full print settings.
- Built-in translation, sync, cross-device profiles and Google account integration.
- Chrome-style site permissions, permission indicators, certificate UI, Safe Browsing/phishing protection and granular cookie controls.
- Browser task manager with per-tab/process metrics.
- Full accessibility verification and assistive-technology testing.
- A Chrome-comparable GPU compositing path and performance benchmark suite.

Chromium provides the underlying web platform, but these browser-product features still need Lucid-specific integration. A feature is not complete merely because Chromium has a corresponding capability internally.

## Critical Windows security limitation

The current `egui_webview` CEF integration documents that Chromium's helper-process sandbox is not supported on Windows. Lucid currently launches CEF with `sandbox: false`. Renderer processes therefore do not have the Chromium sandbox boundary. This is not a production-safe general-purpose browser configuration.

**Do not use these builds for banking, payments, sensitive accounts or security-critical browsing.** A Windows sandbox, process isolation validation, permission mediation, update verification, fuzzing and independent security review are release blockers.

## Next engineering gates

1. Get the Windows CEF-enabled build green and fix any API/toolchain incompatibilities.
2. Exercise the web renderer on script-heavy sites, media, login flows, downloads, new windows, history and session restoration.
3. Add a reproducible Chrome-vs-Lucid benchmark suite under identical conditions.
4. Integrate CEF download events, PDF/printing, extensions and browser permission UI.
5. Resolve the Windows sandbox limitation before general release.
6. Keep the embedded Chromium version current with security fixes and verify update packages.
