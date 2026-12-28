//! What `isimud` and `isimud about` show: the emblem next to a few lines of text.

use std::io::IsTerminal;
use std::process::{Command, Stdio};

const FULL_BLOCKS: &str = include_str!("../../../assets/branding/terminal/full-blocks.txt");
const FULL_ASCII: &str = include_str!("../../../assets/branding/terminal/full-ascii.txt");
const COMPACT_BLOCKS: &str = include_str!("../../../assets/branding/terminal/compact-blocks.txt");
const COMPACT_ASCII: &str = include_str!("../../../assets/branding/terminal/compact-ascii.txt");

/// The columns between the emblem and the text.
const GAP: usize = 3;
const DEFAULT_WIDTH: usize = 80;
const DEFAULT_HEIGHT: usize = 24;

/// The commands that work, as `parse_args` accepts them.
const COMMANDS: &[(&str, &str)] = &[
    ("init", "Make a project in this folder"),
    ("run <file>", "Compile and run a program"),
    ("build <file>", "Compile to a native executable"),
    ("check <file>", "Report errors without compiling"),
    ("about", "Show the version, system and links"),
];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Colors {
    None,
    Basic,
    Indexed,
    Rgb,
}

#[derive(Clone, Copy)]
pub enum Role {
    Emblem,
    Accent,
    Strong,
    Muted,
    Plain,
}

pub type Line = Vec<(Role, String)>;

/// How to draw on the terminal.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    width: usize,
    height: usize,
    has_blocks: bool,
    colors: Colors,
    is_light: bool,
}

impl Look {
    /// The one that suits the standard output of this process.
    pub fn of_stdout() -> Self {
        let is_terminal = std::io::stdout().is_terminal();
        let variable = |name: &str| std::env::var(name).ok().filter(|value| !value.is_empty());
        let mut look = Self::new(variable, is_terminal, std::env::consts::OS);
        if is_terminal {
            if let Some(size) = terminal_size() {
                (look.height, look.width) = size;
            }
            if look.colors != Colors::None && !accepts_colors() {
                look.colors = Colors::None;
            }
        }
        look
    }

    pub fn width(self) -> usize {
        self.width
    }

    /// Whether something with this many columns and lines can be drawn again in its place.
    pub fn can_redraw(self, width: usize, height: usize) -> bool {
        self.colors != Colors::None && width < self.width && height <= self.height
    }

    /// The two faces of the emblem, each with rows of the same width.
    pub fn faces(self) -> (Vec<String>, Vec<String>) {
        let art = if self.has_blocks {
            COMPACT_BLOCKS
        } else {
            COMPACT_ASCII
        };
        let half = art_width(art) / 2;
        let row = |line: &str| {
            let line: Vec<char> = format!("{line:0$}", half * 2).chars().collect();
            // Without the space between them, which is a column on each side.
            let left = line[..half - 1].iter().collect();
            (left, line[half + 1..].iter().collect())
        };
        art.lines().map(row).unzip()
    }

    /// Whether the terminal shows more than ASCII.
    pub fn has_blocks(self) -> bool {
        self.has_blocks
    }

    #[cfg(test)]
    pub fn plain(width: usize, has_blocks: bool) -> Self {
        Self {
            width,
            height: DEFAULT_HEIGHT,
            has_blocks,
            colors: Colors::None,
            is_light: false,
        }
    }

    fn new(variable: impl Fn(&str) -> Option<String>, is_terminal: bool, os: &str) -> Self {
        let width = variable("COLUMNS").and_then(|text| text.parse().ok());
        let term = variable("TERM");
        let is_dumb = match &term {
            Some(term) => term == "dumb",
            None => os != "windows",
        };
        let locale = ["LC_ALL", "LC_CTYPE", "LANG"]
            .into_iter()
            .find_map(&variable);
        let is_utf8 = match locale {
            _ if os == "windows" => true,
            Some(name) => {
                let name = name.to_ascii_lowercase();
                name.contains("utf-8") || name.contains("utf8")
            }
            None => os == "macos",
        };
        let is_rgb = variable("COLORTERM").is_some_and(|c| c == "truecolor" || c == "24bit");
        let colors = if !is_terminal || is_dumb || variable("NO_COLOR").is_some() {
            Colors::None
        } else if is_rgb || os == "windows" {
            Colors::Rgb
        } else if term.is_some_and(|term| term.contains("256color")) {
            Colors::Indexed
        } else {
            Colors::Basic
        };
        // Some terminals tell their colors as "text;background".
        let background = variable("COLORFGBG").and_then(|c| c.rsplit(';').next()?.parse().ok());
        Self {
            width: width.unwrap_or(DEFAULT_WIDTH),
            height: DEFAULT_HEIGHT,
            // What reads a file or a pipe may expect another encoding.
            has_blocks: is_terminal && !is_dumb && is_utf8,
            colors,
            is_light: matches!(background, Some(7u8 | 15)),
        }
    }

    /// The colors of Vytra UI, or the nearest ones that the terminal has. The emblem is
    /// dark on light backgrounds, as `assets/branding/BRANDING.md` asks.
    pub fn paint(self, role: Role, text: &str) -> String {
        let [rgb, indexed, basic] = match (role, self.is_light) {
            (Role::Plain, _) => return text.to_string(),
            (Role::Strong, _) => ["1"; 3],
            (Role::Emblem | Role::Accent, false) => ["38;2;139;188;234", "38;5;110", "94"],
            (Role::Muted, false) => ["38;2;163;174;194", "38;5;146", "37"],
            (Role::Emblem, true) => ["38;2;16;20;28", "38;5;233", "30"],
            (Role::Accent, true) => ["38;2;47;110;168", "38;5;25", "34"],
            (Role::Muted, true) => ["38;2;74;85;104", "38;5;240", "90"],
        };
        let code = match self.colors {
            Colors::None => return text.to_string(),
            Colors::Basic => basic,
            Colors::Indexed => indexed,
            Colors::Rgb => rgb,
        };
        format!("\x1b[{code}m{text}\x1b[0m")
    }

    /// Puts the largest emblem that fits next to the text, or the small one above it.
    fn draw(self, text: &[Line]) -> String {
        let (full, compact) = if self.has_blocks {
            (FULL_BLOCKS, COMPACT_BLOCKS)
        } else {
            (FULL_ASCII, COMPACT_ASCII)
        };
        let text_width = text.iter().map(width_of).max().unwrap_or(0);
        // The last column stays free, since some terminals start a new line after it.
        let beside = [full, compact]
            .into_iter()
            .find(|art| art_width(art) + GAP + text_width < self.width);

        let mut out = String::from("\n");
        if let Some(art) = beside {
            let rows: Vec<&str> = art.lines().collect();
            let height = rows.len().max(text.len());
            let (above_art, above_text) = ((height - rows.len()) / 2, (height - text.len()) / 2);
            for at in 0..height {
                let row = at.checked_sub(above_art).and_then(|i| rows.get(i));
                let line = at.checked_sub(above_text).and_then(|i| text.get(i));
                let row = row.copied().unwrap_or("");
                self.draw_row(&mut out, row);
                if let Some(line) = line.filter(|line| !line.is_empty()) {
                    let space = art_width(art) + GAP - row.chars().count();
                    out.push_str(&" ".repeat(space));
                    self.draw_line(&mut out, line);
                }
                out.push('\n');
            }
        } else {
            if art_width(compact) < self.width {
                for row in compact.lines() {
                    self.draw_row(&mut out, row);
                    out.push('\n');
                }
                out.push('\n');
            }
            for line in text {
                self.draw_line(&mut out, line);
                out.push('\n');
            }
        }
        out.push('\n');
        out
    }

    fn draw_row(self, out: &mut String, row: &str) {
        let drawing = row.trim_start();
        out.push_str(&row[..row.len() - drawing.len()]);
        if !drawing.is_empty() {
            out.push_str(&self.paint(Role::Emblem, drawing));
        }
    }

    fn draw_line(self, out: &mut String, line: &Line) {
        for (role, text) in line {
            out.push_str(&self.paint(*role, text));
        }
    }
}

fn art_width(art: &str) -> usize {
    art.lines()
        .map(|row| row.chars().count())
        .max()
        .unwrap_or(0)
}

fn width_of(line: &Line) -> usize {
    line.iter().map(|(_, text)| text.chars().count()).sum()
}

pub fn welcome(look: Look) -> String {
    let mut text = title(env!("CARGO_PKG_VERSION"));
    text.push(vec![(Role::Muted, system())]);
    text.push(vec![]);
    text.push(vec![(Role::Accent, "Commands".to_string())]);
    let width = COMMANDS.iter().map(|(name, _)| name.len()).max();
    for (name, what) in COMMANDS {
        text.push(vec![
            (Role::Strong, format!("  {name:0$}", width.unwrap_or(0))),
            (Role::Plain, format!("  {what}")),
        ]);
    }
    text.push(vec![]);
    text.push(vec![(
        Role::Muted,
        "Use them as in `isimud run main.izu`.".to_string(),
    )]);
    text.push(vec![(
        Role::Muted,
        "`isimud --help` shows all the options.".to_string(),
    )]);
    look.draw(&text)
}

pub fn about(look: Look) -> String {
    let mut text = title("");
    text.push(vec![]);
    for (label, value) in [
        ("Version", env!("CARGO_PKG_VERSION")),
        ("System", &system()),
        ("License", env!("CARGO_PKG_LICENSE")),
        ("Website", "https://vicente-pilonetto.github.io/Isimud/"),
        ("Source", "https://github.com/Vicente-PIlonetto/Isimud"),
    ] {
        text.push(vec![
            (Role::Muted, format!("{label:<9}")),
            (Role::Plain, value.to_string()),
        ]);
    }
    look.draw(&text)
}

fn title(version: &str) -> Vec<Line> {
    vec![
        vec![(
            Role::Strong,
            format!("Isimud {version}").trim_end().to_string(),
        )],
        vec![(Role::Accent, "One language. Every level.".to_string())],
    ]
}

/// The system and architecture that this compiler runs on.
fn system() -> String {
    format!("{} {}", std::env::consts::OS, std::env::consts::ARCH)
}

/// The width of the terminal. The standard library cannot tell it, but a program of
/// each system can.
/// The rows and the columns.
fn terminal_size() -> Option<(usize, usize)> {
    let output = if cfg!(windows) {
        let mut mode = Command::new("cmd");
        mode.args(["/d", "/c", "mode con"]).output()
    } else {
        let terminal = std::fs::File::open("/dev/tty").ok()?;
        let mut stty = Command::new("stty");
        stty.arg("size").stdin(terminal).output()
    };
    size_from(&output.ok()?.stdout)
}

/// `stty size` prints the rows and the columns. `mode con` prints them too, each after
/// its name in the language of the system, and then other numbers.
fn size_from(output: &[u8]) -> Option<(usize, usize)> {
    let mut numbers = output
        .split(|byte| !byte.is_ascii_digit())
        .filter(|digits| !digits.is_empty())
        .map(|digits| std::str::from_utf8(digits).ok()?.parse().ok());
    let (rows, columns) = (numbers.next()??, numbers.next()??);
    (columns > 0).then_some((rows, columns))
}

/// A Windows console shows color codes as text until a program turns them on. `cmd` does,
/// and leaves them on.
fn accepts_colors() -> bool {
    !cfg!(windows)
        || Command::new("cmd")
            .args(["/d", "/c", "rem"])
            .stdin(Stdio::null())
            .status()
            .is_ok_and(|status| status.success())
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLAIN: Look = Look {
        width: 200,
        height: 50,
        has_blocks: true,
        colors: Colors::None,
        is_light: false,
    };

    fn look(os: &str, variables: &[(&str, &str)]) -> Look {
        let find = |name: &str| {
            let found = variables.iter().find(|(key, _)| *key == name);
            found.map(|(_, value)| value.to_string())
        };
        Look::new(find, true, os)
    }

    /// Without the color codes.
    fn stripped(text: &str) -> String {
        let mut parts = text.split('\x1b');
        let mut out = parts.next().unwrap().to_string();
        for part in parts {
            out.push_str(part.split_once('m').unwrap().1);
        }
        out
    }

    #[test]
    fn the_emblem_fits_the_terminal() {
        let has = |text: &str, art: &str| art.lines().all(|row| text.contains(row));
        for has_blocks in [true, false] {
            let (full, compact) = if has_blocks {
                (FULL_BLOCKS, COMPACT_BLOCKS)
            } else {
                (FULL_ASCII, COMPACT_ASCII)
            };
            let at = |width| {
                welcome(Look {
                    width,
                    has_blocks,
                    ..PLAIN
                })
            };
            assert!(has(&at(120), full));
            assert!(has(&at(80), compact) && !has(&at(80), full));
            assert!(has(&at(40), compact));
            assert!(!has(&at(20), compact.lines().nth(3).unwrap()));
            for width in 60..140 {
                let longest = art_width(&at(width));
                assert!(longest < width, "{longest} columns in {width}");
            }
        }
    }

    #[test]
    fn at_80_columns_the_text_is_beside_the_emblem() {
        let lines = welcome(Look { width: 80, ..PLAIN });
        assert!(lines.lines().count() <= 16, "{lines}");
    }

    #[test]
    fn ascii_terminals_get_only_ascii() {
        for page in [welcome, about] {
            let text = page(Look {
                has_blocks: false,
                ..PLAIN
            });
            assert!(text.is_ascii(), "{text}");
        }
    }

    #[test]
    fn colors_do_not_change_the_text() {
        for page in [welcome, about] {
            for colors in [Colors::Basic, Colors::Indexed, Colors::Rgb] {
                for is_light in [true, false] {
                    let painted = page(Look {
                        colors,
                        is_light,
                        ..PLAIN
                    });
                    assert!(painted.contains('\x1b'));
                    assert_eq!(stripped(&painted), page(PLAIN));
                }
            }
        }
    }

    #[test]
    fn uses_the_accent_of_the_brand() {
        let colors = Colors::Rgb;
        let dark = welcome(Look { colors, ..PLAIN });
        assert!(dark.contains("\x1b[38;2;139;188;234m█"));
        let light = welcome(Look {
            colors,
            is_light: true,
            ..PLAIN
        });
        assert!(light.contains("\x1b[38;2;16;20;28m█"));
    }

    #[test]
    fn finds_what_the_terminal_can_show() {
        let utf8 = ("LANG", "pt_BR.UTF-8");
        let xterm = ("TERM", "xterm-256color");
        assert_eq!(look("linux", &[utf8, xterm]).colors, Colors::Indexed);
        let rgb = look("linux", &[utf8, xterm, ("COLORTERM", "truecolor")]);
        assert_eq!((rgb.colors, rgb.has_blocks), (Colors::Rgb, true));
        assert_eq!(look("linux", &[("TERM", "linux")]).colors, Colors::Basic);
        assert_eq!(look("windows", &[]).colors, Colors::Rgb);
        assert!(look("windows", &[]).has_blocks);
        assert!(look("macos", &[xterm]).has_blocks);

        for os in ["linux", "macos", "windows"] {
            let quiet = look(os, &[utf8, xterm, ("NO_COLOR", "1")]);
            assert_eq!((quiet.colors, quiet.has_blocks), (Colors::None, true));
            let dumb = look(os, &[utf8, ("TERM", "dumb")]);
            assert_eq!((dumb.colors, dumb.has_blocks), (Colors::None, false));
        }
        assert!(!look("linux", &[xterm, ("LANG", "C")]).has_blocks);
        // `LC_ALL` wins over `LANG`.
        assert!(!look("linux", &[xterm, utf8, ("LC_ALL", "C")]).has_blocks);
        assert!(look("linux", &[("COLORFGBG", "0;15")]).is_light);
        assert!(!look("linux", &[("COLORFGBG", "15;default;0")]).is_light);
    }

    #[test]
    fn reads_the_size_that_the_system_prints() {
        assert_eq!(size_from(b"24 132\n"), Some((24, 132)));
        let mode = "\r\nStatus for device CON:\r\n----------------------\r\n    \
                    Lines:          9001\r\n    Columns:        120\r\n    Keyboard rate:  31\r\n";
        assert_eq!(size_from(mode.as_bytes()), Some((9001, 120)));
        assert_eq!(size_from(b"0 0\n"), None);
        assert_eq!(size_from(b""), None);
    }

    #[test]
    fn shows_only_commands_that_work() {
        for (usage, _) in COMMANDS {
            let args: Vec<String> = usage.split(' ').map(String::from).collect();
            assert!(crate::parse_args(&args).is_ok(), "{usage}");
            assert!(crate::HELP.contains(&format!("isimud {usage}")), "{usage}");
        }
        for name in crate::PLANNED {
            assert!(!COMMANDS.iter().any(|(usage, _)| usage.starts_with(name)));
        }
    }
}
