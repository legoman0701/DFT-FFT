use dft_fft::complex::{Complex, ComplexImage};
use dft_fft::dft::{Direction, dft_1d, dft_2d};
use dft_fft::gray_image::GrayImage;
use std::f64::consts::TAU;

fn main() {
    let signal = [1.0, 2.0, 3.0, 4.0].map(|re| Complex::new(re, 0.0));
    println!("|X| of [1, 2, 3, 4]:");
    for (k, value) in dft_1d(&signal, Direction::Forward).iter().enumerate() {
        println!("  k = {k}: {:.3}", value.norm());
    }

    // 3 periods along x, 1 period along y, on a 16x8 patch.
    let wave = GrayImage::from_fn(16, 8, |x, y| {
        (TAU * (3.0 * x as f64 / 16.0 + y as f64 / 8.0)).cos()
    });
    let spectrum = dft_2d(&ComplexImage::from_image(&wave), Direction::Forward);
    println!("Peaks of the 16x8 wave:");
    for v in 0..spectrum.height() {
        for u in 0..spectrum.width() {
            let norm = spectrum.get(u, v).norm();
            if norm > 1e-6 {
                println!("  (u, v) = ({u}, {v}): {norm:.3}");
            }
        }
    }
}
