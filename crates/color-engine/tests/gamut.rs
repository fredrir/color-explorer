mod support;

use color_engine::{Oklch, gamut};
use support::{assert_close, oklch, oklch_grid, srgb_grid};

#[test]
fn every_srgb_color_is_displayable() {
    for rgb in srgb_grid(5) {
        let color = oklch(rgb);
        assert!(gamut::contains(color), "{rgb:x}");
        assert_eq!(gamut::map(color), color);
    }
}

#[test]
fn mapping_keeps_lightness_and_hue() {
    for color in oklch_grid() {
        let mapped = gamut::map(color);
        assert_eq!((mapped.l, mapped.h), (color.l, color.h));
        assert!(mapped.c <= color.c);
        assert!(gamut::contains(mapped));
    }
}

#[test]
fn max_chroma_is_the_gamut_boundary() {
    for color in oklch_grid().filter(|color| color.l > 0.1 && color.l < 0.95) {
        let c = gamut::max_chroma(color.l, color.h);
        assert!(gamut::contains(Oklch { c, ..color }));
        assert!(!gamut::contains(Oklch {
            c: c + 0.005,
            ..color
        }));
    }
}

#[test]
fn max_chroma_covers_every_srgb_color() {
    for rgb in srgb_grid(5) {
        let color = oklch(rgb);
        assert!(
            gamut::max_chroma(color.l, color.h) >= color.c - 2e-3,
            "{rgb:x}"
        );
    }
}

#[test]
fn black_and_white_have_no_chroma() {
    for h in [0.0, 120.0, 264.0] {
        assert_eq!(gamut::max_chroma(0.0, h), 0.0);
        assert_eq!(gamut::max_chroma(1.0, h), 0.0);
    }
}

#[test]
fn cusp_matches_the_most_vivid_primaries() {
    for (h, l, c) in [(29.23, 0.628, 0.2577), (264.05, 0.452, 0.3132)] {
        let cusp = gamut::cusp(h);
        assert_close(cusp.l, l, 0.02);
        assert_close(cusp.c, c, 0.005);
    }
}

#[test]
fn the_gamut_has_no_gaps_around_pure_blue() {
    for hue_step in 0..200 {
        let h = 263.5 + f64::from(hue_step) * 0.004;
        for l in [0.2, 0.314, 0.45, 0.6] {
            let limit = gamut::max_chroma(l, h);
            for share in 0..=50 {
                let c = limit * f64::from(share) / 50.0;
                assert!(gamut::contains(Oklch::new(l, c, h)), "{l} {c} {h}");
            }
        }
    }
}
