use color::Rgba8;
use serde::{Serialize, Serializer};

use crate::contrast::ink_on;
use crate::format::Formats;
use crate::gamut;
use crate::space::Oklch;

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub struct Swatch {
    #[serde(flatten)]
    pub color: Oklch,
    #[serde(serialize_with = "as_hex")]
    #[cfg_attr(feature = "tsify", tsify(type = "string"))]
    pub hex: Rgba8,
    #[serde(serialize_with = "as_hex")]
    #[cfg_attr(feature = "tsify", tsify(type = "string"))]
    pub ink: Rgba8,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub struct Resolved {
    #[serde(flatten)]
    pub swatch: Swatch,
    pub in_gamut: bool,
    pub max_chroma: f64,
    pub formats: Formats,
}

impl Swatch {
    pub fn new(color: Oklch) -> Self {
        let color = gamut::map(color);
        let hex = color.to_rgba8();
        Self {
            color,
            hex,
            ink: ink_on(hex),
        }
    }
}

pub fn resolve(color: Oklch) -> Resolved {
    let swatch = Swatch::new(color);
    Resolved {
        swatch,
        in_gamut: gamut::contains(color),
        max_chroma: gamut::max_chroma(color.l, color.h),
        formats: Formats::new(swatch.color, swatch.hex),
    }
}

fn as_hex<S: Serializer>(rgb: &Rgba8, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.collect_str(&format_args!("{rgb:x}"))
}
