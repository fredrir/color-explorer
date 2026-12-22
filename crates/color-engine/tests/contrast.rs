mod support;

use color_engine::contrast::{NEAR_BLACK, NEAR_WHITE, apca, ink_on, wcag_ratio};
use support::{assert_close, rgb};

#[test]
fn matches_wcag_reference_ratios() {
    for (a, b, expected) in [
        ("#000000", "#ffffff", 21.0),
        ("#767676", "#ffffff", 4.54),
        ("#ff0000", "#ffffff", 4.0),
        ("#2563eb", "#2563eb", 1.0),
    ] {
        assert_close(wcag_ratio(rgb(a), rgb(b)), expected, 0.01);
        assert_close(wcag_ratio(rgb(b), rgb(a)), expected, 0.01);
    }
}

#[test]
fn matches_apca_reference_vectors() {
    for (text, ground, expected) in [
        ("#888888", "#ffffff", 63.056_469_930_209_42),
        ("#ffffff", "#888888", -68.541_464_366_449_62),
        ("#000000", "#aaaaaa", 58.146_262_578_561_33),
        ("#aaaaaa", "#000000", -56.241_133_368_397_42),
        ("#112233", "#ddeeff", 91.668_308_114_816_31),
        ("#ddeeff", "#112233", -93.067_700_494_842_75),
        ("#112233", "#444444", 8.323_261_369_573_93),
        ("#444444", "#112233", -7.526_878_460_278_154),
    ] {
        assert_close(apca(rgb(text), rgb(ground)), expected, 1e-9);
    }
}

#[test]
fn ink_is_white_on_saturated_mid_tones_and_dark_on_light() {
    for ground in ["#2563eb", "#7c3aed", "#ef4444", "#16a34a", "#111827"] {
        assert_eq!(ink_on(rgb(ground)), NEAR_WHITE, "{ground}");
    }
    for ground in ["#ffffff", "#e5e5e5", "#facc15", "#fdf6e3"] {
        assert_eq!(ink_on(rgb(ground)), NEAR_BLACK, "{ground}");
    }
}
