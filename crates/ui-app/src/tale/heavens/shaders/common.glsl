uniform sampler2D u_press, u_noise;
in vec2 v_p;
out vec4 o_color;

float band(int i) { return g[3 + i / 4][i % 4]; }
float bandat(float x) {
    x = clamp(x, 0.0, 1.0) * 31.0;
    int i = int(x);
    return mix(band(i), band(min(i + 1, 31)), fract(x));
}
float sat(float x) { return clamp(x, 0.0, 1.0); }
// Clouds, number of the leaf, way to its middle, way to its edge. One tile is 256 units.
vec4 leaf(vec2 p) { return texture(u_noise, p / 256.0); }
float cloud(vec2 p) { return texture(u_noise, p / 256.0).r; }
// The same without the edges that show when it is stretched a lot.
float silk(vec2 p) {
    // Cubic, in four looks: anything simpler is flat at every point of the noise, and lines drawn
    // along its heights then show a grid.
    vec2 i = floor(p - 0.5), f = p - 0.5 - i, f2 = f * f, f3 = f2 * f;
    vec2 w0 = (1.0 - 3.0 * f + 3.0 * f2 - f3) / 6.0, w1 = (4.0 - 6.0 * f2 + 3.0 * f3) / 6.0, w3 = f3 / 6.0;
    vec2 a = w0 + w1, b = 1.0 - a, low = i - 0.5 + w1 / a, high = i + 1.5 + w3 / b;
    #define LOOK(x, y) textureLod(u_noise, vec2(x, y) / 256.0, 0.0).r
    return (LOOK(low.x, low.y) * a.x + LOOK(high.x, low.y) * b.x) * a.y + (LOOK(low.x, high.y) * a.x + LOOK(high.x, high.y) * b.x) * b.y;
}
float fbm(vec2 p) {
    return cloud(p) * 0.52 + cloud(turn(p, 0.6) * 2.07 + 40.0) * 0.28 + cloud(turn(p, 1.3) * 4.1 + 90.0) * 0.20;
}
float hash(vec2 p) {
    vec3 q = fract(vec3(p.xyx) * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}
vec2 hash2(vec2 p) { return vec2(hash(p), hash(p + 71.7)); }

// How much of the new print has come through here.
float came(vec2 p) {
    if (FRESH < 0.5 || g[11].z >= 1.0) return 1.0;
    float k = g[11].z, kind = g[11].w;
    float n = fbm(p * 0.35 + SEED * 300.0);
    if (kind < 0.5) {
        // Rings that spread from a point, like in a pond.
        float d = length(p - g[11].xy) / length(vec2(WIDE, 1000.0));
        float r = d + (n - 0.5) * 0.10;
        float ring = 0.5 + 0.5 * sin(d * 190.0);
        return smoothstep(-0.02, 0.05, k * 1.35 - r - 0.13 * ring);
    }
    if (kind < 1.5) {
        // Broad brush strokes, one below the other.
        vec2 q = turn(p, -0.10);
        float row = floor(q.y / 74.0);
        float hair = cloud(vec2(q.x * 0.10, q.y * 5.0 + row * 40.0));
        float way = hash(vec2(row, SEED * 91.0)) < 0.5 ? q.x : WIDE - q.x;
        float r = way / WIDE * 0.72 + 0.30 * hash(vec2(row, 7.0)) + 0.11 * hair;
        return smoothstep(0.0, 0.03, k * 1.22 - r);
    }
    // Ink that soaks through the paper.
    return smoothstep(0.0, 0.10, k * 1.12 - n * 0.75 - 0.25 * cloud(p * 1.7));
}

// Even line pattern: `f` grows by one per line, `w` is the inked share of it.
float lines(float f, float w, float slope) {
    float d = abs(fract(f) - 0.5);
    float s = max(slope, 1e-4);
    float a = sat((w * 0.5 - d) / s + 0.5);
    // Closer than two pixels nobody sees lines any more, only their tone.
    return mix(a, w, smoothstep(0.32, 0.62, s));
}

// Stars in cells of `size` units; x = brightness, y = colour.
vec2 stars(vec2 p, float size, float share, float r) {
    vec2 c = floor(p / size), sum = vec2(0.0);
    vec2 at = (0.2 + 0.6 * hash2(c + 3.1)) * size;
    float pick = hash(c + 17.7);
    if (pick > share) return sum;
    float big = 0.35 + 0.65 * pow(hash(c + 5.5), 4.0);
    float d = length(p - c * size - at);
    float shine = sat((r * big - d) / (PX * 1.2) + 0.6) + 0.28 * exp(-d / (r * big * 2.2));
    float blink = 0.72 + 0.28 * sin(TIME * (0.7 + 2.0 * hash(c + 9.0)) + 40.0 * pick);
    return vec2(shine * big * blink, hash(c + 23.0));
}
vec3 starlight(float x) { return x < 0.25 ? vec3(1.0, 0.78, 0.55) : x < 0.6 ? vec3(1.0, 0.97, 0.90) : vec3(0.72, 0.84, 1.0); }
vec3 starfield(vec2 p, float dense) {
    vec2 a = stars(p, 23.0, 0.50 * dense, 1.0), b = stars(turn(p, 0.5) + 500.0, 47.0, 0.62 * dense, 1.9), c = stars(turn(p, 1.1) + 900.0, 131.0, 0.6 * dense, 3.4);
    return a.x * starlight(a.y) * 0.75 + b.x * starlight(b.y) * 1.15 + c.x * starlight(c.y) * 1.3;
}

void print(vec3 color, float a) {
    a *= came(v_p);
    o_color = vec4(color * a, a);
}
