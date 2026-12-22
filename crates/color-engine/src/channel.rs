use color::Rgba8;
use serde::{Deserialize, Serialize};

use crate::gamut;
use crate::space::{Oklch, wrap_hue};

pub const CHROMA_MAX: f64 = 0.33;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub enum Channel {
    L,
    C,
    H,
}

impl Channel {
    const fn span(self) -> f64 {
        match self {
            Self::L => 1.0,
            Self::C => CHROMA_MAX,
            Self::H => 360.0,
        }
    }
}

pub fn nudge(color: Oklch, channel: Channel, delta: f64) -> Oklch {
    match channel {
        Channel::L => Oklch {
            l: (color.l + delta).clamp(0.0, 1.0),
            ..color
        },
        Channel::C => Oklch {
            c: (color.c + delta).clamp(0.0, CHROMA_MAX),
            ..color
        },
        Channel::H => Oklch {
            h: wrap_hue(color.h + delta),
            ..color
        },
    }
}

pub fn ramp(color: Oklch, channel: Channel, steps: u32) -> Vec<Rgba8> {
    let intervals = f64::from(steps.saturating_sub(1).max(1));
    (0..steps)
        .map(|step| {
            let position = channel.span() * f64::from(step) / intervals;
            gamut::map(match channel {
                Channel::L => Oklch {
                    l: position,
                    ..color
                },
                Channel::C => Oklch {
                    c: position,
                    ..color
                },
                Channel::H => Oklch {
                    h: position,
                    ..color
                },
            })
            .to_rgba8()
        })
        .collect()
}
