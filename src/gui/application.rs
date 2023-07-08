use async_executor::LocalExecutor;
use slotmap::SlotMap;
use winit::event::{Event, StartCause, WindowEvent};
use winit::event_loop::EventLoop;

use crate::gui::window::{Window, WindowId, WindowRootMount};

#[derive(Default)]
pub struct ApplicationConfig;

pub fn run_app(config: &ApplicationConfig, ctor: impl FnOnce(&mut ApplicationBuilder)) {
    _ = config;

    let (cmd_sender, application_cmd_rx) = async_channel::unbounded::<i32>();

    // let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
    //     backends: wgpu::Backends::all(),
    //     dx12_shader_compiler: Default::default(),
    // });

    let mut builder = ApplicationBuilder {
        application: Application {
            windows: SlotMap::new(),
        }
    };

    ctor(&mut builder);

    let application = builder.build();

    let executor = LocalExecutor::new();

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

    let event_loop = EventLoop::new();

    event_loop.run(move |event, _, control_flow| {
        control_flow.set_wait();

        dbg!(&event);

        match event {
            Event::NewEvents(StartCause::Init) => {

            }

            Event::WindowEvent {
                ref event,
                window_id,
            } => match event {
                WindowEvent::CloseRequested => {
                    control_flow.set_exit();
                }

                WindowEvent::Resized(size) => {
                    // surface_config.width = size.width;
                    // surface_config.height = size.height;
                    // surface.configure(&device, &surface_config);
                }

                _ => {}
            },

            Event::RedrawRequested(_) => {
                // let output = surface.get_current_texture().unwrap();
                // let mut encoder = device
                //     .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
                //
                // let view = output
                //     .texture
                //     .create_view(&wgpu::TextureViewDescriptor::default());
                //
                // {
                //     let _ = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                //         label: None,
                //         color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                //             view: &view,
                //             resolve_target: None,
                //             ops: wgpu::Operations {
                //                 load: wgpu::LoadOp::Clear(wgpu::Color {
                //                     r: 0.1,
                //                     g: 0.2,
                //                     b: 0.3,
                //                     a: 1.0,
                //                 }),
                //                 store: true,
                //             },
                //         })],
                //         depth_stencil_attachment: None,
                //     });
                // }
                //
                // queue.submit(std::iter::once(encoder.finish()));
                // output.present();
            }

            Event::MainEventsCleared => {
                // window.request_redraw();
                while executor.try_tick() {}
            }

            _ => (),
        }
    });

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

    // let (a,b) = oneshot();
}

enum Request {
    CreateWindow
}

#[repr(transparent)]
pub struct ApplicationBuilder {
    application: Application
}

impl ApplicationBuilder {
    pub fn add_window(&mut self, root_ctor: impl FnOnce(WindowRootMount)) -> WindowId {
        // let builder = WindowBuilder::new();
        //
        // root_ctor(builder.root_mount());
        //
        // let window = builder.build(&self.application.event_loop);
        // // self.context.windows.insert(window)
        // // let window = winit::window::WindowBuilder::new()
        // //     .build(&self.event_loop)
        // //     .unwrap();
        // let window_id = self.application.windows.insert(window);
        //
        // // let surface = unsafe { instance.create_surface(&window) }.unwrap();

        WindowId::default()
    }

    fn build(self) -> Application {
        self.application
    }
}

struct Application {
    windows: SlotMap<WindowId, Window>,
}

impl Application {}
