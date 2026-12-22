use block2::RcBlock;
use color_engine::Oklch;
use objc2_app_kit::{NSColor, NSColorSampler, NSColorSpace};
use tauri::{
    AppHandle,
    async_runtime::{Sender, channel},
};

use super::Sample;

pub async fn pick(app: AppHandle) -> Sample {
    let (sender, mut receiver) = channel(1);
    app.run_on_main_thread(move || show_sampler(sender))
        .map_err(|error| error.to_string())?;
    receiver.recv().await.unwrap_or(Ok(None))
}

fn show_sampler(sender: Sender<Sample>) {
    let on_selection = RcBlock::new(move |color: *mut NSColor| {
        // SAFETY: AppKit passes a color that outlives the call, or nil on cancel.
        let color = unsafe { color.as_ref() };
        let _ = sender.try_send(color.map(to_oklch).transpose());
    });
    // SAFETY: the block signature matches, and AppKit retains sampler and block until done.
    unsafe { NSColorSampler::new().showSamplerWithSelectionHandler(&on_selection) };
}

fn to_oklch(color: &NSColor) -> Result<Oklch, String> {
    // Component getters throw unless the color is in an RGB color space.
    let srgb = color
        .colorUsingColorSpace(&NSColorSpace::sRGBColorSpace())
        .ok_or("color conversion failed")?;
    Ok(color_engine::from_srgb(
        srgb.redComponent(),
        srgb.greenComponent(),
        srgb.blueComponent(),
    ))
}
