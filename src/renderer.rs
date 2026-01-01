use futures_lite::future::block_on;
use wgpu::{Adapter, TextureView};

pub struct Renderer {
    device: wgpu::Device,
    queue: wgpu::Queue,
    // render_pipeline: wgpu::RenderPipeline,
    // surface_config: OnceCell<wgpu::SurfaceConfiguration>,
}

impl Renderer {
    pub(crate) fn new(adapter: &Adapter) -> Self {
        let (device, queue) = block_on(async {
            adapter
                .request_device(&wgpu::DeviceDescriptor::default())
                .await
                .unwrap()
        });

        // let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        //     label: Some("Shader"),
        //     source: wgpu::ShaderSource::Wgsl(include_str!("shader.wgsl").into()),
        // });
        //
        // let render_pipeline_layout =
        //     device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        //         label: Some("Render Pipeline Layout"),
        //         bind_group_layouts: &[],
        //         push_constant_ranges: &[],
        //     });
        //
        // let render_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        //     label: Some("Render Pipeline"),
        //     layout: Some(&render_pipeline_layout),
        //     vertex: wgpu::VertexState {
        //         module: &shader,
        //         entry_point: Some("vs_main"), // 1.
        //         buffers: &[],                 // 2.
        //         compilation_options: wgpu::PipelineCompilationOptions::default(),
        //     },
        //     fragment: Some(wgpu::FragmentState {
        //         // 3.
        //         module: &shader,
        //         entry_point: Some("fs_main"),
        //         targets: &[Some(wgpu::ColorTargetState {
        //             // 4.
        //             format: config.format,
        //             blend: Some(wgpu::BlendState::REPLACE),
        //             write_mask: wgpu::ColorWrites::ALL,
        //         })],
        //         compilation_options: wgpu::PipelineCompilationOptions::default(),
        //     }),
        //     primitive: wgpu::PrimitiveState {
        //         topology: wgpu::PrimitiveTopology::TriangleList, // 1.
        //         strip_index_format: None,
        //         front_face: wgpu::FrontFace::Ccw, // 2.
        //         cull_mode: Some(wgpu::Face::Back),
        //         // Setting this to anything other than Fill requires Features::NON_FILL_POLYGON_MODE
        //         polygon_mode: wgpu::PolygonMode::Fill,
        //         // Requires Features::DEPTH_CLIP_CONTROL
        //         unclipped_depth: false,
        //         // Requires Features::CONSERVATIVE_RASTERIZATION
        //         conservative: false,
        //     },
        //     depth_stencil: None, // 1.
        //     multisample: wgpu::MultisampleState {
        //         count: 1,                         // 2.
        //         mask: !0,                         // 3.
        //         alpha_to_coverage_enabled: false, // 4.
        //     },
        //     cache: None, // 6.
        //     multiview: None,
        // });

        Renderer { device, queue }
    }

    pub fn render(&self, view: &TextureView) {
        let mut encoder = self.device.create_command_encoder(&Default::default());

        {
            encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLUE),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
        }

        self.queue.submit([encoder.finish()]);
    }

    pub fn device(&self) -> &wgpu::Device {
        &self.device
    }
}

// use bytemuck::{Pod, Zeroable};
// use cgmath::ortho;
// use winit::dpi::LogicalSize;

// #[repr(C)]
// #[derive(Copy, Clone, Pod, Zeroable)]
// struct RendererConfigUniform {
//     projection_matrix: [[f32; 4]; 4],
// }
//
// impl RendererConfigUniform {
//     pub fn new(size: LogicalSize<f32>) -> Self {
//         let proj = ortho(0.0, size.width, size.height, 0.0, 1.0, 0.0);
//         RendererConfigUniform {
//             projection_matrix: proj.into(),
//         }
//     }
// }
