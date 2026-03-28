// examples/traffic_light.rs
// Example: Traffic Light State Machine
// A simple but complete example showing all features

use flowstate::flowstate;

flowstate! {
    name: TrafficLight;
    initial: Red;

    state Red {
        on Timer => Green;
    }

    state Green {
        on Timer => Yellow;
    }

    state Yellow {
        on Timer => Red;
    }
}

fn main() {
    println!("=== FlowState Traffic Light Example ===\n");

    let mut light = TrafficLight::new();

    // Simulate traffic light cycles
    for cycle in 1..=3 {
        println!("--- Cycle {} ---", cycle);
        println!("Current light: {:?}", light.current_state());

        println!("Event: Timer");
        if let Ok(state) = light.transition(TrafficLightEvent::Timer) {
            println!("Light changed to: {:?}\n", state);
        }

        println!("Event: Timer");
        if let Ok(state) = light.transition(TrafficLightEvent::Timer) {
            println!("Light changed to: {:?}\n", state);
        }

        println!("Event: Timer");
        if let Ok(state) = light.transition(TrafficLightEvent::Timer) {
            println!("Light changed to: {:?}\n", state);
        }
    }

    println!("Traffic light completed {} cycles successfully!", 3);
}
