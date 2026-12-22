mod canvas;
mod code;
mod mood;
mod ui;
mod writing;

use serde::{Deserialize, Serialize};

use crate::gamut;
use crate::space::Oklch;
use crate::swatch::Swatch;
use mood::Mood;

pub use code::CodeTheme;
pub use ui::UiTheme;
pub use writing::WritingTheme;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub enum Role {
    Background,
    Text,
    Accent,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub struct Samples {
    pub role: Role,
    pub writing: Vec<WritingTheme>,
    pub ui: Vec<UiTheme>,
    pub code: Vec<CodeTheme>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Medium {
    Reading,
    Interface,
}

impl Role {
    pub fn infer(color: Oklch) -> Self {
        let Oklch { l, c, .. } = gamut::map(color);
        let is_pale = l >= 0.85 && c < 0.13;
        let is_deep = l <= 0.3;
        if is_pale || is_deep {
            Self::Background
        } else if c < 0.05 {
            Self::Text
        } else {
            Self::Accent
        }
    }

    fn moods(self, active: Swatch, medium: Medium) -> [Mood; 3] {
        match self {
            Self::Background => mood::on_background(active),
            Self::Text => mood::around_text(active),
            Self::Accent => mood::around_accent(active, medium),
        }
    }
}

pub fn samples(color: Oklch, role: Option<Role>) -> Samples {
    let role = role.unwrap_or_else(|| Role::infer(color));
    let active = Swatch::new(color);
    let reading = role.moods(active, Medium::Reading);
    let interface = role.moods(active, Medium::Interface);
    Samples {
        role,
        writing: reading
            .iter()
            .map(|mood| writing::compose(mood, role, active))
            .collect(),
        ui: interface
            .iter()
            .map(|mood| ui::compose(mood, role, active))
            .collect(),
        code: reading
            .iter()
            .map(|mood| code::compose(mood, role, active))
            .collect(),
    }
}
