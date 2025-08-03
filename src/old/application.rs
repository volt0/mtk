use crate::window::{Window, WindowBackend};
use slotmap::{DefaultKey, SlotMap};
use std::cell::RefCell;
use std::collections::HashMap;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::WindowId;

struct ApplicationInner {
    windows: SlotMap<DefaultKey, Window>,
}

pub struct Application {
    inner: RefCell<ApplicationInner>,
}

impl Application {
    pub fn new() -> Self {
        Application {
            inner: RefCell::new(ApplicationInner {
                windows: SlotMap::new(),
            }),
        }
    }

    pub fn add_window(&self, window: Window) {
        let mut inner = self.inner.borrow_mut();
        inner.windows.insert(window);
    }

    pub fn run(self) {
        let event_loop = EventLoop::new().unwrap();
        event_loop.set_control_flow(ControlFlow::Wait);

        let mut backend = ApplicationBackend {
            windows: HashMap::new(),
            app: &self,
        };
        event_loop.run_app(&mut backend).unwrap();
    }
}

struct ApplicationBackend<'a> {
    windows: HashMap<WindowId, WindowBackend>,
    app: &'a Application,
}

impl<'a> ApplicationBackend<'a> {
    fn create_window(&mut self, event_loop: &ActiveEventLoop) {
        let window = WindowBackend::new(event_loop);
        let window_id = window.id();
        self.windows.insert(window_id, window);
    }
}

impl winit::application::ApplicationHandler for ApplicationBackend<'_> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        todo!()
        // let mut ctx = ApplicationContext {
        //     event_loop,
        //     app: self,
        // };
        // ctx.create_window();

        // let wnd_ref = OwningRef::new(window);
        // let wn2_ref = wnd_ref.map_with_owner(|wnd_inner, wnd| {
        //     let surface = unsafe { self.instance.create_surface(wnd).unwrap() };
        //     Box::new(Wnd2 { surface })
        // });

        // dbg!();
        // self.window = Some(Wnd { inner: window });
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => {
                println!("The close button was pressed; stopping");
                event_loop.exit();
            }
            WindowEvent::RedrawRequested => {
                // Draw.
            }
            _ => (),
        }
    }
    // self.window.as_ref().unwrap().request_redraw();
}

pub struct ApplicationContext<'e, 'a, 'b> {
    event_loop: &'e ActiveEventLoop,
    app: &'a mut ApplicationBackend<'b>,
}

// impl<'e, 'a> ApplicationContext<'e, 'a, '_> {
// }
