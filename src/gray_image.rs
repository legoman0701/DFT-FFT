use std::error::Error;
use std::fmt;

/// A grayscale image, stored row by row in a flat buffer.
/// Invariant: width > 0, height > 0 and data.len() == width * height.
#[derive(Debug, Clone, PartialEq)]
pub struct GrayImage {
    width: usize,
    height: usize,
    data: Vec<f64>,
}

/// The dimensions do not describe a valid buffer of `len` pixels.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DimensionError {
    pub width: usize,
    pub height: usize,
    pub len: usize,
}

impl fmt::Display for DimensionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!("FIXME: DimensionError::fmt")
    }
}

impl Error for DimensionError {}

impl GrayImage {
    /// Take ownership of `data`. Fail if a dimension is 0 or if the length is wrong.
    pub fn new(width: usize, height: usize, data: Vec<f64>) -> Result<Self, DimensionError> {
        todo!("FIXME: GrayImage::new")
    }

    /// Image whose pixel (x, y) is f(x, y). Panic if a dimension is 0.
    pub fn from_fn(width: usize, height: usize, f: impl Fn(usize, usize) -> f64) -> Self {
        todo!("FIXME: GrayImage::from_fn")
    }

    pub fn width(&self) -> usize {
        todo!("FIXME: GrayImage::width")
    }

    pub fn height(&self) -> usize {
        todo!("FIXME: GrayImage::height")
    }

    pub fn data(&self) -> &[f64] {
        todo!("FIXME: GrayImage::data")
    }

    /// Position of the pixel (x, y) in the buffer. Panic if it is outside of the image.
    pub fn index(&self, x: usize, y: usize) -> usize {
        todo!("FIXME: GrayImage::index")
    }

    pub fn get(&self, x: usize, y: usize) -> f64 {
        todo!("FIXME: GrayImage::get")
    }

    pub fn set(&mut self, x: usize, y: usize, value: f64) {
        todo!("FIXME: GrayImage::set")
    }

    pub fn has_power_of_two_dimensions(&self) -> bool {
        todo!("FIXME: GrayImage::has_power_of_two_dimensions")
    }

    /// Extend each dimension to the next power of two. The new pixels are 0.0.
    pub fn pad_to_power_of_two(&self) -> Self {
        todo!("FIXME: GrayImage::pad_to_power_of_two")
    }

    /// Top-left part of the image. Panic if it is larger than the image.
    pub fn crop(&self, width: usize, height: usize) -> Self {
        todo!("FIXME: GrayImage::crop")
    }

    /// Map the pixels linearly to 0.0..=255.0. A constant image becomes black.
    pub fn normalized(&self) -> Self {
        todo!("FIXME: GrayImage::normalized")
    }

    /// Largest absolute difference. Panic if the dimensions are different.
    pub fn max_abs_diff(&self, other: &Self) -> f64 {
        todo!("FIXME: GrayImage::max_abs_diff")
    }
}

#[cfg(test)]
mod tests {
    // FIXME: use super::*;

    #[test]
    fn new_rejects_bad_dimensions() {
        todo!("FIXME: test")
    }

    #[test]
    fn index_is_row_major() {
        todo!("FIXME: test")
    }

    #[test]
    // FIXME: add #[should_panic] once the body is written.
    fn index_panics_out_of_row() {
        todo!("FIXME: test")
    }

    #[test]
    fn pad_then_crop_is_identity() {
        todo!("FIXME: test")
    }

    #[test]
    fn pad_keeps_power_of_two_sizes() {
        todo!("FIXME: test")
    }

    #[test]
    fn normalized_spans_full_range() {
        todo!("FIXME: test")
    }
}
