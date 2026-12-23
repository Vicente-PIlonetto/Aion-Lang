//! The language server: tells an editor about AION programs through the Language Server
//! Protocol.
//!
//! One thread reads messages and the other answers them in order. Between messages, it checks
//! the files that are open and reports their errors.

mod answers;
mod documents;
pub mod json;
mod messages;
mod text;

use std::collections::VecDeque;
use std::io::{BufReader, Read, Write};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::time::Duration;

use documents::Documents;
use json::Json;
use messages::Incoming;

/// How long there has to be no message before files are checked. Someone who types would only
/// see errors of words that are not finished.
const QUIET: Duration = Duration::from_millis(200);

const BROKEN: i32 = -32700;
const NOT_NOW: i32 = -32600;
const UNKNOWN: i32 = -32601;
const FAILED: i32 = -32603;
const TOO_EARLY: i32 = -32002;
const CANCELLED: i32 = -32800;

/// What the server has to know about projects.
pub struct Workspace {
    /// The folder that the imports of a file start from, if it is not its own.
    pub root: fn(&Path) -> Option<PathBuf>,
    /// The source files and tests of the project that a file belongs to.
    pub files: fn(&Path) -> Vec<PathBuf>,
}

#[derive(PartialEq)]
enum State {
    Waiting,
    Running,
    ShutDown,
}

/// Answers an editor until it leaves. Returns whether it said goodbye first.
pub fn serve(
    input: impl Read + Send + 'static,
    output: impl Write,
    workspace: Workspace,
) -> std::io::Result<bool> {
    let (sender, incoming) = channel();
    std::thread::Builder::new()
        .name("reader".to_string())
        .spawn(move || messages::read_all(BufReader::new(input), &sender))?;
    let mut server = Server {
        output,
        documents: Documents::new(workspace),
        state: State::Waiting,
        queue: VecDeque::new(),
    };
    loop {
        let message = server.next(&incoming)?;
        if message.get("method").text() == Some("exit") {
            return Ok(server.state == State::ShutDown);
        }
        server.handle(&message)?;
    }
}

struct Server<W> {
    output: W,
    documents: Documents,
    state: State,
    queue: VecDeque<Json>,
}

impl<W: Write> Server<W> {
    /// Waits for a message, and checks files while there is none. Once no more can come, the
    /// message is `exit`.
    fn next(&mut self, incoming: &Receiver<Incoming>) -> std::io::Result<Json> {
        // Once it is quiet, the files that wait are checked one after the other.
        let mut patience = QUIET;
        loop {
            if let Some(message) = self.queue.pop_front() {
                return Ok(message);
            }
            let found = if self.documents.has_unchecked() {
                match incoming.recv_timeout(patience) {
                    Err(RecvTimeoutError::Timeout) => {
                        patience = Duration::ZERO;
                        // One that breaks the compiler has no errors to show.
                        let check = AssertUnwindSafe(|| self.documents.check_next());
                        let notices = catch_unwind(check);
                        for notice in notices.unwrap_or_default() {
                            messages::write(&mut self.output, &notice)?;
                        }
                        continue;
                    }
                    found => found.ok(),
                }
            } else {
                incoming.recv().ok()
            };
            // All that came is looked at, as one message can take back another.
            let rest = std::iter::from_fn(|| incoming.try_recv().ok());
            for message in found.into_iter().chain(rest) {
                match message {
                    Incoming::Message(message) => self.queue.push_back(message),
                    Incoming::Broken => {
                        self.refuse(&Json::Null, BROKEN, "the message is not JSON")?;
                    }
                    // What came before still has its answers.
                    Incoming::End => self.queue.push_back(notice("exit", Json::Null)),
                }
            }
            self.cancel()?;
        }
    }

    /// Leaves out the requests that messages after them take back.
    fn cancel(&mut self) -> std::io::Result<()> {
        let is_cancel = |m: &Json| m.get("method").text() == Some("$/cancelRequest");
        if !self.queue.iter().any(is_cancel) {
            return Ok(());
        }
        let (cancels, mut queue): (VecDeque<_>, VecDeque<_>) =
            self.queue.drain(..).partition(is_cancel);
        for cancel in &cancels {
            let id = cancel.get("params").get("id");
            let is_it = |m: &Json| *id != Json::Null && m.get("id") == id;
            // One that has its answer already is not there.
            if let Some(at) = queue.iter().position(is_it) {
                queue.remove(at);
                self.refuse(id, CANCELLED, "the request was cancelled")?;
            }
        }
        self.queue = queue;
        Ok(())
    }

    fn handle(&mut self, message: &Json) -> std::io::Result<()> {
        // Without a method it is an answer, and the server asks for nothing.
        let Some(method) = message.get("method").text() else {
            return Ok(());
        };
        let (id, params) = (message.get("id"), message.get("params"));
        if *id == Json::Null {
            if self.state == State::Running {
                self.documents.notice(method, params);
            }
            return Ok(());
        }
        let answer = match (&self.state, method) {
            (State::Waiting, "initialize") => {
                self.state = State::Running;
                self.documents.greet(params)
            }
            (State::Waiting, _) => {
                return self.refuse(id, TOO_EARLY, "`initialize` has to come first");
            }
            (State::ShutDown, _) | (State::Running, "initialize") => {
                return self.refuse(id, NOT_NOW, "this cannot be asked now");
            }
            (State::Running, "shutdown") => {
                self.state = State::ShutDown;
                Json::Null
            }
            (State::Running, _) => {
                let Some(answer) = answers::find(method) else {
                    return self.refuse(id, UNKNOWN, &format!("unknown method `{method}`"));
                };
                match catch_unwind(AssertUnwindSafe(|| answer(&self.documents, params))) {
                    Ok(found) => found.unwrap_or(Json::Null),
                    // The panic was printed, and the next question may be fine.
                    Err(_) => return self.refuse(id, FAILED, "the compiler failed"),
                }
            }
        };
        let message = [
            ("jsonrpc", "2.0".into()),
            ("id", id.clone()),
            ("result", answer),
        ];
        messages::write(&mut self.output, &Json::object(message))
    }

    fn refuse(&mut self, id: &Json, code: i32, message: &str) -> std::io::Result<()> {
        let error = [
            ("code", Json::Number(code.into())),
            ("message", message.into()),
        ];
        let message = [
            ("jsonrpc", "2.0".into()),
            ("id", id.clone()),
            ("error", Json::object(error)),
        ];
        messages::write(&mut self.output, &Json::object(message))
    }
}

/// A message that wants no answer.
fn notice(method: &str, params: Json) -> Json {
    Json::object([
        ("jsonrpc", "2.0".into()),
        ("method", method.into()),
        ("params", params),
    ])
}
