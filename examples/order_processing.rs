// examples/order_processing.rs
// Example: Order Processing State Machine

use flowstate::flowstate;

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

    state Delivered {
        // Terminal state - no transitions
    }

    state Cancelled {
        // Terminal state - no transitions
    }

    state Rejected {
        // Terminal state - no transitions
    }
}

fn main() {
    println!("=== FlowState Order Processing Example ===\n");

    let mut order = OrderMachine::new();
    println!("Initial state: {:?}\n", order.current_state());

    // Submit order
    println!("Event: Submit");
    if let Ok(state) = order.transition(OrderMachineEvent::Submit) {
        println!("✓ Order state: {:?}\n", state);
    }

    // Process order
    println!("Event: Complete");
    if let Ok(state) = order.transition(OrderMachineEvent::Complete) {
        println!("✓ Order state: {:?}\n", state);
    }

    // Ship order
    println!("Event: Deliver");
    if let Ok(state) = order.transition(OrderMachineEvent::Deliver) {
        println!("✓ Order state: {:?}\n", state);
    }

    println!("Final order state: {:?}", order.current_state());

    // Demonstrate error handling
    println!("\n--- Attempting invalid transitions ---\n");

    let mut order2 = OrderMachine::new();
    println!("State: {:?}", order2.current_state());
    println!("Event: Complete (Invalid - cannot complete without processing)");
    match order2.transition(OrderMachineEvent::Complete) {
        Ok(_) => println!("✓ Unexpected success"),
        Err(e) => println!("✗ Caught error: {}\n", e),
    }
}
