in vec2 v_uv;
out vec4 frag;
uniform sampler2D u_src;
void main() {
    vec2 t = 1.0 / vec2(textureSize(u_src, 0));
    vec3 c = texture(u_src, v_uv).rgb * 4.0;
    c += (texture(u_src, v_uv + vec2(t.x, 0.0)).rgb + texture(u_src, v_uv - vec2(t.x, 0.0)).rgb
        + texture(u_src, v_uv + vec2(0.0, t.y)).rgb + texture(u_src, v_uv - vec2(0.0, t.y)).rgb) * 2.0;
    c += texture(u_src, v_uv + t).rgb + texture(u_src, v_uv - t).rgb
        + texture(u_src, v_uv + vec2(t.x, -t.y)).rgb + texture(u_src, v_uv + vec2(-t.x, t.y)).rgb;
    frag = vec4(c / 16.0 * 0.82, 1.0);
}
