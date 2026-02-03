use fifine_d6::{FifineManager, ButtonAnimator};
use std::thread;
use std::time::{Duration, Instant};
use std::sync::{Arc, Mutex};

fn main() -> Result<(), String> {
    env_logger::init();
    
    println!("╔═══════════════════════════════════════════════════════╗");
    println!("║   Fifine D6 SDK - Load & Animate Demo                ║");
    println!("╚═══════════════════════════════════════════════════════╝\n");

    let manager = FifineManager::new()?;
    manager.connect()?;

    // Load button images from assets
    println!("📂 Loading button images from assets/...\n");
    
    let button_mapping = [
        // (file_row, file_col) -> button_index (0-based)
        (1, 1,  0), (1, 2,  1), (1, 3,  2), (1, 4,  3), (1, 5,  4),
        (2, 1,  5), (2, 2,  6), (2, 3,  7), (2, 4,  8), (2, 5,  9),
        (3, 1, 10), (3, 2, 11), (3, 3, 12), (3, 4, 13),
    ];

    for (file_row, file_col, button_index) in button_mapping {
        let filename = format!("assets/button_img_{}_{}.jpg", file_row, file_col);
        
        match std::fs::read(&filename) {
            Ok(jpeg_data) => {
                println!("  Loading button {} from {}", button_index + 1, filename);
                manager.set_key_image(button_index, jpeg_data)?;
                thread::sleep(Duration::from_millis(50));
            }
            Err(e) => {
                println!("  ⚠️  Skipping {}: {}", filename, e);
            }
        }
    }

    println!("\n✅ Button images loaded!");
    println!("\n🎬 Starting animation on button 15 (top-right)...");
    println!("👆 Press any button to cycle colors!\n");

    let fps: u32 = 6;
    let frame_duration = Duration::from_millis(1000 / fps as u64);
    let animator = Arc::new(Mutex::new(ButtonAnimator::new(fps)));
    let mut frame_counter = 0u32;

    loop {
        let loop_start = Instant::now();

        // Phase 1: Send animation frame (button 14 = index for button 15)
        {
            let frame = {
                let mut anim = animator.lock().unwrap();
                anim.next_frame()
            };

            if let Err(e) = manager.set_key_image(14, frame) {
                eprintln!("⚠️  Failed to send frame: {}", e);
            }

            frame_counter += 1;
            if frame_counter % 12 == 0 {
                print!(".");
                std::io::Write::flush(&mut std::io::stdout()).ok();
            }
        }

        thread::sleep(Duration::from_millis(5));

        // Phase 2: Check for button events
        match manager.parse_button_event(100) {
            Ok(Some((button_index, is_pressed))) => {
                if is_pressed {
                    println!("\n🔽 Button {} pressed", button_index + 1);
                    
                    let mut anim = animator.lock().unwrap();
                    anim.on_button_press();
                    let color = anim.get_current_color();
                    println!("🎨 Color: {:?}", color);
                } else {
                    println!("\n🔼 Button {} released", button_index + 1);
                }
            }
            Ok(None) => {}
            Err(e) => eprintln!("Event error: {}", e),
        }

        // Maintain FPS
        let elapsed = loop_start.elapsed();
        if elapsed < frame_duration {
            thread::sleep(frame_duration - elapsed);
        }
    }
}
