#version 450 core

layout(location = 0) in vec2 uv;
layout(location = 1) in flat uvec2 sprite_texture_offset;
layout(location = 2) in flat uvec2 sprite_center_offset;
layout(location = 3) in flat vec4 sprite_color;
layout(location = 4) in flat uint sprite_mode;

layout(location = 0) out vec4 frag_color;

layout(std430, set = 1, binding = 0) readonly buffer image_buff { uint image_data[]; };
layout(std430, set = 1, binding = 1) readonly buffer font_buff { uint font_data[]; };

const uint texture_stride = 8;

#define MODE_FILL 0
#define MODE_IMAGE 1
#define MODE_FRAME 2
#define MODE_TEXT 3

void main() {
    uvec2 uv = uvec2(uv);

    switch (sprite_mode) {
        case MODE_FILL:
        frag_color = sprite_color;
        break;

        case MODE_IMAGE:
        uint buff_offset = uv.x + (uv.y << texture_stride);
        frag_color = unpackUnorm4x8(image_data[buff_offset]);
        break;

        case MODE_FRAME:
        break;

        case MODE_TEXT:
        break;

        default: discard;
    }
}
