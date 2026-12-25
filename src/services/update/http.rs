//! The GitHub client: one GET per call through ureq, with rustls and the operating system's trust store, so a company
//! root certificate works. The rest of the update code reads a `Fetch`, so its tests answer from fixtures. Since v0.17.0.

use std::sync::Arc;
use std::time::Duration;

use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

/// The newest stable release. GitHub leaves prereleases out of it.
pub const LATEST: &str = "https://api.github.com/repos/riipandi/fmc/releases/latest";
/// The newest 100 releases, where the canaries are.
pub const RELEASES: &str = "https://api.github.com/repos/riipandi/fmc/releases?per_page=100";
/// One commit, by sha or tag. Since v0.19.0.
pub const COMMITS: &str = "https://api.github.com/repos/riipandi/fmc/commits";
/// Where a release's archives and checksums are downloaded from; `{tag}` is the release's tag and `{file}` its name.
pub const DOWNLOADS: &str = "https://github.com/riipandi/fmc/releases/download";

const API_PREFIX: &str = "https://api.github.com/";
const CONNECT: Duration = Duration::from_secs(10);
/// The whole call, a download included: the archives are a few megabytes.
const TOTAL: Duration = Duration::from_secs(120);
const JSON_LIMIT: u64 = 8 << 20;
const DOWNLOAD_LIMIT: u64 = 64 << 20;
const RATE_LIMITED: &str = "GitHub refused the request: the limit is 60 requests an hour per address, or per token \
    when GITHUB_TOKEN is set.";

/// Reads a URL's body, as text or as bytes. Since v0.17.0.
pub trait Fetch {
    fn text(&self, url: &str) -> Result<String, String>;
    fn bytes(&self, url: &str) -> Result<Vec<u8>, String>;
}

/// The client. A token from `GITHUB_TOKEN` is sent to the API only, never to a download host. Since v0.17.0.
pub struct Http {
    agent: ureq::Agent,
    token: Option<String>,
}

impl Http {
    /// A client configured from the environment: the token, and ureq's proxy settings (`HTTPS_PROXY`, `NO_PROXY`).
    /// Since v0.17.0.
    pub fn from_env() -> Self {
        let token = std::env::var("GITHUB_TOKEN").ok().filter(|token| !token.is_empty());
        // rustls prefers aws-lc-rs over ring for its post-quantum key exchange, which would add a C library to the build;
        // GitHub's hosts accept ring's groups.
        #[expect(deprecated)]
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let tls = TlsConfig::builder()
            .provider(TlsProvider::Rustls)
            .root_certs(RootCerts::PlatformVerifier)
            // ureq ships without a crypto provider here, so the ring provider this crate enables is passed in.
            .unversioned_rustls_crypto_provider(provider)
            .build();
        let config = ureq::Agent::config_builder()
            .tls_config(tls)
            .timeout_connect(Some(CONNECT))
            .timeout_global(Some(TOTAL))
            // A status is read here, so a 403 can name the rate limit instead of ureq's bare code.
            .http_status_as_error(false)
            .user_agent(concat!("fmc/", env!("CARGO_PKG_VERSION")))
            .build();
        Self { agent: ureq::Agent::new_with_config(config), token }
    }

    fn send(&self, url: &str) -> Result<ureq::http::Response<ureq::Body>, String> {
        let mut request = self.agent.get(url).header("Accept", "application/vnd.github+json");
        if let Some(token) = self.token.as_deref().filter(|_| url.starts_with(API_PREFIX)) {
            request = request.header("Authorization", format!("Bearer {token}"));
        }
        let response = request.call().map_err(|error| format!("Could not reach GitHub: {error}"))?;
        match response.status().as_u16() {
            200 => Ok(response),
            403 => Err(RATE_LIMITED.to_string()),
            status => Err(format!("GitHub answered with status {status}.")),
        }
    }
}

impl Fetch for Http {
    fn text(&self, url: &str) -> Result<String, String> {
        let mut response = self.send(url)?;
        response
            .body_mut()
            .with_config()
            .limit(JSON_LIMIT)
            .read_to_string()
            .map_err(|error| format!("GitHub's answer could not be read: {error}"))
    }

    fn bytes(&self, url: &str) -> Result<Vec<u8>, String> {
        let mut response = self.send(url)?;
        response
            .body_mut()
            .with_config()
            .limit(DOWNLOAD_LIMIT)
            .read_to_vec()
            .map_err(|error| format!("The download could not be read: {error}"))
    }
}
