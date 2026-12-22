use color::Rgba8;

use super::mood::Tint;
use crate::contrast::{
    NEAR_BLACK, NEAR_WHITE, ink_on, luminance_ratio, wcag_luminance, wcag_ratio,
};
use crate::gamut;
use crate::space::{Oklch, wrap_hue};
use crate::swatch::Swatch;

const SEARCH_STEPS: u32 = 10;
const LADDER_STEPS: u32 = 5;
const BODY_RATIO: f64 = 12.5;
const HEADING_RATIO: f64 = 16.0;
const MUTED_RATIO: f64 = 5.6;
const TINT_ALLOWANCE: f64 = 0.08;
const TIGHT_SHARE: f64 = 0.92;
const WASH_ALLOWANCE: f64 = 0.9;
const WASH_DISTANCE: f64 = 0.055;
const DARK_WASH_DISTANCE: f64 = 0.08;
const LINK_DISTANCE: f64 = 0.1;
const MUTED_DISTANCE: f64 = 0.09;

pub(super) const VIVID_CHROMA: f64 = 0.08;
pub(super) const RELAXED: f64 = 3.0;
pub(super) const AA: f64 = 4.5;
pub(super) const AAA: f64 = 7.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Polarity {
    DarkText,
    LightText,
}

impl Polarity {
    pub(super) const fn text_extreme(self) -> f64 {
        match self {
            Self::DarkText => 0.0,
            Self::LightText => 1.0,
        }
    }

    pub(super) const fn opposite(self) -> Self {
        match self {
            Self::DarkText => Self::LightText,
            Self::LightText => Self::DarkText,
        }
    }

    pub(super) fn best_on(ground: Swatch) -> Self {
        Self::better(|polarity| wcag_ratio(polarity.extreme_text(), ground.hex))
    }

    pub(super) fn best_for(text: Swatch) -> Self {
        Self::better(|polarity| wcag_ratio(text.hex, polarity.opposite().extreme_text()))
    }

    pub(super) fn extreme_text(self) -> Rgba8 {
        Oklch::new(self.text_extreme(), 0.0, 0.0).to_rgba8()
    }

    fn better(score: impl Fn(Self) -> f64) -> Self {
        if score(Self::DarkText) >= score(Self::LightText) {
            Self::DarkText
        } else {
            Self::LightText
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Canvas {
    pub(super) ground: Swatch,
    pub(super) surface: Swatch,
    pub(super) polarity: Polarity,
}

impl Canvas {
    pub(super) fn new(ground: Swatch, polarity: Polarity) -> Self {
        Self {
            ground,
            surface: ground,
            polarity,
        }
    }

    pub(super) fn beneath(text: Swatch, desired: Oklch, polarity: Polarity, ratio: f64) -> Self {
        let extreme = polarity.opposite();
        let headroom = wcag_ratio(text.hex, extreme.extreme_text());
        let target = [ratio, AA]
            .into_iter()
            .find(|level| headroom * TIGHT_SHARE >= *level)
            .unwrap_or(headroom * TIGHT_SHARE);
        let text_luminance = wcag_luminance(text.hex);
        let is_enough = |luminance| luminance_ratio(text_luminance, luminance) >= target;
        let desired_ground = Swatch::new(desired);
        let ground = if is_enough(wcag_luminance(desired_ground.hex)) {
            desired_ground
        } else {
            nearest_passing(desired, extreme.text_extreme(), is_enough)
        };
        Self::new(ground, polarity)
    }

    pub(super) fn with_surface(self, protected: Option<(Swatch, f64)>) -> Self {
        let Oklch { l, c, h } = self.ground.color;
        let (toward_text, away_from_text, faint, prefers_away) = match self.polarity {
            Polarity::DarkText => (l - 0.022, (l + 0.03).min(0.995), l - 0.01, l < 0.975),
            Polarity::LightText => (
                (l + 0.04).max(0.17),
                (l - 0.035).max(0.0),
                (l + 0.02).max(0.12),
                l > 0.35,
            ),
        };
        let order = if prefers_away {
            [away_from_text, toward_text]
        } else {
            [toward_text, away_from_text]
        };
        let at = |l| Swatch::new(Oklch::new(l, c, h));
        let is_safe = |surface: &Swatch| {
            protected.is_none_or(|(text, share)| {
                let on_ground = wcag_ratio(text.hex, self.ground.hex);
                let floor = AA.min(on_ground * share);
                wcag_ratio(text.hex, surface.hex) >= floor
            })
        };
        let surface = order
            .into_iter()
            .map(at)
            .find(|surface| surface.hex != self.ground.hex && is_safe(surface))
            .unwrap_or_else(|| at(faint));
        Self { surface, ..self }
    }

    pub(super) fn contrast(&self, text: Swatch) -> f64 {
        self.contrast_of(text.hex)
    }

    fn contrast_of(&self, text: Rgba8) -> f64 {
        wcag_ratio(text, self.ground.hex).min(wcag_ratio(text, self.surface.hex))
    }

    pub(super) fn headroom(&self) -> f64 {
        self.contrast_of(self.polarity.extreme_text())
    }

    pub(super) fn body(&self, tint: Tint, accent: Option<Swatch>) -> Swatch {
        let ideal = BODY_RATIO.min((self.headroom() * 0.86).max(AAA));
        let weaker = ladder([ideal, AAA.min(ideal)]);
        let stronger = ladder([ideal, self.headroom()]);
        self.apart(
            tint,
            weaker.chain(stronger),
            accent.as_slice(),
            LINK_DISTANCE,
        )
    }

    pub(super) fn heading(&self, tint: Tint, body: Swatch) -> Swatch {
        let body_ratio = self.contrast(body);
        let ratio = (body_ratio * 1.25).min(HEADING_RATIO).max(body_ratio);
        self.text(tint, ratio.min(self.headroom() * 0.98).max(body_ratio))
    }

    pub(super) fn muted(&self, tint: Tint, body: Swatch) -> Swatch {
        let body_ratio = self.contrast(body);
        let ideal = (body_ratio * 0.72).clamp(AA, MUTED_RATIO).min(body_ratio);
        self.apart(tint, ladder([ideal, RELAXED]), &[body], MUTED_DISTANCE)
    }

    pub(super) fn link(&self, tint: Tint, body: Swatch) -> Swatch {
        let ideal = self.accent_ratio();
        let weaker = ladder([ideal, RELAXED.min(ideal)]);
        let stronger = ladder([ideal, self.headroom()]);
        self.apart(tint, weaker.chain(stronger), &[body], LINK_DISTANCE)
    }

    pub(super) fn fill(&self, tint: Tint) -> Swatch {
        self.text(tint, self.accent_ratio())
    }

    fn accent_ratio(&self) -> f64 {
        self.attainable(match self.polarity {
            Polarity::DarkText => 5.8,
            Polarity::LightText => 7.0,
        })
    }

    pub(super) fn attainable(&self, ideal: f64) -> f64 {
        let headroom = self.headroom();
        let guaranteed = [AAA, AA]
            .into_iter()
            .find(|level| *level <= ideal && *level + TINT_ALLOWANCE <= headroom)
            .unwrap_or(headroom * 0.93);
        ideal.min(guaranteed.max(headroom * 0.88))
    }

    pub(super) fn line(&self, ratio: f64) -> Swatch {
        self.text(self.own_tint(), ratio)
    }

    const fn own_tint(&self) -> Tint {
        let Oklch { c, h, .. } = self.ground.color;
        Tint { hue: h, chroma: c }
    }

    fn apart(
        &self,
        tint: Tint,
        ratios: impl Iterator<Item = f64>,
        others: &[Swatch],
        distance: f64,
    ) -> Swatch {
        let texts = ratios.map(|ratio| self.text(tint, ratio));
        most_distinct(texts, distance, |text| nearest_distance(*text, others))
            .unwrap_or_else(|| self.text(tint, self.headroom()))
    }

    pub(super) fn text(&self, tint: Tint, ratio: f64) -> Swatch {
        let start = Oklch::new(self.ground.color.l, tint.chroma, wrap_hue(tint.hue));
        let grounds = [self.ground, self.surface].map(|swatch| wcag_luminance(swatch.hex));
        nearest_passing(start, self.polarity.text_extreme(), |luminance| {
            grounds
                .iter()
                .all(|ground| luminance_ratio(luminance, *ground) >= ratio)
        })
    }

    pub(super) const fn marker(&self) -> Tint {
        match self.polarity {
            Polarity::DarkText => Tint {
                hue: 95.0,
                chroma: 0.07,
            },
            Polarity::LightText => self.glow(),
        }
    }

    pub(super) const fn glow(&self) -> Tint {
        match self.polarity {
            Polarity::DarkText => Tint {
                hue: 200.0,
                chroma: 0.05,
            },
            Polarity::LightText => Tint {
                hue: 265.0,
                chroma: 0.09,
            },
        }
    }

    pub(super) fn wash(&self, tints: [Tint; 3], step: f64, texts: &[Swatch]) -> Swatch {
        let ground = self.ground;
        let l = ground.color.l;
        let toward_text = match self.polarity {
            Polarity::DarkText => l - step,
            Polarity::LightText => l.max(0.17) + step,
        };
        let away_from_text = match self.polarity {
            Polarity::DarkText => (l + step).min(0.96),
            Polarity::LightText => (l - step).max(0.0),
        };
        let prefers_away = match self.polarity {
            Polarity::DarkText => l < 0.93,
            Polarity::LightText => l > 0.3,
        };
        let targets = if prefers_away {
            [away_from_text, toward_text]
        } else {
            [toward_text, away_from_text]
        };
        let [preferred, ..] = tints;
        let tint = if ground.color.c >= VIVID_CHROMA {
            self.own_tint()
        } else {
            preferred
        };
        let floors = texts
            .iter()
            .map(|text| {
                let on_ground = wcag_ratio(text.hex, ground.hex);
                (wcag_luminance(text.hex), AA.min(on_ground * WASH_ALLOWANCE))
            })
            .collect::<Vec<_>>();
        let keeps_text_readable = |wash: &Swatch| {
            let luminance = wcag_luminance(wash.hex);
            floors
                .iter()
                .all(|(text, floor)| luminance_ratio(*text, luminance) >= *floor)
        };
        let richer = Tint {
            chroma: tint.chroma * 1.6,
            ..tint
        };
        let tints = [tint, richer, tints[1], tints[2]];
        let candidates = targets.into_iter().flat_map(|target| {
            tints.into_iter().flat_map(move |tint| {
                ladder([1.0, 0.0]).map(move |scale| {
                    let l = l + (target - l) * scale;
                    Swatch::new(Oklch::new(l, tint.chroma, wrap_hue(tint.hue)))
                })
            })
        });
        let required = if l < 0.35 {
            DARK_WASH_DISTANCE
        } else {
            WASH_DISTANCE
        };
        most_distinct(candidates.filter(keeps_text_readable), required, |wash| {
            wash.color.distance(ground.color)
        })
        .unwrap_or(ground)
    }
}

pub(super) fn ladder([from, to]: [f64; 2]) -> impl Iterator<Item = f64> + Clone {
    (0..=LADDER_STEPS)
        .map(move |rung| from + (to - from) * f64::from(rung) / f64::from(LADDER_STEPS))
}

pub(super) fn most_distinct<T>(
    candidates: impl Iterator<Item = T>,
    required: f64,
    distance: impl Fn(&T) -> f64,
) -> Option<T> {
    let mut best: Option<(f64, T)> = None;
    for candidate in candidates {
        let reached = distance(&candidate);
        if reached >= required {
            return Some(candidate);
        }
        if best
            .as_ref()
            .is_none_or(|(farthest, _)| reached > *farthest)
        {
            best = Some((reached, candidate));
        }
    }
    best.map(|(_, candidate)| candidate)
}

pub(super) fn nearest_distance(swatch: Swatch, others: &[Swatch]) -> f64 {
    others
        .iter()
        .map(|other| swatch.color.distance(other.color))
        .fold(f64::INFINITY, f64::min)
}

fn nearest_passing(start: Oklch, extreme: f64, is_enough: impl Fn(f64) -> bool) -> Swatch {
    let mut failing = start.l;
    let mut passing = extreme;
    for _ in 0..SEARCH_STEPS {
        let l = f64::midpoint(failing, passing);
        let candidate = gamut::map(Oklch { l, ..start }).to_rgba8();
        if is_enough(wcag_luminance(candidate)) {
            passing = l;
        } else {
            failing = l;
        }
    }
    Swatch::new(Oklch {
        l: passing,
        ..start
    })
}

pub(super) fn on_fill(fill: Swatch) -> Swatch {
    let preferred = ink_on(fill.hex);
    let alternative = if preferred == NEAR_BLACK {
        NEAR_WHITE
    } else {
        NEAR_BLACK
    };
    let candidates = [
        preferred,
        alternative,
        Polarity::DarkText.extreme_text(),
        Polarity::LightText.extreme_text(),
    ];
    let legible = candidates
        .into_iter()
        .find(|text| wcag_ratio(*text, fill.hex) >= AA)
        .unwrap_or(preferred);
    Swatch::new(Oklch::from_rgba8(legible))
}
