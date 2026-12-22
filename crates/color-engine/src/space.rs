use color::{ColorSpace, LinearSrgb, OpaqueColor, Rgba8, Srgb};
use serde::{Deserialize, Serialize};

const ACHROMATIC_CHROMA: f64 = 1e-4;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub struct Oklch {
    pub l: f64,
    pub c: f64,
    pub h: f64,
}

impl Oklch {
    pub const fn new(l: f64, c: f64, h: f64) -> Self {
        Self { l, c, h }
    }

    pub(crate) fn from_color<Space: ColorSpace>(color: OpaqueColor<Space>) -> Self {
        let [l, c, h] = color.convert::<color::Oklch>().components.map(f64::from);
        if c < ACHROMATIC_CHROMA {
            Self::new(round_to(l, 1e6), 0.0, 0.0)
        } else {
            Self::new(
                round_to(l, 1e6),
                round_to(c, 1e6),
                wrap_hue(round_to(h, 1e4)),
            )
        }
    }

    pub(crate) fn from_rgba8(rgb: Rgba8) -> Self {
        Self::from_color(OpaqueColor::<Srgb>::from_rgb8(rgb.r, rgb.g, rgb.b))
    }

    pub(crate) fn to_rgba8(self) -> Rgba8 {
        let components = [self.l as f32, self.c as f32, self.h as f32];
        OpaqueColor::<color::Oklch>::new(components).to_rgba8()
    }

    pub(crate) fn distance(self, other: Self) -> f64 {
        let hue_gap = (self.h - other.h).to_radians().cos();
        let chroma_gap = self.c.powi(2) + other.c.powi(2) - 2.0 * self.c * other.c * hue_gap;
        (self.l - other.l).hypot(chroma_gap.max(0.0).sqrt())
    }

    pub(crate) fn rotated(self, degrees: f64) -> Self {
        Self::new(self.l, self.c, wrap_hue(self.h + degrees))
    }
}

pub fn from_srgb(r: f64, g: f64, b: f64) -> Oklch {
    Oklch::from_color(OpaqueColor::<Srgb>::new([r as f32, g as f32, b as f32]))
}

pub(crate) fn wrap_hue(degrees: f64) -> f64 {
    let wrapped = degrees.rem_euclid(360.0);
    if wrapped < 360.0 { wrapped } else { 0.0 }
}

pub(crate) fn hue_distance(a: f64, b: f64) -> f64 {
    let turn = wrap_hue(a - b);
    turn.min(360.0 - turn)
}

pub(crate) fn round_to(value: f64, scale: f64) -> f64 {
    (value * scale).round() / scale
}

pub(crate) fn linear_srgb(l: f64, a: f64, b: f64) -> [f32; 3] {
    OpaqueColor::<color::Oklab>::new([l as f32, a as f32, b as f32])
        .convert::<LinearSrgb>()
        .components
}
