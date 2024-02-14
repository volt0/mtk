use std::cell::{Cell, RefCell};
use std::ops::Deref;

use winit::event::{Event, StartCause};
use winit::event_loop::{EventLoopBuilder, EventLoopWindowTarget};

// use crate::graphics::GraphicsContext;

// use super::widget::WidgetRef;
// use super::window::{Window, WindowConfig};

#[derive(Default)]
pub struct ApplicationConfig;

pub trait ApplicationController {}

pub struct Application {
    // graphics_ctx: GraphicsContext,
    ctrl: Option<Box<dyn ApplicationController>>,
    inner: RefCell<ApplicationInner>,
}

impl<'a> Application {
    fn new(ctrl: Option<Box<dyn ApplicationController>>) -> Self {
        Application {
            // graphics_ctx: GraphicsContext::new(),
            ctrl,
            inner: RefCell::new(ApplicationInner::default()),
        }
    }

    //     #[inline(always)]
    //     fn add_window(&self, id: WindowId, window: Rc<Window>) {
    //         let mut inner = self.inner.borrow_mut();
    //         inner.windows.insert(id, window);
    //     }
    //
    //     #[inline(always)]
    //     fn close_window(&self, window_id: WindowId) {
    //         let mut inner = self.inner.borrow_mut();
    //         if let Some(window) = inner.windows.remove(&window_id) {
    //             drop(window);
    //         }
    //
    //         if inner.windows.is_empty() {
    //             inner.state = ApplicationState::Exit;
    //         }
    //     }
    //
    //     #[inline(always)]
    //     fn dispatch_resize(
    //         &self,
    //         window_id: WindowId,
    //         size: PhysicalSize<u32>,
    //         ctx: &ApplicationContext,
    //     ) {
    //         let inner = self.inner.borrow();
    //         if let Some(window) = inner.windows.get(&window_id) {
    //             window.resize(size, ctx);
    //         }
    //     }
    //
    //     #[inline(always)]
    //     fn dispatch_redraw(&self, window_id: WindowId) {
    //         let inner = self.inner.borrow();
    //         if let Some(window) = inner.windows.get(&window_id) {
    //             window.redraw(&self.graphics_ctx);
    //         }
    //     }
    //
    //     #[inline(always)]
    //     fn dispatch_event(&self, window_id: WindowId, event: &WindowEvent, ctx: &ApplicationContext) {
    //         let inner = self.inner.borrow();
    //         if let Some(window) = inner.windows.get(&window_id) {
    //             window.handle_event(event, ctx);
    //         }
    //     }

    #[inline(always)]
    fn to_context(&'a self, event_loop: &'a EventLoopWindowTarget<()>) -> ApplicationContext {
        ApplicationContext {
            event_loop,
            app: self,
        }
    }
}

pub fn run_app(
    config: &ApplicationConfig,
    ctrl: Option<Box<dyn ApplicationController>>,
    app_main: impl FnOnce(&ApplicationContext) + 'static,
) -> ! {
    _ = config;
    let app = Application::new(ctrl);
    let app_main_cell = Cell::new(Some(app_main));

    let event_loop = EventLoopBuilder::new().build();
    event_loop.run(move |event, event_loop, control_flow| {
        control_flow.set_wait();

        let ctx = app.to_context(event_loop);

        match event {
            Event::NewEvents(cause) => match cause {
                StartCause::Init => {
                    let init = app_main_cell.take().unwrap();
                    init(&ctx);
                }
                // StartCause::ResumeTimeReached { .. } => {}
                // StartCause::WaitCancelled { .. } => {}
                // StartCause::Poll => {}
                _ => {}
            },

            Event::WindowEvent {
                ref event,
                window_id,
            } => match event {
                // WindowEvent::CloseRequested => ctx.inner.close_window(window_id),
                // WindowEvent::Resized(size) => ctx.dispatch_resize(window_id, size.clone()),
                // event => ctx.dispatch_event(window_id, event),
                _ => (),
            },

            Event::RedrawRequested(window_id) => {
                // TODO: dispatch redraw
                // ctx.inner.dispatch_redraw(window_id)
            }

            Event::MainEventsCleared => {}

            // Event::DeviceEvent { .. } => {}
            // Event::UserEvent(_) => {}
            // Event::Suspended => {}
            // Event::Resumed => {}
            // Event::RedrawEventsCleared => {}
            // Event::LoopDestroyed => {}
            _ => (),
        }

        // TODO: exit
        // if let ApplicationState::Exit = ctx.inner.state() {
        //     control_flow.set_exit()
        // }
    });
}

struct ApplicationInner {
    // windows: HashMap<WindowId, Rc<Window>>,
}

impl Default for ApplicationInner {
    fn default() -> Self {
        ApplicationInner {
            // TODO: Implement app fsm or rm
            // state: ApplicationState::Running,
            // windows: HashMap::new(),
        }
    }
}

pub struct ApplicationContext<'a> {
    event_loop: &'a EventLoopWindowTarget<()>,
    app: &'a Application,
}

impl<'a> Deref for ApplicationContext<'a> {
    type Target = Application;

    fn deref(&self) -> &'a Self::Target {
        self.app
    }
}

impl<'a> ApplicationContext<'a> {
    // pub fn create_window(&self, root: WidgetRef) {
    //     let window = Window::new(
    //         WindowConfig::default(),
    //         root,
    //         self.event_loop,
    //         &self.inner.graphics_ctx,
    //     );
    //     let window_id = window.id();
    //     self.inner.add_window(window_id, window);
    // }
    //
    // pub(crate) fn graphics(&self) -> &GraphicsContext {
    //     &self.inner.graphics_ctx
    // }
}

impl<'a> ApplicationContext<'a> {
    // #[inline(always)]
    // fn dispatch_event(&self, window_id: WindowId, event: &WindowEvent) {
    //     self.inner.dispatch_event(window_id, event, self);
    // }
    //
    // #[inline(always)]
    // fn dispatch_resize(&self, window_id: WindowId, size: PhysicalSize<u32>) {
    //     self.inner.dispatch_resize(window_id, size, self);
    // }
}
