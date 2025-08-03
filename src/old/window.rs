use winit::event_loop::ActiveEventLoop;

pub type WindowId = winit::window::WindowId;

pub struct Window {}

impl Window {
    pub fn new() -> Self {
        Window {}
    }

    // pub fn handle_test(&self) {
    //     dbg!()
    // }
}

pub struct WindowBackend {
    inner: winit::window::Window,
}

impl WindowBackend {
    pub fn new(event_loop: &ActiveEventLoop) -> Self {
        let window_attrs = winit::window::Window::default_attributes().with_title("MTK p");
        let window = event_loop.create_window(window_attrs).unwrap();
        WindowBackend { inner: window }
    }

    pub fn id(&self) -> WindowId {
        self.inner.id()
    }
}

// #[derive(Default)]
// pub struct WindowConfig {}
//
// pub struct Window {
//     inner: winit::window::Window,
//     // root: WidgetRef,
//     // renderer: Renderer,
// }
//
// impl Window {
//     pub(crate) fn new(
//         config: WindowConfig,
//         event_loop: &ActiveEventLoop,
//         // root: WidgetRef,
//         // instance: &Instance,
//     ) -> Self {
//         _ = config;
//
//         let window_attributes = winit::window::Window::default_attributes().with_title("MTK p");
//         let inner = event_loop.create_window(window_attributes).unwrap();
//
//         // let surface = unsafe { instance.create_surface(&inner).unwrap() };
//         // let renderer = Renderer::new(instance, surface);
//
//         Window {
//             inner,
//             // root,
//             // renderer,
//         }
//     }
//
//     pub(crate) fn id(&self) -> WindowId {
//         self.inner.id()
//     }
// }

// use std::default::Default;
//
// use wgpu::Instance;
// use winit::dpi::PhysicalSize;
// use winit::event::{Event, WindowEvent};
// use winit::event_loop::{EventLoopBuilder, EventLoopWindowTarget};
// use winit::window::WindowBuilder;
//
// use crate::layout::{Size, SizeConstraint};
// use crate::renderer::Renderer;
// use crate::renderer::ViewportParams;
// use crate::widget::WidgetRef;

// pub fn create_window(config: &WindowConfig, root: WidgetRef) -> Window {
//     _ = config;
//
//     let event_loop = EventLoopBuilder::new().build();
//     let instance = Instance::new(wgpu::InstanceDescriptor {
//         backends: wgpu::Backends::all(),
//         ..Default::default()
//     });
//     let window = Window::new(config, root, &event_loop, &instance);
//
//     event_loop.run(move |event, _, control_flow| {
//         control_flow.set_wait();
//         match event {
//             Event::NewEvents(cause) => match cause {
//                 // StartCause::Init => {
//                 //     let init = app_main_cell.take().unwrap();
//                 //     init(&ctx);
//                 // }
//                 // StartCause::ResumeTimeReached { .. } => {}
//                 // StartCause::WaitCancelled { .. } => {}
//                 // StartCause::Poll => {}
//                 _ => {}
//             },
//
//             Event::WindowEvent { ref event, .. } => match event {
//                 WindowEvent::Resized(size) => window.resize(size.clone()),
//                 // WindowEvent::Moved(_) => {}
//                 WindowEvent::CloseRequested => control_flow.set_exit(),
//                 // WindowEvent::Destroyed => {}
//                 // WindowEvent::DroppedFile(_) => {}
//                 // WindowEvent::HoveredFile(_) => {}
//                 // WindowEvent::HoveredFileCancelled => {}
//                 // WindowEvent::ReceivedCharacter(_) => {}
//                 // WindowEvent::Focused(_) => {}
//                 // WindowEvent::KeyboardInput { .. } => {}
//                 // WindowEvent::ModifiersChanged(_) => {}
//                 // WindowEvent::Ime(_) => {}
//                 // WindowEvent::CursorMoved { .. } => {}
//                 // WindowEvent::CursorEntered { .. } => {}
//                 // WindowEvent::CursorLeft { .. } => {}
//                 // WindowEvent::MouseWheel { .. } => {}
//                 // WindowEvent::MouseInput { .. } => {}
//                 // WindowEvent::TouchpadMagnify { .. } => {}
//                 // WindowEvent::SmartMagnify { .. } => {}
//                 // WindowEvent::TouchpadRotate { .. } => {}
//                 // WindowEvent::TouchpadPressure { .. } => {}
//                 // WindowEvent::AxisMotion { .. } => {}
//                 // WindowEvent::Touch(_) => {}
//                 // WindowEvent::ScaleFactorChanged { .. } => {}
//                 // WindowEvent::ThemeChanged(_) => {}
//                 // WindowEvent::Occluded(_) => {}
//                 _ => (),
//             },
//
//             Event::RedrawRequested(_) => window.redraw(),
//
//             Event::MainEventsCleared => {}
//
//             // Event::DeviceEvent { .. } => {}
//             // Event::UserEvent(_) => {}
//             // Event::Suspended => {}
//             // Event::Resumed => {}
//             // Event::RedrawEventsCleared => {}
//             // Event::LoopDestroyed => {}
//             _ => (),
//         }
//     });
// }

// impl Window {
//     pub(super) fn redraw(&self) {
//         let scale_factor = self.inner.scale_factor();
//         let size = self.inner.inner_size().to_logical(scale_factor);
//         let rect = {
//             let size: Size = size.clone().into();
//             size.to_rect()
//         };
//
//         let viewport = ViewportParams::new(size);
//         self.renderer.render(
//             |canvas| {
//                 self.root.paint(canvas, &rect);
//
//                 // canvas.draw_rect(
//                 //     &Rect {
//                 //         x: 128.0,
//                 //         y: 128.0,
//                 //         width: 256.0,
//                 //         height: 256.0,
//                 //     },
//                 //     Color::GREEN,
//                 // );
//                 //
//                 // canvas.draw_text(&Rect {
//                 //     x: 128.0,
//                 //     y: 512.0,
//                 //     width: 256.0,
//                 //     height: 256.0,
//                 // })
//             },
//             &viewport,
//         );
//     }
//
//     pub(super) fn resize(&self, size: PhysicalSize<u32>) {
//         {
//             let scale_factor = self.inner.scale_factor();
//             let size = self.inner.inner_size().to_logical(scale_factor);
//             let rect = {
//                 let size: Size = size.clone().into();
//                 size.to_rect()
//             };
//             let size_constraint = SizeConstraint {
//                 min: Size::zero(),
//                 max: rect.size(),
//             };
//
//             let root = &self.root;
//             let _ = root.measure(&size_constraint, Default::default(), Default::default());
//             let _ = root.layout(&rect);
//         }
//
//         self.renderer.configure_surface(size);
//     }
// }
