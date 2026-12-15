# Lucid Browser Architecture

## Product boundary

Lucid owns the browser shell and product experience. Chromium, embedded through CEF, provides the standards-compliant website engine. The old Lucid Engine is retained as an isolated experimental project and is not used for ordinary HTTP(S) browsing.

## Runtime architecture

- **Browser process:** Lucid's Rust/eframe shell, windows, tabs, address bar, workspaces, bookmarks, history, downloads UI, settings and profile coordination.
- **Web content engine:** Chromium via CEF and `egui_webview`. Blink handles HTML/CSS/layout/painting; V8 executes JavaScript; Chromium supplies networking, storage, and the web platform implemented by the selected CEF build.
- **CEF helper processes:** CEF creates renderer/GPU/utility helper processes using the Lucid executable as its subprocess entry point.
- **Lucid Engine:** the custom HTML, CSS, DOM, layout and paint prototype, used by the local demo page and future isolated experiments only.
- **Lucid Script:** the bounded interpreter prototype. It is not used as the JavaScript runtime for normal websites.

## Navigation path

```text
Lucid native shell / tabs / address bar
                 |
                 v
       Lucid navigation controller
                 |
                 v
          per-tab WebView ID
                 |
                 v
         egui_webview registry
                 |
                 v
              CEF
                 |
       +---------+----------+
       |         |          |
       v         v          v
     Blink      V8      Chromium network
       |         |          |
       +---------+----------+
                 |
                 v
       CEF off-screen page surface
                 |
                 v
             egui shell
```

## CEF integration

- `egui_webview::Runtime` is initialized at the beginning of `main`, before the app starts, so helper-process invocations are handled by CEF.
- `WebViews` is created from the eframe creation context and updated through `eframe::App::output_hook`.
- Each Lucid tab gets a stable webview ID based on its tab ID.
- The active webview is drawn in the page viewport. Background webviews are kept alive so switching tabs does not discard their JS state.
- Navigation events update Lucid's URL, title and session history.
- The only page-to-app IPC currently used is a text message containing the document title. It must not be expanded into a privileged host API without an explicit origin/permission design.
- The CEF profile directory persists cookies, localStorage and Chromium's HTTP cache.

## Security constraints

The current `egui_webview` documentation explicitly states that the CEF helper-process sandbox is not supported on Windows. Lucid consequently sets `CefInitOptions.sandbox = false`. A renderer exploit could run with the user's account privileges.

This must be fixed before a general release. Required work includes a supported Windows sandbox integration, site/process isolation checks, strict permission mediation, secure profile handling, safe downloads, verified engine updates, IPC validation, renderer crash containment, fuzzing, and independent security review.

Do not expose powerful native APIs to pages. Do not interpret page messages as trusted commands. Do not disable Chromium's certificate validation or other web security controls to improve compatibility.

## Performance model

Using Chromium replaces Lucid's prototype parser, limited JavaScript interpreter and serial resource loading with the mature Chromium web platform and networking stack. This is the necessary foundation for compatibility and speed.

It is not proof of Chrome parity. The current integration paints CEF pages into egui's off-screen surface, which adds an embedding/compositing path that Chrome does not use. Real measurements are required for startup, first contentful paint, largest contentful paint, total page load, JavaScript, memory, scrolling and multi-tab behavior. Compare the same CEF/Chrome Chromium revision, device, network, cache state and site.

## Browser-product features still owned by Lucid

Chromium's page engine does not automatically provide Lucid's entire browser product. Extensions, password/passkey manager, autofill, downloads integration, PDF/printing UX, sync, site permission panels, task manager and settings UI need explicit CEF/browser-shell integration and tests.

## CEF embedding constraints

The selected `egui_webview` backend uses CEF off-screen rendering and uploads page surfaces as textures for egui. The documented implementation renders pages on the CPU rather than using Chrome's native GPU compositor. It is useful for replacing Lucid's prototype web renderer with Chromium's web platform, but does not establish Chrome-class performance. A native accelerated CEF window/compositor may be needed after benchmarking.

The CEF distribution is downloaded during the first build of the CEF-enabled dependency (about 1 GB). A portable Windows package must include `libcef.dll`, the matching CEF runtime DLLs, resources and locales. The app executable alone is not a runnable CEF distribution.
