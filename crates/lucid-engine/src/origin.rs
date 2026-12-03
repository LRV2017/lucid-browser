//! URL-origin primitives owned by the Lucid web platform.
//!
//! This module is a foundation for Same-Origin Policy, storage partitioning,
//! permissions and mixed-content enforcement. It is intentionally not a complete
//! implementation of the WHATWG origin or secure-context algorithms.

use reqwest::Url;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Origin {
    scheme: String,
    host: String,
    port: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CredentialsMode {
    Omit,
    SameOrigin,
    Include,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CorsError {
    MissingAllowOrigin,
    OriginMismatch,
    WildcardWithCredentials,
    CredentialsNotAllowed,
}

impl fmt::Display for CorsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingAllowOrigin => f.write_str("The response does not permit cross-origin access"),
            Self::OriginMismatch => f.write_str("The response allow-origin value does not match the requesting origin"),
            Self::WildcardWithCredentials => f.write_str("A wildcard allow-origin cannot be used with included credentials"),
            Self::CredentialsNotAllowed => f.write_str("The response did not allow credentials for this origin"),
        }
    }
}

impl std::error::Error for CorsError {}

/// Validate the two response headers needed for the basic CORS response check.
/// This does not implement preflight, exposed headers, redirects, or the complete Fetch algorithm.
pub fn check_cors_response(
    source: &Origin,
    destination: &Origin,
    allow_origin: Option<&str>,
    allow_credentials: Option<&str>,
    credentials_mode: CredentialsMode,
) -> Result<(), CorsError> {
    if source.is_same_origin(destination) {
        return Ok(());
    }

    let include_credentials = credentials_mode == CredentialsMode::Include;
    let allowed_origin = allow_origin.ok_or(CorsError::MissingAllowOrigin)?;

    if allowed_origin == "*" {
        return if include_credentials {
            Err(CorsError::WildcardWithCredentials)
        } else {
            Ok(())
        };
    }

    if allowed_origin != source.serialize() {
        return Err(CorsError::OriginMismatch);
    }

    if include_credentials && allow_credentials != Some("true") {
        return Err(CorsError::CredentialsNotAllowed);
    }

    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OriginError {
    message: String,
}

impl OriginError {
    fn new(message: impl Into<String>) -> Self {
        Self { message: message.into() }
    }

    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for OriginError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for OriginError {}

impl Origin {
    pub fn parse(input: &str) -> Result<Self, OriginError> {
        let url = Url::parse(input)
            .map_err(|error| OriginError::new(format!("Invalid origin URL: {error}")))?;
        Self::from_url(&url)
    }

    pub fn from_url(url: &Url) -> Result<Self, OriginError> {
        let scheme = url.scheme().to_ascii_lowercase();
        if !matches!(scheme.as_str(), "http" | "https") {
            return Err(OriginError::new(format!("Unsupported origin scheme: {scheme}")));
        }

        let host = url
            .host_str()
            .ok_or_else(|| OriginError::new("Origin URL has no host"))?
            .trim_end_matches('.')
            .to_ascii_lowercase();
        if host.is_empty() {
            return Err(OriginError::new("Origin host is empty"));
        }

        let port = url
            .port_or_known_default()
            .ok_or_else(|| OriginError::new("Origin URL has no effective port"))?;

        Ok(Self { scheme, host, port })
    }

    pub fn scheme(&self) -> &str {
        &self.scheme
    }

    pub fn host(&self) -> &str {
        &self.host
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    pub fn is_same_origin(&self, other: &Self) -> bool {
        self == other
    }

    pub fn is_potentially_trustworthy(&self) -> bool {
        self.scheme == "https" || is_loopback_host(&self.host)
    }

    pub fn is_loopback(&self) -> bool {
        is_loopback_host(&self.host)
    }

    pub fn is_mixed_content_destination(&self, destination: &Url) -> bool {
        if self.scheme != "https" || destination.scheme() != "http" {
            return false;
        }

        let Some(host) = destination.host_str() else {
            return true;
        };

        // Loopback origins are treated as potentially trustworthy. This is a
        // pragmatic first-stage rule; the full secure-context algorithm has more
        // nuanced inherited-origin and local-scheme cases.
        !is_loopback_host(&host.trim_end_matches('.').to_ascii_lowercase())
    }

    pub fn serialize(&self) -> String {
        let default_port = match self.scheme.as_str() {
            "http" => 80,
            "https" => 443,
            _ => self.port,
        };
        if self.port == default_port {
            format!("{}://{}", self.scheme, display_host(&self.host))
        } else {
            format!("{}://{}:{}", self.scheme, display_host(&self.host), self.port)
        }
    }
}

fn display_host(host: &str) -> String {
    if host.contains(':') && !host.starts_with('[') {
        format!("[{host}]")
    } else {
        host.to_owned()
    }
}

fn is_loopback_host(host: &str) -> bool {
    if host.eq_ignore_ascii_case("localhost") || host.ends_with(".localhost") {
        return true;
    }

    let address_text = host.trim_start_matches('[').trim_end_matches(']');
    if let Ok(address) = address_text.parse::<std::net::IpAddr>() {
        return address.is_loopback();
    }

    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_ports_and_host_case_are_normalized() {
        let first = Origin::parse("HTTPS://Example.COM/path?q=1").unwrap();
        let second = Origin::parse("https://example.com:443/other").unwrap();
        assert_eq!(first, second);
        assert_eq!(first.serialize(), "https://example.com");
    }

    #[test]
    fn scheme_host_and_non_default_port_are_origin_components() {
        let base = Origin::parse("https://example.com").unwrap();
        assert!(!base.is_same_origin(&Origin::parse("http://example.com").unwrap()));
        assert!(!base.is_same_origin(&Origin::parse("https://sub.example.com").unwrap()));
        assert!(!base.is_same_origin(&Origin::parse("https://example.com:8443").unwrap()));
    }

    #[test]
    fn unsupported_schemes_have_no_tuple_origin() {
        assert!(Origin::parse("file:///C:/secret.txt").is_err());
        assert!(Origin::parse("data:text/plain,hello").is_err());
        assert!(Origin::parse("javascript:alert(1)").is_err());
    }

    #[test]
    fn cors_allows_matching_origin_and_non_credentialed_wildcard() {
        let source = Origin::parse("https://app.example").unwrap();
        let destination = Origin::parse("https://api.example").unwrap();
        assert!(check_cors_response(
            &source,
            &destination,
            Some("https://app.example"),
            None,
            CredentialsMode::Omit,
        ).is_ok());
        assert!(check_cors_response(
            &source,
            &destination,
            Some("*"),
            None,
            CredentialsMode::SameOrigin,
        ).is_ok());
    }

    #[test]
    fn cors_rejects_mismatches_and_credentialed_wildcards() {
        let source = Origin::parse("https://app.example").unwrap();
        let destination = Origin::parse("https://api.example").unwrap();
        assert_eq!(
            check_cors_response(
                &source,
                &destination,
                Some("https://other.example"),
                None,
                CredentialsMode::Omit,
            ),
            Err(CorsError::OriginMismatch),
        );
        assert_eq!(
            check_cors_response(
                &source,
                &destination,
                Some("*"),
                Some("true"),
                CredentialsMode::Include,
            ),
            Err(CorsError::WildcardWithCredentials),
        );
        assert_eq!(
            check_cors_response(
                &source,
                &destination,
                Some("https://app.example"),
                None,
                CredentialsMode::Include,
            ),
            Err(CorsError::CredentialsNotAllowed),
        );
    }

    #[test]
    fn cors_does_not_require_headers_for_same_origin_responses() {
        let source = Origin::parse("https://app.example").unwrap();
        assert!(check_cors_response(
            &source,
            &source,
            None,
            None,
            CredentialsMode::Include,
        ).is_ok());
    }

    #[test]
    fn secure_context_and_loopback_rules_are_explicit() {
        assert!(Origin::parse("https://example.com").unwrap().is_potentially_trustworthy());
        assert!(Origin::parse("http://localhost:3000").unwrap().is_potentially_trustworthy());
        assert!(Origin::parse("http://127.0.0.1").unwrap().is_loopback());
        assert!(!Origin::parse("http://example.com").unwrap().is_potentially_trustworthy());
    }

    #[test]
    fn secure_pages_detect_http_mixed_content_but_allow_loopback_exception() {
        let source = Origin::parse("https://example.com").unwrap();
        assert!(source.is_mixed_content_destination(&Url::parse("http://cdn.example/image.png").unwrap()));
        assert!(!source.is_mixed_content_destination(&Url::parse("https://cdn.example/image.png").unwrap()));
        assert!(!source.is_mixed_content_destination(&Url::parse("http://localhost:3000/dev.js").unwrap()));
    }
}
