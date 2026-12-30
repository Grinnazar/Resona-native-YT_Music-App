uniform sampler2D u_data;
uniform vec4 own[3];
in vec3 v_at;
in vec3 v_n;
in vec3 v_comb;
in vec2 v_uv;
in vec4 v_tint;
in vec4 v_mat;
flat in int v_kind;
flat in float v_shell;
flat in int v_base;
out vec4 o_color;

vec4 row(int i) { i += v_base; return texelFetch(u_data, ivec2(i & 255, i >> 8), 0); }

// Baked light of the place around somebody, from the side `n` looks at.
vec3 around(vec3 n) {
    vec3 q = n * n;
    return q.x * row(n.x > 0.0 ? 2 : 3).rgb + q.y * row(n.y > 0.0 ? 4 : 5).rgb + q.z * row(n.z > 0.0 ? 6 : 7).rgb;
}

// The picture on a screen: look.x chooses it, look.y is the lid, look.zw where the eyes look.
vec3 screen(vec2 uv, vec4 look, vec3 tint) {
    vec2 p = uv * 2.0 - 1.0;
    p *= 1.0 + 0.06 * dot(p, p);
    float mode = look.x, s = 0.0;
    vec3 c = tint;
    if (mode < 0.5) {
        // Two eyes, tall when wide open, a line when they blink.
        vec2 q = p - vec2(look.z * 0.22, look.w * 0.18 + 0.05);
        for (int i = 0; i < 2; i++) {
            vec2 e = (q - vec2(i == 0 ? -0.36 : 0.36, 0.0)) / vec2(0.17, max(0.34 * look.y, 0.035));
            s += smoothstep(1.15, 0.85, length(max(abs(e) - 0.35, 0.0)) / 0.65);
        }
    } else if (mode < 1.5) {
        float y = p.y - wave(uv.x) * 0.55 * smoothstep(1.0, 0.7, abs(p.x));
        s = exp(-abs(y) * 14.0) * 1.6 + 0.15 * exp(-abs(y) * 3.0);
    } else if (mode < 2.5) {
        float i = floor(uv.x * 9.0), h = band((i + 0.5) / 9.0) * 0.85 + 0.06;
        vec2 f = fract(uv * vec2(9.0, 10.0));
        s = step(0.15, f.x) * step(f.x, 0.85) * step(0.2, f.y) * step(floor(uv.y * 10.0) / 10.0, h);
        c = mix(tint, vec3(1.0, 0.25, 0.7), uv.y);
    } else if (mode < 3.5) {
        vec2 q = p * vec2(1.0, 1.1) * (1.25 - 0.22 * PULSE);
        q.y += 0.12 - abs(q.x) * 0.55;
        s = smoothstep(0.72, 0.64, length(q));
        c = mix(vec3(1.0, 0.15, 0.4), tint, 0.15);
    } else if (mode < 4.5) {
        // Happy: two arcs.
        vec2 q = p - vec2(0.0, 0.0);
        for (int i = 0; i < 2; i++) {
            vec2 e = q - vec2(i == 0 ? -0.36 : 0.36, -0.08);
            s += smoothstep(0.07, 0.03, abs(length(e) - 0.2)) * step(0.0, e.y);
        }
    } else if (mode < 5.5) {
        s = hash(floor(uv * vec2(64.0, 48.0)) + floor(TIME * 24.0)) * 0.7;
        c = vec3(0.7, 0.8, 1.0);
    } else {
        // The cover of the song, or an old advertisement.
        vec4 art = texture(u_cover, vec2(uv.x, 0.5 + (0.5 - uv.y) * look.y));
        s = 1.0;
        c = art.a > 0.5 ? lin(art.rgb) : texture(u_print, mix(vec2(0.0), vec2(0.2), uv)).rgb;
    }
    float line = 0.78 + 0.22 * sin(uv.y * 150.0), roll = 1.0 + 0.10 * smoothstep(0.9, 1.0, fract(uv.y * 0.5 - TIME * 0.21));
    float edge = smoothstep(1.02, 0.9, max(abs(p.x), abs(p.y)));
    return (c * s + tint * 0.07) * line * roll * edge;
}

void main() {
    if (FLIP && v_at.z < FLOOR + 0.004) discard;
    vec4 look = row(0), tint = row(1);
    vec3 v = normalize(EYE - v_at), n = normalize(v_n), base = lin(v_tint.rgb), c;
    if (dot(n, v) < 0.0 && v_kind != 1) n = -n;
    // Parts that are painted in exactly this grey-free red may be coloured.
    float ao = v_tint.a, rough = v_mat.x, metal = v_mat.y;
    float far = own[1].w;
    if (v_kind == 8) {
        // An animal made of light: thin wires with points where they cross. look.x: how much of
        // it is there, look.y: how much it flickers. The music runs along its body.
        vec2 wide = fwidth(v_uv) + 1e-5, d2 = abs(fract(v_uv - 0.5) - 0.5) / wide;
        float dense = smoothstep(0.22, 0.55, max(wide.x, wide.y)), along = (v_uv.x - own[2].x) / max(own[2].z - own[2].x, 1e-3);
        float line = mix(1.0 - min(min(d2.x, d2.y) / 1.25, 1.0), 0.42, dense), node = (1.0 - min(length(d2) / 2.6, 1.0)) * (1.0 - dense);
        float rim = pow(1.0 - abs(dot(n, v)), 2.5), beat = band(0.04 + 0.9 * along), pulse = exp(-pow((fract(TIME * 0.45) * 1.5 - 0.2 - along) * 7.0, 2.0));
        float row_ = floor(v_at.z * 2.2), gone = step(hash(row_ + floor(TIME * 14.0) * 3.7), look.y) * 0.8;
        float here = smoothstep(0.0, 0.06, look.x * 1.06 - fract(hash(floor(v_uv)) * 0.35 + along * 0.65)) * (1.0 - gone);
        vec3 hue_ = base * tint.rgb;
        c = hue_ * (line * (0.30 + 1.5 * v_mat.z + 1.5 * beat + 1.2 * pulse) + rim * 0.35 + 0.030) + mix(hue_, vec3(luma(hue_)) * 2.0, 0.5) * node * (0.5 + 2.4 * beat + pulse);
        float dim = exp(-FOG.w * distance(v_at, EYE) * 0.5) * (gl_FrontFacing ? 1.0 : 0.45);
        o_color = vec4(min(c * here * tint.a * dim * (0.85 + 0.15 * sin(v_at.z * 9.0 - TIME * 5.0)), vec3(12.0)), 0.0);
        return;
    }
    if (v_kind == 1) {
        // A strand per cell of the uv map, thinner towards its tip.
        vec2 q = v_uv * 420.0, id = floor(q);
        float h = hash(id), tip = 0.35 + 0.65 * h;
        vec2 f = fract(q) - 0.5 + (hash2(id) - 0.5) * 0.35;
        float r = length(f) * 2.0, thin = 1.0 - v_shell / tip;
        if (v_shell > 0.05 && (thin <= 0.0 || r > 0.25 + 0.95 * thin)) discard;
        // Light on hair runs along the strands.
        vec3 t = normalize(v_comb + n * 0.35 + (h - 0.5) * 0.12);
        float self = mix(0.35, 1.0, v_shell) * ao;
        vec3 l = around(normalize(mix(n, v_comb, 0.25)));
        vec3 rim = around(normalize(reflect(-v, n)));
        float edge = pow(1.0 - max(dot(n, v), 0.0), 3.0);
        c = base * (0.75 + 0.5 * h) * l * self * 1.2;
        c += (rim + l * 0.3) * edge * self * 0.42;
        vec3 gloss = vec3(0.0);
        for (int i = 0; i < 8; i++) {
            vec4 a = g[30 + i * 2];
            if (a.w <= 0.0) break;
            vec3 d = a.xyz - v_at;
            float r2 = dot(d, d), k = max(0.0, 1.0 - r2 / (a.w * a.w));
            vec3 to = d / sqrt(r2 + 1e-4), hv = normalize(to + v);
            k *= k / (0.25 + r2);
            float th = dot(t, hv), sh = sqrt(max(1.0 - th * th, 0.0)), wrap = max(dot(n, to) * 0.6 + 0.4, 0.0);
            vec3 col = g[31 + i * 2].rgb * k;
            c += base * col * wrap * self + col * (pow(sh, 60.0) * 0.13 + pow(max(-dot(v, to), 0.0), 3.0) * edge * 1.5) * wrap * self;
        }
    } else if (v_kind == 2) {
        // The eye of an animal: slit, iris with fibres, light that comes back at night, a wet spot.
        vec2 q = v_uv * 2.0 - 1.0;
        float r = length(q), a = atan(q.y, q.x), open = look.x;
        float slit = length(q / vec2(mix(0.10, 0.52, open), 0.62));
        float iris = smoothstep(0.80, 0.74, r), fibre = 0.65 + 0.35 * texture(u_noise, vec2(a * 0.9, r * 0.35)).r + 0.25 * sin(a * 46.0 + r * 9.0) * 0.4;
        vec3 l = around(n);
        vec3 col = mix(tint.rgb * 1.2, tint.rgb * vec3(0.55, 0.9, 0.6), smoothstep(0.35, 0.78, r)) * fibre;
        c = mix(vec3(0.02), col * (l * 0.9 + look.y * (0.45 + 0.55 * smoothstep(0.8, 0.2, r))), iris);
        c = mix(vec3(0.004) + tint.rgb * look.y * 0.05, c, smoothstep(0.92, 1.05, slit));
        c *= smoothstep(1.0, 0.72, r) * 0.6 + 0.4;
        vec3 gloss = vec3(0.0);
        moving(v_at, n, v, 0.08, gloss);
        vec3 ref = reflect(-v, n);
        c += gloss + around(ref) * (0.05 + 0.6 * pow(1.0 - max(dot(n, v), 0.0), 4.0)) + around(normalize(vec3(ref.xy, 0.3))) * smoothstep(0.93, 0.965, dot(ref, normalize(vec3(-0.35, -0.5, 0.8)))) * 1.6;
    } else if (v_kind == 3) {
        vec3 gloss = vec3(0.0);
        moving(v_at, n, v, 0.12, gloss);
        float f = 0.04 + 0.7 * pow(1.0 - max(dot(n, v), 0.0), 4.0);
        c = screen(v_uv, look, tint.rgb) * tint.a + around(reflect(-v, n)) * f + gloss * 0.6 + base * around(n) * 0.05;
    } else if (v_kind == 9) {
        // An umbrella with a lamp in its shaft. uv: from the middle to the edge, and around it, one
        // number per panel. look: light, how wet it is, where a ring of light runs, how strong.
        float r = v_uv.x, p = fract(v_uv.y), rib = min(p, 1.0 - p), wide = max(fwidth(v_uv.y), 1e-3);
        bool below = dot(normalize(v_n), v) < 0.0;
        float through = look.x * (0.07 + 1.75 * exp(-r * 2.9) + 0.30 * smoothstep(0.88, 1.0, r)) * (0.70 + 0.30 * sin(p * 3.1416));
        through += look.w * exp(-pow((r - look.z) * 6.0, 2.0));
        through *= mix(1.0, 0.25, smoothstep(0.035 / max(r, 0.12) + wide, 0.0, rib));
        vec3 gloss = vec3(0.0), l = around(n) + moving(v_at, n, v, 0.22, gloss), ref = around(normalize(reflect(-v, n)));
        // Drops sit on the cloth and catch the signs.
        vec2 q = vec2(r * 26.0, v_uv.y * (3.0 + 14.0 * r)), id = floor(q), f = fract(q) - 0.5 - (hash2(id) - 0.5) * 0.5;
        float drop_ = smoothstep(0.30, 0.12, length(f)) * step(0.55, hash(id + 3.0)) * look.y * (below ? 0.0 : 1.0) * smoothstep(0.16, 0.05, max(fwidth(q.x), wide * 12.0));
        float edge = pow(1.0 - abs(dot(n, v)), 3.0);
        vec3 deep_ = tint.rgb * (0.35 + 0.65 * tint.rgb), white = mix(deep_, vec3(luma(tint.rgb)) * 1.8, 0.45 * exp(-r * 6.0));
        c = white * through * (below ? 1.5 : 1.0) + deep_ * l * 0.16 * ao + ref * (0.05 + 0.5 * edge) + gloss * (0.35 + 1.5 * drop_) + (ref + l) * drop_ * 0.30;
    } else if (v_kind == 5) {
        c = base * tint.rgb * tint.a * (0.6 + 0.6 * max(dot(n, v), 0.0));
    } else {
        vec3 gloss = vec3(0.0), l = around(n) + moving(v_at, n, v, clamp(rough, 0.12, 1.0), gloss);
        float edge = pow(1.0 - max(dot(n, v), 0.0), 3.0);
        vec3 ref = around(normalize(reflect(-v, n)));
        c = base * l * ao * (1.0 - metal * 0.7);
        c += ref * mix(vec3(0.05), base, metal) * mix(1.6, 0.35, rough) * ao;
        c += (ref + l * 0.5) * edge * mix(0.65, 0.35, rough) * ao;
        c += gloss * mix(vec3(0.25), base + 0.1, metal) * ao + base * v_mat.z * tint.a * 3.0;
    }
    if (v_kind == 4) {
        float f = 0.06 + 0.9 * pow(1.0 - max(dot(n, v), 0.0), 3.0);
        o_color = vec4(air(around(reflect(-v, n)) * f + base * 0.02, v_at), 0.10 + f * 0.4);
        return;
    }
    o_color = vec4(air(min(c, vec3(12.0)), v_at), 1.0);
}
