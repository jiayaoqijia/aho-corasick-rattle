// Copyright 2026 The aho-corasick-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! The same benchmark, with the Rust crate. It also times the crate with the kind of automaton that this port has.

#[path = "../../src/times.rs"]
mod times;

use aho_corasick::{AhoCorasick, AhoCorasickKind, MatchKind};

fn main() {
    times::all();
    let text = times::prose(0);
    for count in [500, 5000] {
        let words = times::made_up(count);
        for (name, kind) in [("as it comes", None), ("as a DFA", Some(AhoCorasickKind::DFA))] {
            let searcher =
                AhoCorasick::builder().match_kind(MatchKind::LeftmostFirst).kind(kind).build(&words).unwrap();
            let name = format!("{count} words {name}, {} KiB", searcher.memory_usage() / 1024);
            times::with_searcher(&name, &searcher, &text);
        }
    }
}
