in vec2 v_uv;
out vec4 out_color;
uniform sampler2D u_state;
uniform vec2 u_texel;
uniform vec3 u_base;
uniform vec3 u_peak;
uniform float u_time;
void main() {
    float h = texture(u_state, v_uv).r;
    float hx = texture(u_state, v_uv + vec2(u_texel.x, 0.0)).r - texture(u_state, v_uv - vec2(u_texel.x, 0.0)).r;
    float hy = texture(u_state, v_uv + vec2(0.0, u_texel.y)).r - texture(u_state, v_uv - vec2(0.0, u_texel.y)).r;
    vec3 n = normalize(vec3(-hx * 40.0, -hy * 40.0, 1.0));
    vec3 light_dir = normalize(vec3(0.4, 0.5, 0.75));
    float diffuse = max(dot(n, light_dir), 0.0);
    float spec = pow(max(dot(reflect(-light_dir, n), vec3(0.0, 0.0, 1.0)), 0.0), 32.0);
    vec3 bg = mix(u_base * 0.6, u_base, v_uv.y + 0.15 * sin(u_time * 0.2 + v_uv.x * 3.0));
    vec3 color = bg + diffuse * u_peak * 0.35 + spec * u_peak * 0.6 + h * 0.08;
    out_color = vec4(color, 1.0);
}
