in vec2 v_uv;
out vec4 out_color;
uniform sampler2D u_state;
uniform vec2 u_texel;
uniform float u_damping;
uniform int u_drop_count;
uniform vec3 u_drops[16];
void main() {
    vec4 c = texture(u_state, v_uv);
    float h = c.r;
    float prev = c.g;
    float sum = texture(u_state, v_uv + vec2(u_texel.x, 0.0)).r
              + texture(u_state, v_uv - vec2(u_texel.x, 0.0)).r
              + texture(u_state, v_uv + vec2(0.0, u_texel.y)).r
              + texture(u_state, v_uv - vec2(0.0, u_texel.y)).r;
    float next = (sum * 0.5 - prev) * u_damping;
    for (int i = 0; i < u_drop_count && i < 16; i++) {
        vec2 d = v_uv - u_drops[i].xy;
        next += u_drops[i].z * exp(-dot(d, d) * 4096.0);
    }
    out_color = vec4(next, h, 0.0, 1.0);
}
