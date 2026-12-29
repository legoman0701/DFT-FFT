use crate::complex::{Complex, ComplexImage};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Forward,
    Inverse,
}

impl Direction {
    /// Sign of the exponent: -1.0 for Forward, 1.0 for Inverse.
    pub fn sign(self) -> f64 {
        todo!("FIXME: Direction::sign")
    }
}

/// Naive DFT. The inverse includes the factor 1 / N. Any positive length is valid.
pub fn dft_1d(input: &[Complex], direction: Direction) -> Vec<Complex> {
    todo!("FIXME: dft_1d")
}

/// Naive 2D DFT, with the direct double sum. The inverse includes the factor 1 / (W * H).
/// Calling `dft_1d` here is forbidden.
pub fn dft_2d(input: &ComplexImage, direction: Direction) -> ComplexImage {
    todo!("FIXME: dft_2d")
}

/// Signals shared by the tests of the whole subject.
/// Import them with: use crate::dft::test_signals::{pattern, signal};
#[cfg(test)]
pub(crate) mod test_signals {
    use crate::complex::Complex;
    use crate::gray_image::GrayImage;

    /// s[n] = ((37n + 11n^2) mod 256) + i (53n mod 256)
    pub(crate) fn signal(len: usize) -> Vec<Complex> {
        todo!("FIXME: signal")
    }

    /// P(x, y) = (31x + 17y + 7xy) mod 256
    pub(crate) fn pattern(width: usize, height: usize) -> GrayImage {
        todo!("FIXME: pattern")
    }
}

#[cfg(test)]
mod tests {
    // FIXME: use super::*;

    #[test]
    fn dft_1d_known_values() {
        todo!("FIXME: test")
    }

    #[test]
    fn dft_1d_impulse_is_flat() {
        todo!("FIXME: test")
    }

    #[test]
    fn dft_1d_round_trip() {
        todo!("FIXME: test")
    }

    #[test]
    fn dft_2d_known_values() {
        todo!("FIXME: test")
    }

    #[test]
    fn dft_2d_round_trip() {
        todo!("FIXME: test")
    }
}
