#version 450 core

layout(location = 0) in vec2 uv;
layout(location = 1) in flat uvec2 sprite_texture_offset;
layout(location = 2) in flat uvec2 sprite_center_offset;
layout(location = 3) in flat vec4 sprite_color;
layout(location = 4) in flat uint sprite_mode;

layout(location = 0) out vec4 frag_color;

void main() {
    uvec2 offset = uvec2(uv);
    frag_color = vec4(offset.xy / 255., 0.0, 1.0);
//    frag_color = sprite_color;
}

//struct Tile {
//    uint glyph;
//    uint brush;
//};
//
//layout(std430, set = 1, binding = 0) readonly buffer surface_buff { Tile surface[]; };
//layout(std430, set = 1, binding = 1) readonly buffer palette_buff { uint palette[]; };
//
//void main() {
//    uvec2 frag_offset = uvec2(frag_offset);
//    uvec2 tile_pos = frag_offset >> 3;
//    uvec2 tile_rem = frag_offset & 7u;
//
//    uint tile_id = tile_pos.x + (tile_pos.y * sfc_row_stride);
//    Tile tile = surface[tile_id];
//    uint tile_fg_brush_id = tile.brush & 255u;
//    uint tile_bg_brush_id = tile.brush >> 8;
//
//    vec3 fg_color = unpackUnorm4x8(palette[tile_fg_brush_id]).rgb;
//    frag_color = vec4(fg_color, 1.0);
//}
