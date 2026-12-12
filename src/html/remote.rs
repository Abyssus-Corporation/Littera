//! Downloads the images a message points at. Only used once the user asks for them.
//!
//! HTTPS only, no cookies or referrer, never to local addresses, with size and count limits.

use std::{
    collections::HashMap,
    net::IpAddr,
    sync::{Arc, LazyLock, Mutex},
    thread,
    time::Duration,
};

use blitz_traits::net::{Bytes, NetHandler, NetProvider, Request, Url};

const MAX_BYTES: u64 = 8 * 1024 * 1024;
const MAX_REQUESTS: usize = 80;
const PARALLEL: usize = 6;

/// Kept for the session, so resizing the window does not download everything again.
static CACHE: LazyLock<Mutex<HashMap<String, Result<Bytes, String>>>> = LazyLock::new(Mutex::default);

type Pending = (Url, Box<dyn NetHandler>);

/// Queues what the document asks for; [`RemoteImages::fetch_pending`] downloads it.
#[derive(Default)]
pub struct RemoteImages {
    queue: Mutex<Vec<Pending>>,
    requested: Mutex<usize>,
}

impl NetProvider for RemoteImages {
    fn fetch(&self, _doc_id: usize, request: Request, handler: Box<dyn NetHandler>) {
        let (Ok(mut queue), Ok(mut requested)) = (self.queue.lock(), self.requested.lock()) else {
            return;
        };
        if *requested < MAX_REQUESTS {
            *requested += 1;
            queue.push((request.url, handler));
        }
    }
}

impl RemoteImages {
    /// Downloads the queue, blocking. Returns `false` when there was nothing to do.
    pub fn fetch_pending(self: &Arc<Self>) -> bool {
        let pending = self
            .queue
            .lock()
            .map(|mut q| std::mem::take(&mut *q))
            .unwrap_or_default();
        if pending.is_empty() {
            return false;
        }

        let agent: ureq::Agent = ureq::Agent::config_builder()
            .https_only(true)
            .timeout_global(Some(Duration::from_secs(10)))
            .build()
            .into();
        let queue = Mutex::new(pending);
        thread::scope(|scope| {
            for _ in 0..PARALLEL {
                scope.spawn(|| {
                    while let Some((url, handler)) = queue.lock().ok().and_then(|mut q| q.pop()) {
                        let resolved = url.to_string();
                        match download(&agent, &url) {
                            Ok(bytes) => handler.bytes(resolved, bytes),
                            Err(error) => handler.error(resolved, error),
                        }
                    }
                });
            }
        });
        true
    }
}

fn download(agent: &ureq::Agent, url: &Url) -> Result<Bytes, String> {
    let url = original(url);
    if !is_public_https(&url) {
        return Err("blocked address".into());
    }
    if let Some(known) = CACHE.lock().ok().and_then(|c| c.get(url.as_str()).cloned()) {
        return known;
    }

    let result = agent
        .get(url.as_str())
        .call()
        .and_then(|mut response| response.body_mut().with_config().limit(MAX_BYTES).read_to_vec())
        .map(Bytes::from)
        .map_err(|error| error.to_string());
    if let Ok(mut cache) = CACHE.lock() {
        cache.insert(url.to_string(), result.clone());
    }
    result
}

/// Mail forwarded from Proton points images at its authenticated proxy, which keeps the
/// real address in the `Url` parameter.
fn original(url: &Url) -> Url {
    if url.host_str() == Some("mail.proton.me")
        && url.path().ends_with("/images")
        && let Some(inner) = url
            .query_pairs()
            .find(|(key, _)| key == "Url")
            .and_then(|(_, value)| Url::parse(&value).ok())
    {
        return inner;
    }
    url.clone()
}

/// Mail must not be able to make the app reach into the local network.
fn is_public_https(url: &Url) -> bool {
    let Some(host) = url.host_str() else {
        return false;
    };
    let host = host.trim_matches(['[', ']']);
    url.scheme() == "https"
        && host.parse::<IpAddr>().is_err()
        && host.contains('.')
        && !host.ends_with(".local")
        && !host.ends_with(".localhost")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_public_https_is_reachable() {
        let allowed = |url: &str| is_public_https(&Url::parse(url).unwrap());
        assert!(allowed("https://cdn.example.com/a.png"));
        assert!(!allowed("http://cdn.example.com/a.png"));
        assert!(!allowed("https://127.0.0.1/a.png"));
        assert!(!allowed("https://[::1]/a.png"));
        assert!(!allowed("https://localhost/a.png"));
        assert!(!allowed("https://router.local/a.png"));
    }

    #[test]
    fn the_proton_proxy_is_unwrapped() {
        let proxied = Url::parse(
            "https://mail.proton.me/api/core/v4/images?Url=https%3A%2F%2Fcdn.example.com%2Fa.png&UID=x",
        )
        .unwrap();
        assert_eq!(original(&proxied).as_str(), "https://cdn.example.com/a.png");
    }
}
