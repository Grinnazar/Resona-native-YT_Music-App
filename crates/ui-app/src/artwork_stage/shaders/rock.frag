in vec3 v_wp;
in vec3 v_n;
in vec4 v_c;
out vec4 frag;

void main() {
    vec3 P = v_wp;
    vec3 V = U_CAM - P;
    float dist = length(V);
    V /= dist;
    vec3 N = normalize(v_n);
    vec4 a = texture(u_noise2, P.xz * 0.055);
    vec4 b = texture(u_noise2, P.xz * 0.23);
    float e = 0.004;
    vec2 g = vec2(
        texture(u_noise2, P.xz * 0.055 + vec2(e, 0.0)).r - a.r + 0.6 * (texture(u_noise2, P.xz * 0.23 + vec2(e, 0.0)).r - b.r),
        texture(u_noise2, P.xz * 0.055 + vec2(0.0, e)).r - a.r + 0.6 * (texture(u_noise2, P.xz * 0.23 + vec2(0.0, e)).r - b.r));
    // Cooling joints of the lava field: each plate is a slightly tilted facet.
    vec2 cp = P.xz * 0.030 + (a.r - 0.5) * 0.05;
    vec4 pl = texture(u_noise2, cp);
    vec2 tilt = (hash22(vec2(pl.a * 91.0, pl.a * 17.0)) - 0.5) * 0.30;
    N = normalize(N + vec3(-g.x * 9.0 + tilt.x, 0.0, -g.y * 9.0 + tilt.y));
    float joint = smoothstep(0.10, 0.0, pl.b);
    vec3 alb = mix(vec3(0.030, 0.027, 0.032), vec3(0.082, 0.074, 0.082), a.r) * (0.7 + 0.5 * b.g) * (1.0 - joint * 0.7);
    float wet = smoothstep(0.42, 0.62, texture(u_noise2, P.xz * 0.021 + 0.3).r);
    float spec = 0.12 + 0.38 * wet;
    g_rim = 0.0;
    vec3 c = shade_near(P, N, V, alb, spec, 1.0 - 0.6 * joint);

    // Heat breathes through the joints, strongest at the shore and under the mosh pit on kicks.
    float shore = smoothstep(23.0, 39.0, P.z);
    float edge = smoothstep(1.4, -0.6, P.y);
    float hot = shore * 0.75 + edge * 1.2 + 0.25;
    float core = smoothstep(0.045, 0.0, pl.b) * smoothstep(0.40, 0.66, a.r + 0.25 * shore);
    float t = 0.28 + 0.30 * hot * U_LAKE_HEAT + 0.30 * U_KICK * hot + 0.3 * U_ERUPT;
    c += heat(t) * core * hot * (0.35 + 0.9 * U_INTENSITY + 0.6 * U_KICK);
    c += LAVA_LIGHT * smoothstep(0.20, 0.0, pl.b) * hot * 0.035 * (0.4 + U_KICK);
    c += heat(0.55) * edge * edge * 0.45 * lake_level();

    float mist = (1.0 - exp(-max(dist - 14.0, 0.0) * 0.011)) * exp(-max(P.y - 1.0, 0.0) * 0.35);
    c = mix(c, U_FOG_COOL * 0.8 + LAVA_LIGHT * 0.10 * lake_level(), mist * 0.55);
    frag = vec4(c, 1.0);
}
