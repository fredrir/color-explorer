use color::{Hsl, OpaqueColor, Rgba8, Srgb};
use serde::Serialize;

use crate::gamut;
use crate::space::{Oklch, round_to};

const HSL_DECIMALS: [i32; 3] = [0, 1, 2];
const OKLCH_DECIMALS: [[i32; 3]; 4] = [[2, 3, 0], [3, 3, 1], [4, 4, 2], [5, 5, 3]];

#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub struct Formats {
    pub hex: String,
    pub rgb: String,
    pub hsl: String,
    pub oklch: String,
}

impl Formats {
    pub(crate) fn new(color: Oklch, rgb: Rgba8) -> Self {
        Self {
            hex: format!("{rgb:x}"),
            rgb: format!("rgb({} {} {})", rgb.r, rgb.g, rgb.b),
            hsl: hsl(rgb),
            oklch: oklch(color, rgb),
        }
    }
}

fn hsl(rgb: Rgba8) -> String {
    let exact = OpaqueColor::<Srgb>::from_rgb8(rgb.r, rgb.g, rgb.b)
        .convert::<Hsl>()
        .components
        .map(f64::from);
    let precisions = HSL_DECIMALS.map(|decimals| [decimals; 3]);
    let [h, s, l] = shortest(precisions, exact, |hsl| {
        let color = OpaqueColor::<Hsl>::new(hsl.map(|component| component as f32));
        color.to_rgba8() == rgb && survives_parsing(Oklch::from_color(color), rgb)
    });
    format!("hsl({} {s}% {l}%)", h % 360.0)
}

fn oklch(color: Oklch, rgb: Rgba8) -> String {
    let [l, c, h] = shortest(OKLCH_DECIMALS, [color.l, color.c, color.h], |[l, c, h]| {
        let color = Oklch::new(l, c, h);
        color.to_rgba8() == rgb && survives_parsing(color, rgb)
    });
    let h = if c == 0.0 { 0.0 } else { h % 360.0 };
    format!("oklch({l} {c} {h})")
}

fn survives_parsing(color: Oklch, rgb: Rgba8) -> bool {
    gamut::map(color).to_rgba8() == rgb
}

fn shortest<const N: usize>(
    precisions: [[i32; 3]; N],
    exact: [f64; 3],
    is_faithful: impl Fn([f64; 3]) -> bool,
) -> [f64; 3] {
    let candidates = precisions.map(|decimals| {
        std::array::from_fn(|index| round_to(exact[index], 10_f64.powi(decimals[index])))
    });
    candidates
        .into_iter()
        .find(|candidate| is_faithful(*candidate))
        .unwrap_or(candidates[N - 1])
}
