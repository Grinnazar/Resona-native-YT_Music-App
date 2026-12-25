// Hair strands (Kajiya-Kay) and thin membranes (dragon wings, banners).
centroid in vec3 v_wp;
centroid in vec4 v_t;
centroid in vec4 v_c;
out vec4 frag;

void hair_light(inout vec3 c, vec3 T, vec3 V, vec3 L, vec3 col, vec3 alb) {
    float tl = dot(T, L), tv = dot(T, V);
    float sl = sqrt(max(1.0 - tl * tl, 0.0)), sv = sqrt(max(1.0 - tv * tv, 0.0));
    float spec = pow(max(sl * sv - tl * tv, 0.0), 28.0);
    float through = pow(sat(-dot(L, V)), 2.0);
    c += col * (alb * sl * 0.7 + spec * (0.05 + alb * 1.4) + (alb * 2.4 + 0.012) * through * sl);
}

void main() {
    vec3 V = U_CAM - v_wp;
    float dist = length(V);
    V /= dist;
    vec3 alb = v_c.rgb;
    vec3 c;
    if (v_t.w < 0.5) {
        vec3 T = normalize(v_t.xyz);
        alb *= 0.55 + 0.45 * (1.0 - v_c.a * v_c.a);
        c = alb * (U_ZENITH * 1.4 + U_FOG_COOL * 0.35);
        float lk = lake_level();
        hair_light(c, T, V, normalize(vec3(-v_wp.x * 0.25, -2.2, 26.0)), LAVA_LIGHT * lk * 1.1, alb);
        hair_light(c, T, V, normalize(U_CRATER - v_wp), crater_light() * 0.7, alb);
        hair_light(c, T, V, U_MOON_DIR, U_MOON_COL * 0.9, alb);
        hair_light(c, T, V, cover_dir(v_wp), cover_light() * 0.9, alb);
        hair_light(c, T, V, foot_dir(v_wp), foot_light() * 0.7, alb);
        for (int i = 0; i < 3; i++) {
            if (G[16 + i].w > 0.01) hair_light(c, T, V, normalize(G[16 + i].xyz - v_wp), U_BOLT_COL * G[16 + i].w * 0.8, alb);
        }
        for (int i = 0; i < 2; i++) {
            vec4 p = G[28 + i];
            if (p.w > 0.01) {
                vec3 d = p.xyz - v_wp;
                float d2 = dot(d, d);
                hair_light(c, T, V, d / sqrt(d2 + 1e-4), PYRO_LIGHT * p.w * 7.0 / (1.0 + d2 * 0.55), alb);
            }
        }
    } else {
        // Two-sided membrane: light behind it bleeds through.
        vec3 N = normalize(v_t.xyz);
        if (dot(N, V) < 0.0) N = -N;
        c = shade_near(v_wp, N, V, alb, 0.3, 1.0);
        if (dist < 30.0) c += stage_light(v_wp, N, V, alb, 0.3);
        float back = pow(max(dot(normalize(U_CRATER + vec3(0.0, 300.0, 0.0) - v_wp), -V), 0.0), 3.0);
        c += alb * (crater_light() * 3.0 * back + U_MOON_COL * 2.0 * pow(max(dot(U_MOON_DIR, -V), 0.0), 8.0));
        c = haze(c, v_wp, -V, dist);
    }
    frag = vec4(min(c, vec3(1.6)), v_t.w < 0.5 ? 0.0 : 1.0);
}
