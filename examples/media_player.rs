// examples/media_player.rs
// Example: Media Player State Machine
// Demonstrates more complex state transitions

use flowstate::flowstate;

flowstate! {
    name: MediaPlayer;
    initial: Stopped;

    state Stopped {
        on Play => Playing;
    }

    state Playing {
        on Pause => Paused;
        on Stop => Stopped;
    }

    state Paused {
        on Play => Playing;
        on Stop => Stopped;
    }
}

fn main() {
    println!("=== FlowState Media Player Example ===\n");

    let mut player = MediaPlayer::new();

    println!("Initial state: {:?}\n", player.current_state());

    // Play
    println!("User action: Play");
    if let Ok(state) = player.transition(MediaPlayerEvent::Play) {
        println!("✓ Media player now: {:?}\n", state);
    }

    // Pause
    println!("User action: Pause");
    if let Ok(state) = player.transition(MediaPlayerEvent::Pause) {
        println!("✓ Media player now: {:?}\n", state);
    }

    // Resume
    println!("User action: Play (resume)");
    if let Ok(state) = player.transition(MediaPlayerEvent::Play) {
        println!("✓ Media player now: {:?}\n", state);
    }

    // Stop
    println!("User action: Stop");
    if let Ok(state) = player.transition(MediaPlayerEvent::Stop) {
        println!("✓ Media player now: {:?}\n", state);
    }

    // Demonstrate state inspection
    println!("Final state: {:?}", player.current_state());
}
