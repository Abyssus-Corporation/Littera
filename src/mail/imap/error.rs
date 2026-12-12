/// Why talking to the server failed, in terms the UI can explain.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MailError {
    /// The server could not be reached, or the connection dropped.
    Connection(String),
    /// The server's certificate or the TLS handshake was rejected.
    Tls(String),
    /// The server refused the address or password.
    Rejected,
    /// The OS keychain could not be read or written.
    Keychain(String),
    Protocol(String),
}

impl From<imap::Error> for MailError {
    fn from(error: imap::Error) -> Self {
        match error {
            imap::Error::Io(error) => Self::Connection(error.to_string()),
            imap::Error::ConnectionLost => Self::Connection("connection lost".into()),
            other => Self::Protocol(other.to_string()),
        }
    }
}
