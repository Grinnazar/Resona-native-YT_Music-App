in vec2 v_uv;
out vec4 frag;
uniform sampler2D u_src;     // HDR scene
uniform sampler2D u_aux;     // bloom
uniform sampler2D u_depth;   // wide bloom level for light shafts

vec3 aces(vec3 x) { return clamp((x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14), 0.0, 1.0); }

vec2 to_uv(vec3 wp) {
    vec4 c = project(wp);
    return c.xy / max(c.w, 0.01) * 0.5 + 0.5;
}

void main() {
    vec2 uv = v_uv;
    vec2 asp = vec2(U_ASPECT, 1.0);

    // Heat shimmer above the lake; pressure wave from an eruption bends the whole frame.
    float hz = exp(-pow((uv.y - 0.30) / 0.13, 2.0));
    vec2 sh = vec2(texture(u_noise2, uv * vec2(3.0, 5.0) - vec2(0.0, U_TIME * 0.16)).r - 0.5,
                   texture(u_noise2, uv * vec2(4.0, 6.0) + vec2(0.3, -U_TIME * 0.21)).r - 0.5);
    float still = min(texture(u_src, uv).a, texture(u_src, uv + sh * hz * 0.004).a);
    uv += sh * hz * still * (0.0014 + 0.0030 * U_LAKE_HEAT + 0.004 * U_ERUPT);
    vec4 sw = G[24];
    float ring = 0.0;
    if (sw.w > 0.002) {
        vec2 d = (uv - sw.xy) * asp;
        float r = length(d);
        ring = exp(-pow((r - sw.z) / (0.018 + sw.z * 0.045), 2.0)) * sw.w;
        uv -= d / max(r, 1e-3) / asp * ring * 0.030;
    }

    // Lens: slight colour fringing toward the edges, stronger on hits.
    vec2 ctr = uv - 0.5;
    vec2 ca = ctr * dot(ctr, ctr) * (0.0035 + 0.012 * G[34].x) + ctr * ring * 0.02;
    vec3 c = vec3(texture(u_src, uv + ca).r, texture(u_src, uv).g, texture(u_src, uv - ca).b);
    c += texture(u_aux, uv).rgb * 0.085;

    // Light shafts fanning out of the crater and the moon.
    vec2 src = to_uv(U_CRATER + vec3(0.0, 60.0, 0.0));
    vec2 dl = (src - uv) * 0.075;
    vec3 shaft = vec3(0.0);
    vec2 p = uv + dl * fract(52.98 * fract(dot(gl_FragCoord.xy, vec2(0.0671, 0.00584))));
    float w = 1.0;
    for (int i = 0; i < 10; i++) {
        shaft += max(texture(u_depth, p).rgb - 0.25, 0.0) * w;
        w *= 0.86;
        p += dl;
    }
    c += shaft * (0.006 + 0.022 * U_ERUPT) * smoothstep(1.1, 0.0, length((uv - src) * asp));
    c += U_BOLT_COL * ring * 0.10 + vec3(1.0, 0.45, 0.15) * ring * 0.12;

    c *= U_EXPOSURE;
    // Split-toned film grade: teal in the shadows, amber in the highlights.
    float lum = dot(c, vec3(0.25, 0.60, 0.15));
    c = mix(c * vec3(0.90, 1.00, 1.10), c * vec3(1.05, 1.0, 0.93), smoothstep(0.02, 0.55, lum));
    c = aces(c);
    float g = dot(c, vec3(0.3, 0.59, 0.11));
    c = mix(vec3(g), c, 1.10);

    // Quiet zone behind the title and transport, soft halo around the cover in the album's colour.
    vec4 st = G[25];
    vec2 td = (v_uv - vec2(st.x, st.y - st.z - 0.10)) / vec2(max(st.w * 0.85, 0.12), 0.13);
    c *= 1.0 - 0.50 * exp(-dot(td, td) * 1.2);
    vec2 ad = max(abs((v_uv - st.xy) * asp) - st.z * 0.96, 0.0);
    float halo = exp(-length(ad) / (0.045 + 0.03 * U_KICK));
    c += U_ACCENT * halo * (0.10 + 0.22 * U_KICK);

    vec2 vp = v_uv - 0.5;
    c *= 1.0 - dot(vp, vp) * 0.85;
    // Dither + faint grain removes banding in the dark sky.
    float n = fract(52.9829189 * fract(dot(gl_FragCoord.xy + G[34].y, vec2(0.06711056, 0.00583715))));
    c += (n - 0.5) * (1.6 / 255.0 + 0.010 * (1.0 - g) * 0.6);
    frag = vec4(max(c, vec3(0.0)), 1.0) * G[34].z;
}
