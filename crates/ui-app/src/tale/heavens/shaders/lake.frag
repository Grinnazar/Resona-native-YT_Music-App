// Willows over still water. Printed in three parts, so trunks and people can stand between:
//   u[0] upper and lower end, 0 = everything in the back / 1 = curtain in front / 2 = skin of the water, water line
//   u[1..4] leaves: light, middle, dark. u[4] depth of the wood, u[5] open water, u[6] ink, u[7] light
//   u[8] how far the wind swings the strands, its phase, where the gust is, how strong
//   u[9] way aside, seed, how much light runs down the strands, stars in the water
//   u[10..14] somebody parts the curtain: place, reach, force. u[14..18] rings on the water
uniform vec4 u[32];
#define LINE u[0].w
const int TIERS = 6;

// Upper end of the strands of one tier: crowns like fountains.
float crown(float x, float tier, float wide, float base, out float id) {
    float c = floor(x / wide), best = 1e5;
    id = 0.0;
    for (int i = -1; i <= 1; i++) {
        float n = c + float(i);
        vec2 h = hash2(vec2(n, tier * 17.0 + u[9].y * 90.0));
        float d = (x - (n + 0.5 + (h.x - 0.5) * 0.7) * wide) / wide;
        float y = base + (h.y - 0.5) * 170.0 + d * d * 330.0;
        if (y < best) { best = y; id = n + tier * 100.0; }
    }
    return best;
}

float swing(float x, float h, float tier) {
    float k = pow(clamp(h / 600.0, 0.0, 1.4), 1.4);
    float s = u[8].x * (sin(u[8].y + x * 0.0052 + tier) + 0.45 * sin(u[8].y * 1.73 + x * 0.013 + tier * 2.0));
    float g = (x - u[8].z) / 260.0;
    s += u[8].w * exp(-g * g) * (1.0 + 0.25 * sin(u[8].y * 5.0 + x * 0.03));
    return s * k;
}

// One tier of strands; alpha 0 where one can look through.
vec4 strands(vec2 p, int i, bool front) {
    float t = float(i), near = t / float(TIERS - 1);
    float slide = u[9].x * mix(0.25, 1.0, near);
    float wide = mix(230.0, 400.0, near), id;
    float base = front ? mix(-60.0, -170.0, fract(t * 0.6)) : mix(-150.0, 260.0, near);
    float x0 = p.x + slide, h0 = p.y - base;
    float x = x0 - swing(p.x, h0, t);
    float part_ = 0.0;
    for (int k = 0; k < 4; k++) {
        vec4 w = u[10 + k];
        if (w.w <= 0.0) continue;
        vec2 d = vec2(p.x - w.x, (p.y - w.y) * 0.55);
        float f = exp(-dot(d, d) / (w.z * w.z));
        x -= sign(d.x + 0.01) * f * w.w * w.z * 0.75 * smoothstep(0.0, 14.0, abs(d.x));
        part_ = max(part_, f * w.w);
    }
    float thick = mix(8.0, 14.0, near) * (front ? 1.3 : 1.0);
    // They do not hang like organ pipes.
    x += (cloud(vec2(x * 0.45, t * 23.0)) - 0.5) * thick * 3.0;
    float n = floor(x / thick);
    vec2 h = hash2(vec2(n, t * 31.0 + 3.0));
    float top = crown((n + 0.5) * thick, t, wide, base, id);
    float drop_ = p.y - top;
    if (drop_ < 0.0) return vec4(0.0);
    // Ragged lower ends, in groups.
    float bunch = cloud(vec2((n + 0.5) * thick * 0.16, 77.0 + t * 30.0));
    float len;
    if (front) {
        len = 800.0 * (smoothstep(0.50, 0.86, bunch) + 0.10 * h.x) - 40.0;
        // Never in front of somebody we want to see.
        float c = (p.x - u[18].x) / u[18].y;
        len = mix(len, min(len, u[18].z - top + 90.0 * h.y), exp(-c * c * c * c));
    } else {
        // All curtains end above the water, some low, some high.
        float low = LINE - mix(130.0, 26.0, near) - 210.0 * smoothstep(0.42, 0.80, bunch) - 50.0 * h.x * h.x + 40.0 * (cloud(vec2(n * 5.0, t * 60.0)) - 0.5);
        len = low - top;
    }
    float end = (len - drop_) / 60.0;
    if (end < 0.0) return vec4(0.0);
    // Leaves in pairs, like a braid.
    float pitch = thick * 0.62;
    float a = (x / thick - n - 0.5) * 2.0, side = step(0.0, a);
    float v = drop_ / pitch + abs(a) * -1.25 + h.y * 9.0;
    float m = floor(v), f = fract(v);
    float look = hash(vec2(n * 7.0 + side, m));
    float body = min(1.0, end * 2.0 + 0.25) * (0.92 - 0.42 * f * f) * (0.86 + 0.22 * look);
    float e = PX / thick * 2.0;
    float cover = sat((body - abs(a)) / e + 0.5);
    if (cover <= 0.0) return vec4(0.0);
    // Light falls on the crowns and gets lost further down.
    float patch_ = cloud(vec2(x * 0.16, p.y * 0.07) + t * 50.0);
    float lit = 1.05 * exp(-drop_ / 150.0) + 0.24 * near + (patch_ - 0.5) * 1.15 + (look - 0.5) * 0.36 + (h.x - 0.5) * 0.40 - 0.16 * side;
    lit -= (0.40 * (1.0 - near) + 0.10) * smoothstep(0.0, 300.0, drop_);
    if (front) lit = lit * 0.55 - 0.05;
    float ear = bandat(fract(p.x / WIDE + hash(vec2(id, 3.0)) * 0.12));
    lit += 0.30 * ear * ear;
    vec3 col = lit < 0.42 ? mix(u[3].rgb, u[2].rgb, smoothstep(-0.05, 0.42, lit)) : mix(u[2].rgb, u[1].rgb, smoothstep(0.42, 1.0, lit));
    float ink = max(smoothstep(0.80, 0.97, f), sat(1.0 - abs(a) / (e + 0.10)) * 0.55);
    col = mix(col, u[3].rgb * 0.55, ink * 0.62 * smoothstep(1.4, 0.5, e));
    // Light that runs down single strands with the music.
    float pick = hash(vec2(n, t + 0.5));
    if (pick < 0.09 && u[9].z > 0.0) {
        float loud = bandat(fract(pick * 11.1 * 7.0));
        float go = fract(TIME * (0.10 + 0.12 * h.y) + h.x) * (len + 80.0);
        float bead = exp(-abs(drop_ - go) / 9.0) + 0.5 * exp(-max(go - drop_, 0.0) / 60.0) * step(drop_, go);
        col += u[7].rgb * bead * (0.15 + 1.2 * loud) * u[9].z;
    }
    col *= 1.0 - 0.25 * part_;
    return vec4(col, cover);
}

vec3 wood(vec2 p) {
    // Far behind: dark crowns, and the open lake shines through below.
    float n = cloud(vec2(p.x * 0.5 + u[9].x * 0.1, p.y * 0.12)), s = cloud(vec2(p.x * 2.6, p.y * 0.3));
    vec3 col = mix(u[4].rgb, u[3].rgb, 0.55 * n + 0.35 * s * s);
    float edge = LINE - 165.0 + 90.0 * (cloud(vec2(p.x * 0.35, 5.0)) - 0.5) + 60.0 * s;
    float open_ = smoothstep(0.0, 6.0, p.y - edge);
    return mix(col, u[5].rgb * (0.82 + 0.3 * smoothstep(LINE - 150.0, LINE, p.y)), open_);
}

vec3 grove(vec2 p) {
    vec3 col = wood(p);
    for (int i = TIERS - 1; i >= 0; i--) {
        vec4 s = strands(p, i, false);
        if (s.a > 0.0) {
            // What is behind a soft edge is dark enough not to be missed.
            return mix(p.y > LINE - 170.0 ? wood(p) : u[3].rgb * 0.6, s.rgb, s.a);
        }
    }
    return col;
}

float rings(vec2 p, out float shine) {
    float bend_ = 0.0;
    shine = 0.0;
    for (int i = 0; i < 4; i++) {
        vec4 w = u[14 + i];
        if (w.w <= 0.0) continue;
        float d = length(vec2(p.x - w.x, (p.y - w.y) * 3.4)) - w.z;
        float e = exp(-d * d / 900.0) * w.w;
        bend_ += e * sin(d * 0.28);
        shine += e * smoothstep(0.2, 0.9, sin(d * 0.28));
    }
    return bend_;
}

void main() {
    vec2 p = unseen(v_p);
    if (u[0].z > 1.5) {
        // The skin of the water: fine lines that get wider towards us.
        float d = p.y - LINE;
        if (d < 0.0) discard;
        float shine, b = rings(p, shine);
        float f = log(d + 26.0) * 17.0 + 0.5 * cloud(vec2(p.x * 0.22 + TIME * 5.0, d * 0.3)) + b * 0.5;
        float hair = cloud(vec2(p.x * 0.42 + floor(f) * 37.0 - TIME * 4.0, floor(f) * 23.0));
        float l = lines(f, 0.30 * smoothstep(0.46, 0.66, hair), fwidth(f));
        float shore = exp(-d / 9.0);
        vec3 col = mix(u[6].rgb, u[7].rgb, sat(shine));
        float a = max(l * 0.62, shine * 0.75);
        a = max(a, shore * 0.8);
        print(mix(col, u[6].rgb, shore * (1.0 - sat(shine))), a * 0.9);
        return;
    }
    if (u[0].z > 0.5) {
        for (int i = 2; i >= 0; i--) {
            vec4 s = strands(p, i, true);
            if (s.a > 0.0) { print(s.rgb * 0.86, s.a); return; }
        }
        discard;
    }
    if (p.y < LINE) { print(grove(p), 1.0); return; }
    float d = p.y - LINE, shine, b = rings(p, shine);
    vec2 q = vec2(p.x + (cloud(vec2(p.x * 0.10 + TIME * 3.0, d * 2.2 - TIME * 7.0)) - 0.5) * (6.0 + d * 0.16) + b * 14.0, LINE - d * 1.22);
    vec3 col = grove(q);
    vec3 deep = u[5].rgb;
    // Water is darker, and torn into strips further down.
    float strip = cloud(vec2(p.x * 0.30 + TIME * 5.0, d * 2.1));
    col = mix(col * 0.74, mix(u[4].rgb, deep, 0.35), smoothstep(0.52, 0.80, strip + d / 1500.0));
    col = mix(col, deep, 0.16);
    vec3 night = starfield(vec2(p.x, d * 1.6) + b * 9.0, 1.0);
    col += night * u[9].w * (1.0 - smoothstep(0.10, 0.42, dot(col, vec3(0.3, 0.6, 0.1)))) * smoothstep(0.0, 60.0, d);
    print(col, 1.0);
}
