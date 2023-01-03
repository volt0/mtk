use std::mem::size_of;

use bytemuck::{cast_slice, Pod, Zeroable};
use wgpu::{Buffer, BufferAddress, BufferDescriptor, BufferSlice, BufferUsages, Device, Queue};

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

pub struct Renderer {
    vbo: Buffer,
}

impl Renderer {
    pub const VBO_STRIDE: BufferAddress = size_of::<Sprite>() as BufferAddress;

    pub fn new(device: &Device, queue: &Queue) -> Self {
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
                    size: [200, 200],
                    sprite_offset: [0, 0],
                    center_offset: [0, 0],
                    color: [255, 127, 0, 255],
                    mode: 1,
                },
                Sprite {
                    position: [400, 100],
                    size: [200, 200],
                    sprite_offset: [0, 0],
                    center_offset: [0, 0],
                    color: [0, 127, 255, 255],
                    mode: 3,
                },
            ]),
        );

        Self { vbo }
    }

    pub fn vbo(&self) -> BufferSlice {
        self.vbo.slice(..)
    }
}
