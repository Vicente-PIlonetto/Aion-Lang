#!/usr/bin/env bash
# Fuzzes the compiler, guided by the code that each input reaches. Needs clang on Linux.
# Usage: scripts/fuzz.sh [seconds] [jobs]
# An input that breaks it is written to build/fuzz and makes this fail.
set -euo pipefail
cd "$(dirname "$0")/.."

seconds=${1:-60}
jobs=${2:-2}
work=$PWD/build/fuzz
mkdir -p "$work/corpus" "$work/seeds"

# The programs of the repository are where it starts.
while IFS= read -r file; do
    cp "$file" "$work/seeds/$(echo "$file" | tr / _)"
done < <(git ls-files '*.imud')
python3 - "$work/seeds" <<'PYTHON'
import pathlib, re, sys

for page in pathlib.Path("site/content").glob("*.md"):
    text = page.read_text(encoding="utf-8")
    for number, program in enumerate(re.findall(r"^```isimud[^\n]*\n(.*?)^```", text, re.M | re.S)):
        pathlib.Path(sys.argv[1], f"{page.stem}-{number}.imud").write_text(program, encoding="utf-8")
# Words that it would take long to find.
words = set(re.findall(r'"([A-Za-z_]+)" =>', pathlib.Path("crates/isimud-lexer/src/lib.rs").read_text()))
words |= {"levelDefine: low\n", "levelDefine: medium\n", "import std.", "import language.portuguese\n", "import language.spanish\n", "..=", "->", "=>", "**", "//="}
lines = ['"' + word.replace("\n", "\\x0a") + '"' for word in sorted(words)]
pathlib.Path(sys.argv[1], "..", "words.dict").write_text("\n".join(lines) + "\n")
PYTHON

flags=(-Cpasses=sancov-module -Clinker=clang -Clink-arg=-fsanitize=fuzzer)
for option in level=4 inline-8bit-counters pc-table trace-compares; do
    flags+=("-Cllvm-args=-sanitizer-coverage-$option")
done
# With a target, the options do not reach what runs while building.
target=$(rustc -vV | sed -n 's/^host: //p')
RUSTFLAGS="${flags[*]}" cargo build --quiet --release --manifest-path fuzz/Cargo.toml \
    --target "$target" --target-dir target/fuzz

cd "$work"
rm -f job-*.log input-*
processes=()
# They share what they find through the folder. The mode of libFuzzer for this (`-fork`) can fail.
for ((job = 1; job <= jobs; job++)); do
    ISIMUD_FUZZ_INPUT="$work/input-$job" "$OLDPWD/target/fuzz/$target/release/isimud-fuzz" corpus seeds -dict=words.dict -reload=5 \
        -max_total_time="$seconds" -timeout=10 -rss_limit_mb=2048 -max_len=4096 \
        -print_final_stats=1 -artifact_prefix="$work/broken-" >"job-$job.log" 2>&1 &
    processes+=($!)
done
status=0
for job in "${!processes[@]}"; do
    wait "${processes[job]}" && continue
    status=1
    cp "input-$((job + 1))" "broken-last-$((job + 1))" || true
done
if [[ $status != 0 ]]; then
    grep -hE -A12 "panicked at|ERROR: |SUMMARY: " job-*.log || true
    # Without a report, the stack was over.
    head -c 4096 broken-last-*
    echo "The compiler broke. The inputs are in build/fuzz/broken-*." >&2
    exit 1
fi
awk '/number_of_executed_units/ { units += $2 } / cov: / { for (i = 1; i < NF; i++) if ($i == "cov:" && $(i + 1) > most) most = $(i + 1) }
    END { print units " inputs, which reached " most " places in the code, and none broke the compiler" }' job-*.log
