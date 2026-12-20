# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `aho-corasick`

Copyright (c) 2015 Andrew Gallant, under the [MIT license](licenses/aho-corasick/LICENSE-MIT) or the
[Unlicense](licenses/aho-corasick/UNLICENSE), at your choice.

| Files | Follow |
|:--|:--|
| `lib.rt`, `search.rt`, `builder.rt`, `input.rt`, `found.rt`, `iter.rt` and `replace.rt` in `aho_corasick/src` | The interface of version 1.1.5, in its `src/ahocorasick.rs` and `src/util`: the names, the signatures and what each function does |

The code inside is new. Like the crate, it has a trie, an automaton made from it, classes of bytes, and a part that
skips text. These are known methods: the automaton is by Alfred Aho and Margaret Corasick (1975), and the way to skip
text is called Teddy and comes from [Hyperscan](https://github.com/intel/hyperscan). No code was taken from either.

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
