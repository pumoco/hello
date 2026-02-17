use rand::Rng;
use rand::distributions::{Uniform, Distribution};
use std::f64::consts::PI;

fn get_normal_boxmullar() -> (f64, f64) {
    let mut rng = rand::thread_rng();

    let uniform = Uniform::new(0.0, 1.0);

    let r: f64 = uniform.sample(&mut rng);
    let p: f64 = uniform.sample(&mut rng);

    let tmp: f64 = (-2.0 * r.ln()).sqrt();

    (
        tmp * (p * 2.0 * PI).cos(),
        tmp * (p * 2.0 * PI).sin(),
    )
}

fn main() {
    let (x, y) = get_normal_boxmullar();
    println!("{}, {}", x, y);
}
