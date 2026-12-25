in vec3 v_wp;
out vec4 frag;

void main() {
    vec3 P = v_wp;
    vec3 toP = P - U_CAM;
    float dist = length(toP);
    vec3 dir = toP / dist;
    vec2 drift = G[33].zw;

    // Slow convection bends the plates; three scales keep it rich from shore to horizon.
    vec2 w = vec2(texture(u_noise2, P.xz * 0.0031 + drift * 0.13).r, texture(u_noise2, P.zx * 0.0031 - drift * 0.11 + 0.5).r) - 0.5;
    vec2 q = P.xz + w * 26.0;
    vec4 a = texture(u_noise2, q * 0.0021 + drift * 0.21);
    vec4 b = texture(u_noise2, q * 0.0083 + drift * 0.62 + w * 0.10);
    vec4 c4 = texture(u_noise2, q * 0.036 + drift * 1.7);

    float rings = 0.0;
    for (int i = 0; i < 4; i++) {
        vec4 r = G[20 + i];
        float d = length(P.xz - r.xy) - r.z;
        rings += exp(-d * d / (5.0 + r.z * 0.9)) * r.w;
    }
    float hot = smoothstep(0.42, 0.72, texture(u_noise2, P.xz * 0.0012 + drift * 0.17 + 0.2).r);
    float T = 0.08 + 0.34 * U_LAKE_HEAT + 0.30 * hot + 0.16 * U_KICK * U_INTENSITY + 0.50 * rings + 0.25 * U_ERUPT;

    float w1 = 0.040 + 0.085 * T;
    float seam = smoothstep(w1 * 1.25, 0.0, a.b) * 1.0 + smoothstep(w1 * 1.6, 0.0, b.b) * 0.80
        + smoothstep(w1, 0.0, c4.b) * 0.40 * smoothstep(240.0, 50.0, dist);
    float halo = smoothstep(w1 * 6.0, 0.0, a.b) * 0.45 + smoothstep(w1 * 5.0, 0.0, b.b) * 0.40;
    float pool = smoothstep(0.72, 1.02, b.a * 0.50 + hot * 0.50 + T * 0.24);

    vec3 e = heat(0.30 + T * 0.62) * seam * (0.55 + 0.9 * T);
    e += heat(0.22 + T * 0.42) * halo * 0.55;
    e += heat(0.38 + T * 0.50) * pool * (0.25 + 0.9 * smoothstep(0.3, 0.75, c4.r));
    // Blue sulphur fire dancing over the hottest seams.
    float blue = smoothstep(0.62, 0.90, texture(u_noise2, P.xz * 0.006 - vec2(U_TIME * 0.012, 0.0)).r + 0.22 * U_AUDIO.w)
        * smoothstep(0.16, 0.02, b.b);
    e += vec3(0.05, 0.22, 1.15) * blue * (0.5 + 1.1 * U_AUDIO.w);

    // Glassy crust: cool sky sheen, moon glitter and a long reflection of the volcano.
    vec3 N = normalize(vec3((c4.r - 0.5) * 0.5 + (b.r - 0.5) * 0.3, 1.0, (c4.g - 0.4) * 0.45));
    vec3 R = reflect(dir, N);
    float fres = 0.04 + 0.75 * pow(1.0 - sat(dot(N, -dir)), 4.0);
    vec3 sky = mix(U_HORIZON, U_ZENITH, sat(R.y * 2.0)) * 1.4 + U_FOG_COOL * 0.4;
    float glit = pow(max(dot(R, U_MOON_DIR), 0.0), 60.0) * 2.6;
    vec3 cv = normalize(U_CRATER + vec3(0.0, 80.0 + 500.0 * U_PLUME, 0.0) - P);
    float vr = pow(max(dot(normalize(vec3(R.x, R.y * 0.35, R.z)), normalize(vec3(cv.x, cv.y * 0.35, cv.z))), 0.0), 90.0);
    vec3 refl = sky + U_MOON_COL * glit + crater_light() * vr * 1.6 + U_BOLT_COL * U_FLASH * 0.5;
    vec3 crust = vec3(0.010, 0.008, 0.011) * (0.6 + b.a) + refl * fres * (0.22 + 0.55 * b.a * smoothstep(0.05, 0.30, b.b));

    float open = sat(seam + pool);
    vec3 col = mix(crust, vec3(0.0), open * 0.8) + e;
    frag = vec4(haze(col, P, dir, dist), 1.0);
}
