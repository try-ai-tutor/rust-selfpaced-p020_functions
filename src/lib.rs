//! # p020_functions — declaring functions, typed params, and return types
//!
//! Implement the two functions below. See `README.md` for the full assignment.
//!
//! Adapted from rust-lang/rustlings chapter `02_functions` (MIT).

/// Returns `true` when `num` is even, `false` otherwise.
///
/// This is the "functions" lesson: the argument has an explicit type
/// (`i64`) and the function declares a return type (`-> bool`).
///
/// TODO: replace `todo!()` with the implementation (hint: `num % 2 == 0`).
pub fn is_even(num: i64) -> bool {
    todo!("return whether num is even")
}

/// A store sale. If the price is an even number you get 10 Rustbucks off;
/// if it is odd you get 3 Rustbucks off. Returns the discounted price.
///
/// Requirements (this is the "functions" lesson):
/// * Declare the typed parameter `price: i64` and the return type `-> i64`.
/// * Decide even-vs-odd by **calling `is_even`** — don't recompute `% 2` here.
///
/// TODO: replace `todo!()` with the implementation.
pub fn sale_price(price: i64) -> i64 {
    todo!("subtract 10 when is_even(price), otherwise subtract 3")
}
