// Third-resolution ray march: valley fog, the eruption column and the storm deck.
in vec2 v_uv;
out vec4 frag;
uniform sampler2D u_depth;
uniform sampler2D u_src;   // previous frame

const float CLOUD_LO = 780.0;
const float CLOUD_HI = 1650.0;

float ign(vec2 p) { return fract(52.9829189 * fract(dot(p, vec2(0.06711056, 0.00583715)))); }

vec3 bolt_glow(vec3 p, float scale) {
    vec3 c = vec3(0.0);
    for (int i = 0; i < 3; i++) {
        vec4 b = G[16 + i];
        if (b.w > 0.01) {
            vec3 d = b.xyz - p;
            c += U_BOLT_COL * b.w / (1.0 + dot(d, d) / (scale * scale));
        }
    }
    return c;
}

float cloud_density(vec3 p, bool fine) {
    vec3 q = p * vec3(1.0, 1.5, 1.0) + vec3(G[27].x, 0.0, G[27].y);
    vec4 a = texture(u_noise3, q / 3100.0);
    float h = (p.y - CLOUD_LO) / (CLOUD_HI - CLOUD_LO);
    float prof = smoothstep(0.0, 0.16, h) * smoothstep(1.0, 0.45, h);
    float cover = 0.41 - 0.07 * U_INTENSITY - 0.05 * U_ERUPT;
    float d = (a.r * 0.80 + a.b * 0.20) * prof - cover;
    if (fine && d > -0.12) {
        vec4 b = texture(u_noise3, q / 690.0 + vec3(0.0, -U_TIME * 0.004, 0.0));
        vec4 c = texture(u_noise3, q / 235.0 + 0.4);
        d -= (1.0 - b.g) * 0.26 + (1.0 - c.g) * 0.10 - 0.12;
    }
    return max(d, 0.0) * 8.5;
}

void main() {
    // Behind a performer, borrow the farthest neighbour so edges upsample cleanly.
    float z = texture(u_depth, v_uv).r;
    float zl = linear_depth(z);
    if (zl < 62.0) {
        vec2 tx = 3.0 / vec2(textureSize(u_depth, 0));
        for (int j = -1; j <= 1; j++)
            for (int i = -1; i <= 1; i++)
                z = max(z, texture(u_depth, v_uv + vec2(float(i), float(j)) * tx).r);
        zl = linear_depth(z);
    }
    if (zl < 62.0) { frag = vec4(0.0, 0.0, 0.0, 1.0); return; }

    vec3 dir = view_ray(v_uv);
    float tmax = zl / max(dot(dir, U_FWD), 0.05);
    if (z >= 0.99999) tmax = 1.0e5;
    float jit = fract(ign(gl_FragCoord.xy) + fract(G[27].w));

    vec3 L = vec3(0.0);
    float T = 1.0;
    float lk = lake_level();
    vec3 crater_l = crater_light();

    // --- Valley fog, exponential steps -------------------------------------------------------
    {
        const int N = 8;
        float t0 = 60.0, t1 = min(tmax, 4600.0);
        float ratio = pow(max(t1 / t0, 1.0), 1.0 / float(N));
        float t = t0;
        for (int i = 0; i < N; i++) {
            float tn = t * ratio;
            float ts = mix(t, tn, jit);
            vec3 p = U_CAM + dir * ts;
            float n = texture(u_noise3, vec3(p.x, p.y * 2.6, p.z) / 900.0 + vec3(G[27].z, 0.0, G[27].z * 0.4)).r;
            float n2 = texture(u_noise3, vec3(p.x, p.y * 2.0, p.z) / 260.0 - vec3(G[27].z * 2.1, G[27].z, 0.0)).b;
            float layer = exp(-max(p.y, 0.0) / 42.0) + 0.35 * exp(-pow((p.y - 190.0) / 60.0, 2.0)) * smoothstep(1300.0, 2300.0, p.z);
            float d = layer * smoothstep(0.38, 0.80, n * 0.7 + n2 * 0.45) * U_FOG * 0.0042;
            float a = 1.0 - exp(-d * (tn - t));
            float over_lake = smoothstep(1500.0, 500.0, length(p.xz - vec2(0.0, 480.0)));
            vec3 s = U_FOG_COOL * 0.55 + LAVA_LIGHT * (0.17 * lk * over_lake * exp(-max(p.y, 0.0) / 38.0));
            float dc = length(p - U_CRATER);
            s += crater_l * 0.20 / (1.0 + dc * dc / (650.0 * 650.0));
            s += bolt_glow(p, 700.0) * 0.35;
            L += T * a * s;
            T *= 1.0 - a;
            t = tn;
        }
    }

    // --- Smoke column / pyroclastic plume -------------------------------------------------------
    float plume_h = mix(420.0, 980.0, sat(U_PLUME));
    float bound = mix(200.0, 740.0, sat(U_PLUME));
    float seen = 0.0;
    {
        vec2 oc = U_CAM.xz - (U_CRATER.xz + vec2(-90.0 * U_PLUME, 0.0));
        float qa = dot(dir.xz, dir.xz), qb = dot(oc, dir.xz), qc = dot(oc, oc) - bound * bound;
        float disc = qb * qb - qa * qc;
        if (disc > 0.0 && dir.y > 1e-4) {
            float sq = sqrt(disc);
            float a0 = max(max((-qb - sq) / qa, 60.0), (U_CRATER.y - 70.0 - U_CAM.y) / dir.y);
            float a1 = min(min((-qb + sq) / qa, tmax), (U_CRATER.y + plume_h - U_CAM.y) / dir.y);
            if (a1 > a0) {
                const int N = 22;
                float dt = (a1 - a0) / float(N);
                float t = a0 + dt * jit;
                for (int i = 0; i < N; i++, t += dt) {
                    vec3 p = U_CAM + dir * t;
                    float h = (p.y - U_CRATER.y + 50.0) / plume_h;
                    if (h < 0.0 || h > 1.0) continue;
                    // The column boils outward almost immediately and leans with the wind.
                    vec2 r = p.xz - U_CRATER.xz + vec2(h * h * 210.0 + h * 60.0, 0.0);
                    float rad = 42.0 + mix(95.0, 500.0, U_PLUME) * pow(h, 0.62);
                    // Rolling vortices: the outside is dragged down relative to the rising core.
                    float lr = length(r) / rad;
                    vec3 q = vec3(r.x, (p.y - G[32].x) * 0.85 + lr * lr * 70.0, r.y);
                    float n = texture(u_noise3, q / 760.0).r;
                    float m = texture(u_noise3, q / 560.0 + 0.3).g;
                    float f = texture(u_noise3, q / 205.0).g;
                    // Cauliflower heads: inverted Worley carves hard creases between round billows.
                    float body = 1.0 - lr + (n - 0.42) * 0.95 + (m - 0.55) * 1.25 + (f - 0.55) * 0.48;
                    float dens = smoothstep(0.02, 0.26, body) * mix(0.0035, 0.052, U_PLUME) * smoothstep(1.0, 0.70, h);
                    if (dens < 1e-5) continue;
                    float a = 1.0 - exp(-dens * dt);
                    seen = max(seen, a * T);
                    // Relief: compare the billow field with samples toward the fire and the moon.
                    vec3 out_dir = normalize(vec3(r.x, 0.0, r.y) + 1e-3);
                    float md = texture(u_noise3, (q + (out_dir * 0.55 - vec3(0.0, 1.0, 0.0)) * 78.0) / 560.0 + 0.3).g;
                    float mm = texture(u_noise3, (q + U_MOON_DIR * 84.0) / 560.0 + 0.3).g;
                    float fire = sat(0.34 + (m - md) * 4.6) * (0.35 + 1.2 * f);
                    float moon = sat(0.34 + (m - mm) * 4.4) * (0.35 + 1.2 * f);
                    float core = sat(1.0 - lr * 1.3);
                    float crev = sat((0.52 - m) * 3.2 + (0.48 - f) * 1.4);     // creases between billows
                    float hot = exp(-h * mix(9.0, 4.2, U_ERUPT));
                    vec3 s = vec3(0.020, 0.016, 0.019) * (0.5 + f) + U_ZENITH * 0.9 + U_FOG_COOL * 0.10 * m;
                    s += U_MOON_COL * 0.52 * moon * moon * smoothstep(0.02, 0.35, h);
                    s += (LAVA_LIGHT + vec3(0.0, 0.07, 0.02)) * (0.06 + 3.4 * U_ERUPT) * fire * fire * exp(-h * 1.7);
                    s += heat(0.30 + 0.85 * hot * (0.3 + crev)) * hot * (0.14 * U_CRATER_GLOW + U_ERUPT * (2.6 * crev * crev + 1.3 * core * hot));
                    float puff = moon;
                    s += bolt_glow(p, 240.0) * 1.5 * puff;
                    L += T * a * s;
                    T *= 1.0 - a;
                    if (T < 0.02) break;
                }
            }
        }
    }

    // --- Storm deck -------------------------------------------------------------------------------
    if (dir.y > 0.012 && T > 0.02) {
        float a0 = (CLOUD_LO - U_CAM.y) / dir.y, a1 = min((CLOUD_HI - U_CAM.y) / dir.y, 13000.0);
        a1 = min(a1, a0 + 4200.0);
        if (a0 < min(tmax, 12000.0)) {
            a1 = min(a1, tmax);
            const int N = 18;
            float dt = (a1 - a0) / float(N);
            float t = a0 + dt * jit;
            float far_fade = smoothstep(12500.0, 5000.0, a0);
            for (int i = 0; i < N; i++, t += dt) {
                vec3 p = U_CAM + dir * t;
                float d = cloud_density(p, true) * far_fade;
                if (d <= 0.001) continue;
                float a = 1.0 - exp(-d * dt * 0.0052);
                float h = (p.y - CLOUD_LO) / (CLOUD_HI - CLOUD_LO);
                // One probe toward the moon, one toward the fire: enough for real volume.
                float dm = cloud_density(p + U_MOON_DIR * 190.0, false);
                vec3 tc = U_CRATER + vec3(0.0, 200.0, 0.0) - p;
                float lc = length(tc);
                float df = cloud_density(p + tc / lc * 150.0, false);
                float phase = 0.35 + 1.9 * pow(max(dot(dir, U_MOON_DIR), 0.0), 7.0);
                vec3 s = U_ZENITH * (0.45 + 0.9 * h) + U_FOG_COOL * 0.05;
                s += U_MOON_COL * exp(-dm * 1.5) * phase * (0.10 + 0.85 * h);
                float under = 1.0 - h;
                s += (LAVA_LIGHT * (0.16 + 0.75 * U_CRATER_GLOW) + crater_l * 0.70) * exp(-df * 1.6) * under / (1.0 + lc * lc / (820.0 * 820.0));
                s += LAVA_LIGHT * 0.075 * lk * under * exp(-d * 0.4) * smoothstep(5200.0, 900.0, length(p.xz));
                s += bolt_glow(p, 420.0) * (0.45 + 0.55 * exp(-d));
                s = mix(U_HORIZON * 0.8, s, exp(-t * 0.00010));
                L += T * a * s;
                T *= 1.0 - a;
                if (T < 0.02) break;
            }
        }
    }

    vec4 cur = vec4(L, T);
    if (G[27].w >= 1.0) {
        // Fast billows would smear into mush: the plume keeps a much shorter memory.
        float keep = mix(0.88, 0.55, max(sat(U_FLASH * 1.5), sat(seen * 6.0) * sat(U_PLUME * 1.3 - 0.15)));
        // Slight blur of the history dissolves the last of the jitter pattern.
        vec2 px = 0.75 / vec2(textureSize(u_src, 0));
        vec4 old = (texture(u_src, v_uv + px) + texture(u_src, v_uv - px)
            + texture(u_src, v_uv + vec2(px.x, -px.y)) + texture(u_src, v_uv - vec2(px.x, -px.y))) * 0.25;
        cur = mix(cur, old, keep);
    }
    frag = cur;
}
