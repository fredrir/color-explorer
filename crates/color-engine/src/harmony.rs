use serde::Serialize;

use crate::gamut;
use crate::space::Oklch;
use crate::swatch::Swatch;

const VARIED_LIGHTNESS: (f64, f64) = (0.35, 0.92);
const VARIED_SATURATION: (f64, f64) = (0.3, 1.0);
// multiples of these spread evenly, so neighbors and successive variations stay distinct
const SPREAD: [f64; 2] = [0.754_877_666_246_692_7, 0.569_840_290_998_053_2];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub enum HarmonyKind {
    Complementary,
    Analogous,
    Triadic,
    SplitComplementary,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub struct Harmony {
    pub kind: HarmonyKind,
    pub swatches: Vec<Swatch>,
}

impl HarmonyKind {
    pub const ALL: [Self; 4] = [
        Self::Complementary,
        Self::Analogous,
        Self::Triadic,
        Self::SplitComplementary,
    ];

    pub const fn rotations(self) -> &'static [f64] {
        match self {
            Self::Complementary => &[0.0, 180.0],
            Self::Analogous => &[-30.0, 0.0, 30.0],
            Self::Triadic => &[0.0, 120.0, 240.0],
            Self::SplitComplementary => &[0.0, 150.0, 210.0],
        }
    }
}

pub fn harmonies(color: Oklch, variation: Option<u32>) -> Vec<Harmony> {
    let base = gamut::map(color);
    let companions: usize = HarmonyKind::ALL
        .iter()
        .map(|kind| kind.rotations().len() - 1)
        .sum();
    let mut spots = variation
        .map(|variation| f64::from(variation) * companions as f64)
        .into_iter()
        .flat_map(|first| (0..companions).map(move |offset| first + offset as f64));
    let mut companion = |degrees: f64| {
        let rotated = base.rotated(degrees);
        spots.next().map_or(rotated, |spot| varied(rotated, spot))
    };
    HarmonyKind::ALL
        .into_iter()
        .map(|kind| Harmony {
            kind,
            swatches: kind
                .rotations()
                .iter()
                .map(|&degrees| {
                    Swatch::new(if degrees == 0.0 {
                        base
                    } else {
                        companion(degrees)
                    })
                })
                .collect(),
        })
        .collect()
}

fn varied(color: Oklch, spot: f64) -> Oklch {
    let [lightness, saturation] = SPREAD.map(|step| (spot * step).fract());
    let l = within(VARIED_LIGHTNESS, lightness);
    let c = within(VARIED_SATURATION, saturation) * gamut::max_chroma(l, color.h);
    Oklch::new(l, c, color.h)
}

fn within((low, high): (f64, f64), position: f64) -> f64 {
    low + (high - low) * position
}
