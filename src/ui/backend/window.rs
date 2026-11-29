use super::dx11::Dx;
use crate::ui::{
    assets::{inter_regular, logo},
    state::App,
    theme,
};
use egui_winit::winit::{
    application::ApplicationHandler,
    dpi::LogicalSize,
    event::{StartCause, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    raw_window_handle::{HasWindowHandle, RawWindowHandle},
    window::{Window, WindowId},
};
use std::ffi::c_void;
use std::sync::Arc;
use windows::Win32::{
    Foundation::HWND,
    Graphics::Gdi::{CreateRoundRectRgn, DeleteObject, HGDIOBJ, SetWindowRgn},
};

fn round_window(window: &Window, width: u32, height: u32) {
    if width == 0 || height == 0 {
        return;
    }
    let Ok(handle) = window.window_handle() else {
        return;
    };
    let RawWindowHandle::Win32(handle) = handle.as_raw() else {
        return;
    };
    let hwnd = HWND(handle.hwnd.get() as *mut c_void);
    let diameter = (40.0 * window.scale_factor()).round() as i32;
    unsafe {
        let region = CreateRoundRectRgn(
            0,
            0,
            width as i32 + 1,
            height as i32 + 1,
            diameter,
            diameter,
        );
        if !region.0.is_null() && SetWindowRgn(hwnd, Some(region), true) == 0 {
            let _ = DeleteObject(HGDIOBJ(region.0));
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let window = event_loop
            .create_window(
                Window::default_attributes()
                    .with_title("CPS Counter")
                    .with_inner_size(LogicalSize::new(840.0, 534.0))
                    .with_resizable(false)
                    .with_decorations(false)
                    .with_transparent(true),
            )
            .unwrap();
        let hwnd = match window.window_handle().unwrap().as_raw() {
            RawWindowHandle::Win32(h) => HWND(h.hwnd.get() as *mut c_void),
            _ => panic!("Windows only"),
        };
        let mut fonts = egui::FontDefinitions::default();
        fonts.font_data.insert(
            "inter".into(),
            Arc::new(egui::FontData::from_static(inter_regular::INTER_REGULAR)),
        );
        fonts
            .families
            .get_mut(&egui::FontFamily::Proportional)
            .unwrap()
            .insert(0, "inter".into());
        self.ctx.set_fonts(fonts);
        theme::apply_theme(&self.ctx);
        let rgba = image::load_from_memory(logo::LOGO)
            .expect("logo")
            .resize_exact(96, 96, image::imageops::FilterType::Lanczos3)
            .to_rgba8();
        let image = egui::ColorImage::from_rgba_unmultiplied(
            [rgba.width() as usize, rgba.height() as usize],
            rgba.as_raw(),
        );
        self.logo = Some(
            self.ctx
                .load_texture("logo", image, egui::TextureOptions::LINEAR),
        );
        let size = window.inner_size();
        round_window(&window, size.width, size.height);
        self.dx = Some(Dx::new(hwnd, size.width, size.height).expect("DX11 initialization failed"));
        self.state = Some(egui_winit::State::new(
            self.ctx.clone(),
            egui::ViewportId::ROOT,
            &window,
            Some(window.scale_factor() as f32),
            None,
            None,
        ));
        self.window = Some(window);
        self.window.as_ref().unwrap().request_redraw();
        event_loop.set_control_flow(ControlFlow::WaitUntil(
            std::time::Instant::now() + std::time::Duration::from_millis(16),
        ));
    }
    fn new_events(&mut self, _: &ActiveEventLoop, cause: StartCause) {
        if matches!(cause, StartCause::ResumeTimeReached { .. }) {
            if let Some(w) = &self.window {
                w.request_redraw();
            }
        }
    }
    fn window_event(&mut self, el: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        if self.window.as_ref().is_none_or(|w| w.id() != id)
            || self.state.is_none()
            || self.dx.is_none()
        {
            return;
        }
        if matches!(event, WindowEvent::CloseRequested) {
            el.exit();
            return;
        }
        if let WindowEvent::Resized(s) = event {
            if let Some(dx) = &mut self.dx {
                dx.resize(s.width, s.height);
            }
            if let Some(window) = &self.window {
                round_window(window, s.width, s.height);
                if s.width > 0 && s.height > 0 && window.is_minimized() != Some(true) {
                    el.set_control_flow(ControlFlow::Poll);
                    window.request_redraw();
                }
            }
        }
        if matches!(event, WindowEvent::RedrawRequested) {
            if self
                .window
                .as_ref()
                .is_some_and(|w| w.is_minimized() == Some(true))
            {
                el.set_control_flow(ControlFlow::Wait);
                return;
            }
            let raw = {
                let w = self.window.as_ref().unwrap();
                self.state.as_mut().unwrap().take_egui_input(w)
            };
            let ctx = self.ctx.clone();
            let full = ctx.run_ui(raw, |ui| crate::ui::shell::draw(ui, self));
            let (out, platform, _) = egui_directx11::split_output(full);
            let w = self.window.as_ref().unwrap();
            self.state
                .as_mut()
                .unwrap()
                .handle_platform_output(w, platform);
            if std::mem::take(&mut self.close_requested) {
                el.exit();
                return;
            }
            if std::mem::take(&mut self.drag_requested) && w.drag_window().is_ok() {
                let pos = self
                    .ctx
                    .input(|i| i.pointer.interact_pos())
                    .unwrap_or_default();
                self.state.as_mut().unwrap().egui_input_mut().events.push(
                    egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed: false,
                        modifiers: egui::Modifiers::NONE,
                    },
                );
            }
            self.dx.as_mut().unwrap().draw(&self.ctx, out, [0.0, 0.0, 0.0, 0.0]);
        w.set_visible(true);
            el.set_control_flow(ControlFlow::WaitUntil(
                std::time::Instant::now() + std::time::Duration::from_millis(16),
            ));
            if std::mem::take(&mut self.minimize_requested) {
                w.set_minimized(true);
            }
            return;
        }
        let w = self.window.as_ref().unwrap();
        if matches!(event, WindowEvent::Focused(_)) {
            w.request_redraw();
        }
        let response = self.state.as_mut().unwrap().on_window_event(w, &event);
        if response.repaint {
            w.request_redraw();
        }
    }
}

pub fn run() {
    let event_loop = EventLoop::new().expect("event loop");
    event_loop.run_app(&mut App::new()).expect("run app");
}
