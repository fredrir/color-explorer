use serde::Serialize;

use crate::gamut;
use crate::space::Oklch;
use crate::swatch::Swatch;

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

pub fn harmonies(color: Oklch) -> Vec<Harmony> {
    let base = gamut::map(color);
    HarmonyKind::ALL
        .into_iter()
        .map(|kind| Harmony {
            kind,
            swatches: kind
                .rotations()
                .iter()
                .map(|degrees| Swatch::new(base.rotated(*degrees)))
                .collect(),
        })
        .collect()
}
