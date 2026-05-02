use std::rc::{Rc, Weak};
use std::sync::Arc;

use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};
use winit::window::WindowId;

use crate::render::context::RenderContext;
use crate::window::{NativeWindow, Window, WindowBackend};

pub fn run_application(on_init: impl FnOnce(&Rc<Application>)) {
    let mut event_loop_builder = EventLoop::<ControlEvent>::with_user_event();
    let event_loop = event_loop_builder.build().unwrap();
    event_loop.set_control_flow(ControlFlow::Wait);

    let app = Rc::new(Application {
        proxy: event_loop.create_proxy(),
    });
    on_init(&app);

    let mut app_handler = ApplicationBackend {
        frontend: Rc::downgrade(&app),
        windows: vec![],
        render_context: None,
    };
    event_loop.run_app(&mut app_handler).unwrap();
}

pub struct Application {
    proxy: EventLoopProxy<ControlEvent>,
}

impl Application {
    pub fn create_window(self: &Rc<Self>, init: impl FnOnce(&Rc<Window>) + 'static) {
        self.send_event(ControlEvent::CreateWindow(Box::new(init)));
    }

    #[inline]
    fn send_event(&self, msg: ControlEvent) {
        self.proxy.send_event(msg).ok().unwrap();
    }
}

enum ControlEvent {
    CreateWindow(Box<dyn FnOnce(&Rc<Window>) + 'static>),
}

struct ApplicationBackend {
    frontend: Weak<Application>,
    windows: Vec<WindowBackend>,
    render_context: Option<RenderContext>,
}

impl ApplicationHandler<ControlEvent> for ApplicationBackend {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let context = RenderContext::new(event_loop.owned_display_handle());
        self.render_context = Some(context);
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: ControlEvent) {
        match event {
            ControlEvent::CreateWindow(init) => {
                self.create_window(event_loop, init);
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        let window = self.windows.first_mut().unwrap();
        let context = self.render_context.as_ref().unwrap();
        match event {
            WindowEvent::CloseRequested => {
                println!("The close button was pressed; stopping");
                event_loop.exit();
            }
            WindowEvent::RedrawRequested => window.render(context),
            WindowEvent::Resized(size) => window.resize(context, size),
            _ => (),
        }
    }
}

impl ApplicationBackend {
    fn create_window(&mut self, event_loop: &ActiveEventLoop, init: Box<dyn FnOnce(&Rc<Window>)>) {
        let native_window = Arc::new(
            event_loop
                .create_window(NativeWindow::default_attributes())
                .unwrap(),
        );

        let app = self.frontend.upgrade().unwrap();
        let window = Window::new(app, &native_window);
        init(&window);

        let context = self.render_context.as_ref().unwrap();
        let window_backend = WindowBackend::new(native_window, context);
        self.windows.push(window_backend);
    }
}
