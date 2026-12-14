//! Suggesting addresses while a recipient field is typed in.

use crate::mail::models::Address;

const SHOWN: usize = 5;

/// The part of the field still being typed: after the last separator.
fn last(text: &str) -> (&str, &str) {
    let at = text.rfind([',', ';']).map_or(0, |at| at + 1);
    (&text[..at], text[at..].trim_start())
}

/// Contacts matching what is being typed, in the order given.
pub fn suggest<'a>(text: &str, contacts: &'a [Address]) -> Vec<&'a Address> {
    let (done, typing) = last(text);
    let typing = typing.to_lowercase();
    if typing.is_empty() {
        return Vec::new();
    }
    let done = done.to_lowercase();
    contacts
        .iter()
        .filter(|contact| {
            let email = contact.email.to_lowercase();
            let name = contact.name.as_deref().unwrap_or_default().to_lowercase();
            email != typing
                && !done.contains(&email)
                && (email.starts_with(&typing)
                    || name.split_whitespace().any(|word| word.starts_with(&typing)))
        })
        .take(SHOWN)
        .collect()
}

/// The field with what is being typed replaced by `email`, ready for the next one.
pub fn complete(text: &str, email: &str) -> String {
    let (done, _) = last(text);
    let space = if done.is_empty() { "" } else { " " };
    format!("{done}{space}{email}, ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_last_address_is_completed() {
        let contacts = [Address {
            name: Some("Ana Souza".into()),
            email: "ana@example.com".into(),
        }];
        assert_eq!(suggest("bo@x.com, sou", &contacts).len(), 1);
        assert!(suggest("ana@example.com, a", &contacts).is_empty());
        assert!(suggest("bo@x.com, ", &contacts).is_empty());
        assert_eq!(
            complete("bo@x.com, an", "ana@example.com"),
            "bo@x.com, ana@example.com, "
        );
    }
}
