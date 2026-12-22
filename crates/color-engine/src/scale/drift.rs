use super::interpolation::ramp_up;
use crate::space::wrap_hue;

const NEUTRAL_LIGHTNESS: f64 = 0.75;

struct Pull {
    anchor: f64,
    reach: f64,
    strength: f64,
}

const IN_SHADE: [Pull; 2] = [
    Pull {
        anchor: 265.0,
        reach: -100.0,
        strength: 0.6,
    },
    Pull {
        anchor: 40.0,
        reach: 100.0,
        strength: 0.85,
    },
];
const IN_TINT: [Pull; 2] = [
    Pull {
        anchor: 225.0,
        reach: 80.0,
        strength: 0.15,
    },
    Pull {
        anchor: 100.0,
        reach: -80.0,
        strength: 0.22,
    },
];

pub(super) fn apply(family_hue: f64, l: f64) -> f64 {
    bend(family_hue, l, |distance, strength| {
        distance - strength * distance * (1.0 - distance)
    })
}

pub(super) fn undo(shown_hue: f64, l: f64) -> f64 {
    bend(shown_hue, l, |distance, strength| {
        let slope = 1.0 - strength;
        2.0 * distance / (slope + (slope * slope + 4.0 * strength * distance).sqrt())
    })
}

fn bend(hue: f64, l: f64, moved: impl Fn(f64, f64) -> f64) -> f64 {
    let (pulls, amount) = if l < NEUTRAL_LIGHTNESS {
        (&IN_SHADE, ramp_up(l, NEUTRAL_LIGHTNESS, 0.25))
    } else {
        (&IN_TINT, ramp_up(l, NEUTRAL_LIGHTNESS, 1.0))
    };
    let pulled = pulls.iter().find_map(|pull| {
        let distance = (hue - pull.anchor) / pull.reach;
        let is_within_reach = distance > 0.0 && distance < 1.0;
        is_within_reach.then(|| pull.anchor + pull.reach * moved(distance, pull.strength * amount))
    });
    wrap_hue(pulled.unwrap_or(hue))
}
