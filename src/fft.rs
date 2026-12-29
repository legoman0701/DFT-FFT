use crate::complex::Complex;
use crate::dft::Direction;

/// Reverse the `bits` least significant bits of `index`. `reverse_bits` is forbidden.
pub fn bit_reverse(index: usize, bits: u32) -> usize {
    todo!("FIXME: bit_reverse")
}

/// Move each element to its bit-reversed index, in place.
/// Panic if the length is not a power of two.
pub fn bit_reverse_permute<T>(data: &mut [T]) {
    todo!("FIXME: bit_reverse_permute")
}

/// Iterative radix-2 FFT, in place. The inverse includes the factor 1 / N.
/// Panic if the length is not a power of two.
pub fn fft_1d(data: &mut [Complex], direction: Direction) {
    todo!("FIXME: fft_1d")
}

#[cfg(test)]
mod tests {
    // FIXME: use super::*;

    #[test]
    fn bit_reverse_known_values() {
        todo!("FIXME: test")
    }

    #[test]
    fn permute_8() {
        todo!("FIXME: test")
    }

    #[test]
    fn fft_matches_naive_dft() {
        todo!("FIXME: test")
    }

    #[test]
    fn fft_round_trip() {
        todo!("FIXME: test")
    }

    #[test]
    // FIXME: add #[should_panic] once the body is written.
    fn fft_rejects_non_power_of_two() {
        todo!("FIXME: test")
    }

    #[test]
    // FIXME: add #[should_panic] once the body is written.
    fn fft_rejects_empty() {
        todo!("FIXME: test")
    }
}
