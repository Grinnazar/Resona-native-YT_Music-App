in vec3 v_wp;
out vec4 frag;
uniform sampler2D u_normal_ao;
uniform sampler2D u_lava;

const float EXTENT = 8000.0;
const float LAVA_EXTENT = 2900.0;

// Molten rivers: advected crust on a channel map that grows outward from the crater.
vec4 lava_rivers(vec3 P, float n0) {
    vec2 origin = vec2(U_CRATER.x - LAVA_EXTENT * 0.5, U_CRATER.z - 1900.0);
    vec2 uv = (P.xz - origin) / LAVA_EXTENT;
    if (any(lessThan(uv, vec2(0.003))) || any(greaterThan(uv, vec2(0.997)))) return vec4(0.0);
    // Meander the lookup a little so channel edges get detail beyond the map resolution.
    vec2 wob = (vec2(texture(u_noise2, P.xz * 0.011).r, texture(u_noise2, P.zx * 0.011 + 0.37).r) - 0.5) * 9.0;
    vec4 m = texture(u_lava, uv + wob / LAVA_EXTENT);
    float s = m.r + (n0 - 0.5) * 0.20;
    float reach = U_REACH;
    float front = smoothstep(reach + 0.015, reach - 0.10, m.g);
    float th = mix(0.66, 0.24, sat(U_VEIN));
    float body = smoothstep(th, th + 0.22, s) * front;
    float glow = smoothstep(th - 0.42, th + 0.25, s) * front;
    if (glow < 0.002) return vec4(0.0);

    vec2 dir = normalize(m.ba * 2.0 - 1.0 + 1e-4);
    float ph = G[33].x;
    float a = fract(ph), b = fract(ph + 0.5);
    vec2 q = P.xz * 0.022;
    float fa = texture(u_noise2, q - dir * a * 0.9).r;
    float fb = texture(u_noise2, q + 0.41 - dir * b * 0.9).r;
    float flow = mix(fa, fb, abs(a * 2.0 - 1.0));
    float crust = smoothstep(0.40, 0.66, flow);
    // Bright surges travel down the channels in time with the beat.
    float surge = pow(0.5 + 0.5 * cos(TAU * (m.g * 5.0 - G[33].y)), 10.0) * (0.25 + U_AUDIO.y);
    float t = 0.40 + 0.34 * U_VEIN + 0.42 * crust - 0.30 * m.g + 0.22 * surge * U_VEIN + 0.16 * U_ERUPT;
    vec3 e = heat(t) * body * (0.28 + 1.55 * crust) * (0.35 + 0.95 * U_VEIN);
    e += heat(0.45 + 0.2 * U_VEIN) * glow * glow * 0.22 * U_VEIN;
    return vec4(e, body);
}

void main() {
    vec3 P = v_wp;
    vec3 toP = P - U_CAM;
    float dist = length(toP);
    vec3 dir = toP / dist;
    vec2 uv = vec2(P.x / EXTENT + 0.5, P.z / EXTENT);
    vec4 na = texture(u_normal_ao, uv);
    vec3 N = vec3(na.x * 2.0 - 1.0, 0.0, na.y * 2.0 - 1.0);
    N.y = sqrt(max(1.0 - dot(N.xz, N.xz), 0.02));

    // Triplanar-ish detail: steep faces use the vertical projection so strata do not smear.
    float steep = smoothstep(0.88, 0.60, N.y);
    vec2 side = vec2(P.x * abs(N.z) + P.z * abs(N.x), P.y * 1.6);
    vec2 dp = mix(P.xz, side, step(0.5, steep));
    vec4 d1 = texture(u_noise2, dp * 0.0105);
    vec4 d2 = texture(u_noise2, dp * 0.043);
    float e = 0.004;
    float gx = texture(u_noise2, dp * 0.0105 + vec2(e, 0.0)).r - d1.r + 0.5 * (texture(u_noise2, dp * 0.043 + vec2(e * 2.0, 0.0)).r - d2.r);
    float gy = texture(u_noise2, dp * 0.0105 + vec2(0.0, e)).r - d1.r + 0.5 * (texture(u_noise2, dp * 0.043 + vec2(0.0, e * 2.0)).r - d2.r);
    N = normalize(N - (vec3(1.0, 0.0, 0.0) * gx + mix(vec3(0.0, 0.0, 1.0), vec3(0.0, 1.0, 0.0), steep) * gy) * 7.0);

    float cd = length(P.xz - U_CRATER.xz);
    float volcano = smoothstep(1700.0, 500.0, cd);

    // Rock: basalt, iron-oxide bands, pale ash on ledges, sulphur crusts near the vents, far snow.
    float strata = texture(u_noise2, vec2(P.y * 0.0075 + d1.r * 0.25, P.x * 0.0004)).r;
    vec3 alb = mix(vec3(0.030, 0.028, 0.034), vec3(0.072, 0.064, 0.070), d1.r);
    alb = mix(alb, vec3(0.125, 0.046, 0.030), smoothstep(0.48, 0.72, strata) * steep * 0.75);
    float ledge = smoothstep(0.74, 0.93, N.y + (d2.r - 0.5) * 0.25);
    alb = mix(alb, vec3(0.135, 0.128, 0.135), ledge * 0.55 * (1.0 - volcano * 0.55));
    float sulphur = smoothstep(420.0, 90.0, cd + (d1.r - 0.5) * 330.0) * smoothstep(0.45, 0.62, d2.r);
    alb = mix(alb, vec3(0.34, 0.27, 0.045), sulphur * 0.55);
    float snow = smoothstep(560.0, 900.0, P.y + (d1.r - 0.5) * 420.0) * smoothstep(0.52, 0.78, N.y) * (1.0 - volcano);
    alb = mix(alb, vec3(0.50, 0.56, 0.64), snow);
    alb *= 0.65 + 0.7 * d2.g;

    float ao = na.z;
    vec3 c = alb * (U_ZENITH * 2.4 + U_FOG_COOL * 0.8) * ao * (N.y * 0.5 + 0.6);

    float nm = max(dot(N, U_MOON_DIR) + 0.10, 0.0);
    c += alb * U_MOON_COL * nm * 2.7 * ao;

    // Crater / plume as a point light, plus the lake licking the lower slopes.
    vec3 Lv = U_CRATER + vec3(0.0, 120.0 + 420.0 * U_PLUME, 0.0) - P;
    float lv = length(Lv);
    float fall = 1.0 / (1.0 + (lv * lv) / (620.0 * 620.0));
    c += alb * crater_light() * 7.0 * fall * max(dot(N, Lv / lv) + 0.18, 0.0) * ao;
    vec3 Lk = normalize(vec3(-P.x * 0.6, -40.0 - P.y, 520.0 - P.z));
    float lakef = exp(-max(P.y, 0.0) / 130.0) * smoothstep(2600.0, 500.0, length(P.xz - vec2(0.0, 520.0)));
    c += alb * LAVA_LIGHT * 5.5 * lake_level() * lakef * max(dot(N, Lk) + 0.35, 0.0);

    for (int i = 0; i < 3; i++) {
        vec4 b = G[16 + i];
        if (b.w > 0.01) {
            vec3 Lb = b.xyz - P;
            float lb = length(Lb);
            c += alb * U_BOLT_COL * b.w * 9.0 / (1.0 + lb * lb / (900.0 * 900.0)) * max(dot(N, Lb / lb) + 0.1, 0.0);
        }
    }

    // Fine fissures: hairline cracks glowing inside the drainage of the cone when it gets loud.
    float reach_m = U_REACH * 2300.0;
    float near_vent = smoothstep(reach_m * 0.80, reach_m * 0.10, cd + (d1.r - 0.5) * 520.0);
    float gate = sat(U_VEIN * 1.25 - 0.18) * near_vent;
    if (gate > 0.003) {
        vec2 cp = P.xz * vec2(0.00105, 0.00070) + (vec2(d1.r, d2.r) - 0.5) * 0.030;
        float edge = texture(u_noise2, cp).b;
        float w = 0.030 + 0.050 * U_VEIN;
        float line = smoothstep(w, 0.0, edge) * smoothstep(0.34, 0.62, d1.r + 0.25 * na.w);
        float halo = smoothstep(w * 5.0, 0.0, edge) * smoothstep(0.34, 0.62, d1.r);
        float pulse = 0.65 + 0.5 * pow(0.5 + 0.5 * cos(TAU * (cd / 520.0 - G[33].y)), 6.0);
        c += (heat(0.50 + 0.42 * U_VEIN) * line * 1.25 + LAVA_LIGHT * halo * halo * 0.07) * gate * pulse;
    }

    vec4 lava = lava_rivers(P, d2.r);
    c = mix(c, c * 0.25, lava.a) + lava.rgb;

    // Crater mouth.
    float mouth = smoothstep(150.0, 55.0, cd) * smoothstep(-150.0, -20.0, U_CRATER.y - P.y + 60.0);
    c += heat(0.5 + 0.5 * U_CRATER_GLOW + 0.5 * U_ERUPT) * mouth * (0.05 + 0.55 * U_CRATER_GLOW + 1.2 * U_ERUPT);

    // Molten shoreline.
    float shore = exp(-max(P.y + 1.0, 0.0) / (3.5 + 5.0 * d2.r)) * smoothstep(2200.0, 1500.0, P.z);
    c += heat(0.62) * shore * 0.55 * lake_level();

    frag = vec4(haze(c, P, dir, dist), 1.0);
}
