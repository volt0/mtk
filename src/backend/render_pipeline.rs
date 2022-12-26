use bytemuck::{cast_slice, Pod, Zeroable};
use cgmath::ortho;
use std::borrow::Cow;
use std::mem::size_of;
use wgpu::util::DeviceExt;
use wgpu::{BindGroup, Buffer, CommandEncoder, Device, Queue, TextureFormat, TextureView};

pub struct RenderPipeline {
    pub vbo: Buffer,
    pub ubo_bind_group: BindGroup,
    pub inner: wgpu::RenderPipeline,
}

#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
struct Sprite {
    pub position: [u32; 2],
    pub size: [u32; 2],
    pub sprite_offset: [u32; 2],
    pub center_offset: [u32; 2],
    // pub color: [u8; 4],
}

#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
struct UBO {
    pub proj: [[f32; 4]; 4],
}

mod shaders {
    #![allow(unused)]
    include!(concat!(env!("OUT_DIR"), "/shaders.rs"));
}

impl RenderPipeline {
    pub fn new(device: &Device, queue: &Queue, format: TextureFormat) -> Self {
        let vbo = device.create_buffer(&wgpu::BufferDescriptor {
            size: 65536,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
            label: None,
        });

        queue.write_buffer(
            &vbo,
            0,
            cast_slice(&[Sprite {
                position: [100, 100],
                size: [64, 64],
                sprite_offset: [0, 0],
                center_offset: [0, 0],
            }]),
        );

        let ubo = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: None,
            contents: cast_slice(&[UBO {
                proj: ortho(0.0, 640.0, 480.0, 0.0, 1.0, 0.0).into(),
            }]),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let ubo_bind_group_layout =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }],
                label: None,
            });

        let ubo_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            layout: &ubo_bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: ubo.as_entire_binding(),
            }],
            label: None,
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[&ubo_bind_group_layout],
            push_constant_ranges: &[],
        });

        RenderPipeline {
            vbo,
            ubo_bind_group,
            inner: device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: None,
                layout: Some(&pipeline_layout),
                primitive: wgpu::PrimitiveState {
                    topology: wgpu::PrimitiveTopology::TriangleStrip,
                    ..Default::default()
                },
                vertex: wgpu::VertexState {
                    module: &device.create_shader_module(wgpu::ShaderModuleDescriptor {
                        label: None,
                        source: wgpu::ShaderSource::SpirV(Cow::from(&shaders::SHADER_VERT[..])),
                    }),
                    entry_point: "main",
                    buffers: &[wgpu::VertexBufferLayout {
                        array_stride: size_of::<Sprite>() as wgpu::BufferAddress,
                        step_mode: wgpu::VertexStepMode::Instance,
                        attributes: &wgpu::vertex_attr_array![
                            0 => Uint32x2,
                            1 => Uint32x2,
                            2 => Uint32x2,
                            3 => Uint32x2,
                        ],
                    }],
                },
                fragment: Some(wgpu::FragmentState {
                    module: &device.create_shader_module(wgpu::ShaderModuleDescriptor {
                        label: None,
                        source: wgpu::ShaderSource::SpirV(Cow::from(&shaders::SHADER_FRAG[..])),
                    }),
                    entry_point: "main",
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
                        blend: Some(wgpu::BlendState::REPLACE),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                multiview: None,
            }),
        }
    }

    pub fn render(&self, encoder: &mut CommandEncoder, view: &TextureView) {
        let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: None,
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &view,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color {
                        r: 0.5,
                        g: 0.5,
                        b: 0.5,
                        a: 1.0,
                    }),
                    store: true,
                },
            })],
            depth_stencil_attachment: None,
        });

        render_pass.set_pipeline(&self.inner);
        render_pass.set_bind_group(0, &self.ubo_bind_group, &[]);
        // render_pass.set_bind_group(1, &buffers_bind_group, &[]);
        render_pass.set_vertex_buffer(0, self.vbo.slice(..));
        render_pass.draw(0..4, 0..1);
    }
}
