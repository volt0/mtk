use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use winit::event::{Event, StartCause, WindowEvent};
use winit::event_loop::{EventLoopBuilder, EventLoopWindowTarget};
use winit::window::{WindowBuilder, WindowId};

use crate::graphics::GraphicsContext;

use super::window::{Window, WindowConfig};
use super::Widget;

#[derive(Default)]
pub struct ApplicationConfig;

pub struct Application {
    graphics_ctx: GraphicsContext,
    inner: RefCell<ApplicationInner>,
}

#[derive(Copy, Clone)]
enum ApplicationState {
    Running,
    Exit,
}

impl<'a> Application {
    fn new(config: &ApplicationConfig) -> Self {
        _ = config;
        Application {
            graphics_ctx: GraphicsContext::new(),
            inner: RefCell::new(ApplicationInner::default()),
        }
    }

    fn state(&self) -> ApplicationState {
        let inner = self.inner.borrow();
        inner.state
    }

    #[inline(always)]
    fn add_window(&self, id: WindowId, window: Window) {
        let mut inner = self.inner.borrow_mut();
        inner.windows.insert(id, window);
    }

    #[inline(always)]
    fn close_window(&self, window_id: WindowId) {
        let mut inner = self.inner.borrow_mut();
        if let Some(window) = inner.windows.remove(&window_id) {
            drop(window);
        }

        if inner.windows.is_empty() {
            inner.state = ApplicationState::Exit;
        }
    }

    #[inline(always)]
    fn dispatch_event(&self, window_id: WindowId, event: &WindowEvent, ctx: &ApplicationContext) {
        let inner = self.inner.borrow();
        if let Some(window) = inner.windows.get(&window_id) {
            window.handle_event(event, ctx);
        }
    }

    #[inline(always)]
    fn dispatch_redraw(&self, window_id: WindowId) {
        let inner = self.inner.borrow();
        if let Some(window) = inner.windows.get(&window_id) {
            window.redraw(&self.graphics_ctx);
        }
    }
}

struct ApplicationInner {
    state: ApplicationState,
    windows: HashMap<WindowId, Window>,
}

impl Default for ApplicationInner {
    fn default() -> Self {
        ApplicationInner {
            state: ApplicationState::Running,
            windows: HashMap::new(),
        }
    }
}

pub struct ApplicationContext<'a> {
    event_loop: &'a EventLoopWindowTarget<()>,
    inner: &'a Application,
}

impl<'a> ApplicationContext<'a> {
    pub fn create_window(&self, root: Box<dyn Widget>) {
        let window_inner = WindowBuilder::new()
            .with_title("!!force_floating;")
            .build(self.event_loop)
            .unwrap();
        let renderer = self.inner.graphics_ctx.create_surface(&window_inner);

        let window_id = window_inner.id();
        let window = Window::new(WindowConfig::default(), root, renderer, window_inner);
        self.inner.add_window(window_id, window);
    }

    pub fn graphics(&self) -> &GraphicsContext {
        &self.inner.graphics_ctx
    }
}

impl<'a> ApplicationContext<'a> {
    #[inline(always)]
    fn dispatch_event(&self, window_id: WindowId, event: &WindowEvent) {
        self.inner.dispatch_event(window_id, event, self);
    }
}

pub fn run_app(config: &ApplicationConfig, init: impl FnOnce(&ApplicationContext) + 'static) {
    let app = Application::new(config);
    let init = Cell::new(Some(init));

    let event_loop = EventLoopBuilder::new().build();
    event_loop.run(move |event, event_loop, control_flow| {
        control_flow.set_wait();

        let ctx = ApplicationContext {
            event_loop,
            inner: &app,
        };

        match event {
            Event::NewEvents(StartCause::Init) => {
                let init = init.take().unwrap();
                init(&ctx);
            }

            Event::WindowEvent {
                ref event,
                window_id,
            } => match event {
                WindowEvent::CloseRequested => ctx.inner.close_window(window_id),
                event => ctx.dispatch_event(window_id, event),
            },

            Event::RedrawRequested(window_id) => ctx.inner.dispatch_redraw(window_id),

            Event::MainEventsCleared => {}
            _ => (),
        }

        if let ApplicationState::Exit = ctx.inner.state() {
            control_flow.set_exit()
        }
    });
}
