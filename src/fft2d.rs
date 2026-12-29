use crate::complex::ComplexImage;

/// H x W image whose element (y, x) is the element (x, y) of `input`.
pub fn transpose(input: &ComplexImage) -> ComplexImage {
    todo!("FIXME: transpose")
}

/// 2D FFT, with the same orientation as `dft_2d`.
/// Panic if a dimension is not a power of two.
pub fn fft_2d(input: &ComplexImage) -> ComplexImage {
    todo!("FIXME: fft_2d")
}

/// Inverse 2D FFT, including the factor 1 / (W * H).
pub fn ifft_2d(input: &ComplexImage) -> ComplexImage {
    todo!("FIXME: ifft_2d")
}

#[cfg(test)]
mod tests {
    // FIXME: use super::*;

    #[test]
    fn transpose_swaps_dimensions() {
        todo!("FIXME: test")
    }

    #[test]
    fn fft_2d_matches_oracle() {
        todo!("FIXME: test")
    }

    #[test]
    fn round_trip() {
        todo!("FIXME: test")
    }

    #[test]
    fn parseval() {
        todo!("FIXME: test")
    }
}
