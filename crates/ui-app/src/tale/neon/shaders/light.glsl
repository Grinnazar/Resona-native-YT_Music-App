// Light on surfaces: from moving lamps, the shine of the big signs, and the air in between.
uniform sampler2DArray u_tiles;
uniform sampler2DArray u_light;
uniform sampler2D u_print, u_mirror, u_noise, u_cover, u_other;

// What the moving lamps do. The shine is added to `gloss`.
vec3 moving(vec3 at, vec3 n, vec3 v, float rough, inout vec3 gloss) {
    vec3 sum = vec3(0.0);
    float sharp = 2.0 / max(rough * rough * rough, 0.004);
    for (int i = 0; i < 8; i++) {
        vec4 a = g[30 + i * 2];
        if (a.w <= 0.0) break;
        vec3 d = a.xyz - at;
        float r2 = dot(d, d), k = max(0.0, 1.0 - r2 / (a.w * a.w));
        if (k <= 0.0) continue;
        vec3 l = d / sqrt(r2 + 1e-4);
        k *= k / (0.25 + r2);
        vec3 c = g[31 + i * 2].rgb * k;
        sum += c * (max(dot(n, l), 0.0) * 0.85 + 0.15);
        gloss += c * pow(max(dot(normalize(l + v), n), 0.0), sharp) * min(sharp * 0.12, 8.0);
    }
    return sum;
}

// Shine of the eight most important lamps of the place. `la`, `lb`: baked light of the groups here,
// so that nothing shines through walls. `lean` tells how bumps change the light.
vec3 signs(vec3 at, vec3 n, vec3 flat_n, vec3 v, float rough, vec4 la, vec4 lb, inout float lean) {
    vec3 sum = vec3(0.0), r = reflect(-v, n);
    float sharp = 2.0 / max(rough * rough * rough, 0.006), tilt = 0.0, all = 1e-4;
    for (int i = 0; i < 8; i++) {
        vec4 p = g[52 + i * 3], h = g[53 + i * 3], c = g[54 + i * 3];
        if (h.w <= 0.0) break;
        int group = int(p.w + 0.5);
        vec4 l = LAMP(group);
        float here = (group < 4 ? la[group] : lb[group - 4]);
        vec3 d = p.xyz - at;
        // The point of a long lamp that comes nearest to the mirrored look.
        float hh = dot(h.xyz, h.xyz), t = 0.0;
        if (hh > 0.01) {
            float rh = dot(r, h.xyz);
            t = clamp((dot(r, d) * rh - dot(d, h.xyz)) / max(hh - rh * rh, 1e-3), -1.0, 1.0);
        }
        vec3 to = normalize(d + h.xyz * t);
        float bright = here * luma(l.rgb);
        tilt += bright * (dot(n, to) - dot(flat_n, to));
        all += bright;
        sum += l.rgb * here * pow(max(dot(r, to), 0.0), sharp * 0.4) * min(sharp * 0.05, 3.0);
    }
    lean = clamp(1.0 + 1.6 * tilt / all, 0.25, 1.9);
    return sum;
}

vec3 air(vec3 c, vec3 at) {
    float d = distance(at, EYE), thick = mix(1.0, exp(-max(at.z, 0.0) * 0.06), 0.6);
    vec3 fog = FOG.rgb;
    if (HAZE.w > 0.0) {
        // The light of the streets rises into the haze and gets weaker on its way; the haze drifts.
        float deep = exp(-max(at.z + 26.0, 0.0) / HAZE.w), drift = texture(u_noise, at.xz * 0.005 + at.y * vec2(0.0031, 0.0019) + TIME * vec2(0.003, -0.002)).r;
        fog = fog * (0.45 + 1.1 * drift) + HAZE.rgb * deep;
        thick = 0.30 + 1.0 * deep + 0.6 * drift;
    }
    return mix(c, fog, 1.0 - exp(-FOG.w * d * thick));
}
