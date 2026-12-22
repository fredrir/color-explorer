mod drift;
mod family;
mod interpolation;

use serde::Serialize;

use crate::gamut;
use crate::space::Oklch;
use crate::swatch::Swatch;
use family::Family;

const STEPS: usize = 11;
const LABELS: [u16; STEPS] = [50, 100, 200, 300, 400, 500, 600, 700, 800, 900, 950];

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub struct ScaleStep {
    #[serde(flatten)]
    pub swatch: Swatch,
    pub step: u16,
    pub base: bool,
}

pub fn scale(color: Oklch) -> [ScaleStep; STEPS] {
    let base = gamut::map(color);
    let (family, base_index) = Family::containing(base);
    std::array::from_fn(|index| {
        let is_base = index == base_index;
        ScaleStep {
            swatch: Swatch::new(if is_base { base } else { family.step(index) }),
            step: LABELS[index],
            base: is_base,
        }
    })
}
