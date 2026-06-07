//! Integration tests exercising the public API of `prompt-length-guard`.

use prompt_length_guard::{InvalidBounds, LengthGuard, LengthUnit, LengthViolation};

#[test]
fn guards_a_realistic_prompt_in_chars() {
    let guard = LengthGuard::new(10, 500, LengthUnit::Chars);

    let prompt = "Summarize the following article in three bullet points.";
    let measured = guard.check(prompt).expect("prompt should be valid");
    assert_eq!(measured, prompt.chars().count());

    // Too short.
    assert!(guard.check("hi").is_err());
}

#[test]
fn token_budget_guard_blocks_oversized_prompts() {
    // Roughly 4 chars per token; cap at 4 tokens => ~16 chars.
    let guard = LengthGuard::max_only(4, LengthUnit::ApproxTokens);

    assert!(guard.is_valid("short prompt")); // 12 chars -> 3 tokens
    let err = guard
        .check("this prompt is definitely way too long to fit")
        .unwrap_err();
    assert!(err.max == Some(4));
    assert!(err.measured > 4);
}

#[test]
fn violation_error_is_a_std_error() {
    fn take_err(e: &dyn std::error::Error) -> String {
        e.to_string()
    }

    let guard = LengthGuard::min_only(5, LengthUnit::Words);
    let err: LengthViolation = guard.check("too few").unwrap_err();
    let msg = take_err(&err);
    assert!(msg.contains("length violation"));
    assert!(msg.contains("words"));
}

#[test]
fn try_new_validates_bounds_and_is_a_std_error() {
    let ok = LengthGuard::try_new(3, 9, LengthUnit::Bytes);
    assert!(ok.is_ok());

    let err: InvalidBounds = LengthGuard::try_new(9, 3, LengthUnit::Bytes).unwrap_err();
    let boxed: Box<dyn std::error::Error> = Box::new(err);
    assert!(boxed.to_string().contains("must be <="));
}

#[test]
fn measure_is_independent_of_bounds() {
    let guard = LengthGuard::new(1000, 2000, LengthUnit::Chars);
    // `measure` ignores bounds entirely.
    assert_eq!(guard.measure("abc"), 3);
    // ...but `check` enforces them.
    assert!(guard.check("abc").is_err());
}

#[test]
fn guards_are_cloneable_and_comparable() {
    let a = LengthGuard::new(1, 10, LengthUnit::Chars);
    let b = a.clone();
    assert_eq!(a, b);
}
