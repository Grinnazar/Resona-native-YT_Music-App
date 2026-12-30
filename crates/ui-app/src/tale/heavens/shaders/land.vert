// Covers the picture between two heights.
uniform vec4 u[32];
out vec2 v_p;
void main() {
    vec2 c = vec2(gl_VertexID & 1, gl_VertexID >> 1);
    v_p = vec2(c.x * WIDE, mix(max(u[0].x, 0.0), min(u[0].y, 1000.0), c.y));
    gl_Position = place(v_p);
}
