use fifine_d6::FifineManager;
use std::thread;
use std::time::Duration;

fn main() -> Result<(), String> {
    env_logger::init();

    println!("╔═══════════════════════════════════════════════════════╗");
    println!("║   Fifine D6 SDK - Simple Controller Example          ║");
    println!("╚═══════════════════════════════════════════════════════╝\n");

    let manager = FifineManager::new()?;
    manager.connect()?;

    println!("📝 Creating button labels...\n");

    // Define buttons
    let buttons = [
        ("VOL", Some("🔊"), "#1E90FF"),  // Button 1 (index 0)
        ("VOL", Some("🔉"), "#4169E1"),  // Button 2
        ("MUTE", Some("🔇"), "#DC143C"), // Button 3
        ("PLAY", Some("▶️"), "#32CD32"),  // Button 4
        ("STOP", Some("⏹️"), "#FF4500"),  // Button 5
        ("PREV", Some("⏮️"), "#FFD700"),  // Button 6
        ("NEXT", Some("⏭️"), "#FF69B4"),  // Button 7
        ("LIGHT", Some("💡"), "#FFA500"), // Button 8
        ("HOME", Some("🏠"), "#00CED1"),  // Button 9
        ("LOCK", Some("🔒"), "#8B4513"),  // Button 10
        ("MAIL", Some("📧"), "#1E90FF"),  // Button 11
        ("CAM", Some("📷"), "#FF1493"),   // Button 12
        ("CALL", Some("📞"), "#00FA9A"),  // Button 13
        ("CHAT", Some("💬"), "#BA55D3"),  // Button 14
        ("INFO", Some("ℹ️"), "#4682B4"),  // Button 15
    ];

    for (index, (label, sublabel, color)) in buttons.iter().enumerate() {
        let image = FifineManager::create_button_image(label, *sublabel, color);
        
        println!("  Button {:2}: {} {}", 
            index + 1, 
            label, 
            sublabel.unwrap_or("")
        );
        
        manager.set_key_image(index, image)?;
        thread::sleep(Duration::from_millis(50));
    }

    println!("\n✅ All buttons configured!");
    println!("👆 Press buttons to see events...\n");

    // Monitor button presses
    loop {
        match manager.parse_button_event(100) {
            Ok(Some((button_index, is_pressed))) => {
                let button_name = buttons[button_index].0;
                if is_pressed {
                    println!("🔽 {} pressed", button_name);
                    
                    // Example actions
                    match button_index {
                        0 => println!("   → Volume up!"),
                        1 => println!("   → Volume down!"),
                        2 => println!("   → Mute toggled!"),
                        3 => println!("   → Play/Pause!"),
                        _ => {}
                    }
                } else {
                    println!("🔼 {} released", button_name);
                }
            }
            Ok(None) => {}
            Err(e) => eprintln!("Event error: {}", e),
        }
    }
}
