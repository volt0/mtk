#version 450 core

layout(location = 0) in vec2 position;
layout(location = 1) in vec2 size;
layout(location = 2) in vec2 texture_uv;
layout(location = 3) in vec2 aux_uv;
layout(location = 4) in vec4 color;
layout(location = 5) in uint mode;

layout(set = 0, binding = 0) uniform viewport {
    mat4 projection;
};

layout(location = 0) out vec2 uv;
layout(location = 1) out flat vec4 sprite_color;
layout(location = 2) out flat uint sprite_mode;
layout(location = 3) out vec2 sprite_uv;

const uvec2[4] TRIANGLE_POS = uvec2[](
    uvec2(0, 0),
    uvec2(0, 1),
    uvec2(1, 0),
    uvec2(1, 1)
);

void main() {
    uv = TRIANGLE_POS[gl_VertexIndex];
    sprite_color = color;
    sprite_mode = mode;
    gl_Position = projection * vec4(position + (size * uv), 0.0, 1.0);

    if (sprite_mode == 3) {
        sprite_uv = (texture_uv * (1 - uv)) + (aux_uv * uv);
    }
}
