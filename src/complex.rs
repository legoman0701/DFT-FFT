use crate::gray_image::GrayImage;
use std::ops::{Add, AddAssign, Mul, Sub};

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Complex {
    pub re: f64,
    pub im: f64,
}

impl Complex {
    pub const ZERO: Self = Self { re: 0.0, im: 0.0 };
    pub const ONE: Self = Self { re: 1.0, im: 0.0 };

    pub fn new(re: f64, im: f64) -> Self {
        todo!("FIXME: Complex::new")
    }

    /// cos(theta) + i sin(theta)
    pub fn cis(theta: f64) -> Self {
        todo!("FIXME: Complex::cis")
    }

    pub fn conj(self) -> Self {
        todo!("FIXME: Complex::conj")
    }

    /// Multiply by a real number.
    pub fn scale(self, factor: f64) -> Self {
        todo!("FIXME: Complex::scale")
    }

    pub fn norm(self) -> f64 {
        todo!("FIXME: Complex::norm")
    }
}

impl Add for Complex {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        todo!("FIXME: Complex::add")
    }
}

impl Sub for Complex {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        todo!("FIXME: Complex::sub")
    }
}

impl Mul for Complex {
    type Output = Self;

    fn mul(self, other: Self) -> Self {
        todo!("FIXME: Complex::mul")
    }
}

impl AddAssign for Complex {
    fn add_assign(&mut self, other: Self) {
        todo!("FIXME: Complex::add_assign")
    }
}

/// Largest |a[i] - b[i]|. Panic if the lengths are different.
pub fn max_error(a: &[Complex], b: &[Complex]) -> f64 {
    todo!("FIXME: max_error")
}

/// Same layout and same invariant as GrayImage.
#[derive(Debug, Clone, PartialEq)]
pub struct ComplexImage {
    width: usize,
    height: usize,
    data: Vec<Complex>,
}

impl ComplexImage {
    /// Panic if a dimension is 0.
    pub fn zeros(width: usize, height: usize) -> Self {
        todo!("FIXME: ComplexImage::zeros")
    }

    /// Every imaginary part is 0.0.
    pub fn from_image(image: &GrayImage) -> Self {
        todo!("FIXME: ComplexImage::from_image")
    }

    /// Keep only the real parts.
    pub fn to_image(&self) -> GrayImage {
        todo!("FIXME: ComplexImage::to_image")
    }

    pub fn width(&self) -> usize {
        todo!("FIXME: ComplexImage::width")
    }

    pub fn height(&self) -> usize {
        todo!("FIXME: ComplexImage::height")
    }

    pub fn data(&self) -> &[Complex] {
        todo!("FIXME: ComplexImage::data")
    }

    pub fn data_mut(&mut self) -> &mut [Complex] {
        todo!("FIXME: ComplexImage::data_mut")
    }

    /// Panic if (x, y) is outside of the image.
    pub fn index(&self, x: usize, y: usize) -> usize {
        todo!("FIXME: ComplexImage::index")
    }

    pub fn get(&self, x: usize, y: usize) -> Complex {
        todo!("FIXME: ComplexImage::get")
    }

    pub fn set(&mut self, x: usize, y: usize, value: Complex) {
        todo!("FIXME: ComplexImage::set")
    }
}

#[cfg(test)]
mod tests {
    // FIXME: use super::*;

    #[test]
    fn arithmetic() {
        todo!("FIXME: test")
    }

    #[test]
    fn cis_quarter_turn() {
        todo!("FIXME: test")
    }
}
