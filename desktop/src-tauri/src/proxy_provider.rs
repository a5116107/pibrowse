// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright 2026 Bogdan Shapovalov and the Fury authors

//! Bounded, manually requested extraction from the supported provider APIs.
//!
//! Provider hosts and query shapes stay here rather than accepting an arbitrary
//! URL from the webview. Responses are passed to `proxies.importMany` by the
//! command layer, so provider output has exactly one parser and storage path.

use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;

use reqwest::{dns, redirect::Policy, StatusCode, Url};

const MAX_COUNT: u16 = 200;
const MAX_RESPONSE_BYTES: usize = 256 * 1024;
const REQUEST_TIMEOUT: Duration = Duration::from_secs(20);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Provider {
    Proxy1024,
    BestGo,
}

impl Provider {
    fn parse(value: &str) -> Result<Self, ProviderError> {
        match value {
            "1024proxy" => Ok(Self::Proxy1024),
            "bestgo" => Ok(Self::BestGo),
            _ => Err(ProviderError::Input),
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Proxy1024 => "1024Proxy",
            Self::BestGo => "BestGo",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ProviderError {
    Input,
    Network,
    Rejected,
    Response,
}

impl ProviderError {
    pub(crate) fn code(self) -> &'static str {
        match self {
            Self::Input => "pp.providerInput",
            Self::Network => "pp.providerNetwork",
            Self::Rejected => "pp.providerRejected",
            Self::Response => "pp.providerResponse",
        }
    }

    pub(crate) fn message(self) -> &'static str {
        match self {
            Self::Input => "Choose a supported provider, region and batch size.",
            Self::Network => "The provider request did not complete. Check the system proxy and network, then retry.",
            Self::Rejected => "The provider rejected the request. Check its account and extraction settings.",
            Self::Response => "The provider returned an empty, oversized or invalid response.",
        }
    }
}

fn normalized_region(provider: Provider, value: &str) -> Result<String, ProviderError> {
    let value = value.trim();
    if value.eq_ignore_ascii_case("rand") {
        return if provider == Provider::Proxy1024 {
            Ok("Rand".to_owned())
        } else {
            Err(ProviderError::Input)
        };
    }
    if value.len() == 2 && value.bytes().all(|b| b.is_ascii_alphabetic()) {
        return Ok(value.to_ascii_uppercase());
    }
    Err(ProviderError::Input)
}

fn build_url(provider: Provider, region: &str, count: u16) -> Result<Url, ProviderError> {
    if !(1..=MAX_COUNT).contains(&count) {
        return Err(ProviderError::Input);
    }
    let region = normalized_region(provider, region)?;
    let mut url = match provider {
        Provider::Proxy1024 => {
            Url::parse("https://white.1024proxy.com/white/api").map_err(|_| ProviderError::Input)?
        }
        Provider::BestGo => Url::parse("http://global.rrp.bestgo.work:8089/gen")
            .map_err(|_| ProviderError::Input)?,
    };
    let mut query = url.query_pairs_mut();
    match provider {
        Provider::Proxy1024 => {
            query
                .append_pair("region", &region)
                .append_pair("num", &count.to_string())
                .append_pair("time", "10")
                .append_pair("format", "1")
                .append_pair("type", "txt");
        }
        Provider::BestGo => {
            query
                .append_pair("zone", "custom")
                .append_pair("ptype", "1")
                .append_pair("region", &region)
                .append_pair("count", &count.to_string())
                .append_pair("proto", "http")
                .append_pair("stype", "txt")
                .append_pair("sessType", "rotating")
                .append_pair("split", "\\r\\n");
        }
    }
    drop(query);
    Ok(url)
}

pub(crate) fn suggested_prefix(provider: &str, region: &str) -> Result<String, ProviderError> {
    let provider = Provider::parse(provider)?;
    Ok(format!(
        "{} {}",
        provider.label(),
        normalized_region(provider, region)?
    ))
}

fn append_chunk(body: &mut Vec<u8>, chunk: &[u8]) -> Result<(), ProviderError> {
    if body.len().saturating_add(chunk.len()) > MAX_RESPONSE_BYTES {
        return Err(ProviderError::Response);
    }
    body.extend_from_slice(chunk);
    Ok(())
}

fn validate_response_text(text: &str, count: u16) -> Result<(), ProviderError> {
    let rows = fury_shared::proxy_list::parse_block(text);
    if rows.is_empty() || rows.len() > count as usize || rows.iter().all(|(_, row)| row.is_err()) {
        return Err(ProviderError::Response);
    }
    Ok(())
}

/// Public provider hosts must never resolve to a local service or metadata
/// address on a direct connection. A configured forwarding proxy owns its
/// resolver; its own address may be local.
fn validate_addresses(addresses: &[SocketAddr]) -> Result<(), ProviderError> {
    let public = |ip: IpAddr| match ip {
        IpAddr::V4(ip) => {
            let n = u32::from(ip);
            let reserved = [
                (0x0000_0000, 8),
                (0x0a00_0000, 8),
                (0x6440_0000, 10),
                (0x7f00_0000, 8),
                (0xa9fe_0000, 16),
                (0xac10_0000, 12),
                (0xc000_0000, 24),
                (0xc000_0200, 24),
                (0xc0a8_0000, 16),
                (0xc612_0000, 15),
                (0xc633_6400, 24),
                (0xcb00_7100, 24),
                (0xe000_0000, 3),
            ];
            !reserved
                .iter()
                .any(|(network, bits)| n & (u32::MAX << (32 - bits)) == *network)
        }
        IpAddr::V6(ip) => {
            let s = ip.segments();
            s[0] & 0xe000 == 0x2000
                && !(s[0] == 0x2001 && (s[1] < 0x200 || s[1] == 0xdb8))
                && s[0] != 0x2002
                && !(s[0] == 0x3fff && s[1] < 0x1000)
        }
    };
    if addresses.is_empty() || addresses.iter().any(|address| !public(address.ip())) {
        return Err(ProviderError::Network);
    }
    Ok(())
}

struct ProviderDns {
    host: String,
}

impl dns::Resolve for ProviderDns {
    fn resolve(&self, name: dns::Name) -> dns::Resolving {
        let provider = name.as_str().eq_ignore_ascii_case(&self.host);
        Box::pin(async move {
            let addresses: Vec<_> = tokio::net::lookup_host((name.as_str(), 0)).await?.collect();
            if provider {
                validate_addresses(&addresses)
                    .map_err(|_| std::io::Error::other("The provider address is not public."))?;
            }
            Ok(Box::new(addresses.into_iter()) as dns::Addrs)
        })
    }
}

fn client_builder(provider_host: &str) -> reqwest::ClientBuilder {
    reqwest::Client::builder()
        // Resolve and validate only the host reqwest actually dials. Resolving
        // the provider first breaks HTTP proxies that resolve it remotely (and
        // fake-IP DNS modes) before their forwarding route is even consulted.
        .dns_resolver(Arc::new(ProviderDns {
            host: provider_host.to_owned(),
        }))
        .connect_timeout(Duration::from_secs(5))
        .timeout(REQUEST_TIMEOUT)
        .redirect(Policy::none())
        // Issuing a second request may consume another proxy from the account.
        .retry(reqwest::retry::never())
        .user_agent(concat!(
            env!("CARGO_PKG_NAME"),
            "/",
            env!("CARGO_PKG_VERSION")
        ))
}

async fn fetch_response(
    client: &reqwest::Client,
    url: Url,
    count: u16,
) -> Result<String, ProviderError> {
    let mut response = client
        .get(url)
        .header(reqwest::header::ACCEPT, "text/plain")
        .send()
        .await
        .map_err(|_| ProviderError::Network)?;

    if response.status() != StatusCode::OK {
        return Err(ProviderError::Rejected);
    }
    if response
        .content_length()
        .is_some_and(|length| length > MAX_RESPONSE_BYTES as u64)
    {
        return Err(ProviderError::Response);
    }

    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| ProviderError::Network)? {
        append_chunk(&mut body, &chunk)?;
    }
    let text = String::from_utf8(body).map_err(|_| ProviderError::Response)?;
    let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
    validate_response_text(&text, count)?;
    Ok(text.to_owned())
}

pub(crate) async fn fetch(
    provider: &str,
    region: &str,
    count: u16,
) -> Result<String, ProviderError> {
    let url = build_url(Provider::parse(provider)?, region, count)?;
    tokio::time::timeout(REQUEST_TIMEOUT, async {
        let host = url.host_str().ok_or(ProviderError::Input)?;
        let client = client_builder(host)
            .build()
            .map_err(|_| ProviderError::Network)?;
        fetch_response(&client, url, count).await
    })
    .await
    .map_err(|_| ProviderError::Network)?
}

#[cfg(test)]
mod tests {
    use super::*;

    fn query(url: &Url, key: &str) -> String {
        url.query_pairs()
            .find_map(|(name, value)| (name == key).then(|| value.into_owned()))
            .expect("query parameter")
    }

    #[test]
    fn templates_use_fixed_provider_hosts_and_expected_parameters() {
        let url = build_url(Provider::Proxy1024, "rand", 8).unwrap();
        assert_eq!(url.scheme(), "https");
        assert_eq!(url.host_str(), Some("white.1024proxy.com"));
        assert_eq!(url.path(), "/white/api");
        assert_eq!(query(&url, "region"), "Rand");
        assert_eq!(query(&url, "num"), "8");
        assert_eq!(query(&url, "time"), "10");
        assert_eq!(query(&url, "format"), "1");
        assert_eq!(query(&url, "type"), "txt");

        let url = build_url(Provider::BestGo, "us", 3).unwrap();
        assert_eq!(url.scheme(), "http");
        assert_eq!(url.host_str(), Some("global.rrp.bestgo.work"));
        assert_eq!(url.port(), Some(8089));
        assert_eq!(url.path(), "/gen");
        assert_eq!(query(&url, "region"), "US");
        assert_eq!(query(&url, "count"), "3");
        assert_eq!(query(&url, "split"), "\\r\\n");
        assert_eq!(query(&url, "sessType"), "rotating");
    }

    #[test]
    fn user_input_cannot_change_the_request_host_or_shape() {
        assert_eq!(
            build_url(Provider::Proxy1024, "US&host=127.0.0.1", 1),
            Err(ProviderError::Input)
        );
        assert_eq!(
            build_url(Provider::BestGo, "U", 1),
            Err(ProviderError::Input)
        );
        assert_eq!(
            build_url(Provider::BestGo, "US", 0),
            Err(ProviderError::Input)
        );
        assert_eq!(
            build_url(Provider::BestGo, "US", 201),
            Err(ProviderError::Input)
        );
        assert_eq!(
            build_url(Provider::BestGo, "Rand", 1),
            Err(ProviderError::Input)
        );
        assert_eq!(
            Provider::parse("https://127.0.0.1"),
            Err(ProviderError::Input)
        );
    }

    #[test]
    fn suggested_names_include_the_provider_and_normalized_region() {
        assert_eq!(suggested_prefix("bestgo", "sg").unwrap(), "BestGo SG");
        assert_eq!(
            suggested_prefix("1024proxy", "rand").unwrap(),
            "1024Proxy Rand"
        );
    }

    #[test]
    fn response_lines_and_body_size_are_bounded() {
        assert_eq!(
            validate_response_text("\n# no proxies\n", 1),
            Err(ProviderError::Response)
        );
        assert_eq!(
            validate_response_text("a:1\nb:2", 1),
            Err(ProviderError::Response)
        );
        assert_eq!(validate_response_text("gw.example:1080\n# note", 1), Ok(()));
        assert_eq!(
            validate_response_text("{\"token\":\"TOKEN\",\"error\":\"expired\"}", 1),
            Err(ProviderError::Response)
        );
        assert_eq!(
            validate_response_text("not a proxy\ngw.example:1080", 2),
            Ok(())
        );

        let mut body = vec![0; MAX_RESPONSE_BYTES];
        assert_eq!(append_chunk(&mut body, b"x"), Err(ProviderError::Response));
        assert_eq!(body.len(), MAX_RESPONSE_BYTES);
    }

    #[test]
    fn provider_dns_rejects_private_metadata_and_mixed_answers() {
        for host in [
            "127.0.0.1",
            "10.0.0.1",
            "172.16.0.1",
            "192.168.0.1",
            "169.254.169.254",
            "100.64.0.1",
            "0.0.0.0",
            "224.0.0.1",
            "255.255.255.255",
            "::1",
            "::",
            "fc00::1",
            "fe80::1",
            "::ffff:127.0.0.1",
            "2001:db8::1",
        ] {
            let blocked = SocketAddr::new(host.parse().unwrap(), 80);
            assert_eq!(
                validate_addresses(&[blocked]),
                Err(ProviderError::Network),
                "{host}"
            );
            let allowed = "1.1.1.1:443".parse().unwrap();
            assert_eq!(
                validate_addresses(&[allowed, blocked]),
                Err(ProviderError::Network),
                "{host}"
            );
        }
        assert_eq!(validate_addresses(&[]), Err(ProviderError::Network));
        assert_eq!(
            validate_addresses(&[
                "1.1.1.1:443".parse().unwrap(),
                "[2606:4700:4700::1111]:443".parse().unwrap()
            ]),
            Ok(())
        );
    }

    /// An actual local HTTP forwarding proxy exercises request routing and the
    /// production response reader without issuing chargeable provider requests.
    async fn proxy_fixture(
        response: Vec<u8>,
        delay: Duration,
    ) -> (reqwest::Client, tokio::task::JoinHandle<String>) {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let task = tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.unwrap();
            let mut request = Vec::new();
            loop {
                let mut byte = [0];
                stream.read_exact(&mut byte).await.unwrap();
                request.push(byte[0]);
                if request.ends_with(b"\r\n\r\n") {
                    break;
                }
                assert!(request.len() < 8192);
            }
            tokio::time::sleep(delay).await;
            let _ = stream.write_all(&response).await;
            String::from_utf8(request).unwrap()
        });
        let client = client_builder("localhost")
            .proxy(reqwest::Proxy::all(format!("http://{address}")).unwrap())
            .timeout(Duration::from_secs(2))
            .build()
            .unwrap();
        (client, task)
    }

    fn http_response(body: &[u8]) -> Vec<u8> {
        let mut response = format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            body.len()
        )
        .into_bytes();
        response.extend_from_slice(body);
        response
    }

    #[tokio::test]
    async fn configured_forwarding_proxy_can_resolve_the_provider_remotely() {
        // Direct DNS would resolve localhost to a private address and reject
        // it. Forwarding must reach the configured proxy without that lookup.
        let (client, task) = proxy_fixture(http_response(b"gw.example:1080"), Duration::ZERO).await;
        assert_eq!(
            fetch_response(&client, Url::parse("http://localhost:8089/gen").unwrap(), 1).await,
            Ok("gw.example:1080".to_owned())
        );
        assert!(task
            .await
            .unwrap()
            .starts_with("GET http://localhost:8089/gen "));
    }

    #[tokio::test]
    async fn direct_provider_resolution_rejects_a_private_destination() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = Url::parse(&format!(
            "http://localhost:{}/gen",
            listener.local_addr().unwrap().port()
        ))
        .unwrap();
        let client = client_builder("localhost").no_proxy().build().unwrap();
        assert_eq!(
            fetch_response(&client, url, 1).await,
            Err(ProviderError::Network)
        );
        assert!(
            tokio::time::timeout(Duration::from_millis(100), listener.accept())
                .await
                .is_err()
        );
    }

    #[tokio::test]
    async fn https_extraction_uses_connect_and_redacts_proxy_errors() {
        let (client, task) = proxy_fixture(
            b"HTTP/1.1 407 Proxy Authentication Required\r\nContent-Length: 5\r\nConnection: close\r\n\r\nTOKEN".to_vec(),
            Duration::ZERO,
        ).await;
        let error = fetch_response(&client, build_url(Provider::Proxy1024, "US", 1).unwrap(), 1)
            .await
            .unwrap_err();
        assert_eq!(error, ProviderError::Network);
        assert!(!error.message().contains("TOKEN"));
        let request = task.await.unwrap();
        assert!(request.starts_with("CONNECT white.1024proxy.com:443 "));
        assert!(!request.contains("region="));
    }

    #[tokio::test]
    async fn http_extraction_uses_the_proxy_and_keeps_partial_lines_for_the_shared_importer() {
        let body = "\u{feff}gw.example:1080:USER:PASS\r\ninvalid entry\r\n";
        let (client, task) = proxy_fixture(http_response(body.as_bytes()), Duration::ZERO).await;
        let text = fetch_response(&client, build_url(Provider::BestGo, "US", 2).unwrap(), 2)
            .await
            .unwrap();
        let rows = fury_shared::proxy_list::parse_block(&text);
        assert_eq!(rows.len(), 2);
        assert_eq!(
            rows[0].1.as_ref().unwrap().password.as_deref(),
            Some("PASS")
        );
        assert!(rows[1].1.is_err());
        let request = task.await.unwrap();
        assert!(request.starts_with("GET http://global.rrp.bestgo.work:8089/gen?"));
        assert!(request.contains("region=US&count=2"));
        assert!(!request.contains("USER"));
        assert!(!request.contains("PASS"));
    }

    #[tokio::test]
    async fn redirects_and_provider_failures_are_not_followed_or_returned_as_secrets() {
        for response in [
            b"HTTP/1.1 302 Found\r\nLocation: http://127.0.0.1/TOKEN\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_vec(),
            b"HTTP/1.1 407 Proxy Authentication Required\r\nContent-Length: 5\r\nConnection: close\r\n\r\nTOKEN".to_vec(),
            b"HTTP/1.1 503 Service Unavailable\r\nContent-Length: 5\r\nConnection: close\r\n\r\nTOKEN".to_vec(),
        ] {
            let (client, task) = proxy_fixture(response, Duration::ZERO).await;
            let error = fetch_response(&client, build_url(Provider::BestGo, "US", 1).unwrap(), 1).await.unwrap_err();
            assert_eq!(error, ProviderError::Rejected);
            assert!(!error.message().contains("TOKEN"));
            assert!(!error.message().contains("127.0.0.1"));
            task.await.unwrap();
        }
    }

    #[tokio::test]
    async fn http_body_limits_and_invalid_encoding_fail_before_import() {
        let excessive = vec![b'x'; MAX_RESPONSE_BYTES + 1];
        let responses = [
            http_response(&excessive),
            [
                b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n"
                    .to_vec(),
                format!("{:x}\r\n", excessive.len()).into_bytes(),
                excessive.clone(),
                b"\r\n0\r\n\r\n".to_vec(),
            ]
            .concat(),
            http_response(&[0xff]),
            http_response(b"# no entries"),
            http_response(b"<html>TOKEN</html>"),
        ];
        for response in responses {
            let (client, task) = proxy_fixture(response, Duration::ZERO).await;
            assert_eq!(
                fetch_response(&client, build_url(Provider::BestGo, "US", 1).unwrap(), 1).await,
                Err(ProviderError::Response)
            );
            task.await.unwrap();
        }
    }

    #[tokio::test]
    async fn stalled_provider_request_returns_a_bounded_error() {
        let (client, task) =
            proxy_fixture(http_response(b"gw.example:1080"), Duration::from_secs(10)).await;
        let result = tokio::time::timeout(
            Duration::from_secs(4),
            fetch_response(&client, build_url(Provider::BestGo, "US", 1).unwrap(), 1),
        )
        .await;
        task.abort();
        assert!(task.await.unwrap_err().is_cancelled());
        assert_eq!(result.unwrap(), Err(ProviderError::Network));
    }
}
