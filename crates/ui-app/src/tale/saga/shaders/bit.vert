// Shreds of paper that tumble through the air.
uniform sampler2D u_data;
uniform int u_base;
out vec2 v_p;
out vec3 v_at, v_normal;
flat out vec4 v_color;
flat out vec2 v_kind;
vec4 row(int i) { return texelFetch(u_data, ivec2(i & 255, i >> 8), 0); }
void main() {
    int at = u_base + gl_InstanceID * 3;
    vec4 a = row(at), b = row(at + 1), c = row(at + 2);
    vec2 p = vec2(gl_VertexID & 1, gl_VertexID >> 1) * 2.0 - 1.0;
    float cx = cos(b.x), sx = sin(b.x), cy = cos(b.y), sy = sin(b.y);
    vec3 x = vec3(cx, sx, 0.0), y = vec3(-sx * cy, cx * cy, sy) * (b.z > 4.5 ? 0.05 : 1.0);
    v_p = p;
    v_at = a.xyz + (x * p.x + y * p.y) * a.w;
    v_normal = cross(x, y);
    v_color = vec4(lin(c.rgb), c.a);
    v_kind = b.zw;
    gl_Position = view(v_at);
}
