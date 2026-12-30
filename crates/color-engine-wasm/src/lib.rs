use color_engine::{Channel, Harmony, Oklch, Resolved, Role, Samples, ScaleStep};
use tsify::{Ts, Tsify};
use wasm_bindgen::prelude::*;

type Fallible<T> = Result<T, JsError>;

#[wasm_bindgen(js_name = chromaMax)]
pub fn chroma_max() -> f64 {
    color_engine::CHROMA_MAX
}

#[wasm_bindgen]
pub fn parse(input: &str) -> Fallible<Option<Ts<Oklch>>> {
    Ok(color_engine::parse(input)
        .map(|color| color.into_ts())
        .transpose()?)
}

#[wasm_bindgen(js_name = fromSrgb)]
pub fn from_srgb(r: f64, g: f64, b: f64) -> Fallible<Ts<Oklch>> {
    Ok(color_engine::from_srgb(r, g, b).into_ts()?)
}

#[wasm_bindgen]
pub fn resolve(color: Ts<Oklch>) -> Fallible<Ts<Resolved>> {
    Ok(color_engine::resolve(color.to_rust()?).into_ts()?)
}

#[wasm_bindgen]
pub fn nudge(color: Ts<Oklch>, channel: Ts<Channel>, delta: f64) -> Fallible<Ts<Oklch>> {
    Ok(color_engine::nudge(color.to_rust()?, channel.to_rust()?, delta).into_ts()?)
}

#[wasm_bindgen]
pub fn ramp(color: Ts<Oklch>, channel: Ts<Channel>, steps: u32) -> Fallible<Vec<String>> {
    let stops = color_engine::ramp(color.to_rust()?, channel.to_rust()?, steps);
    Ok(stops.into_iter().map(|stop| format!("{stop:x}")).collect())
}

#[wasm_bindgen]
pub fn scale(color: Ts<Oklch>) -> Fallible<Vec<Ts<ScaleStep>>> {
    into_ts_list(&color_engine::scale(color.to_rust()?))
}

#[wasm_bindgen]
pub fn harmonies(color: Ts<Oklch>, variation: Option<u32>) -> Fallible<Vec<Ts<Harmony>>> {
    into_ts_list(&color_engine::harmonies(color.to_rust()?, variation))
}

#[wasm_bindgen]
pub fn samples(color: Ts<Oklch>, role: Option<Ts<Role>>) -> Fallible<Ts<Samples>> {
    let role = role.map(|role| role.to_rust()).transpose()?;
    Ok(color_engine::samples(color.to_rust()?, role).into_ts()?)
}

fn into_ts_list<T: Tsify + serde::Serialize>(items: &[T]) -> Fallible<Vec<Ts<T>>> {
    Ok(items.iter().map(Tsify::into_ts).collect::<Result<_, _>>()?)
}
