mod support;

use color::Rgba8;
use color_engine::{Oklch, ScaleStep, gamut, parse, resolve, scale};
use support::{color_distance, hue_gap, oklch, oklch_grid, srgb_grid};

fn seeds() -> impl Iterator<Item = Oklch> {
    oklch_grid().chain(srgb_grid(51).map(oklch))
}

fn family_seeds() -> impl Iterator<Item = Oklch> {
    let darkest_color = oklch(Rgba8::from_u8_array([0, 0, 1, 255])).l;
    let offset_hues = oklch_grid().map(|color| Oklch {
        h: color.h + 7.3,
        ..color
    });
    srgb_grid(24)
        .map(oklch)
        .chain(offset_hues)
        .filter(move |seed| seed.l == 0.0 || seed.l >= darkest_color)
}

fn hexes(steps: &[ScaleStep]) -> Vec<Rgba8> {
    steps.iter().map(|step| step.swatch.hex).collect()
}

#[test]
fn has_eleven_labelled_steps() {
    let steps = scale(parse("#2563eb").unwrap()).map(|step| step.step);
    assert_eq!(
        steps,
        [50, 100, 200, 300, 400, 500, 600, 700, 800, 900, 950]
    );
}

#[test]
fn contains_the_base_hex_exactly_once() {
    for seed in seeds() {
        let hex = resolve(seed).swatch.hex;
        let steps = scale(seed);
        assert_eq!(steps.iter().filter(|step| step.base).count(), 1);
        let matches = steps.iter().filter(|step| step.swatch.hex == hex);
        assert!(matches.clone().count() == 1 && matches.clone().all(|step| step.base));
    }
}

#[test]
fn darkens_strictly() {
    for seed in seeds() {
        let steps = scale(seed);
        for pair in steps.windows(2) {
            assert!(
                pair[0].swatch.color.l > pair[1].swatch.color.l,
                "{seed:?} {} {}",
                pair[0].step,
                pair[1].step
            );
        }
    }
}

#[test]
fn stays_in_gamut_and_near_the_base_hue() {
    for seed in seeds() {
        for step in scale(seed) {
            let color = step.swatch.color;
            assert!(gamut::contains(color));
            assert!(color.c < 1e-9 || hue_gap(color.h, seed.h) <= 25.0);
        }
    }
}

#[test]
fn grays_stay_neutral() {
    for hex in ["#ffffff", "#e5e5e5", "#808080", "#111111", "#000000"] {
        for step in scale(parse(hex).unwrap()) {
            assert_eq!(step.swatch.color.c, 0.0);
        }
    }
}

#[test]
fn chroma_tapers_toward_both_ends() {
    for hex in ["#2563eb", "#16a34a", "#ef4444", "#7c3aed", "#0ea5e9"] {
        let chroma = scale(parse(hex).unwrap()).map(|step| step.swatch.color.c);
        let peak = chroma.into_iter().fold(0.0, f64::max);
        assert!(chroma[0] < peak * 0.25, "{hex}");
        assert!(chroma[10] < peak * 0.5, "{hex}");
    }
}

#[test]
fn every_step_reproduces_its_own_scale() {
    for seed in family_seeds() {
        let original = scale(seed);
        for (index, step) in original.iter().enumerate() {
            let rebased = scale(step.swatch.color);
            assert!(rebased[index].base, "{seed:?} from {}", step.step);
            assert_eq!(
                hexes(&rebased),
                hexes(&original),
                "{seed:?} from {}",
                step.step
            );
        }
    }
}

#[test]
fn repeated_rebasing_never_drifts() {
    for (offset, seed) in family_seeds().enumerate() {
        let original = scale(seed);
        let mut current = original;
        for click in 0..30 {
            let index = (offset + click * click + click * 7) % original.len();
            current = scale(current[index].swatch.color);
        }
        assert_eq!(hexes(&current), hexes(&original), "{seed:?}");
    }
}

#[test]
fn a_pasted_mid_step_hex_stays_close_to_its_scale() {
    const TOLERANCE: f64 = 0.02;
    const CLOSE_SHARE: f64 = 0.995;
    const RELABELLED_SHARE: f64 = 0.02;
    let (mut pastes, mut relabelled) = (0, 0);
    let mut distances = Vec::new();
    for seed in srgb_grid(24).map(oklch) {
        let original = scale(seed);
        for index in 3..=8 {
            let pasted = scale(oklch(original[index].swatch.hex));
            pastes += 1;
            // rounding can push a color halfway between two steps onto the next label
            if !pasted[index].base {
                relabelled += 1;
                continue;
            }
            distances.extend(original.iter().zip(&pasted).map(|(expected, actual)| {
                color_distance(oklch(expected.swatch.hex), oklch(actual.swatch.hex))
            }));
        }
    }
    let close = distances.iter().filter(|distance| **distance <= TOLERANCE);
    let close_share = close.count() as f64 / distances.len() as f64;
    let relabelled_share = f64::from(relabelled) / f64::from(pastes);
    assert!(close_share >= CLOSE_SHARE, "{close_share}");
    assert!(relabelled_share <= RELABELLED_SHARE, "{relabelled_share}");
}
