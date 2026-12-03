# Lucid Browser Architecture

## Non-negotiable product boundary

Lucid is an independent browser implementation. The application must not embed or delegate page rendering to Chromium, CEF, Microsoft Edge WebView2, Blink, WebKit or Gecko. Lucid owns its browser shell and page engine.

General-purpose libraries may provide low-level capabilities such as HTTP transport, TLS, serialization, image decoding, GPU abstraction and native windows. These libraries must not replace the browser's HTML, DOM, CSS, JavaScript, layout, navigation, security or rendering implementations.

## Current code boundaries

- `apps/lucid-browser`: native eframe/egui application, tabs, workspaces, navigation UI, profile, bookmarks, history, downloads, appearance, settings and browser service coordination.
- `crates/lucid-engine`: Lucid-owned HTML parser and document representation, CSS subset, resource discovery, layout primitives, paint operation generation, mutable DOM node/document primitives, event propagation and tuple-origin/CORS helpers. None of these modules is standards-complete.
- `crates/lucid-script`: original bounded interpreter prototype. It has a small JavaScript-like syntax and deliberately limited host access. It is not a full ECMAScript engine.
- `apps/lucid-browser/src/adblock.rs`: filter-list lifecycle and request matching.
- `apps/lucid-browser/src/downloads.rs`: user-initiated bounded downloads.
- `apps/lucid-browser/src/persistence.rs`: local profile, history, bookmarks and session data.
- `crates/lucid-engine/src/resource.rs`: HTTP(S) resource fetching and resource discovery.

## Current navigation/rendering path

```text
Lucid native window / tab / address bar
                |
                v
        Lucid navigation controller
                |
                v
       Lucid request / protection layer
                |
                v
    Lucid HTTP(S) resource loading
                |
                v
       Lucid HTML tokenizer / parser
                |
                +------> Lucid Script (restricted inline subset)
                |
                v
        Lucid CSS parsing / cascade
                |
                v
          Lucid layout prototype
                |
                v
         Lucid paint operations
                |
                v
         Native egui painter
```

This is a real independent rendering path, but it is still a prototype. External scripts are not loaded or executed. The current HTML and CSS implementations are limited, and the script interpreter is not ECMAScript-compliant.

## Target process architecture

The intended production model separates privileged browser UI and profile services from site renderers, network services, GPU compositing and utility tasks:

- **Browser process:** windows, tabs, browser chrome, user interaction, profiles and process lifecycle.
- **Renderer process:** per-site HTML, DOM, CSS, script execution, layout and page painting. DOM nodes should own event targets; the current prototype already links their event propagation parent chain, but does not expose event listeners to scripts.
- **Network process:** socket access, TLS, HTTP cache, cookies, request filtering and proxy/DNS policy.
- **GPU process:** compositing, rasterization, WebGL/WebGPU and hardware video decode.
- **Utility processes:** audio, storage, extension execution, crash handling and other isolated work.

The process model requires typed/versioned IPC, strict message validation, memory/resource budgets, crash containment and explicit ownership of shared memory. These target processes are not yet implemented.

## Security boundaries required before general browsing

- Strict URL parsing, safe redirects, TLS verification and safe certificate-error UX.
- Same-Origin Policy, CORS, CSP, CORP/COOP/COEP, mixed-content rules and secure-context policy.
- Origin-keyed cookies/storage, partitioning, quota enforcement and private profiles.
- Sandboxed renderer processes with least privilege, site isolation and tested Windows mitigations.
- Per-origin camera, microphone, location, notification, clipboard and device API permissions.
- Safe download handling, file-type warnings, phishing/malware protection and crash recovery.
- Fuzzing for HTML, CSS, URLs, resource formats, script parsing and IPC; dependency auditing and independent security review.

No sandbox, origin-policy or Chrome/WebView2 security parity claim is valid until implemented and verified with tests. Experimental builds must not be used for sensitive accounts or payments.
