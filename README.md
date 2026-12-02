# AoC-2026-Rust

> _I think it would be fun to use Rust for AoC this year_

Doing a simple layout.

- 1 Cargo.toml
- 1 Shared `lib.rs`
- New bin for each day

I should probably install aoc_cli. For now just fetching input with cookie because lazy

```
curl -s -H "Cookie: session=YOUR_SESSION_COOKIE" https://adventofcode.com/2026/day/{}/input > day{}.txt
```

Setup template for day

```
cp src/bin/template.rs src/bin/day{}.rs
```

Testing example

```
cargo test --bin day01
```

Solving

```
cargo run --release --bin day{}
```
