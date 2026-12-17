# Lucid Browser — Implementation Status

**Project direction:** An independent browser application embedding Servo 0.9.0 as its HTTP(S) renderer. The Windows application does not embed Chromium, CEF, Microsoft Edge WebView2, Blink, WebKit or Gecko. The app starts the native Lucid executable directly.

## Internal prototype performance work — source added, build verification pending

The following optimizations are retained for Lucid's experimental internal renderer and its resource utilities. Ordinary HTTP(S) pages use Servo, so these are not claims about Servo navigation speed.

- Shared keep-alive HTTP client with HTTP/2 negotiation and gzip/Brotli response decoding.
- Bounded parallel loading (up to 8 workers) for independent CSS/image resources, with results restored to document order.
- Page-scoped CSS selector indexes by ID, class and tag.
- Resource scheduling caps of 64 CSS/image requests and 32 images per page.

These are source-level optimizations, not measured speed claims. Windows CI and representative benchmarks remain required.

## Implemented foundations

- Native eframe/egui desktop shell with tabs, workspaces, address/search navigation and Lucid Calm / Lucid Cyberpunk themes.
- Servo 0.9.0 is linked into the browser and handles HTTP(S) HTML, CSS, JavaScript, layout, and painting.
- Lucid creates a Servo WebView for each network tab and forwards pointer, keyboard and wheel input into it.
- Page zoom controls call Servo `WebView::set_page_zoom`, keeping zoomed layout and page device-pixel ratio in Servo rather than scaling the captured bitmap.
- Servo build features include WebGL, WebGPU, WebXR, gamepad, clipboard and Brotli compression streams; actual API availability still depends on Servo support and platform integration.
- Servo renders into GPU-backed offscreen framebuffers; completed frames are still read back to CPU memory and uploaded as egui textures. This is not a zero-copy compositor.
- Servo WebView resource requests pass through Lucid's existing ad/tracker filter callback.
- The former Lucid HTML/CSS parser and Lucid Script interpreter remain in the repository for the internal `lucid://demo` page and experiments only.
- Persistent local preferences, workspaces, bookmarks, downloads and theme settings; process-level performance measurements remain local to the UI.
- Browsing history, search queries and open-tab URLs are not written to the profile. The legacy history/session fields are ignored and removed during profile migration.
- Filter-list files are read from local cache at startup. Remote filter-list downloads run only after an explicit user action.
- Windows build packages the Lucid executable and project notices with Servo linked in; no CEF/Chromium runtime is bundled.

## Privacy behavior implemented on the privacy-no-history branch

- No analytics SDK, telemetry endpoint, usage-report upload or crash-report upload is implemented in the browser application.
- Browsing/search history and session tab URLs are excluded from profile serialization. Existing profile files are rewritten on load to remove legacy history/session fields.
- Back/Forward stacks remain only in process memory for the current tab and are not restored after restart.
- Ad/tracker filter lists are cached locally; Lucid no longer contacts filter-list providers automatically at startup. Refresh is user-initiated.

## Servo integration still requiring validation

- The Servo dependency and WebView embedder have been added, but Windows compilation, runtime smoke tests and real-site compatibility tests have not yet been run on this branch.
- The current GPU-backed offscreen/readback bridge still copies frames through CPU memory; a shared-GPU-surface path is not implemented.
- The Windows build now selects Surfman’s native WGL path by omitting Servo’s optional `no-wgl` ANGLE/EGL feature. This avoids the separate mozangle C++ build dependency that previously failed on the hosted Windows toolchain; Windows CI must confirm the native path.
- Servo's supported web platform is not Chrome parity. Site compatibility, performance and memory behavior need repeatable benchmarks and a real-site test matrix.
- Servo is currently in-process in the Lucid app. Process isolation and a verified Windows sandbox are not provided by this first integration.

## Experimental / incomplete

- HTML parsing is not the complete WHATWG tokenizer and tree-construction algorithm.
- The DOM-related modules and current page-painter document representation are early-stage; complete DOM/Web IDL semantics, live mutation, event dispatch, shadow DOM and browsing contexts are not implemented.
- CSS is a small subset. Inline formatting, flexbox, grid, positioning, full selectors, CSSOM, fonts and animations are not production-ready.
- Lucid Script is not full ECMAScript. It has no functions, classes, modules, promises, event loop, workers, JIT, WebAssembly or full browser bindings. Only a restricted inline-script subset is executed. External scripts remain disabled.
- Servo supplies its own HTTP(S) loading stack for web pages. Lucid's former bounded HTTP loader remains for internal prototype pages; Lucid still needs a reviewed network policy and comprehensive request/redirect tests around the Servo embedder.
- Images are limited to selected raster formats and size caps. SVG, canvas, full image selection and modern graphics APIs are not implemented.
- Ad/tracker protection is initial network filtering, not a complete uBlock Origin replacement. Cosmetic filtering, scriptlet injection, robust per-site exceptions and full resource interception are still incomplete.
- The origin and CORS primitives are not yet wired to script fetches, storage or the resource API. Cookies, local/session storage, IndexedDB, Cache API and service workers are not implemented.
- Servo features such as WebGL/WebGPU depend on enabled build/runtime features and still require real-device validation; media playback and a shared GPU compositor are not fully integrated into Lucid.
- Extensions, Chrome/Firefox extension compatibility, DevTools, PDF viewer, printing, password manager, autofill, passkeys and full accessibility support are not implemented.
- There is no production-grade renderer process isolation, site isolation or Windows sandbox yet.

## Security warning

Servo currently renders untrusted web content in-process in Lucid through a GPU-backed offscreen context. Servo's own web platform and networking stack are used, but this initial embedder does not establish a hardened renderer process or Windows sandbox. Temporary storage and a disabled disk HTTP cache prevent persistent Servo site data by default, but storage partitioning, permissions, crash containment, network policy, fuzzing and independent security review still require validation.

Do not use experimental Lucid builds for sensitive accounts, payments or security-critical browsing.

## Next engineering gates

1. Stabilize the independent navigation/resource pipeline and automated test harness.
2. Implement a real DOM, event model and interoperable HTML tree construction.
3. Expand CSS parsing, cascade, text shaping and standards-based layout.
4. Grow Lucid Script toward ECMAScript compatibility and the browser event loop.
5. Build origin-aware networking, cookies and storage.
6. Build renderer/GPU process isolation and a verified Windows sandbox before exposing powerful web APIs.
7. Add media, graphics APIs, extensions, DevTools, accessibility and other browser services.
8. Track Web Platform Tests, Test262, fuzzing, real-site compatibility, performance and security results before claiming parity.
