use eframe::CreationContext;

pub struct SideboardApp;

impl SideboardApp {
    pub fn new(_cc: &CreationContext<'_>) -> Self {
        Self
    }
}

impl eframe::App for SideboardApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Sideboard");
        });
    }
}
