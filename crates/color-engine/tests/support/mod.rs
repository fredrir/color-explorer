#![allow(dead_code)]

use color::{OpaqueColor, Rgba8, Srgb};
use color_engine::{Oklch, from_srgb};

pub fn rgb(hex: &str) -> Rgba8 {
    hex.parse::<OpaqueColor<Srgb>>().unwrap().to_rgba8()
}

pub fn oklch(rgb: Rgba8) -> Oklch {
    let [r, g, b] = [rgb.r, rgb.g, rgb.b].map(|channel| f64::from(channel) / 255.0);
    from_srgb(r, g, b)
}

pub fn srgb_grid(stride: usize) -> impl Iterator<Item = Rgba8> {
    let channel = move || (0..=255_u8).step_by(stride);
    channel().flat_map(move |r| {
        channel().flat_map(move |g| channel().map(move |b| Rgba8 { r, g, b, a: 255 }))
    })
}

pub fn oklch_grid() -> impl Iterator<Item = Oklch> {
    let lightness = (0..=20).map(|step| f64::from(step) / 20.0);
    lightness.flat_map(|l| {
        [0.0, 0.01, 0.05, 0.12, 0.2, 0.33]
            .into_iter()
            .flat_map(move |c| {
                (0..12).map(move |step| Oklch {
                    l,
                    c,
                    h: f64::from(step) * 30.0,
                })
            })
    })
}

pub fn hue_gap(a: f64, b: f64) -> f64 {
    let turn = (a - b).rem_euclid(360.0);
    turn.min(360.0 - turn)
}

pub fn color_distance(a: Oklch, b: Oklch) -> f64 {
    let lab = |color: Oklch| {
        let (sin, cos) = color.h.to_radians().sin_cos();
        [color.l, color.c * cos, color.c * sin]
    };
    let [a, b] = [lab(a), lab(b)];
    (0..3)
        .map(|axis| (a[axis] - b[axis]).powi(2))
        .sum::<f64>()
        .sqrt()
}

pub fn assert_close(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{actual} is not within {tolerance} of {expected}"
    );
}
