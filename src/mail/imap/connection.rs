use std::{
    io::{Read, Write},
    net::{TcpStream, ToSocketAddrs},
    time::Duration,
};

use imap::extensions::idle::SetReadTimeout;
use native_tls::{TlsConnector, TlsStream};

use super::MailError;
use crate::{accounts::auth::Secret, mail::models::ImapSettings};

pub type ImapSession = imap::Session<Tls>;

/// The TLS stream, wrapped so that IDLE can set a read timeout on it.
pub struct Tls(TlsStream<TcpStream>);

impl Read for Tls {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        self.0.read(buffer)
    }
}

impl Write for Tls {
    fn write(&mut self, buffer: &[u8]) -> std::io::Result<usize> {
        self.0.write(buffer)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.0.flush()
    }
}

impl SetReadTimeout for Tls {
    fn set_read_timeout(&mut self, timeout: Option<Duration>) -> imap::Result<()> {
        // IDLE clears its timeout with `None`; ordinary commands must keep one.
        Ok(self
            .0
            .get_ref()
            .set_read_timeout(timeout.or(Some(IO_TIMEOUT)))?)
    }
}

const CONNECT_TIMEOUT: Duration = Duration::from_secs(15);
const IO_TIMEOUT: Duration = Duration::from_secs(60);

/// Opens a TLS connection (certificate verified) and logs in.
/// There is deliberately no plaintext fallback.
pub fn connect(
    settings: &ImapSettings,
    user: &str,
    secret: &Secret,
) -> Result<ImapSession, MailError> {
    let connection = |error: std::io::Error| MailError::Connection(error.to_string());

    let addresses = (settings.host.as_str(), settings.port)
        .to_socket_addrs()
        .map_err(connection)?;
    let mut last_error = MailError::Connection("host has no address".into());
    let mut tcp = None;
    for address in addresses {
        match TcpStream::connect_timeout(&address, CONNECT_TIMEOUT) {
            Ok(stream) => {
                tcp = Some(stream);
                break;
            }
            Err(error) => last_error = connection(error),
        }
    }
    let tcp = tcp.ok_or(last_error)?;
    tcp.set_read_timeout(Some(IO_TIMEOUT)).map_err(connection)?;
    tcp.set_write_timeout(Some(IO_TIMEOUT))
        .map_err(connection)?;

    let tls = TlsConnector::new()
        .map_err(|error| MailError::Tls(error.to_string()))?
        .connect(&settings.host, tcp)
        .map_err(|error| MailError::Tls(error.to_string()))?;

    let mut client = imap::Client::new(Tls(tls));
    client.read_greeting()?;
    match secret {
        Secret::Password(password) => login(client, user, password),
        Secret::Token(token) => {
            let proof = XOauth2(format!("user={user}\x01auth=Bearer {token}\x01\x01"));
            client
                .authenticate("XOAUTH2", &proof)
                .map_err(|(error, _)| refused(error))
        }
    }
}

struct XOauth2(String);

impl imap::Authenticator for XOauth2 {
    type Response = String;

    fn process(&self, _: &[u8]) -> Self::Response {
        self.0.clone()
    }
}

fn refused(error: imap::Error) -> MailError {
    match error {
        imap::Error::No(_) | imap::Error::Bad(_) => MailError::Rejected,
        other => other.into(),
    }
}

pub(super) fn login<T: Read + Write>(
    client: imap::Client<T>,
    user: &str,
    password: &str,
) -> Result<imap::Session<T>, MailError> {
    client
        .login(user, password)
        .map_err(|(error, _)| refused(error))
}
