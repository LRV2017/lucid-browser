# Lucid Privacy Policy and Engineering Requirements

This document describes Lucid's local data behavior and the privacy requirements for its Servo embedder. It is an engineering policy, not a claim that all website tracking can be prevented.

## Local data: defaults

- **No product telemetry.** Lucid must not send analytics events, usage statistics, unique installation identifiers, crash dumps, browsing diagnostics or performance measurements to Lucid or third-party analytics services. Process CPU/RAM measurements are displayed locally only.
- **No browsing history.** Visited page URLs and page titles must not be stored in the profile, a history database, a synced account or a recovery log.
- **No search history.** Address-bar search terms must not be retained by Lucid, suggested from previous searches, or written to a local history file.
- **No session URL persistence.** Open-tab URLs and per-tab back/forward stacks are transient process memory. They are not written to disk and are not restored after restart. Back/Forward remains available in the current tab until it is closed.
- **No account or sync service.** Lucid does not require a Lucid account and does not upload profile data.
- **No automatic filter-list update traffic.** At startup, Lucid reads the local filter-list cache and built-in rules only. Downloading remote EasyList/EasyPrivacy/uBlock lists requires the user to press the explicit update control.

The profile may retain user-selected bookmarks, interface preferences, workspace names and other settings. Downloaded files are saved only to the destination selected by the user. Cached filter-list files are stored locally and contain rules, not a record of sites visited.

## Network privacy: what Lucid can and cannot hide

A request to a website necessarily reaches that website. The destination can receive the connection's public IP address, request headers, requested URL, timing and other protocol information. Websites may also use first-party state or browser/device fingerprinting.

Address-bar searches currently use DuckDuckGo over HTTPS. The search query is sent to the search provider so it can return results. Lucid does not save that query locally, but the search provider can receive it and may process it under its own policies.

Lucid's tracker blocker reduces requests matching its active filter rules. It is not a guarantee against every tracker, fingerprinting technique, first-party analytics script or server-side tracking mechanism. Do not describe Lucid as anonymous or claim that all tracking is impossible.

## Filter-list updates

The default startup path is offline with respect to filter-list hosts: it loads cached lists if available and otherwise uses built-in fallback rules. When the user explicitly requests an update, Lucid contacts the configured list hosts directly. Those hosts can see the user's network address and the time of the update, but the update request does not include the URLs or search terms visited in Lucid.

## Servo privacy configuration currently wired

- Servo is initialized with `Opts::temporary_storage = true`, so its disk-backed site data is intended to be temporary across restarts.
- Servo's HTTP disk cache path is left empty. The embedder does not ask Servo to persist an HTTP disk cache.
- Geolocation and WebRTC preferences are explicitly disabled in the current embedder configuration.
- Servo HTTP(S) resource requests pass through Lucid's existing ad/tracker filter service.
- Remote filter-list refresh remains user-initiated; creating the Servo renderer does not start filter-list download traffic.
- Lucid's own history, search-query and open-tab URL fields remain excluded from profile serialization.

These settings are not a complete anti-tracking guarantee. Third-party cookie partitioning, storage behavior across all origins, fingerprinting resistance, permission mediation and the complete lifecycle of all Servo-managed storage still require automated verification. The software rendering/readback path is also an initial embedding architecture, not a security sandbox.

## Verification checklist

- [ ] A profile serialized by Lucid contains no `history` or `session_tabs` fields.
- [ ] Loading a legacy profile drops old history/session URL fields and rewrites the file without them.
- [ ] Closing and reopening Lucid does not restore previously open URLs or search queries.
- [ ] The app performs no analytics, telemetry or crash-upload requests.
- [ ] Starting Lucid does not contact remote filter-list hosts.
- [ ] A manual filter-list update works and the UI discloses the network request.
- [ ] Servo-backed site-data behavior is partitioned and clear-on-exit defaults are verified before release.
