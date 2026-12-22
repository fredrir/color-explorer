mod support;

use color::Rgba8;
use color_engine::{CHROMA_MAX, Oklch, parse, resolve};
use support::{assert_close, rgb, srgb_grid};

fn parsed(input: &str) -> Option<Rgba8> {
    parse(input).map(|color| resolve(color).swatch.hex)
}

#[test]
fn accepts_every_css_syntax() {
    let inputs = [
        ("#e5e", "#ee55ee"),
        ("#e5ea", "#ee55ee"),
        ("#2563eb", "#2563eb"),
        ("#2563EB80", "#2563eb"),
        ("2563eb", "#2563eb"),
        ("FFF", "#ffffff"),
        ("rgb(37, 99, 235)", "#2563eb"),
        ("rgb(37 99 235)", "#2563eb"),
        ("rgb(37 99 235 / 50%)", "#2563eb"),
        ("rgba(37, 99, 235, 0.5)", "#2563eb"),
        ("rgb(100% 0% 0%)", "#ff0000"),
        ("hsl(120, 100%, 50%)", "#00ff00"),
        ("hsl(240deg 100% 50%)", "#0000ff"),
        ("hsla(0, 100%, 50%, 0.3)", "#ff0000"),
        ("hwb(0 0% 0%)", "#ff0000"),
        ("oklch(62.8% 0.25768 29.234)", "#ff0000"),
        ("oklab(0.62796 0.22486 0.12585)", "#ff0000"),
        ("lab(54.29 80.82 69.9)", "#ff0000"),
        ("lch(54.29 106.85 40.86)", "#ff0000"),
        ("color(srgb 1 0 0)", "#ff0000"),
        ("rebeccapurple", "#663399"),
        ("RebeccaPurple", "#663399"),
        ("RGB(37 99 235)", "#2563eb"),
        ("  #2563eb\n", "#2563eb"),
    ];
    for (input, expected) in inputs {
        assert_eq!(parsed(input), Some(rgb(expected)), "{input}");
    }
}

#[test]
fn finds_the_first_color_in_surrounding_text() {
    let inputs = [
        ("border: 1px solid #E5E5E5;", "#e5e5e5"),
        ("--brand-red: #2563eb;", "#2563eb"),
        ("color: rgb(37 99 235);", "#2563eb"),
        (
            "background: linear-gradient(90deg, hsl(0 100% 50%), blue)",
            "#ff0000",
        ),
        ("\"#16a34a\",", "#16a34a"),
        ("background: transparent; color: teal", "#008080"),
        ("#add-button { color: #facc15 }", "#facc15"),
        ("fill:tomato", "#ff6347"),
        ("été #2563eb", "#2563eb"),
    ];
    for (input, expected) in inputs {
        assert_eq!(parsed(input), Some(rgb(expected)), "{input}");
    }
}

#[test]
fn rejects_text_without_a_color() {
    let inputs = [
        "",
        "   ",
        "#",
        "#12",
        "#12345",
        "#gggggg",
        "hello world",
        "rgb(",
        "rgb(1 2)",
        "transparent",
        "infrared",
        "blueprint",
        "🎨",
    ];
    for input in inputs {
        assert_eq!(parse(input), None, "{input}");
    }
}

#[test]
fn normalizes_achromatic_colors() {
    for input in ["#808080", "white", "black", "hsl(200 0% 40%)", "gray"] {
        let color = parse(input).unwrap();
        assert_eq!((color.c, color.h), (0.0, 0.0), "{input}");
    }
}

#[test]
fn keeps_wide_gamut_intent_within_the_slider_domain() {
    let color = parse("oklch(0.7 0.3 150)").unwrap();
    assert_close(color.l, 0.7, 1e-9);
    assert_close(color.c, 0.3, 1e-9);
    assert_close(color.h, 150.0, 1e-9);

    let extreme = parse("oklch(1.4 0.9 -30)").unwrap();
    assert_eq!(
        extreme,
        Oklch {
            l: 1.0,
            c: CHROMA_MAX,
            h: 330.0
        }
    );
}

#[test]
fn survives_overflowing_numbers() {
    for input in ["rgb(1e99 0 0)", "oklch(0.5 1e99 1e99)", "lab(1e99 0 0)"] {
        if let Some(color) = parse(input) {
            assert!(color.l.is_finite() && color.c.is_finite() && color.h.is_finite());
        }
    }
}

#[test]
fn hex_round_trips() {
    for expected in srgb_grid(3) {
        let resolved = resolve(parse(&format!("{expected:x}")).unwrap());
        assert_eq!(resolved.swatch.hex, expected);
        assert!(resolved.in_gamut);
    }
}
