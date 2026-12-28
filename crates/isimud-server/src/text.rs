//! Where things are, as editors say it: lines and UTF-16 units, both from 0, and URIs.

use std::path::{Path, PathBuf};

use isimud_driver::{Edit, json::Json};

/// The byte at a place of a text. A place after the end of its line is at that end.
pub fn offset(text: &str, position: &Json) -> Option<usize> {
    let line = position.get("line").count()?;
    let character = position.get("character").count()?;
    let mut start = 0;
    for _ in 0..line {
        start += text[start..].find('\n')? + 1;
    }
    let mut units = 0;
    for (at, c) in text[start..].char_indices() {
        if units >= character || c == '\n' {
            return Some(start + at);
        }
        units += c.len_utf16();
    }
    Some(text.len())
}

pub fn position(text: &str, offset: usize) -> Json {
    let before = &text[..offset];
    let line = before.matches('\n').count();
    let start = before.rfind('\n').map_or(0, |at| at + 1);
    let character = before[start..].chars().map(char::len_utf16).sum::<usize>();
    Json::object([("line", line.into()), ("character", character.into())])
}

pub fn range(text: &str, start: usize, end: usize) -> Json {
    Json::object([
        ("start", position(text, start)),
        ("end", position(text, end)),
    ])
}

/// How to change a text.
pub fn edit(text: &str, edit: &Edit) -> Json {
    Json::object([
        ("range", range(text, edit.start, edit.end)),
        ("newText", edit.text.as_str().into()),
    ])
}

/// An object whose parts are only known when it is made.
pub fn object<'a>(parts: impl IntoIterator<Item = (&'a str, Json)>) -> Json {
    let parts = parts.into_iter();
    Json::Object(
        parts
            .map(|(name, value)| (name.to_string(), value))
            .collect(),
    )
}

/// The line and column of a byte as the compiler counts them: characters, and from 1.
pub fn line_and_column(text: &str, offset: usize) -> (usize, usize) {
    let before = &text[..offset];
    let start = before.rfind('\n').map_or(0, |at| at + 1);
    let line = before.matches('\n').count();
    (line + 1, before[start..].chars().count() + 1)
}

/// The path of a file on the disk. `None` for anything else, such as text without a file.
pub fn path_of(uri: &str) -> Option<PathBuf> {
    let rest = uri.strip_prefix("file://")?;
    let (host, path) = rest.split_at(rest.find('/')?);
    let mut bytes = Vec::new();
    let mut left = path.as_bytes();
    while let [first, after @ ..] = left {
        left = after;
        if *first != b'%' {
            bytes.push(*first);
            continue;
        }
        let digits = std::str::from_utf8(left.get(..2)?).ok()?;
        bytes.push(u8::from_str_radix(digits, 16).ok()?);
        left = &left[2..];
    }
    let path = String::from_utf8(bytes).ok()?;
    if !cfg!(windows) {
        return matches!(host, "" | "localhost").then(|| PathBuf::from(path));
    }
    Some(match host {
        "" | "localhost" => PathBuf::from(path.trim_start_matches('/')),
        _ => PathBuf::from(format!("//{host}{path}")),
    })
}

pub fn uri_of(path: &Path) -> String {
    let mut text = path.to_string_lossy().into_owned();
    if cfg!(windows) {
        text = text.replace('\\', "/");
    }
    let mut uri = "file://".to_string();
    match text.strip_prefix("//") {
        // On another computer, which goes where the host is.
        Some(rest) if cfg!(windows) => text = rest.to_string(),
        _ if !text.starts_with('/') => uri.push('/'),
        _ => {}
    }
    for byte in text.bytes() {
        match byte {
            b'/' | b'-' | b'.' | b'_' | b'~' | b':' => uri.push(char::from(byte)),
            _ if byte.is_ascii_alphanumeric() => uri.push(char::from(byte)),
            _ => uri.push_str(&format!("%{byte:02X}")),
        }
    }
    uri
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn places_count_utf16_units() {
        let text = "a\né🦀x\r\n";
        let place = |line: usize, character: usize| {
            Json::object([("line", line.into()), ("character", character.into())])
        };
        for (line, character, at) in [
            (0, 0, 0),
            (0, 1, 1),
            (1, 0, 2),
            (1, 1, 4),
            (1, 3, 8),
            (2, 0, 11),
        ] {
            assert_eq!(offset(text, &place(line, character)), Some(at));
            assert_eq!(position(text, at), place(line, character));
        }
        // After the end of a line, in the middle of a character, and a line that is not there.
        assert_eq!(offset(text, &place(0, 9)), Some(1));
        assert_eq!(offset(text, &place(1, 2)), Some(8));
        assert_eq!(offset(text, &place(3, 0)), None);
        assert_eq!(offset(text, &Json::Null), None);
        assert_eq!(line_and_column(text, 8), (2, 3));
    }

    #[test]
    #[cfg(not(windows))]
    fn uris_lead_to_files() {
        let path = Path::new("/a b/ç%/x.imud");
        assert_eq!(uri_of(path), "file:///a%20b/%C3%A7%25/x.imud");
        assert_eq!(path_of(&uri_of(path)).as_deref(), Some(path));
        assert_eq!(path_of("file://localhost/a"), Some(PathBuf::from("/a")));
        for uri in [
            "untitled:a",
            "file://other/a",
            "file:///%",
            "file:///%F",
            "file:///%FF",
        ] {
            assert_eq!(path_of(uri), None, "{uri}");
        }
    }

    #[test]
    #[cfg(windows)]
    fn uris_lead_to_files() {
        for (uri, path) in [
            ("file:///C:/a%20b/x.imud", "C:/a b/x.imud"),
            ("file://pc/a/x", "//pc/a/x"),
        ] {
            assert_eq!(path_of(uri), Some(PathBuf::from(path)));
            assert_eq!(uri_of(Path::new(path)), uri);
        }
        assert_eq!(path_of("file:///c%3A/x"), Some(PathBuf::from("c:/x")));
        assert_eq!(uri_of(Path::new(r"C:\a\x")), "file:///C:/a/x");
    }
}
