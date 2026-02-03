# Fifine D6 Button Mapping & Image Orientation

**Date Discovered:** 2026-02-01  
**Status:** ✅ Confirmed and Working

---

## 🔄 Critical Discovery: Inverted Layout

The Fifine Amploigame D6 has an **inverted button-to-screen mapping**. Button IDs do NOT correspond directly to physical screen positions!

### The Problem

If you send an image to **button ID 1**, it appears at the **bottom-left** position, not top-left as expected.

### The Solution

Use this mapping table:

```
Button IDs (what you send via USB):
┌────┬────┬────┬────┬────┐
│  1 │  2 │  3 │  4 │  5 │  Row 3
├────┼────┼────┼────┼────┤
│  6 │  7 │  8 │  9 │ 10 │  Row 2
├────┼────┼────┼────┼────┤
│ 11 │ 12 │ 13 │ 14 │ 15 │  Row 1
└────┴────┴────┴────┴────┘

Screen Positions (what you see on device):
┌────┬────┬────┬────┬────┐
│ 11 │ 12 │ 13 │ 14 │ 15 │  Row 1 (top)
├────┼────┼────┼────┼────┤
│  6 │  7 │  8 │  9 │ 10 │  Row 2 (middle)
├────┼────┼────┼────┼────┤
│  1 │  2 │  3 │  4 │  5 │  Row 3 (bottom)
└────┴────┴────┴────┴────┘
```

### Quick Reference

| Desired Position | Button ID to Send |
|------------------|-------------------|
| Top-left         | 11                |
| Top-center       | 13                |
| Top-right        | 15                |
| Middle-left      | 6                 |
| Middle-center    | 8                 |
| Middle-right     | 10                |
| Bottom-left      | 1                 |
| Bottom-center    | 3                 |
| Bottom-right     | 5                 |

---

## 🔃 Image Rotation Required

All images must be **rotated 180°** to appear right-side up on the device.

### Why?

The device's LCD screens are physically mounted upside down (or the firmware expects upside-down images).

### Implementation

```rust
use image::imageops;

// After creating your image
let mut img: RgbImage = /* ... */;

// Rotate 180 degrees
img = imageops::rotate180(&img);

// Now encode to JPEG and send
```

### Automatic Rotation

The following functions in our codebase **automatically rotate images**:

✅ `fifine::FifineDeck::create_button_image()` - Rotates 180° before encoding  
✅ `animated_cube::AnimatedCube::render_frame()` - Rotates 180° before encoding  

**You don't need to manually rotate** if using these functions!

---

## 📋 Conversion Functions

### Screen Position → Button ID

```rust
fn screen_pos_to_button_id(row: u8, col: u8) -> u8 {
    // row: 1-3 (1=top, 3=bottom)
    // col: 1-5 (1=left, 5=right)
    
    match row {
        1 => 10 + col,      // Top row: 11-15
        2 => 5 + col,       // Middle row: 6-10
        3 => col,           // Bottom row: 1-5
        _ => panic!("Invalid row"),
    }
}
```

### Button ID → Screen Position

```rust
fn button_id_to_screen_pos(button_id: u8) -> (u8, u8) {
    // Returns (row, col) where row: 1-3, col: 1-5
    
    match button_id {
        1..=5   => (3, button_id),           // Bottom row
        6..=10  => (2, button_id - 5),       // Middle row
        11..=15 => (1, button_id - 10),      // Top row
        _ => panic!("Invalid button ID"),
    }
}
```

---

## 🧪 Testing

Use the animated cube demo to verify the mapping:

```bash
cd tools/init-tester
cargo run --release --bin animated_cube_interactive
```

The spinning cube should appear at **top-left** (button 11).

Press any button to cycle colors - the console will show which button ID was pressed, letting you verify the mapping.

---

## 💡 Why This Matters

### For UI Design

When designing your button layout:
- **Think in screen positions** (what users see)
- **Convert to button IDs** before sending

Example:
```rust
// User wants top row filled with emojis
let top_row_buttons = [11, 12, 13, 14, 15];

for button_id in top_row_buttons {
    let image = create_emoji_image("😀");
    fifine.set_key_image(button_id - 1, &image)?; // -1 because API is 0-indexed
}
```

### For Documentation

Always specify whether you're referring to:
- **Button ID** (1-15, what you send)
- **Screen position** (physical location on device)

---

## 🔍 Discovery Process

1. Sent image to button 1 → appeared at bottom-left (row 3, col 1)
2. Tested button presses → button 1 press confirmed at bottom-left
3. Tested button 6 → appeared at middle-left (row 2, col 1)
4. Tested button 11 → appeared at top-left (row 1, col 1) ✅
5. Conclusion: Layout is inverted!

---

## ✅ Status

**Documented in:**
- ✅ `PROTOCOL-FINAL-WORKING.md` - USB protocol specs
- ✅ `ANIMATED-CUBE.md` - Animation documentation
- ✅ `fifine.rs` - Source code comments
- ✅ `animated_cube.rs` - Source code comments
- ✅ `BUTTON-MAPPING.md` - This comprehensive guide

**Implemented in:**
- ✅ `fifine::create_button_image()` - Auto-rotates images
- ✅ `animated_cube::render_frame()` - Auto-rotates frames
- ✅ `animated_cube_interactive` demo - Uses button 11 for top-left

---

**Last Updated:** 2026-02-01  
**Verified By:** Working animated cube demo at correct position
