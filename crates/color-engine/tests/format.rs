mod support;

use color_engine::{Formats, parse, resolve};
use support::srgb_grid;

fn formats(input: &str) -> Formats {
    resolve(parse(input).unwrap()).formats
}

#[test]
fn uses_modern_css_syntax() {
    let blue = formats("#2563eb");
    assert_eq!(blue.hex, "#2563eb");
    assert_eq!(blue.rgb, "rgb(37 99 235)");
    assert_eq!(blue.hsl, "hsl(221.2 83.2% 53.3%)");
    assert_eq!(blue.oklch, "oklch(0.546 0.215 262.9)");
}

#[test]
fn grays_have_zero_hue_and_chroma() {
    let gray = formats("#808080");
    assert_eq!(gray.hsl, "hsl(0 0% 50%)");
    assert_eq!(gray.oklch, "oklch(0.6 0 0)");
}

#[test]
fn every_format_parses_back_to_the_same_hex() {
    for rgb in srgb_grid(15) {
        let hex = format!("{rgb:x}");
        let Formats {
            hex: own,
            rgb,
            hsl,
            oklch,
        } = formats(&hex);
        for text in [own, rgb, hsl, oklch] {
            assert_eq!(formats(&text).hex, hex, "{text}");
        }
    }
}
