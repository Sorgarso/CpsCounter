pub mod header;

use crate::ui::{pages::dashboard, state::App};
pub fn draw(ui: &mut egui::Ui, app: &mut App) {
    dashboard::draw(ui, app);
}
