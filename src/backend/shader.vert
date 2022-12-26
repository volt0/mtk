#version 450 core

layout(location = 0) in uvec2 position;
layout(location = 1) in uvec2 size;
layout(location = 2) in uvec2 texture_offset;
layout(location = 3) in uvec2 center_offset;

//layout(location = 0) out vec2 offset;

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
    vec2 offset = size * TRIANGLE_POS[gl_VertexIndex];
    gl_Position = projection * vec4(position + offset, 0.0, 1.0);

    if (gl_VertexIndex == 0) {
    }
}

//layout(location = 0) in uvec2 position;
//layout(location = 1) in uvec2 size;
//layout(location = 2) in uint offset;
//layout(location = 3) in uint row_stride;
//layout(location = 4) in uint palette_offset;
//layout(location = 5) in uint font_offset;
//
//layout(location = 0) out vec2 frag_offset;
//layout(location = 1) out flat uint sfc_offset;
//layout(location = 2) out flat uint sfc_row_stride;
//layout(location = 3) out flat uint sfc_palette_offset;
//layout(location = 4) out flat uint sfc_font_offset;
//
//layout (set = 0, binding = 0) uniform viewport_ubo {
//    mat4 proj;
//};
//
//const uvec2 tile_dim = uvec2(8, 8);
//
//void main() {
//    vec2 abs_size = size * tile_dim;
//    vec2 uv = vec2(
//        bool(gl_VertexIndex & 1u) ? 1. : 0.,
//        bool((gl_VertexIndex >> 1) & 1u) ? 1. : 0.
//    );
//
//    frag_offset = uv * abs_size;
//    gl_Position = proj * vec4(position + frag_offset, 0.0, 1.0);
//
//    if (gl_VertexIndex == 0) {
//        sfc_offset = offset;
//        sfc_row_stride = row_stride;
//        sfc_palette_offset = palette_offset;
//        sfc_font_offset = font_offset;
//    }
//}
