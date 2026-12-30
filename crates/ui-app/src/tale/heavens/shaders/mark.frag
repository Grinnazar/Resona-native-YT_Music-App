in vec2 v_q;
flat in vec4 v_a, v_b, v_c;
flat in vec2 v_len;

vec3 unpack(float v) {
    return vec3(mod(v, 256.0), mod(floor(v / 256.0), 256.0), floor(v / 65536.0)) / 255.0;
}

void main() {
    float kind = v_a.z, px = v_len.y, len = v_len.x, a = v_b.a;
    vec3 col = v_b.rgb;
    vec2 q = v_q;
    bool light = v_c.w > 0.5;
    if (kind < 0.5) {
        float t = sat(q.x / max(len, 1e-4));
        float r = mix(v_a.x, v_a.y, t);
        float d = length(q - vec2(t * len, 0.0));
        // Thinner than a pixel means paler.
        float r1 = max(r, px * 0.5);
        a *= sat((r1 - d) / px + 0.5) * min(r / r1, 1.0);
    } else if (kind < 1.5) {
        float k = sat(1.0 - length(q) / v_a.x);
        a *= k * k * (0.35 + 0.65 * k * k);
    } else if (kind < 2.5) {
        vec2 s = turn(q, v_c.x);
        float r = v_a.x, far = v_a.y, d = length(q);
        float core = sat((r - d) / px + 0.5) + 0.7 * exp(-d / (r * 1.4));
        vec2 k = abs(s) / far;
        float rays = pow(sat(1.0 - k.x), 5.0) * exp(-abs(s.y) / (r * 0.28 + px * 0.4)) + pow(sat(1.0 - k.y), 5.0) * exp(-abs(s.x) / (r * 0.28 + px * 0.4));
        a *= core + 0.85 * rays;
        col = mix(col, vec3(1.0), sat(core) * 0.6);
    } else if (kind < 3.5) {
        float squash = max(v_c.x, 0.02);
        vec2 e = vec2(q.x, q.y / squash);
        float d = length(e);
        // Real distance to an ellipse, nearly.
        float slope = length(vec2(e.x, e.y / squash)) / max(d, 1e-3);
        float off = abs(d - v_a.x) / max(slope, 1e-3);
        float hair = v_c.y > 0.0 ? cloud(vec2(atan(e.y, e.x) * 90.0, d * 6.0)) : 1.0;
        float h = v_a.y, h1 = max(h, px * 0.5);
        a *= sat((h1 - off) / px + 0.5) * min(h / h1, 1.0) * smoothstep(v_c.y - 0.12, v_c.y + 0.06, hair + 0.02);
    } else if (kind < 4.5) {
        float t = sat(q.x / max(len, 1e-3));
        float w = v_a.x * pow(sin(3.14159 * pow(t, 0.72)), 0.9);
        float in_ = (w - abs(q.y)) * 0.8;
        a *= sat(in_ / px + 0.5);
        vec3 shade = unpack(v_c.x);
        col = mix(col, shade, smoothstep(-px, px, q.y - 0.3 * px));
        float line = max(1.0 - sat((in_ - v_c.y) / px + 0.5), sat((v_c.y * 0.6 - abs(q.y)) / px + 0.5) * step(t, 0.9));
        col = mix(col, shade * 0.25, line * step(0.01, v_c.y));
    } else if (kind < 5.5) {
        // Printed larger than it was engraved: then every leaf is a dab that takes its colour from
        // one place of the plate, and the dabs keep the size of a brush.
        float zoom = 1.0 / max(length(fwidth(q)) * 2048.0, 1e-3), big = smoothstep(1.1, 2.6, zoom) * v_a.w;
        vec4 f = vec4(0.5);
        vec2 qx = dFdx(q), qy = dFdy(q);
        if (big > 0.0) {
            float o = log2(max(zoom, 2.0)) - 1.0, i = floor(o);
            f = leaf(q * 2048.0 * 3.4 * exp2(i));
            vec4 g1 = leaf(q * 2048.0 * 3.4 * exp2(i + 1.0));
            f = mix(f, g1, smoothstep(0.35, 0.65, o - i));
            // Never over the edge of its own plate.
            vec2 cell = floor(q * 8.0) / 8.0;
            q = clamp(q + (vec2(f.g, fract(f.g * 7.31)) - 0.5) * 8.0 * big / 2048.0, cell + 1.5 / 2048.0, cell + 0.125 - 1.5 / 2048.0);
        }
        vec4 t = textureGrad(u_press, q, qx, qy);
        float cover = mix(t.a, smoothstep(0.30, 0.62, t.a), big);
        if (cover < 0.004) discard;
        float line = t.r / max(t.a, 0.01), l = t.g / max(t.a, 0.01);
        l += ((f.g - 0.5) * 0.42 + (0.5 - f.b) * 0.16) * big;
        vec3 lit = unpack(v_b.x), shade = unpack(v_b.y), ink = unpack(v_b.z);
        l = sat(l * (0.5 + v_b.w));
        col = mix(mix(shade, lit, l), ink, line);
        a = v_a.y * cover;
        light = false;
    } else if (kind < 6.5) {
        // Glass: corners depend on its look.
        float t = sat(q.x / max(len, 1e-3)), look = v_c.x;
        float top = 0.25 + 0.5 * fract(look * 7.3), low = 0.25 + 0.5 * fract(look * 3.7);
        float up = t < top ? t / top : (1.0 - t) / (1.0 - top), down = t < low ? t / low : (1.0 - t) / (1.0 - low);
        float y = q.y / v_a.x;
        float in_ = min(up - y, down + y) * v_a.x * 0.8;
        a *= sat(in_ / px + 0.5);
        float rim = 1.0 - sat((in_ - 1.2) / px + 0.5);
        float facet = step(0.0, y - (t - top) * 0.8 * sin(look * 20.0));
        float hue = fract(v_c.y + t * 0.75 + y * 0.18 + facet * 0.21);
        vec3 rainbow = 0.55 + 0.45 * cos(6.2832 * (hue + vec3(0.0, 0.33, 0.67)));
        col = mix(col * (0.7 + 0.5 * facet), rainbow, 0.72) + rim * 0.55;
        a *= 0.34 + 0.32 * facet + 0.5 * rim;
    } else {
        float d = length(q) / v_a.x;
        float in_ = v_a.x - length(q);
        float cover = sat(in_ / px + 0.5);
        vec3 n = vec3(q / v_a.x, sqrt(max(1.0 - d * d, 0.0)));
        float sun = dot(n, normalize(vec3(cos(v_c.y), sin(v_c.y), 0.55)));
        vec3 shade = unpack(v_c.x);
        // Engraved: the darker, the wider the lines that follow the ball.
        float lat = asin(clamp(dot(n.xy, vec2(-sin(v_c.y), cos(v_c.y))), -1.0, 1.0));
        float f = lat * v_c.z;
        float dark = sat(0.62 - sun * 0.85);
        col = mix(col, shade, lines(f, dark, fwidth(f)));
        col = mix(col, shade, 1.0 - sat((in_ - 1.0) / px + 0.5));
        a *= cover;
    }
    if (MIRROR.x > 0.0) {
        float deep = (v_p.y - MIRROR.x) / 300.0;
        float strip = cloud(vec2(v_p.x * 0.25 + TIME * 6.0, v_p.y * 2.6));
        a *= smoothstep(0.10, 0.34, strip + 0.40 - 0.42 * deep);
    }
    a *= came(v_p);
    o_color = vec4(col * a, light ? 0.0 : a);
}
