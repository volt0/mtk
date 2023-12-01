use bytemuck::{cast_slice, Pod, Zeroable};
use cgmath::ortho;
use wgpu::{Buffer, Queue};
use winit::dpi::LogicalSize;

#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
pub struct ViewportParams {
    pub proj: [[f32; 4]; 4],
}

pub struct Viewport {
    params: ViewportParams,
}

impl Viewport {
    pub fn new(size: LogicalSize<f32>) -> Self {
        let proj = ortho(0.0, size.width, size.height, 0.0, 1.0, 0.0);
        Viewport {
            params: ViewportParams { proj: proj.into() },
        }
    }

    pub fn setup_params(&self, queue: &Queue, viewport_buffer: &Buffer) {
        queue.write_buffer(viewport_buffer, 0, cast_slice(&[self.params]));
    }
}
