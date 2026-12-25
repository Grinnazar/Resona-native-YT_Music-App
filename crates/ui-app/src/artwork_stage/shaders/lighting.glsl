// Light rig shared by the scene: moon key, lava lake, crater, lightning, stage pyro.
const vec3 LAVA_LIGHT = vec3(1.0, 0.30, 0.07);
float g_rim = 1.0;   // flat ground sets this to 0: rims only make sense on silhouettes
const vec3 PYRO_LIGHT = vec3(1.0, 0.52, 0.18);

void add_light(inout vec3 c, vec3 N, vec3 V, vec3 L, vec3 col, vec3 alb, float spec, float wrap) {
    float nl = (dot(N, L) + wrap) / (1.0 + wrap);
    vec3 H = normalize(L + V);
    float gloss = mix(12.0, 70.0, spec);
    float s = pow(max(dot(N, H), 0.0), gloss) * spec * (gloss * 0.010);
    c += col * (alb * max(nl, 0.0) + vec3(s) * step(0.0, nl));
}

// Grazing back-light: what makes silhouettes read against smoke and fire.
float rim_term(vec3 N, vec3 V, vec3 L, float power) {
    float nv = min(1.0 - sat(dot(N, V)), 0.93);
    return g_rim * pow(nv, power) * sat(0.35 - dot(L, V)) * sat(dot(N, L) * 1.4 + 0.45);
}

float lake_level() { return (0.16 + 0.44 * U_LAKE_HEAT + 0.22 * U_KICK * U_INTENSITY + 0.45 * U_ERUPT); }

vec3 crater_light() {
    return LAVA_LIGHT * (0.08 + 0.42 * U_CRATER_GLOW + 2.3 * U_ERUPT) + vec3(1.0, 0.6, 0.3) * U_ERUPT * 0.5;
}

// Foreground shading (rocks, props, performers).
vec3 shade_near(vec3 P, vec3 N, vec3 V, vec3 alb, float spec, float ao) {
    vec3 c = alb * mix(LAVA_LIGHT * 0.05 * lake_level(), U_ZENITH * 1.6 + U_FOG_COOL * 0.55, N.y * 0.5 + 0.5) * ao;

    // The lake is a wide sheet of light behind and below everybody.
    vec3 Ll = normalize(vec3(-P.x * 0.25, -2.2, 26.0));
    float lk = lake_level();
    add_light(c, N, V, Ll, LAVA_LIGHT * 1.15 * lk, alb, spec, 0.45);
    c += LAVA_LIGHT * rim_term(N, V, Ll, 2.6) * lk * (0.55 + spec);

    vec3 Lc = normalize(U_CRATER + vec3(0.0, 250.0 * U_PLUME, 0.0) - P);
    vec3 cl = crater_light();
    add_light(c, N, V, Lc, cl * 0.5, alb, spec, 0.2);
    c += cl * rim_term(N, V, Lc, 2.4) * 0.5;

    add_light(c, N, V, U_MOON_DIR, U_MOON_COL * 0.85, alb, spec, 0.15);
    c += U_MOON_COL * rim_term(N, V, U_MOON_DIR, 3.0) * (0.55 + spec);

    for (int i = 0; i < 3; i++) {
        vec4 b = G[16 + i];
        if (b.w > 0.01) {
            vec3 Lb = normalize(b.xyz - P);
            add_light(c, N, V, Lb, U_BOLT_COL * b.w * 0.55, alb, spec, 0.1);
            c += U_BOLT_COL * rim_term(N, V, Lb, 2.4) * b.w * 0.6;
        }
    }
    // Flame jets and dragon fire are close point lights.
    for (int i = 0; i < 2; i++) {
        vec4 p = G[28 + i];
        if (p.w > 0.01) {
            vec3 d = p.xyz - P;
            float d2 = dot(d, d);
            add_light(c, N, V, d / sqrt(d2 + 1e-4), PYRO_LIGHT * p.w * 7.0 / (1.0 + d2 * 0.55), alb, spec, 0.25);
        }
    }
    if (G[35].w > 0.01) {
        // Dragon breath washes over everything within a few dozen metres.
        vec3 d = G[35].xyz - P;
        float d2 = dot(d, d);
        add_light(c, N, V, d / sqrt(d2 + 1e-4), PYRO_LIGHT * G[35].w * 2.6 / (1.0 + d2 * 0.0011), alb, spec, 0.25);
        c += PYRO_LIGHT * rim_term(N, V, d / sqrt(d2 + 1e-4), 2.6) * G[35].w * 1.2 / (1.0 + d2 * 0.0011);
    }
    return c;
}

// Lights that belong to the performers: the cover art itself, footlights from fissures, sky fill.
vec3 cover_light() {
    float m = max(max(U_ACCENT.r, U_ACCENT.g), max(U_ACCENT.b, 0.05));
    return mix(vec3(1.0, 0.86, 0.74), U_ACCENT / m, 0.55) * (0.62 + 0.30 * U_KICK * U_INTENSITY);
}
vec3 cover_dir(vec3 P) { return normalize(vec3(-P.x * 0.80, U_CAM.y + 0.9 - P.y, 2.4 - P.z)); }
vec3 foot_light() { return LAVA_LIGHT * (0.34 + 0.40 * U_LAKE_HEAT + 0.55 * U_KICK * U_INTENSITY + 0.5 * U_ERUPT); }
vec3 foot_dir(vec3 P) { return normalize(vec3(P.x * 0.12, U_CAM.y - 4.4 - P.y, -1.7)); }

vec3 stage_light(vec3 P, vec3 N, vec3 V, vec3 alb, float spec) {
    vec3 c = vec3(0.0);
    add_light(c, N, V, cover_dir(P), cover_light(), alb, spec, 0.20);
    add_light(c, N, V, foot_dir(P), foot_light(), alb, spec, 0.30);
    // Cool sky bounce from the outer side separates the shadow half from black.
    add_light(c, N, V, normalize(vec3(sign(P.x) * 0.9, 0.55, -0.35)), U_FOG_COOL * 2.2 + U_MOON_COL * 0.10, alb, spec, 0.35);
    return c;
}

// Aerial perspective for the far landscape.
vec3 haze(vec3 col, vec3 P, vec3 dir, float dist) {
    float h = exp(-max(P.y, 0.0) * 0.0011);
    float a = 1.0 - exp(-dist * U_HAZE * (0.25 + 0.75 * h));
    float toward = pow(max(dot(dir, normalize(U_CRATER - U_CAM)), 0.0), 14.0);
    vec3 warm = LAVA_LIGHT * (0.02 + 0.06 * U_CRATER_GLOW + 0.22 * U_ERUPT) * toward * h;
    vec3 fog = mix(U_HORIZON, U_FOG_COOL, 0.45) * 0.62 + warm + U_BOLT_COL * U_FLASH * 0.06;
    return mix(col, fog, a);
}
