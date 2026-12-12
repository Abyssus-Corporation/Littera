use super::models::Message;

/// Placeholder data until IMAP is wired in. Remove with the first real account.
pub fn sample_messages() -> Vec<Message> {
    let m = |id, name: &str, email: &str, subject: &str, preview: &str, received: &str, unread| {
        Message {
            id,
            sender_name: name.into(),
            sender_email: email.into(),
            subject: subject.into(),
            preview: preview.into(),
            body: format!(
                "{preview}\n\nThis is placeholder content for the reading pane. The real message body will be rendered here once accounts and IMAP are connected.\n\nBest regards,\n{name}"
            ),
            received: received.into(),
            unread,
            html: None,
        }
    };

    let mut messages = vec![
        m(1, "Helena Marques", "helena@atelier.example", "Quarterly review agenda", "Attaching the agenda for Thursday. Let me know if anything should be added before we circulate it.", "9:41", true),
        m(2, "Theo Lindqvist", "theo@northwind.example", "Re: Contract draft v3", "Thanks for the quick turnaround. Legal has signed off on the revised terms, so we can proceed.", "8:15", true),
        m(3, "Marta Oliveira", "marta@studio.example", "Invoice #2041", "Your invoice for November is ready. The payment window closes on the 20th.", "Yesterday", false),
        m(4, "Anselm Koch", "anselm@koch.example", "Dinner on Saturday?", "We booked the table for eight. Would you rather meet at the restaurant or have a drink first?", "Yesterday", false),
        m(5, "Ines Carvalho", "ines@gallery.example", "Opening night guest list", "Final numbers are in. Seventy confirmed so far, and a handful of maybes still outstanding.", "Mon", false),
        m(6, "Rafael Duarte", "rafael@workshop.example", "Photos from the workshop", "Sharing the full set from last week. The ones from the terrace came out especially well.", "Mon", false),
    ];

    // One HTML message, to exercise the renderer with a typical table layout.
    messages[0].html = Some(include_str!("sample_newsletter.html").into());
    messages
}
