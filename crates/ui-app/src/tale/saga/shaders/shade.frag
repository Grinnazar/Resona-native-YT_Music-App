// How much of the lamp and of the open sky reaches every spot. Worked out once for the whole picture and at
// half its size, because it is by far the most work.
uniform sampler2DShadow u_shadow;
uniform sampler2D u_near, u_depth, u_a;
in vec2 v_uv;
out vec4 o_color;

const vec2 DISC[12] = vec2[12](
    vec2(0.204, 0.0), vec2(-0.261, 0.239), vec2(0.040, -0.455), vec2(0.328, 0.429), vec2(-0.603, -0.106), vec2(0.572, -0.363),
    vec2(-0.190, 0.711), vec2(-0.365, -0.700), vec2(0.791, 0.284), vec2(-0.809, 0.373), vec2(0.383, -0.853), vec2(0.288, 0.936));

// Share of the lamp that can be seen from here.
float lit(vec3 p, vec3 n, mat2 turn) {
    vec3 d = p + n * 0.03 - LAMP;
    vec3 q = vec3(dot(d, g[19].xyz), dot(d, g[20].xyz), dot(d, g[21].xyz));
    if (q.z < 1.2) return 1.0;
    float here = 1.0 / q.z;
    vec2 size = vec2(g[19].w, g[20].w), uv = (q.xy * here - g[22].xy) * size + 0.5;
    if (any(lessThan(uv, vec2(0.0))) || any(greaterThan(uv, vec2(1.0)))) return 1.0;
    // Along a flat sheet one over the distance changes evenly: that way it never shades itself.
    vec3 m = vec3(dot(n, g[19].xyz), dot(n, g[20].xyz), dot(n, g[21].xyz));
    vec2 slope = clamp(m.xy / min(dot(m, q), -0.05), -0.12, 0.12);
    float sum = 0.0, count = 0.0, wide = LAMP_WIDE * here * 1.1;
    for (int i = 0; i < 8; i++) {
        vec2 o = turn * DISC[i + 4] * wide;
        float b = texture(u_near, uv + o * size).r, there = here + dot(slope, o);
        if (b * (1.0 - 0.10 * there) > there) { sum += b - there; count += 1.0; }
    }
    float soft = count > 0.0 ? min(LAMP_WIDE * sum / count, 0.05) : 0.0;
    vec2 r = max(vec2(soft), 1.3 / (size * vec2(textureSize(u_shadow, 0))));
    float light = 0.0, bias = 0.02 * here * here;
    for (int i = 0; i < 12; i++) {
        vec2 o = turn * DISC[i] * r;
        float there = max(here + dot(slope, o) + bias, 1e-3);
        light += texture(u_shadow, vec3(uv + o * size, (g[22].z + g[22].w * there) * 0.5 + 0.5));
    }
    return light / 12.0;
}

// Darkness that gathers around everything that lies on top of something else.
float hollow(vec3 p, vec3 n, mat2 turn) {
    vec3 d = p - EYE;
    float far_ = dot(d, AHEAD), here = 1.0 / far_;
    vec3 q = vec3(dot(d, RIGHT.xyz), dot(d, UP.xyz), far_), m = vec3(dot(n, RIGHT.xyz), dot(n, UP.xyz), dot(n, AHEAD));
    vec2 slope = clamp(m.xy / min(dot(m, q), -0.05), -0.12, 0.12), size = 0.5 / vec2(RIGHT.w, UP.w), uv = v_uv;
    float wide = clamp(0.95 * here, 0.012, 0.09), dark = 0.0;
    for (int i = 0; i < 12; i++) {
        vec2 o = (turn * DISC[i] + vec2(-0.30, 0.38)) * wide * (i < 5 ? 0.45 : 1.0);
        float s = texture(u_depth, uv + o * size).r * 2.0 - 1.0;
        float gap = 1.0 / max(here + dot(slope, o), 1e-3) - g[49].y / (s - g[49].x);
        dark += smoothstep(0.05, 0.45, gap) * (1.0 - 0.75 * smoothstep(3.0, 14.0, gap));
    }
    return dark / 12.0;
}

void main() {
    ivec2 at = ivec2(gl_FragCoord.xy);
    float s = texelFetch(u_depth, at, 0).r * 2.0 - 1.0, far_ = g[49].y / (s - g[49].x);
    vec4 face = texelFetch(u_a, at, 0);
    vec2 to = v_uv * 2.0 - 1.0;
    vec3 ray = AHEAD + RIGHT.xyz * (to.x * RIGHT.w) + UP.xyz * (to.y * UP.w), p = EYE + ray * far_;
    vec3 n = normalize(face.xyz * 1023.0 - 512.0);
    if (dot(n, ray) > 0.0) n = -n;
    mat2 turn = spin(6.2832 * fract(52.9829189 * fract(dot(gl_FragCoord.xy, vec2(0.06711056, 0.00583715)))));
    float seen = dot(n, LAMP - p) > 0.0 ? lit(p, n, turn) : 0.0;
    float open = face.w < 0.5 ? 1.0 : 1.0 - hollow(p, n, turn) * 0.92;
    o_color = vec4(seen, open, 1.0 / far_, 1.0);
}
