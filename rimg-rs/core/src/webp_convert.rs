use image::{DynamicImage, ExtendedColorType, GenericImageView, codecs::webp::WebPEncoder};

use crate::error::RimgError;

pub struct WebpConvert {
    dynamic_img: DynamicImage,
    width: u32,
    height: u32,
    focus_alpha: bool,
}

impl WebpConvert {
    /// Create a WebpCompressor from raw image data.
    pub fn from_raw(raw: Vec<u8>) -> Result<Self, RimgError> {
        let dynamic_img = image::load_from_memory(&raw)?;
        let (width, height) = dynamic_img.dimensions();
        let focus_alpha = dynamic_img.color().has_alpha();
        Ok(Self {
            dynamic_img,
            width,
            height,
            focus_alpha,
        })
    }

    /// Check if the image has an alpha channel.
    pub fn is_focus_alpha(&self) -> bool {
        self.focus_alpha
    }

    /// Convert the image to WebP format.
    pub fn convert(&self, color_type: ExtendedColorType) -> Result<Vec<u8>, RimgError> {
        let mut buf = Vec::new();
        let raw = self.dynamic_img.as_bytes();
        WebPEncoder::new_lossless(&mut buf).encode(&raw, self.width, self.height, color_type)?;
        Ok(buf)
    }
}
