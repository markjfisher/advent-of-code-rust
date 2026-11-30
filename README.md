# Advent Of Code in Rust

![rust](https://img.shields.io/badge/language-rust-0b7261?style=flat-square&logo=rust)

My [rust][rust] solutions to [Advent of Code][aoc] puzzles.

I previously used [cargo-aoc][cargo-aoc], but switched to a solution that combines all years instead, as cargo-aoc does not support workspaces.

Create `src/aoc{year}/day{day}.rs` and `tests/aoc{year}/day{day}_test.rs` for each day.
Add puzzle input at `input/aoc{year}/day{day}.txt` when available, and register the modules in
`src/lib.rs`, `src/main.rs`, and `tests/test.rs`.

## Running Solutions

The default toolchain is stable, as specified in `rust-toolchain.toml`.

The optional `simd` feature uses nightly `portable_simd`; build it explicitly with
`cargo +nightly build --features simd`.

To run a solution:

```bash
cargo run
cargo run aoc2024
cargo run aoc2024::day01
cargo run aoc2026
cargo run aoc2026::day01
```

To run a release version add `--release` to the above arguments

To run tests:

```bash
cargo test
cargo test aoc2024::day01
cargo test aoc2026::day01
```

## Visualisations

Visualisations are run with (e.g.) `cargo run vis2024::day16`, or just with a year argument, e.g. `cargo run vis2024`.

They have their own input files in `input/vis{year}/day{day}.txt`.

Both AOC and visualisation runners simply parse 2 numbers from the 1st command line argument, the year and the day.
To run a visualisation, the runner looks for the string "vis" at the start of the first arg.

To implement a visualisation, add a new file to `src/vis{year}/day{day}.rs`, and add a reference to it in `src/main.rs`.
The file should have a `parse` function that returns the input for the visualisation, and a `viz` function that takes the input and visualises it.

---

[aoc]: https://adventofcode.com/
[rust]: https://rust-lang.org
[cargo-aoc]: https://github.com/gobanos/cargo-aoc
