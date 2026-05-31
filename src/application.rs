use std::sync::Arc;

use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::WindowId;

use crate::window::{NativeWindow, Window};

pub fn run_application() {
    let event_loop = EventLoop::new().unwrap();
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
        let native_window = Arc::new(
            event_loop
                .create_window(NativeWindow::default_attributes())
                .unwrap(),
        );

        self.window = Some(pollster::block_on(Window::new(
            event_loop.owned_display_handle(),
            native_window.clone(),
        )));

        native_window.request_redraw();
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        let window = self.window.as_mut().expect("not initialized");
        match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }
            WindowEvent::RedrawRequested => {
                window.render();
            }
            WindowEvent::Resized(size) => {
                window.resize(size);
                window.request_redraw();
            }
            _ => (),
        }
    }
}
