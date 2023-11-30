use std::borrow::Cow;
use std::mem::size_of;

use bytemuck::{cast_slice, Pod, Zeroable};
use cgmath::ortho;
use wgpu::util::{BufferInitDescriptor, DeviceExt};
use wgpu::{BindGroup, BindGroupDescriptor, BindGroupEntry, BindGroupLayoutDescriptor, BindGroupLayoutEntry, BindingType, BlendState, BufferBindingType, BufferSlice, BufferUsages, ColorTargetState, ColorWrites, CommandEncoder, Device, FragmentState, MultisampleState, PipelineLayoutDescriptor, PrimitiveState, PrimitiveTopology, Queue, RenderPassColorAttachment, RenderPassDescriptor, RenderPipelineDescriptor, SamplerBindingType, ShaderModuleDescriptor, ShaderSource, ShaderStages, StoreOp, TextureDimension, TextureFormat, TextureSampleType, TextureUsages, TextureView, TextureViewDimension, VertexBufferLayout, VertexState, VertexStepMode};

use super::renderer::Renderer;

pub struct RenderPipeline {
    viewport_bind_group: BindGroup,
    buffers_bind_group: BindGroup,
    inner: wgpu::RenderPipeline,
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
    pub fn new(device: &Device, queue: &Queue, swap_chain_format: TextureFormat) -> Self {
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

        // ========================================================================================

        let mut font_data = Vec::<u8>::with_capacity(65536);
        for y in 0u8..=255u8 {
            for x in 0u8..=255u8 {
                font_data.push(x.wrapping_mul(y))
            }
        }

        let font_texture_size = wgpu::Extent3d {
            width: 256,
            height: 256,
            depth_or_array_layers: 1,
        };

        let font_texture = device.create_texture(&wgpu::TextureDescriptor {
            size: font_texture_size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: TextureFormat::R8Unorm,
            usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
            label: Some("font_texture"),
            view_formats: vec![].as_slice(),
        });

        queue.write_texture(
            wgpu::ImageCopyTexture {
                texture: &font_texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            cast_slice(&font_data),
            wgpu::ImageDataLayout {
                offset: 0,
                bytes_per_row: Some(256),
                rows_per_image: Some(256),
            },
            font_texture_size,
        );

        let font_texture_view = font_texture.create_view(&wgpu::TextureViewDescriptor::default());

        let font_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            ..Default::default()
        });

        // ========================================================================================

        let test_image_bytes = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/.tmp/test.png"));
        let test_image = image::load_from_memory(test_image_bytes).unwrap();
        let test_image_rgba = test_image.to_rgba8();

        use image::GenericImageView;
        let test_image_dimensions = test_image.dimensions();

        let image_texture_size = wgpu::Extent3d {
            width: test_image_dimensions.0,
            height: test_image_dimensions.1,
            depth_or_array_layers: 1,
        };

        let image_texture = device.create_texture(&wgpu::TextureDescriptor {
            size: image_texture_size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: TextureFormat::Rgba8UnormSrgb,
            usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
            label: Some("diffuse_texture"),
            view_formats: vec![].as_slice(),
        });

        queue.write_texture(
            wgpu::ImageCopyTexture {
                texture: &image_texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &test_image_rgba,
            wgpu::ImageDataLayout {
                offset: 0,
                bytes_per_row: Some(size_of::<u32>() as u32 * test_image_dimensions.0),
                rows_per_image: Some(test_image_dimensions.1),
            },
            image_texture_size,
        );

        let image_texture_view = image_texture.create_view(&wgpu::TextureViewDescriptor::default());

        let image_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Nearest,
            mipmap_filter: wgpu::FilterMode::Nearest,
            ..Default::default()
        });

        // ========================================================================================

        let buffers_bind_group_layout =
            device.create_bind_group_layout(&BindGroupLayoutDescriptor {
                entries: &[
                    BindGroupLayoutEntry {
                        binding: 0,
                        visibility: ShaderStages::FRAGMENT,
                        ty: BindingType::Texture {
                            multisampled: false,
                            view_dimension: TextureViewDimension::D2,
                            sample_type: TextureSampleType::Float { filterable: true },
                        },
                        count: None,
                    },
                    BindGroupLayoutEntry {
                        binding: 1,
                        visibility: ShaderStages::FRAGMENT,
                        ty: BindingType::Sampler(SamplerBindingType::Filtering),
                        count: None,
                    },
                    BindGroupLayoutEntry {
                        binding: 2,
                        visibility: ShaderStages::FRAGMENT,
                        ty: BindingType::Texture {
                            multisampled: false,
                            view_dimension: TextureViewDimension::D2,
                            sample_type: TextureSampleType::Float { filterable: true },
                        },
                        count: None,
                    },
                    BindGroupLayoutEntry {
                        binding: 3,
                        visibility: ShaderStages::FRAGMENT,
                        ty: BindingType::Sampler(SamplerBindingType::Filtering),
                        count: None,
                    },
                ],
                label: None,
            });

        let buffers_bind_group = device.create_bind_group(&BindGroupDescriptor {
            layout: &buffers_bind_group_layout,
            entries: &[
                BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&image_texture_view),
                },
                BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&image_sampler),
                },
                BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(&font_texture_view),
                },
                BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::Sampler(&font_sampler),
                },
            ],
            label: None,
        });

        let pipeline_layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[&viewport_bind_group_layout, &buffers_bind_group_layout],
            push_constant_ranges: &[],
        });

        let vbo_stride = Renderer::VBO_STRIDE;

        RenderPipeline {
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
                        array_stride: vbo_stride,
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
                        format: swap_chain_format,
                        blend: Some(BlendState::ALPHA_BLENDING),
                        write_mask: ColorWrites::ALL,
                    })],
                }),
                depth_stencil: None,
                multisample: MultisampleState::default(),
                multiview: None,
            }),
        }
    }

    pub fn render(
        &self,
        encoder: &mut CommandEncoder,
        surface_view: &TextureView,
        vbo: BufferSlice,
    ) {
        let mut render_pass = encoder.begin_render_pass(&RenderPassDescriptor {
            label: None,
            color_attachments: &[Some(RenderPassColorAttachment {
                view: &surface_view,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color {
                        r: 0.5,
                        g: 0.5,
                        b: 0.5,
                        a: 1.0,
                    }),
                    store: StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
        });

        render_pass.set_pipeline(&self.inner);
        render_pass.set_bind_group(0, &self.viewport_bind_group, &[]);
        render_pass.set_bind_group(1, &self.buffers_bind_group, &[]);
        render_pass.set_vertex_buffer(0, vbo);
        render_pass.draw(0..4, 0..3);
    }
}
