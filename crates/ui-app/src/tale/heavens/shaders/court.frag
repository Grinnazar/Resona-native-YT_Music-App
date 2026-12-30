// A ruined round court, seen from its floor: walls run up to a hole full of leaves and stars.
//   u[0] upper and lower end, 0 = walls and sky / 1 = leaves in front
//   u[1] middle of the hole, its radius, how many storeys below it we stand
//   u[2] arches around, turn, direction of the tower, its size
//   u[3] wall in the light, u[4] in the shade, u[5] ink, u[6..9] leaves: light, middle, dark
//   u[9] sky, u[10] lamps; its w: how many windows are lit
//   u[11] leaves (0 to 1), wind, seed, stars. u[12..16] lights: place, reach, strength
//   u[16] a shake that runs up the walls: storey, strength
uniform vec4 u[32];
const float TAU = 6.28318;

// Distances to one storey's drawing. u: along the wall in bays, v: 0 above to 1 below.
// Returns ink, hollow, relief.
vec3 storey(float a, float v, float du, float dv, float kind, float squat) {
    float x = fract(a) - 0.5, ax = abs(x);
    float ink = 0.0, hollow = 0.0, relief = 0.0;
    #define STROKE(d, s, w) ink = max(ink, sat((w) - abs(d) / (s)))
    // Cornice with a row of teeth.
    if (v < 0.17) {
        STROKE(v - 0.012, dv, 1.0); STROKE(v - 0.045, dv, 0.8); STROKE(v - 0.075, dv, 0.8); STROKE(v - 0.165, dv, 0.9);
        relief = v < 0.08 ? 0.55 - v * 5.0 : -0.25;
        if (v > 0.085 && v < 0.15) {
            float t = abs(fract(a * 9.0) - 0.5);
            hollow = sat((t - 0.27) / (du * 9.0) + 0.5) * 0.75;
        }
        return vec3(ink * smoothstep(0.045, 0.012, dv), hollow, relief);
    }
    // Pilasters between the arches.
    float col = ax - 0.40;
    if (col > 0.0) {
        relief = 0.30 - 5.0 * abs(ax - 0.45) * (x > 0.0 ? 1.0 : 0.6);
        STROKE(col, du, 1.1); STROKE(ax - 0.455, du, 0.7);
        STROKE(v - 0.215, dv, 0.9); STROKE(v - 0.245, dv, 0.7); STROKE(v - 0.80, dv, 0.8);
        if (v < 0.245) relief += 0.25;
    } else {
        float wide = kind < 0.35 ? 0.20 : 0.26, top = 0.47, k = squat;
        vec2 q = vec2(x, (v - top) * k);
        float d = v < top ? length(q) - wide : ax - wide;
        float low = v - 0.815;
        d = max(d, low * k);
        hollow = sat(0.5 - d / max(du, dv * k));
        for (int i = 1; i <= 3; i++) if (low < 0.0) STROKE(d - 0.022 * float(i), max(du, dv * k), i == 2 ? 0.6 : 0.95);
        relief = -0.10 + (d < 0.075 && d > 0.0 ? 0.35 : 0.0) - 0.25 * smoothstep(0.14, 0.0, d);
        // Keystone.
        if (v < top - (wide + 0.005) / k && v > top - (wide + 0.085) / k) STROKE(ax - 0.022, du, 0.9);
        // What is left of the window: a post and a small round light above.
        if (hollow > 0.5 && kind > 0.55) {
            float post = max(sat(1.3 - ax / du), sat(1.1 - abs(length(q + vec2(0.0, 0.02)) - 0.11) / du));
            hollow *= 1.0 - 0.75 * post;
        }
        if (kind < 0.35) STROKE(length(vec2(ax - 0.31, (v - 0.30) * k)) - 0.045, du, 0.9);
    }
    // Balustrade.
    if (v > 0.83) {
        STROKE(v - 0.835, dv, 1.1); STROKE(v - 0.865, dv, 0.8); STROKE(v - 0.965, dv, 1.0);
        relief = v < 0.865 ? 0.5 : 0.05;
        if (v > 0.868 && v < 0.96) {
            float s = (v - 0.914) / 0.046, t = abs(fract(a * 8.0) - 0.5);
            hollow = sat((t - 0.17 - 0.16 * s * s) / (du * 8.0) + 0.5);
        }
    }
    return vec3(ink * smoothstep(0.05, 0.012, dv), hollow, relief);
}

vec3 lamps(vec2 p) {
    vec3 sum = vec3(0.0);
    for (int i = 0; i < 4; i++) {
        vec4 l = u[12 + i];
        if (l.w > 0.0) sum += u[10].rgb * l.w / (1.0 + pow(length(p - l.xy) / l.z, 2.0) * 4.0);
    }
    return sum;
}

vec3 masonry(float a, float h, float light, vec2 p, float squat, vec3 lit, float salt) {
    float n = floor(h), v = h - n;
    float du = fwidth(a), dv = fwidth(h);
    // At the seam of the circle the bays jump.
    if (du > 0.5) du = 0.02;
    vec2 id = vec2(floor(a) + salt * 50.0, n);
    float kind = hash(id * 1.37 + u[11].z * 60.0);
    vec3 d = storey(a, v, du, dv, kind, squat);
    float grit = cloud(vec2(a * 40.0, h * 60.0)), stain = cloud(vec2(a * 9.0 + salt * 40.0, h * 7.0));
    float tone = light * 0.62 + d.z * 0.34 + (stain - 0.5) * 0.42 + 0.18;
    // Engraver's hatching in the shade.
    float hatch = lines(h * 26.0 + a * 3.0, 0.42, dv * 26.0);
    tone -= 0.20 * hatch * smoothstep(0.52, 0.20, tone);
    vec3 col = mix(u[4].rgb, lit, sat(tone + 0.07 * (grit - 0.5)));
    col += lamps(p) * (0.55 + 0.5 * d.z) * lit;
    // Lamps behind the windows, each listens to its own part of the music.
    vec3 dark = u[5].rgb;
    float who = hash(id + 9.7);
    if (who < u[10].w && v > 0.2 && v < 0.82) {
        float loud = bandat(fract(who * 57.0));
        dark = mix(dark, u[10].rgb * (0.55 + 0.45 * smoothstep(0.25, 0.8, v)), sat(0.10 + 1.25 * loud * loud));
    }
    col = mix(col, dark, d.y);
    col = mix(col, u[5].rgb, d.x * 0.92);
    return col;
}

// Leaves as if cut from paper; alpha 0 where one can look through.
vec4 leaves(vec2 p, float size, float dense, float salt, float light) {
    vec2 q = p / size;
    float gust = u[11].y;
    q += vec2(cloud(p * 0.10 + vec2(gust * 5.0, salt * 60.0)), cloud(p * 0.10 + vec2(40.0, gust * 4.0 + salt * 90.0))) * 5.5;
    vec4 l = leaf(q * 3.0 + salt * 131.0);
    float lump = fbm(p * 0.36 + salt * 77.0);
    float here = dense + (lump - 0.5) * 2.7 + (l.g - 0.5) * 0.34;
    if (here < 0.5) return vec4(0.0);
    float edge = l.a;
    float crisp = fwidth(edge) + 0.01;
    // Lumps are lit from above left, and every leaf turns its own way.
    float lift = fbm((p + vec2(26.0, 34.0)) * 0.36 + salt * 77.0);
    float tone = 0.42 + (lump - lift) * 5.0 * light + (l.g - 0.5) * 0.62 + (here - 0.5) * 0.22;
    tone += 0.18 * bandat(fract(l.g * 13.0)) ;
    vec3 col = tone < 0.45 ? mix(u[8].rgb, u[7].rgb, smoothstep(0.05, 0.45, tone)) : mix(u[7].rgb, u[6].rgb, smoothstep(0.45, 0.85, tone));
    col = mix(u[5].rgb, col, smoothstep(0.03, 0.03 + crisp * 1.5, edge) * 0.8 + 0.2);
    return vec4(col, 1.0);
}

void main() {
    vec2 p = unseen(v_p);
    vec2 d = p - u[1].xy;
    float r = length(d * vec2(0.88, 1.0)), R = u[1].z;
    float th = atan(d.y, d.x) + u[2].y;
    float wob = 1.0 + 0.012 * sin(th * 5.0 + 1.0);
    float k = r / (R * wob);
    // Leaves gather at the edge of the hole and hang over it.
    float dense = u[11].x * (0.92 * exp(-pow((k - 0.98) / 0.34, 2.0)) + 0.13) - 0.10;
    if (u[0].z > 0.5) {
        dense = u[11].x * (0.72 * exp(-pow((k - 1.02) / 0.24, 2.0)) + 0.06) - 0.10;
        vec4 l = leaves(p, 1.65, dense, 3.0, 1.0);
        if (l.a <= 0.0) discard;
        print(l.rgb + lamps(p) * l.rgb, 1.0);
        return;
    }
    vec3 col;
    if (k < 1.0) {
        col = u[9].rgb * (0.75 + 0.5 * cloud(p * 0.3)) + starfield(p, 1.0) * u[11].w;
        col += u[10].rgb * 0.10 * exp(-k * 2.0);
    } else {
        float h = u[1].w * (1.0 - 1.0 / k);
        h += u[16].y * 0.10 * exp(-pow(h - u[16].x, 2.0) * 3.0);
        float a = th / TAU * u[2].x;
        float light = 0.45 + 0.50 * cos(th - u[2].y - 1.9) - 0.10 * h;
        col = masonry(a, h, light, p, 1.25, u[3].rgb, 0.0);
        float rim = smoothstep(0.0, 0.05, k - 1.0);
        col = mix(u[5].rgb, col, rim);
        // The tower leans into the court.
        vec2 dir = vec2(cos(u[2].z), sin(u[2].z));
        float along = dot(d, dir), across = dot(d, vec2(-dir.y, dir.x));
        float s = along / R;
        if (u[2].w > 0.0 && s > 0.8) {
            float half_ = u[2].w * (0.30 + 0.50 * max(s - 0.98, 0.0)) * R;
            float l = across / half_;
            float hat = 1.02 + 0.10 * (1.0 - l * l);
            if (abs(l) < 1.0) {
                float ang = asin(clamp(l, -1.0, 1.0));
                float bow = 0.055 * cos(ang);
                float t = s - bow - 1.02;
                if (t > 0.0) {
                    float h2 = u[1].w * 1.15 * (1.0 - 1.0 / (1.0 + t * 1.15));
                    float shade = 0.92 - 0.55 * smoothstep(0.1, 1.0, l) - 0.18 * smoothstep(-0.7, -1.0, l);
                    col = masonry(ang * 1.12 + 0.5, h2, shade + 0.18, p, 1.35, vec3(1.0, 0.99, 0.96), 1.0);
                } else if (s > 0.86 + 0.16 * l * l) {
                    // Its dome, with ribs.
                    float m = (s - 0.86 - 0.16 * l * l) / 0.22;
                    float rib = lines(ang * 4.0, 0.12, fwidth(ang * 4.0));
                    col = mix(vec3(0.95), u[4].rgb, 0.75 * smoothstep(-0.2, 1.0, l) + 0.25 * m);
                    col = mix(col, u[5].rgb, max(rib, sat(1.0 - abs(m - 0.03) * 30.0)));
                }
            }
            float side = sat(1.6 - abs(abs(l) - 1.0) * half_ / PX);
            if (s > 1.03) col = mix(col, u[5].rgb, side);
        }
    }
    vec4 l = leaves(p, 1.10, dense, 1.0, 0.8);
    if (l.a > 0.0) {
        float back = k < 1.0 ? 0.80 : 0.95;
        col = l.rgb * back + lamps(p) * l.rgb;
    }
    print(col, 1.0);
}
