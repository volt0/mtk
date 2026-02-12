use std::cell::OnceCell;

use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::ActiveEventLoop;
use winit::window::WindowId;

use crate::window::{NativeWindow, Window};

#[derive(Default)]
pub struct Application {
    window: OnceCell<Window>,
}

impl ApplicationHandler for Application {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        self.init_window(event_loop);
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        let window = self.window();
        match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }
            WindowEvent::RedrawRequested => {
                window.render();
            }
            WindowEvent::Resized(size) => {
                window.resize(size);
            }
            _ => (),
        }
    }
}

impl Application {
    #[inline(always)]
    fn window(&self) -> &Window {
        self.window.get().expect("window not initialized")
    }

    fn init_window(&mut self, event_loop: &ActiveEventLoop) {
        let native_window_attributes = NativeWindow::default_attributes();
        let native_window = event_loop.create_window(native_window_attributes).unwrap();
        if let Err(_) = self.window.set(Window::new(native_window)) {
            panic!("window already initialized");
        }
    }
}
