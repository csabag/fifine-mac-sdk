# Button Events Decoded - FIFINE D6

## Raw Data Captured

When monitoring **Usage 0x0002** while FIFINE app runs on **Usage 0x0001**:

```
📥 Message #1 at 2.83s (65 bytes):
HEX: [41, 43, 4b, 00, 00, 4f, 4b, 00, 00, 02, 01, 00, 00, ...]
ASCII: ACK..OK.....

📥 Message #2 at 3.02s (65 bytes):
HEX: [41, 43, 4b, 00, 00, 4f, 4b, 00, 00, 02, 00, 00, 00, ...]
ASCII: ACK..OK.....

📥 Message #9 at 13.63s (65 bytes):
HEX: [41, 43, 4b, 00, 00, 4f, 4b, 00, 00, 0b, 01, 00, 00, ...]
ASCII: ACK..OK.....

📥 Message #10 at 13.72s (65 bytes):
HEX: [41, 43, 4b, 00, 00, 4f, 4b, 00, 00, 0b, 00, 00, 00, ...]
ASCII: ACK..OK.....
```

## Decoded Format

```
Offset | Size | Value      | Meaning
-------|------|------------|------------------
0-2    | 3    | 0x41 43 4B | "ACK"
3-4    | 2    | 0x00 00    | Separator
5-6    | 2    | 0x4F 4B    | "OK"
7-8    | 2    | 0x00 00    | Separator
9      | 1    | 0xNN       | Button ID
10     | 1    | 0x00/0x01  | State (0=released, 1=pressed)
11-64  | 54   | 0x00...    | Padding (all zeros)
```

## Button Mapping

Buttons we've confirmed:

| Button ID | Hex  | First Seen (pressed) | First Seen (released) |
|-----------|------|----------------------|-----------------------|
| Button 2  | 0x02 | 2.83s                | 3.02s                 |
| Button 3  | 0x03 | 3.55s                | 3.82s                 |
| Button 11 | 0x0B | 13.63s               | 13.72s                |
| Button 12 | 0x0C | 13.85s               | 14.01s                |
| Button 13 | 0x0D | 14.25s               | 14.42s                |
| Button 14 | 0x0E | 14.60s               | 14.71s                |

## Parsing Logic

```rust
fn parse_button_event(data: &[u8]) -> Option<(u8, bool)> {
    if data.len() >= 11 && &data[0..7] == b"ACK\0\0OK" {
        let button_id = data[9];
        let is_pressed = data[10] == 0x01;
        Some((button_id, is_pressed))
    } else {
        None
    }
}
```

## Example Usage

```rust
match device.read_timeout(&mut buf, 100) {
    Ok(n) if n >= 11 => {
        if let Some((button_id, is_pressed)) = parse_button_event(&buf[..n]) {
            let action = if is_pressed { "PRESSED" } else { "RELEASED" };
            println!("Button 0x{:02X} {}", button_id, action);
        }
    }
    _ => {}
}
```

## Notes

- All button events come from **Usage 0x0002** endpoint
- Events only appear after device is initialized via **Usage 0x0001**
- Each button press generates TWO events: pressed (0x01) then released (0x00)
- Events are consistent and reliable
- Packet is always 65 bytes (HID standard for this device)
- Only first 11 bytes contain data, rest is padding

## Testing Timestamp

Captured: 2026-01-26 00:18 CST  
Test: monitor-usage2 while FIFINE Control Deck app was running  
Duration: 30 seconds of monitoring  
Result: Perfect button detection!
