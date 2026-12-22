mod support;

use color_engine::{CHROMA_MAX, Channel, Oklch, gamut, nudge, ramp, resolve};
use support::{assert_close, rgb, srgb_grid};

const BLUE: Oklch = Oklch::new(0.546, 0.215, 262.9);

#[test]
fn nudge_changes_only_its_channel() {
    assert_eq!(nudge(BLUE, Channel::L, 0.1), Oklch { l: 0.646, ..BLUE });
    assert_eq!(nudge(BLUE, Channel::C, -0.2).l, BLUE.l);
    assert_eq!(nudge(BLUE, Channel::H, 10.0).c, BLUE.c);
}

#[test]
fn nudge_clamps_lightness_and_chroma() {
    assert_eq!(nudge(BLUE, Channel::L, 5.0).l, 1.0);
    assert_eq!(nudge(BLUE, Channel::L, -5.0).l, 0.0);
    assert_eq!(nudge(BLUE, Channel::C, 5.0).c, CHROMA_MAX);
    assert_eq!(nudge(BLUE, Channel::C, -5.0).c, 0.0);
}

#[test]
fn nudge_wraps_hue() {
    assert_close(nudge(BLUE, Channel::H, 100.0).h, 2.9, 1e-9);
    assert_close(nudge(BLUE, Channel::H, -270.0).h, 352.9, 1e-9);
    let zero = Oklch { h: 0.0, ..BLUE };
    assert_eq!(nudge(zero, Channel::H, 360.0).h, 0.0);
    assert!(nudge(zero, Channel::H, -1e-18).h < 360.0);
}

#[test]
fn lightness_round_trip_restores_chroma() {
    let dark = nudge(BLUE, Channel::L, -0.5);
    assert!(!resolve(dark).in_gamut);
    let restored = resolve(nudge(dark, Channel::L, 0.5));
    assert_eq!(restored.swatch.hex, resolve(BLUE).swatch.hex);
}

#[test]
fn chroma_domain_covers_srgb() {
    for rgb in srgb_grid(17) {
        assert!(support::oklch(rgb).c < CHROMA_MAX);
    }
}

#[test]
fn ramps_span_the_whole_channel() {
    let lightness = ramp(BLUE, Channel::L, 24);
    assert_eq!(lightness.len(), 24);
    assert_eq!(lightness[0], rgb("#000000"));
    assert_eq!(lightness[23], rgb("#ffffff"));

    let hue = ramp(BLUE, Channel::H, 24);
    assert_eq!(hue[0], hue[23]);

    let chroma = ramp(BLUE, Channel::C, 24);
    assert_eq!((chroma[0].r, chroma[0].g), (chroma[0].b, chroma[0].b));
    let most_vivid = Oklch {
        c: gamut::max_chroma(BLUE.l, BLUE.h),
        ..BLUE
    };
    assert_eq!(chroma[23], resolve(most_vivid).swatch.hex);
}

#[test]
fn ramp_handles_degenerate_step_counts() {
    assert!(ramp(BLUE, Channel::L, 0).is_empty());
    assert_eq!(ramp(BLUE, Channel::L, 1), [rgb("#000000")]);
}
