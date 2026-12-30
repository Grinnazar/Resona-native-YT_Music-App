uniform sampler2D u_noise;
in vec3 v_p;
in vec3 v_at;
flat in vec4 v_color;
flat in vec4 v_extra;
flat in int v_kind;
in float v_thin;
out vec4 o_color;

void main() {
    if (FLIP && v_at.z < FLOOR) discard;
    vec2 p = vec2(max(abs(v_p.x) - v_p.z, 0.0), v_p.y);
    float d = length(p), k = 0.0, cover = v_color.a;
    vec3 c = v_color.rgb;
    float dim = exp(-FOG.w * distance(v_at, EYE) * 0.7);
    if (v_kind == 0) {
        k = pow(max(1.0 - d, 0.0), 2.4) + 0.35 * pow(max(1.0 - d, 0.0), 8.0);
        dim = 1.0;
    } else if (v_kind == 1) {
        float w = max(1.0 - d, 0.0);
        k = pow(w, 3.0) * 0.5 + smoothstep(0.80, 0.93, w) * 1.6;
        // Smoke that drifts through the light.
        float smoke = texture(u_noise, v_at.xy * 0.05 + v_at.z * 0.07 + TIME * 0.02).r;
        k *= mix(1.0, 0.45 + 1.1 * smoke, v_extra.x);
        c = mix(c, vec3(luma(c)) * 1.5, smoothstep(0.85, 1.0, w) * 0.7) * v_thin;
        // Some get weaker on their way.
        if (v_extra.y > 0.0) k *= pow(clamp(0.5 - 0.5 * v_p.x / max(v_p.z, 1e-3), 0.0, 1.0), v_extra.y);
    } else if (v_kind == 2) {
        float w = max(1.0 - d, 0.0);
        float tail = v_p.z > 0.0 ? smoothstep(-v_p.z - 1.0, v_p.z, v_p.x) : 1.0;
        k = (pow(w, 2.0) * 0.5 + smoothstep(0.6, 0.9, w) * 2.0) * tail;
    } else if (v_kind == 3) {
        // Steam rolls: two layers of noise that move against each other.
        vec2 q = v_p.xy * 0.24 + v_extra.xy;
        float a = soft(u_noise, q + vec2(0.0, -TIME * 0.02), 2).r, b = soft(u_noise, q * 1.9 - vec2(TIME * 0.013, 0.3), 1).g;
        k = smoothstep(0.25, 1.0, (a * 0.65 + b * 0.5) * (1.0 - d * d) + 0.12) * smoothstep(1.0, 0.5, d);
        cover *= k;
    } else if (v_kind == 4 || v_kind == 9) {
        float w = v_extra.x > 0.0 ? v_extra.x : 0.05;
        float e = (d - (1.0 - w * 2.0)) / w;
        k = exp(-e * e * 2.0) + 0.25 * exp(-abs(e) * 0.7) * step(d, 1.0) * (1.0 - smoothstep(0.85, 1.0, d));
        k *= smoothstep(1.0, 0.97, d);
    } else if (v_kind == 5) {
        float ray = 0.012 / (abs(p.x * p.y) * 60.0 + 0.012) * max(1.0 - d, 0.0);
        k = pow(max(1.0 - d, 0.0), 6.0) * 1.5 + ray * (0.6 + 0.4 * sin(TIME * 3.0 + v_extra.x * 40.0));
        dim = 1.0;
    } else if (v_kind == 6) {
        k = (1.0 - abs(v_p.y)) * smoothstep(-v_p.z - 1.0, v_p.z, -v_p.x) * 0.9;
    } else if (v_kind == 7) {
        o_color = vec4(0.0, 0.0, 0.0, cover * smoothstep(1.0, 0.1, d));
        return;
    } else if (v_kind == 8) {
        float along = clamp(v_p.x / max(v_p.z, 0.001) * 0.5 + 0.5, 0.0, 1.0);
        float smoke = texture(u_noise, v_at.xz * 0.06 + v_at.y * 0.04 + TIME * 0.015).r;
        k = pow(max(1.0 - v_p.y * v_p.y, 0.0), 2.5) * pow(1.0 - along, 1.6) * smoothstep(0.0, 0.03, along) * (0.4 + 1.2 * smoke);
    }
    if (v_kind == 11) {
        if (d >= 1.0) discard;
        float up = sqrt(1.0 - d * d), in_ = smoothstep(1.0, 0.72, d) * v_thin, on = v_extra.x;
        vec3 hot = (c * (0.55 + 0.9 * up) + (vec3(0.5) + 0.6 * c) * pow(up, 4.0)) * on * 2.1;
        vec3 dull = vec3(0.030, 0.032, 0.045) * (0.4 + 0.8 * up) + vec3(0.10) * smoothstep(0.16, 0.0, abs(v_p.y - 0.45));
        o_color = vec4((hot + dull * (1.0 - min(on, 1.0))) * in_ * dim, in_);
        return;
    }
    if (v_kind == 10) {
        // A pair of eyes in the dark. extra: how far open, how wide the slit, where they look, how far apart.
        float open = v_extra.x;
        vec2 e = vec2(abs(v_p.x) - 0.52, v_p.y);
        float in_ = v_p.x < 0.0 ? 1.0 : -1.0;
        e = spin(0.22 * in_) * vec2(v_p.x + 0.52 * in_, v_p.y);
        float lid = 0.36 * open * (1.0 - pow(abs(e.x) / 0.44, 2.0));
        float body = smoothstep(0.02, -0.02, abs(e.y) - max(lid, 0.0)) * step(abs(e.x), 0.44) * step(0.02, open);
        vec2 q = e - vec2(v_extra.z * 0.12, 0.0);
        float slit = smoothstep(0.9, 1.1, length(q / vec2(0.035 + 0.13 * v_extra.y, 0.33)));
        float light = body * slit * (0.75 + 0.4 * smoothstep(0.4, 0.0, length(q)));
        float halo = exp(-dot(e, e) * 9.0) * 0.10 * open;
        o_color = vec4(c * (light + halo) * dim, body * 0.9);
        if (light + halo < 0.002 && body < 0.01) discard;
        return;
    }
    if (d >= 1.0 && v_kind != 8 || k <= 0.0) discard;
    if (v_kind == 3) o_color = vec4(c * k * dim, cover);
    else o_color = vec4(c * k * dim, cover * k);
}
