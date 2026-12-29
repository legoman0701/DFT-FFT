use dft_fft::complex::{ComplexImage, max_error};
use dft_fft::dft::{Direction, dft_2d};
use dft_fft::fft2d::{fft_2d, ifft_2d};
use dft_fft::gray_image::GrayImage;

fn main() {
    for (width, height) in [(8, 8), (16, 16), (16, 8)] {
        let image = GrayImage::from_fn(width, height, |x, y| {
            ((31 * x + 17 * y + 7 * x * y) % 256) as f64
        });
        let input = ComplexImage::from_image(&image);
        let spectrum = fft_2d(&input);
        let oracle = dft_2d(&input, Direction::Forward);
        let restored = ifft_2d(&spectrum).to_image();
        println!("{width}x{height}:");
        println!("  F(0, 0): {:.3}", spectrum.get(0, 0).norm());
        println!(
            "  matches the oracle: {}",
            max_error(spectrum.data(), oracle.data()) < 1e-8
        );
        println!("  round-trip: {}", restored.max_abs_diff(&image) < 1e-9);
    }
}
