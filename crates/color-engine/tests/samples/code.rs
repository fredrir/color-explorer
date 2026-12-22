use color_engine::{CodeTheme, Role, Swatch};

use super::{
    QUANTIZATION, RELAXED, assert_clean_on_dark, assert_muted, assert_wash, best_possible_ratio,
    describe, distance, for_each_sample, ratio,
};
use crate::support::hue_gap;

const TOKEN_DISTANCE: f64 = 0.075;
const TIGHT_TOKEN_DISTANCE: f64 = 0.05;
const TIGHT_HEADROOM: f64 = 5.0;

fn tokens(theme: &CodeTheme) -> [Swatch; 5] {
    [
        theme.keyword,
        theme.string,
        theme.function,
        theme.number,
        theme.type_name,
    ]
}

fn token_context(theme: &CodeTheme, role: Role) -> String {
    let [keyword, string, function, number, type_name] = tokens(theme).map(|token| token.hex);
    format!(
        "{role:?} {} on {:x}: {keyword:x} {string:x} {function:x} {number:x} {type_name:x}",
        theme.name, theme.background.hex
    )
}

#[test]
fn active_color_fills_its_slot() {
    for_each_sample(|active, samples| {
        for theme in &samples.code {
            let slot = match samples.role {
                Role::Background => theme.background,
                Role::Text => theme.foreground,
                Role::Accent => theme.keyword,
            };
            assert_eq!(slot.hex, active.hex);
        }
    });
}

#[test]
fn foreground_is_the_strongest_text_on_generated_grounds() {
    for_each_sample(|_, samples| {
        if samples.role != Role::Background {
            return;
        }
        for theme in &samples.code {
            let foreground = ratio(theme.foreground, theme.background);
            assert!(foreground >= 4.5);
            for token in tokens(theme) {
                assert!(ratio(token, theme.background) < foreground);
            }
        }
    });
}

#[test]
fn comments_sit_visibly_between_foreground_and_ground() {
    for_each_sample(|_, samples| {
        for theme in &samples.code {
            let context = describe(theme.comment, theme.background, theme.name, samples.role);
            assert_muted(theme.comment, theme.foreground, theme.background, &context);
        }
    });
}

#[test]
fn tokens_read_as_distinct_colors() {
    for_each_sample(|_, samples| {
        for theme in &samples.code {
            let context = token_context(theme, samples.role);
            let is_tight = best_possible_ratio(theme.background) < TIGHT_HEADROOM;
            let required = if is_tight {
                TIGHT_TOKEN_DISTANCE
            } else {
                TOKEN_DISTANCE
            };
            let tokens = tokens(theme);
            for (index, token) in tokens.iter().enumerate() {
                assert!(
                    ratio(*token, theme.background) >= RELAXED - QUANTIZATION,
                    "{context}"
                );
                assert!(distance(*token, theme.foreground) >= required, "{context}");
                for other in &tokens[index + 1..] {
                    assert!(distance(*token, *other) >= required, "{context}");
                }
            }
        }
    });
}

#[test]
fn generated_tokens_keep_distinct_hues_and_similar_weight() {
    for_each_sample(|_, samples| {
        for theme in &samples.code {
            let context = token_context(theme, samples.role);
            let fixed = usize::from(samples.role == Role::Accent);
            let tokens = &tokens(theme)[fixed..];
            let ratios = tokens.iter().map(|token| ratio(*token, theme.background));
            let strongest = ratios.clone().fold(0.0, f64::max);
            let weakest = ratios.fold(f64::MAX, f64::min);
            assert!(strongest <= weakest * 1.45, "{context}");
            for (index, token) in tokens.iter().enumerate() {
                for other in &tokens[index + 1..] {
                    assert!(hue_gap(token.color.h, other.color.h) >= 39.0, "{context}");
                }
            }
        }
    });
}

#[test]
fn selection_is_visible_clean_and_keeps_code_readable() {
    for_each_sample(|_, samples| {
        for theme in &samples.code {
            let context = describe(theme.selection, theme.background, theme.name, samples.role);
            let texts = [&tokens(theme)[..], &[theme.foreground, theme.comment]].concat();
            assert_wash(theme.selection, theme.background, &texts, &context);
            assert_clean_on_dark(theme.selection, theme.background, &context);
        }
    });
}
