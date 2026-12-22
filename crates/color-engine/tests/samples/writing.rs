use color_engine::{Role, WritingTheme};

use super::{
    AA, AAA, LINK_DISTANCE, QUANTIZATION, RELAXED, assert_clean_on_dark, assert_grounds,
    assert_muted, assert_wash, best_possible_ratio, describe, distance, for_each_sample, ratio,
};
use crate::support::hue_gap;

#[test]
fn active_color_fills_its_slot() {
    for_each_sample(|active, samples| {
        for theme in &samples.writing {
            let slot = match samples.role {
                Role::Background => theme.background,
                Role::Text => theme.body,
                Role::Accent => theme.link,
            };
            assert_eq!(slot.hex, active.hex);
        }
    });
}

#[test]
fn body_text_is_as_legible_as_the_ground_allows() {
    for_each_sample(|_, samples| {
        for theme in &samples.writing {
            let best = best_possible_ratio(theme.background);
            let expected = match samples.role {
                Role::Text => continue,
                _ if best >= AAA => AAA,
                _ => best,
            };
            assert!(
                ratio(theme.body, theme.background) >= expected - QUANTIZATION,
                "{}",
                describe(theme.body, theme.background, theme.name, samples.role)
            );
        }
    });
}

#[test]
fn grounds_favor_the_fixed_color_and_differ_visibly() {
    for_each_sample(|active, samples| {
        if samples.role != Role::Background {
            let themes: &[WritingTheme; 3] = samples.writing.as_slice().try_into().unwrap();
            let grounds = themes.clone().map(|theme| theme.background);
            let names = themes.clone().map(|theme| theme.name);
            let target = if samples.role == Role::Text { AAA } else { AA };
            assert_grounds(
                active,
                grounds,
                target,
                &format!("{:x} {names:?}", active.hex),
            );
        }
    });
}

#[test]
fn heading_is_at_least_as_strong_as_body() {
    for_each_sample(|_, samples| {
        for theme in &samples.writing {
            let heading = ratio(theme.heading, theme.background);
            assert!(heading >= ratio(theme.body, theme.background) - QUANTIZATION);
        }
    });
}

#[test]
fn muted_text_sits_visibly_between_body_and_ground() {
    for_each_sample(|_, samples| {
        for theme in &samples.writing {
            let context = describe(theme.muted, theme.background, theme.name, samples.role);
            assert_muted(theme.muted, theme.body, theme.background, &context);
        }
    });
}

#[test]
fn links_are_legible_and_distinct_from_body() {
    for_each_sample(|_, samples| {
        for theme in &samples.writing {
            let context = describe(theme.link, theme.background, theme.name, samples.role);
            let has_room = best_possible_ratio(theme.background) >= AAA;
            let floor = match samples.role {
                Role::Background if !has_room => RELAXED,
                Role::Text if ratio(theme.body, theme.background) < AAA => RELAXED,
                _ => 4.2,
            };
            assert!(
                ratio(theme.link, theme.background) >= floor - QUANTIZATION,
                "{context}"
            );
            assert!(
                distance(theme.link, theme.body) >= LINK_DISTANCE,
                "{context}"
            );
        }
    });
}

#[test]
fn highlight_is_visible_clean_and_keeps_text_readable() {
    for_each_sample(|_, samples| {
        for theme in &samples.writing {
            let context = describe(theme.highlight, theme.background, theme.name, samples.role);
            let texts = [theme.body, theme.link];
            assert_wash(theme.highlight, theme.background, &texts, &context);
            assert_clean_on_dark(theme.highlight, theme.background, &context);
        }
    });
}

#[test]
fn rules_are_subtle_and_take_the_hue_of_the_ground() {
    for_each_sample(|_, samples| {
        for theme in &samples.writing {
            let (rule, ground) = (theme.rule, theme.background);
            assert!((1.2..=1.8).contains(&ratio(rule, ground)));
            assert!(rule.color.c < 1e-6 || hue_gap(rule.color.h, ground.color.h) < 0.01);
        }
    });
}

#[test]
fn light_accents_dim_the_body_instead_of_blending_in() {
    let pale = color_engine::parse("#e5e5e5").unwrap();
    for theme in color_engine::samples(pale, Some(Role::Accent)).writing {
        assert!(ratio(theme.body, theme.background) >= AA);
        assert!(ratio(theme.link, theme.background) > ratio(theme.body, theme.background));
    }
}
