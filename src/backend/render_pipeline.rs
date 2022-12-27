use std::borrow::Cow;
use std::mem::size_of;

use bytemuck::{cast_slice, Pod, Zeroable};
use cgmath::ortho;
use wgpu::util::{BufferInitDescriptor, DeviceExt};
use wgpu::{
    BindGroup, BindGroupDescriptor, BindGroupEntry, BindGroupLayoutDescriptor,
    BindGroupLayoutEntry, BindingType, BlendState, Buffer, BufferAddress, BufferBindingType,
    BufferDescriptor, BufferUsages, ColorTargetState, ColorWrites, CommandEncoder, Device,
    FragmentState, MultisampleState, PipelineLayoutDescriptor, PrimitiveState, PrimitiveTopology,
    Queue, RenderPassColorAttachment, RenderPassDescriptor, RenderPipelineDescriptor,
    ShaderModuleDescriptor, ShaderSource, ShaderStages, TextureFormat, TextureView,
    VertexBufferLayout, VertexState, VertexStepMode,
};

pub struct RenderPipeline {
    vbo: Buffer,
    viewport_bind_group: BindGroup,
    buffers_bind_group: BindGroup,
    inner: wgpu::RenderPipeline,
}

#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
struct Sprite {
    position: [u32; 2],
    size: [u32; 2],
    sprite_offset: [u32; 2],
    center_offset: [u32; 2],
    color: [u8; 4],
    mode: u32,
}

#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
struct ViewportUniform {
    pub proj: [[f32; 4]; 4],
}

mod shaders {
    #![allow(unused)]
    include!(concat!(env!("OUT_DIR"), "/shaders.rs"));
}

impl RenderPipeline {
    pub fn new(device: &Device, queue: &Queue, swapchain_format: TextureFormat) -> Self {
        let vbo = device.create_buffer(&BufferDescriptor {
            size: 65536,
            usage: BufferUsages::VERTEX | BufferUsages::COPY_DST,
            mapped_at_creation: false,
            label: None,
        });

        queue.write_buffer(
            &vbo,
            0,
            cast_slice(&[
                Sprite {
                    position: [100, 100],
                    size: [64, 64],
                    sprite_offset: [0, 0],
                    center_offset: [0, 0],
                    color: [255, 127, 0, 255],
                    mode: 0,
                },
                Sprite {
                    position: [200, 100],
                    size: [64, 64],
                    sprite_offset: [0, 0],
                    center_offset: [0, 0],
                    color: [255, 127, 0, 255],
                    mode: 1,
                },
            ]),
        );

        let viewport = device.create_buffer_init(&BufferInitDescriptor {
            label: None,
            contents: cast_slice(&[ViewportUniform {
                proj: ortho(0.0, 640.0, 480.0, 0.0, 1.0, 0.0).into(),
            }]),
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
        });

        let viewport_bind_group_layout =
            device.create_bind_group_layout(&BindGroupLayoutDescriptor {
                entries: &[BindGroupLayoutEntry {
                    binding: 0,
                    visibility: ShaderStages::VERTEX,
                    ty: BindingType::Buffer {
                        ty: BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }],
                label: None,
            });

        let viewport_bind_group = device.create_bind_group(&BindGroupDescriptor {
            layout: &viewport_bind_group_layout,
            entries: &[BindGroupEntry {
                binding: 0,
                resource: viewport.as_entire_binding(),
            }],
            label: None,
        });

        let mut image_buffer_data = Vec::<[u8; 4]>::with_capacity(65536);
        for y in 0u8..=255u8 {
            for x in 0u8..=255u8 {
                image_buffer_data.push([x, y, x.wrapping_mul(y), 255])
            }
        }

        let image_buffer = device.create_buffer_init(&BufferInitDescriptor {
            contents: cast_slice(&image_buffer_data),
            usage: BufferUsages::STORAGE | BufferUsages::COPY_DST,
            label: None,
        });

        let font_buffer = device.create_buffer_init(&BufferInitDescriptor {
            contents: cast_slice(&image_buffer_data),
            usage: BufferUsages::STORAGE | BufferUsages::COPY_DST,
            label: None,
        });

        let buffers_bind_group_layout =
            device.create_bind_group_layout(&BindGroupLayoutDescriptor {
                entries: &(0..2)
                    .map(|i| BindGroupLayoutEntry {
                        binding: i,
                        visibility: ShaderStages::FRAGMENT,
                        ty: BindingType::Buffer {
                            ty: BufferBindingType::Storage { read_only: true },
                            has_dynamic_offset: false,
                            min_binding_size: None,
                        },
                        count: None,
                    })
                    .collect::<Vec<_>>(),
                label: None,
            });

        let buffers_bind_group = device.create_bind_group(&BindGroupDescriptor {
            layout: &buffers_bind_group_layout,
            entries: &[
                BindGroupEntry {
                    binding: 0,
                    resource: image_buffer.as_entire_binding(),
                },
                BindGroupEntry {
                    binding: 1,
                    resource: font_buffer.as_entire_binding(),
                },
            ],
            label: None,
        });

        let pipeline_layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[&viewport_bind_group_layout, &buffers_bind_group_layout],
            push_constant_ranges: &[],
        });

        RenderPipeline {
            vbo,
            viewport_bind_group,
            buffers_bind_group,
            inner: device.create_render_pipeline(&RenderPipelineDescriptor {
                label: None,
                layout: Some(&pipeline_layout),
                primitive: PrimitiveState {
                    topology: PrimitiveTopology::TriangleStrip,
                    ..Default::default()
                },
                vertex: VertexState {
                    module: &device.create_shader_module(ShaderModuleDescriptor {
                        label: None,
                        source: ShaderSource::SpirV(Cow::from(&shaders::SHADER_VERT[..])),
                    }),
                    entry_point: "main",
                    buffers: &[VertexBufferLayout {
                        array_stride: size_of::<Sprite>() as BufferAddress,
                        step_mode: VertexStepMode::Instance,
                        attributes: &wgpu::vertex_attr_array![
                            0 => Uint32x2,
                            1 => Uint32x2,
                            2 => Uint32x2,
                            3 => Uint32x2,
                            4 => Unorm8x4,
                            5 => Uint32
                        ],
                    }],
                },
                fragment: Some(FragmentState {
                    module: &device.create_shader_module(ShaderModuleDescriptor {
                        label: None,
                        source: ShaderSource::SpirV(Cow::from(&shaders::SHADER_FRAG[..])),
                    }),
                    entry_point: "main",
                    targets: &[Some(ColorTargetState {
                        format: swapchain_format,
                        blend: Some(BlendState::REPLACE),
                        write_mask: ColorWrites::ALL,
                    })],
                }),
                depth_stencil: None,
                multisample: MultisampleState::default(),
                multiview: None,
            }),
        }
    }

    pub fn render(&self, encoder: &mut CommandEncoder, view: &TextureView) {
        let mut render_pass = encoder.begin_render_pass(&RenderPassDescriptor {
            label: None,
            color_attachments: &[Some(RenderPassColorAttachment {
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
        render_pass.set_bind_group(0, &self.viewport_bind_group, &[]);
        render_pass.set_bind_group(1, &self.buffers_bind_group, &[]);
        render_pass.set_vertex_buffer(0, self.vbo.slice(..));
        render_pass.draw(0..4, 0..2);
    }
}
