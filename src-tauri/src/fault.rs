//! A fault in the code (a panic) costs the one thing that met it, not the whole app. For that the app is built with `panic = "unwind"` (Cargo.toml). The threads end alone then,
//! a command of the page answers with an error, and the long looks through his photos try again later (`safe`).
//! Each one leaves a line in `crash.log` (crash.rs). What Windows itself calls, such as the code behind a window, still ends the process when it panics.

use std::panic::{catch_unwind, AssertUnwindSafe};

type R<T> = Result<T, String>;

/// Runs `f`. A fault in it is an error like any other.
pub fn safe<T>(f: impl FnOnce() -> R<T>) -> R<T> { catch_unwind(AssertUnwindSafe(f)).unwrap_or_else(|_| Err("Something went wrong in Life OS. Try again in a moment.".into())) }

#[cfg(test)]
mod tests {
    #[test]
    fn a_fault_is_an_error_and_the_app_is_built_so() {
        let none: Vec<u8> = vec![];
        assert!(super::safe(|| Ok(none[std::hint::black_box(3)])).is_err());
        assert_eq!(super::safe(|| Ok(1)), Ok(1));
        // With "abort" nothing can be caught: the whole process ends.
        assert!(!include_str!("../Cargo.toml").contains("\npanic = \"abort\""));
    }
}
