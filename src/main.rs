use winit::event_loop::{ControlFlow, EventLoop};

use mtk::Application;

fn main() {
    let event_loop = EventLoop::new().unwrap();
    event_loop.set_control_flow(ControlFlow::Wait);

    let mut app = Application::default();
    event_loop.run_app(&mut app).unwrap();
}
