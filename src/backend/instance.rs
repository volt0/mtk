use std::collections::HashMap;

use futures_lite::future;
use winit::dpi::PhysicalSize;
use winit::event::{Event, WindowEvent};
use winit::event_loop::EventLoop;
use winit::window::{WindowBuilder, WindowId};

use super::graphics_system::GraphicsSystem;
use super::window::Window;

pub struct Instance {
    event_loop: EventLoop<()>,
    windows: HashMap<WindowId, Window>,
    graphics: GraphicsSystem,
}

impl Instance {
    pub fn new() -> Self {
        Instance {
            event_loop: EventLoop::new(),
            windows: HashMap::new(),
            graphics: GraphicsSystem::new(),
        }
    }

    async fn init_window(&self) -> Window {
        let initial_size = PhysicalSize::new(640, 480);

        let native_window = WindowBuilder::new()
            .with_title("!!force_floating;")
            .with_inner_size(initial_size.clone())
            .build(&self.event_loop)
            .unwrap();

        let surface = self
            .graphics
            .init_surface(&native_window, initial_size.width, initial_size.height)
            .await;

        Window {
            inner: native_window,
            surface,
        }
    }

    pub fn run(mut self) -> ! {
        let window = future::block_on(self.init_window());
        self.windows.insert(window.inner.id(), window);

        self.event_loop.run(move |event, _, control_flow| {
            control_flow.set_wait();

            match event {
                Event::WindowEvent { event, .. } => match event {
                    WindowEvent::CloseRequested => {
                        control_flow.set_exit();
                    }

                    WindowEvent::Resized(size) => {
                        dbg!(size);
                    }

                    _ => (),
                },

                Event::MainEventsCleared => {
                    // native_window.request_redraw();
                }

                Event::RedrawRequested(window_id) => {
                    if let Some(window) = self.windows.get(&window_id) {
                        window.redraw(&self.graphics);
                    }
                }

                _ => (),
            }
        });
    }
}
