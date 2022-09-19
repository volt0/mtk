use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use winit::event::{Event, WindowEvent};
use winit::event_loop::{ControlFlow, EventLoop};
use winit::window::WindowId;

use crate::graphics::ApplicationGraphics;

use super::window::WindowInner;
use super::{Window, WindowOptions};

pub struct Application {
    inner: Rc<ApplicationInner>,
    event_loop: EventLoop<()>,
}

pub(crate) struct ApplicationInner {
    windows: RefCell<HashMap<WindowId, Rc<WindowInner>>>,
    graphics: ApplicationGraphics,
}

impl Application {
    pub fn new() -> Self {
        Application {
            inner: Rc::new(ApplicationInner {
                windows: Default::default(),
                graphics: ApplicationGraphics::new(),
            }),
            event_loop: EventLoop::new(),
        }
    }

    pub async fn add_window(&self, title: &str, options: WindowOptions) -> Window {
        let inner = self.inner.clone();
        let window = Window::new(title, options, &inner.graphics, &self.event_loop).await;
        self.inner.register_window(window.inner.clone());
        window
    }

    pub async fn run(self) {
        self.event_loop.run(move |event, _, control_flow| {
            let inner = self.inner.clone();
            *control_flow = ControlFlow::Wait;

            match event {
                Event::WindowEvent { window_id, event } => {
                    inner.handle_window_event(window_id, event, control_flow);
                }

                Event::RedrawRequested(window_id) => {
                    inner.handle_window_render(window_id);
                }

                _ => (),
            }
        });
    }
}

impl ApplicationInner {
    fn register_window(&self, window: Rc<WindowInner>) {
        self.windows.borrow_mut().insert(window.id(), window);
    }

    fn get_window(&self, id: &WindowId) -> Rc<WindowInner> {
        self.windows
            .borrow()
            .get(id)
            .expect("unknown_window")
            .clone()
    }

    fn handle_window_event(
        &self,
        _id: WindowId,
        event: WindowEvent,
        control_flow: &mut ControlFlow,
    ) {
        match event {
            WindowEvent::CloseRequested => {
                *control_flow = ControlFlow::Exit;
            }

            _ => (),
        }
    }

    fn handle_window_render(&self, id: WindowId) {
        self.get_window(&id).render()
    }
}
