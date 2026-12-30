// Hills drawn with nothing but lines. Each hill is printed on its own, so trees can stand between.
//   u[0] upper and lower end of this print, 0 = sky / 1 = hill, share of ink
//   sky:  u[1] top, u[2] horizon and its height, u[3] stars, rings, rays
//         u[4] middle of the light, its size and strength, u[5] its colour
//   hill: u[1] paper near, u[2] paper far, u[3] ink near, u[4] ink far, their w: from which R to which
//         u[5], u[6] and u[20] crest, u[7] middle of the view, way walked, way aside, lines per depth
//         u[8..12] whirls: X, Z, size, spin. u[12..16] waves: X, Z, radius, strength
//         u[16] path: aside, half width, bends, how clear. u[17] haze and how much, u[18] dots, warp, seed
uniform vec4 u[32];
const float SLANT = 3.1;

float crest(float x) {
    return u[5].x + u[5].y * sin(x * u[5].z + u[5].w) + u[6].x * sin(x * u[6].y + u[6].z) + u[20].x * sin(x * u[20].y + u[20].z);
}

void sky(vec2 p) {
    float t = sat(p.y / u[2].w);
    vec3 col = mix(u[1].rgb, u[2].rgb, t * t * (3.0 - 2.0 * t));
    // Laid on with a dry roller.
    float roll = cloud(vec2(p.x * 0.16, p.y * 2.1)) - 0.5;
    col += col * roll * 0.10;
    vec2 d = p - u[4].xy;
    float r = length(d), size = u[4].z;
    float shine = exp(-r / (size * 5.0)) * u[4].w;
    if (u[3].y > 0.0) {
        // Rings around the light, engraved, and they listen to the music.
        float f = (r - size * 1.6) / 17.0;
        float hair = cloud(vec2(atan(d.y, d.x) * 60.0, floor(f) * 31.0));
        float loud = bandat(f / 26.0);
        float w = (0.10 + 0.34 * loud) * smoothstep(0.24, 0.52, hair + 0.25 * loud) * exp(-f / 17.0) * step(0.0, f);
        col = mix(col, u[5].rgb, lines(f, w, fwidth(f)) * u[3].y);
    }
    if (u[3].z > 0.0) {
        float a = atan(d.y, d.x) / 6.28318 * 42.0;
        float ray = lines(a, 0.34, fwidth(a)) * smoothstep(size * 1.3, size * 3.0, r) * exp(-r / (size * 9.0));
        col = mix(col, u[5].rgb, ray * u[3].z);
    }
    col += u[5].rgb * shine * 0.55;
    col += starfield(p, 1.0) * u[3].x * smoothstep(1.05, 0.55, t);
    print(col, 1.0);
}

void main() {
    vec2 p = unseen(v_p);
    if (u[0].z < 0.5) { sky(p); return; }
    float top = crest(p.x), px = PX / EYE.z;
    float R = p.y - top + u[6].w;
    float cover = sat((p.y - top) / px + 0.5);
    if (cover <= 0.0) discard;
    R = max(R, 4.0);
    float X = (p.x - u[7].x) / R + u[7].z, Z = u[7].y - log(R) * SLANT;
    float far = 1.0 - smoothstep(u[1].w, u[2].w, R);
    float seed = u[18].z;

    // The land rolls: its lines lie closer on one side of every swell.
    vec2 g0 = vec2(X, Z);
    float n1 = cloud(g0 * vec2(9.0, 13.0) + seed * 100.0) - 0.5, n2 = cloud(g0 * vec2(31.0, 37.0) + 60.0 + seed * 77.0) - 0.5;
    float f = Z + (n1 * 2.6 + n2 * 0.55) * u[18].y;
    float swell = 0.0, ring = 0.0, inside = 0.0;
    vec2 around = vec2(0.0);
    for (int i = 0; i < 4; i++) {
        vec4 w = u[8 + i];
        if (w.z <= 0.0) continue;
        vec2 d = vec2(X - w.x, Z - w.y);
        float r = length(d);
        float in_ = smoothstep(w.z * 1.55, w.z * 0.50, r);
        if (in_ <= 0.0) continue;
        // Rings are not quite round and wander with the spin.
        float a = atan(d.y, d.x);
        float odd = (cloud(vec2(cos(a + w.w), sin(a + w.w)) * 14.0 + float(i) * 50.0) - 0.5) * 0.34 * r;
        f = mix(f, w.y + r + odd, in_);
        float loud = bandat(r / (w.z * 1.2));
        ring = max(ring, in_ * loud);
        swell += in_ * 0.10;
        // The brush goes round with the whirl.
        if (in_ > inside) { inside = in_; around = vec2(cos(a + w.w), sin(a + w.w)) * (14.0 + 9.0 * r); }
    }
    float wave = 0.0;
    for (int i = 0; i < 4; i++) {
        vec4 w = u[12 + i];
        if (w.w <= 0.0) continue;
        float r = length(vec2(X - w.x, Z - w.y)) - w.z;
        wave += w.w * exp(-r * r * 9.0);
        f += w.w * 0.16 * r * exp(-r * r * 7.0);
    }
    f *= u[7].w;
    float slope = fwidth(f);
    // A brush that runs dry: long gaps along the lines, frayed edges.
    float row = floor(f);
    float hair = cloud(vec2(X * 26.0 + row * 57.0, row * 13.0 + seed * 40.0));
    if (inside > 0.0) hair = mix(hair, cloud(around + row * vec2(57.0, 23.0)), smoothstep(0.3, 0.7, inside));
    float fray = cloud(p * 0.9 + 30.0) - 0.5;
    float w = u[0].w + (hair - 0.5) * 0.42 + fray * 0.20 + swell + 0.34 * ring + 0.30 * wave;
    w *= 1.0 - 0.55 * far;
    float ink = lines(f, clamp(w, 0.05, 0.94), slope);

    vec3 paper = mix(u[1].rgb, u[2].rgb, far), color = mix(u[3].rgb, u[4].rgb, far);
    // Light lies on the back of every swell.
    paper *= 1.0 + n1 * 0.22;
    vec3 col = mix(paper, color * (0.92 + 0.30 * n2 + 0.35 * wave), ink * mix(1.0, 0.62, far));
    // Dots, as if pressed with a coarse stone.
    vec4 dot_ = leaf(vec2(X * R, p.y * 1.3 + Z * 60.0) * 1.9);
    float dots = u[18].x * mix(0.35, 1.0, far) * smoothstep(0.36, 0.20, dot_.b + 0.45 * (n1 + 0.25 * fray));
    col = mix(col, u[4].rgb * 0.55, dots * 0.55);
    // The path.
    if (u[16].w > 0.0) {
        float mid = u[16].x + (cloud(vec2(Z * 9.0 + u[16].z, 7.0)) - 0.5) * 2.6;
        float half_ = u[16].y * (0.85 + 0.4 * fray + 0.3 * (cloud(vec2(Z * 60.0, X * 40.0)) - 0.5));
        float d = (half_ - abs(X - mid)) * R;
        float on = sat(d / px * 0.35 + 0.5) * u[16].w;
        float worn = smoothstep(0.62, 0.70, cloud(vec2(X * 60.0, Z * 34.0)));
        col = mix(col, mix(u[1].rgb * 1.10, paper, worn * 0.7), on);
    }
    // Dark lip along the crest, then haze.
    float lip = 1.0 - sat((p.y - top) / (px * 1.2 + 0.7));
    col = mix(col, color * 0.55, lip * 0.75);
    col = mix(col, u[17].rgb, u[17].w * (1.0 - smoothstep(0.0, 120.0, p.y - top) * 0.6));
    print(col, cover);
}
