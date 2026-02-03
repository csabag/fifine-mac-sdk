use fifine_d6::FifineManager;
use std::time::Instant;

fn main() -> Result<(), String> {
    env_logger::init();

    println!("╔═══════════════════════════════════════════════════════╗");
    println!("║   Fifine D6 SDK - Button Event Logger                ║");
    println!("╚═══════════════════════════════════════════════════════╝\n");

    let manager = FifineManager::new()?;
    manager.connect()?;

    println!("✅ Connected to Fifine D6");
    println!("👆 Press any button to log events...\n");
    println!("Button mapping reference:");
    println!("┌────┬────┬────┬────┬────┐");
    println!("│ 11 │ 12 │ 13 │ 14 │ 15 │  Row 1 (top)");
    println!("├────┼────┼────┼────┼────┤");
    println!("│  6 │  7 │  8 │  9 │ 10 │  Row 2 (middle)");
    println!("├────┼────┼────┼────┼────┤");
    println!("│  1 │  2 │  3 │  4 │  5 │  Row 3 (bottom)");
    println!("└────┴────┴────┴────┴────┘\n");

    let start = Instant::now();
    let mut event_count = 0;

    loop {
        match manager.parse_button_event(100) {
            Ok(Some((button_index, is_pressed))) => {
                event_count += 1;
                let elapsed = start.elapsed().as_secs_f64();
                let button_id = button_index + 1;
                
                let state_symbol = if is_pressed { "🔽" } else { "🔼" };
                let state_text = if is_pressed { "PRESS" } else { "RELEASE" };
                
                println!(
                    "[{:8.3}s] {} Button {:2} ({}) - Event #{}",
                    elapsed,
                    state_symbol,
                    button_id,
                    state_text,
                    event_count
                );
            }
            Ok(None) => {}
            Err(e) => {
                eprintln!("❌ Event read error: {}", e);
                std::thread::sleep(std::time::Duration::from_millis(500));
            }
        }
    }
}
