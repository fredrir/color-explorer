use crate::space::{Oklch, linear_srgb};

const TOLERANCE: f64 = 2e-5;
const DIP_TOLERANCE: f64 = 0.008;
// next to pure blue, sRGB is left imperceptibly at this chroma and re-entered above it
const DIP_CHROMA_PER_LIGHTNESS: f64 = 0.642;
const MAX_CHROMA_PER_LIGHTNESS: f64 = 0.7;
const SEARCH_STEPS: u32 = 20;
const CUSP_STEPS: u32 = 12;

struct Ray {
    l: f64,
    sin: f64,
    cos: f64,
}

impl Ray {
    fn new(l: f64, h: f64) -> Self {
        let (sin, cos) = h.to_radians().sin_cos();
        Self { l, sin, cos }
    }

    fn dip(&self) -> f64 {
        self.l * DIP_CHROMA_PER_LIGHTNESS
    }

    fn is_displayable(&self, c: f64) -> bool {
        let lowest = -TOLERANCE - DIP_TOLERANCE * self.l.powi(3);
        linear_srgb(self.l, c * self.cos, c * self.sin)
            .iter()
            .all(|channel| (lowest..=1.0 + TOLERANCE).contains(&f64::from(*channel)))
    }
}

pub fn max_chroma(l: f64, h: f64) -> f64 {
    if l <= 0.0 || l >= 1.0 {
        return 0.0;
    }
    let ray = Ray::new(l, h);
    let mut inside = 0.0;
    let mut outside = if ray.is_displayable(ray.dip()) {
        l * MAX_CHROMA_PER_LIGHTNESS
    } else {
        ray.dip()
    };
    for _ in 0..SEARCH_STEPS {
        let middle = f64::midpoint(inside, outside);
        if ray.is_displayable(middle) {
            inside = middle;
        } else {
            outside = middle;
        }
    }
    inside
}

pub fn cusp(h: f64) -> Oklch {
    let (mut dark, mut light) = (0.0, 1.0);
    for _ in 0..CUSP_STEPS {
        let third = (light - dark) / 3.0;
        if max_chroma(dark + third, h) < max_chroma(light - third, h) {
            dark += third;
        } else {
            light -= third;
        }
    }
    let l = f64::midpoint(dark, light);
    Oklch::new(l, max_chroma(l, h), h)
}

pub fn contains(color: Oklch) -> bool {
    let ray = Ray::new(color.l, color.h);
    ray.is_displayable(color.c) && (color.c <= ray.dip() || ray.is_displayable(ray.dip()))
}

pub fn map(color: Oklch) -> Oklch {
    if contains(color) {
        color
    } else {
        Oklch::new(color.l, max_chroma(color.l, color.h), color.h)
    }
}
