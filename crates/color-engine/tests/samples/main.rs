#[path = "../support/mod.rs"]
mod support;

mod code;
mod role;
mod ui;
mod writing;

use std::sync::LazyLock;

use color::Rgba8;
use color_engine::contrast::wcag_ratio;
use color_engine::{Oklch, Role, Samples, Swatch, parse, resolve, samples};

const ROLES: [Role; 3] = [Role::Background, Role::Text, Role::Accent];
const AUDITED_SEEDS: [&str; 14] = [
    "#808080", "#e5e5e5", "#111827", "#2563eb", "#facc15", "#f472b6", "#16a34a", "#fdf6e3",
    "#7c3aed", "#3f3f46", "#ef4444", "#3b82f6", "#767676", "#f97316",
];

const AA: f64 = 4.5;
const AAA: f64 = 7.0;
const RELAXED: f64 = 3.0;
const MUTED_DISTANCE: f64 = 0.075;
const LINK_DISTANCE: f64 = 0.095;
const WASH_DISTANCE: f64 = 0.05;
const WASH_ALLOWANCE: f64 = 0.9;
const QUANTIZATION: f64 = 0.02;

fn ratio(a: Swatch, b: Swatch) -> f64 {
    wcag_ratio(a.hex, b.hex)
}

fn distance(a: Swatch, b: Swatch) -> f64 {
    support::color_distance(support::oklch(a.hex), support::oklch(b.hex))
}

fn best_possible_ratio(color: Swatch) -> f64 {
    let extreme = |level| Rgba8::from_u8_array([level, level, level, 255]);
    wcag_ratio(color.hex, extreme(0)).max(wcag_ratio(color.hex, extreme(255)))
}

static SAMPLES: LazyLock<Vec<(Swatch, Samples)>> = LazyLock::new(|| {
    let audited = AUDITED_SEEDS.map(|hex| parse(hex).unwrap());
    support::oklch_grid()
        .chain(audited)
        .flat_map(|seed| {
            let active = resolve(seed).swatch;
            ROLES.map(|role| (active, samples(seed, Some(role))))
        })
        .collect()
});

fn for_each_sample(check: impl Fn(Swatch, &Samples)) {
    for (active, samples) in SAMPLES.iter() {
        check(*active, samples);
    }
}

fn describe(text: Swatch, ground: Swatch, theme: &str, role: Role) -> String {
    format!(
        "{role:?} {theme}: {:x} on {:x}, ratio {:.2}, distance {:.3}",
        text.hex,
        ground.hex,
        ratio(text, ground),
        distance(text, ground)
    )
}

fn assert_muted(muted: Swatch, body: Swatch, ground: Swatch, context: &str) {
    let body_ratio = ratio(body, ground);
    let muted_ratio = ratio(muted, ground);
    let floor = if body_ratio >= AAA { AA } else { RELAXED };
    assert!(muted_ratio >= floor - QUANTIZATION, "{context}");
    assert!(muted_ratio < body_ratio, "{context}");
    assert!(distance(muted, body) >= MUTED_DISTANCE, "{context}");
}

fn assert_wash(wash: Swatch, ground: Swatch, texts: &[Swatch], context: &str) {
    assert!(distance(wash, ground) >= WASH_DISTANCE, "{context}");
    for text in texts {
        let floor = AA.min(ratio(*text, ground) * WASH_ALLOWANCE);
        assert!(ratio(*text, wash) >= floor - QUANTIZATION, "{context}");
    }
}

fn assert_grounds(active: Swatch, grounds: [Swatch; 3], target: f64, context: &str) {
    let reachable = best_possible_ratio(active) * 0.92;
    let weakest_allowed = [target, AA]
        .into_iter()
        .find(|level| reachable >= *level)
        .unwrap_or(4.2);
    let is_tight = best_possible_ratio(active) < weakest_allowed * 1.25;
    let closest_allowed = if is_tight { 0.02 } else { 0.035 };
    let ratios = grounds.map(|ground| ratio(active, ground));
    for (index, ground) in grounds.iter().enumerate() {
        assert!(ratios[0] >= ratios[index], "{context} {ratios:?}");
        assert!(
            ratios[index] >= weakest_allowed - QUANTIZATION,
            "{context} {ratios:?}"
        );
        for other in &grounds[index + 1..] {
            assert!(
                distance(*ground, *other) >= closest_allowed,
                "{context} {:x} {:x}",
                ground.hex,
                other.hex
            );
        }
    }
}

fn is_muddy_when_dark(hue: f64) -> bool {
    (35.0..140.0).contains(&hue)
}

fn assert_clean_on_dark(wash: Swatch, ground: Swatch, context: &str) {
    let is_dark = ground.color.l < 0.3 && wash.color.l < 0.4;
    let is_colorful = wash.color.c > 0.03;
    if is_dark && is_colorful && !is_muddy_when_dark(ground.color.h) {
        assert!(!is_muddy_when_dark(wash.color.h), "{context}");
    }
}

fn sample(l: f64, c: f64, h: f64, role: Option<Role>) -> Samples {
    samples(Oklch::new(l, c, h), role)
}
