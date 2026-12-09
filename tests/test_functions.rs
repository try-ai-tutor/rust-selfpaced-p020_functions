//! Tests for p020_functions. They are visible on purpose, and `cargo test` runs exactly what GitHub runs.
//!
//! Adapted from rust-lang/rustlings chapter `02_functions` (MIT). The upstream
//! exercises drill four ideas: declaring a function, giving an argument a type,
//! calling a function correctly, and declaring a return type. The closest
//! upstream exercise (`functions4`) is a store-sale signature fix that already
//! returns a value, so we keep that shape but turn it into a library function
//! the tests can `use rust_homework::*` and assert on. (Other upstream
//! exercises in the chapter are `fn main()` compile-error fixes that expose no
//! value to assert on — same adaptation p000/p010 used.)
//!
//! Contract the student implements in `src/lib.rs`:
//!
//!   /// Returns `true` when `num` is even. Typed param + `bool` return.
//!   pub fn is_even(num: i64) -> bool;
//!
//!   /// A store sale: even prices get 10 Rustbucks off, odd prices get 3 off.
//!   /// Typed param + typed return; must call `is_even` to decide the discount.
//!   pub fn sale_price(price: i64) -> i64;

use rust_homework::{is_even, sale_price};

#[test]
fn is_even_classifies_correctly() {
    // The typed bool-returning helper must work both ways.
    assert!(is_even(10));
    assert!(!is_even(7));
}

#[test]
fn even_price_gets_ten_off() {
    // 24 is even -> 10 Rustbucks off.
    assert_eq!(sale_price(24), 14);
}

#[test]
fn odd_price_gets_three_off() {
    // 51 is odd -> 3 Rustbucks off.
    assert_eq!(sale_price(51), 48);
}

#[test]
fn zero_is_even_so_gets_ten_off() {
    // 0 is even -> 10 Rustbucks off (boundary: result may go negative).
    assert_eq!(sale_price(0), -10);
}
