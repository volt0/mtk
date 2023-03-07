use std::mem::size_of;
use wgpu::{Device, Queue, Texture, TextureDimension, TextureFormat, TextureUsages};

pub struct RenderCache {
    image_texture: Texture,
}

impl RenderCache {
    pub fn new(device: &Device, queue: &Queue) -> Self {
        let test_image_bytes = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/tmp/test.png"));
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
                bytes_per_row: std::num::NonZeroU32::new(
                    size_of::<u32>() as u32 * test_image_dimensions.0,
                ),
                rows_per_image: std::num::NonZeroU32::new(test_image_dimensions.1),
            },
            image_texture_size,
        );

        RenderCache { image_texture }
    }
}
