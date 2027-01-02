// The next smaller copy of a picture; the first one keeps only what shines.
uniform sampler2D u_a;
uniform vec4 own;
in vec2 v_uv;
out vec4 o_color;
vec3 at(float x, float y) {
    vec3 c = min(texture(u_a, v_uv + vec2(x, y) * own.xy).rgb, vec3(12.0));
    return own.z < 0.5 ? c / (1.0 + luma(c) * 0.3) : c;
}
void main() {
    vec3 c = (at(-1.0, -1.0) + at(1.0, -1.0) + at(-1.0, 1.0) + at(1.0, 1.0)) * 0.25;
    if (own.z > 0.5) c = c * 0.5 + (at(-2.0, 0.0) + at(2.0, 0.0) + at(0.0, -2.0) + at(0.0, 2.0)) * 0.125;
    if (own.z < 0.5) c *= smoothstep(0.85, 1.7, max(c.r, max(c.g, c.b))) * 1.2 + 0.015;
    o_color = vec4(c, 1.0);
}
