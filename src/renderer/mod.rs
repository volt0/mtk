use std::borrow::Cow;
use std::cell::RefCell;
use std::iter::once;
use std::mem::size_of;
use std::ops::Range;
use std::slice;

use bytemuck::cast_slice;
use futures_lite::future::block_on;
use image::{DynamicImage, GenericImageView};
use wgpu::{Buffer, Device, Instance, Queue, RenderPipeline, Surface, Texture, TextureFormat};
use winit::dpi::PhysicalSize;

pub use canvas::Canvas;
pub(crate) use viewport::ViewportParams;

use crate::renderer::sprite::Sprite;

mod canvas;
mod shaders;
mod sprite;
mod viewport;

pub(crate) struct Renderer {
    device: Device,
    queue: Queue,
    surface: Surface,
    surface_format: TextureFormat,

    viewport_buffer: Buffer,
    pub(crate) viewport_bind_group: wgpu::BindGroup,
    pub(crate) buffers_bind_group: wgpu::BindGroup,
    pub(crate) pipeline: RenderPipeline,
    pub(crate) vbo: Buffer,
    font_texture: Texture,
    font_data: RefCell<Vec<u8>>,
}

impl Renderer {
    pub(crate) fn new(instance: &Instance, surface: Surface) -> Self {
        let adapter_options = wgpu::RequestAdapterOptions {
            compatible_surface: None,
            // compatible_surface: Some(&surface),
            ..Default::default()
        };
        let adapter = block_on(instance.request_adapter(&adapter_options)).unwrap();
        dbg!(&adapter);

        let device_descriptor = wgpu::DeviceDescriptor::default();
        let (device, queue) = block_on(adapter.request_device(&device_descriptor, None)).unwrap();
        dbg!(&device);
        dbg!(&queue);

        let surface_caps = surface.get_capabilities(&adapter);
        dbg!(&surface_caps);
        let surface_format = surface_caps
            .formats
            .iter()
            .copied()
            .find(|f| f.is_srgb())
            .unwrap_or(surface_caps.formats[0]);
        dbg!(&surface_format);

        // =====

        let viewport_bind_group_layout = init_viewport_bind_group_layout(&device);
        let buffers_bind_group_layout = init_buffers_bind_group_layout(&device);

        let pipeline = init_pipeline(
            &device,
            &viewport_bind_group_layout,
            &buffers_bind_group_layout,
            surface_format,
        );

        let viewport_buffer = init_viewport_buffer(&device);
        let viewport_bind_group =
            init_viewport_bind_group(&device, &viewport_bind_group_layout, &viewport_buffer);

        let vbo = init_vbo(&device, 65536);

        let test_image = image::load_from_memory(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/.tmp/test.png"
        )))
        .unwrap();

        let image_texture = init_image_texture(&device, &test_image);
        let font_texture = init_font_texture(&device);

        let buffers_bind_group = init_buffers_bind_group(
            &device,
            &buffers_bind_group_layout,
            &image_texture,
            &font_texture,
        );

        _load_test_image(&queue, &test_image, &image_texture);
        
        // panic!();

        Renderer {
            device,
            queue,
            surface,
            surface_format,
            viewport_buffer,
            viewport_bind_group,
            buffers_bind_group,
            pipeline,
            vbo,
            font_texture,
            font_data: RefCell::new(_init_font_data_buffer()),
        }
    }

    pub fn configure_surface(&self, size: PhysicalSize<u32>) {
        self.surface.configure(
            &self.device,
            &wgpu::SurfaceConfiguration {
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                format: self.surface_format,
                width: size.width,
                height: size.height,
                present_mode: wgpu::PresentMode::Mailbox,
                alpha_mode: wgpu::CompositeAlphaMode::Auto,
                view_formats: vec![],
            },
        );
    }

    pub fn render(&self, callback: impl FnOnce(&mut Canvas), viewport: &ViewportParams) {
        let frame = self.surface.get_current_texture().unwrap();
        {
            let view_descriptor = wgpu::TextureViewDescriptor::default();
            let view = frame.texture.create_view(&view_descriptor);

            let encoder_descriptor = wgpu::CommandEncoderDescriptor { label: None };
            let mut encoder = self.device.create_command_encoder(&encoder_descriptor);

            self.setup_viewport(viewport);
            {
                let render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: None,
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &view,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                });

                let mut canvas = Canvas::new(self, render_pass);
                callback(&mut canvas);
            }

            let command_buffer = encoder.finish();
            self.queue.submit(once(command_buffer));
        }
        frame.present();
    }

    pub fn update_font(
        &self,
        x_range: Range<u32>,
        y_range: Range<u32>,
        font_data: &[u8],
        queue: &Queue,
    ) {
        {
            let row_stride = 256 - x_range.len();

            let mut font_data_buffer = self.font_data.borrow_mut();
            let mut i_from = 0;
            let mut i_to = 0;
            for _ in x_range {
                for _ in y_range.clone() {
                    font_data_buffer[i_to] = font_data[i_from];
                    i_from += 1;
                    i_to += 1
                }
                i_to += row_stride;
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

    fn setup_viewport(&self, viewport: &ViewportParams) {
        self.queue.write_buffer(
            &self.viewport_buffer,
            0,
            cast_slice(slice::from_ref(viewport)),
        );
    }
}

const VBO_STRIDE: wgpu::BufferAddress = size_of::<Sprite>() as wgpu::BufferAddress;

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

fn init_viewport_bind_group_layout(device: &Device) -> wgpu::BindGroupLayout {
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

fn init_buffers_bind_group_layout(device: &Device) -> wgpu::BindGroupLayout {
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

fn init_pipeline(
    device: &Device,
    viewport_bind_group_layout: &wgpu::BindGroupLayout,
    buffers_bind_group_layout: &wgpu::BindGroupLayout,
    swap_chain_format: wgpu::TextureFormat,
) -> RenderPipeline {
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: None,
        bind_group_layouts: &[&viewport_bind_group_layout, &buffers_bind_group_layout],
        push_constant_ranges: &[],
    });

    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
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
                array_stride: VBO_STRIDE,
                step_mode: wgpu::VertexStepMode::Instance,
                attributes: &wgpu::vertex_attr_array![
                    0 => Float32x2,
                    1 => Float32x2,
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
    })
}

fn init_vbo(device: &Device, size: wgpu::BufferAddress) -> Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        size,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
        label: None,
    })
}

fn _load_test_image(queue: &Queue, image: &DynamicImage, texture: &Texture) {
    let image_dimensions = image.dimensions();
    let image_texture_size = wgpu::Extent3d {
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

fn _init_font_data_buffer() -> Vec<u8> {
    let mut font_data = Vec::<u8>::with_capacity(65536);
    unsafe {
        font_data.set_len(65536);
    }
    font_data
}
