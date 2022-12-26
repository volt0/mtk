#version 450 core

layout(location = 0) in uvec2 position;
layout(location = 1) in uvec2 size;
layout(location = 2) in uvec2 texture_offset;
layout(location = 3) in uvec2 center_offset;
layout(location = 4) in vec4 color;
layout(location = 5) in uint mode;

layout(location = 0) out vec2 uv;
layout(location = 1) out flat uvec2 sprite_texture_offset;
layout(location = 2) out flat uvec2 sprite_center_offset;
layout(location = 3) out flat vec4 sprite_color;
layout(location = 4) out flat uint sprite_mode;


layout (set = 0, binding = 0) uniform viewport {
    mat4 projection;
};

const uvec2[4] TRIANGLE_POS = uvec2[](
    uvec2(0, 0),
    uvec2(0, 1),
    uvec2(1, 0),
    uvec2(1, 1)
);

void main() {
    uv = size * TRIANGLE_POS[gl_VertexIndex];
    gl_Position = projection * vec4(position + uv, 0.0, 1.0);

    sprite_texture_offset = texture_offset;
    sprite_center_offset = center_offset;
    sprite_color = color;
    sprite_mode = mode;
}
