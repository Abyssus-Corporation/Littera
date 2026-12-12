/// A mail message as the UI needs it. Plain data: no UI or protocol types.
#[derive(Clone, Debug)]
pub struct Message {
    pub id: u32,
    pub sender_name: String,
    pub sender_email: String,
    pub subject: String,
    pub preview: String,
    pub body: String,
    /// HTML version of the body, preferred over `body` when present.
    pub html: Option<String>,
    /// Already formatted for display (e.g. "9:41", "Yesterday").
    pub received: String,
    pub unread: bool,
}
