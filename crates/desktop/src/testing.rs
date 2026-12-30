//! Runs the interface in tests, without a window or a painter.
use eframe::egui;

/// One frame of the interface. Nothing paints it, so its textures are let go:
/// egui panics in debug builds when they are dropped unnoticed.
pub fn frame(
    ctx: &egui::Context,
    input: egui::RawInput,
    show: impl FnMut(&mut egui::Ui),
) -> egui::FullOutput {
    // Tests give the size of the window after zooming, but egui scales the size it gets in
    // the frame that takes up a new zoom. An empty first frame leaves only the real size.
    if ctx.cumulative_pass_nr() == 0 {
        let empty = egui::RawInput {
            screen_rect: input.screen_rect,
            ..Default::default()
        };
        ctx.run_ui(empty, |_| {}).textures_delta.clear();
    }
    let mut output = ctx.run_ui(input, show);
    output.textures_delta.clear();
    output
}
