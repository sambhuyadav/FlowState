// examples/network_connection.rs
// Example: Network Connection State Machine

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
    println!("=== FlowState Network Connection Example ===\n");

    // Create a new state machine
    let mut machine = ConnectionMachine::new();
    println!("Initial state: {:?}\n", machine.current_state());

    // Attempt to connect
    println!("Event: Connect");
    match machine.transition(ConnectionMachineEvent::Connect) {
        Ok(state) => println!("✓ Transitioned to: {:?}\n", state),
        Err(e) => println!("✗ Error: {}\n", e),
    }

    // Successfully connected
    println!("Event: Success");
    match machine.transition(ConnectionMachineEvent::Success) {
        Ok(state) => println!("✓ Transitioned to: {:?}\n", state),
        Err(e) => println!("✗ Error: {}\n", e),
    }

    // Try invalid transition (Success while already connected)
    println!("Event: Success (Invalid - already connected)");
    match machine.transition(ConnectionMachineEvent::Success) {
        Ok(state) => println!("✓ Transitioned to: {:?}\n", state),
        Err(e) => println!("✗ Error: {}\n", e),
    }

    // Disconnect
    println!("Event: Disconnect");
    match machine.transition(ConnectionMachineEvent::Disconnect) {
        Ok(state) => println!("✓ Transitioned to: {:?}\n", state),
        Err(e) => println!("✗ Error: {}\n", e),
    }

    // Demonstrate next_state computation without changing state
    println!("\nComputing next state without changing current:");
    let next = machine.next_state(
        ConnectionMachineState::Disconnected,
        ConnectionMachineEvent::Connect,
    );
    println!("Current: {:?}", machine.current_state());
    println!("Next from Disconnected with Connect: {:?}", next);
}
