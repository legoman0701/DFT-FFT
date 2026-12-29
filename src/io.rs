//! The only file allowed to use the `image` crate.

use crate::gray_image::GrayImage;
use std::error::Error;
use std::path::Path;

/// Load an image as 8-bit grayscale. Never panic because of a bad file.
pub fn load_gray(path: impl AsRef<Path>) -> Result<GrayImage, Box<dyn Error>> {
    todo!("FIXME: load_gray")
}

/// Save an 8-bit grayscale PNG. Each pixel is rounded, then clamped to 0..=255.
pub fn save_gray(image: &GrayImage, path: impl AsRef<Path>) -> Result<(), Box<dyn Error>> {
    todo!("FIXME: save_gray")
}

#[cfg(test)]
mod tests {
    // FIXME: use super::*;

    #[test]
    fn save_then_load_rounds_and_clamps() {
        todo!("FIXME: test")
    }

    #[test]
    fn load_missing_file_is_an_error() {
        todo!("FIXME: test")
    }
}
