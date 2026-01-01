use std::rc::Rc;

use futures_lite::future::block_on;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::ActiveEventLoop;
use winit::window::WindowId;

use crate::renderer::Renderer;
use crate::window::Window;

#[derive(Default)]
pub struct Application {
    state: Option<ApplicationState>,
}

impl ApplicationHandler for Application {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let state = ApplicationState::new(event_loop);
        self.state = Some(state);
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        let state = self.state.as_mut().unwrap();
        let window = &state.window;

        match event {
            WindowEvent::CloseRequested => {
                println!("The close button was pressed; stopping");
                event_loop.exit();
            }
            WindowEvent::RedrawRequested => {
                window.render(&state.renderer);
            }
            WindowEvent::Resized(size) => {
                window.resize(size);
                window.configure_surface(&state.renderer);
                window.request_redraw();
            }
            _ => (),
        }
    }
}

struct ApplicationState {
    window: Rc<Window>,
    renderer: Renderer,
}

impl ApplicationState {
    fn new(event_loop: &ActiveEventLoop) -> ApplicationState {
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor::default());
        let adapter = block_on(async {
            instance
                .request_adapter(&wgpu::RequestAdapterOptions::default())
                .await
                .unwrap()
        });

        let renderer = Renderer::new(&adapter);
        let window = Rc::new(Window::new(event_loop, &instance, &adapter));
        window.configure_surface(&renderer);

        ApplicationState { window, renderer }
    }
}
