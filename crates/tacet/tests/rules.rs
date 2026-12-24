// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! The rules of `CLAUDE.md` a file can break.

use std::path::{Path, PathBuf};

const FILE: usize = 500;
const CRATE: usize = 5_000;
const DOC: usize = 24_000;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().nth(2).unwrap().to_path_buf()
}

fn files(folder: &Path, end: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for entry in std::fs::read_dir(folder).unwrap().map(|entry| entry.unwrap().path()) {
        let name = entry.file_name().unwrap().to_string_lossy().into_owned();
        match entry.is_dir() {
            true if name != "target" && !name.starts_with('.') => out.extend(files(&entry, end)),
            false if name.ends_with(end) => out.push((entry.to_string_lossy().replace('\\', "/"), std::fs::read_to_string(&entry).unwrap())),
            _ => {}
        }
    }
    out
}

fn code(text: &str) -> usize {
    text.lines().map(str::trim).filter(|line| !line.is_empty() && !line.starts_with("//")).count()
}

#[test]
fn every_source_is_under_its_ceiling_and_names_its_licence() {
    for folder in std::fs::read_dir(root().join("crates")).unwrap().map(|entry| entry.unwrap().path()) {
        let sources = files(&folder, ".rs");
        for (at, text) in &sources {
            assert!(code(text) <= FILE, "{at} holds {} lines of code", code(text));
            assert!(text.contains("SPDX-License-Identifier: GPL-3.0-or-later"), "{at}");
        }
        let own: usize = sources.iter().filter(|(at, _)| !at.contains("tests")).map(|(_, text)| code(text)).sum();
        assert!(own <= CRATE, "{} holds {own} lines of code", folder.display());
    }
}

#[test]
fn every_doc_states_its_status_is_short_and_links_what_is_there() {
    for (at, text) in files(&root(), ".md").into_iter().filter(|(at, _)| !at.ends_with("AGENTS.md")) {
        let status = text.lines().find_map(|line| line.strip_prefix("**Status:** ")).unwrap_or_default();
        assert!(["built, ", "partly built, ", "design, ", "superseded, ", "record, "].iter().any(|kind| status.starts_with(kind)), "{at}");
        assert!(text.chars().count() <= DOC, "{at}");
        let links = text.match_indices("](").filter_map(|(from, _)| text[from + 2..].split_once(')')).map(|(to, _)| to.split('#').next().unwrap());
        for link in links.filter(|to| !to.is_empty() && !to.starts_with("http")) {
            assert!(Path::new(&at).parent().unwrap().join(link).exists(), "{at} links {link}");
        }
    }
}
