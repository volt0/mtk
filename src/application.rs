use std::mem::replace;

use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::WindowId;

use crate::window::{NativeWindow, Window};

pub fn run_application() {
    let mut event_loop_builder = EventLoop::<()>::with_user_event();
    let event_loop = event_loop_builder.build().unwrap();
    event_loop.set_control_flow(ControlFlow::Wait);

    let mut app = Application::default();
    event_loop.run_app(&mut app).unwrap();
}

#[derive(Default)]
pub struct Application {
    window: Option<Window>,
}

impl ApplicationHandler for Application {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let native_window_attributes = NativeWindow::default_attributes();
        let native_window = event_loop.create_window(native_window_attributes).unwrap();
        let window = Window::new(native_window);

        let native_window_placeholder = replace(&mut self.window, Some(window));
        assert!(native_window_placeholder.is_none());
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        let window = self.window.as_mut().expect("window not initialized");
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::RedrawRequested => window.render(),
            WindowEvent::Resized(size) => window.resize(size),
            _ => (),
        }
    }
}
