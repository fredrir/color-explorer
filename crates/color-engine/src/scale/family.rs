use super::interpolation::{blend, interpolate, mix, ramp_up};
use super::{STEPS, drift};
use crate::gamut;
use crate::space::{Oklch, round_to, wrap_hue};

// absorbs float noise so a family inferred from its own step is bit-identical
const PRECISION: f64 = 1e8;
const TOP_VIVIDNESS: f64 = 1.5;

const POSITION_KEYS: usize = STEPS + 4;
type LightnessCurve = [f64; POSITION_KEYS];

// steps sit at whole positions, the steep ends cover near-white and near-black without erasing hue
const POSITIONS: LightnessCurve = [
    -0.5,
    -0.498,
    0.0,
    1.0,
    2.0,
    3.0,
    4.0,
    5.0,
    6.0,
    7.0,
    8.0,
    9.0,
    10.0,
    10.498,
    10.499_999_99,
];
const NEUTRAL: LightnessCurve = [
    0.9995, 0.994, 0.985, 0.965, 0.92, 0.855, 0.74, 0.605, 0.495, 0.4, 0.31, 0.235, 0.165, 0.12,
    0.03,
];
const SATURATED: LightnessCurve = [
    0.9995, 0.988, 0.977, 0.95, 0.9, 0.83, 0.735, 0.64, 0.55, 0.475, 0.4, 0.335, 0.25, 0.19, 0.03,
];
const LUMINOUS: LightnessCurve = [
    0.9995, 0.993, 0.987, 0.972, 0.945, 0.905, 0.855, 0.785, 0.675, 0.555, 0.47, 0.4, 0.285, 0.21,
    0.03,
];

const ENVELOPE_KEYS: usize = 13;
type Envelope = [f64; ENVELOPE_KEYS];

const ENVELOPE_LIGHTNESS: Envelope = [
    0.0, 0.25, 0.335, 0.4, 0.475, 0.555, 0.64, 0.735, 0.83, 0.905, 0.95, 0.972, 0.987,
];
const DEEP_HUES: Envelope = [
    0.22, 0.24, 0.51, 0.77, 0.95, 0.95, 0.95, 0.74, 0.46, 0.25, 0.14, 0.085, 0.05,
];
const LUMINOUS_HUES: Envelope = [
    0.33, 0.36, 0.42, 0.5, 0.63, 0.75, 0.86, 0.95, 0.87, 0.5, 0.26, 0.15, 0.08,
];
const WARM_HUES: Envelope = [
    0.33, 0.36, 0.42, 0.5, 0.63, 0.75, 0.86, 0.95, 0.97, 0.8, 0.56, 0.4, 0.25,
];

pub(super) struct Family {
    hue: f64,
    vividness: f64,
    phase: f64,
    chroma: ChromaCurve,
    lightness: LightnessCurve,
}

impl Family {
    pub(super) fn containing(base: Oklch) -> (Self, usize) {
        let hue = wrap_hue(round_to(drift::undo(base.h, base.l), PRECISION));
        let chroma = ChromaCurve::new(hue);
        let vividness = round_to(chroma.vividness_of(base), PRECISION);
        let lightness = chroma.lightness_curve(vividness);
        let position = round_to(interpolate(&lightness, &POSITIONS, base.l), PRECISION);
        let index = (position + 0.5).floor();
        let family = Self {
            hue,
            vividness,
            phase: position - index,
            chroma,
            lightness,
        };
        (family, index as usize)
    }

    pub(super) fn step(&self, index: usize) -> Oklch {
        let position = index as f64 + self.phase;
        let l = interpolate(&POSITIONS, &self.lightness, position);
        let h = drift::apply(self.hue, l);
        Oklch::new(l, self.chroma.at(l, h, self.vividness), h)
    }
}

struct ChromaCurve {
    peak: f64,
    luminous: f64,
    envelope: Envelope,
}

impl ChromaCurve {
    fn new(hue: f64) -> Self {
        let cusp = gamut::cusp(hue);
        let luminous = ramp_up(cusp.l, 0.65, 0.95);
        let warm = ramp_up((hue - 80.0).abs(), 40.0, 10.0);
        let light_hues = blend(&LUMINOUS_HUES, &WARM_HUES, warm);
        Self {
            peak: cusp.c,
            luminous,
            envelope: blend(&DEEP_HUES, &light_hues, luminous),
        }
    }

    fn at(&self, l: f64, h: f64, vividness: f64) -> f64 {
        let limit = gamut::max_chroma(l, h);
        if limit <= 0.0 {
            return 0.0;
        }
        let demand = self.demand(l, limit);
        let bend = shade_bend(l);
        let strongest = saturate(demand * TOP_VIVIDNESS.powf(bend));
        limit * saturate(demand * vividness.powf(bend)) / strongest
    }

    fn vividness_of(&self, color: Oklch) -> f64 {
        let limit = gamut::max_chroma(color.l, color.h);
        if limit <= 0.0 || color.c <= 0.0 {
            return 0.0;
        }
        let demand = self.demand(color.l, limit);
        let bend = shade_bend(color.l);
        let strongest = saturate(demand * TOP_VIVIDNESS.powf(bend));
        let share = (color.c / limit).min(1.0);
        (desaturate(share * strongest) / demand).powf(bend.recip())
    }

    fn demand(&self, l: f64, limit: f64) -> f64 {
        interpolate(&ENVELOPE_LIGHTNESS, &self.envelope, l) * self.peak / limit
    }

    fn lightness_curve(&self, vividness: f64) -> LightnessCurve {
        let chroma = vividness * self.peak;
        let colorful = blend(
            &SATURATED,
            &LUMINOUS,
            self.luminous * ramp_up(chroma, 0.0, 0.12),
        );
        blend(&NEUTRAL, &colorful, ramp_up(chroma, 0.01, 0.09))
    }
}

// muted colors keep relatively more chroma in the shades than vivid ones
fn shade_bend(l: f64) -> f64 {
    mix(0.65, 1.0, ramp_up(l, 0.2, 0.5))
}

fn saturate(demand: f64) -> f64 {
    demand / (1.0 + demand.powi(4)).sqrt().sqrt()
}

fn desaturate(share: f64) -> f64 {
    share / (1.0 - share.powi(4)).sqrt().sqrt()
}
