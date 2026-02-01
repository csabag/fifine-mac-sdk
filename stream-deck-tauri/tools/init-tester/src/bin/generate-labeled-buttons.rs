use image::{ImageBuffer, Rgb, RgbImage};
use std::fs;

// Color palette for buttons
const COLORS: &[(u8, u8, u8)] = &[
    (220, 50, 50),    // Red
    (50, 220, 50),    // Green
    (50, 50, 220),    // Blue
    (220, 220, 50),   // Yellow
    (220, 50, 220),   // Magenta
    (50, 220, 220),   // Cyan
    (220, 120, 50),   // Orange
    (120, 50, 220),   // Purple
    (220, 180, 180),  // Pink
    (180, 220, 50),   // Lime
    (50, 180, 220),   // Sky Blue
    (180, 180, 220),  // Lavender
    (220, 180, 120),  // Peach
    (120, 220, 180),  // Mint
    (180, 120, 220),  // Violet
];

fn create_button_image(row: u8, col: u8) -> Vec<u8> {
    let button_idx = ((row - 1) * 5 + (col - 1)) as usize;
    let color = COLORS[button_idx % COLORS.len()];
    
    // Create solid color image
    let img: RgbImage = ImageBuffer::from_pixel(100, 100, Rgb([color.0, color.1, color.2]));
    
    // Note: For now creating solid colors. Text rendering would require
    // additional dependencies (rusttype/ab_glyph). The solid colors with
    // different hues will help identify button positions.
    
    // Encode as JPEG
    let mut jpeg_data = Vec::new();
    let encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg_data, 85);
    img.write_with_encoder(encoder).unwrap();
    
    jpeg_data
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("╔══════════════════════════════════════════════════════╗");
    println!("║   Generate Labeled Button Images                    ║");
    println!("║   15 colored 100×100 JPEGs                          ║");
    println!("╚══════════════════════════════════════════════════════╝\n");
    
    // Create output directory
    fs::create_dir_all("../../labeled-buttons")?;
    
    println!("Generating button images...\n");
    
    for row in 1..=3 {
        for col in 1..=5 {
            let img_data = create_button_image(row, col);
            let button_idx = (row - 1) * 5 + (col - 1);
            let color = COLORS[button_idx as usize % COLORS.len()];
            
            let filename = format!("../../labeled-buttons/button-r{}-c{}.jpg", row, col);
            fs::write(&filename, &img_data)?;
            
            println!("✅ {} - ({},{}) - RGB({},{},{})", 
                     filename, row, col, color.0, color.1, color.2);
        }
    }
    
    println!("\n📁 All 15 button images saved to labeled-buttons/");
    println!("📏 Size: 100×100 pixels, JPEG quality 85");
    println!("\n💡 Each button has a unique color to identify its position!");
    println!("   Row 1: Red, Green, Blue, Yellow, Magenta");
    println!("   Row 2: Cyan, Orange, Purple, Pink, Lime");  
    println!("   Row 3: Sky Blue, Lavender, Peach, Mint, Violet");
    
    Ok(())
}
