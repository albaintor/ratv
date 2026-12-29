//! Checks that the tests do not spawn a task and drop its handle: a panic in
//! such a task does not fail the test. A task of a fake device is spawned
//! with `spawn_fake` (`tests/support/close.rs`), which fails the test when
//! the task panics. Each other task keeps its handle, so the test can await
//! it.
//!
//! The check reads the code as text, so it has limits. It finds a
//! `tokio::spawn(` call that starts a line, does not follow a `=`, and
//! whose closing bracket is followed by `;`. Not seen: a handle that is kept
//! and never awaited, a spawn call that does not start its line, and a call
//! under another name. A bracket in a string or in a comment inside the call
//! counts as code. Unit tests in `src/` are not checked.

#![allow(clippy::unwrap_used, reason = "tests may unwrap")]

use std::path::{Path, PathBuf};

/// The call that the check looks for.
const SPAWN: &str = "tokio::spawn(";

/// Adds each `.rs` file in `dir` and in the folders in it to `files`.
fn collect(dir: &Path, files: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            collect(&path, files);
        } else if path.extension().is_some_and(|e| e == "rs") {
            files.push(path);
        }
    }
}

/// The numbers of the lines in `text` that start a spawn call whose handle
/// is dropped.
fn dropped_spawns(text: &str) -> Vec<usize> {
    let mut found = Vec::new();
    let mut at = 0;
    for (number, line) in text.split_inclusive('\n').enumerate() {
        let start = at + (line.len() - line.trim_start_matches([' ', '\t']).len());
        at += line.len();
        let Some(rest) = text[start..].strip_prefix(SPAWN) else {
            continue;
        };
        // The value of a `let` whose `=` ends the line above.
        if text[..start].trim_end().ends_with('=') {
            continue;
        }
        // The text after the bracket that closes the call.
        let mut depth = 1_usize;
        let after = rest.char_indices().find_map(|(i, c)| {
            match c {
                '(' => depth += 1,
                ')' => depth -= 1,
                _ => {}
            }
            (depth == 0).then(|| &rest[i + 1..])
        });
        if after.is_some_and(|after| after.trim_start().starts_with(';')) {
            found.push(number + 1);
        }
    }
    found
}

#[test]
fn spawned_tasks_keep_their_handle() {
    let mut files = Vec::new();
    collect(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests"),
        &mut files,
    );
    assert!(files.len() > 5, "test files not found: {files:?}");
    let mut found = Vec::new();
    for file in &files {
        let text = std::fs::read_to_string(file).unwrap();
        for line in dropped_spawns(&text) {
            found.push(format!("{}:{line}", file.display()));
        }
    }
    assert!(
        found.is_empty(),
        "a spawned task drops its handle; use `spawn_fake` for a task of a \
         fake device, or keep the handle and await it: {found:#?}"
    );
}

#[test]
fn dropped_spawns_are_found_in_each_form() {
    // One line and several lines.
    assert_eq!(dropped_spawns("    tokio::spawn(task(a, b));\n"), [1]);
    let lines = "fn f() {\n    tokio::spawn(async move {\n        run(a).await;\n    });\n}\n";
    assert_eq!(dropped_spawns(lines), [2]);
    // Two calls, the second one after an empty line and at the line start.
    let two = "    tokio::spawn(a());\n\ntokio::spawn(b());\n";
    assert_eq!(dropped_spawns(two), [1, 3]);
    // A handle that is kept, returned or awaited.
    assert_eq!(dropped_spawns("let task = tokio::spawn(task(a));\n"), []);
    let wrapped = "    let task =\n        tokio::spawn(task(a));\n";
    assert_eq!(dropped_spawns(wrapped), []);
    assert_eq!(dropped_spawns("    tokio::spawn(task(a))\n}\n"), []);
    let awaited = "    tokio::spawn(task(a))\n        .await\n        .unwrap();\n";
    assert_eq!(dropped_spawns(awaited), []);
    // The helper for fake devices.
    assert_eq!(dropped_spawns("    spawn_fake(&log, task(a));\n"), []);
}
