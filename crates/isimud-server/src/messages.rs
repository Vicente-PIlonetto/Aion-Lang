//! Messages as the protocol frames them: a header with the size, an empty line and the content.

use std::io::{self, BufRead, Read, Write};
use std::sync::mpsc::Sender;

use isimud_driver::json::Json;

#[derive(Debug, PartialEq)]
pub enum Incoming {
    Message(Json),
    /// Something of the right size that is not JSON.
    Broken,
    /// There is nothing more to read, or no way to tell where the next message starts.
    End,
}

/// Reads messages until they end.
pub fn read_all(mut input: impl BufRead, sender: &Sender<Incoming>) {
    loop {
        let incoming = read(&mut input).unwrap_or(Incoming::End);
        let is_end = incoming == Incoming::End;
        if sender.send(incoming).is_err() || is_end {
            return;
        }
    }
}

fn read(input: &mut impl BufRead) -> io::Result<Incoming> {
    let mut size = None;
    loop {
        let mut line = String::new();
        if input.read_line(&mut line)? == 0 {
            return Ok(Incoming::End);
        }
        let line = line.trim_end();
        if line.is_empty() {
            break;
        }
        if let Some((name, value)) = line.split_once(':') {
            if name.eq_ignore_ascii_case("content-length") {
                size = value.trim().parse().ok();
            }
        }
    }
    let Some(size) = size else {
        return Ok(Incoming::End);
    };
    // The size may be wrong, so room is only made for what comes.
    let mut content = Vec::new();
    if input.take(size).read_to_end(&mut content)? as u64 != size {
        return Ok(Incoming::End);
    }
    let text = String::from_utf8(content).ok();
    let message = text.and_then(|text| Json::parse(&text));
    Ok(message.map_or(Incoming::Broken, Incoming::Message))
}

pub fn write(output: &mut impl Write, message: &Json) -> io::Result<()> {
    let content = message.to_string();
    write!(output, "Content-Length: {}\r\n\r\n{content}", content.len())?;
    output.flush()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages_are_told_apart() {
        let (sender, receiver) = std::sync::mpsc::channel();
        let text = "Content-Length: 2\r\n\r\n[]content-length:4\r\nOther: x\r\n\r\nnull\
                    Content-Length: 1\r\n\r\n{Content-Length: 99999999999999\r\n\r\n1";
        read_all(text.as_bytes(), &sender);
        let found: Vec<_> = receiver.try_iter().collect();
        let wanted = [
            Incoming::Message(Json::List(Vec::new())),
            Incoming::Message(Json::Null),
            Incoming::Broken,
            Incoming::End,
        ];
        assert_eq!(found, wanted);
        read_all("Other: x\r\n\r\n".as_bytes(), &sender);
        assert_eq!(receiver.try_iter().collect::<Vec<_>>(), [Incoming::End]);
    }
}
