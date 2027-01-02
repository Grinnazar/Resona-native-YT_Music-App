// Light in the air, turned to the camera.
uniform sampler2D u_data;
uniform int u_base;
out vec2 v_p;
out vec2 v_long;
flat out vec4 v_color;
flat out float v_kind;
vec4 row(int i) { return texelFetch(u_data, ivec2(i & 255, i >> 8), 0); }
void main() {
    int at = u_base + gl_InstanceID * 3;
    vec4 a = row(at), b = row(at + 1);
    vec2 p = vec2(gl_VertexID & 1, gl_VertexID >> 1) * 2.0 - 1.0;
    vec3 way = b.xyz - a.xyz, see = normalize(EYE - a.xyz);
    float far_ = length(way);
    vec3 x = far_ > 1e-4 ? way / far_ : RIGHT.xyz, y = normalize(cross(see, x) + vec3(0.0, 1e-5, 0.0));
    if (far_ <= 1e-4) y = UP.xyz;
    vec3 w = (p.x < 0.0 ? a.xyz : b.xyz) + (x * p.x + y * p.y) * a.w;
    v_p = p;
    v_long = vec2(p.x * (far_ * 0.5 + a.w), far_ * 0.5);
    if (int(b.w + 0.5) == 4) w = (p.x < 0.0 ? a.xyz + y * p.y * a.w * 0.35 : b.xyz + y * p.y * a.w);
    v_color = row(at + 2);
    v_kind = b.w;
    gl_Position = view(w);
}
