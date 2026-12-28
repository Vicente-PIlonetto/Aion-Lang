//! Gives texts that libFuzzer makes to the whole compiler, up to the LLVM IR. Whatever a file
//! has, the compiler must answer with errors or a program, and never panic or go on forever.
#![no_main]

use std::path::Path;

use isimud_driver::{Error, Imports, Kind, OpenFiles, emit_llvm, format, outline, symbols};

/// The compiler has a thread with this much stack too.
const STACK_SIZE: usize = 64 << 20;

/// # Safety
///
/// libFuzzer calls this with the address of `size` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn LLVMFuzzerTestOneInput(data: *const u8, size: usize) -> i32 {
    if size == 0 {
        return 0;
    }
    // SAFETY: It is not empty, and libFuzzer keeps the bytes until this returns.
    let bytes = unsafe { std::slice::from_raw_parts(data, size) };
    let Ok(text) = std::str::from_utf8(bytes) else {
        return -1;
    };
    // A stack overflow ends the process before libFuzzer can keep the input.
    if let Some(file) = std::env::var_os("ISIMUD_FUZZ_INPUT") {
        std::fs::write(file, text).expect("the input can be kept");
    }
    let text = text.to_string();
    let compiler = std::thread::Builder::new()
        .stack_size(STACK_SIZE)
        .spawn(move || {
            // A folder that does not exist, so that imports find nothing.
            let path = Path::new("/no/such/folder/main.imud");
            let mut open = OpenFiles::default();
            open.add(path, text);
            // What parses can be formatted, once and for all.
            match format(path, &open) {
                Ok(Some(text)) => {
                    let mut formatted = OpenFiles::default();
                    formatted.add(path, text);
                    assert_eq!(format(path, &formatted).expect("it still parses"), None);
                }
                Ok(None) | Err(Error::Program(_)) => {}
                Err(Error::Environment(message)) => panic!("{message}"),
            }
            // Editors ask about files that are not finished.
            outline(path, &open).expect("the text is there");
            let names = symbols(path, &Imports::default(), &open).expect("the text is there");
            for found in names.uses() {
                names.comment(found);
            }
            // Errors are a fine answer.
            let _ = emit_llvm(path, &Imports::default(), &open, Kind::Program, &mut |_| {
                Ok(())
            });
        });
    if compiler.expect("a thread can start").join().is_err() {
        // The panic was printed.
        std::process::abort();
    }
    0
}

unsafe extern "C" {
    fn LLVMFuzzerMutate(data: *mut u8, size: usize, most: usize) -> usize;
}

/// Changes words half of the time. Changing bytes alone hardly ever gives something that parses,
/// and then the types are not even looked at.
///
/// # Safety
///
/// libFuzzer calls this with the address of `size` bytes and room for `most`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn LLVMFuzzerCustomMutator(
    data: *mut u8,
    size: usize,
    most: usize,
    seed: u32,
) -> usize {
    let mut random = Random(u64::from(seed) | 1 << 40);
    if size > 0 && random.below(2) == 0 {
        // SAFETY: libFuzzer lends all `most` bytes, and has written the first `size`.
        let room = unsafe { std::slice::from_raw_parts_mut(data, most) };
        if let Some(text) = std::str::from_utf8(&room[..size])
            .ok()
            .map(|text| change_words(text, &mut random))
        {
            if text.len() <= most {
                room[..text.len()].copy_from_slice(text.as_bytes());
                return text.len();
            }
        }
    }
    // SAFETY: These are the arguments that libFuzzer gave.
    unsafe { LLVMFuzzerMutate(data, size, most) }
}

const WORDS: &[&str] = &[
    "0",
    "1",
    "-1",
    "255",
    "9223372036854775807",
    "0.5",
    "\"a\"",
    "\"{x}\"",
    "'a'",
    "b\"a\"",
    "[]",
    "{}",
    "null",
    "true",
    "none",
    "int",
    "i8",
    "u8",
    "i64",
    "u128",
    "f32",
    "float",
    "string",
    "bool",
    "any",
    "list[int]",
    "map[string, int]",
    "[i32; 4]",
    "[]u8",
    "*i32",
    "(int, string)",
    "void",
    "T",
    "self",
    "super",
    "async",
    "await",
    "move",
    "return",
    "break",
    "continue",
    "throw",
    "defer",
    "unsafe",
    "as",
    "in",
    "is",
    "not",
    "and",
    "+",
    "-",
    "*",
    "/",
    "//",
    "%",
    "**",
    "<<",
    "&",
    "|",
    "^",
    "==",
    "<",
    "=",
    "+=",
    ".",
    ",",
    ":",
    "?",
    "..",
    "..=",
    "(",
    ")",
    "[",
    "]",
    "{",
    "}",
    "public",
    "static",
    "abstract",
];

/// Changes, repeats, swaps or removes a few words or lines.
fn change_words(text: &str, random: &mut Random) -> String {
    let mut words = split_words(text);
    for _ in 0..=random.below(3) {
        let at = random.below(words.len());
        let other = random.below(words.len());
        match random.below(6) {
            0 => words[at] = WORDS[random.below(WORDS.len())],
            1 => words[at] = words[other],
            2 => words.swap(at, other),
            3 => words.insert(at, words[other]),
            4 if words.len() > 1 => {
                words.remove(at);
            }
            _ => {
                // A line, with what it has.
                let start = words[..at]
                    .iter()
                    .rposition(|word| *word == "\n")
                    .map_or(0, |i| i + 1);
                let end = words[at..]
                    .iter()
                    .position(|word| *word == "\n")
                    .map_or(words.len(), |i| at + i + 1);
                let line = words[start..end].to_vec();
                let place = words[..other]
                    .iter()
                    .rposition(|word| *word == "\n")
                    .map_or(0, |i| i + 1);
                words.splice(place..place, line);
            }
        }
    }
    words.concat()
}

/// Names and numbers, spaces, and each other character alone.
fn split_words(text: &str) -> Vec<&str> {
    let kind = |c: char| match c {
        ' ' => 1,
        _ if c.is_alphanumeric() || c == '_' => 2,
        _ => 0,
    };
    let mut words = Vec::new();
    let mut start = 0;
    let mut before = 0;
    for (at, c) in text.char_indices() {
        if at > start && (kind(c) != before || before == 0) {
            words.push(&text[start..at]);
            start = at;
        }
        before = kind(c);
    }
    words.push(&text[start..]);
    words
}

/// xorshift64*, which is enough to choose with.
struct Random(u64);

impl Random {
    fn below(&mut self, limit: usize) -> usize {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        (self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 33) as usize % limit
    }
}
