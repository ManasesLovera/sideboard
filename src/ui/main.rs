use crate::app::SideboardApp;
use crate::ui::{canvas, dashboard};
use egui::Context;

pub fn show(ctx: &Context, app: &mut SideboardApp) {
    if app.show_dashboard || app.session.is_none() {
        dashboard::show(ctx, app);
    } else {
        canvas::show(ctx, app);
    }
}
