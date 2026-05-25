/*!
prompt-length-guard: enforce length constraints on LLM prompts.

```rust
use prompt_length_guard::{LengthGuard, LengthUnit};

let guard = LengthGuard::new(10, 500, LengthUnit::Chars);
assert!(guard.check("hello world").is_ok());
assert!(guard.check("hi").is_err()); // too short
```
*/

use std::fmt;

/// Unit for measuring prompt length.
#[derive(Debug, Clone, PartialEq)]
pub enum LengthUnit {
    /// Count Unicode characters.
    Chars,
    /// Count bytes.
    Bytes,
    /// Approximate tokens (chars / 4).
    ApproxTokens,
    /// Count words (split on whitespace).
    Words,
}

impl LengthUnit {
    fn measure(&self, text: &str) -> usize {
        match self {
            LengthUnit::Chars => text.chars().count(),
            LengthUnit::Bytes => text.len(),
            LengthUnit::ApproxTokens => (text.chars().count() + 3) / 4,
            LengthUnit::Words => text.split_whitespace().count(),
        }
    }

    fn name(&self) -> &str {
        match self {
            LengthUnit::Chars => "chars",
            LengthUnit::Bytes => "bytes",
            LengthUnit::ApproxTokens => "approx_tokens",
            LengthUnit::Words => "words",
        }
    }
}

/// Raised when the length constraint is violated.
#[derive(Debug)]
pub struct LengthViolation {
    pub measured: usize,
    pub min: Option<usize>,
    pub max: Option<usize>,
    pub unit: String,
}

impl fmt::Display for LengthViolation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "length violation: measured={} ({}) min={:?} max={:?}",
            self.measured, self.unit, self.min, self.max)
    }
}

impl std::error::Error for LengthViolation {}

/// Enforces min/max length on strings.
#[derive(Debug, Clone)]
pub struct LengthGuard {
    min: Option<usize>,
    max: Option<usize>,
    unit: LengthUnit,
}

impl LengthGuard {
    /// Create a guard with both min and max.
    pub fn new(min: usize, max: usize, unit: LengthUnit) -> Self {
        Self { min: Some(min), max: Some(max), unit }
    }

    /// Only a max.
    pub fn max_only(max: usize, unit: LengthUnit) -> Self {
        Self { min: None, max: Some(max), unit }
    }

    /// Only a min.
    pub fn min_only(min: usize, unit: LengthUnit) -> Self {
        Self { min: Some(min), max: None, unit }
    }

    /// Check if text satisfies the guard.
    pub fn check(&self, text: &str) -> Result<usize, LengthViolation> {
        let measured = self.unit.measure(text);
        if let Some(min) = self.min {
            if measured < min {
                return Err(LengthViolation { measured, min: self.min, max: self.max, unit: self.unit.name().to_string() });
            }
        }
        if let Some(max) = self.max {
            if measured > max {
                return Err(LengthViolation { measured, min: self.min, max: self.max, unit: self.unit.name().to_string() });
            }
        }
        Ok(measured)
    }

    pub fn is_valid(&self, text: &str) -> bool { self.check(text).is_ok() }

    pub fn measure(&self, text: &str) -> usize { self.unit.measure(text) }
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
        let e = LengthViolation { measured: 2, min: Some(5), max: Some(100), unit: "chars".into() };
        assert!(e.to_string().contains("2"));
        assert!(e.to_string().contains("chars"));
    }

    #[test]
    fn unicode_chars_counted_correctly() {
        let g = LengthGuard::new(3, 10, LengthUnit::Chars);
        assert!(g.check("日本語").is_ok()); // 3 unicode chars
    }
}
