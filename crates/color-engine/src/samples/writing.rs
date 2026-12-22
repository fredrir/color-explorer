use serde::Serialize;

use super::Role;
use super::mood::Mood;
use crate::swatch::Swatch;

const RULE_RATIO: f64 = 1.35;
const HIGHLIGHT_STEP: f64 = 0.07;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub struct WritingTheme {
    pub name: &'static str,
    pub background: Swatch,
    pub heading: Swatch,
    pub body: Swatch,
    pub muted: Swatch,
    pub link: Swatch,
    pub rule: Swatch,
    pub highlight: Swatch,
}

pub(super) fn compose(mood: &Mood, role: Role, active: Swatch) -> WritingTheme {
    let Mood {
        canvas,
        text,
        heading,
        accent,
        highlight,
        ..
    } = *mood;
    let body = match role {
        Role::Text => active,
        Role::Accent => canvas.body(text, Some(active)),
        Role::Background => canvas.body(text, None),
    };
    let link = match role {
        Role::Accent => active,
        _ => canvas.link(accent, body),
    };
    WritingTheme {
        name: mood.name,
        background: canvas.ground,
        heading: canvas.heading(heading, body),
        body,
        muted: canvas.muted(text, body),
        link,
        rule: canvas.line(RULE_RATIO),
        highlight: canvas.wash(
            [highlight, canvas.marker(), canvas.glow()],
            HIGHLIGHT_STEP,
            &[body, link],
        ),
    }
}
