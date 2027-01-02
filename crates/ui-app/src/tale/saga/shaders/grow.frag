uniform sampler2D u_a;
uniform vec4 own;
in vec2 v_uv;
out vec4 o_color;
vec3 at(float x, float y) { return texture(u_a, v_uv + vec2(x, y) * own.xy).rgb; }
void main() {
    // Between four texels each: together the same nine.
    vec3 c = (at(-0.5, -0.5) + at(0.5, -0.5) + at(-0.5, 0.5) + at(0.5, 0.5)) * 4.0;
    o_color = vec4(c / 16.0 * mix(1.0, 0.82, own.z / 6.0), 1.0);
}
