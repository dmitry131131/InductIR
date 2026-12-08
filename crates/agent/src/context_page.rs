use schemars::JsonSchema;
use serde::Deserialize;

// Limit source bytes independently of provider tokenization. Leave room for a continuation.
pub(crate) const PAGE_BYTES: usize = 12 * 1024;

pub(crate) fn bounded_diagnostic(mut message: String) -> String {
    if message.len() > PAGE_BYTES {
        message.truncate(message.floor_char_boundary(PAGE_BYTES));
        message.push_str("\nDiagnostic truncated. Use get_smt to inspect relevant rules.");
    }

    message
}

#[derive(Default, Deserialize, JsonSchema)]
pub(crate) struct Cursor {
    item: usize,
    byte: usize,
}

pub(crate) fn page(items: impl Iterator<Item = impl AsRef<str>>, cursor: Cursor) -> String {
    let mut output = String::new();
    let mut byte = cursor.byte;

    for (index, item) in items.enumerate().skip(cursor.item) {
        let item = item.as_ref();

        let Some(rest) = item.get(byte..) else {
            return "Invalid cursor. Restart this selection without a cursor.".into();
        };

        let separator = if output.is_empty() { "" } else { "\n" };
        let available = PAGE_BYTES - output.len();

        if separator.len() + rest.len() > available {
            // Keep each definition whole when it fits on a fresh page.
            if output.is_empty() {
                let end = rest.floor_char_boundary(available);
                output.push_str(&rest[..end]);
                byte += end;
            }

            return format!(
                "{output}\nContinue with the same selection and cursor {{\"item\":{index},\"byte\":{byte}}}."
            );
        }

        output.push_str(separator);
        output.push_str(rest);
        byte = 0;
    }

    if output.is_empty() && (cursor.item != 0 || cursor.byte != 0) {
        return "Invalid cursor. Restart this selection without a cursor.".into();
    }

    output.push_str("\nEnd of selection.");
    output
}

pub(crate) fn preview<'a>(names: impl Iterator<Item = &'a str>) -> String {
    let mut preview = String::new();

    for (index, name) in names.enumerate() {
        if index >= 8 || preview.len() + name.len() > 512 {
            preview.push_str(" …");
            break;
        }

        if index > 0 {
            preview.push_str(", ");
        }

        preview.push_str(name);
    }

    preview
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn oversized_utf8_item_resumes_without_losing_source() {
        let source = format!("{}é-tail", "x".repeat(PAGE_BYTES - 1));
        let items = [source.as_str(), "next definition"];
        let first = page(items.into_iter(), Cursor::default());
        let (prefix, continuation) = first
            .split_once("\nContinue with the same selection and cursor ")
            .unwrap();
        let cursor = serde_json::from_str(continuation.trim_end_matches('.')).unwrap();
        let rest = page(items.into_iter(), cursor);

        assert!(prefix.len() <= PAGE_BYTES);
        assert_eq!(
            format!("{prefix}{rest}"),
            format!("{source}\nnext definition\nEnd of selection.")
        );
    }
}
