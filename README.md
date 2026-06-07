# prompt-length-guard

[![CI](https://github.com/MukundaKatta/prompt-length-guard-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/MukundaKatta/prompt-length-guard-rs/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](#license)

A tiny, dependency-free Rust crate for enforcing minimum and/or maximum length
constraints on LLM prompts (or any string).

It is useful as a cheap guardrail *before* you call a language model: reject
inputs that are too short to be meaningful, or too long to fit a context window,
without pulling in a full tokenizer.

## Features

- Min, max, or both bounds (all inclusive).
- Four measurement units: characters, bytes, approximate tokens, and words.
- `try_new` constructor that rejects impossible (`min > max`) bounds.
- Zero dependencies, `#![forbid(unsafe_code)]`.
- Rich error type (`LengthViolation`) implementing `std::error::Error`.

## Installation

Add the crate to your `Cargo.toml`:

```toml
[dependencies]
prompt-length-guard = "0.1"
```

Or with cargo:

```sh
cargo add prompt-length-guard
```

## Usage

```rust
use prompt_length_guard::{LengthGuard, LengthUnit};

fn main() {
    // Require between 10 and 500 characters.
    let guard = LengthGuard::new(10, 500, LengthUnit::Chars);

    match guard.check("Summarize this article in three bullet points.") {
        Ok(len) => println!("prompt ok ({len} chars)"),
        Err(violation) => eprintln!("rejected: {violation}"),
    }

    // Too short -> Err
    assert!(guard.check("hi").is_err());
}
```

### Choosing a unit

```rust
use prompt_length_guard::{LengthGuard, LengthUnit};

// Cap at roughly 4 tokens (~16 chars). ApproxTokens estimates ceil(chars / 4);
// it is a heuristic, not a real tokenizer.
let token_guard = LengthGuard::max_only(4, LengthUnit::ApproxTokens);
assert!(token_guard.is_valid("short prompt"));

// Require at least two words.
let word_guard = LengthGuard::min_only(2, LengthUnit::Words);
assert!(word_guard.check("hello world").is_ok());
assert!(word_guard.check("hello").is_err());
```

### Validating bounds at construction time

`LengthGuard::new` accepts any bounds, including the impossible `min > max`
(which silently rejects every input). When the bounds come from configuration or
computation, use `try_new` to catch the mistake:

```rust
use prompt_length_guard::{LengthGuard, LengthUnit};

assert!(LengthGuard::try_new(5, 10, LengthUnit::Chars).is_ok());
assert!(LengthGuard::try_new(10, 5, LengthUnit::Chars).is_err());
```

## API

### `enum LengthUnit`

How length is measured.

| Variant         | Counts                                  |
| --------------- | --------------------------------------- |
| `Chars`         | Unicode scalar values (`char`s)         |
| `Bytes`         | UTF-8 encoded byte length               |
| `ApproxTokens`  | `ceil(chars / 4)` — a rough estimate    |
| `Words`         | Whitespace-separated words              |

Methods: `measure(&self, &str) -> usize`, `name(&self) -> &'static str`. Also
implements `Display`.

### `struct LengthGuard`

| Constructor                       | Bounds                          |
| --------------------------------- | ------------------------------- |
| `new(min, max, unit)`             | both (unchecked)                |
| `try_new(min, max, unit)`         | both, errors if `min > max`     |
| `min_only(min, unit)`             | minimum only                    |
| `max_only(max, unit)`             | maximum only                    |

Methods:

- `check(&self, &str) -> Result<usize, LengthViolation>` — validates and returns
  the measured length on success.
- `is_valid(&self, &str) -> bool` — convenience predicate.
- `measure(&self, &str) -> usize` — measures without applying bounds.
- `min()`, `max()`, `unit()` — inspect the configuration.

### Error types

- `LengthViolation` — returned by `check` when a bound is violated. Fields:
  `measured`, `min`, `max`, `unit`.
- `InvalidBounds` — returned by `try_new` when `min > max`. Fields: `min`, `max`.

Both implement `Display` and `std::error::Error`.

## Development

```sh
cargo build
cargo test
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
```

## License

Licensed under the [MIT License](https://opensource.org/licenses/MIT).
