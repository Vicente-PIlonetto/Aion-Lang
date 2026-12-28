//! The contract between the compiler and the runtime: what one declares in LLVM IR has to be
//! what clang makes of the C of the other.

use std::collections::BTreeMap;
use std::fmt::Write;
use std::fs;
use std::path::Path;
use std::process::Command;

/// The result and the parameters of each function of the runtime in lines of LLVM IR that
/// start with `keyword`.
type Signatures = BTreeMap<String, (String, Vec<String>)>;

fn signatures(ir: &str, keyword: &str) -> Signatures {
    let structs: BTreeMap<_, _> = ir
        .lines()
        .filter_map(|line| line.split_once(" = type { "))
        .map(|(name, fields)| (name, fields.trim_end_matches(" }")))
        .collect();
    let mut found = BTreeMap::new();
    for line in ir.lines() {
        let Some(line) = line.strip_prefix(keyword) else {
            continue;
        };
        let Some((result, rest)) = line.split_once("@isimud_rt_") else {
            continue;
        };
        let (name, rest) = rest.split_once('(').unwrap();
        let params = rest.split_once(')').unwrap().0;
        let params = params.split(", ").filter(|param| !param.is_empty());
        let params = params.flat_map(|param| {
            // A struct goes as its fields.
            let fields = param.split(' ').next().and_then(|ty| structs.get(ty));
            let whole = fields.map_or(param, |fields| *fields);
            whole.split(", ").map(normal).collect::<Vec<_>>()
        });
        // Who calls a function may ignore that a result has no other bits.
        let result = normal(result).replace(" zeroext", "");
        let result = structs.get(result.as_str()).map_or(result, |f| normal(f));
        found.insert(name.to_string(), (result, params.collect()));
    }
    found
}

/// A type, with only what says how a value is passed.
fn normal(ty: &str) -> String {
    let words = ty.split_whitespace();
    let mut words: Vec<_> = words
        .filter(|word| {
            let is_name = word
                .strip_prefix('%')
                .is_some_and(|name| name.chars().all(|c| c.is_ascii_digit()));
            !is_name && !["noundef", "dso_local", "local_unnamed_addr"].contains(word)
        })
        .collect();
    // `zeroext i1` for a result is `i1 zeroext` for a parameter.
    words.sort_by_key(|word| *word == "zeroext");
    words.join(" ")
}

#[test]
fn the_compiler_declares_the_runtime_as_it_is() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("contract");
    fs::create_dir_all(&dir).unwrap();
    let mut program = "levelDefine: low\n".to_string();
    for (folder, start) in [("library/std", "std"), ("library/std/os", "std.os")] {
        for file in fs::read_dir(root.join(folder)).unwrap() {
            let path = file.unwrap().path();
            let name = path.file_stem().unwrap().to_str().unwrap();
            if path.is_file() && name != "builtins" {
                writeln!(program, "import {start}.{name}").unwrap();
            }
        }
    }
    program.push_str("fn main() { println(1); }\n");
    fs::write(dir.join("all.imud"), program).unwrap();
    let ir = Command::new(env!("CARGO_BIN_EXE_isimud"))
        .current_dir(&dir)
        .args(["build", "all.imud", "--emit-llvm"])
        .output()
        .unwrap();
    assert!(ir.status.success());

    let clang = std::env::var_os("ISIMUD_CLANG").unwrap_or_else(|| "clang".into());
    let compiled = Command::new(clang)
        .args(["-S", "-emit-llvm", "-O0", "-DISIMUD_RT_THREADS", "-o", "-"])
        .arg(root.join("library/runtime/isimud_rt.c"))
        .output()
        .unwrap();
    assert!(compiled.status.success());

    let declared = signatures(&String::from_utf8(ir.stdout).unwrap(), "declare ");
    let defined = signatures(&String::from_utf8(compiled.stdout).unwrap(), "define ");
    assert!(declared.len() > 150, "found {}", declared.len());
    for (name, declared) in &declared {
        assert_eq!(Some(declared), defined.get(name), "isimud_rt_{name}");
    }
}
