//! Rewrites markup the renderer cannot draw yet.

use std::borrow::Cow;

/// Mail colours text with `color: transparent` over a gradient clipped to the glyphs, which
/// Blitz does not paint: the text disappears. Uses the gradient's first colour instead.
pub fn flatten_gradient_text(html: &str) -> Cow<'_, str> {
    if !html.contains("color:transparent") {
        return Cow::Borrowed(html);
    }

    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(start) = rest.find("style=\"") {
        let value = start + "style=\"".len();
        let Some(length) = rest[value..].find('"') else {
            break;
        };
        out.push_str(&rest[..value]);
        out.push_str(&flatten_style(&rest[value..value + length]));
        rest = &rest[value + length..];
    }
    out.push_str(rest);
    Cow::Owned(out)
}

fn flatten_style(style: &str) -> Cow<'_, str> {
    let is_text_colour = |declaration: &str| {
        declaration.split_once(':').is_some_and(|(name, value)| {
            name.trim() == "color" && value.trim().starts_with("transparent")
        })
    };
    let colour = style
        .split_once("linear-gradient(")
        .and_then(|(_, gradient)| gradient.split_once('#'))
        .map(|(_, hex)| {
            hex.chars()
                .take_while(char::is_ascii_hexdigit)
                .collect::<String>()
        })
        .filter(|hex| !hex.is_empty());

    match colour {
        Some(colour) if style.split(';').any(is_text_colour) => style
            .split(';')
            .filter(|d| !d.contains("linear-gradient("))
            .map(|d| {
                if is_text_colour(d) {
                    format!("color:#{colour}")
                } else {
                    d.to_string()
                }
            })
            .collect::<Vec<_>>()
            .join(";")
            .into(),
        _ => Cow::Borrowed(style),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gradient_text_gets_a_solid_colour() {
        let html = r#"<span style="color:transparent;background:linear-gradient(to right,#F2CE00,#F2CE00);x:1">a</span>"#;
        assert_eq!(
            flatten_gradient_text(html),
            r#"<span style="color:#F2CE00;x:1">a</span>"#
        );
    }

    #[test]
    fn other_styles_are_left_alone() {
        let html = r#"<p style="background-color:transparent;background:linear-gradient(#000,#fff)">"#;
        assert_eq!(flatten_gradient_text(html), html);
    }
}
