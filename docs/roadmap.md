# Lucid Browser Engineering Roadmap

This is the dependency-ordered plan for an independent browser platform. Lucid must own its page engine and browser services; Chromium, CEF, WebView2, Blink, WebKit and Gecko are not allowed as embedded rendering/runtime dependencies.

## Current implementation status

- [x] Native eframe/egui desktop shell with tabs, workspaces, address/search navigation and Lucid themes.
- [x] HTTP(S) document loading through Lucid's own Rust networking/resource path.
- [x] Shared keep-alive HTTP client, HTTP/2 negotiation, compressed response decoding and bounded parallel CSS/image loading (CI/benchmark verification pending).
- [x] Limited Lucid-owned HTML parser and page document representation.
- [x] Basic CSS subset, vertical layout and native paint operations.
- [x] Bounded raster image loading and linked stylesheet parsing.
- [x] Initial ad/tracker request filtering for requests currently fetched by the prototype.
- [x] Original bounded Lucid Script interpreter prototype with inline execution limits, variables, expressions, conditionals, loops, console logging and document title access.
- [x] Local profile, history, bookmarks, session persistence, downloads and theme modes.
- [ ] Standards-complete HTML/DOM/CSS/ECMAScript engine.
- [ ] Complete browser networking, cookies and origin-scoped storage.
- [ ] Media, GPU compositing and modern graphics APIs.
- [ ] Production-grade sandbox, process isolation and site isolation.
- [ ] Extensions, DevTools, PDF/printing, accessibility and full browser platform APIs.

The checkboxes above describe implemented foundations only. The current renderer is not equivalent to a modern browser and is expected to fail on complex script-heavy sites.

## Phase 1 — Independent runtime and build foundation

- [x] Remove CEF/Chromium browser runtime dependencies and native bootstrap.
- [x] Make the Windows app start the native Lucid executable directly.
- [x] Route all HTTP(S) navigation into the Lucid-owned fetch/parse/layout/paint path.
- [ ] Keep CI free of browser-engine downloads and publish a small standalone artifact.
- [ ] Add dependency inventory, fuzzing harnesses, reproducible engine tests and subsystem-level feature status.

## Phase 2 — HTML, DOM and events

- [x] Add mutable DOM node/document primitives for tree reparenting, cycle checks, attributes, text content and basic ID/tag queries.
- [x] Add standalone event dispatch with capture/target/bubble phases, once/removal/cancellation/propagation controls and event-target ancestry linked to DOM node ancestry.
- [ ] WHATWG HTML tokenizer and tree builder, including implied end tags, foster parenting, adoption agency, templates and foreign content.
- [ ] Live DOM nodes, collections, attributes, text mutation and document lifecycle.
- [ ] Web IDL bindings, EventTarget, capturing/bubbling, focus, input, keyboard and pointer event dispatch.
- [ ] Shadow DOM, custom elements, MutationObserver, ResizeObserver and IntersectionObserver.
- [ ] Forms, validation, selection, iframe/browsing-context isolation and structured clone.
- [ ] Continuously run relevant HTML/DOM Web Platform Tests and report failures.

## Phase 3 — CSS, text and layout

- [ ] CSS Syntax tokenizer/parser, CSSOM, selectors, specificity, cascade layers and computed values.
- [ ] Inheritance, custom properties, media queries, container queries and responsive values.
- [ ] Block/inline formatting, line boxes, bidi, Unicode line breaking, font fallback and HarfBuzz shaping.
- [ ] Flexbox, Grid, tables, floats, positioning, transforms, overflow, stacking and fragmentation.
- [ ] SVG styling, pseudo-elements, transitions, animations and visual effects.
- [ ] Reftests and screenshot comparisons across viewport sizes, fonts, scale factors and color schemes.

## Phase 4 — Lucid Script / ECMAScript runtime

- [x] Create the isolated lucid-script crate with explicit source/token/step/depth limits and no filesystem/network/process host access.
- [x] Implement prototype variables, literals, arithmetic, comparisons, boolean operations, if/else, while, console logging and document title.
- [ ] Complete ECMAScript parsing, AST/bytecode, lexical environments, functions, closures, prototypes, classes, exceptions and modules.
- [ ] Implement a garbage-collected heap and deterministic execution/memory limits.
- [ ] Implement the HTML event loop, tasks, microtasks, Promises, timers and requestAnimationFrame.
- [ ] Implement DOM bindings, script loading/execution order, modules, import maps and CSP enforcement.
- [ ] Build workers, WebAssembly, SharedArrayBuffer and Atomics behind secure cross-origin isolation.
- [ ] Track ECMAScript compliance with Test262; the current interpreter must never be labeled full JavaScript.

## Phase 5 — Networking and storage

- [x] Add tuple-origin parsing, same-origin comparison, basic potentially-trustworthy checks and a limited CORS response-header decision helper.
- [x] Add a first active mixed-content subresource check for HTTPS documents.
- [ ] Centralize all fetches through the Lucid network service and one origin-aware request policy.
- [x] HTTP/1.1 keep-alive pooling, HTTP/2 negotiation and gzip/Brotli response decoding.
- [ ] HTTP/3/QUIC, cache directives, ETag revalidation and cache eviction.
- [ ] TLS verification, HSTS, certificate UX, system/PAC/SOCKS proxies and DoH policy.
- [ ] RFC-compatible cookies, SameSite, Secure, HttpOnly and partitioned cookies.
- [ ] localStorage, sessionStorage, IndexedDB, Cache API, Origin Private File System and quota/eviction policy.
- [ ] CORS, CSP, CORP, COOP, COEP, referrer policy and mixed-content enforcement.

## Phase 6 — Graphics and media

- [ ] Retained display list, paint invalidation, layer tree, tiled rasterization and compositor thread.
- [ ] Choose and validate a native GPU backend with device-loss recovery and software fallback.
- [ ] SVG, Canvas 2D, WebGL and WebGPU with security/conformance tests.
- [ ] AVIF/JPEG XL/SVG and responsive image selection, with bounded decoding.
- [ ] Audio/video decode and playback, captions, WebAudio, MSE, WebCodecs and Picture-in-Picture.
- [ ] DRM only if appropriate licensing and platform agreements are secured; do not assume it exists.

## Phase 7 — Browser security and process model

- [ ] Separate browser, renderer, network, GPU and utility processes.
- [ ] Typed/versioned IPC, validation, shared-memory ownership and crash containment.
- [ ] Windows AppContainer/restricted-token sandbox, Job Objects and mitigations, verified in automated tests.
- [ ] Site isolation and origin/process assignment policy.
- [ ] Per-origin permissions, secure downloads, phishing/malware protections and private-profile erasure.
- [ ] Fuzz HTML/CSS/URL/image/script/media/IPC boundaries and complete an independent security review before sensitive use.

## Phase 8 — Browser ecosystem

- [ ] DevTools Elements, Console, Sources, Network, Performance, Memory and Application panels.
- [ ] Documented Lucid extension API, isolated execution, permission model and signed package updates.
- [ ] Chrome/Firefox WebExtensions API compatibility only after real API and extension test suites pass.
- [ ] PDF viewer, print/Save as PDF, accessibility tree, UI Automation and screen-reader support.
- [ ] Password manager, autofill, WebAuthn/passkeys and secure profile handling.
- [ ] Translation, reader mode, screenshot/capture tools and media session controls.

## Phase 9 — Compatibility and release

- [ ] Web Platform Tests coverage and published pass/fail matrix.
- [ ] Test262, WebGL/WebGPU and media conformance results.
- [ ] Compatibility tests for representative real sites and workflows.
- [ ] Benchmarks for startup, navigation, parse, script, layout, paint, memory, CPU/GPU and power.
- [ ] Crash recovery, long-running reliability, accessibility review and signed update/rollback.
- [ ] Release only after security gates, platform compatibility and independent review are complete.

## Quality policy

A user-interface control is not proof that a browser capability exists. Every advertised feature needs implementation, edge-case tests, security review and documented platform coverage. A successful compile is necessary but not sufficient. Lucid's independence is a hard architecture constraint; low-level libraries are acceptable, but embedded browser engines are not.
