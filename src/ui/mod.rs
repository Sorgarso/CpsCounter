pub mod assets;
pub mod backend;
pub mod components;
pub mod pages;
pub mod shell;
pub mod state;
pub mod theme;

pub fn run() {
    backend::window::run();
}
