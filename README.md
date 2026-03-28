# FlowState - A Rust DSL for Finite State Machines

FlowState is a declarative Domain-Specific Language (DSL) embedded in Rust that allows you to define complex Finite State Machines (FSMs) with a clean, readable syntax. The macro generates type-safe, high-performance Rust code with zero runtime overhead.

## Features

- **Declarative Syntax**: Define state machines in a readable, intuitive way
- **Type-Safe**: Compile-time guarantees about valid state transitions
- **Zero-Cost Abstractions**: Uses Rust enums for optimal performance
- **Error Handling**: Graceful error handling for invalid transitions
- **Zero Runtime Overhead**: All code generation happens at compile time
- **Derive Traits**: Auto-derives Debug, Clone, Copy for generated types
- **Validation**: Compile-time validation of FSM definitions

## Quick Start

### Basic Syntax

```rust
use flowstate::flowstate;

flowstate! {
    name: MyMachine;
    initial: InitialState;

    state InitialState {
        on SomeEvent => NextState;
    }

    state NextState {
        on AnotherEvent => InitialState;
    }
}
```

### What Gets Generated

For a state machine named `MyMachine`, the macro generates:

- `MyMachineState` enum - Represents all possible states
- `MyMachineEvent` enum - Represents all possible events
- `MyMachineError` enum - Error type for invalid transitions
- `MyMachine` struct - The state machine itself with methods:
  - `new()` - Create with initial state
  - `current_state()` - Get current state
  - `transition(event)` - Change state on event
  - `next_state(state, event)` - Compute next state without changing

## Examples

### Network Connection State Machine

```rust
use flowstate::flowstate;

flowstate! {
    name: ConnectionMachine;
    initial: Disconnected;

    state Disconnected {
        on Connect => Connecting;
    }

    state Connecting {
        on Success => Connected;
        on Timeout => Disconnected;
    }

    state Connected {
        on Disconnect => Disconnected;
    }
}

fn main() {
    let mut conn = ConnectionMachine::new();
    
    // Transition to Connecting
    conn.transition(ConnectionMachineEvent::Connect)?;
    
    // Transition to Connected
    conn.transition(ConnectionMachineEvent::Success)?;
    
    // Handle invalid transition gracefully
    match conn.transition(ConnectionMachineEvent::Connect) {
        Err(e) => println!("Invalid transition: {}", e),
        Ok(state) => println!("New state: {:?}", state),
    }
}
```

### Order Processing State Machine

```rust
flowstate! {
    name: OrderMachine;
    initial: Pending;

    state Pending {
        on Submit => Processing;
        on Cancel => Cancelled;
    }

    state Processing {
        on Complete => Shipped;
        on Reject => Rejected;
    }

    state Shipped {
        on Deliver => Delivered;
    }

    state Delivered { }
    state Cancelled { }
    state Rejected { }
}
```

## API Reference

### Generated Types

#### `XxxState` Enum
```rust
pub enum ConnectionMachineState {
    Disconnected,
    Connecting,
    Connected,
}
```

#### `XxxEvent` Enum
```rust
pub enum ConnectionMachineEvent {
    Connect,
    Success,
    Timeout,
    Disconnect,
}
```

#### `XxxError` Enum
```rust
pub enum ConnectionMachineError {
    InvalidTransition {
        current_state: String,
        event: String,
    },
}
```

### State Machine Methods

#### `new() -> Self`
Creates a new state machine with the initial state.

```rust
let machine = ConnectionMachine::new();
```

#### `current_state() -> State`
Returns the current state.

```rust
let state = machine.current_state();
```

#### `transition(&mut self, event: Event) -> Result<State, Error>`
Attempts to transition to the next state based on the event. Updates internal state on success.

```rust
match machine.transition(ConnectionMachineEvent::Connect) {
    Ok(new_state) => println!("Transitioned to: {:?}", new_state),
    Err(e) => println!("Invalid transition: {}", e),
}
```

#### `next_state(&self, current_state: State, event: Event) -> Result<State, Error>`
Computes the next state without changing the internal state.

```rust
let next = machine.next_state(
    ConnectionMachineState::Disconnected,
    ConnectionMachineEvent::Connect,
)?;
```

## Implementation Details

### Parser (`syn` Crate)

The parser uses `syn`'s custom keywords and parsing traits to build an Abstract Syntax Tree (AST):

1. **Custom Keywords**: Defines `name`, `initial`, `state`, and `on` as keywords
2. **AST Structures**: 
   - `Transition` - Represents `on Event => State`
   - `StateDefinition` - Represents a state with its transitions
   - `FlowStateDefinition` - Root definition with name, initial state, and all states

### Validation

Compile-time validation ensures:
- Initial state is defined in the state list
- All transition targets are valid states
- Helpful error messages point to the source of issues

### Code Generation (`quote` Crate)

The `quote!` macro generates:
1. **State Enum**: With all state variants
2. **Event Enum**: With all event variants (deduplicated across states)
3. **Error Type**: For invalid transitions
4. **State Machine Struct**: With transition logic

The transition logic uses a nested match statement for O(1) state lookup.

## Architecture

```
FlowState/
├── Cargo.toml              # Workspace manifest
├── flowstate/              # Main library crate
│   ├── Cargo.toml
│   └── src/lib.rs          # Re-exports macro
├── flowstate-macro/        # Procedural macro crate
│   ├── Cargo.toml
│   └── src/lib.rs          # Parser & code generation
└── examples/               # Example implementations
    ├── network_connection.rs
    └── order_processing.rs
```

## Compilation

The project uses Rust 2021 edition and requires:
- `syn 2.0` - Parsing
- `quote 1.0` - Code generation
- `proc-macro2 1.0` - Token handling

Compile the project:
```bash
cargo build
```

Run examples:
```bash
cargo run --example network_connection
cargo run --example order_processing
```

## Performance

- **Compile Time**: Macro execution time is negligible
- **Runtime**: Generated code has zero overhead - everything is inlined by the Rust compiler
- **Memory**: Newtype pattern ensures minimum memory footprint

## Error Handling

Invalid transitions produce clear compiler errors:

```
error: Initial state 'InvalidState' is not defined in any state block
```

At runtime, invalid transitions return `Result` types:

```rust
Err(ConnectionMachineError::InvalidTransition {
    current_state: "Connected".to_string(),
    event: "Connect".to_string(),
})
```

## Extensibility

The DSL can be extended to support:
- Entry/exit actions on states
- Conditional transitions
- Concurrent states
- History states
- Custom serialization

## License

MIT OR Apache-2.0

## Contributing

Contributions are welcome! Please ensure:
1. Code compiles without warnings
2. Examples run successfully
3. New features include example usage
