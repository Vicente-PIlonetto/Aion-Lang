//! What people who have version 0.9 or older find, when the language was called AION.

use super::packages::{files, isimud_in};
use super::*;

/// An installation in which `aion update` has put this program in the place of `aion`.
fn updated(test: &str) -> (PathBuf, PathBuf) {
    let home = files(test, &[("release.txt", "0.9.1\n"), ("bin/readme", "")]);
    let old = home
        .join("bin")
        .join(format!("aion{}", std::env::consts::EXE_SUFFIX));
    fs::copy(env!("CARGO_BIN_EXE_isimud"), &old).unwrap();
    let new = old.with_file_name(format!("isimud{}", std::env::consts::EXE_SUFFIX));
    (old, new)
}

#[test]
fn an_update_from_the_old_name_works() {
    let (old, new) = updated("renamed_update");
    // The old version runs this, and stays if the answer is another one.
    let out = Command::new(&old).arg("--version").output().unwrap();
    assert_eq!(
        stdout(&out).trim_end(),
        concat!("aion ", env!("CARGO_PKG_VERSION"))
    );
    assert_eq!(stderr(&out), "");
    assert!(!new.exists(), "asking for the version must change nothing");

    let out = Command::new(&old).arg("--help").output().unwrap();
    assert!(out.status.success());
    assert!(stderr(&out).contains("AION is now called Isimud"));
    let out = Command::new(&new).arg("--version").output().unwrap();
    assert_eq!(
        stdout(&out).trim_end(),
        concat!("isimud ", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn updating_goes_on_with_the_new_name() {
    let (old, _) = updated("renamed_again");
    let out = Command::new(&old).arg("update").output().unwrap();
    assert!(!out.status.success());
    assert!(
        stderr(&out).contains("run `isimud update`"),
        "{}",
        stderr(&out)
    );
}

#[test]
fn files_with_the_old_ending_are_explained() {
    let list = [
        ("main.izu", "import shop.prices\n"),
        ("shop/prices.aion", "price = 3\n"),
        ("old/aion.toml", "[package]\nname = \"old\"\n"),
    ];
    let dir = files("renamed_files", &list);
    let out = isimud_in(&dir, "", &["check", "main.izu"]);
    let expected = "= help: `shop/prices.aion` has the ending of before version 0.10; \
                    rename it to `prices.izu`";
    let errors = stderr(&out).replace('\\', "/");
    assert!(errors.contains(expected), "{errors}");

    let out = isimud_in(&dir, "old", &["check"]);
    assert!(
        stderr(&out).contains("rename `aion.toml` to `isimud.toml`"),
        "{}",
        stderr(&out)
    );
}
