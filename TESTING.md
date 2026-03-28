# FlowState - Testing and Validation Guide

## Test Coverage

The FlowState DSL includes multiple layers of testing:

### 1. Compile-Time Validation

The macro performs compile-time checks to ensure FSM definitions are valid:

#### ✓ Initial State Validation
```rust
flowstate! {
    name: Machine;
    initial: InvalidState;  // Compile error!
    
    state ValidState {
        on Event => ValidState;
    }
}
// Error: Initial state 'InvalidState' is not defined in any state block
```

#### ✓ Transition Target Validation
```rust
flowstate! {
    name: Machine;
    initial: Start;
    
    state Start {
        on Go => NonExistent;  // Compile error!
    }
}
// Error: Transition target 'NonExistent' is not defined
```

#### ✓ State Definition Validation
All states referenced in transitions must be explicitly defined.

### 2. Runtime Testing

Runtime tests verify the generated code behavior.

#### Test: Valid Transitions
```rust
let mut machine = ConnectionMachine::new();
assert_eq!(machine.current_state(), ConnectionMachineState::Disconnected);

machine.transition(ConnectionMachineEvent::Connect)?;
assert_eq!(machine.current_state(), ConnectionMachineState::Connecting);
```

#### Test: Invalid Transitions
```rust
let mut machine = ConnectionMachine::new();
// Already in Disconnected state
let result = machine.transition(ConnectionMachineEvent::Success);
assert!(result.is_err());
```

#### Test: State Inspection
```rust
let machine = ConnectionMachine::new();
let next = machine.next_state(
    ConnectionMachineState::Disconnected,
    ConnectionMachineEvent::Connect,
)?;
assert_eq!(next, ConnectionMachineState::Connecting);
assert_eq!(machine.current_state(), ConnectionMachineState::Disconnected);
```

## Running Examples

### Network Connection Example
Tests the basic connectivity state machine:
```bash
cargo run --example network_connection
```

**Expected Output:**
- Initial state: Disconnected
- Successful transitions: Connect → Connecting → Connected
- Invalid transition handling: Success event in Connected state
- State inspection without state change

### Order Processing Example
Tests a multi-state order lifecycle:
```bash
cargo run --example order_processing
```

**Expected Output:**
- Initial state: Pending
- Valid transitions: Pending → Processing → Shipped → Delivered
- Invalid transition: Complete in Pending state (no Processing yet)

### Traffic Light Example
Tests cyclical state transitions:
```bash
cargo run --example traffic_light
```

**Expected Output:**
- 3 complete cycles of Red → Green → Yellow → Red
- State transitions every timer event

### Media Player Example
Tests branching state transitions:
```bash
cargo run --example media_player
```

**Expected Output:**
- Play: Stopped → Playing
- Pause: Playing → Paused
- Resume: Paused → Playing
- Stop: Playing → Stopped

## Building and Checking

### Build All Crates
```bash
cargo build
```

### Build with Release Optimization
```bash
cargo build --release
```

### Check for Warnings
```bash
cargo check
```

### Run All Examples
```bash
cargo run --example network_connection
cargo run --example order_processing
cargo run --example traffic_light
cargo run --example media_player
```

## Code Quality

### Performance Characteristics

1. **Compilation Time**: Negligible macro overhead
2. **Runtime Overhead**: Zero - all code is inlined
3. **Binary Size**: Minimal with LTO enabled

### Derive Traits

All generated enums and types include:
- `#[derive(Debug)]` - For logging and debugging
- `#[derive(Clone, Copy, PartialEq, Eq, Hash)]` - For state enums

## Error Messages

The macro provides helpful compilation errors:

### Error: Undefined Initial State
```
error: Initial state 'Disconnected' is not defined in any state block
  --> src/main.rs:5:5
   |
5  |     initial: Disconnected;
   |     ^^^^^^^^^^^^^^^^^^^^^^
```

### Error: Undefined Transition Target
```
error: Transition target 'InvalidState' from state 'Active' is not defined
  --> src/main.rs:12:17
   |
12 |         on Event => InvalidState;
   |            ^^^^^^^^^^^^^^^^^^^^^
```

## Testing Checklist

- [ ] All examples compile without warnings
- [ ] All examples run successfully
- [ ] Invalid transitions return proper errors
- [ ] State inspection works without changing state
- [ ] Initial state is correctly set
- [ ] FSM can handle multiple transitions
- [ ] Error types display helpful messages

## Integration Testing

### Example Integration Test
```rust
#[test]
fn test_connection_state_machine() {
    let mut conn = ConnectionMachine::new();
    
    // Initial state
    assert_eq!(conn.current_state(), ConnectionMachineState::Disconnected);
    
    // Valid transition
    assert!(conn.transition(ConnectionMachineEvent::Connect).is_ok());
    assert_eq!(conn.current_state(), ConnectionMachineState::Connecting);
    
    // Another valid transition
    assert!(conn.transition(ConnectionMachineEvent::Success).is_ok());
    assert_eq!(conn.current_state(), ConnectionMachineState::Connected);
    
    // Invalid transition
    assert!(conn.transition(ConnectionMachineEvent::Success).is_err());
}
```

## Debugging

### Enable Debug Output
The generated types implement `Debug`, so you can use:
```rust
println!("State: {:#?}", machine.current_state());
```

### Inspect Generated Code
To see the exact code the macro generates, use:
```bash
cargo expand --example network_connection
```

(Requires `cargo-expand`: `cargo install cargo-expand`)

## Performance Profiling

### Compile Time
```bash
time cargo build --release
```

### Runtime Performance
The generated code has zero runtime overhead due to:
- Enum-based state representation
- Stack-allocated state machines
- Inline-friendly code generation

## Future Testing Enhancements

Potential additions:
- Concurrent state machines
- Property-based testing with `proptest`
- Benchmark suite with `criterion`
- Documentation tests in README
