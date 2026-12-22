use color_engine::Role;

use super::{
    AA, AAA, QUANTIZATION, assert_muted, best_possible_ratio, describe, for_each_sample, ratio,
};
use crate::support::hue_gap;

const COMPONENT_RATIO: f64 = 3.0;

#[test]
fn active_color_fills_its_slot() {
    for_each_sample(|active, samples| {
        for theme in &samples.ui {
            let slot = match samples.role {
                Role::Background => theme.background,
                Role::Text => theme.text,
                Role::Accent => theme.primary,
            };
            assert_eq!(slot.hex, active.hex);
        }
    });
}

#[test]
fn text_is_legible_on_background_and_surface() {
    for_each_sample(|active, samples| {
        for theme in &samples.ui {
            let has_room = match samples.role {
                Role::Text => best_possible_ratio(active) >= AAA + 1.0,
                _ => best_possible_ratio(theme.background) >= AAA,
            };
            let floor = if has_room { AA } else { 4.2 };
            for ground in [theme.background, theme.surface] {
                let context = describe(theme.text, ground, theme.name, samples.role);
                assert!(
                    ratio(theme.text, ground) >= floor - QUANTIZATION,
                    "{context}"
                );
            }
        }
    });
}

#[test]
fn muted_text_sits_visibly_between_text_and_ground() {
    for_each_sample(|_, samples| {
        for theme in &samples.ui {
            for ground in [theme.background, theme.surface] {
                let context = describe(theme.muted, ground, theme.name, samples.role);
                assert_muted(theme.muted, theme.text, ground, &context);
            }
        }
    });
}

#[test]
fn primary_stands_out_and_carries_its_label() {
    for_each_sample(|_, samples| {
        for (index, theme) in samples.ui.iter().enumerate() {
            let context = describe(theme.primary, theme.background, theme.name, samples.role);
            let floor = match samples.role {
                Role::Accent if index == 2 => COMPONENT_RATIO,
                Role::Accent => 4.2,
                _ => AA,
            };
            assert!(ratio(theme.on_primary, theme.primary) >= AA, "{context}");
            assert!(
                ratio(theme.primary, theme.background) >= floor - QUANTIZATION,
                "{context}"
            );
        }
    });
}

#[test]
fn surface_and_border_are_gentle_steps_in_the_hue_of_the_ground() {
    for_each_sample(|_, samples| {
        for theme in &samples.ui {
            let surface = ratio(theme.surface, theme.background);
            assert!(surface > 1.0 && surface < 1.3, "{surface}");
            for ground in [theme.background, theme.surface] {
                let border = ratio(theme.border, ground);
                assert!((1.2..=1.8).contains(&border), "{border}");
            }
            let (border, ground) = (theme.border.color, theme.background.color);
            assert!(border.c < 1e-6 || hue_gap(border.h, ground.h) < 0.01);
        }
    });
}
