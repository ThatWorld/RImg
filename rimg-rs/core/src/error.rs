use thiserror::Error;

#[derive(Debug, Error)]
pub enum RimgError {
    #[error("Failed to create image buffer")]
    ImageBufferCreationError,
    #[error("Compression error")]
    CompressError,
    #[error("Invalid image data")]
    InvalidImageData,
    #[error("Image processing error: {0}")]
    ImageError(#[from] image::ImageError),
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
}
