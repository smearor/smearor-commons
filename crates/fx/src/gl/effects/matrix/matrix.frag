in vec2 v_uv;
out vec4 out_color;
uniform sampler2D u_atlas;
uniform vec2 u_atlas_cells;
uniform vec2 u_cell_count;
uniform float u_time;
uniform float u_speed;
uniform vec3 u_base;
uniform vec3 u_peak;
float hash(vec2 p) {
    return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453);
}
void main() {
    vec2 cell = vec2(floor(v_uv.x * u_cell_count.x), floor(v_uv.y * u_cell_count.y));
    vec2 inner = fract(v_uv * u_cell_count);
    float col_seed = hash(vec2(cell.x, 0.0));
    float speed = u_speed * (0.4 + 0.6 * col_seed);
    float trail = fract(v_uv.y - u_time * speed + col_seed * 7.0);
    float glyph_row = floor(u_time * speed * u_cell_count.y - v_uv.y * u_cell_count.y);
    float glyph = hash(vec2(cell.x, glyph_row));
    float glyph_count = u_atlas_cells.x * u_atlas_cells.y;
    float glyph_index = floor(glyph * glyph_count);
    vec2 atlas_index = vec2(mod(glyph_index, u_atlas_cells.x), floor(glyph_index / u_atlas_cells.x));
    vec2 a_uv = (atlas_index + inner) / u_atlas_cells;
    float mask = texture(u_atlas, a_uv).r;
    float head = smoothstep(0.97, 1.0, trail) * 1.3;
    float body = (1.0 - trail) * (1.0 - trail) * 0.9;
    vec3 color = u_base + u_peak * mask * min(head + body, 1.4);
    out_color = vec4(color, 1.0);
}
