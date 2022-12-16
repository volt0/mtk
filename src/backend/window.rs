use super::window_graphics::WindowGraphics;

pub struct Window {
    pub inner: winit::window::Window,
    pub graphics: WindowGraphics,
}

impl Window {
    pub fn redraw(&self) {
        self.graphics.render();
    }
}
