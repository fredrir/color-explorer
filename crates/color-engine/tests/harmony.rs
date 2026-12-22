mod support;

use color_engine::{HarmonyKind, harmonies, parse, resolve};
use support::{assert_close, hue_gap};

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
        let sets = harmonies(base);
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
        for set in harmonies(base) {
            assert!(set.swatches.iter().any(|swatch| swatch.hex == hex));
        }
    }
}
