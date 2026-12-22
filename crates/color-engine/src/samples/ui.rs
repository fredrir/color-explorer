use serde::Serialize;

use super::Role;
use super::canvas::on_fill;
use super::mood::Mood;
use crate::swatch::Swatch;

const BORDER_RATIO: f64 = 1.28;
const TEXT_SHARE: f64 = 0.96;
const FILL_SHARE: f64 = 0.9;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub struct UiTheme {
    pub name: &'static str,
    pub background: Swatch,
    pub surface: Swatch,
    pub border: Swatch,
    pub text: Swatch,
    pub muted: Swatch,
    pub primary: Swatch,
    pub on_primary: Swatch,
}

pub(super) fn compose(mood: &Mood, role: Role, active: Swatch) -> UiTheme {
    let protected = match role {
        Role::Background => None,
        Role::Text => Some((active, TEXT_SHARE)),
        Role::Accent => Some((active, FILL_SHARE)),
    };
    let canvas = mood.canvas.with_surface(protected);
    let text = match role {
        Role::Text => active,
        _ => canvas.body(mood.text, None),
    };
    let primary = match role {
        Role::Accent => active,
        _ => canvas.fill(mood.accent),
    };
    UiTheme {
        name: mood.name,
        background: canvas.ground,
        surface: canvas.surface,
        border: canvas.line(BORDER_RATIO),
        text,
        muted: canvas.muted(mood.text, text),
        primary,
        on_primary: on_fill(primary),
    }
}
