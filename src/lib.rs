//! true — always succeeds.
#![forbid(unsafe_code)]

/// Always succeeds; ignores all arguments.
pub fn run(_args: &[String]) -> i32 {
    0
}
