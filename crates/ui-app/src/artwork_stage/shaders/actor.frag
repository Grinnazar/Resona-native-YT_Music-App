// Performers, instruments and small props.
centroid in vec3 v_wp;
centroid in vec3 v_n;
centroid in vec4 v_c;      // albedo (sqrt), specular
centroid in vec4 v_x;      // emission amount, molten cracks, object-space seed, detail scale
centroid in vec3 v_op;     // object-space position for stable detail
out vec4 frag;

void main() {
    vec3 V = U_CAM - v_wp;
    float dist = length(V);
    V /= dist;
    vec3 N = normalize(v_n);
    if (dot(N, V) < -0.25) N = -N;
    vec3 alb = v_c.rgb * v_c.rgb;
    float spec = v_c.a;

    if (v_x.y > 0.001) {
        // Titan: cooled crust plates split by living magma.
        vec3 o = v_op * v_x.w;
        vec3 an = abs(N);
        vec2 q = an.x > an.z ? (an.x > an.y ? o.zy : o.xz) : (an.z > an.y ? o.xy : o.xz);
        vec4 a = texture(u_noise2, q * 0.55 + 0.1);
        vec4 b = texture(u_noise2, q * 1.9);
        float e = 0.006;
        float bx = texture(u_noise2, q * 0.55 + 0.1 + vec2(e, 0.0)).r - a.r;
        float by = texture(u_noise2, q * 0.55 + 0.1 + vec2(0.0, e)).r - a.r;
        N = normalize(N + (U_RIGHT * bx + U_UP * by) * 9.0);
        alb = mix(vec3(0.022, 0.018, 0.022), vec3(0.075, 0.060, 0.062), a.r) * (0.6 + 0.7 * b.g);
        vec3 c = shade_near(v_wp, N, V, alb, 0.25, 1.0);
        c += alb * LAVA_LIGHT * 9.0 * lake_level() * sat(0.55 - N.y * 0.5) * exp(-max(v_wp.y, 0.0) / 120.0);
        // Mostly cold armour. The furnace sits in the chest and leaks out through joints and wounds.
        vec3 bp = v_op - 0.37;
        vec3 hc = (bp - vec3(0.0, 1.30, 0.10)) * vec3(1.0, 0.85, 1.0);
        float furnace = exp(-dot(hc, hc) * 22.0);
        float wound = smoothstep(0.50, 0.72, texture(u_noise2, q * 0.21 + 0.35).r + 0.10 * v_x.y);
        float open = sat(furnace * 0.95 + wound * 0.85 + 0.06);
        float wide = mix(0.018, 0.15, open);
        float crack = smoothstep(wide, wide * 0.15, a.b) * (0.25 + 0.75 * smoothstep(0.36, 0.60, b.r));
        float fine = smoothstep(0.06, 0.0, b.b) * smoothstep(0.50, 0.68, a.r);
        float t = 0.26 + 0.40 * v_x.y + 0.34 * open;
        c += heat(t) * (crack * (0.20 + 1.25 * open) + fine * open * 0.7) * v_x.y * 1.5;
        c += LAVA_LIGHT * furnace * smoothstep(0.7, 0.0, a.b) * 0.38 * v_x.y;
        // Eyes and maw.
        vec3 ey = vec3(abs(bp.x) - 0.036, bp.y - 1.706, bp.z - 0.108);
        c += heat(1.1) * smoothstep(0.026, 0.008, length(ey * vec3(0.7, 1.3, 0.6))) * 2.4;
        c += heat(0.9) * v_x.x * 2.2;
        vec3 dir = -V;
        frag = vec4(haze(c, v_wp, dir, dist), 1.0);
        return;
    }

    // Worn leather and denim: subtle grain only matters on the close-up heroes.
    vec3 seam = vec3(0.0);
    if (v_x.z > 0.0) {
        vec2 q = N.y > 0.6 ? v_wp.xz * 0.35 : vec2(v_wp.x + v_wp.z, v_wp.y * 0.8) * 0.35;
        vec4 r = texture(u_noise2, q);
        float e = 0.008;
        vec2 dg = vec2(texture(u_noise2, q + vec2(e, 0.0)).r, texture(u_noise2, q + vec2(0.0, e)).r) - r.r;
        N = normalize(N + (N.y > 0.6 ? vec3(dg.x, 0.0, dg.y) : vec3(dg.x, dg.y, 0.0)) * 3.0);
        alb *= 0.45 + 1.0 * r.r;
        spec *= 0.45;
        // Magma wells up between the columns: seams on top, a furnace glow deep in the gaps.
        float vein = smoothstep(0.40, 0.62, texture(u_noise2, v_wp.xz * 0.045 + vec2(U_TIME * 0.004, 0.2)).r);
        float hexd = length(v_op.xz) * cos(mod(atan(v_op.z, v_op.x), PI / 3.0) - PI / 6.0) / 0.866;
        float edge = smoothstep(0.86, 0.975, hexd);
        float top = smoothstep(0.7, 0.95, N.y);
        float deep = 1.0 - exp(min(v_op.y, 0.0) * 1.15);
        float t = v_x.z * (0.35 + 0.65 * vein);
        seam = heat(0.30 + 0.62 * t) * (top * edge * edge * vein * 0.9 * t + (1.0 - top) * deep * deep * 0.55 * t);
        seam += LAVA_LIGHT * (1.0 - top) * deep * 0.10 * v_x.z;
    } else if (v_x.w > 0.0) {
        // Creases and pores break up leather, denim and skin highlights.
        vec2 q = abs(N.z) > 0.6 ? v_op.xy : v_op.zy;
        float g0 = texture(u_noise2, q * vec2(1.9, 0.85)).r, e = 0.010;
        vec2 dg = vec2(texture(u_noise2, q * vec2(1.9, 0.85) + vec2(e, 0.0)).r, texture(u_noise2, q * vec2(1.9, 0.85) + vec2(0.0, e)).r) - g0;
        vec2 fg = vec2(texture(u_noise2, q * 6.0 + vec2(e, 0.0)).r, texture(u_noise2, q * 6.0 + vec2(0.0, e)).r) - texture(u_noise2, q * 6.0).r;
        float cloth = smoothstep(0.10, 0.03, dot(alb, vec3(0.33)));
        N = normalize(N + (U_RIGHT * (dg.x * 1.5 + fg.x * 0.35) + U_UP * (dg.y * 1.5 + fg.y * 0.35)) * (0.20 + 1.0 * cloth));
        alb *= 0.80 + 0.40 * g0;
        spec *= 0.85 + 0.30 * g0;
    }
    // Rims belong on silhouettes, not on floors seen edge-on.
    g_rim = 1.0 - smoothstep(0.80, 0.97, N.y);
    vec3 c = shade_near(v_wp, N, V, alb, spec * (0.25 + 0.75 * g_rim), 1.0);
    c += stage_light(v_wp, N, V, alb, spec) * mix(0.35, 1.0, g_rim) / (1.0 + max(dist - 14.0, 0.0) * 0.045);
    c = min(c, vec3(1.6)) + seam;
    c += alb * 9.0 * v_x.x;
    float mist = 1.0 - exp(-max(dist - 14.0, 0.0) * 0.0085);
    c = mix(c, U_FOG_COOL * 0.7 + LAVA_LIGHT * 0.09 * lake_level(), mist * 0.6);
    frag = vec4(c, 0.0);   // alpha 0 keeps heat shimmer off the performers
}
