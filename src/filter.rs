use crate::complex::ComplexImage;
use crate::gray_image::GrayImage;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilterKind {
    LowPass,
    HighPass,
}

/// Centered mask made of 0.0 and 1.0.
pub fn ideal_mask(width: usize, height: usize, kind: FilterKind, cutoff: f64) -> GrayImage {
    todo!("FIXME: ideal_mask")
}

/// Multiply each element by the mask. Panic if the dimensions are different.
pub fn apply_mask(spectrum: &mut ComplexImage, mask: &GrayImage) {
    todo!("FIXME: apply_mask")
}

/// Filter an image of any size. The result has the original dimensions.
pub fn filter_image(image: &GrayImage, kind: FilterKind, cutoff: f64) -> GrayImage {
    todo!("FIXME: filter_image")
}

#[cfg(test)]
mod tests {
    // FIXME: use super::*;

    #[test]
    fn mask_known_values() {
        todo!("FIXME: test")
    }

    #[test]
    fn low_pass_separates_waves() {
        todo!("FIXME: test")
    }

    #[test]
    fn low_plus_high_is_identity() {
        todo!("FIXME: test")
    }
}
