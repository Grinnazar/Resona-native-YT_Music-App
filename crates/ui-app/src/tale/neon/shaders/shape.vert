// Only where a place is, so that what is hidden is never painted.
in vec4 a_0, a_1;
uniform vec4 own[2];
flat out int v_kind;
invariant gl_Position;

void main() {
    vec3 at = own[0].xyz + a_0.xyz * own[1].xyz;
    v_kind = int(a_1.w + 0.5);
    gl_Position = place(at);
}
