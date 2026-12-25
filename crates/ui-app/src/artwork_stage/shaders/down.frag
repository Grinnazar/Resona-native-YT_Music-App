// 13-tap downsample with a soft highlight clamp (keeps single hot pixels from strobing).
in vec2 v_uv;
out vec4 frag;
uniform sampler2D u_src;
vec3 s(vec2 o) { return min(texture(u_src, v_uv + o).rgb, vec3(24.0)); }
void main() {
    vec2 t = 1.0 / vec2(textureSize(u_src, 0));
    vec3 c = s(vec2(0.0)) * 0.125;
    c += (s(vec2(-t.x, t.y)) + s(t) + s(-t) + s(vec2(t.x, -t.y))) * 0.125;
    vec2 d = t * 2.0;
    c += (s(vec2(0.0, d.y)) + s(vec2(0.0, -d.y)) + s(vec2(d.x, 0.0)) + s(vec2(-d.x, 0.0))) * 0.0625;
    c += (s(vec2(-d.x, d.y)) + s(d) + s(-d) + s(vec2(d.x, -d.y))) * 0.03125;
    frag = vec4(max(c, vec3(0.0)), 1.0);
}
