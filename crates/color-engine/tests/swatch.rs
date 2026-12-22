mod support;

use color_engine::{Oklch, gamut, parse, resolve};
use support::oklch_grid;

#[test]
fn reports_when_chroma_had_to_be_reduced() {
    let vivid = resolve(Oklch::new(0.7, 0.33, 150.0));
    assert!(!vivid.in_gamut);
    assert!(vivid.swatch.color.c < 0.33);
    assert_eq!(vivid.swatch.color.c, vivid.max_chroma);
    assert!(resolve(parse("#ff0000").unwrap()).in_gamut);
}

#[test]
fn shown_coordinates_are_always_displayable() {
    for color in oklch_grid() {
        let resolved = resolve(color);
        assert!(gamut::contains(resolved.swatch.color));
        assert_eq!(resolved.formats.hex, format!("{:x}", resolved.swatch.hex));
    }
}
