use dft_fft::complex::{Complex, max_error};
use dft_fft::dft::{Direction, dft_1d};
use dft_fft::fft::{bit_reverse_permute, fft_1d};

fn main() {
    let mut order: Vec<usize> = (0..16).collect();
    bit_reverse_permute(&mut order);
    println!("{order:?}");

    for n in [1, 2, 8, 64, 1024] {
        let signal: Vec<Complex> = (0..n)
            .map(|i| Complex::new(((37 * i + 11 * i * i) % 256) as f64, 0.0))
            .collect();
        let expected = dft_1d(&signal, Direction::Forward);
        let mut actual = signal;
        fft_1d(&mut actual, Direction::Forward);
        println!(
            "N = {n:4}: below 1e-8: {}",
            max_error(&actual, &expected) < 1e-8
        );
    }
}
