#version 450 core

layout(location = 0) in uvec2 position;
layout(location = 1) in uvec2 size;
layout(location = 2) in vec2 texture_offset;
layout(location = 3) in vec2 center_offset;
layout(location = 4) in vec4 color;
layout(location = 5) in uint mode;

layout(set = 0, binding = 0) uniform viewport {
    mat4 projection;
};

layout(location = 0) out vec2 uv;
layout(location = 1) out flat vec4 sprite_color;
layout(location = 2) out flat uint sprite_mode;
layout(location = 3) out vec2 sprite_uv_a;

const uvec2[4] TRIANGLE_POS = uvec2[](
    uvec2(0, 0),
    uvec2(0, 1),
    uvec2(1, 0),
    uvec2(1, 1)
);

void main() {
    vec2 local_uv = TRIANGLE_POS[gl_VertexIndex];
    uv = local_uv;
    gl_Position = projection * vec4(position + (size * local_uv), 0.0, 1.0);
    sprite_color = color;
    sprite_mode = mode;

    sprite_uv_a = (texture_offset * local_uv) + (center_offset * (1 - local_uv));
}
