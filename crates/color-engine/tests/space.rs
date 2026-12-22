mod support;

use color_engine::from_srgb;
use support::{assert_close, oklch, rgb};

#[test]
fn matches_published_oklch_values() {
    let references = [
        ("#ff0000", 0.6280, 0.2577, 29.23),
        ("#00ff00", 0.8664, 0.2948, 142.50),
        ("#0000ff", 0.4520, 0.3132, 264.05),
        ("#ffff00", 0.9680, 0.2110, 109.77),
        ("#00ffff", 0.9054, 0.1546, 194.77),
        ("#ff00ff", 0.7017, 0.3225, 328.36),
        ("#008000", 0.5197, 0.1769, 142.50),
        ("#663399", 0.4403, 0.1603, 303.37),
    ];
    for (hex, l, c, h) in references {
        let color = oklch(rgb(hex));
        assert_close(color.l, l, 2e-4);
        assert_close(color.c, c, 2e-4);
        assert_close(color.h, h, 0.02);
    }
}

#[test]
fn achromatic_colors_have_no_chroma_or_hue() {
    for level in 0..=255 {
        let channel = f64::from(level) / 255.0;
        let color = from_srgb(channel, channel, channel);
        assert_eq!((color.c, color.h), (0.0, 0.0));
    }
}

#[test]
fn black_and_white_span_the_lightness_range() {
    assert_close(from_srgb(0.0, 0.0, 0.0).l, 0.0, 1e-6);
    assert_close(from_srgb(1.0, 1.0, 1.0).l, 1.0, 1e-6);
}
