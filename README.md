<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">aho-corasick-rattle</h1>

<p align="center">
  <strong>A search for many patterns in one pass over the text, proved correct</strong>
  <br />
  The Rust crate <a href="https://github.com/BurntSushi/aho-corasick"><code>aho-corasick</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20aho--corasick%201.1.5-41%2C610%20searches-blue" alt="tested against aho-corasick 1.1.5: 41,610 searches" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/BurntSushi/aho-corasick"><img src="https://img.shields.io/badge/port%20of-aho--corasick-dea584?logo=rust&amp;logoColor=white" alt="port of: aho-corasick" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#which-match-wins">Which match wins</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

This library looks for many words at once. It goes through the text in one pass, whether you give it 5 words or 5,000,
and says which word is where. Use it to find or replace a list of names, to filter text by a list of words, or in a
lexer.

```rust
use aho_corasick::AhoCorasick;

let fruit = AhoCorasick::new(&["apple", "pear", "fig"]).unwrap();
let text = "a fig, an apple and a pear";

let found = fruit.find(text).unwrap();
assert!(found.pattern().as_usize() == 2 && found.start() == 2 && found.end() == 5);

for m in fruit.find_iter(text) {  // fig, apple, pear
    println!("{} at {}", m.pattern().as_usize(), m.start());
}
assert!(fruit.replace_all(text, &["orange", "plum", "date"]) == "a date, an orange and a plum");
```

| Claim | Basis |
|:--|:--|
| Each search gives the matches that a [short definition](aho_corasick/specs/Matches.antt) says, all of them and no others, and nothing reads or writes memory that it shouldn't | **Proved**, for every list of patterns and every text |
| It finds what the Rust crate finds, in 41,610 random searches. In some others, with an empty pattern, [the two differ](#where-it-differs-from-the-rust-crate) | **Tested** |
| It's as fast as the Rust crate or faster in most benchmarks, and up to 11% slower in the others | **Measured**, on one machine |
| How long a search takes, how much memory it uses, and what its timing gives away | **No claim** |

**Related work.** Rattle's standard library proves
[`str::find`](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/library/core/src/str/search.rt)
for one pattern, and so does [memchr-rattle](https://github.com/jiayaoqijia/memchr-rattle) with its `memmem`.
[apenugon/rattle-seeds](https://github.com/apenugon/rattle-seeds/tree/37c92ce4199dd8dd0287f99f08d2b57400cc9342) has a
`memmem` and a `regex` in Rattle, with contracts of their own. A search of GitHub found no other Aho-Corasick automaton
in Rattle.

## Features

- **Proved for every list of patterns and every text**: each search gives exactly the matches that the definition says.
  That holds for empty patterns, patterns that are the same, and an empty list too.
- **All three kinds of the Rust crate**: the match that ends first, the one of the pattern that was given first, or the
  longest one. [This section](#which-match-wins) says more.
- **No panics**: no function panics, and each one ends. What the Rust crate checks when it runs, such as the number of
  replacements, is a condition that the build checks here.
- **Matches that overlap**, searches that don't tell `A` from `a`, and searches in a part of the text or right at its
  start.
- **SIMD**: with up to 64 patterns, the search skips text 32 bytes at a time, and that is proved too.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository, beside it
git clone https://github.com/jiayaoqijia/aho-corasick-rattle.git
cd aho-corasick-rattle
```

Then check every proof, and run the tests:

```bash
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, which needs Rust, and replay them with the
# proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release > ../vectors/aho-corasick.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/aho-corasick.txt
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take one minute more on 32 cores.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "aho_corasick_rattle")
local_path_override(module_name = "aho_corasick_rattle", path = "../aho-corasick-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@aho_corasick_rattle//aho_corasick",
    ],
)
```

Two functions ask for something that the build has to see. `replace_all` needs one text for each pattern, and
`find_overlapping_iter` needs the kind `Standard`. In a `.rs` file, which can't have contracts, check it first:

```rust
if with.len() != searcher.patterns_len() {
    return;
}
let new = searcher.replace_all(&text, with);

let MatchKind::Standard = searcher.match_kind() else {
    return;
};
for m in searcher.find_overlapping_iter(&text) { }
```

## Which match wins

Often several patterns match, at different places or at the same one. Then the kind of the search says which match
counts. These are the words `abc`, `b` and `abcd`, in this order, in the text `xabcd`:

| Kind | What it takes | Here |
|:--|:--|:--|
| `Standard` | The match that ends first. If several end there, the longest one | `b` |
| `LeftmostFirst` | The match that starts first. If several start there, the pattern that was given first, as in most regular expressions | `abc` |
| `LeftmostLongest` | The match that starts first. If several start there, the longest one, as in a lexer | `abcd` |

If two patterns are the same, then the one that was given first wins.

```rust
let searcher = AhoCorasick::builder()
    .match_kind(MatchKind::LeftmostLongest)
    .build(&["abc", "b", "abcd"])
    .unwrap();
assert!(searcher.find("xabcd").unwrap().pattern().as_usize() == 2);
```

`find_iter` then goes on where the last match ended. An empty match right there is passed over, so that the search goes
on.

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contracts speak of patterns,
texts and places, and not of an automaton. [`Matches.antt`](aho_corasick/specs/Matches.antt) has all their words. This
is which match wins, with notes added:

```
Precedes : MatchKind → Match → Match → Type 0
Precedes Standard m other =
    Then m.end other.end                 -- it ends earlier, or at the same place and
      (Then m.start other.start          -- it starts earlier, or at the same place and
        (m.pattern < other.pattern))     -- it was given earlier
Precedes LeftmostFirst m other = Then m.start other.start (m.pattern < other.pattern)
Precedes LeftmostLongest m other = Then m.start other.start (Then other.end m.end (m.pattern < other.pattern))
```

And this is what `find` gives:

```
Finds searcher input none = (m : Match) → ¬ IsMatch searcher input m      -- nothing, only if there is no match at all
Finds searcher input (some m) =
    IsMatch searcher input m                                              -- a match, and it precedes all others
    × ((other : Match) → IsMatch searcher input other → (other ≡ m) ⊎ Precedes searcher.kind m other)
```

```mermaid
flowchart LR
    src["<b>aho_corasick/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>aho_corasick/specs</b><br/>what the contracts mean"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>aho_corasick/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Promise |
|:--|:--|
| `find` | A match that precedes all others in the part of the text that is searched, or nothing if there is no match. |
| `is_match` | `true` exactly if there is a match. |
| `find_iter` | One match after another, each found as `find` does from where the last one ended. An empty match right there is passed over: then the search goes on one byte later. It ends when nothing is left. |
| `find_overlapping_iter` | Every match once, also if several overlap. They come in the order of their ends. At the same end the longest comes first, and of patterns that are the same the first one. |
| `replace_all_bytes` | The text with each match of `find_iter` replaced by the text for its pattern. Nothing else changes. |
| `replace_all` | The same for a `&str`. A match that starts or ends inside a character stays as it is, so the result is a string again. |
| `new`, `build` | A searcher for just these patterns, with these settings. An error comes only if the patterns have more than 4,194,302 bytes together, or if there are 2³¹ - 1 or more of them. |
| `Input` with `range`, `span` and `anchored` | Only the part of the text from `start` to `end` counts. An anchored match starts right at `start`. |

With `ascii_case_insensitive`, `A` to `Z` count as `a` to `z`, and all other bytes only as themselves.

Nothing overflows, and nothing reads outside its memory. [`example`](example) uses the contracts to prove something of
its own: a function that takes the operator at the start of a text, such as `=>` and not `=`, always takes the longest.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The contracts.** A proof shows that the code does what they say, not that they say what you want. They are the
  part to review: the ones in [`aho_corasick/src`](aho_corasick/src), and the 120 lines of
  [`Matches.antt`](aho_corasick/specs/Matches.antt).
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a search takes, how much memory it uses or what can be learnt from its timing. A
program can still end because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list. RustSec lists no advisory for the Rust crate.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 1,087 | 855 | 7,692 |

Most of the proof is about the automaton: that its state always stands for the longest end of the text that a pattern
may go on from, that this is enough to know each match, and that a search for a leftmost match may stop when it does. A
reader can skip that, since the build checks it. The contracts and `Matches.antt` have to be read.

## Design

The patterns make a tree, with a state for each word that begins a pattern. The search walks through it, one state for
each byte of the text. If no pattern goes on with the next byte, it doesn't go back in the text: it goes to the state
for the longest end of what it has read that begins a pattern.

```mermaid
flowchart LR
    s((" ")) -- a --> a(("a")) -- b --> ab(("ab")) -- c --> abc((("abc")))
    s -- b --> b(("b")) -- d --> bd((("bd")))
    ab -. "d: 'abd' begins no pattern,<br/>and 'bd' does" .-> bd
    classDef found fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    class abc,bd found
    class s,a,ab,b step
```

- **One table** has the next state for each state and byte, worked out when the searcher is built. So each byte of the
  text costs one look-up, however many patterns there are. Bytes that are in no pattern share a column.
- **The kinds differ in how the table is made.** With `Standard`, the search takes the first match that it sees. For
  `LeftmostFirst`, a pattern that starts with an earlier one is left out, since it can't win. For both leftmost kinds,
  after a match the table has no way to a word that starts later. So the search ends by itself, and the last match that
  it saw is the answer.
- **Text where no pattern starts is skipped**, if there are at most 64 patterns of 3 bytes or more. Two tables of 16
  bytes say for each half of a byte which patterns may have it at their first place, and as many for the next three
  places. One AVX2 instruction looks up 32 bytes at once. This method is known as Teddy, and comes from
  [Hyperscan](https://github.com/intel/hyperscan). If the places come too close to each other, then the search stops
  skipping for a while.

The table takes 4 bytes for each state and column, and may have up to 2³¹ entries. If it would be larger, `build` gives
an error. All patterns together may have 4,194,302 bytes, and then it never does.

The Rust crate has three automata and picks one. With up to 100 patterns it takes a table like this one, and with more
a form that uses less memory and is slower. It has Teddy too, but only for the leftmost kinds, and only if case counts.
Otherwise it skips text only if the patterns have few different bytes to look for. Here the same method serves all
kinds.

## API

| Part | Functions |
|:--|:--|
| Build | `AhoCorasick::new`, `AhoCorasick::builder`, and `AhoCorasickBuilder` with `match_kind`, `ascii_case_insensitive` and `build` |
| Search | `find`, `is_match`, `find_iter`, `find_overlapping_iter` |
| Replace | `replace_all`, `replace_all_bytes` |
| Ask | `patterns_len`, `match_kind` |
| `Input` | `new`, `range`, `span`, `anchored`, `haystack`, `start`, `end`, `get_span`, `get_range`, `get_anchored`, `is_done` |
| `Match` | `pattern`, `start`, `end`, `span`, `range`, `len`, `is_empty` |

A searcher takes any slice of patterns that are `AsRef<[u8]>`, such as `&[&str]` or `&[Vec<u8>]`. A search takes a
`&str`, a `&[u8]`, a `&String`, a `&Vec<u8>`, a `&[u8; N]` or an `Input`, which also says where to search:

```rust
let operators = AhoCorasick::builder()
    .match_kind(MatchKind::LeftmostLongest)
    .build(&["=", "==", "=>", "<", "<="])
    .unwrap();
let found = operators.find(Input::new(b"=> x").anchored(Anchored::Yes));  // only right at the start
```

### Where it differs from the Rust crate

The tests showed two differences from version 1.1.5 of the crate. Both concern empty patterns, which match at every
place.

- **The crate leaves out some empty matches.** With the kinds `LeftmostFirst` and `LeftmostLongest`, it can pass over an
  empty match and give one that starts later. With the patterns `ab` and the empty one in the text `aab`, its first
  match is `ab` at 1. Its documentation promises the leftmost match, which is the empty one at 0, and this library gives
  that. The crate has an [open issue](https://github.com/BurntSushi/aho-corasick/issues/173) about this. Its `Standard`
  and anchored searches have all of them.
- **The crate gives some empty matches twice** in `find_overlapping_iter`, as with the empty pattern and `ab` in `xab`.
  Here each match comes once.

Two more differences are on purpose. An anchored search works with every searcher here, and in the crate only if the
builder was told so. And the crate panics if the number of replacements is wrong, if the kind isn't `Standard` for
matches that overlap, or if an `Input` goes past the text's end. Here the build refuses such a call.

### What is missing

- **Searches**: those in a stream, such as `stream_find_iter`, the state by state `find_overlapping`, and
  `Input::earliest`.
- **Anchored searches for matches that overlap.** The crate has them, and also gives matches there that start later.
- **Replacing** with a closure or into a writer, as in `replace_all_with`.
- **Settings of the builder**: `kind`, `start_kind`, `prefilter`, `dense_depth` and `byte_classes`. The automaton is
  always a table, which takes more memory than the Rust crate's other forms.
- **The modules** `automaton`, `dfa`, `nfa` and `packed`.
- **Small parts**: the `try_` functions, `min_pattern_len`, `max_pattern_len`, `memory_usage`, `kind`, `start_kind` and
  `Clone`. The patterns are a slice here, and in the crate any iterator.

## Use it with an AI model

[`skills/aho-corasick-rattle`](skills/aho-corasick-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/aho-corasick-rattle
/plugin install aho-corasick-rattle@aho-corasick-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/aho-corasick-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Find each of these 200 names in the text, also if the case differs, and prove that none is missed.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`aho_corasick/src`](aho_corasick/src) | The code, with its contracts: the searches, the iterators, the builder, the tree, the automaton, and the part that skips text |
| [`aho_corasick/specs`](aho_corasick/specs) | What the contracts mean. `Matches.antt` is for readers, and the other files are for the proofs |
| [`aho_corasick/proofs`](aho_corasick/proofs) | The proofs |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that records what the Rust crate does |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays it |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program replays 41,610 random searches with 3,520 searchers, and compares each result with that of the Rust
crate 1.1.5: `find`, `is_match` and `find_iter` each time, and the overlapping matches and the replaced texts where the
crate has them. The lists have up to 2,000 patterns, also empty ones and equal ones, and are of all three kinds. The
texts have up to 500 bytes, and some searches are anchored or look at a part of the text. The
[quickstart](#quickstart) has the commands.

In 630 more searches the crate left out an empty match, and 3,802 times it gave one twice. These are [the two
differences](#where-it-differs-from-the-rust-crate) from above, and they aren't compared. The test has a few cases of
its own for them.

<details>
<summary><b>Twenty-nine planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- the kind that the builder is told isn't kept
- the part that sorts the bytes forgets that case doesn't count
- a pattern gets another length
- `Z` stays a capital letter if case doesn't count
- a pattern gets the number of the one before
- `LeftmostLongest` leaves out a pattern that starts with an earlier one
- `LeftmostLongest` doesn't stop after a match
- a leftmost search goes on after an empty match
- a pattern that is the end of another one is missed
- the states are done in the wrong order
- the table doesn't say that a state has a match
- `LeftmostFirst` takes the match that ends first
- `find` misses an empty match at the end of the text
- an anchored match starts later than it should
- an anchored search takes a pattern that is only the end of what was read
- `is_match` overlooks empty matches
- `find_iter` doesn't go on after an empty match
- `find_iter` goes back to the start of the last match
- `find_overlapping_iter` leaves out a shorter match at the same end
- `find_overlapping_iter` leaves out a pattern that is the same as another one
- `find_overlapping_iter` leaves out an empty match at the end
- `replace_all` keeps what it replaces
- `replace_all_bytes` writes the text before a match again
- `span` forgets that the search is anchored
- skipping text leaves out a place between two steps
- skipping goes up to the end, where a short pattern may still start
- skipping misses a capital `A`
- skipping for a single pattern forgets that case doesn't count
- skipping looks up the wrong half of a byte

Some proofs name the steps of the code, so a build also refuses a change there that does no harm. Each bug was
therefore read against its contract too, and breaks it, or the contract of a part inside.

</details>

## Benchmarks

Microseconds for a text of 100,000 bytes, or for one `build`, and the lower the better. `Rust` is `aho-corasick` 1.1.5,
compiled by rustc 1.97 with LTO, as it comes and with `-C target-feature=+avx2`, which Rattle always assumes. Both find
the same number of matches.

| | This crate | Rust, as it comes | Rust, with AVX2 |
|:--|--:|--:|--:|
| 1 name, `LeftmostFirst` | **3.3** | **3.3** | 3.4 |
| 5 names, none is there, `LeftmostFirst` | **10.1** | 15.2 | 15.2 |
| 5 names, `LeftmostFirst` | **13.3** | 17.8 | 17.8 |
| 5 names, `LeftmostLongest` | **13.6** | 17.8 | 17.8 |
| 5 names, `Standard` | **13.6** | 178 | 178 |
| 5 names, `LeftmostFirst`, in any case | **13.6** | 178 | 178 |
| 5 names, `find_overlapping_iter` | **13.4** | 178 | 178 |
| 5 names that come often, `LeftmostFirst` | 95.0 | **85.9** | 86.9 |
| The same, `replace_all` | 104 | 102 | **99.9** |
| 5 names, `is_match` in 2,000 texts of 50 bytes | **58.5** | 61.3 | 59.1 |
| 4 short words, `LeftmostFirst` | 265 | 262 | **261** |
| 4 short words, `Standard` | **251** | 292 | 284 |
| 4 short words, `find_overlapping_iter` | **226** | 263 | 263 |
| 4 patterns in DNA, `LeftmostFirst` | **176** | 178 | 178 |
| 50 words, `LeftmostFirst` | **33.0** | 41.2 | 41.3 |
| 500 words, `LeftmostFirst` | **186** | 944 | 973 |
| 5,000 words, `LeftmostFirst` | **230** | 757 | 801 |
| 5,000 words, `Standard` | **230** | 790 | 719 |
| `build`, 5 names | **7.6** | 50.0 | 42.5 |
| `build`, 500 words | **414** | 462 | 470 |
| `build`, 5,000 words | **4,677** | 5,005 | 5,133 |

The text has 40 common English words in a random order. The five names, such as `Sherlock Holmes`, stand at every 400th
place, or at every 10th if they come often. The short words are `the`, `and`, `of` and `in`. The 50 to 5,000 words are
made up and don't occur.

**Where it's slower.** If names come often, a search takes 11% longer than in the Rust crate, and `replace_all` 4%. Then
there is little to skip. With four short words and `LeftmostFirst`, it takes 2% longer.

**Where the numbers need care.** With 500 patterns or more, the Rust crate picks an automaton that takes less memory:
478 KiB for the 5,000 words, and about 4 MiB here. If it's told to use a table like this one, it takes 188 µs for 500
words and 254 µs for 5,000, so the code is about as fast. With `Standard` or in any case, the crate doesn't have the
part that skips text for these names.

These are the best of five runs on a shared cloud machine (Intel Xeon at 2.2 GHz), so small differences mean little.
`bazel run //bench` and `cargo run --release` in `bench/rust` time the same source.

## FAQ

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `aho-corasick` there.

### Can a text make the search slow?

A single `find` looks up each byte at most once. With the leftmost kinds, `find_iter` may read on after a match to see
whether a longer one comes, and then read the same bytes again. So at worst it takes time for the text's length times
that of the longest pattern. That's how the code works, as in the Rust crate, and it isn't proved. With very many
patterns the table can be larger than the processor's caches, and then each look-up takes longer.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `Matches.antt`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //aho_corasick:aho_corasick.dev` is faster than a build and lists
the goals that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/aho-corasick-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

aho-corasick-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study,
change and share it. If you distribute a program that contains it, that program has to be under a compatible license,
with its source.

The interface follows [`aho-corasick`](https://github.com/BurntSushi/aho-corasick) by Andrew Gallant, which is under the
[MIT license](licenses/aho-corasick/LICENSE-MIT) or the [Unlicense](licenses/aho-corasick/UNLICENSE). He has no part in
this port. [THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
