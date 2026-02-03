use image::{DynamicImage, ImageBuffer, Rgba};
use imageproc::drawing::draw_text_mut;
use rusttype::{point, Font, Scale};
use std::env;
use std::error::Error;
use std::fs;
use std::path::PathBuf;

const WIDTH: u32 = 100;
const HEIGHT: u32 = 100;
const DEFAULT_SECONDS: u32 = 6;
const DEFAULT_FPS: u32 = 10;
const FONT_DATA: &[u8] = include_bytes!("../../../../src-tauri/fonts/Inter-Bold.ttf");

const PALETTE: &[(u8, u8, u8)] = &[
    (220, 50, 50),
    (50, 220, 50),
    (50, 50, 220),
    (240, 200, 60),
    (220, 60, 220),
    (60, 220, 220),
    (245, 135, 40),
    (130, 60, 240),
    (240, 190, 200),
    (130, 230, 80),
];

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();
    let total_seconds = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(DEFAULT_SECONDS);
    let fps = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(DEFAULT_FPS);
    let out_dir = args
        .get(3)
        .cloned()
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("generated-frames"));

    fs::create_dir_all(&out_dir)?;
    let total_frames = total_seconds * fps;
    let font = Font::try_from_bytes(FONT_DATA).expect("valid font");
    let scale = Scale::uniform(34.0);

    println!("🎞️  Generating {} frames @ {} fps → {}", total_frames, fps, out_dir.display());

    for frame in 0..total_frames {
        let bg = PALETTE[(frame as usize) % PALETTE.len()];
        for row in 1..=3 {
            for col in 1..=5 {
                let mut img = ImageBuffer::from_pixel(WIDTH, HEIGHT, Rgba([bg.0, bg.1, bg.2, 255]));
                let label = format!("{},{}", row, col);
                draw_centered_text(&mut img, &font, scale, &label);

                let filename = out_dir.join(format!("frame_{:03}_r{}_c{}.jpg", frame, row, col));
                save_jpeg(&img, &filename)?;
            }
        }
    }

    println!("✅ Done!");
    println!("   Hint: {} frames → {:.1} seconds of animation at {} fps", total_frames, total_frames as f32 / fps as f32, fps);
    Ok(())
}

fn draw_centered_text(img: &mut ImageBuffer<Rgba<u8>, Vec<u8>>, font: &Font, scale: Scale, text: &str) {
    let v_metrics = font.v_metrics(scale);
    let glyphs: Vec<_> = font.layout(text, scale, point(0.0, v_metrics.ascent)).collect();

    let width = glyphs
        .iter()
        .rev()
        .find_map(|g| g.pixel_bounding_box().map(|bb| bb.max.x as f32))
        .unwrap_or(0.0);
    let height = v_metrics.ascent - v_metrics.descent;

    let x = ((WIDTH as f32 - width) / 2.0).max(0.0).round() as i32;
    let y = ((HEIGHT as f32 - height) / 2.0).round() as i32;

    draw_text_mut(
        img,
        Rgba([255, 255, 255, 255]),
        x,
        y,
        scale,
        font,
        text,
    );
}

fn save_jpeg(img: &ImageBuffer<Rgba<u8>, Vec<u8>>, path: &PathBuf) -> Result<(), Box<dyn Error>> {
    let rgb = DynamicImage::ImageRgba8(img.clone()).into_rgb8();
    let mut data = Vec::new();
    let mut cursor = std::io::Cursor::new(&mut data);
    rgb.write_to(&mut cursor, image::ImageFormat::Jpeg)?;
    fs::write(path, data)?;
    Ok(())
}
