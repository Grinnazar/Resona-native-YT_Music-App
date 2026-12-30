// The next smaller copy of a picture; the first one keeps only what shines.
uniform sampler2D u_mirror;
uniform vec4 own;
in vec2 v_uv;
out vec4 o_color;

vec3 at(float x, float y) {
    vec3 c = min(texture(u_mirror, v_uv + vec2(x, y) * own.xy).rgb, vec3(12.0));
    // One glittering dot must not light up the whole street.
    return own.z < 0.5 ? c / (1.0 + luma(c) * 0.35) : c;
}

void main() {
    vec3 c = at(0.0, 0.0) * 0.125 + (at(-1.0, -1.0) + at(1.0, -1.0) + at(-1.0, 1.0) + at(1.0, 1.0)) * 0.125
        + (at(-2.0, 0.0) + at(2.0, 0.0) + at(0.0, -2.0) + at(0.0, 2.0)) * 0.0625 + (at(-2.0, -2.0) + at(2.0, -2.0) + at(-2.0, 2.0) + at(2.0, 2.0)) * 0.03125;
    if (own.z < 0.5) {
        float l = luma(c);
        c *= smoothstep(0.25, 1.1, l) * 1.15 + 0.02;
    }
    o_color = vec4(c, 1.0);
}
