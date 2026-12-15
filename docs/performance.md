# Lucid Engine — Performance Work

## Product boundary

All website parsing, DOM representation, CSS handling, JavaScript execution, layout, painting and browser security policy must remain part of Lucid. This document describes optimizations to Lucid's own pipeline; no embedded browser engine is permitted.

## Current navigation pipeline

```text
Lucid navigation controller
          |
          v
Lucid navigation protection + filter policy
          |
          v
Shared HTTP client / keep-alive connection pool
          |
          +---- document fetch
          |
          +---- bounded parallel stylesheet/image fetches
          |              |
          |              +---- results restored to document order
          |
          v
Lucid HTML parser / page document
          |
          v
Lucid CSS parser / cascade
          |
          v
Lucid layout and paint-operation generation
          |
          v
Lucid native painter
```

## Implemented source-level optimizations

- One process-wide Reqwest blocking client is shared by main-document requests and resource requests. Reusing a client preserves its connection pool instead of rebuilding TLS/HTTP transport for every page.
- The client enables HTTP/2 negotiation and gzip/Brotli decoding through negotiated request features.
- Independent linked stylesheets and raster images are fetched concurrently with a maximum of eight workers.
- Resource results are collected by their original index, preserving document order and CSS cascade order.
- A page-scoped CSS selector index groups rules by ID, class and tag, while attribute-only/other selectors remain in a universal bucket. The full matcher still validates each candidate, and stable specificity sorting preserves the current cascade ordering.
- The page schedules no more than 64 stylesheet/image requests and no more than 32 images. Existing per-resource byte and image-pixel limits remain in place.
- These are code changes, not measured performance claims. Windows CI and representative-site tests must pass before the work is marked verified.

## Benchmarks required before claiming parity

Compare Lucid against Chrome on the same machine, browser version window, network, URL, viewport and cache state. Record at least 10 runs per condition and report median/p75/p95 rather than one best run.

Measure:
- Cold/warm browser startup.
- DNS, connect, TLS and first-byte timings where available.
- DOM content loaded, first contentful paint and largest contentful paint.
- HTML parse time, stylesheet parse/cascade time, layout time and paint submission time.
- Number of resource requests, concurrent request count and total transfer bytes.
- Scroll smoothness, frame time and memory at 1, 5 and 10 open tabs.

Use a local deterministic test server alongside public sites so network variance does not hide renderer regressions. Keep browser caches separate for cold and warm runs. The goal is to find the bottleneck in Lucid's own code, not to tune a synthetic benchmark only.

## Next engine performance gates

1. Add parse/layout/paint phase timings and a repeatable local benchmark harness.
2. Build incremental style/layout invalidation on top of the indexed selector resolver so DOM changes do not require a full-page reparse/re-layout.
3. Add an HTTP cache that respects Cache-Control, Expires, validators, Vary and private-profile boundaries.
4. Implement streaming HTML parsing so the document can progressively build and paint while the response is arriving.
5. Add a real scheduler with request priority, preload, defer/async script handling and cancellation.
6. Add a retained display list, damage tracking, tiled rasterization and a GPU compositor owned by Lucid.
7. Profile the DOM and style engine with large synthetic documents before optimizing allocation hotspots.

## Compatibility and safety gates

Speed improvements cannot bypass web standards or security. Preserve TLS verification, redirect limits, mixed-content checks, origin policy and content-blocking policy. Resource concurrency must remain bounded and cancellation must release workers promptly. Any future persistent cache must isolate profiles and respect no-store/private directives.
