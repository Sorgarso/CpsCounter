use crate::ui::backend::dx11::Dx;
use egui_winit::winit::window::Window;
use std::collections::VecDeque;
use std::time::Instant;

pub struct App {
    pub(crate) ctx: egui::Context,
    pub(crate) window: Option<Window>,
    pub(crate) state: Option<egui_winit::State>,
    pub(crate) dx: Option<Dx>,
    pub(crate) clicks: VecDeque<Instant>,
    pub(crate) total: u64,
    pub(crate) best: usize,
    pub(crate) history: VecDeque<(Instant, usize)>,
    pub(crate) last_sample: Instant,
    pub(crate) started: Instant,
    pub(crate) range: u64,
    pub(crate) logo: Option<egui::TextureHandle>,
    pub(crate) close_requested: bool,
    pub(crate) minimize_requested: bool,
    pub(crate) drag_requested: bool,
}
impl App {
    pub fn new() -> Self {
        let started = Instant::now();
        Self {
            ctx: egui::Context::default(),
            window: None,
            state: None,
            dx: None,
            clicks: VecDeque::new(),
            total: 0,
            best: 0,
            history: VecDeque::new(),
            last_sample: started,
            started,
            range: 30,
            logo: None,
            close_requested: false,
            minimize_requested: false,
            drag_requested: false,
        }
    }
}
