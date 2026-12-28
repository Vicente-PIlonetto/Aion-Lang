//! What a long command shows in a terminal: one line for each step, which moves while it runs.

use std::cell::Cell;
use std::io::{IsTerminal, Read, Write};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::{Duration, Instant};

use crate::welcome::{Line, Look, Role};

/// The columns of the name of a step, so that what follows is in line.
const NAME: usize = 13;
const BAR: usize = 24;
const FRAME: Duration = Duration::from_millis(120);

/// Shows steps. Only for terminals that can write over a line.
pub struct Steps {
    look: Look,
    start: Instant,
    scene: Cell<Option<Scene>>,
}

/// The two faces of the emblem. One looks to the old version and the other to the new one, and
/// how far a step is shows between them.
#[derive(Clone, Copy)]
struct Scene {
    /// The column where the space between the faces starts.
    column: usize,
    /// How many lines above the cursor it is.
    above: usize,
}

/// How far a step is.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Progress {
    /// What is done and how much there is, if that is known.
    pub done: Option<(usize, usize)>,
    /// What it works on.
    pub detail: String,
}

impl Steps {
    /// `None` if the output is not for someone who looks at it now.
    pub fn new() -> Option<Self> {
        let is_seen = std::io::stdout().is_terminal() && std::io::stderr().is_terminal();
        let is_dumb = std::env::var("TERM").is_ok_and(|term| term == "dumb");
        (is_seen && !is_dumb).then(|| Self {
            look: Look::of_stdout(),
            start: Instant::now(),
            scene: Cell::new(None),
        })
    }

    /// The name of the program and from what to what it changes.
    pub fn title(&self, from: Option<&str>, to: &str) {
        if let Some((lines, scene)) = from.and_then(|from| self.faces(from, to)) {
            println!();
            for line in lines {
                self.draw(&line, 0);
                println!();
            }
            println!();
            self.scene.set(Some(scene));
            return;
        }
        let arrow = if self.look.has_blocks() { "→" } else { "->" };
        let from = from.map_or(String::new(), |from| format!("{from} {arrow} "));
        println!(
            "\n  {}  {}{}\n",
            self.look.paint(Role::Strong, "Isimud"),
            self.look.paint(Role::Muted, &from),
            self.look.paint(Role::Accent, to),
        );
    }

    /// The faces with the versions that they look to, if the terminal has room for them.
    fn faces(&self, from: &str, to: &str) -> Option<(Vec<Line>, Scene)> {
        let (left, right) = self.look.faces();
        let face = left[0].chars().count();
        let column = 2 + from.chars().count() + 2 + face + 1;
        let width = column + BAR + 1 + face + 2 + to.chars().count();
        // The steps and the last words come below.
        if !self.look.can_redraw(width, left.len() + 11) {
            return None;
        }
        // The noses are there.
        let middle = left.len() / 2;
        let beside = " ".repeat(from.chars().count());
        let line = |(at, (left, right)): (usize, (&String, &String))| {
            let is_middle = at == middle;
            let name = if at + 2 == middle { "Isimud" } else { "" };
            let mut line = vec![
                (
                    Role::Muted,
                    format!("  {}  ", if is_middle { from } else { &beside }),
                ),
                (Role::Emblem, left.clone()),
                (Role::Strong, format!(" {name:^BAR$} ")),
                (Role::Emblem, right.clone()),
            ];
            if is_middle {
                line.push((Role::Accent, format!("  {to}")));
            }
            line
        };
        let lines: Vec<_> = left.iter().zip(&right).enumerate().map(line).collect();
        let above = lines.len() - middle + 1;
        Some((lines, Scene { column, above }))
    }

    /// Draws what goes from one face to the other, and leaves the cursor at the start of its line.
    fn cross(&self, bar: &[(Role, String)]) {
        let Some(Scene { column, above }) = self.scene.get() else {
            return;
        };
        let bar: String = bar
            .iter()
            .map(|(role, text)| self.look.paint(*role, text))
            .collect();
        print!("\x1b[{above}A\r\x1b[{column}C{bar}\x1b[{above}B\r");
    }

    /// How much is done or, while that is not known, something that moves to the right.
    fn bar(&self, frame: usize, progress: &Progress) -> Line {
        let (full, empty) = if self.look.has_blocks() {
            ("█", "░")
        } else {
            ("#", ".")
        };
        let (start, size) = match progress.done.filter(|(_, all)| *all > 0) {
            Some((done, all)) => (0, done.min(all) * BAR / all),
            None => (frame % (BAR - 3), 4),
        };
        vec![
            (Role::Muted, empty.repeat(start)),
            (Role::Accent, full.repeat(size)),
            (Role::Muted, empty.repeat(BAR - start - size)),
        ]
    }

    /// The last words, with how long all of it took.
    pub fn end(&self, text: &str, more: &str) {
        let all = Progress {
            done: Some((1, 1)),
            detail: String::new(),
        };
        self.cross(&self.bar(0, &all));
        let time = clock(self.start.elapsed());
        println!(
            "\n  {} {}",
            self.look.paint(Role::Strong, text),
            self.look.paint(Role::Muted, &format!("in {time}"))
        );
        println!("  {}\n", self.look.paint(Role::Muted, more));
    }

    /// Runs a program as a step and returns whether it worked, with what it wrote to its error
    /// output. `progress` gets each line of that, and `None` now and then.
    pub fn run(
        &self,
        name: &str,
        mut command: Command,
        mut progress: impl FnMut(Option<&str>, &mut Progress),
    ) -> std::io::Result<(ExitStatus, String)> {
        let start = Instant::now();
        let mut child = command
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()?;
        let lines = lines_of(&mut child);
        let (mut state, mut said) = (Progress::default(), String::new());
        let (mut frame, mut last, mut drawn) = (0, 0, None);
        loop {
            match lines.recv_timeout(FRAME) {
                Ok(line) => {
                    progress(Some(&line), &mut state);
                    said += &line;
                    said.push('\n');
                }
                Err(RecvTimeoutError::Timeout) => progress(None, &mut state),
                Err(RecvTimeoutError::Disconnected) => break,
            }
            // Many lines can come at once.
            if drawn.is_none_or(|drawn: Instant| drawn.elapsed() >= FRAME) {
                self.cross(&self.bar(frame, &state));
                last = self.draw(&self.line(name, frame, &state, start.elapsed()), last);
                drawn = Some(Instant::now());
                frame += 1;
            }
        }
        let status = child.wait()?;
        let line = self.result(name, status.success(), start.elapsed());
        self.draw(&line, last);
        println!();
        if let Some(scene) = self.scene.get() {
            let above = scene.above + 1;
            self.scene.set(Some(Scene { above, ..scene }));
        }
        Ok((status, said))
    }

    /// Writes over the line and returns its width.
    fn draw(&self, line: &[(Role, String)], last: usize) -> usize {
        let width = line.iter().map(|(_, text)| text.chars().count()).sum();
        let text: String = line
            .iter()
            .map(|(role, text)| self.look.paint(*role, text))
            .collect();
        let rest = " ".repeat(last.saturating_sub(width));
        print!("\r{text}{rest}");
        let _ = std::io::stdout().flush();
        width
    }

    fn line(&self, name: &str, frame: usize, progress: &Progress, time: Duration) -> Line {
        // All of these are in the fonts of Windows consoles.
        let moving = if self.look.has_blocks() {
            ["▌", "▀", "▐", "▄"]
        } else {
            ["|", "/", "-", "\\"]
        };
        let mut line = vec![
            (Role::Accent, format!("  {} ", moving[frame % moving.len()])),
            (Role::Strong, format!("{name:NAME$}")),
        ];
        if let Some((done, all)) = progress.done.filter(|(_, all)| *all > 0) {
            let mut count = format!("{done}/{all}  ");
            // The faces have the bar between them.
            if self.scene.get().is_none() {
                line.extend(self.bar(frame, progress));
                count.insert_str(0, "  ");
            }
            line.push((Role::Plain, count));
        }
        line.push((Role::Muted, format!("{}  ", clock(time))));
        line.push((Role::Muted, progress.detail.clone()));
        // The last column stays free, since some terminals start a new line after it.
        fit(line, self.look.width().saturating_sub(1))
    }

    fn result(&self, name: &str, has_worked: bool, time: Duration) -> Line {
        let mark = match (has_worked, self.look.has_blocks()) {
            (true, true) => "√",
            (false, true) => "×",
            (true, false) => "+",
            (false, false) => "x",
        };
        let line = vec![
            (Role::Accent, format!("  {mark} ")),
            (Role::Plain, format!("{name:NAME$}")),
            (Role::Muted, clock(time)),
        ];
        fit(line, self.look.width().saturating_sub(1))
    }
}

/// Cuts what does not fit in this many columns.
fn fit(line: Line, mut width: usize) -> Line {
    let cut = |(role, text): (Role, String)| {
        let text: String = text.chars().take(width).collect();
        width -= text.chars().count();
        (role, text)
    };
    line.into_iter().map(cut).collect()
}

fn clock(time: Duration) -> String {
    let seconds = time.as_secs();
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

/// Reads the error output of a program. A bar that is written over itself is several lines.
fn lines_of(child: &mut Child) -> mpsc::Receiver<String> {
    let (send, receive) = mpsc::channel();
    let output = child.stderr.take();
    std::thread::spawn(move || {
        let Some(mut output) = output else { return };
        let (mut part, mut line) = ([0; 4096], Vec::new());
        while let Ok(size @ 1..) = output.read(&mut part) {
            for &byte in &part[..size] {
                if byte != b'\n' && byte != b'\r' {
                    line.push(byte);
                } else if !line.is_empty() {
                    let text = String::from_utf8_lossy(&line).into_owned();
                    line.clear();
                    if send.send(text).is_err() {
                        return;
                    }
                }
            }
        }
        if !line.is_empty() {
            let _ = send.send(String::from_utf8_lossy(&line).into_owned());
        }
    });
    receive
}

/// Finds in a line of cargo how much it has built, as in
/// `Building [===>    ] 4/13: isimud-parser, isimud-sema`.
pub fn progress_of_cargo(line: &str, progress: &mut Progress) {
    let line = line.trim();
    let bar = line
        .strip_prefix("Building [")
        .and_then(|rest| rest.split_once("] "));
    if let Some((_, rest)) = bar {
        let (count, names) = rest.split_once(": ").unwrap_or((rest, ""));
        let count = count.trim().trim_end_matches(':').split_once('/');
        let count = count.and_then(|(done, all)| Some((done.parse().ok()?, all.parse().ok()?)));
        if count.is_some() {
            progress.done = count;
            progress.detail = names.trim_end_matches("...").trim_end().to_string();
        }
    } else if progress.done.is_none() {
        let what = [
            ("Updating", "getting the source"),
            ("Downloading", "getting what it uses"),
            ("Compiling", "starting"),
        ];
        let found = what.iter().find(|(start, _)| line.starts_with(start));
        if let Some((_, detail)) = found {
            progress.detail = (*detail).to_string();
        }
    }
}

/// Whether a line of cargo only says how far it is, and tells nothing after a failure.
pub fn is_progress_of_cargo(line: &str) -> bool {
    let line = line.trim_start();
    [
        "Building [",
        "Compiling ",
        "Downloaded ",
        "Downloading ",
        "Updating ",
        "Installing ",
        "Fetch [",
    ]
    .iter()
    .any(|start| line.starts_with(start))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_progress_of_cargo() {
        let mut progress = Progress::default();
        progress_of_cargo("    Updating git repository `x`", &mut progress);
        assert_eq!(progress.detail, "getting the source");
        let bar = "    Building [=======>          ] 4/13: isimud-parser, isimud-sema   ";
        progress_of_cargo(bar, &mut progress);
        assert_eq!(progress.done, Some((4, 13)));
        assert_eq!(progress.detail, "isimud-parser, isimud-sema");
        progress_of_cargo("   Compiling isimud-cli v0.9.0", &mut progress);
        progress_of_cargo("    Building [=> ] something else", &mut progress);
        assert_eq!(progress.done, Some((4, 13)));
        assert!(is_progress_of_cargo(bar) && !is_progress_of_cargo("error: no space left"));
    }

    #[test]
    fn a_line_never_is_wider_than_the_terminal() {
        for width in [1, 10, 30, 50, 80] {
            for has_blocks in [true, false] {
                let steps = Steps {
                    look: Look::plain(width, has_blocks),
                    start: Instant::now(),
                    scene: Cell::new(None),
                };
                let progress = Progress {
                    done: Some((40, 13)),
                    detail: "name ".repeat(40),
                };
                let line = steps.line("Building", 7, &progress, Duration::from_secs(75));
                let text: String = line.into_iter().map(|(_, text)| text).collect();
                assert_eq!(text.chars().count(), width - 1, "{text}");
                assert!(has_blocks || text.is_ascii(), "{text}");
                assert!(width < 80 || text.contains("  40/13  1:15  name"), "{text}");
            }
        }
    }
}
