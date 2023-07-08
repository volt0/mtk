use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use winit::event::{Event, StartCause, WindowEvent};
use winit::event_loop::{EventLoopBuilder, EventLoopWindowTarget};
use winit::window::{WindowBuilder, WindowId};

use crate::gui::window::{Window, WindowRootMount};

#[derive(Default)]
pub struct ApplicationConfig;

pub fn run_app(config: &ApplicationConfig, init: impl FnOnce(Context) + 'static) {
    _ = config;
    let init = Cell::new(Some(init));

    use winit::platform::x11::EventLoopBuilderExtX11;
    let event_loop = EventLoopBuilder::new().with_x11().build();
    // let event_loop = EventLoop::new();

    let app = Rc::new(Application::default());

    event_loop.run(move |event, event_loop, control_flow| {
        control_flow.set_wait();
        let context = Context {
            event_loop,
            app: app.clone(),
        };

        match event {
            Event::NewEvents(StartCause::Init) => {
                let init = init.replace(None).unwrap();
                init(context);
            }

            Event::WindowEvent {
                ref event,
                window_id,
            } => {
                // dbg!(event);
                app.dispatch_event(window_id, event);

                if let WindowEvent::CloseRequested = event {
                    // app.windows.borrow_mut().remove(&window_id);
                    control_flow.set_exit();
                }
            }

            Event::RedrawRequested(window_id) => {
                app.dispatch_redraw(window_id);
            }

            Event::MainEventsCleared => {
                // window.request_redraw();
                // while executor.try_tick() {}
            }

            _ => (),
        }
    });
}

#[derive(Default)]
pub struct Application {
    windows: RefCell<HashMap<WindowId, Window>>,
}

impl Application {
    fn add_window(&self, window: Window) {
        let mut windows = self.windows.borrow_mut();
        windows.insert(window.id(), window);
    }

    fn dispatch_event(&self, window_id: WindowId, event: &WindowEvent) {
        let all_windows = self.windows.borrow();
        let window = all_windows.get(&window_id).unwrap();
        window.handle_event(event);
    }

    fn dispatch_redraw(&self, window_id: WindowId) {
        let all_windows = self.windows.borrow();
        let window = all_windows.get(&window_id).unwrap();
        window.redraw();
    }
}

pub struct Context<'a> {
    event_loop: &'a EventLoopWindowTarget<()>,
    app: Rc<Application>,
}

impl<'a> Context<'a> {
    pub fn add_window(&self, init_root: impl FnOnce(WindowRootMount)) {
        let window = WindowBuilder::new()
            .with_title("!!force_floating;")
            .build(self.event_loop)
            .unwrap();

        let window = Window::new(window);
        init_root(WindowRootMount::default());
        self.app.add_window(window);
    }
}

// use async_executor::LocalExecutor;
// use winit::event::{Event, StartCause, WindowEvent};
// use winit::event_loop::EventLoop;
// let (cmd_sender, application_cmd_rx) = async_channel::unbounded::<i32>();
// let executor = LocalExecutor::new();

// let task = executor.spawn(async move {
//     dbg!();
//     while let Ok(i) = application_cmd_rx.try_recv() {
//         dbg!(i);
//     }
// });
//
// for i in 0..10 {
//     sender.try_send(i).unwrap();
// }
//
// let t2 = executor.spawn(async {
//     dbg!();
//     let f3 = async move {
//         dbg!();
//     };
//     f3.await;
// });
//
// let (a,b) = oneshot();

// let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
//     backends: wgpu::Backends::all(),
//     dx12_shader_compiler: Default::default(),
// });
//
// let adapter = instance
//     .request_adapter(&wgpu::RequestAdapterOptions {
//         power_preference: wgpu::PowerPreference::default(),
//         compatible_surface: Some(&surface),
//         force_fallback_adapter: false,
//     })
//     .await
//     .unwrap();
//
// let (device, queue) = adapter
//     .request_device(
//         &wgpu::DeviceDescriptor {
//             features: wgpu::Features::empty(),
//             limits: wgpu::Limits::default(),
//             label: None,
//         },
//         None,
//     )
//     .await
//     .unwrap();
//
// let window_size = window.inner_size();
// let surface_caps = surface.get_capabilities(&adapter);
// let mut surface_config = wgpu::SurfaceConfiguration {
//     usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
//     format: surface_caps.formats[0],
//     width: window_size.width,
//     height: window_size.height,
//     present_mode: surface_caps.present_modes[0],
//     alpha_mode: surface_caps.alpha_modes[0],
//     view_formats: vec![],
// };
// surface.configure(&device, &surface_config);
