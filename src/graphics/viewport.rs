use bytemuck::{Pod, Zeroable};
use cgmath::ortho;
use winit::dpi::LogicalSize;

#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
pub(crate) struct ViewportParams {
    projection_matrix: [[f32; 4]; 4],
}

impl ViewportParams {
    pub fn new(size: LogicalSize<f32>) -> Self {
        let proj = ortho(0.0, size.width, size.height, 0.0, 1.0, 0.0);
        ViewportParams {
            projection_matrix: proj.into(),
        }
    }
}
