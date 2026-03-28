# Contributing to FlowState

Thank you for your interest in contributing to FlowState! This document provides guidelines and instructions for contributing.

## Code of Conduct

We are committed to providing a welcoming and inclusive environment for all contributors. Please be respectful and constructive in all interactions.

## Getting Started

1. **Fork the Repository**: Click the "Fork" button on GitHub to create your own copy
2. **Clone Your Fork**: `git clone https://github.com/yourusername/flowstate.git`
3. **Create a Branch**: `git checkout -b feature/your-feature-name`
4. **Make Changes**: Implement your feature or fix
5. **Commit**: `git commit -m "Brief description of changes"`
6. **Push**: `git push origin feature/your-feature-name`
7. **Create Pull Request**: Open a PR on GitHub

## Development Workflow

### Before You Start
- Check existing issues and PRs to avoid duplicate work
- Open an issue for large features to discuss approach

### While You Work
- Write clear, descriptive commit messages
- Add tests for new functionality
- Update documentation as needed
- Follow the code style guidelines below

### Before Submitting PR
- Run `cargo test` to ensure tests pass
- Run `cargo fmt` to format code
- Run `cargo clippy` to check for linting issues
- Verify all examples compile and run: `cargo run --example <name>`

## Code Style Guidelines

### Format
Use `rustfmt` for automatic formatting:
```bash
cargo fmt
```

### Naming Conventions
- **States**: PascalCase (e.g., `Connected`, `Processing`)
- **Events**: PascalCase (e.g., `Connect`, `Submit`)
- **FSMs**: PascalCase (e.g., `ConnectionMachine`, `OrderProcessor`)
- **Functions**: snake_case (e.g., `validate_fsm`, `generate_code`)

### Comments
```rust
/// Documentation comment for public items
/// Use triple slashes for doc comments
pub fn important_function() {}

// Regular comments for implementation details
let x = calculate();
```

### Lint
Use `clippy` to catch common mistakes:
```bash
cargo clippy
```

## Testing

### Types of Tests
1. **Compilation Tests**: Ensure FSM definitions compile correctly
2. **Runtime Tests**: Verify FSM behavior at runtime
3. **Error Tests**: Confirm invalid transitions are handled
4. **Example Tests**: All examples should run without panics

### Running Tests
```bash
# Run all tests
cargo test

# Run examples
cargo run --example network_connection
cargo run --example order_processing
cargo run --example traffic_light
cargo run --example media_player
```

### Adding Tests
Add new tests in example files or create integration tests in the `examples/` directory.

## Documentation

All public APIs should be documented:

```rust
/// Brief description of what this does
/// 
/// Longer explanation if needed
/// 
/// # Example
/// ```
/// let machine = MyMachine::new();
/// ```
pub fn function() {}
```

Update `README.md`, `ARCHITECTURE.md`, and `DEVELOPER.md` when adding features.

## Pull Request Process

1. **Update Documentation**: If adding features, update relevant markdown files
2. **Run CI Checks**: Ensure all tests pass locally
3. **Clear Description**: Explain what your PR does and why
4. **Link Issues**: Reference any related issues with `Fixes #123`
5. **Keep it Focused**: One feature per PR is ideal

## Reporting Issues

When reporting bugs, include:
- **Description**: What happened and what you expected
- **Reproduction**: Steps to reproduce the issue
- **Environment**: Rust version, OS, relevant context
- **Code Sample**: Minimal example that demonstrates the issue

Example:
```
Title: FSM fails with special characters in state names

Description:
When defining a state with hyphens or underscores, compilation fails.

Steps:
1. Define FSM with state name `Active-State`
2. Run `cargo build`
3. See error

Expected: Should compile
Actual: Compilation error (error message here)

Environment: Rust 1.70+, macOS
```

## Feature Requests

Feature requests should include:
- **Use Case**: Why this feature is needed
- **Proposed Solution**: How it could work
- **Example**: How it would be used

Example:
```
Title: Support for state entry/exit actions

Use Case:
Need to run cleanup code when exiting a state

Proposed Solution:
Add optional `enter =>` and `exit =>` clauses

Example:
state Active {
    enter => setup();
    exit => cleanup();
    on Stop => Idle;
}
```

## License

By contributing, you agree that your contributions will be licensed under the MIT OR Apache-2.0 licenses.

## Questions?

Feel free to:
- Open a discussion issue
- Comment on related issues
- Ask in pull requests

We're here to help!
