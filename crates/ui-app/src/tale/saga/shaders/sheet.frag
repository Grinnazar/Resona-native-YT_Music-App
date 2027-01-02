// Paper in the light of one large lamp, with soft shadows of everything in front of it.
#ifdef HALF
in vec2 v_model;
flat in vec4 v_cut;
// Torn, not cut with a knife: how far inside the edge a point is.
float inside() {
    vec2 way = vec2(-v_cut.y, v_cut.x);
    float s = dot(v_model, way) * 26.0, i = floor(s);
    float rough = mix(hash(i + v_cut.z * 71.0), hash(i + 1.0 + v_cut.z * 71.0), s - i) * 0.045;
    return dot(v_model, v_cut.xy) - v_cut.z - rough;
}
#endif
#ifdef DEPTH
void main() {
#ifdef HALF
    if (inside() < 0.0) discard;
#endif
}
#elif defined(FACE)
in vec3 v_normal;
flat in vec4 v_tint;
out vec4 o_color;
// Which way a sheet faces. Margins have no dark corners.
void main() {
#ifdef HALF
    if (inside() < 0.0) discard;
#endif
    o_color = vec4((normalize(v_normal) * 511.0 + 512.0) / 1023.0, v_tint.w < 0.0 ? 0.0 : 1.0);
}
#else
uniform sampler2DArray u_paper;
uniform sampler2D u_a;
in vec3 v_at, v_normal, v_along, v_high;
in vec4 v_color;
in vec2 v_uv, v_edge;
flat in vec4 v_tint;
flat in float v_kind;
out vec4 o_color;

// What `shade.frag` found, from those of the four nearest spots that lie on this sheet. A thing too thin to
// have a spot of its own is lit.
vec2 light_here() {
    float here = gl_FragCoord.w;
    vec2 size = vec2(textureSize(u_a, 0)), k = size / SIZE, p = gl_FragCoord.xy * k - 0.5;
    vec2 low = clamp(floor(p), vec2(0.0), size - 2.0), f = clamp(p - low, 0.0, 1.0), g_ = 1.0 - f, grow = vec2(dFdx(here), dFdy(here)) / k;
    ivec2 at = ivec2(low);
    vec3 a = texelFetch(u_a, at, 0).xyz, b = texelFetchOffset(u_a, at, 0, ivec2(1, 0)).xyz;
    vec3 c = texelFetchOffset(u_a, at, 0, ivec2(0, 1)).xyz, d = texelFetchOffset(u_a, at, 0, ivec2(1, 1)).xyz;
    // How far each of them lies in front of this sheet or behind it.
    float first = here - dot(grow, f);
    vec4 miss = (first + vec4(0.0, grow.x, grow.y, grow.x + grow.y) - vec4(a.z, b.z, c.z, d.z)) * (1500.0 / here), w = 1.0 + miss * miss;
    w = (vec4(g_.x * g_.y, f.x * g_.y, g_.x * f.y, f.x * f.y) + 0.01) / (w * w);
    return (a.xy * w.x + b.xy * w.y + c.xy * w.z + d.xy * w.w + 1e-4) / (w.x + w.y + w.z + w.w + 1e-4);
}

void main() {
    float white = 0.0;
#ifdef HALF
    float in_ = inside();
    if (in_ < 0.0) discard;
    white = 1.0 - smoothstep(v_cut.w * 0.8, v_cut.w, in_);
#endif
    vec3 see = normalize(EYE - v_at), n = normalize(v_normal);
    if (dot(n, see) < 0.0) n = -n;
    vec3 even = n;
    int kind = int(v_kind + 0.5);
    float layer = kind == 7 ? 2.0 : v_kind;
    vec4 grain = texture(u_paper, vec3(v_uv, layer), -0.4);
    vec2 bump = grain.xy * 2.0 - 1.0;
    if (kind == 7 || kind == 4) bump = bump.yx;
    float rough = kind == 0 ? 0.55 : kind == 1 ? 1.15 : kind == 3 ? 1.5 : kind == 5 ? 0.5 : 0.95;
    n = normalize(n + (v_along * bump.x + v_high * bump.y) * rough * (1.0 - 0.6 * v_edge.x));
    vec3 c = v_color.rgb;
    float shade = grain.z - 0.5;
    c *= 1.0 + shade * (kind == 0 ? 0.30 : 0.62);
    // Where paper was folded its colour is worn off.
    if (kind == 1) c = mix(c, vec3(0.62, 0.60, 0.56), smoothstep(0.60, 0.86, grain.z) * 0.20);
    c = mix(c, vec3(0.80, 0.77, 0.71), white);

    vec2 found = light_here();
    vec3 l = normalize(LAMP - v_at);
    float face = dot(n, l), seen = dot(even, l) > 0.02 ? found.x : 0.0, away = distance(EYE, v_at);
    // The shadows of clouds on the sky are only a breath.
    seen = mix(seen, 1.0, 0.62 * smoothstep(26.0, 46.0, away));
    float open = v_tint.w < 0.0 ? 1.0 : found.y;
    vec3 light = LAMP_COLOR * (max(face * 0.92 + 0.08, 0.0) * seen * mix(0.72, 1.0, open));
    light += mix(BELOW, ABOVE, n.y * 0.5 + 0.5) * open;
    vec3 shine = vec3(0.0);
    if (v_edge.y > 0.0) {
        vec3 h = normalize(l + see);
        float k = max(dot(n, h), 0.0);
        shine = LAMP_COLOR * seen * (pow(k, 60.0) * 1.8 + pow(k, 9.0) * 0.40) * v_edge.y;
    }
    for (int i = 0; i < 8; i++) {
        vec4 a = g[29 + i * 2];
        if (a.w <= 0.0) break;
        vec3 d = a.xyz - v_at;
        float far_ = length(d), q = far_ / a.w;
        if (q < 1.0) {
            float f = (1.0 - q * q) * (1.0 - q * q) / (1.0 + 14.0 * q * q);
            vec3 to = d / max(far_, 1e-3);
            light += g[30 + i * 2].rgb * f * (max(dot(n, to), 0.0) * 0.8 + 0.2) * mix(1.0, open, 0.5);
            shine += g[30 + i * 2].rgb * f * pow(max(dot(n, normalize(to + see)), 0.0), 24.0) * v_edge.y;
        }
    }
    // What burns is not lit by its own light as well: that would turn red to pink.
    light *= 1.0 - 0.85 * smoothstep(0.7, 1.1, v_color.a);
    vec3 color = c * light + shine * mix(vec3(1.0), c * 1.6, 0.55);
    // A cut edge catches the light.
    color += c * LAMP_COLOR * seen * v_edge.x * 0.10;
    color += v_color.rgb * v_color.a * (1.0 + shade * 0.8);
    color = mix(color, HAZE, (1.0 - exp(-max(away - CLEAR, 0.0) * DENSE)) * (1.0 - 0.7 * min(v_color.a, 1.0)));
    o_color = vec4(mix(color, vec3(1.25, 1.2, 1.1), max(v_tint.w, 0.0)), 1.0);
}
#endif
