// Copyright 2026 The aho-corasick-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times the searches. This file also compiles against the Rust crate `aho-corasick`, with which it compares: see
// README.md.

use aho_corasick::{AhoCorasick, MatchKind};
use std::hint::black_box;
use std::time::Instant;

// The least time of several runs, in microseconds.
struct Least {
    nanos: u64,
    matches: usize,
}

fn report(name: &str, least: &Least) {
    let hundredths = least.nanos / 10;
    println!("{:<48} {:>8} {:>8}.{:02} us", name, least.matches, hundredths / 100, hundredths % 100);
}

fn next(state: u64) -> u64 {
    state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407)
}

const LEN: usize = 100_000;

const COMMON: [&str; 40] = [
    "the", "of", "and", "to", "in", "that", "he", "was", "it", "his", "is", "with", "as", "had", "for", "at", "not",
    "which", "but", "from", "have", "you", "upon", "said", "there", "one", "been", "were", "would", "could", "little",
    "street", "before", "evening", "window", "morning", "nothing", "question", "gentleman", "remarkable",
];

const NAMES: [&str; 5] =
    ["Sherlock Holmes", "John Watson", "Irene Adler", "Inspector Lestrade", "Professor Moriarty"];

// Words in a random order. A name stands at each `rare`-th place, or nowhere if `rare` is 0.
pub fn prose(rare: usize) -> Vec<u8> {
    let mut text: Vec<u8> = Vec::new();
    let mut state: u64 = 20261220;
    let mut words: usize = 0;
    while text.len() < LEN {
        state = next(state);
        words += 1;
        let word = if rare != 0 && words % rare == 0 {
            NAMES[(state >> 33) as usize % 5]
        } else {
            COMMON[(state >> 33) as usize % 40]
        };
        text.extend_from_slice(word.as_bytes());
        text.push(32);
    }
    text.truncate(LEN);
    text
}

// Letters of `from`, at random.
fn letters(from: &[u8], len: usize, seed: u64) -> Vec<u8> {
    let mut text: Vec<u8> = Vec::new();
    let mut state: u64 = seed;
    for _ in 0..len {
        state = next(state);
        text.push(from[(state >> 33) as usize % from.len()]);
    }
    text
}

// Words that no text has, from 5 to 12 letters.
pub fn made_up(count: usize) -> Vec<Vec<u8>> {
    let mut words: Vec<Vec<u8>> = Vec::new();
    for i in 0..count {
        words.push(letters(b"abcdefghijklmnopqrstuvwxyz", 5 + i % 8, 7919 * (i as u64 + 1)));
    }
    words
}

fn names() -> Vec<Vec<u8>> {
    let mut words: Vec<Vec<u8>> = Vec::new();
    for name in NAMES {
        words.push(name.as_bytes().to_vec());
    }
    words
}

fn listed(list: &[&str]) -> Vec<Vec<u8>> {
    let mut words: Vec<Vec<u8>> = Vec::new();
    for word in list {
        words.push(word.as_bytes().to_vec());
    }
    words
}

fn build(patterns: &[Vec<u8>], kind: MatchKind, any_case: bool) -> AhoCorasick {
    AhoCorasick::builder().match_kind(kind).ascii_case_insensitive(any_case).build(patterns).unwrap()
}

const RUNS: usize = 60;

fn all_matches(name: &str, patterns: &[Vec<u8>], kind: MatchKind, any_case: bool, text: &[u8]) {
    with_searcher(name, &build(patterns, kind, any_case), text);
}

pub fn with_searcher(name: &str, searcher: &AhoCorasick, text: &[u8]) {
    let mut least = Least { nanos: u64::MAX, matches: 0 };
    for _ in 0..RUNS {
        let start = Instant::now();
        let mut count = 0;
        for found in searcher.find_iter(black_box(text)) {
            count += 1;
            black_box(found.end());
        }
        let nanos = start.elapsed().as_nanos() as u64;
        least.nanos = if nanos < least.nanos { nanos } else { least.nanos };
        least.matches = count;
    }
    report(name, &least);
}

fn overlapping(name: &str, patterns: &[Vec<u8>], text: &[u8]) {
    let searcher = build(patterns, MatchKind::Standard, false);
    let MatchKind::Standard = searcher.match_kind() else {
        return;
    };
    let mut least = Least { nanos: u64::MAX, matches: 0 };
    for _ in 0..RUNS {
        let start = Instant::now();
        let mut count = 0;
        for found in searcher.find_overlapping_iter(black_box(text)) {
            count += 1;
            black_box(found.end());
        }
        let nanos = start.elapsed().as_nanos() as u64;
        least.nanos = if nanos < least.nanos { nanos } else { least.nanos };
        least.matches = count;
    }
    report(name, &least);
}

fn replaced(name: &str, patterns: &[Vec<u8>], with: &[&str], text: &[u8]) {
    let searcher = build(patterns, MatchKind::LeftmostFirst, false);
    if with.len() != searcher.patterns_len() {
        return;
    }
    let text = String::from_utf8(text.to_vec()).unwrap();
    let mut least = Least { nanos: u64::MAX, matches: 0 };
    for _ in 0..RUNS {
        let start = Instant::now();
        let new = searcher.replace_all(black_box(&text), with);
        let nanos = start.elapsed().as_nanos() as u64;
        least.nanos = if nanos < least.nanos { nanos } else { least.nanos };
        least.matches = new.len();
    }
    report(name, &least);
}

// Many short texts, one search in each.
fn short(name: &str, patterns: &[Vec<u8>], text: &[u8], len: usize) {
    let searcher = build(patterns, MatchKind::LeftmostFirst, false);
    let mut least = Least { nanos: u64::MAX, matches: 0 };
    for _ in 0..RUNS {
        let start = Instant::now();
        let mut count = 0;
        let mut at = 0;
        while at + len <= text.len() {
            if searcher.is_match(black_box(&text[at..at + len])) {
                count += 1;
            }
            at += len;
        }
        let nanos = start.elapsed().as_nanos() as u64;
        least.nanos = if nanos < least.nanos { nanos } else { least.nanos };
        least.matches = count;
    }
    report(name, &least);
}

fn built(name: &str, patterns: &[Vec<u8>], kind: MatchKind) {
    let mut least = Least { nanos: u64::MAX, matches: patterns.len() };
    for _ in 0..RUNS {
        let start = Instant::now();
        black_box(build(black_box(patterns), kind, false));
        let nanos = start.elapsed().as_nanos() as u64;
        least.nanos = if nanos < least.nanos { nanos } else { least.nanos };
    }
    report(name, &least);
}

pub fn all() {
    let plain = prose(0);
    let rare = prose(400);
    let often = prose(10);
    let acid = letters(b"acgt", LEN, 4711);
    let first = MatchKind::LeftmostFirst;
    let longest = MatchKind::LeftmostLongest;
    let standard = MatchKind::Standard;
    let names = names();
    let one = listed(&["Sherlock Holmes"]);
    let short_words = listed(&["the", "and", "of", "in"]);
    let dna = listed(&["gattaca", "acgtacgt", "ttttcccc", "cagcagcag"]);

    all_matches("1 name, rare, leftmost first", &one, first, false, &rare);
    all_matches("5 names, none there, leftmost first", &names, first, false, &plain);
    all_matches("5 names, rare, leftmost first", &names, first, false, &rare);
    all_matches("5 names, rare, leftmost longest", &names, longest, false, &rare);
    all_matches("5 names, rare, standard", &names, standard, false, &rare);
    all_matches("5 names, rare, any case", &names, first, true, &rare);
    all_matches("5 names, often, leftmost first", &names, first, false, &often);
    all_matches("4 short words, leftmost first", &short_words, first, false, &plain);
    all_matches("4 short words, standard", &short_words, standard, false, &plain);
    all_matches("4 motifs in DNA, leftmost first", &dna, first, false, &acid);
    all_matches("50 made-up words, leftmost first", &made_up(50), first, false, &plain);
    all_matches("500 made-up words, leftmost first", &made_up(500), first, false, &plain);
    all_matches("5000 made-up words, leftmost first", &made_up(5000), first, false, &plain);
    all_matches("5000 made-up words, standard", &made_up(5000), standard, false, &plain);
    overlapping("4 short words, overlapping", &short_words, &plain);
    overlapping("5 names, rare, overlapping", &names, &rare);
    replaced("5 names, often, replace_all", &names, &["A", "B", "C", "D", "E"], &often);
    short("5 names, is_match in texts of 50 bytes", &names, &rare, 50);
    built("build, 5 names", &names, first);
    built("build, 500 made-up words", &made_up(500), first);
    built("build, 5000 made-up words", &made_up(5000), first);
}
