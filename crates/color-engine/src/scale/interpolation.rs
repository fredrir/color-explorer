pub(super) fn interpolate<const N: usize>(from: &[f64; N], to: &[f64; N], value: f64) -> f64 {
    let is_ascending = from[0] < from[N - 1];
    let after = from
        .partition_point(|key| (*key < value) == is_ascending)
        .clamp(1, N - 1);
    let before = after - 1;
    let progress = ramp_up(value, from[before], from[after]);
    mix(to[before], to[after], progress)
}

pub(super) fn blend<const N: usize>(from: &[f64; N], to: &[f64; N], amount: f64) -> [f64; N] {
    std::array::from_fn(|index| mix(from[index], to[index], amount))
}

pub(super) fn ramp_up(value: f64, from: f64, to: f64) -> f64 {
    ((value - from) / (to - from)).clamp(0.0, 1.0)
}

pub(super) fn mix(from: f64, to: f64, progress: f64) -> f64 {
    from + (to - from) * progress
}
