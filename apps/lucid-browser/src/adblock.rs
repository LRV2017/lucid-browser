//! Network ad and tracker filtering for requests made by the independent Lucid browser.
//!
//! The filter-list parser is the general-purpose adblock-rust library. Lucid owns request
//! discovery, policy, interception and the integration with its own resource-loading path.
//! Cosmetic filtering and scriptlet injection are separate, not-yet-implemented features.

use adblock::{Engine, FilterSet, lists::ParseOptions, request::Request as AdBlockRequest};
use std::{
    collections::BTreeMap,
    fs,
    io::Read,
    path::PathBuf,
    sync::{
        Arc, RwLock,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    thread,
    time::Duration,
};

const MAX_FILTER_LIST_BYTES: u64 = 16 * 1024 * 1024;

const BUILTIN_FILTERS: &str = r#"
||doubleclick.net^
||googlesyndication.com^
||googleadservices.com^
||adservice.google.com^
||adnxs.com^
||amazon-adsystem.com^
||adsrvr.org^
||taboola.com^
||outbrain.com^
||scorecardresearch.com^
||criteo.com^
||adform.net^
||adroll.com^
||rubiconproject.com^
||openx.net^
||pubmatic.com^
||smartadserver.com^
||yieldmo.com^
||casalemedia.com^
||quantserve.com^
||bluekai.com^
||demdex.net^
||rlcdn.com^
||sharethrough.com^
||tracking-server.com^
||analytics.yahoo.com^
"#;

// These are the network lists used for the normal EasyList/uBlock-style baseline.
// Cosmetic selectors are parsed by adblock-rust but are not yet injected into pages.
const FILTER_LISTS: [(&str, &str); 8] = [
    ("easylist.txt", "https://easylist.to/easylist/easylist.txt"),
    ("easyprivacy.txt", "https://easylist.to/easylist/easyprivacy.txt"),
    ("ublock-filters.txt", "https://raw.githubusercontent.com/uBlockOrigin/uAssets/master/filters/filters.txt"),
    ("ublock-privacy.txt", "https://raw.githubusercontent.com/uBlockOrigin/uAssets/master/filters/privacy.txt"),
    ("ublock-badware.txt", "https://raw.githubusercontent.com/uBlockOrigin/uAssets/master/filters/badware.txt"),
    ("ublock-unbreak.txt", "https://raw.githubusercontent.com/uBlockOrigin/uAssets/master/filters/unbreak.txt"),
    ("ublock-quick-fixes.txt", "https://raw.githubusercontent.com/uBlockOrigin/uAssets/master/filters/quick-fixes.txt"),
    ("ublock-resource-abuse.txt", "https://raw.githubusercontent.com/uBlockOrigin/uAssets/master/filters/resource-abuse.txt"),
];

#[derive(Clone)]
pub struct AdBlockService {
    engine: Arc<RwLock<Arc<Engine>>>,
    enabled: Arc<AtomicBool>,
    blocked: Arc<AtomicU64>,
    active_filter_lists: Arc<AtomicU64>,
    filter_lists_ready: Arc<AtomicBool>,
}

impl AdBlockService {
    pub fn new() -> Self {
        let service = Self {
            engine: Arc::new(RwLock::new(Arc::new(build_engine(&[])))),
            enabled: Arc::new(AtomicBool::new(true)),
            blocked: Arc::new(AtomicU64::new(0)),
            active_filter_lists: Arc::new(AtomicU64::new(0)),
            filter_lists_ready: Arc::new(AtomicBool::new(false)),
        };

        // Activate cached lists before doing any network I/O. A slow or offline list server
        // must not leave a returning user on the small built-in fallback rules.
        let updater = service.clone();
        thread::spawn(move || {
            let cache_dir = filter_cache_directory();
            let _ = fs::create_dir_all(&cache_dir);

            let mut lists = BTreeMap::new();
            for (file_name, _) in FILTER_LISTS {
                let cached_path = cache_dir.join(file_name);
                if let Ok(cached) = fs::read_to_string(&cached_path) {
                    if is_valid_filter_list(&cached) {
                        lists.insert(file_name.to_owned(), cached);
                    }
                }
            }

            if !lists.is_empty() {
                install_filter_lists(&updater, &lists);
                updater.filter_lists_ready.store(true, Ordering::Relaxed);
            }

            // Fetch every source concurrently. Cached versions remain active until a fresh,
            // non-empty text list has been downloaded and validated.
            let client = reqwest::blocking::Client::builder()
                .user_agent("LucidBrowser/0.0.3 (built-in content blocker)")
                .connect_timeout(Duration::from_secs(8))
                .timeout(Duration::from_secs(20))
                .build();

            if let Ok(client) = client {
                let jobs = FILTER_LISTS
                    .iter()
                    .map(|(file_name, url)| {
                        let file_name = (*file_name).to_owned();
                        let url = (*url).to_owned();
                        let client = client.clone();
                        let cache_dir = cache_dir.clone();

                        thread::spawn(move || -> Option<(String, String)> {
                            let response = client
                                .get(&url)
                                .send()
                                .ok()?
                                .error_for_status()
                                .ok()?;

                            if response
                                .content_length()
                                .is_some_and(|length| length > MAX_FILTER_LIST_BYTES)
                            {
                                return None;
                            }

                            let mut bytes = Vec::new();
                            let mut limited_reader = response.take(MAX_FILTER_LIST_BYTES + 1);
                            limited_reader.read_to_end(&mut bytes).ok()?;
                            if bytes.len() as u64 > MAX_FILTER_LIST_BYTES {
                                return None;
                            }

                            let text = String::from_utf8(bytes).ok()?;
                            if !is_valid_filter_list(&text) {
                                return None;
                            }

                            // Keep the previous cache intact unless the replacement is usable.
                            let _ = fs::write(cache_dir.join(&file_name), &text);
                            Some((file_name, text))
                        })
                    })
                    .collect::<Vec<_>>();

                let mut refreshed_any = false;
                for job in jobs {
                    if let Ok(Some((file_name, text))) = job.join() {
                        lists.insert(file_name, text);
                        refreshed_any = true;
                    }
                }

                if refreshed_any {
                    install_filter_lists(&updater, &lists);
                }
            }

            // A zero count means that online lists were unavailable and only the built-in
            // fallback rules are active. The settings screen makes that state visible.
            updater.filter_lists_ready.store(true, Ordering::Relaxed);
        });

        service
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled.load(Ordering::Relaxed)
    }

    pub fn set_enabled(&self, enabled: bool) {
        self.enabled.store(enabled, Ordering::Relaxed);
    }

    pub fn blocked_count(&self) -> u64 {
        self.blocked.load(Ordering::Relaxed)
    }

    pub fn active_filter_list_count(&self) -> u64 {
        self.active_filter_lists.load(Ordering::Relaxed)
    }

    pub fn filter_lists_ready(&self) -> bool {
        self.filter_lists_ready.load(Ordering::Relaxed)
    }

    pub fn should_block(&self, url: &str, source_url: &str, request_type: &str, method: &str) -> bool {
        if !self.is_enabled() || !(url.starts_with("http://") || url.starts_with("https://")) {
            return false;
        }

        // An unknown initiator must not be treated as the requested resource itself. That
        // mistake marks unknown third-party requests as first-party and skips $third-party
        // rules. A top-level navigation with no initiator is the one safe same-site fallback.
        let source = if source_url.trim().is_empty()
            && matches!(request_type, "main_frame" | "document")
        {
            url
        } else {
            source_url
        };

        let Ok(request) = AdBlockRequest::new(url, source, request_type, method) else {
            return false;
        };

        let blocked = self
            .engine
            .read()
            .map(|engine| engine.check_network_request(&request).should_block())
            .unwrap_or(false);

        if blocked {
            self.blocked.fetch_add(1, Ordering::Relaxed);
        }
        blocked
    }
}

impl Default for AdBlockService {
    fn default() -> Self {
        Self::new()
    }
}

fn install_filter_lists(service: &AdBlockService, lists: &BTreeMap<String, String>) {
    let list_texts = lists.values().cloned().collect::<Vec<_>>();
    let replacement = Arc::new(build_engine(&list_texts));
    if let Ok(mut current) = service.engine.write() {
        *current = replacement;
        service
            .active_filter_lists
            .store(lists.len() as u64, Ordering::Relaxed);
    }
}

fn is_valid_filter_list(text: &str) -> bool {
    let text = text.trim_start_matches('\u{feff}').trim();
    if text.is_empty() {
        return false;
    }

    let prefix = text.chars().take(32).collect::<String>().to_ascii_lowercase();
    !prefix.starts_with("<!doctype html") && !prefix.starts_with("<html")
}

fn build_engine(lists: &[String]) -> Engine {
    let mut filter_set = FilterSet::new(false);
    filter_set.add_filter_list(BUILTIN_FILTERS.to_owned(), ParseOptions::default());
    for list in lists {
        filter_set.add_filter_list(list.clone(), ParseOptions::default());
    }
    Engine::new_with_filter_set(filter_set)
}

fn filter_cache_directory() -> PathBuf {
    std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("Lucid")
        .join("FilterLists")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_service(filter_lists: &[&str]) -> AdBlockService {
        let lists = filter_lists
            .iter()
            .enumerate()
            .map(|(index, text)| (format!("test-{index}.txt"), (*text).to_owned()))
            .collect::<BTreeMap<_, _>>();

        AdBlockService {
            engine: Arc::new(RwLock::new(Arc::new(build_engine(
                &lists.values().cloned().collect::<Vec<_>>(),
            )))),
            enabled: Arc::new(AtomicBool::new(true)),
            blocked: Arc::new(AtomicU64::new(0)),
            active_filter_lists: Arc::new(AtomicU64::new(lists.len() as u64)),
            filter_lists_ready: Arc::new(AtomicBool::new(true)),
        }
    }

    #[test]
    fn blocks_known_advertising_hosts_but_allows_first_party_content() {
        let service = test_service(&[]);
        assert!(service.should_block(
            "https://doubleclick.net/ads.js",
            "https://example.com/",
            "script",
            "GET",
        ));
        assert!(!service.should_block(
            "https://example.com/app.js",
            "https://example.com/",
            "script",
            "GET",
        ));
        assert_eq!(service.blocked_count(), 1);
    }

    #[test]
    fn unknown_initiator_does_not_turn_third_party_requests_into_first_party() {
        let service = test_service(&["||tracker.example^$third-party"]);

        assert!(service.should_block(
            "https://tracker.example/collect",
            "",
            "xhr",
            "POST",
        ));
        assert!(!service.should_block(
            "https://tracker.example/collect",
            "https://tracker.example/",
            "xhr",
            "POST",
        ));
    }

    #[test]
    fn filter_list_rules_are_loaded_and_exceptions_are_respected() {
        let service = test_service(&[
            "||ads.example^$script\n@@||ads.example/allowed.js$script",
        ]);

        assert!(service.should_block(
            "https://ads.example/banner.js",
            "https://publisher.example/",
            "script",
            "GET",
        ));
        assert!(!service.should_block(
            "https://ads.example/allowed.js",
            "https://publisher.example/",
            "script",
            "GET",
        ));
    }

    #[test]
    fn disabling_the_blocker_allows_requests() {
        let service = test_service(&[]);
        service.set_enabled(false);
        assert!(!service.should_block(
            "https://doubleclick.net/ads.js",
            "https://example.com/",
            "script",
            "GET",
        ));
    }
}
