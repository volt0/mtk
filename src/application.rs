use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::WindowId;

use crate::graphics::GraphicsContext;
use crate::window::Window;

pub fn run_application() {
    let event_loop = EventLoop::new().unwrap();
    event_loop.set_control_flow(ControlFlow::Wait);

    let display = event_loop.owned_display_handle();
    let graphics_context = GraphicsContext::new(display);

    let mut app_state = ApplicationState {
        graphics_context,
        window: None,
    };
    event_loop.run_app(&mut app_state).unwrap();
}

pub struct ApplicationState {
    graphics_context: GraphicsContext,
    window: Option<Window>,
}

impl ApplicationHandler for ApplicationState {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        self.window = Some(Window::new(event_loop, &self.graphics_context));
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        let window = self.window.as_mut().expect("not initialized");
        match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }
            WindowEvent::RedrawRequested => {
                window.render(&self.graphics_context);
            }
            WindowEvent::Resized(size) => {
                window.resize(size, &self.graphics_context);
            }
            _ => (),
        }
    }
}
