# Contributing

Issues and pull requests are welcome. For a large change, please open an issue first.

For a security problem, see [SECURITY.md](SECURITY.md) instead.

## Setting up

The build and the proofs need Rattle on x86-64 Linux. The [quickstart](README.md#quickstart) says how to get it. To
write new test cases you also need Rust, for the crate that this one is compared with.

## What a change needs

1. `bazel build //...` ends with exit status 0. It checks every proof, and nothing else gives a verdict.
   `bazel run //aho_corasick:aho_corasick.dev` is faster, and lists the goals that are still open.
2. The [quickstart](README.md#quickstart)'s commands pass, which compare the results with those of the Rust crate.
3. There are no axioms, no `unproved`, no `proved = False`, and no contract that promises less than before.
4. New behaviour comes with a contract and a test.

Read the contract of each function that you change as a caller would. If it got weaker, say so and why. The
[skill](skills/aho-corasick-rattle/SKILL.md) in this repository and [Rattle's
own](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills) help if you work with
an AI model.

There is no CI, because checking the proofs needs a large machine. Please say in the pull request which commands you
ran. If you can't run the build, say so, and a maintainer will.

## Code

- Keep the names and the behaviour of the Rust crate, so that a program can move from one to the other. If the crate and
  its documentation differ, follow the documentation, and say so in the [README](README.md#where-it-differs-from-the-rust-crate).
- No dependencies, and no `unsafe` beside the one call in `prefilter.rt`.
- A public contract speaks of patterns, texts and places, and not of states or tables.

## Commits and pull requests

- Start a commit's subject with the part that it changes, such as `prefilter: take two bytes of a pattern`.
- One change per pull request. A bug fix comes with a test that fails without it.

## License

Your contribution will be under the [GNU General Public License, version 3](LICENSE), like the rest. Start each new
source file with the two lines that the others have. If you take code from elsewhere, say so in the file, and add its
license to `licenses` and its source to [THIRD_PARTY.md](THIRD_PARTY.md).
