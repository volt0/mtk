use std::borrow::Cow;
use std::cell::RefCell;
use std::iter::once;
use std::mem::size_of;
use std::slice;

use bytemuck::cast_slice;
use image::{DynamicImage, GenericImageView};
use num_traits::ToPrimitive;
use wgpu::{Buffer, Color, Device, Extent3d, Queue, RenderPipeline, Surface, Texture};

use crate::graphics::sprite::Sprite;
use crate::gui::layout::Rect;

use super::viewport::ViewportParams;
use super::{shaders, Canvas};

pub(super) struct Renderer {
    viewport_buffer: Buffer,
    viewport_bind_group: wgpu::BindGroup,
    buffers_bind_group: wgpu::BindGroup,
    pipeline: RenderPipeline,
    font_texture: Texture,
    font_data: RefCell<Vec<u8>>,
}

impl Renderer {
    pub const VBO_STRIDE: wgpu::BufferAddress = size_of::<Sprite>() as wgpu::BufferAddress;

    pub fn new(device: &Device, queue: &Queue, swap_chain_format: wgpu::TextureFormat) -> Self {
        let viewport_bind_group_layout =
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

        let buffers_bind_group_layout =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                entries: &[
                    wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Texture {
                            multisampled: false,
                            view_dimension: wgpu::TextureViewDimension::D2,
                            sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 1,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 2,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Texture {
                            multisampled: false,
                            view_dimension: wgpu::TextureViewDimension::D2,
                            sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 3,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                        count: None,
                    },
                ],
                label: None,
            });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[&viewport_bind_group_layout, &buffers_bind_group_layout],
            push_constant_ranges: &[],
        });

        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: None,
            layout: Some(&pipeline_layout),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleStrip,
                ..Default::default()
            },
            vertex: wgpu::VertexState {
                module: &device.create_shader_module(wgpu::ShaderModuleDescriptor {
                    label: None,
                    source: wgpu::ShaderSource::SpirV(Cow::from(&shaders::SPRITE_VERT[..])),
                }),
                entry_point: "main",
                buffers: &[wgpu::VertexBufferLayout {
                    array_stride: Self::VBO_STRIDE,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &wgpu::vertex_attr_array![
                        0 => Uint32x2,
                        1 => Uint32x2,
                        2 => Float32x2,
                        3 => Float32x2,
                        4 => Unorm8x4,
                        5 => Uint32
                    ],
                }],
            },
            fragment: Some(wgpu::FragmentState {
                module: &device.create_shader_module(wgpu::ShaderModuleDescriptor {
                    label: None,
                    source: wgpu::ShaderSource::SpirV(Cow::from(&shaders::SPRITE_FRAG[..])),
                }),
                entry_point: "main",
                targets: &[Some(wgpu::ColorTargetState {
                    format: swap_chain_format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
        });

        let viewport_buffer = init_viewport_buffer(device);
        let viewport_bind_group =
            init_viewport_bind_group(device, &viewport_bind_group_layout, &viewport_buffer);

        let test_image = image::load_from_memory(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/.tmp/test.png"
        )))
        .unwrap();
        let image_texture = init_image_texture(device, &test_image);
        let font_texture = init_font_texture(device);

        let buffers_bind_group = init_buffers_bind_group(
            device,
            &buffers_bind_group_layout,
            &image_texture,
            &font_texture,
        );

        let mut font_data = Vec::<u8>::with_capacity(65536);
        unsafe {
            font_data.set_len(65536);
        }

        _load_test_image(queue, &test_image, &image_texture);

        Renderer {
            viewport_buffer,
            viewport_bind_group,
            buffers_bind_group,
            pipeline,
            font_texture,
            font_data: RefCell::new(font_data),
        }
    }

    pub fn render(
        &self,
        callback: impl FnOnce(&mut Canvas),
        surface: &Surface,
        viewport: &ViewportParams,
        device: &Device,
        queue: &Queue,
    ) {
        let frame = surface.get_current_texture().unwrap();
        {
            let view_descriptor = wgpu::TextureViewDescriptor::default();
            let view = frame.texture.create_view(&view_descriptor);

            let encoder_descriptor = wgpu::CommandEncoderDescriptor { label: None };
            let mut encoder = device.create_command_encoder(&encoder_descriptor);

            let vbo = init_vbo(device);
            let vbo_range = {
                let mut canvas = Canvas::new(self, queue);
                callback(&mut canvas);
                canvas.deploy(&vbo, queue)
            };

            self.setup_viewport(viewport, queue);
            {
                let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: None,
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &view,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(Color::BLACK),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                });

                render_pass.set_pipeline(&self.pipeline);
                render_pass.set_bind_group(0, &self.viewport_bind_group, &[]);
                render_pass.set_bind_group(1, &self.buffers_bind_group, &[]);
                render_pass.set_vertex_buffer(0, vbo.slice(..));
                render_pass.draw(0..4, vbo_range);
            }

            let command_buffer = encoder.finish();
            queue.submit(once(command_buffer));
        }
        frame.present();
    }

    pub fn update_font(&self, rect: Rect, font_data: &[u8], queue: &Queue) {
        {
            let mut i_from = 0;
            let mut i_to = 0;

            let x0 = rect.x.to_u32().unwrap();
            let x_range = x0..(x0 + rect.width);

            let y0 = rect.y.to_u32().unwrap();
            let y_range = y0..(y0 + rect.height);

            let mut font_data_buffer = self.font_data.borrow_mut();
            for _ in x_range {
                for _ in y_range.clone() {
                    font_data_buffer[i_from] = font_data[i_to];
                    i_from += 1;
                    i_to += 1
                }

                i_to += (256 - rect.width) as usize;
            }
        }

        queue.write_texture(
            wgpu::ImageCopyTexture {
                texture: &self.font_texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            cast_slice(self.font_data.borrow().as_slice()),
            wgpu::ImageDataLayout {
                offset: 0,
                bytes_per_row: Some(256),
                rows_per_image: Some(256),
            },
            self.font_texture.size(),
        );
    }

    fn setup_viewport(&self, viewport: &ViewportParams, queue: &Queue) {
        queue.write_buffer(
            &self.viewport_buffer,
            0,
            cast_slice(slice::from_ref(viewport)),
        );
    }
}

fn init_viewport_buffer(device: &Device) -> Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: size_of::<ViewportParams>() as u64,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

fn init_image_texture(device: &Device, image: &DynamicImage) -> Texture {
    let test_image_dimensions = image.dimensions();
    let image_texture_size = wgpu::Extent3d {
        width: test_image_dimensions.0,
        height: test_image_dimensions.1,
        depth_or_array_layers: 1,
    };

    device.create_texture(&wgpu::TextureDescriptor {
        size: image_texture_size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8UnormSrgb,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        label: Some("diffuse_texture"),
        view_formats: vec![].as_slice(),
    })
}

fn init_font_texture(device: &Device) -> Texture {
    let font_texture_size = wgpu::Extent3d {
        width: 256,
        height: 256,
        depth_or_array_layers: 1,
    };

    device.create_texture(&wgpu::TextureDescriptor {
        size: font_texture_size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::R8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        label: Some("font_texture"),
        view_formats: vec![].as_slice(),
    })
}

fn init_viewport_bind_group(
    device: &Device,
    layout: &wgpu::BindGroupLayout,
    buffer: &Buffer,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        layout,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: buffer.as_entire_binding(),
        }],
        label: None,
    })
}

fn init_buffers_bind_group(
    device: &Device,
    layout: &wgpu::BindGroupLayout,
    image_texture: &Texture,
    font_texture: &Texture,
) -> wgpu::BindGroup {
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

    let font_texture_view = font_texture.create_view(&wgpu::TextureViewDescriptor::default());
    let font_sampler = device.create_sampler(&wgpu::SamplerDescriptor::default());

    device.create_bind_group(&wgpu::BindGroupDescriptor {
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&image_texture_view),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::Sampler(&image_sampler),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::TextureView(&font_texture_view),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: wgpu::BindingResource::Sampler(&font_sampler),
            },
        ],
        label: None,
    })
}

fn init_vbo(device: &Device) -> Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        size: 65536,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
        label: None,
    })
}

fn _load_test_image(queue: &Queue, image: &DynamicImage, texture: &Texture) {
    let image_dimensions = image.dimensions();
    let image_texture_size = Extent3d {
        width: image_dimensions.0,
        height: image_dimensions.1,
        depth_or_array_layers: 1,
    };

    let image_rgba = image.to_rgba8();
    queue.write_texture(
        wgpu::ImageCopyTexture {
            texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        &image_rgba,
        wgpu::ImageDataLayout {
            offset: 0,
            bytes_per_row: Some(size_of::<u32>() as u32 * image_dimensions.0),
            rows_per_image: Some(image_dimensions.1),
        },
        image_texture_size,
    );
}
