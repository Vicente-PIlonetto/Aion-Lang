//! `isimud.lock`: the commit of every package from Git, so that a project is made of the same
//! code everywhere.

use std::collections::BTreeMap;

use crate::manifest::{Remote, is_commit};
use crate::toml::{self, Value, quoted};

pub const FILE: &str = "isimud.lock";
const HEADER: &str =
    "# Written by isimud. Keep it with the project, and change it with `isimud fetch --update`.\n";

/// The commit of each thing that some `isimud.toml` asks for.
pub type Lock = BTreeMap<Remote, String>;

pub fn parse(text: &str) -> Result<Lock, String> {
    let mut lock = Lock::new();
    for table in toml::parse(text)? {
        let fail = |message: &str| format!("line {}: {message}", table.line);
        if table.name != "package" || !table.is_one_of_many {
            return Err(fail("expected `[[package]]`"));
        }
        let (mut url, mut tag, mut branch, mut rev) = (None, None, None, None);
        let mut commit = None;
        for entry in table.entries {
            let place = match entry.key.as_str() {
                "git" => &mut url,
                "tag" => &mut tag,
                "branch" => &mut branch,
                "rev" => &mut rev,
                "commit" => &mut commit,
                key => return Err(fail(&format!("unknown key `{key}`"))),
            };
            let Value::Text(text) = entry.value else {
                return Err(fail(&format!("`{}` needs a text", entry.key)));
            };
            *place = Some(text);
        }
        let url = url.ok_or_else(|| fail("`git` is missing"))?;
        let remote = Remote::new(url, tag, branch, rev).map_err(|e| fail(&e))?;
        let commit = commit.filter(|commit| is_commit(commit));
        lock.insert(
            remote,
            commit.ok_or_else(|| fail("`commit` needs the 40 digits of one"))?,
        );
    }
    Ok(lock)
}

pub fn write(lock: &Lock) -> String {
    let mut text = HEADER.to_string();
    for (remote, commit) in lock {
        text += &format!("\n[[package]]\ngit = {}\n", quoted(&remote.url));
        if let Some((key, value)) = remote.reference.to_field() {
            text += &format!("{key} = {}\n", quoted(value));
        }
        text += &format!("commit = {}\n", quoted(commit));
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_written_can_be_read() {
        let commit = "0123456789abcdef0123456789abcdef01234567".to_string();
        let remote = |tag: Option<&str>| {
            Remote::new(
                "https://a.b/c".to_string(),
                tag.map(String::from),
                None,
                None,
            )
            .unwrap()
        };
        let lock = Lock::from([(remote(None), commit.clone()), (remote(Some("v1")), commit)]);
        assert_eq!(parse(&write(&lock)).unwrap(), lock);
        assert!(
            parse("[package]")
                .unwrap_err()
                .contains("expected `[[package]]`")
        );
        let short = "[[package]]\ngit = \"https://a.b/c\"\ncommit = \"--x\"";
        assert!(parse(short).unwrap_err().contains("line 1: `commit` needs"));
    }
}
