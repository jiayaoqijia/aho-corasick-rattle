// Copyright 2026 The aho-corasick-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Does the searches in the files named on the command line, which tests/oracle wrote, and compares what is found with
// what the Rust crate found.

use aho_corasick::{AhoCorasick, Anchored, Input, Match, MatchKind, Span};

// The parts of a text between these bytes.
fn parts(text: &[u8], end: u8) -> Vec<&[u8]> {
    let mut all: Vec<&[u8]> = Vec::new();
    let mut start = 0;
    let mut i = 0;
    while i <= text.len() {
        if i == text.len() || text[i] == end {
            all.push(&text[start..i]);
            start = i + 1;
        }
        i += 1;
    }
    all
}

fn number(shown: &[u8]) -> usize {
    let mut n = 0;
    for &c in shown {
        n = n * 10 + (c - b'0') as usize;
    }
    n
}

fn digit(c: u8) -> u8 {
    if c < b'a' { c - b'0' } else { c - b'a' + 10 }
}

// `x` and two hex digits for each byte.
fn bytes_of(shown: &[u8]) -> Vec<u8> {
    let mut all: Vec<u8> = Vec::new();
    let mut i = 1;
    while i < shown.len() {
        all.push(digit(shown[i]) * 16 + digit(shown[i + 1]));
        i += 2;
    }
    all
}

fn decimal(all: &mut Vec<u8>, n: usize) {
    if n >= 10 {
        decimal(all, n / 10);
    }
    all.push(b'0' + (n % 10) as u8);
}

fn add(all: &mut Vec<u8>, m: Match) {
    if !all.is_empty() {
        all.push(b',');
    }
    decimal(all, m.pattern().as_usize());
    all.push(b',');
    decimal(all, m.start());
    all.push(b',');
    decimal(all, m.end());
}

// Whether these are the matches in the file.
fn same(all: &Vec<u8>, shown: &[u8]) -> bool {
    if all.is_empty() { shown == b"-" } else { all.as_slice() == shown }
}

// What replaces this pattern, as in tests/oracle.
fn replacement(p: usize) -> String {
    let mut shown: Vec<u8> = Vec::new();
    decimal(&mut shown, p);
    let shown = String::from_utf8(shown).unwrap();
    let mut all = String::new();
    if p % 4 == 0 {
        all.push('<');
        all.push_str(&shown);
        all.push('>');
    } else if p % 4 == 2 {
        all.push_str("é");
    } else if p % 4 == 3 {
        for _ in 0..5 {
            all.push_str(&shown);
        }
    }
    all
}

fn searcher_of(words: &Vec<&[u8]>) -> (AhoCorasick, Vec<String>) {
    let mut patterns: Vec<Vec<u8>> = Vec::new();
    if words[3] != b"-" {
        for shown in parts(words[3], b',') {
            patterns.push(bytes_of(shown));
        }
    }
    let kind = match number(words[1]) {
        0 => MatchKind::Standard,
        1 => MatchKind::LeftmostFirst,
        _ => MatchKind::LeftmostLongest,
    };
    let mut builder = AhoCorasick::builder();
    let searcher = builder.match_kind(kind).ascii_case_insensitive(words[2] == b"1").build(&patterns).unwrap();
    assert!(searcher.patterns_len() == patterns.len());
    assert!(searcher.match_kind() == kind);
    let mut with: Vec<String> = Vec::new();
    for p in 0..patterns.len() {
        with.push(replacement(p));
    }
    (searcher, with)
}

fn search(searcher: &AhoCorasick, with: &Vec<String>, words: &Vec<&[u8]>) -> bool {
    let text = bytes_of(words[1]);
    let (start, end) = (number(words[2]), number(words[3]));
    let mode = if words[4] == b"1" { Anchored::Yes } else { Anchored::No };
    if start > text.len() + 1 || end > text.len() || start > end + 1 {
        return false;
    }
    let input = Input::new(&text).span(Span { start, end }).anchored(mode);
    assert!(input.start() == start && input.end() == end && input.get_anchored() == mode);
    assert!(input.is_done() == (start > end));
    let mut good = true;

    let mut found: Vec<u8> = Vec::new();
    if let Some(m) = searcher.find(input) {
        add(&mut found, m);
        assert!(m.len() == m.end().wrapping_sub(m.start()) && m.is_empty() == (m.len() == 0));
        assert!(m.span() == Span { start: m.start(), end: m.end() });
    }
    good = good && same(&found, words[5]);
    good = good && searcher.is_match(input) == !found.is_empty();

    let mut found: Vec<u8> = Vec::new();
    let mut all = searcher.find_iter(input);
    while let Some(m) = all.next() {
        add(&mut found, m);
    }
    assert!(all.next().is_none());
    good = good && same(&found, words[6]);

    let mut asked = false;
    if let (MatchKind::Standard, Anchored::No) = (searcher.match_kind(), input.get_anchored()) {
        let mut found: Vec<u8> = Vec::new();
        let mut all = searcher.find_overlapping_iter(input);
        while let Some(m) = all.next() {
            add(&mut found, m);
        }
        assert!(all.next().is_none());
        asked = true;
        good = good && same(&found, words[7]);
    }
    good = good && asked == (words[7] != b".");

    if with.len() != searcher.patterns_len() {
        return false;
    }
    if words[8] != b"." {
        good = good && searcher.replace_all_bytes(&text, with) == bytes_of(words[8]);
    }
    if words[9] != b"." {
        let text = String::from_utf8(text).unwrap();
        good = good && searcher.replace_all(&text, with).into_bytes() == bytes_of(words[9]);
    }
    good
}

fn replay(data: &[u8]) -> (usize, usize) {
    let (mut passed, mut failed) = (0, 0);
    let mut now: Option<(AhoCorasick, Vec<String>)> = None;
    for line in parts(data, b'\n') {
        if line.is_empty() {
            continue;
        }
        let words = parts(line, b' ');
        if words[0] == b"new" {
            now = Some(searcher_of(&words));
        } else if let Some((searcher, with)) = &now {
            if search(searcher, with, &words) {
                passed += 1;
            } else {
                failed += 1;
                if failed < 10 {
                    println!("failed: {}", String::from_utf8_lossy(line));
                }
            }
        }
    }
    (passed, failed)
}

// Too long for a table whose rows have 512 entries.
fn too_large() {
    let mut pattern: Vec<u8> = Vec::new();
    for i in 0..1usize << 22 {
        pattern.push(i as u8);
    }
    assert!(AhoCorasick::new(&[pattern]).is_err());
}

// The matches, as in the files.
fn listed(kind: MatchKind, patterns: &[&str], text: &str) -> Vec<u8> {
    let mut builder = AhoCorasick::builder();
    let searcher = builder.match_kind(kind).build(patterns).unwrap();
    let mut all: Vec<u8> = Vec::new();
    for m in searcher.find_iter(text) {
        add(&mut all, m);
    }
    all
}

// An empty pattern matches everywhere. The Rust crate leaves some of these out, so they aren't in the files.
fn empty_matches() {
    assert!(listed(MatchKind::LeftmostFirst, &["ab", ""], "aab") == b"1,0,0,0,1,3");
    assert!(listed(MatchKind::LeftmostLongest, &["", "ab"], "aab") == b"0,0,0,1,1,3");
    assert!(listed(MatchKind::LeftmostFirst, &["", "ab"], "aab") == b"0,0,0,0,1,1,0,2,2,0,3,3");
    assert!(listed(MatchKind::LeftmostFirst, &["abc", ""], "ababc") == b"1,0,0,1,1,1,0,2,5");
}

fn main() {
    too_large();
    empty_matches();
    let (mut passed, mut failed) = (0, 0);
    for path in std::env::args().skip(1) {
        let data = std::fs::read(&path).unwrap();
        let (p, f) = replay(&data);
        passed += p;
        failed += f;
    }
    println!("{passed} passed, {failed} failed");
    if passed == 0 || failed > 0 {
        std::process::exit(1);
    }
}
