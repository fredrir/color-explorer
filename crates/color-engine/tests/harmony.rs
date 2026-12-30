mod support;

use color_engine::{HarmonyKind, harmonies, parse, resolve};
use support::{assert_close, color_distance, hue_gap};

#[test]
fn rotates_the_base_hue() {
    let expected: [(HarmonyKind, &[f64]); 4] = [
        (HarmonyKind::Complementary, &[0.0, 180.0]),
        (HarmonyKind::Analogous, &[-30.0, 0.0, 30.0]),
        (HarmonyKind::Triadic, &[0.0, 120.0, 240.0]),
        (HarmonyKind::SplitComplementary, &[0.0, 150.0, 210.0]),
    ];
    for hex in ["#2563eb", "#facc15", "#f472b6"] {
        let base = parse(hex).unwrap();
        let sets = harmonies(base, None);
        assert_eq!(sets.len(), expected.len());
        for (set, (kind, offsets)) in sets.iter().zip(expected) {
            assert_eq!(set.kind, kind);
            assert_eq!(set.swatches.len(), offsets.len());
            for (swatch, offset) in set.swatches.iter().zip(offsets) {
                assert_close(hue_gap(swatch.color.h, base.h + offset), 0.0, 1e-6);
                assert_close(swatch.color.l, base.l, 1e-9);
                assert!(swatch.color.c <= base.c + 1e-9);
            }
        }
    }
}

#[test]
fn every_set_contains_the_base_hex() {
    for input in ["#2563eb", "#808080", "oklch(0.7 0.33 150)"] {
        let base = parse(input).unwrap();
        let hex = resolve(base).swatch.hex;
        for variation in [None, Some(0), Some(1), Some(u32::MAX)] {
            for set in harmonies(base, variation) {
                assert!(set.swatches.iter().any(|swatch| swatch.hex == hex));
            }
        }
    }
}

#[test]
fn variations_keep_the_hues() {
    for hex in ["#2563eb", "#facc15", "#f472b6"] {
        let base = parse(hex).unwrap();
        let plain = harmonies(base, None);
        for variation in 0..50 {
            let varied = harmonies(base, Some(variation));
            for (plain, varied) in plain.iter().zip(&varied) {
                assert_eq!(plain.kind, varied.kind);
                assert_eq!(plain.swatches.len(), varied.swatches.len());
                for (plain, varied) in plain.swatches.iter().zip(&varied.swatches) {
                    assert_close(hue_gap(plain.color.h, varied.color.h), 0.0, 1e-6);
                }
            }
        }
    }
}

#[test]
fn each_variation_visibly_changes_every_companion() {
    for hex in ["#2563eb", "#d4d4d8", "#808080"] {
        let base = parse(hex).unwrap();
        let sets: Vec<_> = (0..50).map(|step| harmonies(base, Some(step))).collect();
        for pair in sets.windows(2) {
            for (before, after) in pair[0].iter().zip(&pair[1]) {
                for (before, after) in before.swatches.iter().zip(&after.swatches) {
                    let is_base = before.hex == resolve(base).swatch.hex;
                    assert!(is_base || color_distance(before.color, after.color) > 0.05);
                }
            }
        }
    }
}
