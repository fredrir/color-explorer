use serde::Serialize;

use super::Role;
use super::canvas::{AA, AAA, Polarity, RELAXED, ladder, most_distinct, nearest_distance};
use super::mood::{Mood, Syntax, Tint};
use crate::space::hue_distance;
use crate::swatch::Swatch;

const LINE_NUMBER_RATIO: f64 = 2.4;
const SELECTION_STEP: f64 = 0.08;
const COLORFUL_CHROMA: f64 = 0.04;
const TOKEN_DISTANCE: f64 = 0.08;
const MID_TONE_TOKEN_DISTANCE: f64 = 0.1;
const FOREGROUND_HUE_GAP: f64 = 38.0;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub struct CodeTheme {
    pub name: &'static str,
    pub background: Swatch,
    pub foreground: Swatch,
    pub comment: Swatch,
    pub keyword: Swatch,
    pub string: Swatch,
    pub function: Swatch,
    pub number: Swatch,
    #[serde(rename = "type")]
    pub type_name: Swatch,
    pub selection: Swatch,
    pub line_number: Swatch,
}

type Tokens<T> = [T; 5];

#[derive(Clone, Copy)]
struct Spread {
    richness: f64,
    emphasis: f64,
}

const SPREADS: [Spread; 3] = [
    Spread {
        richness: 1.0,
        emphasis: 1.0,
    },
    Spread {
        richness: 1.5,
        emphasis: 1.0,
    },
    Spread {
        richness: 1.5,
        emphasis: 1.35,
    },
];

impl Syntax {
    const fn hues(self, polarity: Polarity) -> Tokens<f64> {
        match (self, polarity) {
            (Self::Classic, _) => [300.0, 150.0, 257.0, 50.0, 200.0],
            (Self::Earthy, Polarity::DarkText) => [130.0, 190.0, 245.0, 345.0, 65.0],
            (Self::Earthy, Polarity::LightText) => [25.0, 125.0, 80.0, 320.0, 190.0],
            (Self::Electric, Polarity::DarkText) => [15.0, 255.0, 305.0, 200.0, 55.0],
            (Self::Electric, Polarity::LightText) => [345.0, 100.0, 155.0, 295.0, 220.0],
        }
    }

    const fn chroma(self) -> f64 {
        match self {
            Self::Classic => 0.14,
            Self::Earthy => 0.11,
            Self::Electric => 0.18,
        }
    }
}

pub(super) fn compose(mood: &Mood, role: Role, active: Swatch) -> CodeTheme {
    let canvas = mood.canvas;
    let foreground = match role {
        Role::Text => active,
        Role::Accent => canvas.body(mood.text, Some(active)),
        Role::Background => canvas.body(mood.text, None),
    };
    let comment = canvas.muted(mood.text, foreground);
    let tokens = tokens(mood, role, active, foreground);
    let [keyword, string, function, number, type_name] = tokens;
    let selectable = [&tokens[..], &[foreground, comment]].concat();
    CodeTheme {
        name: mood.name,
        background: canvas.ground,
        foreground,
        comment,
        keyword,
        string,
        function,
        number,
        type_name,
        selection: canvas.wash(
            [mood.selection, canvas.glow(), canvas.marker()],
            SELECTION_STEP,
            &selectable,
        ),
        line_number: canvas.line(LINE_NUMBER_RATIO),
    }
}

fn tokens(mood: &Mood, role: Role, active: Swatch, foreground: Swatch) -> Tokens<Swatch> {
    let canvas = &mood.canvas;
    let hues = mood.syntax.hues(canvas.polarity);
    let is_colorful = active.color.c >= COLORFUL_CHROMA;
    let rotation = match role {
        Role::Accent if is_colorful => active.color.h - hues[0],
        Role::Text if is_colorful => rotation_away_from(active.color.h, &hues),
        _ => 0.0,
    };
    let ideal = canvas.attainable(match (role, canvas.polarity) {
        (Role::Accent, _) => canvas.contrast(active).clamp(AA, 8.0),
        (_, Polarity::DarkText) => 5.8,
        (_, Polarity::LightText) => 7.5,
    });
    let base_chroma = mood.syntax.chroma();
    let at = |(spread, ratio): (Spread, f64)| {
        let mut tokens = hues.map(|hue| {
            let is_every_other = hues.iter().filter(|other| **other < hue).count() % 2 == 1;
            let emphasis = if is_every_other { spread.emphasis } else { 1.0 };
            let tint = Tint {
                hue: hue + rotation,
                chroma: base_chroma * spread.richness,
            };
            canvas.text(tint, ratio * emphasis)
        });
        if role == Role::Accent {
            tokens[0] = active;
        }
        tokens
    };
    let candidates = SPREADS.into_iter().flat_map(|spread| {
        ladder([ideal, RELAXED])
            .map(move |ratio| (spread, ratio))
            .map(at)
    });
    let required = if canvas.headroom() < AAA {
        MID_TONE_TOKEN_DISTANCE
    } else {
        TOKEN_DISTANCE
    };
    most_distinct(candidates, required, |tokens| {
        closest_pair(tokens, foreground)
    })
    .unwrap_or_else(|| at((SPREADS[0], ideal)))
}

fn closest_pair(tokens: &Tokens<Swatch>, foreground: Swatch) -> f64 {
    tokens
        .iter()
        .enumerate()
        .map(|(index, token)| {
            let between_tokens = nearest_distance(*token, &tokens[index + 1..]);
            between_tokens.min(nearest_distance(*token, &[foreground]))
        })
        .fold(f64::INFINITY, f64::min)
}

fn rotation_away_from(hue: f64, hues: &Tokens<f64>) -> f64 {
    let nearest = |rotation: &f64| {
        hues.iter()
            .map(|token| hue_distance(token + rotation, hue))
            .fold(f64::INFINITY, f64::min)
    };
    let rotations = (0..=12).flat_map(|step| {
        let degrees = f64::from(step) * 5.0;
        [degrees, -degrees]
    });
    most_distinct(rotations, FOREGROUND_HUE_GAP, nearest).unwrap_or(0.0)
}
