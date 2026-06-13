# prompt-length-guard

A small, dependency-free Rust library for enforcing minimum and maximum length
constraints on LLM prompts (or any text). Configure a guard with a length range
and a measurement unit, then validate strings against it before sending them to
a model.

## Features

- Enforce a minimum length, a maximum length, or both.
- Four measurement units:
  - `Chars` — count of Unicode characters.
  - `Bytes` — count of UTF-8 bytes.
  - `ApproxTokens` — rough token estimate (`chars / 4`).
  - `Words` — count of whitespace-separated words.
- Zero runtime dependencies (uses only the Rust standard library).
- Returns a descriptive `LengthViolation` error implementing `std::error::Error`.

## Installation

Add the crate to your `Cargo.toml`:

```toml
[dependencies]
prompt-length-guard = "0.1"
```

Or from this repository:

```toml
[dependencies]
prompt-length-guard = { git = "https://github.com/MukundaKatta/prompt-length-guard-rs" }
```

## Usage

```rust
use prompt_length_guard::{LengthGuard, LengthUnit};

// Require between 10 and 500 characters.
let guard = LengthGuard::new(10, 500, LengthUnit::Chars);

assert!(guard.check("hello world").is_ok());
assert!(guard.check("hi").is_err()); // too short
```

### Min-only and max-only guards

```rust
use prompt_length_guard::{LengthGuard, LengthUnit};

// Reject prompts longer than 4000 approximate tokens.
let cap = LengthGuard::max_only(4000, LengthUnit::ApproxTokens);
assert!(cap.is_valid("a short prompt"));

// Require at least 3 words.
let floor = LengthGuard::min_only(3, LengthUnit::Words);
assert!(floor.check("two words").is_err());
```

### Inspecting results

`check` returns the measured length on success or a `LengthViolation` on failure.
The violation carries the measured value, the configured `min`/`max`, and the
unit name, and renders a human-readable message via `Display`:

```rust
use prompt_length_guard::{LengthGuard, LengthUnit};

let guard = LengthGuard::new(5, 100, LengthUnit::Chars);
match guard.check("hi") {
    Ok(len) => println!("ok, {len} chars"),
    Err(e) => eprintln!("{e}"), // length violation: measured=2 (chars) min=Some(5) max=Some(100)
}
```

Use `is_valid` for a simple boolean check and `measure` to compute a length
without validating it.

## API overview

| Item | Description |
| --- | --- |
| `LengthGuard::new(min, max, unit)` | Guard enforcing both bounds. |
| `LengthGuard::min_only(min, unit)` | Guard enforcing only a lower bound. |
| `LengthGuard::max_only(max, unit)` | Guard enforcing only an upper bound. |
| `LengthGuard::check(text)` | Returns measured length or `LengthViolation`. |
| `LengthGuard::is_valid(text)` | Boolean convenience wrapper around `check`. |
| `LengthGuard::measure(text)` | Measures length without enforcing bounds. |
| `LengthUnit` | `Chars`, `Bytes`, `ApproxTokens`, `Words`. |
| `LengthViolation` | Error type with `measured`, `min`, `max`, `unit`. |

## Development

```bash
cargo build
cargo test
```

## Tech stack

- Rust (edition 2021), standard library only.

## License

Licensed under the MIT License.
