use async_channel as chan;
use async_oneshot as oneshot;
use slotmap::SlotMap;
use winit::dpi::PhysicalSize;
use winit::event::{Event, WindowEvent};
use winit::event_loop::{EventLoop, EventLoopWindowTarget};
use winit::window::WindowBuilder as NativeWindowBuilder;

use crate::gui::legacy::window;
use crate::gui::legacy::window::Window;
use crate::gui::ApplicationConfig;

// use super::graphics_system::GraphicsSystem;
// use super::window::Window;

pub enum ApplicationCmd {
    AddWindow(window::WindowBuilder, oneshot::Sender<window::WindowId>),
}

pub struct Application {
    command_buffer: chan::Receiver<ApplicationCmd>,
    windows_pool: SlotMap<window::WindowId, Window>,
}

impl Application {
    pub fn new(config: &ApplicationConfig, command_buffer: chan::Receiver<ApplicationCmd>) -> Self {
        _ = config;
        Application {
            command_buffer,
            windows_pool: SlotMap::new(),
        }
    }

    pub async fn run(mut self) {
        let event_loop = EventLoop::new();
        event_loop.run(move |event, event_loop, control_flow| {
            control_flow.set_wait();

            match event {
                Event::WindowEvent { event, window_id } => match event {
                    WindowEvent::CloseRequested => {
                        control_flow.set_exit();
                    }

                    WindowEvent::Resized(size) => {
                        _ = window_id;
                        dbg!(size);
                    }

                    _ => (),
                },

                Event::MainEventsCleared => {
                    while let Ok(cmd) = self.command_buffer.try_recv() {
                        match cmd {
                            ApplicationCmd::AddWindow(builder, mut reply_chan) => {
                                reply_chan
                                    .send(self.add_window(builder, event_loop))
                                    .unwrap();
                            }
                        }
                    }
                    // window.request_redraw();
                }

                Event::RedrawRequested(window_id) => {
                    _ = window_id;
                    // if let Some(window) = self.windows.get(&window_id) {
                    //     window.redraw(&self.graphics);
                    // }
                }

                _ => (),
            }
        });
    }

    fn add_window(
        &mut self,
        builder: window::WindowBuilder,
        event_loop: &EventLoopWindowTarget<()>,
    ) -> window::WindowId {
        let initial_size = PhysicalSize::new(640, 480);
        let native_window = NativeWindowBuilder::new()
            .with_title("!!force_floating;")
            .with_inner_size(initial_size.clone())
            .build(event_loop)
            .unwrap();

        let window = builder.build();
        let window_id = self.windows_pool.insert(window);
        window_id
    }

    // pub struct Instance {
    //     event_loop: EventLoop<()>,
    //     windows: HashMap<WindowId, Window>,
    //     graphics: GraphicsSystem,
    // }

    // let window = future::block_on(self.create_window());
    // self.windows.insert(window.id(), window);

    // async fn create_window(&self) -> Window {
    //     let initial_size = PhysicalSize::new(640, 480);
    //     let native_window = WindowBuilder::new()
    //         .with_title("!!force_floating;")
    //         .with_inner_size(initial_size.clone())
    //         .build(&self.event_loop)
    //         .unwrap();
    //
    //     Window::new(native_window, &self.graphics).await
    // }
}
