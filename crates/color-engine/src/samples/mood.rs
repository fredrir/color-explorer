use super::Medium;
use super::canvas::{AA, AAA, Canvas, Polarity, VIVID_CHROMA, most_distinct, nearest_distance};
use crate::contrast::wcag_ratio;
use crate::space::{Oklch, hue_distance, wrap_hue};
use crate::swatch::Swatch;

const TINTED_CHROMA: f64 = 0.004;
const COLORFUL_CHROMA: f64 = 0.03;
const GROUND_DISTANCE: f64 = 0.04;
const COMPONENT_RATIO: f64 = 3.0;

const WINE: f64 = 20.0;
const RUST: f64 = 45.0;
const CREAM: f64 = 85.0;
const YELLOW: f64 = 95.0;
const LEMON: f64 = 105.0;
const GREEN: f64 = 150.0;
const TEAL: f64 = 190.0;
const BLUE: f64 = 257.0;
const DUSK: f64 = 280.0;
const MAGENTA: f64 = 350.0;

#[derive(Debug, Clone, Copy)]
pub(super) struct Tint {
    pub(super) hue: f64,
    pub(super) chroma: f64,
}

#[derive(Debug, Clone, Copy)]
pub(super) enum Syntax {
    Classic,
    Earthy,
    Electric,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Mood {
    pub(super) name: &'static str,
    pub(super) canvas: Canvas,
    pub(super) text: Tint,
    pub(super) heading: Tint,
    pub(super) accent: Tint,
    pub(super) highlight: Tint,
    pub(super) selection: Tint,
    pub(super) syntax: Syntax,
}

struct Ground {
    name: &'static str,
    canvas: Canvas,
}

const fn tint(hue: f64, chroma: f64) -> Tint {
    Tint { hue, chroma }
}

pub(super) fn on_background(active: Swatch) -> [Mood; 3] {
    let canvas = Canvas::new(active, Polarity::best_on(active));
    let Oklch { c, h, .. } = active.color;
    let whisper = tint(h, (c * 0.3).min(0.04));
    let ink_accent = if is_camouflaged(active, BLUE) {
        tint(h, 0.02)
    } else {
        tint(BLUE, 0.18)
    };
    let (marker, warm_wash) = match canvas.polarity {
        Polarity::DarkText => (tint(YELLOW, 0.08), tint(CREAM, 0.05)),
        Polarity::LightText => (tint(BLUE, 0.07), tint(WINE, 0.05)),
    };
    let ink = Mood {
        name: "Ink",
        canvas,
        text: whisper,
        heading: whisper,
        accent: ink_accent,
        highlight: marker,
        selection: tint(BLUE, 0.055),
        syntax: Syntax::Classic,
    };
    if c < TINTED_CHROMA {
        let warm = Mood {
            name: "Warm",
            text: tint(RUST, 0.02),
            heading: tint(RUST, 0.035),
            accent: tint(RUST, 0.15),
            highlight: warm_wash,
            selection: warm_wash,
            syntax: Syntax::Earthy,
            ..ink
        };
        let cool = Mood {
            name: "Cool",
            text: tint(BLUE, 0.03),
            heading: tint(BLUE, 0.05),
            accent: tint(TEAL, 0.13),
            highlight: tint(TEAL, 0.04),
            selection: tint(TEAL, 0.04),
            syntax: Syntax::Electric,
            ..ink
        };
        return [ink, warm, cool];
    }
    let is_ink_accent_nearby = hue_distance(h, BLUE) < 30.0;
    let tonal_accent = if c < VIVID_CHROMA && !is_ink_accent_nearby {
        h
    } else {
        h - 45.0
    };
    let tonal_highlight = tint(h, (c + 0.03).min(0.12));
    let tonal = Mood {
        name: "Tonal",
        text: tint(h, 0.035),
        heading: tint(h, 0.06),
        accent: tint(flattering_hue(tonal_accent, canvas.polarity), 0.15),
        highlight: tonal_highlight,
        selection: tonal_highlight,
        syntax: Syntax::Earthy,
        ..ink
    };
    let counterpoint = match flattering_hue(h + 180.0, canvas.polarity) {
        warm if canvas.polarity == Polarity::LightText && (40.0..130.0).contains(&warm) => {
            if canvas.headroom() < 6.0 {
                LEMON
            } else {
                warm.min(CREAM)
            }
        }
        hue => hue,
    };
    let counter_wash = tint(clean_wash_hue(counterpoint, canvas), 0.05);
    let accent = Mood {
        name: "Accent",
        heading: tint(counterpoint, 0.1),
        accent: tint(counterpoint, 0.17),
        highlight: counter_wash,
        selection: counter_wash,
        syntax: Syntax::Electric,
        ..ink
    };
    [ink, tonal, accent]
}

pub(super) fn around_text(active: Swatch) -> [Mood; 3] {
    let h = active.color.h;
    let colorful = active.color.c >= COLORFUL_CHROMA;
    let text = tint(h, active.color.c);
    let syntaxes = [Syntax::Classic, Syntax::Earthy, Syntax::Electric];
    let grounds = grounds(active, AAA, AA);
    std::array::from_fn(|index| {
        let Ground { name, canvas } = grounds[index];
        let accents = [
            if is_camouflaged(active, BLUE) {
                MAGENTA
            } else {
                BLUE
            },
            if colorful { h - 70.0 } else { RUST },
            if colorful { h + 180.0 } else { TEAL },
        ];
        let accent = flattering_hue(accents[index], canvas.polarity);
        Mood {
            name,
            canvas,
            text,
            heading: text,
            accent: tint(accent, 0.17),
            highlight: tint(clean_wash_hue(accent, canvas), 0.05),
            selection: tint(clean_wash_hue(accent, canvas), 0.05),
            syntax: syntaxes[index],
        }
    })
}

pub(super) fn around_accent(active: Swatch, medium: Medium) -> [Mood; 3] {
    let Oklch { c, h, .. } = active.color;
    let syntaxes = [Syntax::Classic, Syntax::Earthy, Syntax::Electric];
    let opposite_floor = match medium {
        Medium::Reading => AA,
        Medium::Interface => COMPONENT_RATIO,
    };
    let grounds = grounds(active, AA, opposite_floor);
    std::array::from_fn(|index| {
        let Ground { name, canvas } = grounds[index];
        let ground = canvas.ground.color;
        let wash_hue = clean_wash_hue(h, canvas);
        Mood {
            name,
            canvas,
            text: tint(ground.h, ground.c.clamp(0.006, 0.03)),
            heading: tint(ground.h, ground.c.clamp(0.006, 0.05)),
            accent: tint(h, c),
            highlight: tint(wash_hue, c.min(0.06)),
            selection: tint(wash_hue, c.min(0.05)),
            syntax: syntaxes[index],
        }
    })
}

fn grounds(active: Swatch, ratio: f64, opposite_floor: f64) -> [Ground; 3] {
    let polarity = Polarity::best_for(active);
    let headroom = |polarity: Polarity| wcag_ratio(active.hex, polarity.opposite().extreme_text());
    let is_tight = headroom(polarity) < ratio * 1.1;
    let neutral = |polarity| match polarity {
        Polarity::DarkText if is_tight => ("Paper", Oklch::new(0.997, 0.001, CREAM)),
        Polarity::DarkText => ("Paper", Oklch::new(0.988, 0.003, CREAM)),
        Polarity::LightText if is_tight => ("Night", Oklch::new(0.13, 0.004, DUSK)),
        Polarity::LightText => ("Night", Oklch::new(0.165, 0.004, DUSK)),
    };
    let tint_hue = match polarity {
        _ if active.color.c >= COLORFUL_CHROMA => active.color.h,
        Polarity::DarkText => CREAM,
        Polarity::LightText => BLUE,
    };
    let tint_chroma = active.color.c * 0.35;
    let tinted = match polarity {
        Polarity::DarkText => Oklch::new(0.955, tint_chroma.clamp(0.016, 0.024), tint_hue),
        Polarity::LightText => Oklch::new(0.215, tint_chroma.clamp(0.03, 0.04), tint_hue),
    };
    let alternative = match polarity {
        Polarity::DarkText if hue_distance(tint_hue, CREAM) < 50.0 => {
            ("Mist", Oklch::new(0.935, 0.022, 205.0))
        }
        Polarity::DarkText => ("Sand", Oklch::new(0.935, 0.034, CREAM)),
        Polarity::LightText if hue_distance(tint_hue, DUSK) < 50.0 => {
            ("Ember", Oklch::new(0.235, 0.03, RUST))
        }
        Polarity::LightText => ("Dusk", Oklch::new(0.27, 0.04, DUSK)),
    };
    let beneath = |(name, desired): (&'static str, Oklch), polarity, others: &[Swatch]| {
        let canvases = [1.0, 1.5, 2.0, 3.0].map(|richness| {
            let desired = Oklch::new(desired.l, desired.c * richness, desired.h);
            Canvas::beneath(active, desired, polarity, ratio)
        });
        let canvas = most_distinct(canvases.into_iter(), GROUND_DISTANCE, |canvas| {
            nearest_distance(canvas.ground, others)
        });
        Ground {
            name,
            canvas: canvas.unwrap_or(canvases[0]),
        }
    };
    let first = beneath(neutral(polarity), polarity, &[]);
    let second = beneath(("Tint", tinted), polarity, &[first.canvas.ground]);
    let earlier = [first.canvas.ground, second.canvas.ground];
    let contrast = |ground: &Ground| ground.canvas.contrast(active);
    let opposite = beneath(neutral(polarity.opposite()), polarity.opposite(), &earlier);
    let third = if contrast(&opposite) >= opposite_floor {
        opposite
    } else {
        beneath(alternative, polarity, &earlier)
    };
    if contrast(&third) > contrast(&first) {
        [third, second, first]
    } else {
        [first, second, third]
    }
}

// yellows and oranges turn to mud when darkened, unless the ground already shares their hue
fn clean_wash_hue(hue: f64, canvas: Canvas) -> f64 {
    let ground = canvas.ground.color;
    let is_muddy = |hue: f64| (35.0..140.0).contains(&wrap_hue(hue));
    if canvas.polarity == Polarity::DarkText || ground.l > 0.35 || !is_muddy(hue) {
        hue
    } else if ground.c >= 0.015 && is_muddy(ground.h) {
        ground.h
    } else if hue_distance(ground.h, TEAL) < 50.0 {
        DUSK
    } else {
        TEAL
    }
}

fn is_camouflaged(active: Swatch, hue: f64) -> bool {
    active.color.c >= VIVID_CHROMA && hue_distance(active.color.h, hue) < 50.0
}

fn flattering_hue(hue: f64, polarity: Polarity) -> f64 {
    let hue = wrap_hue(hue);
    match polarity {
        Polarity::DarkText if (70.0..100.0).contains(&hue) => RUST,
        Polarity::DarkText if (100.0..135.0).contains(&hue) => GREEN,
        _ => hue,
    }
}
