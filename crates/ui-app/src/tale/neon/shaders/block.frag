in vec3 v_at;
in vec3 v_p;
flat in vec3 v_half;
flat in vec3 v_n;
flat in vec3 v_x;
flat in vec3 v_y;
flat in vec4 v_color;
flat in vec4 v_glow;
flat in vec4 v_pic;
flat in vec4 v_turn;
flat in ivec2 v_id;
flat in float v_seed;
out vec4 o_color;

vec3 lit(vec3 base, vec3 n, vec3 v, float rough, float metal) {
    vec3 gloss = vec3(0.0);
    vec3 around = mix(BELOW, ABOVE, n.z * 0.5 + 0.5);
    vec3 l = moving(v_at, n, v, rough, gloss) + around;
    float rim = pow(1.0 - max(dot(n, v), 0.0), 4.0);
    return base * l + gloss * mix(vec3(0.12), base, metal) + around * rim * 0.25;
}

// Rows of windows; some are lit, and they follow the bands like an equaliser.
vec3 windows(vec2 p, vec2 size, float seed, vec3 v, inout vec3 base) {
    vec2 cell = vec2(1.5, 1.9) * (0.85 + 0.5 * hash(seed + 3.0)), q = p / cell, id = floor(q), f = fract(q);
    float cols = floor(size.x * 2.0 / cell.x);
    if (abs(p.x) > size.x - 0.5 || p.y > size.y * 2.0 - 1.2 || p.y < 0.6) return vec3(0.0);
    float shape = hash(seed + 7.0);
    vec2 edge = shape < 0.33 ? vec2(0.16, 0.24) : shape < 0.66 ? vec2(0.04, 0.32) : vec2(0.30, 0.10);
    vec2 aa = fwidth(q) + 1e-4;
    vec2 in_ = smoothstep(edge - aa, edge + aa, f) * smoothstep(edge - aa, edge + aa, 1.0 - f);
    float pane = in_.x * in_.y / (1.0 + max(aa.x, aa.y) * 1.5);
    float rnd = hash(id + seed * 17.0), side = hash(seed + id.x * 1.7);
    // Each column is a band; its windows light up from below.
    float tall = (id.y * cell.y) / max(size.y * 2.0, 1.0);
    float bar = band(fract(side * 0.9 + 0.05)) * v_glow.w;
    float on = smoothstep(0.02, -0.02, tall - bar) * step(rnd, 0.86);
    float home = step(rnd, 0.16 + 0.22 * LEVEL);
    base *= 1.0 - pane * 0.75;
    vec3 warm = mix(vec3(1.0, 0.62, 0.32), vec3(0.65, 0.8, 1.0), step(0.6, hash(rnd * 91.0)));
    vec3 room = warm * (0.35 + 0.65 * hash(rnd * 47.0)) * home * 0.55 * (0.7 + 0.6 * f.y);
    return (room + v_glow.rgb * on * (0.55 + 0.6 * f.y)) * pane;
}

// Height of the water in the pool.
float pool(vec2 q) {
    float h = 0.0, r = length(q), a = atan(q.y, q.x);
    for (int i = 0; i < 6; i++) {
        vec4 w = g[46 + i];
        if (w.w <= 0.0) continue;
        float d = length(q - w.xy) - w.z, wide = 0.10 + 0.07 * w.z;
        h += w.w * cos(clamp(d / wide * 2.2, -9.0, 9.0)) * exp(-d * d / (wide * wide * 2.5));
    }
    // Sand on a plate draws such figures when the plate is bowed.
    vec4 m = KNOB(3);
    float edge = smoothstep(3.4, 2.2, r) * smoothstep(0.0, 0.5, r);
    h += m.x * cos(r * 5.2 - 0.6) * cos(a * 6.0) * sin(TIME * 9.0) * edge;
    h += m.y * cos(r * 8.4) * cos(a * 10.0 + 0.7) * sin(TIME * 13.0) * edge;
    h += m.z * cos(r * 13.0) * cos(a * 16.0) * sin(TIME * 19.0) * edge;
    return h + 0.004 * sin(q.x * 3.1 + TIME * 0.9) * cos(q.y * 2.7 - TIME * 0.7);
}

void main() {
    if (FLIP && v_at.z < FLOOR + 0.004) discard;
    int kind = v_id.x, face = v_id.y;
    vec3 v = normalize(EYE - v_at), n = v_n;
    vec2 p = v_p.xy, half_ = v_half.xy, uv = p / half_ * 0.5 + 0.5;
    if (dot(n, v) < 0.0) n = -n;
    vec3 base = v_color.rgb, c;
    float rough = abs(v_color.a);
    bool rough_clear = v_color.a < 0.0;
    float near = min(half_.x - abs(p.x), half_.y - abs(p.y));

    if (kind == 0) {
        vec4 t = texture(u_tiles, vec3(p * 0.5 + v_seed, v_pic.x));
        base *= 0.4 + 1.2 * t.r;
        n = normalize(n + (v_x * (t.b * 2.0 - 1.0) + v_y * (t.a * 2.0 - 1.0)) * 0.6);
        c = lit(base, n, v, clamp(rough * (0.4 + t.g * 0.6), 0.08, 1.0), 0.0) + v_glow.rgb * exp(-near * v_glow.w);
    } else if (kind == 1) {
        // Worn stone, scratched by whatever passed here; light sits in its edges and cracks.
        vec4 t = texture(u_tiles, vec3(p * 0.42 + hash(v_seed + float(face)) * 7.0, 2.0)), s = texture(u_tiles, vec3((p * spin(v_seed * 6.0)) * 0.27 + v_seed, 9.0));
        base *= (0.35 + 0.9 * t.r) * (0.45 + 0.8 * s.r);
        n = normalize(n + (v_x * (t.b + s.b - 1.0) + v_y * (t.a + s.a - 1.0)) * 1.1);
        float chip = near + (s.r - 0.5) * 0.10 + (t.r - 0.5) * 0.06;
        float line = exp(-max(chip, 0.0) * 21.0) * (0.45 + 1.1 * s.r), spill = exp(-max(near, 0.0) * 5.5);
        float crack = smoothstep(0.012, 0.0, abs(texture(u_noise, p * 0.17 + v_seed * 3.0 + t.ba * 0.02).r - 0.5)) * smoothstep(0.52, 0.72, texture(u_noise, p * 0.09 + v_seed).g);
        c = lit(base, n, v, clamp(0.35 + 0.5 * t.g, 0.1, 1.0), 0.0) + v_glow.rgb * (line * 1.5 + spill * 0.14 * (0.5 + t.r) + crack * v_glow.w * 0.9);
        c += vec3(luma(v_glow.rgb)) * pow(line, 5.0) * 0.5;
    } else if (kind == 2) {
        // Thick glass over a lamp.
        vec4 t = texture(u_tiles, vec3(uv * 0.6 + hash(v_seed) * 5.0, 9.0));
        float dirt = 0.55 + 0.6 * t.r, border = smoothstep(0.05, 0.075, near), rim = smoothstep(0.02, 0.0, abs(near - 0.09));
        vec2 q = uv - 0.5;
        float hot = exp(-dot(q, q) * 7.0);
        n = normalize(n + (v_x * (t.b * 2.0 - 1.0) + v_y * (t.a * 2.0 - 1.0)) * 0.25);
        c = lit(base * dirt, n, v, 0.25, 0.0) + v_glow.rgb * border * dirt * (0.25 + 1.0 * hot + rim * 1.4) * (face == 4 ? 1.0 : 0.6);
        c += texture(u_mirror, gl_FragCoord.xy / SIZE + (t.ba - 0.5) * 0.02).rgb * (face == 4 && !FLIP ? 0.28 * border : 0.0);
    } else if (kind == 3) {
        vec4 t = texture(u_tiles, vec3(p * 0.09 + v_seed, 2.0));
        base *= 0.35 + 1.0 * t.r;
        vec2 q = vec2(p.x + half_.x, p.y + half_.y);
        vec3 w = face < 4 ? windows(vec2(p.x, q.y), half_, v_seed * 13.0 + float(face), v, base) : vec3(0.0);
        // Pilasters, a crown of light, and the haze of the streets below.
        float rib = smoothstep(0.06, 0.0, abs(fract(p.x / 3.0 + 0.5) - 0.5) * 3.0 - 0.12);
        if (face < 4) base *= 1.0 + rib * 0.5;
        c = lit(base, n, v, 0.7, 0.0) + w;
        float top = half_.y - p.y;
        if (face < 4) c += v_glow.rgb * (exp(-abs(top - 0.5) * 9.0) * 2.2 + exp(-top * 0.35) * 0.05) * v_pic.x;
        c += v_glow.rgb * exp(-(half_.x - abs(p.x)) * 14.0) * v_pic.y * (face < 4 ? 1.0 : 0.0);
    } else if (kind == 4) {
        float r = length(uv - 0.5) * 2.0, a = atan(uv.y - 0.5, uv.x - 0.5);
        if (r > 1.0 || r < 0.03) discard;
        vec2 d = (uv - 0.5) * 2.0;
        if (r < 0.36) c = lit(texture(u_print, mix(v_pic.xy, v_pic.zw, d / 0.36 * 0.5 + 0.5)).rgb, n, v, 0.6, 0.0);
        else {
            // Grooves shine in two wedges that stand still while the record turns.
            float groove = 0.6 + 0.4 * sin(r * 340.0) * smoothstep(0.02, 0.0, fwidth(r)), gap = smoothstep(0.004, 0.0, abs(fract(r * 5.3) - 0.5) - 0.485);
            vec3 along = normalize(v_x * d.x + v_y * d.y);
            float wedge = pow(max(0.0, 1.0 - abs(dot(normalize(cross(n, along)), normalize(v + vec3(0.3, 0.0, 0.8))))), 5.0);
            c = lit(vec3(0.012), n, v, 0.3, 0.0) + (v_glow.rgb * 0.7 + LAMP(0).rgb * 0.02) * wedge * groove * (1.0 - gap * 0.6);
        }
    } else if (kind == 5) {
        vec4 real = texture(u_cover, vec2(uv.x, 1.0 - uv.y));
        // Without a cover there is an old advertisement.
        vec3 art = real.a > 0.5 ? lin(real.rgb) : texture(u_print, mix(v_color.xy, vec2(v_color.z, v_color.w), uv)).rgb;
        // A wall of little lamps up close, a picture from afar.
        vec2 led = uv * v_pic.x;
        float dot_ = v_pic.x > 0.0 ? smoothstep(0.5, 0.25, length(fract(led) - 0.5)) : 1.0, fade = v_pic.x > 0.0 ? clamp(1.2 - 1.6 * max(fwidth(led.x), fwidth(led.y)), 0.0, 1.0) : 0.0;
        c = art * v_glow.rgb * mix(1.0, dot_ * 1.9, fade);
    } else if (kind == 6) {
        vec3 art = texture(u_print, mix(v_pic.xy, v_pic.zw, uv)).rgb;
        c = lit(art * 0.5, n, v, 0.5, 0.0) + art * v_glow.rgb;
    } else if (kind == 7) {
        // Through a door one sees the other world.
        if (v_pic.w > 0.0) {
            // This one is a hole in water.
            vec2 q = (uv - 0.5) * 2.0 * vec2(half_.x / half_.y, 1.0);
            float a = atan(q.y, q.x), lim = v_pic.w * (1.0 + 0.045 * sin(a * 5.0 + TIME * 1.7) + 0.025 * sin(a * 9.0 - TIME * 2.6)), d = lim - length(q);
            if (d < 0.0) discard;
            vec2 slope = (texture(u_noise, uv * 0.5 + TIME * 0.02).rg - 0.5) * 0.10 * v_pic.z + q / max(length(q), 0.01) * sin(d * 16.0 - TIME * 3.0) * exp(-d * 3.5) * 0.05 * v_pic.z;
            c = mix(texture(u_other, uv + slope).rgb, v_glow.rgb, v_glow.w) + v_color.rgb * (exp(-d * 9.0) * 1.6 + exp(-d * 60.0) * 2.0) * v_pic.z;
            o_color = vec4(c, 1.0);
            return;
        }
        c = mix(texture(u_other, uv).rgb, v_glow.rgb, v_glow.w) * v_color.rgb;
        c += LAMP(7).rgb * exp(-near / max(half_.y, 0.1) * 30.0);
        if (v_pic.x > 0.0) c *= mix(1.0, smoothstep(0.55, 0.2, length(fract(uv * v_pic.xy) - 0.5)) * 2.0, v_pic.z);
        o_color = vec4(c, 1.0);
        return;
    } else if (kind == 8) {
        // The sound itself: v_pic.x chooses bars, a line or rings.
        vec3 a = v_glow.rgb;
        float s = 0.0, m = v_pic.x;
        if (m < 0.5) {
            float n_ = v_pic.y, i = floor(uv.x * n_), h = band((i + 0.5) / n_);
            vec2 f = fract(vec2(uv.x * n_, uv.y * v_pic.z));
            float cell = floor(uv.y * v_pic.z) / v_pic.z;
            s = step(0.12, f.x) * step(f.x, 0.88) * step(0.18, f.y) * step(f.y, 0.82) * (step(cell, h) + 0.05);
            a = mix(a, v_color.rgb, uv.y);
        } else if (m < 1.5) {
            float y = (uv.y - 0.5) * 2.0 - wave(uv.x) * 0.75;
            s = exp(-abs(y) * 26.0) * 1.6 + exp(-abs(y) * 5.0) * 0.18;
        } else {
            float r = length((uv - 0.5) * vec2(half_.x / half_.y, 1.0)) * 2.0;
            s = exp(-abs(r - 0.55 - 0.2 * wave(fract(atan(uv.y - 0.5, uv.x - 0.5) / 6.2832 + 0.5))) * 22.0);
        }
        if (rough_clear) {
            o_color = vec4(a * s * v_glow.w * exp(-FOG.w * distance(v_at, EYE)), 0.0);
            return;
        }
        c = a * s * v_glow.w + lit(vec3(0.02), n, v, 0.3, 0.0);
    } else if (kind == 9) {
        float along = face < 4 ? uv.y : 1.0, steps_ = v_pic.x, i = floor(along * steps_) / steps_, f = fract(along * steps_);
        float on = step(i, v_glow.w) * step(0.16, f) * step(f, 0.9) + step(face == 4 ? 0.999 : 2.0, v_glow.w);
        vec3 a = mix(v_glow.rgb, v_pic.yzw, i * i);
        c = lit(base, n, v, 0.4, 0.0) + a * on * 2.0 + a * 0.02;
    } else if (kind == 10) {
        // Thick shining water. The rings run over it, and low notes draw standing patterns.
        vec2 q = v_at.xy, e = vec2(0.02, 0.0);
        if (length(q) > v_pic.x || face != 4) discard;
        float h0 = pool(q), hx = pool(q + e.xy), hy = pool(q + e.yx);
        vec2 slope = vec2(hx - h0, hy - h0) / e.x;
        n = normalize(vec3(-slope, 1.0));
        float f = 0.05 + 0.95 * pow(1.0 - max(dot(n, v), 0.0), 4.0), far = distance(v_at, EYE);
        vec2 bend = vec2(dot(slope, RIGHT.xy), dot(slope, normalize(AHEAD.xy + 1e-4))) * vec2(0.30, 0.45) / (0.6 + far * 0.22);
        vec2 at = gl_FragCoord.xy / SIZE + bend, px = 1.4 / vec2(textureSize(u_mirror, 0));
        vec3 seen = (textureLod(u_mirror, at + px * vec2(0.3, 1.0), 1.0).rgb + textureLod(u_mirror, at - px * vec2(0.3, 1.0), 1.0).rgb + textureLod(u_mirror, at + px * vec2(1.0, -0.3), 1.0).rgb + textureLod(u_mirror, at - px * vec2(1.0, -0.3), 1.0).rgb) * 0.25;
        vec3 gloss = vec3(0.0);
        moving(v_at, n, v, 0.10, gloss);
        // Light from within: brighter where the water stands high and where it is steep.
        float glint = pow(clamp(length(slope) * 1.6, 0.0, 1.0), 2.0), deep = 0.55 + 0.45 * texture(u_noise, q * 0.09 + TIME * 0.01).r;
        float rim = smoothstep(v_pic.x - 0.5, v_pic.x, length(q));
        // Two shades that never mix, like oil in milk; whatever moves the water stirs them.
        vec2 flow = (soft(u_noise, q * 0.045 + vec2(TIME * 0.004, 0.0), 3).rg - 0.5) * 1.6 + slope * 0.10 + h0 * 1.5;
        float oil = soft(u_noise, q * 0.055 + flow * 0.30 - vec2(0.0, TIME * 0.006), 3).r, aa = fwidth(oil) + 0.004;
        float thick = smoothstep(0.50 - aa, 0.50 + aa, oil), skin = smoothstep(0.035, 0.0, abs(oil - 0.50));
        deep *= mix(0.34, 1.25, thick) + skin * 0.55;
        c = v_glow.rgb * (0.30 * deep + 2.2 * max(h0, 0.0) * 6.0 + 0.55 * glint + 0.35 * rim) + v_color.rgb * smoothstep(0.02, 0.07, h0) * 1.4;
        c = c * (1.0 - 0.6 * f) + seen * f * 1.1 + gloss * 0.7;
        o_color = vec4(air(min(c, vec3(12.0)), v_at), 1.0);
        return;
    }
    o_color = vec4(air(min(c, vec3(12.0)), v_at), 1.0);
}
