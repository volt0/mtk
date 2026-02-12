use bytemuck::{Pod, Zeroable};
use winit::dpi::LogicalSize;

#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
pub struct PipelineUniform {
    pub proj: [[f32; 4]; 4],
}

impl PipelineUniform {
    pub fn new(size: LogicalSize<f32>) -> Self {
        let proj = cgmath::ortho(0.0, size.width, size.height, 0.0, 1.0, 0.0);
        PipelineUniform { proj: proj.into() }
    }
}
