# FIFINE D6 - Event Loop Architecture

## Why We Need an Event Loop

From USB capture analysis, we discovered that the FIFINE app runs **continuously**, not just sending images once and exiting:

### Capture Evidence:
- **125 images sent** during the session
- **103 animation frames** for spinning cube (button 0x0f)
- **Button press feedback** - immediate visual state changes
- **Concurrent updates** - animation continues while handling button presses

## Architecture Pattern

```
┌─────────────────────────────────────────────────┐
│          Application Main Thread                │
├─────────────────────────────────────────────────┤
│                                                 │
│  1. Initialize Device                           │
│     - Send init commands (DIS, LIG, QUCMD...)  │
│     - Load initial button images                │
│                                                 │
│  2. Enter Event Loop                            │
│     ┌────────────────────────────────────┐     │
│     │  LOOP until shutdown signal:       │     │
│     │                                    │     │
│     │  • Read from event endpoint        │     │
│     │    (button press/release events)   │     │
│     │                                    │     │
│     │  • Handle events:                  │     │
│     │    - Button pressed → send         │     │
│     │      pressed-state image           │     │
│     │    - Button released → send        │     │
│     │      normal-state image            │     │
│     │                                    │     │
│     │  • Optional: Update animations     │     │
│     │    - Check if frame time elapsed   │     │
│     │    - Send next animation frame     │     │
│     │                                    │     │
│     │  • Sleep/yield (avoid busy loop)   │     │
│     └────────────────────────────────────┘     │
│                                                 │
│  3. Cleanup & Exit                              │
│                                                 │
└─────────────────────────────────────────────────┘
```

## Key Components

### 1. Device Initialization
```rust
// One-time setup
let device = open_control_endpoint();
send_init_sequence(device);
send_all_button_images(device);
close_control_endpoint();
```

### 2. Event Monitoring
```rust
let event_device = open_event_endpoint();

loop {
    let event = read_button_event(event_device, timeout_100ms);
    
    match event {
        ButtonPressed(id) => handle_press(id),
        ButtonReleased(id) => handle_release(id),
        Timeout => continue,  // No event, keep looping
    }
}
```

### 3. Visual Feedback (Critical!)
```rust
fn handle_press(button_id: u8) {
    // Must open/close control endpoint for each update
    let device = open_control_endpoint();
    send_button_image(device, button_id, "pressed_state.jpg");
    close_control_endpoint();
    
    // Now can continue reading events
}
```

### 4. Animation Updates (Optional)
```rust
let mut last_frame_time = Instant::now();
const FRAME_INTERVAL: Duration = Duration::from_millis(50); // 20 FPS

loop {
    // Check for button events
    let event = read_button_event(timeout_10ms);
    handle_event(event);
    
    // Update animation if needed
    if last_frame_time.elapsed() >= FRAME_INTERVAL {
        update_animation_frame();
        last_frame_time = Instant::now();
    }
}
```

## USB Endpoint Constraints

**Critical limitation discovered:**
- ✅ Control endpoint (0x0001): Send images/commands
- ✅ Event endpoint (0x0002): Receive button events
- ❌ **Cannot open both simultaneously** (exclusive access)

### Solution Pattern:

```rust
// Event monitoring (stays open)
let event_device = open_event_endpoint();

loop {
    // Read events
    let event = event_device.read(...);
    
    // To send visual feedback:
    drop(event_device);                    // Close event endpoint
    let control = open_control_endpoint(); // Open control
    send_button_image(control, ...);       // Send update
    drop(control);                         // Close control
    event_device = open_event_endpoint();  // Reopen event
}
```

**Better approach:**
- Keep event endpoint open most of the time
- Only close it when you need to send updates
- Minimize control endpoint open time
- Reopen event endpoint immediately

## Implementation Options

### Option A: Blocking Event Loop (Simple)
```rust
loop {
    let event = event_device.read_timeout(100ms);
    if let Ok(ButtonEvent { id, pressed }) = event {
        // Close event, open control, send image, reopen event
        update_button_visual(id, pressed);
    }
}
```

**Pros:** Simple, easy to understand  
**Cons:** Visual feedback has latency (need to close/reopen endpoints)

### Option B: Async/Threaded (Complex but Smooth)
```rust
// Thread 1: Event monitoring
thread::spawn(|| {
    loop {
        let event = read_event();
        send_to_main_thread(event);
    }
});

// Thread 2: Control updates
thread::spawn(|| {
    loop {
        let update = receive_update_request();
        send_image_update(update);
    }
});
```

**Pros:** Better responsiveness, smoother animations  
**Cons:** Thread synchronization complexity

### Option C: Rapid Switching (USB Capture Pattern)
```rust
// What FIFINE app appears to do:
loop {
    // Quick event check
    if has_event() {
        close_event();
        open_control();
        send_visual_feedback();
        close_control();
        open_event();
    }
    
    // Animation frame if needed
    if frame_time_elapsed() {
        close_event();
        open_control();
        send_animation_frame();
        close_control();
        open_event();
    }
}
```

**Pros:** Works exactly like official app  
**Cons:** USB overhead from constant open/close

## Performance Considerations

From USB capture:
- **103 animation frames** sent during session
- **Button events** processed in real-time
- No visible lag or dropped events

**Estimated timing:**
- Image send: ~50ms (5KB at ~5ms per 512-byte chunk)
- Event read: <1ms (small packet)
- Endpoint open/close: ~10ms

**Animation FPS achieved:**
- 103 frames sent
- Assuming ~10-20 second session
- = ~5-10 FPS for spinning cube (acceptable)

## Demo Program

Run the event loop demo:
```bash
cd stream-deck-tauri/tools/init-tester
./target/release/event-loop-demo
```

**What it does:**
1. ✅ Initializes device
2. ✅ Loads all 15 colored button images
3. ✅ Enters continuous event loop
4. ✅ Monitors button presses (displays to console)
5. ✅ Handles Ctrl+C gracefully
6. ⚠️  Visual feedback not yet implemented (see TODO)

## Next Steps for Full Implementation

1. **Add visual feedback:**
   - Detect button press → send shrunken/pressed image
   - Detect button release → send normal image
   - Load both states for each button

2. **Add animation support:**
   - Load animation frames for designated button
   - Update at target FPS
   - Interleave with event handling

3. **Optimize endpoint switching:**
   - Measure actual latency
   - Batch updates if possible
   - Consider async I/O

4. **Error handling:**
   - Device disconnect detection
   - Reconnection logic
   - Graceful degradation

## Example: Full Production Loop

```rust
struct DeviceController {
    api: HidApi,
    control_path: PathBuf,
    event_path: PathBuf,
    button_images: HashMap<u8, ButtonImages>,
}

struct ButtonImages {
    normal: Vec<u8>,
    pressed: Vec<u8>,
}

impl DeviceController {
    fn run_event_loop(&self) {
        let mut event_device = self.open_event_endpoint();
        
        loop {
            // Read events with timeout
            match event_device.read_timeout(50ms) {
                Ok(ButtonPressed(id)) => {
                    // Reopen control, send pressed image
                    drop(event_device);
                    self.send_button_state(id, State::Pressed);
                    event_device = self.open_event_endpoint();
                }
                Ok(ButtonReleased(id)) => {
                    drop(event_device);
                    self.send_button_state(id, State::Normal);
                    event_device = self.open_event_endpoint();
                }
                Err(Timeout) => {
                    // Check for animation updates
                    if self.should_update_animation() {
                        drop(event_device);
                        self.send_animation_frame();
                        event_device = self.open_event_endpoint();
                    }
                }
                Err(e) => {
                    eprintln!("Device error: {}", e);
                    break;
                }
            }
        }
    }
}
```

## Conclusion

The FIFINE D6 requires **continuous operation** to:
- ✅ Provide visual feedback for button presses
- ✅ Support animations
- ✅ Maintain responsive user experience

The event loop is **not optional** - it's core to the device's functionality!
