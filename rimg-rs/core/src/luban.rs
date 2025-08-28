// Luban compression algorithm implementation in Rust
// reference: https://github.com/Curzibn/Luban/blob/master/library/src/main/java/top/zibin/luban/Engine.java
use image::imageops::{FilterType, resize};
use image::{DynamicImage, GenericImageView, ImageFormat};
use std::io::Cursor;

use crate::error::RimgError;

pub struct Luban {
    dynamic_img: DynamicImage,
    width: u32,
    height: u32,
    focus_alpha: bool,
}

impl Luban {
    /// Create a Luban instance from raw image data
    pub fn from_raw(raw: &[u8]) -> Result<Self, RimgError> {
        let dynamic_img = image::load_from_memory(raw)?;
        let (width, height) = dynamic_img.dimensions();
        let focus_alpha = dynamic_img.color().has_alpha();
        Ok(Self {
            dynamic_img,
            width,
            height,
            focus_alpha,
        })
    }

    /// luban compute sample size
    fn compute_size(&self) -> u32 {
        let mut w = self.width;
        let mut h = self.height;
        if w % 2 == 1 {
            w += 1;
        }
        if h % 2 == 1 {
            h += 1;
        }
        let long_side = w.max(h);
        let short_side = w.min(h);
        let scale = short_side as f32 / long_side as f32;
        if scale <= 1.0 && scale > 0.5625 {
            if long_side < 1664 {
                return 1;
            } else if long_side < 4990 {
                return 2;
            } else if long_side < 10240 {
                return 4;
            } else {
                return long_side / 1280;
            }
        } else if scale <= 0.5625 && scale > 0.5 {
            return long_side / 1280;
        } else {
            return (long_side as f32 / (1280.0 / scale)).ceil() as u32;
        }
    }

    // compress logic
    pub fn compress(&self, filter: FilterType) -> Result<Vec<u8>, RimgError> {
        let sample_size = self.compute_size();
        let (w, h) = (self.width / sample_size, self.height / sample_size);
        let resized_img = resize(&self.dynamic_img, w, h, filter);

        let mut out = Vec::new();
        let mut cursor = Cursor::new(&mut out);

        if self.focus_alpha {
            let rgba_img = DynamicImage::ImageRgba8(resized_img);
            rgba_img.write_to(&mut cursor, ImageFormat::Png)?;
        } else {
            let rgb_img = DynamicImage::ImageRgba8(resized_img).to_rgb8();
            rgb_img.write_to(&mut cursor, ImageFormat::Jpeg)?;
        }

        Ok(out)
    }
}
