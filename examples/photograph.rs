use dft_fft::gray_image::GrayImage;
use dft_fft::io::{load_gray, save_gray};
use std::error::Error;

const WIDTH: usize = 300;
const HEIGHT: usize = 200;

/// The castle (a dome on top of a tower), the sky, and the scratches.
fn photograph(x: usize, y: usize) -> f64 {
    let (dx, dy) = (x as f64 - 150.0, y as f64 - 90.0);
    let in_dome = dx.hypot(dy) < 45.0 && dy < 0.0;
    let in_tower = dx.abs() < 25.0 && (0.0..60.0).contains(&dy);
    let scene = if in_dome || in_tower {
        60.0
    } else {
        150.0 + y as f64 / 4.0
    };
    let scratches = if x.is_multiple_of(4) { 40.0 } else { 0.0 };
    scene + scratches
}

fn main() -> Result<(), Box<dyn Error>> {
    std::fs::create_dir_all("assets")?;
    let image = GrayImage::from_fn(WIDTH, HEIGHT, photograph);
    save_gray(&image, "assets/photograph.png")?;

    let loaded = load_gray("assets/photograph.png")?;
    let padded = loaded.pad_to_power_of_two();
    println!("loaded: {}x{}", loaded.width(), loaded.height());
    println!("padded: {}x{}", padded.width(), padded.height());
    println!("index of (10, 2): {}", loaded.index(10, 2));
    println!("index of (10, 2) once padded: {}", padded.index(10, 2));
    println!(
        "max rounding error <= 0.5: {}",
        loaded.max_abs_diff(&image) <= 0.5
    );
    println!(
        "crop(pad(image)) == image: {}",
        padded.crop(WIDTH, HEIGHT) == loaded
    );
    Ok(())
}
