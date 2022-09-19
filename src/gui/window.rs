use std::rc::Rc;

use crate::graphics::{ApplicationGraphics, WindowGraphics};
use winit::dpi::PhysicalSize;
use winit::event_loop::EventLoop;
use winit::window::{WindowBuilder, WindowId};

#[derive(Default)]
pub struct WindowOptions {}

pub struct Window {
    pub(super) inner: Rc<WindowInner>,
}

pub(super) struct WindowInner {
    window: winit::window::Window,
    // root_element: Box<dyn Element>,
    graphics: WindowGraphics,
}

impl Window {
    pub(super) async fn new(
        title: &str,
        _options: WindowOptions,
        app_graphics: &ApplicationGraphics,
        event_loop: &EventLoop<()>,
    ) -> Self {
        let size = PhysicalSize::<u32>::new(800, 600);
        let window = WindowBuilder::new()
            .with_fullscreen(None)
            .with_inner_size(size)
            .with_title(title)
            .build(event_loop)
            .unwrap();

        let graphics = app_graphics
            .init_window(&window, size.width, size.height)
            .await;

        Window {
            inner: Rc::new(WindowInner { window, graphics }),
        }
    }
}

impl WindowInner {
    pub fn id(&self) -> WindowId {
        self.window.id()
    }

    #[inline]
    pub fn render(&self) {
        self.graphics.render();
    }
}
