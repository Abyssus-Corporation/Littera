use std::{
    io::{Read, Write},
    net::{TcpStream, ToSocketAddrs},
    time::Duration,
};

use native_tls::{TlsConnector, TlsStream};

use super::MailError;
use crate::mail::models::ImapSettings;

pub type ImapSession = imap::Session<TlsStream<TcpStream>>;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(15);
const IO_TIMEOUT: Duration = Duration::from_secs(60);

/// Opens a TLS connection (certificate verified) and logs in.
/// There is deliberately no plaintext fallback.
pub fn connect(
    settings: &ImapSettings,
    user: &str,
    password: &str,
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
    tcp.set_write_timeout(Some(IO_TIMEOUT)).map_err(connection)?;

    let tls = TlsConnector::new()
        .map_err(|error| MailError::Tls(error.to_string()))?
        .connect(&settings.host, tcp)
        .map_err(|error| MailError::Tls(error.to_string()))?;

    let mut client = imap::Client::new(tls);
    client.read_greeting()?;
    login(client, user, password)
}

pub(super) fn login<T: Read + Write>(
    client: imap::Client<T>,
    user: &str,
    password: &str,
) -> Result<imap::Session<T>, MailError> {
    client
        .login(user, password)
        .map_err(|(error, _)| match error {
            imap::Error::No(_) | imap::Error::Bad(_) => MailError::Rejected,
            other => other.into(),
        })
}
