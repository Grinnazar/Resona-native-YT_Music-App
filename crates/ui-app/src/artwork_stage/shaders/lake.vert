layout(location = 0) in vec3 a_pos;
out vec3 v_wp;
void main() {
    vec3 p = a_pos;
    float swell = textureLod(u_noise2, p.xz * 0.0038 + vec2(U_TIME * 0.0035, -U_TIME * 0.002), 2.0).r - 0.5;
    p.y += swell * (0.9 + 0.7 * U_AUDIO.y) * smoothstep(38.0, 90.0, p.z);
    for (int i = 0; i < 4; i++) {
        vec4 r = G[20 + i];
        float d = length(p.xz - r.xy) - r.z;
        p.y += exp(-d * d / (6.0 + r.z * 0.35)) * r.w * 0.8;
    }
    v_wp = p;
    gl_Position = project(p);
}
