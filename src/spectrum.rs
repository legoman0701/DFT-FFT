use crate::complex::ComplexImage;
use crate::gray_image::GrayImage;

/// Move the frequency (0, 0) from the top-left corner to the center.
pub fn fftshift(input: &ComplexImage) -> ComplexImage {
    todo!("FIXME: fftshift")
}

/// ln(1 + |F(u, v)|), not normalized.
pub fn log_magnitude(input: &ComplexImage) -> GrayImage {
    todo!("FIXME: log_magnitude")
}

#[cfg(test)]
mod tests {
    // FIXME: use super::*;

    #[test]
    fn fftshift_centers_dc() {
        todo!("FIXME: test")
    }

    #[test]
    fn fftshift_is_an_involution() {
        todo!("FIXME: test")
    }

    #[test]
    fn log_magnitude_known_values() {
        todo!("FIXME: test")
    }
}
