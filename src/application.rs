use std::rc::Rc;
use std::sync::Arc;

use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};
use winit::window::WindowId;

use crate::render::context::RenderContext;
use crate::window::{NativeWindow, Window};

pub fn run_application(on_init: impl FnOnce(&Rc<Application>)) {
    let mut event_loop_builder = EventLoop::<ApplicationEvent>::with_user_event();
    let event_loop = event_loop_builder.build().unwrap();
    event_loop.set_control_flow(ControlFlow::Wait);

    let app = Rc::new(Application {
        proxy: event_loop.create_proxy(),
    });
    on_init(&app);

    let mut app_handler = ApplicationBackend {
        windows: vec![],
        render_context: None,
    };
    event_loop.run_app(&mut app_handler).unwrap();
}

pub struct Application {
    proxy: EventLoopProxy<ApplicationEvent>,
}

impl Application {
    pub fn send_event(&self) {
        self.proxy.send_event(ApplicationEvent).unwrap();
    }
}

#[derive(Debug)]
struct ApplicationEvent;

struct ApplicationBackend {
    windows: Vec<Window>,
    render_context: Option<RenderContext>,
}

impl ApplicationHandler<ApplicationEvent> for ApplicationBackend {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let context = RenderContext::new(event_loop.owned_display_handle());
        self.render_context = Some(context);

        let native_window = Arc::new(
            event_loop
                .create_window(NativeWindow::default_attributes())
                .unwrap(),
        );

        let context = self.render_context.as_ref().unwrap();
        let surface = context.create_surface(native_window.clone());
        let surface_format = context.get_surface_format(&surface);

        let window = Window::new(native_window.clone(), surface, surface_format, context);
        self.windows.push(window);

        native_window.request_redraw();
    }

    fn user_event(&mut self, _event_loop: &ActiveEventLoop, event: ApplicationEvent) {
        dbg!(event);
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
