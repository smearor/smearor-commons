in vec2 v_uv;
out vec4 out_color;
uniform vec2 u_resolution;
uniform int u_count;
uniform vec3 u_blobs[32];
uniform vec3 u_base;
uniform vec3 u_peak;
void main() {
    vec2 p = v_uv * u_resolution / min(u_resolution.x, u_resolution.y);
    float field = 0.0;
    for (int i = 0; i < u_count && i < 32; i++) {
        vec2 b = u_blobs[i].xy * u_resolution / min(u_resolution.x, u_resolution.y);
        float d = distance(p, b);
        field += u_blobs[i].z / max(d * d, 1e-5);
    }
    float t = smoothstep(0.6, 1.6, field);
    float edge = smoothstep(0.9, 1.0, field) - smoothstep(1.0, 1.1, field);
    vec3 color = mix(u_base, u_peak, t) + edge * u_peak * 0.5;
    out_color = vec4(color, 1.0);
}
