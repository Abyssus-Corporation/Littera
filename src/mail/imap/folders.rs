//! Listing folders and working out what each one is for.

use std::io::{Read, Write};

use imap_proto::NameAttribute;

use super::MailError;
use crate::mail::models::{Folder, Role};

pub fn list<T: Read + Write>(session: &mut imap::Session<T>) -> Result<Vec<Folder>, MailError> {
    let names = session.list(Some(""), Some("*"))?;
    let listed: Vec<_> = names
        .iter()
        .filter(|name| !name.attributes().contains(&NameAttribute::NoSelect))
        .map(|name| {
            let special = name.attributes().iter().find_map(|a| match a {
                NameAttribute::Sent => Some(Role::Sent),
                NameAttribute::Drafts => Some(Role::Drafts),
                NameAttribute::Archive => Some(Role::Archive),
                NameAttribute::Trash => Some(Role::Trash),
                NameAttribute::Junk => Some(Role::Junk),
                _ => None,
            });
            let all_mail = name.attributes().contains(&NameAttribute::All);
            let label = decode_utf7(match name.delimiter() {
                Some(d) => name.name().rsplit(d).next().unwrap_or(name.name()),
                None => name.name(),
            });
            (name.name().to_string(), label, special, all_mail)
        })
        .collect();

    Ok(assign_roles(listed))
}

/// The server's special-use attributes win; common names fill the gaps.
fn assign_roles(listed: Vec<(String, String, Option<Role>, bool)>) -> Vec<Folder> {
    let mut folders: Vec<Folder> = listed
        .iter()
        .map(|(name, label, special, _)| Folder {
            name: name.clone(),
            label: label.clone(),
            role: if name.eq_ignore_ascii_case("INBOX") {
                Some(Role::Inbox)
            } else {
                *special
            },
        })
        .collect();

    let guesses: [(Role, &[&str]); 5] = [
        (
            Role::Sent,
            &["sent", "sent items", "sent messages", "enviados"],
        ),
        (Role::Drafts, &["drafts", "rascunhos"]),
        (Role::Archive, &["archive", "archives", "arquivo"]),
        (
            Role::Trash,
            &[
                "trash",
                "deleted items",
                "deleted messages",
                "bin",
                "lixeira",
            ],
        ),
        (Role::Junk, &["spam", "junk", "junk email"]),
    ];
    for (role, names) in guesses {
        if folders.iter().any(|f| f.role == Some(role)) {
            continue;
        }
        if let Some(folder) = folders
            .iter_mut()
            .find(|f| f.role.is_none() && names.contains(&f.label.to_lowercase().as_str()))
        {
            folder.role = Some(role);
        }
    }
    // Gmail has no archive folder: archiving leaves the message in "All Mail".
    if !folders.iter().any(|f| f.role == Some(Role::Archive))
        && let Some(index) = listed.iter().position(|(.., all_mail)| *all_mail)
    {
        folders[index].role = Some(Role::Archive);
    }
    folders
}

/// Folder names use IMAP's "modified UTF-7" (RFC 3501 §5.1.3).
fn decode_utf7(name: &str) -> String {
    const ALPHABET: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+,";

    let mut out = String::new();
    let mut rest = name;
    while let Some(start) = rest.find('&') {
        out.push_str(&rest[..start]);
        rest = &rest[start + 1..];
        let Some(end) = rest.find('-') else {
            out.push('&');
            break;
        };
        if end == 0 {
            out.push('&');
        } else {
            let (mut bits, mut count, mut units) = (0u32, 0, Vec::new());
            for c in rest[..end].chars() {
                let Some(value) = ALPHABET.find(c) else {
                    return name.to_string();
                };
                bits = (bits << 6) | value as u32;
                count += 6;
                if count >= 16 {
                    count -= 16;
                    units.push((bits >> count) as u16);
                }
            }
            out.push_str(&String::from_utf16_lossy(&units));
        }
        rest = &rest[end + 1..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_decoded() {
        assert_eq!(decode_utf7("Lixeira"), "Lixeira");
        assert_eq!(decode_utf7("Relat&APM-rios"), "Relatórios");
        assert_eq!(decode_utf7("A &- B"), "A & B");
    }

    #[test]
    fn attributes_win_over_names_and_all_mail_stands_in_for_archive() {
        let folder = |name: &str, role, all| (name.to_string(), name.to_string(), role, all);
        let folders = assign_roles(vec![
            folder("INBOX", None, false),
            folder("Sent", None, false),
            folder("Outgoing", Some(Role::Sent), false),
            folder("Spam", None, false),
            folder("All Mail", None, true),
        ]);
        let roles: Vec<_> = folders.iter().map(|f| f.role).collect();
        assert_eq!(
            roles,
            [
                Some(Role::Inbox),
                None,
                Some(Role::Sent),
                Some(Role::Junk),
                Some(Role::Archive)
            ]
        );
    }
}
