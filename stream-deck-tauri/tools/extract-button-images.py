#!/usr/bin/env python3
"""
Extract per-button JPEG payloads from `fifine-d6-static-buttons-usb-capture.pcapng`.

We replay the USB capture using tshark, watch for CRT BAT headers, and then
collect the exact number of bytes advertised for each button before writing
them out as `button_img_<row>_<col>.jpg`.
"""

import subprocess
import sys
from pathlib import Path

PCAP = Path("fifine-d6-static-buttons-usb-capture.pcapng")
OUTPUT_DIR = Path("extracted-button-images")


def main() -> int:
    if not PCAP.exists():
        print(f"PCAP not found: {PCAP}", file=sys.stderr)
        return 1

    OUTPUT_DIR.mkdir(exist_ok=True)

    cmd = [
        "tshark",
        "-r",
        str(PCAP),
        "-T",
        "fields",
        "-e",
        "frame.number",
        "-e",
        "usb.capdata",
    ]

    try:
        proc = subprocess.run(cmd, check=True, capture_output=True, text=True)
    except subprocess.CalledProcessError as exc:
        print("tshark failed:", exc, file=sys.stderr)
        print(exc.stdout, file=sys.stderr)
        print(exc.stderr, file=sys.stderr)
        return exc.returncode

    current_button = None
    current_len = 0
    buffer = bytearray()
    saved = {}

    for line in proc.stdout.splitlines():
        if not line.strip():
            continue

        parts = line.split("\t")
        if len(parts) < 2:
            continue

        frame_no, hex_blob = parts[0], parts[1]
        if not hex_blob:
            continue

        try:
            data = bytes.fromhex(hex_blob)
        except ValueError:
            print(f"Skipping frame {frame_no}: invalid hex payload", file=sys.stderr)
            continue

        if data.startswith(b"CRT\x00\x00BAT\x00\x00"):
            if current_button is not None and len(buffer) < current_len:
                print(
                    f"⚠️  Frame {frame_no}: previous button 0x{current_button:02X} "
                    "did not receive enough data",
                    file=sys.stderr,
                )

            expected = (data[10] << 8) | data[11]
            button_id = data[12]

            current_button = button_id
            current_len = expected
            buffer = bytearray()

            print(
                f"Frame {frame_no}: CRT BAT for button 0x{button_id:02X} "
                f"(expect {expected} bytes)"
            )
            continue

        if current_button is None:
            continue

        buffer.extend(data)
        if len(buffer) >= current_len:
            payload = bytes(buffer[:current_len])
            row = ((current_button - 1) // 5) + 1
            col = ((current_button - 1) % 5) + 1
            out_path = OUTPUT_DIR / f"button_img_{row}_{col}.jpg"
            out_path.write_bytes(payload)
            saved[(row, col)] = out_path

            print(
                f"   ↳ Saved button ({row},{col}) to {out_path} "
                f"({current_len} bytes)"
            )

            # Reset state for next image
            current_button = None
            current_len = 0
            buffer = bytearray()

    if current_button is not None and len(buffer) < current_len:
        print(
            f"⚠️  Final button 0x{current_button:02X} incomplete "
            f"({len(buffer)}/{current_len} bytes)",
            file=sys.stderr,
        )

    if not saved:
        print("No button images were extracted.", file=sys.stderr)
        return 2

    print("\nSummary:")
    for (row, col), path in sorted(saved.items()):
        print(f" - ({row},{col}) → {path}")

    return 0


if __name__ == "__main__":
    raise SystemExit(main())
