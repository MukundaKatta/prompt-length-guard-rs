/*!
`prompt-length-guard`: enforce length constraints on LLM prompts.

This crate provides a small, dependency-free [`LengthGuard`] that validates a
string against minimum and/or maximum length bounds, measured in one of several
[`LengthUnit`]s (characters, bytes, approximate tokens, or words).

It is handy for guarding prompts before sending them to a language model: reject
inputs that are too short to be meaningful or too long to fit a context window.

# Quick start

```rust
use prompt_length_guard::{LengthGuard, LengthUnit};

let guard = LengthGuard::new(10, 500, LengthUnit::Chars);
assert!(guard.check("hello world").is_ok());
assert!(guard.check("hi").is_err()); // too short
```

# Validating the bounds

[`LengthGuard::new`] accepts any `min`/`max` pair, even an impossible one such as
`min > max`. If you build the bounds from untrusted or computed values, prefer
[`LengthGuard::try_new`], which returns an error instead of producing a guard
that can never be satisfied:

```rust
use prompt_length_guard::{LengthGuard, LengthUnit};

assert!(LengthGuard::try_new(5, 10, LengthUnit::Chars).is_ok());
assert!(LengthGuard::try_new(10, 5, LengthUnit::Chars).is_err());
```
*/

#![forbid(unsafe_code)]

use std::fmt;

/// Unit for measuring prompt length.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LengthUnit {
    /// Count Unicode scalar values (`char`s).
    Chars,
    /// Count bytes (UTF-8 encoded length).
    Bytes,
    /// Approximate tokens, estimated as `ceil(chars / 4)`.
    ///
    /// This is a rough heuristic and is *not* a substitute for a real tokenizer.
    ApproxTokens,
    /// Count words, splitting on Unicode whitespace.
    Words,
}

impl LengthUnit {
    /// Measure the length of `text` in this unit.
    ///
    /// ```
    /// use prompt_length_guard::LengthUnit;
    ///
    /// assert_eq!(LengthUnit::Chars.measure("héllo"), 5);
    /// assert_eq!(LengthUnit::Bytes.measure("héllo"), 6); // é is two bytes
    /// assert_eq!(LengthUnit::Words.measure("a  b\tc"), 3);
    /// assert_eq!(LengthUnit::ApproxTokens.measure("12345"), 2); // ceil(5/4)
    /// ```
    #[must_use]
    pub fn measure(&self, text: &str) -> usize {
        match self {
            LengthUnit::Chars => text.chars().count(),
            LengthUnit::Bytes => text.len(),
            LengthUnit::ApproxTokens => text.chars().count().div_ceil(4),
            LengthUnit::Words => text.split_whitespace().count(),
        }
    }

    /// The stable, machine-friendly name of this unit.
    #[must_use]
    pub fn name(&self) -> &'static str {
        match self {
            LengthUnit::Chars => "chars",
            LengthUnit::Bytes => "bytes",
            LengthUnit::ApproxTokens => "approx_tokens",
            LengthUnit::Words => "words",
        }
    }
}

impl fmt::Display for LengthUnit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// Returned when a length constraint is violated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LengthViolation {
    /// The measured length of the offending text.
    pub measured: usize,
    /// The configured minimum, if any.
    pub min: Option<usize>,
    /// The configured maximum, if any.
    pub max: Option<usize>,
    /// The unit the length was measured in.
    pub unit: String,
}

impl fmt::Display for LengthViolation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "length violation: measured={} ({}) min={:?} max={:?}",
            self.measured, self.unit, self.min, self.max
        )
    }
}

impl std::error::Error for LengthViolation {}

/// Returned when [`LengthGuard::try_new`] is given bounds that can never be
/// satisfied (`min > max`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidBounds {
    /// The requested minimum.
    pub min: usize,
    /// The requested maximum.
    pub max: usize,
}

impl fmt::Display for InvalidBounds {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "invalid length bounds: min ({}) must be <= max ({})",
            self.min, self.max
        )
    }
}

impl std::error::Error for InvalidBounds {}

/// Enforces minimum and/or maximum length on strings.
///
/// Construct one with [`LengthGuard::new`] (both bounds), [`LengthGuard::min_only`],
/// [`LengthGuard::max_only`], or the validating [`LengthGuard::try_new`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LengthGuard {
    min: Option<usize>,
    max: Option<usize>,
    unit: LengthUnit,
}

impl LengthGuard {
    /// Create a guard with both a `min` and a `max` bound (both inclusive).
    ///
    /// This does **not** validate that `min <= max`; passing `min > max`
    /// produces a guard that rejects every input. Use [`LengthGuard::try_new`]
    /// if you need that check.
    #[must_use]
    pub fn new(min: usize, max: usize, unit: LengthUnit) -> Self {
        Self {
            min: Some(min),
            max: Some(max),
            unit,
        }
    }

    /// Create a guard with both bounds, validating that `min <= max`.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidBounds`] if `min > max`.
    ///
    /// ```
    /// use prompt_length_guard::{LengthGuard, LengthUnit};
    ///
    /// assert!(LengthGuard::try_new(1, 10, LengthUnit::Chars).is_ok());
    /// assert!(LengthGuard::try_new(10, 1, LengthUnit::Chars).is_err());
    /// ```
    pub fn try_new(min: usize, max: usize, unit: LengthUnit) -> Result<Self, InvalidBounds> {
        if min > max {
            return Err(InvalidBounds { min, max });
        }
        Ok(Self::new(min, max, unit))
    }

    /// Create a guard with only a maximum bound.
    #[must_use]
    pub fn max_only(max: usize, unit: LengthUnit) -> Self {
        Self {
            min: None,
            max: Some(max),
            unit,
        }
    }

    /// Create a guard with only a minimum bound.
    #[must_use]
    pub fn min_only(min: usize, unit: LengthUnit) -> Self {
        Self {
            min: Some(min),
            max: None,
            unit,
        }
    }

    /// The configured minimum bound, if any.
    #[must_use]
    pub fn min(&self) -> Option<usize> {
        self.min
    }

    /// The configured maximum bound, if any.
    #[must_use]
    pub fn max(&self) -> Option<usize> {
        self.max
    }

    /// The unit lengths are measured in.
    #[must_use]
    pub fn unit(&self) -> LengthUnit {
        self.unit
    }

    /// Check whether `text` satisfies the guard.
    ///
    /// On success returns the measured length; on failure returns the
    /// [`LengthViolation`] describing what went wrong.
    ///
    /// ```
    /// use prompt_length_guard::{LengthGuard, LengthUnit};
    ///
    /// let guard = LengthGuard::new(3, 5, LengthUnit::Chars);
    /// assert_eq!(guard.check("abcd").unwrap(), 4);
    /// assert!(guard.check("ab").is_err());
    /// ```
    pub fn check(&self, text: &str) -> Result<usize, LengthViolation> {
        let measured = self.unit.measure(text);
        let too_short = self.min.is_some_and(|min| measured < min);
        let too_long = self.max.is_some_and(|max| measured > max);
        if too_short || too_long {
            return Err(LengthViolation {
                measured,
                min: self.min,
                max: self.max,
                unit: self.unit.name().to_string(),
            });
        }
        Ok(measured)
    }

    /// Convenience predicate: `true` if [`check`](Self::check) would succeed.
    #[must_use]
    pub fn is_valid(&self, text: &str) -> bool {
        self.check(text).is_ok()
    }

    /// Measure `text` in this guard's unit without applying the bounds.
    #[must_use]
    pub fn measure(&self, text: &str) -> usize {
        self.unit.measure(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_in_range() {
        let g = LengthGuard::new(5, 100, LengthUnit::Chars);
        assert!(g.check("hello world").is_ok());
    }

    #[test]
    fn too_short() {
        let g = LengthGuard::new(10, 100, LengthUnit::Chars);
        assert!(g.check("hi").is_err());
    }

    #[test]
    fn too_long() {
        let g = LengthGuard::new(1, 5, LengthUnit::Chars);
        assert!(g.check("too long text").is_err());
    }

    #[test]
    fn exact_min() {
        let g = LengthGuard::new(5, 100, LengthUnit::Chars);
        assert!(g.check("hello").is_ok()); // exactly 5
    }

    #[test]
    fn exact_max() {
        let g = LengthGuard::new(1, 5, LengthUnit::Chars);
        assert!(g.check("hello").is_ok()); // exactly 5
    }

    #[test]
    fn bytes_unit() {
        let g = LengthGuard::new(3, 10, LengthUnit::Bytes);
        assert!(g.check("hello").is_ok()); // 5 bytes
    }

    #[test]
    fn words_unit() {
        let g = LengthGuard::new(2, 5, LengthUnit::Words);
        assert!(g.check("hello world").is_ok()); // 2 words
        assert!(g.check("one").is_err()); // 1 word
    }

    #[test]
    fn approx_tokens() {
        let g = LengthGuard::new(1, 3, LengthUnit::ApproxTokens);
        assert!(g.check("hi").is_ok()); // 2 chars = 1 token
    }

    #[test]
    fn max_only_allows_short() {
        let g = LengthGuard::max_only(100, LengthUnit::Chars);
        assert!(g.check("x").is_ok());
    }

    #[test]
    fn max_only_rejects_long() {
        let g = LengthGuard::max_only(3, LengthUnit::Chars);
        assert!(g.check("toolong").is_err());
    }

    #[test]
    fn min_only_rejects_short() {
        let g = LengthGuard::min_only(10, LengthUnit::Chars);
        assert!(g.check("short").is_err());
    }

    #[test]
    fn returns_measured_length() {
        let g = LengthGuard::new(1, 100, LengthUnit::Chars);
        assert_eq!(g.check("hello").unwrap(), 5);
    }

    #[test]
    fn is_valid_shortcut() {
        let g = LengthGuard::new(3, 10, LengthUnit::Chars);
        assert!(g.is_valid("hello"));
        assert!(!g.is_valid("x"));
    }

    #[test]
    fn error_display() {
        let e = LengthViolation {
            measured: 2,
            min: Some(5),
            max: Some(100),
            unit: "chars".into(),
        };
        assert!(e.to_string().contains("2"));
        assert!(e.to_string().contains("chars"));
    }

    #[test]
    fn unicode_chars_counted_correctly() {
        let g = LengthGuard::new(3, 10, LengthUnit::Chars);
        assert!(g.check("日本語").is_ok()); // 3 unicode chars
    }

    // --- new tests below ---

    #[test]
    fn empty_string_measures_zero() {
        assert_eq!(LengthUnit::Chars.measure(""), 0);
        assert_eq!(LengthUnit::Bytes.measure(""), 0);
        assert_eq!(LengthUnit::Words.measure(""), 0);
        assert_eq!(LengthUnit::ApproxTokens.measure(""), 0);
    }

    #[test]
    fn approx_tokens_rounds_up() {
        // ceil(1/4)=1, ceil(4/4)=1, ceil(5/4)=2, ceil(8/4)=2, ceil(9/4)=3
        assert_eq!(LengthUnit::ApproxTokens.measure("a"), 1);
        assert_eq!(LengthUnit::ApproxTokens.measure("abcd"), 1);
        assert_eq!(LengthUnit::ApproxTokens.measure("abcde"), 2);
        assert_eq!(LengthUnit::ApproxTokens.measure("abcdefgh"), 2);
        assert_eq!(LengthUnit::ApproxTokens.measure("abcdefghi"), 3);
    }

    #[test]
    fn bytes_vs_chars_for_multibyte() {
        // "héllo": 5 chars, 6 bytes (é is 2 bytes in UTF-8)
        assert_eq!(LengthUnit::Chars.measure("héllo"), 5);
        assert_eq!(LengthUnit::Bytes.measure("héllo"), 6);
    }

    #[test]
    fn words_collapses_repeated_whitespace() {
        assert_eq!(LengthUnit::Words.measure("a   b \t c\n"), 3);
        assert_eq!(LengthUnit::Words.measure("   "), 0);
    }

    #[test]
    fn try_new_accepts_valid_bounds() {
        let g = LengthGuard::try_new(2, 4, LengthUnit::Chars).unwrap();
        assert_eq!(g.min(), Some(2));
        assert_eq!(g.max(), Some(4));
    }

    #[test]
    fn try_new_allows_equal_bounds() {
        let g = LengthGuard::try_new(5, 5, LengthUnit::Chars).unwrap();
        assert!(g.is_valid("hello")); // exactly 5
        assert!(!g.is_valid("hi"));
    }

    #[test]
    fn try_new_rejects_inverted_bounds() {
        let err = LengthGuard::try_new(10, 5, LengthUnit::Chars).unwrap_err();
        assert_eq!(err, InvalidBounds { min: 10, max: 5 });
        assert!(err.to_string().contains("invalid length bounds"));
    }

    #[test]
    fn new_with_inverted_bounds_rejects_everything() {
        // Documented footgun: `new` does not validate bounds.
        let g = LengthGuard::new(10, 5, LengthUnit::Chars);
        assert!(g.check("").is_err());
        assert!(g.check("hello world").is_err());
    }

    #[test]
    fn accessors_report_configuration() {
        let g = LengthGuard::max_only(50, LengthUnit::Bytes);
        assert_eq!(g.min(), None);
        assert_eq!(g.max(), Some(50));
        assert_eq!(g.unit(), LengthUnit::Bytes);
    }

    #[test]
    fn violation_reports_measured_and_bounds() {
        let g = LengthGuard::new(5, 8, LengthUnit::Chars);
        let v = g.check("hi").unwrap_err();
        assert_eq!(v.measured, 2);
        assert_eq!(v.min, Some(5));
        assert_eq!(v.max, Some(8));
        assert_eq!(v.unit, "chars");
    }

    #[test]
    fn unit_display_matches_name() {
        assert_eq!(LengthUnit::ApproxTokens.to_string(), "approx_tokens");
        assert_eq!(LengthUnit::Words.name(), "words");
    }

    #[test]
    fn length_unit_is_copy() {
        let u = LengthUnit::Chars;
        let _a = u;
        let _b = u; // would fail to compile if not Copy
        assert_eq!(_a, _b);
    }
}
