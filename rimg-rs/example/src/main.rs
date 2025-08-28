use core::{
    ExtendedColorType, FilterType, error::RimgError, luban::Luban, webp_convert::WebpConvert,
};
use std::{fs, time::Instant};

fn main() -> Result<(), RimgError> {
    let img = fs::read(r"../img/1.jpg")?;
    println!("1.jpg size: {} bytes", img.len());

    // Luban compression
    println!("Start compressing...");
    let start_time = Instant::now();
    let compress_img = Luban::from_raw(&img)?.compress(FilterType::Triangle)?;
    println!(
        "Compressed image size: {} bytes, duration: {:?}",
        compress_img.len(),
        start_time.elapsed()
    );
    fs::write(r"../img/compressed_image.png", &compress_img)?;

    // WebP conversion
    let img = fs::read(r"../img/2.png")?;
    println!("\n2.png size: {} bytes", img.len());
    println!("Start Converting...");
    let start_time = Instant::now();
    let converted_img = WebpConvert::from_raw(img)?.convert(ExtendedColorType::Rgba8)?;
    println!(
        "Converted image size: {} bytes, duration: {:?}",
        converted_img.len(),
        start_time.elapsed()
    );
    fs::write(r"../img/converted_img.webp", &converted_img)?;

    Ok(())
}
