in vec2 v_uv;
out vec4 out_color;
uniform vec2 u_resolution;
uniform float u_time;
uniform float u_density;
uniform float u_parallax;
uniform vec3 u_base;
uniform vec3 u_peak;
uniform vec2 u_center;
float hash21(vec2 p) {
    p = fract(p * vec2(234.34, 435.345));
    p += dot(p, p + 34.23);
    return fract(p.x * p.y);
}
float stars(vec2 p, float scale, float drift) {
    vec2 q = p * scale + vec2(u_time * drift, 0.0);
    vec2 cell = floor(q);
    vec2 f = fract(q);
    float h = hash21(cell);
    vec2 star = vec2(hash21(cell + 7.7), hash21(cell + 3.3));
    float d = length(f - star);
    float twinkle = 0.6 + 0.4 * sin(u_time * (1.0 + h * 3.0) + h * 40.0);
    return smoothstep(0.08, 0.0, d) * step(1.0 - u_density * 0.15, h) * twinkle;
}
float planet(vec2 p, vec2 c, float r) {
    return smoothstep(r, r * 0.985, length(p - c));
}
void main() {
    vec2 p = (v_uv - 0.5) * u_resolution / min(u_resolution.x, u_resolution.y);
    vec2 drift = u_center * u_parallax;
    vec3 color = u_base;
    color += planet(p + drift * 0.05, vec2(0.45, 0.25), 0.22) * u_peak * 0.35;
    color += planet(p + drift * 0.05, vec2(-0.55, -0.3), 0.12) * vec3(0.7, 0.5, 0.9) * 0.3;
    color += stars(p + drift, 18.0, 0.002) * u_peak;
    color += stars(p + drift * 0.5, 30.0, 0.004) * mix(u_peak, vec3(1.0), 0.5) * 0.7;
    color += stars(p + drift * 0.25, 48.0, 0.007) * vec3(0.8, 0.85, 1.0) * 0.45;
    float vignette = 1.0 - 0.45 * dot(p, p);
    out_color = vec4(color * vignette, 1.0);
}
