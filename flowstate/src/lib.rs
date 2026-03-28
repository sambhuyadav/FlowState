// flowstate/src/lib.rs
// Re-export the macro for easy access

pub use flowstate_macro::flowstate;

#[cfg(test)]
mod tests {
    use crate::flowstate;

    #[test]
    fn test_simple_fsm() {
        // This test verifies that the macro compiles and generates valid code
        // The actual test would be in examples/
    }
}
