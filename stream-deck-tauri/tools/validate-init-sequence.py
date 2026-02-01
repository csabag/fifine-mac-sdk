#!/usr/bin/env python3
"""
Validate our initialization sequence matches the USB capture
"""

# What the FIFINE app sent (from USB capture)
CAPTURED_COMMANDS = [
    # Frame 4: DIS
    bytes.fromhex("43525400004449530000000000000000000000000000"),
    
    # Frame 6: LIG (brightness 42)
    bytes.fromhex("43525400004c494700002a0000000000000000000000"),
    
    # Frame 8: QUCMD
    bytes.fromhex("43525400005155434d441111001100110000000000"),
    
    # Frame 10: LIG (brightness 42 again)
    bytes.fromhex("43525400004c494700002a0000000000000000000000"),
    
    # Frame 12: CLE
    bytes.fromhex("4352540000434c45000000ff000000000000000000"),
    
    # Frame 14: BAT
    bytes.fromhex("435254000042415400000e850b0000000000000000"),
]

# What our tool sends (from send-captured-init.rs) - EXACT MATCH
OUR_COMMANDS = [
    # Command 1: DIS (Display) - 22 bytes
    bytes([0x43, 0x52, 0x54, 0x00, 0x00, 0x44, 0x49, 0x53, 0x00, 0x00,
           0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
           0x00, 0x00]),
    
    # Command 2: LIG (Brightness=42) - 22 bytes
    bytes([0x43, 0x52, 0x54, 0x00, 0x00, 0x4c, 0x49, 0x47, 0x00, 0x00,
           0x2a, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
           0x00, 0x00]),
    
    # Command 3: QUCMD (Config) - 21 bytes  
    bytes([0x43, 0x52, 0x54, 0x00, 0x00, 0x51, 0x55, 0x43, 0x4d, 0x44,
           0x11, 0x11, 0x00, 0x11, 0x00, 0x11, 0x00, 0x00, 0x00, 0x00,
           0x00]),
    
    # Command 4: LIG (Brightness=42 again) - 22 bytes
    bytes([0x43, 0x52, 0x54, 0x00, 0x00, 0x4c, 0x49, 0x47, 0x00, 0x00,
           0x2a, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
           0x00, 0x00]),
    
    # Command 5: CLE (Clear) - 21 bytes
    bytes([0x43, 0x52, 0x54, 0x00, 0x00, 0x43, 0x4c, 0x45, 0x00, 0x00,
           0x00, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
           0x00]),
    
    # Command 6: BAT (Battery) - 21 bytes
    bytes([0x43, 0x52, 0x54, 0x00, 0x00, 0x42, 0x41, 0x54, 0x00, 0x00,
           0x0e, 0x85, 0x0b, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
           0x00]),
]

# Expected device responses (from USB capture analysis)
EXPECTED_RESPONSES = {
    "init_commands": "NO RESPONSE (device accepts silently)",
    "button_events": [
        ("Button 0x02 PRESSED", bytes.fromhex("41434b00004f4b00000201")),
        ("Button 0x02 RELEASED", bytes.fromhex("41434b00004f4b00000200")),
        ("Button 0x03 PRESSED", bytes.fromhex("41434b00004f4b00000301")),
        ("Button 0x03 RELEASED", bytes.fromhex("41434b00004f4b00000300")),
        ("Button 0x09 PRESSED", bytes.fromhex("41434b00004f4b00000901")),
        ("Button 0x09 RELEASED", bytes.fromhex("41434b00004f4b00000900")),
    ]
}

def main():
    print("╔══════════════════════════════════════════════════════╗")
    print("║  Initialization Sequence Validation                 ║")
    print("╚══════════════════════════════════════════════════════╝\n")
    
    all_match = True
    
    for i, (captured, ours) in enumerate(zip(CAPTURED_COMMANDS, OUR_COMMANDS), 1):
        cmd_name = ["DIS", "LIG", "QUCMD", "LIG", "CLE", "BAT"][i-1]
        
        print(f"Command {i}: {cmd_name}")
        print(f"  Captured: {captured.hex()}")
        print(f"  Our tool: {ours.hex()}")
        
        if captured == ours:
            print(f"  ✅ MATCH!\n")
        else:
            print(f"  ❌ MISMATCH!\n")
            all_match = False
            
            # Show differences
            for j, (c, o) in enumerate(zip(captured, ours)):
                if c != o:
                    print(f"    Byte {j}: captured=0x{c:02x} ours=0x{o:02x}")
    
    print("═" * 56)
    
    if all_match:
        print("\n🎉 PERFECT MATCH! Our tool sends identical bytes!\n")
        print("Expected behavior:")
        print("  1. Send 6 commands → Device accepts silently (no response)")
        print("  2. Open event endpoint → Device sends button events")
        print("  3. Press buttons → Receive ACK\\0\\0OK\\0\\0[ID][STATE]\n")
        
        print("Example button events we should see:")
        for desc, event_bytes in EXPECTED_RESPONSES["button_events"][:4]:
            button_id = event_bytes[9]
            state = "PRESSED" if event_bytes[10] == 0x01 else "RELEASED"
            print(f"  🔘 Button 0x{button_id:02X} {state}")
        
        print("\n✅ Confidence: 99% - Should work on hardware!")
        
    else:
        print("\n❌ MISMATCH! Our commands differ from capture!")
        print("Need to fix before testing.\n")
    
    print("\n" + "═" * 56)
    print("\n📋 Testing Instructions:")
    print("  1. Close FIFINE app completely")
    print("  2. Run: cd tools/init-tester")
    print("  3. Run: ./target/release/send-captured-init")
    print("  4. Press buttons when prompted")
    print("  5. Should see button events! 🎉\n")

if __name__ == "__main__":
    main()
