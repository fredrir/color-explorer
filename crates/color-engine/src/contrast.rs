use color::{OpaqueColor, Rgba8, Srgb};

pub const NEAR_BLACK: Rgba8 = Rgba8::from_u8_array([10, 10, 10, 255]);
pub const NEAR_WHITE: Rgba8 = Rgba8::from_u8_array([250, 250, 250, 255]);

const BLACK_THRESHOLD: f64 = 0.022;
const BLACK_CLAMP: f64 = 1.414;
const SCALE: f64 = 1.14;
const OFFSET: f64 = 0.027;
const LOW_CLIP: f64 = 0.1;
const LUMINANCE_DELTA_MIN: f64 = 0.0005;

pub fn wcag_luminance(rgb: Rgba8) -> f64 {
    OpaqueColor::<Srgb>::from_rgb8(rgb.r, rgb.g, rgb.b)
        .relative_luminance()
        .into()
}

pub fn wcag_ratio(a: Rgba8, b: Rgba8) -> f64 {
    luminance_ratio(wcag_luminance(a), wcag_luminance(b))
}

pub fn luminance_ratio(a: f64, b: f64) -> f64 {
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

pub fn apca(text: Rgba8, ground: Rgba8) -> f64 {
    let text = apca_luminance(text);
    let ground = apca_luminance(ground);
    if (ground - text).abs() < LUMINANCE_DELTA_MIN {
        return 0.0;
    }
    let is_dark_on_light = ground > text;
    let contrast = if is_dark_on_light {
        (ground.powf(0.56) - text.powf(0.57)) * SCALE
    } else {
        (ground.powf(0.65) - text.powf(0.62)) * SCALE
    };
    if contrast.abs() < LOW_CLIP {
        0.0
    } else {
        (contrast - OFFSET.copysign(contrast)) * 100.0
    }
}

pub fn ink_on(ground: Rgba8) -> Rgba8 {
    if apca(NEAR_BLACK, ground).abs() >= apca(NEAR_WHITE, ground).abs() {
        NEAR_BLACK
    } else {
        NEAR_WHITE
    }
}

fn apca_luminance(rgb: Rgba8) -> f64 {
    let [r, g, b] = [rgb.r, rgb.g, rgb.b].map(|channel| (f64::from(channel) / 255.0).powf(2.4));
    let luminance = 0.212_672_9 * r + 0.715_152_2 * g + 0.072_175 * b;
    if luminance < BLACK_THRESHOLD {
        luminance + (BLACK_THRESHOLD - luminance).powf(BLACK_CLAMP)
    } else {
        luminance
    }
}
