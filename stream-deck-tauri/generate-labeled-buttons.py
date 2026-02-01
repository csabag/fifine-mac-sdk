#!/usr/bin/env python3
"""Generate 15 labeled 100x100 JPEG button images for FIFINE D6"""

from PIL import Image, ImageDraw, ImageFont
import os

# Create output directory
os.makedirs('labeled-buttons', exist_ok=True)

# Color palette for buttons (one per button, cycling)
COLORS = [
    (220, 50, 50),    # Red
    (50, 220, 50),    # Green
    (50, 50, 220),    # Blue
    (220, 220, 50),   # Yellow
    (220, 50, 220),   # Magenta
    (50, 220, 220),   # Cyan
    (220, 120, 50),   # Orange
    (120, 50, 220),   # Purple
    (220, 180, 180),  # Pink
    (180, 220, 50),   # Lime
    (50, 180, 220),   # Sky Blue
    (180, 180, 220),  # Lavender
    (220, 180, 120),  # Peach
    (120, 220, 180),  # Mint
    (180, 120, 220),  # Violet
]

def create_button_image(row, col):
    """Create a labeled 100x100 button image"""
    
    # Create image with background color
    button_idx = (row - 1) * 5 + (col - 1)
    bg_color = COLORS[button_idx % len(COLORS)]
    img = Image.new('RGB', (100, 100), color=bg_color)
    
    draw = ImageDraw.Draw(img)
    
    # Try to use a nice font, fall back to default
    try:
        # Try different possible font locations
        font_large = ImageFont.truetype('/System/Library/Fonts/Helvetica.ttc', 36)
        font_small = ImageFont.truetype('/System/Library/Fonts/Helvetica.ttc', 16)
    except:
        try:
            font_large = ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf', 36)
            font_small = ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf', 16)
        except:
            # Fall back to default
            font_large = ImageFont.load_default()
            font_small = ImageFont.load_default()
    
    # Draw coordinate label
    label = f"{row},{col}"
    
    # Get text bounding box for centering
    bbox = draw.textbbox((0, 0), label, font=font_large)
    text_width = bbox[2] - bbox[0]
    text_height = bbox[3] - bbox[1]
    
    # Center the text
    x = (100 - text_width) // 2
    y = (100 - text_height) // 2 - 5
    
    # Draw white text with black outline for visibility
    outline_color = (0, 0, 0)
    text_color = (255, 255, 255)
    
    # Draw outline (simple approach)
    for adj_x in [-1, 0, 1]:
        for adj_y in [-1, 0, 1]:
            if adj_x != 0 or adj_y != 0:
                draw.text((x + adj_x, y + adj_y), label, font=font_large, fill=outline_color)
    
    # Draw main text
    draw.text((x, y), label, font=font_large, fill=text_color)
    
    # Add small "Button" text at bottom
    button_text = f"Btn #{button_idx + 1:02d}"
    bbox_small = draw.textbbox((0, 0), button_text, font=font_small)
    text_width_small = bbox_small[2] - bbox_small[0]
    x_small = (100 - text_width_small) // 2
    
    # Outline for small text
    for adj_x in [-1, 0, 1]:
        for adj_y in [-1, 0, 1]:
            if adj_x != 0 or adj_y != 0:
                draw.text((x_small + adj_x, 78 + adj_y), button_text, font=font_small, fill=outline_color)
    draw.text((x_small, 78), button_text, font=font_small, fill=text_color)
    
    return img

# Generate all 15 button images (3 rows × 5 columns)
print("Generating labeled button images...")
print()

for row in range(1, 4):  # 3 rows
    for col in range(1, 6):  # 5 columns
        img = create_button_image(row, col)
        
        # Save as JPEG with quality 85 (same as device expects)
        filename = f'labeled-buttons/button-r{row}-c{col}.jpg'
        img.save(filename, 'JPEG', quality=85, optimize=True)
        
        button_idx = (row - 1) * 5 + (col - 1)
        color = COLORS[button_idx % len(COLORS)]
        print(f"✅ Created {filename} - ({row},{col}) - RGB{color}")

print()
print(f"📁 All 15 button images saved to labeled-buttons/")
print(f"📏 Size: 100×100 pixels, JPEG format, quality 85")
print()
print("Next: Use send-labeled-buttons to upload them to the device!")
