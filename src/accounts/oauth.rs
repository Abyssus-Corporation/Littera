//! Signing in through the provider's own page: the authorization code flow with PKCE,
//! answered on a loopback port. Blocking: background threads only.

use std::{
    collections::HashMap,
    io::{self, BufRead, BufReader, Write},
    net::{TcpListener, TcpStream},
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

use serde::Deserialize;
use sha2::{Digest, Sha256};

use crate::{
    config::oauth_apps::OauthApps,
    mail::models::{AuthKind, ImapSettings},
};

/// How long the person has to finish in the browser.
const PATIENCE: Duration = Duration::from_secs(300);
/// Renew a little before the provider would refuse.
const MARGIN: Duration = Duration::from_secs(120);

struct Provider {
    authorize: &'static str,
    token: &'static str,
    scopes: &'static str,
    /// The loopback host registered for this provider.
    redirect_host: &'static str,
    imap: &'static str,
}

fn provider(kind: AuthKind) -> Option<Provider> {
    match kind {
        AuthKind::Password => None,
        AuthKind::Google => Some(Provider {
            authorize: "https://accounts.google.com/o/oauth2/v2/auth",
            token: "https://oauth2.googleapis.com/token",
            scopes: "openid email profile https://mail.google.com/",
            redirect_host: "127.0.0.1",
            imap: "imap.gmail.com",
        }),
        AuthKind::Microsoft => Some(Provider {
            authorize: "https://login.microsoftonline.com/common/oauth2/v2.0/authorize",
            token: "https://login.microsoftonline.com/common/oauth2/v2.0/token",
            scopes: "openid email profile offline_access \
                     https://outlook.office.com/IMAP.AccessAsUser.All \
                     https://outlook.office.com/SMTP.Send",
            redirect_host: "localhost",
            imap: "outlook.office365.com",
        }),
    }
}

pub fn imap_server(kind: AuthKind) -> Option<ImapSettings> {
    provider(kind).map(|p| ImapSettings {
        host: p.imap.to_string(),
        port: ImapSettings::DEFAULT_PORT,
    })
}

/// The client id and secret for `kind`, if one was configured.
fn client(kind: AuthKind, apps: &OauthApps) -> Option<(&str, &str)> {
    let (id, secret) = match kind {
        AuthKind::Password => return None,
        AuthKind::Google => (&apps.google_id, apps.google_secret.as_str()),
        AuthKind::Microsoft => (&apps.microsoft_id, ""),
    };
    (!id.is_empty()).then_some((id.as_str(), secret))
}

pub fn configured(kind: AuthKind, apps: &OauthApps) -> bool {
    client(kind, apps).is_some()
}

/// Who signed in, and the token that keeps them signed in.
pub struct SignIn {
    pub email: String,
    pub name: String,
    pub refresh_token: String,
}

/// A sign-in waiting for the browser.
pub struct Pending {
    pub url: String,
    kind: AuthKind,
    listener: TcpListener,
    redirect: String,
    verifier: String,
    state: String,
}

pub fn begin(kind: AuthKind, apps: &OauthApps) -> Result<Pending, String> {
    let (Some(provider), Some((id, _))) = (provider(kind), client(kind, apps)) else {
        return Err("no client id is configured for this provider".into());
    };
    let listener = TcpListener::bind("127.0.0.1:0").map_err(text)?;
    let port = listener.local_addr().map_err(text)?.port();
    let redirect = format!("http://{}:{port}", provider.redirect_host);
    let (verifier, state) = (random()?, random()?);
    let challenge = base64url(&Sha256::digest(verifier.as_bytes()));
    let mut url = format!("{}?response_type=code", provider.authorize);
    for (key, value) in [
        ("client_id", id),
        ("redirect_uri", &redirect),
        ("scope", provider.scopes),
        ("state", &state),
        ("code_challenge", &challenge),
        ("code_challenge_method", "S256"),
        ("prompt", "consent"),
        // Google only issues a refresh token when asked for offline access.
        ("access_type", "offline"),
    ] {
        url.push_str(&format!("&{key}={}", encode(value)));
    }
    Ok(Pending {
        url,
        kind,
        listener,
        redirect,
        verifier,
        state,
    })
}

/// Waits for the browser to come back, then trades the code for tokens.
pub fn finish(pending: Pending, apps: &OauthApps, cancel: &AtomicBool) -> Result<SignIn, String> {
    let code = wait_for_code(&pending, cancel)?;
    let tokens = exchange(
        pending.kind,
        apps,
        &[
            ("grant_type", "authorization_code"),
            ("code", &code),
            ("redirect_uri", &pending.redirect),
            ("code_verifier", &pending.verifier),
        ],
    )?;
    let identity = tokens
        .id_token
        .as_deref()
        .and_then(identity)
        .ok_or("the provider did not say who signed in")?;
    Ok(SignIn {
        email: identity.0,
        name: identity.1,
        refresh_token: tokens
            .refresh_token
            .ok_or("the provider did not allow staying signed in")?,
    })
}

#[derive(Deserialize)]
struct Tokens {
    access_token: String,
    refresh_token: Option<String>,
    id_token: Option<String>,
    expires_in: Option<u64>,
}

fn exchange(kind: AuthKind, apps: &OauthApps, fields: &[(&str, &str)]) -> Result<Tokens, String> {
    let (Some(provider), Some((id, secret))) = (provider(kind), client(kind, apps)) else {
        return Err("no client id is configured for this provider".into());
    };
    let mut form = vec![("client_id", id)];
    if !secret.is_empty() {
        form.push(("client_secret", secret));
    }
    form.extend_from_slice(fields);
    let mut response = ureq::post(provider.token).send_form(form).map_err(text)?;
    let body = response.body_mut().read_to_string().map_err(text)?;
    serde_json::from_str(&body).map_err(text)
}

/// A valid access token for the account that holds `refresh_token`, reused while it lasts.
pub fn access_token(
    kind: AuthKind,
    apps: &OauthApps,
    refresh_token: &str,
) -> Result<String, String> {
    static CACHE: Mutex<Option<HashMap<String, (String, Instant)>>> = Mutex::new(None);
    if let Ok(mut cache) = CACHE.lock()
        && let Some((token, until)) = cache.get_or_insert_default().get(refresh_token)
        && *until > Instant::now()
    {
        return Ok(token.clone());
    }
    let tokens = exchange(
        kind,
        apps,
        &[
            ("grant_type", "refresh_token"),
            ("refresh_token", refresh_token),
        ],
    )?;
    let lasts = Duration::from_secs(tokens.expires_in.unwrap_or(3600));
    if let Ok(mut cache) = CACHE.lock() {
        cache.get_or_insert_default().insert(
            refresh_token.to_string(),
            (
                tokens.access_token.clone(),
                Instant::now() + lasts.saturating_sub(MARGIN),
            ),
        );
    }
    Ok(tokens.access_token)
}

fn wait_for_code(pending: &Pending, cancel: &AtomicBool) -> Result<String, String> {
    pending.listener.set_nonblocking(true).map_err(text)?;
    let deadline = Instant::now() + PATIENCE;
    while Instant::now() < deadline && !cancel.load(Ordering::Relaxed) {
        match pending.listener.accept() {
            Ok((stream, _)) => {
                if let Some(answer) = answer(stream, &pending.state) {
                    return answer;
                }
            }
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(100));
            }
            Err(error) => return Err(text(error)),
        }
    }
    Err("the sign-in was not finished".into())
}

/// Reads one request. `None` for anything that is not the provider's redirect.
fn answer(mut stream: TcpStream, state: &str) -> Option<Result<String, String>> {
    stream.set_nonblocking(false).ok()?;
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .ok()?;
    let mut line = String::new();
    BufReader::new(&stream).read_line(&mut line).ok()?;
    let query = line.split_whitespace().nth(1)?.split_once('?')?.1;
    let fields: HashMap<&str, String> = query
        .split('&')
        .filter_map(|pair| pair.split_once('='))
        .map(|(key, value)| (key, decode(value)))
        .collect();
    // Only the page we opened knows the state.
    if fields.get("state").map(String::as_str) != Some(state) {
        return None;
    }
    let result = match fields.get("code") {
        Some(code) => Ok(code.clone()),
        None => Err(fields
            .get("error")
            .cloned()
            .unwrap_or_else(|| "sign-in refused".into())),
    };
    let body = "<!doctype html><meta charset=utf-8><title>Littera</title>\
                <p style=\"font:16px system-ui;margin:3em\">You can close this tab and go back to Littera.";
    let _ = write!(
        stream,
        "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\n\
         Connection: close\r\n\r\n{body}",
        body.len()
    );
    Some(result)
}

/// Email and name from the id token. It came straight from the provider over TLS, so
/// its signature is not checked.
fn identity(id_token: &str) -> Option<(String, String)> {
    let claims: serde_json::Value =
        serde_json::from_slice(&unbase64url(id_token.split('.').nth(1)?)?).ok()?;
    let claim = |name: &str| claims.get(name).and_then(|v| v.as_str());
    let email = claim("email").or_else(|| claim("preferred_username"))?;
    let name = claim("name").unwrap_or(email);
    Some((email.to_string(), name.to_string()))
}

fn text(error: impl std::fmt::Display) -> String {
    error.to_string()
}

fn random() -> Result<String, String> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).map_err(text)?;
    Ok(base64url(&bytes))
}

const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

fn base64url(bytes: &[u8]) -> String {
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let n = chunk
            .iter()
            .enumerate()
            .fold(0u32, |n, (i, b)| n | u32::from(*b) << (16 - 8 * i));
        for i in 0..=chunk.len() {
            out.push(char::from(ALPHABET[(n >> (18 - 6 * i) & 63) as usize]));
        }
    }
    out
}

fn unbase64url(text: &str) -> Option<Vec<u8>> {
    let (mut bits, mut count, mut out) = (0u32, 0, Vec::new());
    for c in text.trim_end_matches('=').bytes() {
        let value = ALPHABET.iter().position(|a| *a == c)?;
        bits = bits << 6 | value as u32;
        count += 6;
        if count >= 8 {
            count -= 8;
            out.push((bits >> count) as u8);
        }
    }
    Some(out)
}

/// Percent-encodes a query value.
fn encode(value: &str) -> String {
    value
        .bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                char::from(b).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

fn decode(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        let hex = (bytes[at] == b'%')
            .then(|| value.get(at + 1..at + 3))
            .flatten()
            .and_then(|pair| u8::from_str_radix(pair, 16).ok());
        match hex {
            Some(byte) => {
                out.push(byte);
                at += 3;
            }
            None => {
                out.push(if bytes[at] == b'+' { b' ' } else { bytes[at] });
                at += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodings_round_trip() {
        for length in 0..10 {
            let bytes: Vec<u8> = (0..length).map(|i: u8| i.wrapping_mul(37)).collect();
            assert_eq!(unbase64url(&base64url(&bytes)), Some(bytes));
        }
        // The example from RFC 7636.
        let verifier = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
        assert_eq!(
            base64url(&Sha256::digest(verifier.as_bytes())),
            "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
        );
        assert_eq!(decode(&encode("a b&c=é/")), "a b&c=é/");
    }

    #[test]
    fn a_browser_answer_needs_the_right_state() {
        let apps = OauthApps {
            google_id: "id".into(),
            ..OauthApps::default()
        };
        let pending = begin(AuthKind::Google, &apps).unwrap();
        let port = pending.listener.local_addr().unwrap().port();
        let state = pending.state.clone();
        let browser = thread::spawn(move || {
            for query in ["code=bad&state=other".into(), format!("code=4%2Fok&state={state}")] {
                let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
                write!(stream, "GET /?{query} HTTP/1.1\r\n\r\n").unwrap();
                let _ = io::copy(&mut stream, &mut io::sink());
            }
        });
        let code = wait_for_code(&pending, &AtomicBool::new(false));
        browser.join().unwrap();
        assert_eq!(code.as_deref(), Ok("4/ok"));
    }
}
