# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**Each function does what its contract says.** This holds for every list of patterns, every text and every part of a
text that is searched. The contracts are in [`aho_corasick/src`](aho_corasick/src). Their words are in
[`Matches.antt`](aho_corasick/specs/Matches.antt), which speaks of patterns, texts and places, and not of states or
tables.

- A **match** is a pattern and a place where the text has the same bytes, or the same but for the case of `A` to `Z`.
- Which match **precedes** another depends on the kind, and is said there for each of the three.
- `find` gives a match that precedes all others, and nothing only if there is no match.
- The iterators give all that they should, in order, and end.

**No function panics, and each one ends.** Running out of memory or stack isn't a panic, and ends the program. The proof
of `build` and of `replace_all` assumes that the `as_ref` of your own type, if you use one, doesn't panic and ends.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- One line uses `unsafe`: `load` in `prefilter.rt` reads a vector from a slice without a check at run time. Its contract
  asks that the slice is long enough, and each caller has a proof of that.
- No crate calls foreign code. None sets `proved = False`, lists modules as `unproved` or adds an axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Can a text or a list of patterns make it slow? | Nothing is proved. The [FAQ](README.md#can-a-text-make-the-search-slow) says what the code does |
| How much memory does the table take? | 4 bytes for each state and column. The contract of `build` says only which lists it always accepts |
| Does it behave as the Rust crate does? | 41,610 random searches give the same. The contracts say nothing of the crate, and [with an empty pattern](README.md#where-it-differs-from-the-rust-crate) the two differ |
| What can be learnt from its timing? | Nothing is proved, and the time depends on the text and the patterns. Don't search for secrets with it |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library, with those of the
  SIMD functions.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check was of a copy of this repository, with Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
