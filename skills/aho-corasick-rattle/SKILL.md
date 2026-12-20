---
name: aho-corasick-rattle
description: "Use aho-corasick-rattle, a proved search for many patterns at once in Rattle (Aho-Corasick): find, find_iter, is_match, replace_all, overlapping matches, leftmost-first and leftmost-longest. Use when Rattle code (.rt files) has to find or replace any of several words, filter text by a word list or tokenize operators, when porting Rust code that uses the `aho-corasick` crate, or when a proof has to say which match a search finds."
license: GPL-3.0-only
---

# aho-corasick-rattle

An `AhoCorasick` searches a text for a list of patterns, in one pass. Here its contracts are proved, so your own proofs
can build on them: a search gives the match that the definition says, and nothing only if there is none.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `aho-corasick-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/aho-corasick-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "aho_corasick_rattle")
   local_path_override(module_name = "aho_corasick_rattle", path = "../aho-corasick-rattle")
   ```

3. Add `"@aho_corasick_rattle//aho_corasick"` to the `deps` of the target in `BUILD.bazel`, beside
   `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use aho_corasick::{AhoCorasick, Anchored, Input, MatchKind};

let words = AhoCorasick::new(&["apple", "pear"]).unwrap();  // an error only if the patterns are very large
let searcher = AhoCorasick::builder()
    .match_kind(MatchKind::LeftmostLongest)                 // Standard if you don't say
    .ascii_case_insensitive(true)
    .build(&["=", "==", "=>"])
    .unwrap();

if let Some(m) = words.find(text) { }                       // m.pattern().as_usize(), m.start(), m.end()
let any = words.is_match(text);
for m in words.find_iter(text) { }                          // matches that don't overlap
for m in words.find_overlapping_iter(text) { }              // all matches, only with the kind Standard
let new = words.replace_all(text, &["orange", "plum"]);     // one text for each pattern
let new = words.replace_all_bytes(bytes, &["orange", "plum"]);
let m = searcher.find(Input::new(text).range(3..9));        // only in this part, and the places count from 0
let m = searcher.find(Input::new(text).anchored(Anchored::Yes)); // only right at the start
```

| Kind | The match that wins |
|:--|:--|
| `Standard` | The one that ends first, and of those the longest |
| `LeftmostFirst` | The one that starts first, and of those the pattern that was given first |
| `LeftmostLongest` | The one that starts first, and of those the longest |

Of patterns that are the same, the first one wins.

- **The default is `Standard`**, as in the Rust crate. With it, `find` gives `b` for the patterns `abc` and `b` in
  `abc`. For replacing and for lexers, one of the leftmost kinds is mostly what is wanted.
- **An empty pattern** matches at every place, also in the middle of a character.
- **`replace_all`** works on a `&str`. A pattern may be a part of a character, and then its match stays as it is.
- **`replace_all` needs `replace_with.len()` to be `searcher.patterns_len()`**, and `find_overlapping_iter` needs the
  kind `Standard` and an input that isn't anchored. The Rust crate panics, and here these are `requires`. In a `.rs`
  file, check it first with `if with.len() != searcher.patterns_len() { return; }` or
  `let MatchKind::Standard = searcher.match_kind() else { return; };`.

Missing are streams, `replace_all_with`, `earliest`, the choice of the automaton, `try_find` and the like, and `Clone`.

## Prove with it

A contract sees a searcher as a record with `kind`, `ignores_case` and `patterns`, a list of lists of bytes. The words
are in `Rattle.aho_corasick.specs`, and [`Matches.antt`](../../aho_corasick/specs/Matches.antt) has all of them.

| Word | Meaning |
|:--|:--|
| `Input` | Where a search looks: `haystack`, `start`, `end`, `is_anchored`. `whole text` is all of a text. |
| `Match` | `pattern`, `start` and `end`, all numbers |
| `IsMatch searcher input m` | The pattern is in the text from `start` to `end`, and `input` allows that |
| `Precedes kind m other` | `m` wins against `other` |
| `Finds searcher input result` | What `find` gives: a match that precedes all others, or nothing if there is none |
| `FindsAll searcher input last matches` | All that `find_iter` gives, if the last match ended at `last` |
| `FindsAfter searcher input last result` | What `find_overlapping_iter` gives after the match `last` |
| `Replaced Passed gives texts haystack from matches result` | The text with these matches replaced |
| `AreBytes gives texts lists` | The patterns that were given have these bytes |
| `fold ignores_case`, `folded ignores_case` | What a byte, or a text, counts as |

After `searcher.find(text)`, the fact is `known.find.ensures.value`. It's a triple: the input that the text was turned
into, how, and `Finds searcher that_input result`.

So this function, which takes the operator at the start of a text, is proved to take the longest one:

```rattle
#[total]
pub fn operator_at(operators: &AhoCorasick, text: &[u8]) -> Option<usize>
    requires { (operators.now.kind ≡ LeftmostLongest) × (operators.now.ignores_case ≡ false) }
    ensures longest {
        (p : ℕ) → result ≡ Some p
        → (own : List ℕ) × (at operators.now.patterns p ≡ Some own) × (take (length own) text.now ≡ own)
          × ((q : ℕ) (other : List ℕ) → at operators.now.patterns q ≡ Some other
            → take (length other) text.now ≡ other → length other ≤ length own)
    }
{
    let found = operators.find(Input::new(text).anchored(Anchored::Yes))?;
    Some(found.pattern().as_usize())
}
```

Its proof is in [`example/proofs/Lib.antt`](../../example/proofs/Lib.antt). The step to copy is this: make the match
that would be against the claim, show `IsMatch` for it, and give it to the second half of `Finds`.

```antt
let rival : Match = record { pattern = q; start = 0; end = length other } in
elim (wins rival (is_match operators text q other other_here other_same)) [ .. ]
```

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
