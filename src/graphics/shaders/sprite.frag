#version 450 core

layout(location = 0) in vec2 uv;
layout(location = 1) in flat vec4 sprite_color;
layout(location = 2) in flat uint sprite_mode;
layout(location = 3) in vec2 sprite_uv_a;


layout(set = 1, binding = 0) uniform texture2D image_texture;
layout(set = 1, binding = 1) uniform sampler image_sampler;
layout(set = 1, binding = 2) uniform texture2D font_texture;
layout(set = 1, binding = 3) uniform sampler font_sampler;

layout(location = 0) out vec4 frag_color;

//layout(std430, set = 1, binding = 0) readonly buffer image_buff { uint image_data[]; };
//layout(std430, set = 1, binding = 1) readonly buffer font_buff { uint font_data[]; };

#define MODE_FILL 0
#define MODE_IMAGE 1
#define MODE_FRAME 2
#define MODE_TEXT 3

void main() {
    switch (sprite_mode) {
        case MODE_FILL:
        frag_color = sprite_color;
        break;

        case MODE_IMAGE:
        frag_color = textureLod(sampler2D(image_texture, image_sampler), uv, 0);
        break;

        case MODE_FRAME:
        break;

        case MODE_TEXT:
        frag_color = sprite_color;
        frag_color.a *= textureLod(sampler2D(font_texture, font_sampler), sprite_uv_a, 0).r;
        break;

        default: discard;
    }
}
