//! Runs the interface in tests, without a window or a painter.
use eframe::egui;

/// One frame of the interface. Nothing paints it, so its textures are let go:
/// egui panics in debug builds when they are dropped unnoticed.
pub fn frame(
    ctx: &egui::Context,
    input: egui::RawInput,
    show: impl FnMut(&mut egui::Ui),
) -> egui::FullOutput {
    let mut output = ctx.run_ui(input, show);
    output.textures_delta.clear();
    output
}
