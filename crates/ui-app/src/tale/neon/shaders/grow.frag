uniform sampler2D u_mirror;
uniform vec4 own;
in vec2 v_uv;
out vec4 o_color;

vec3 at(float x, float y) { return texture(u_mirror, v_uv + vec2(x, y) * own.xy).rgb; }

void main() {
    vec3 c = at(0.0, 0.0) * 4.0 + (at(-1.0, 0.0) + at(1.0, 0.0) + at(0.0, -1.0) + at(0.0, 1.0)) * 2.0 + at(-1.0, -1.0) + at(1.0, -1.0) + at(-1.0, 1.0) + at(1.0, 1.0);
    o_color = vec4(c / 16.0 * mix(1.0, 0.82, own.z / 6.0), 1.0);
}
