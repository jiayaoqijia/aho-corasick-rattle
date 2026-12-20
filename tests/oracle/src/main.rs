// Copyright 2026 The aho-corasick-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Writes random lists of patterns and random texts, with what the Rust crate finds.
//
// A line `new KIND CASE PATTERNS` gives a searcher. KIND is 0 for Standard, 1 for LeftmostFirst and 2 for
// LeftmostLongest, and CASE is 1 if case doesn't count. The lines after it are searches with it:
// `in TEXT START END ANCHORED FIND ITER ALL BYTES STR`. FIND, ITER and ALL are the matches of `find`, `find_iter` and
// `find_overlapping_iter`, with three numbers for each: pattern, start and end. BYTES and STR are the results of
// `replace_all_bytes` and `replace_all`, which get the text of `replacement` below for each pattern. A text is written
// as `x` and two hex digits for each byte. `-` is an empty list, and `.` says that the crate wasn't asked.

use aho_corasick::{AhoCorasick, Anchored, Input, Match, MatchKind, StartKind};
use std::fmt::Write;

struct Random(u64);

impl Random {
    fn below(&mut self, limit: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % limit as u64) as usize
    }

    fn one<'a, T>(&mut self, all: &'a [T]) -> &'a T {
        &all[self.below(all.len())]
    }

    fn word(&mut self, letters: &[&[u8]], len: usize) -> Vec<u8> {
        (0..len).flat_map(|_| self.one(letters).to_vec()).collect()
    }
}

fn shown(bytes: &[u8]) -> String {
    let mut all = "x".to_string();
    for byte in bytes {
        write!(all, "{byte:02x}").unwrap();
    }
    all
}

fn listed(matches: &[Match]) -> String {
    if matches.is_empty() {
        return "-".to_string();
    }
    let all: Vec<String> =
        matches.iter().map(|m| format!("{},{},{}", m.pattern().as_usize(), m.start(), m.end())).collect();
    all.join(",")
}

// What replaces this pattern. Some of these are empty, and some are long.
fn replacement(p: usize) -> String {
    match p % 4 {
        0 => format!("<{p}>"),
        1 => String::new(),
        2 => "é".to_string(),
        _ => format!("{p}").repeat(5),
    }
}

// How the patterns and the texts of a run are made.
struct Family {
    letters: Vec<Vec<u8>>,
    counts: Vec<usize>,
    shortest: usize,
    longest: usize,
    text: usize,
    // About one part in so many of a text is a pattern.
    rare: usize,
}

struct Counts {
    searchers: usize,
    searches: usize,
    twice: usize,
    skipping: usize,
}

// If a pattern is empty, then it matches everywhere. So each leftmost match starts where the last one ended or one byte
// later, and the last one ends with the text.
fn has_gap(all: &[Match], start: usize, end: usize) -> bool {
    let mut last = start;
    for (i, m) in all.iter().enumerate() {
        if m.start() > last + (i > 0) as usize {
            return true;
        }
        last = m.end();
    }
    start <= end && (all.is_empty() || last != end)
}

fn run(random: &mut Random, family: &Family, texts: usize, counts: &mut Counts, out: &mut String) {
    let letters: Vec<&[u8]> = family.letters.iter().map(|x| x.as_slice()).collect();
    let mut patterns: Vec<Vec<u8>> = Vec::new();
    for _ in 0..*random.one(&family.counts) {
        let len = family.shortest + random.below(family.longest - family.shortest + 1);
        let mut pattern = random.word(&letters, len);
        // Some patterns are the same as an earlier one, or a part of it.
        if !patterns.is_empty() && random.below(6) == 0 {
            let other = random.one(&patterns).clone();
            let from = random.below(other.len() + 1);
            let to = from + random.below(other.len() - from + 1);
            if to - from >= family.shortest {
                pattern = other[from..to].to_vec();
            }
        }
        // Some start or end inside a character.
        if random.below(4) == 0 && pattern.len() > family.shortest {
            if random.below(2) == 0 {
                pattern.remove(0);
            } else {
                pattern.pop();
            }
        }
        patterns.push(pattern);
    }
    let kind = random.below(3);
    let ignores_case = random.below(3) == 0;
    let match_kind = [MatchKind::Standard, MatchKind::LeftmostFirst, MatchKind::LeftmostLongest][kind];
    let searcher = AhoCorasick::builder()
        .match_kind(match_kind)
        .ascii_case_insensitive(ignores_case)
        .start_kind(StartKind::Both)
        .build(&patterns)
        .unwrap();
    let with: Vec<String> = (0..patterns.len()).map(replacement).collect();
    let has_empty = patterns.iter().any(|p| p.is_empty());
    let list: Vec<String> = patterns.iter().map(|p| shown(p)).collect();
    let list = if list.is_empty() { "-".to_string() } else { list.join(",") };
    writeln!(out, "new {kind} {} {list}", ignores_case as usize).unwrap();
    counts.searchers += 1;
    for _ in 0..texts {
        let len = random.below(family.text + 1);
        let mut text: Vec<u8> = Vec::new();
        while text.len() < len {
            if !patterns.is_empty() && random.below(family.rare) == 0 {
                let mut part = random.one(&patterns).clone();
                if random.below(3) == 0 {
                    for byte in &mut part {
                        if random.below(2) == 0 && byte.is_ascii_alphabetic() {
                            *byte ^= 32;
                        }
                    }
                }
                text.extend(part);
                text.extend_from_slice(random.one(&letters));
            } else {
                text.extend_from_slice(random.one(&letters));
            }
        }
        let (mut start, mut end) = (0, text.len());
        if random.below(2) == 0 {
            end = random.below(text.len() + 1);
            // The start may be one past the end.
            start = random.below(end + 2);
        }
        let is_whole = start == 0 && end == text.len();
        let is_anchored = random.below(4) == 0;
        let input = || {
            let mode = if is_anchored { Anchored::Yes } else { Anchored::No };
            Input::new(&text).span(start..end).anchored(mode)
        };
        let found: Vec<Match> = searcher.find(input()).into_iter().collect();
        assert_eq!(searcher.is_match(input()), !found.is_empty());
        let all: Vec<Match> = searcher.find_iter(input()).collect();
        // The crate leaves out some empty matches, although its documentation promises the match that starts first.
        // With the patterns `ab` and ``, it finds 1..3 in `aab` and not 0..0. Such a search is no test.
        if kind != 0 && has_empty && !is_anchored && has_gap(&all, start, end) {
            counts.skipping += 1;
            continue;
        }
        write!(out, "in {} {start} {end} {}", shown(&text), is_anchored as usize).unwrap();
        write!(out, " {} {}", listed(&found), listed(&all)).unwrap();
        if kind == 0 && !is_anchored {
            // The crate gives some empty matches twice. The second time is left out.
            let mut all: Vec<Match> = Vec::new();
            for m in searcher.find_overlapping_iter(input()) {
                if all.iter().rev().take_while(|old| old.end() == m.end()).any(|old| *old == m) {
                    assert!(has_empty && m.is_empty());
                    counts.twice += 1;
                } else {
                    all.push(m);
                }
            }
            write!(out, " {}", listed(&all)).unwrap();
        } else {
            write!(out, " .").unwrap();
        }
        if is_whole && !is_anchored {
            write!(out, " {}", shown(&searcher.replace_all_bytes(&text, &with))).unwrap();
        } else {
            write!(out, " .").unwrap();
        }
        match std::str::from_utf8(&text) {
            Ok(text) if is_whole && !is_anchored => {
                writeln!(out, " {}", shown(searcher.replace_all(text, &with).as_bytes())).unwrap()
            }
            _ => writeln!(out, " .").unwrap(),
        }
        counts.searches += 1;
    }
}

fn letters(all: &str) -> Vec<Vec<u8>> {
    all.chars().map(|c| c.to_string().into_bytes()).collect()
}

fn main() {
    let mut random = Random(0x2545_f491_4f6c_dd1d);
    let mut out = String::new();
    let mut counts = Counts { searchers: 0, searches: 0, twice: 0, skipping: 0 };
    let few = vec![0, 1, 2, 2, 3, 3, 4, 5, 6];
    let many = vec![1, 1, 2, 5, 8, 9, 10, 16, 17, 40, 63, 64, 65, 100];
    let bytes: Vec<Vec<u8>> = (0..=255).map(|b| vec![b]).collect();
    let families = [
        // Short patterns, which overlap often.
        (900, Family { letters: letters("ab"), counts: few.clone(), shortest: 0, longest: 4, text: 24, rare: 9 }),
        (600, Family { letters: letters("abB"), counts: few.clone(), shortest: 1, longest: 5, text: 30, rare: 6 }),
        (300, Family { letters: letters("aAzZ@[`{"), counts: few, shortest: 0, longest: 3, text: 40, rare: 6 }),
        // Characters of one to four bytes.
        (
            400,
            Family {
                letters: letters("aé€😀"),
                counts: vec![1, 2, 3, 5],
                shortest: 1,
                longest: 3,
                text: 40,
                rare: 4,
            },
        ),
        // Longer patterns, for which text is skipped.
        (
            700,
            Family {
                letters: letters("abcdefghijklmnopqrstuvwxyz     "),
                counts: many.clone(),
                shortest: 3,
                longest: 9,
                text: 500,
                rare: 60,
            },
        ),
        (300, Family { letters: letters("aaabC "), counts: many, shortest: 3, longest: 6, text: 300, rare: 40 }),
        // Any bytes.
        (
            300,
            Family {
                letters: bytes.clone(),
                counts: vec![1, 3, 8, 30],
                shortest: 1,
                longest: 6,
                text: 200,
                rare: 20,
            },
        ),
        (20, Family { letters: bytes, counts: vec![256, 700, 2000], shortest: 1, longest: 2, text: 300, rare: 9 }),
    ];
    for (runs, family) in &families {
        for _ in 0..*runs {
            run(&mut random, family, 12, &mut counts, &mut out);
        }
    }
    print!("{out}");
    eprintln!(
        "{} searchers, {} searches, {} matches that the crate gave twice, {} searches where it left out matches",
        counts.searchers, counts.searches, counts.twice, counts.skipping
    );
}
