// Embers and ash wrapped in a box around the camera, animated entirely on the GPU.
out vec2 v_q;
flat out vec4 v_e;
flat out vec4 v_col;
flat out float v_kind;

void main() {
    float id = float(gl_InstanceID);
    vec4 h = hash41(id * 1.37 + 3.1);
    vec4 h2 = hash41(id * 2.11 + 71.7);
    int k = gl_VertexID % 6;
    vec2 q = vec2((k == 1 || k == 2 || k == 4) ? 1.0 : -1.0, (k == 2 || k == 4 || k == 5) ? 1.0 : -1.0);
    bool ash = h2.w < 0.22;

    float z = 2.6 + 44.0 * h.z * h.z;
    float half_w = z * U_TANF * U_ASPECT * 1.15;
    float lo = U_CAM.y - z * 0.30, span = z * 0.98;
    float speed = (0.05 + 0.10 * h.w) * (ash ? -0.35 : 1.0);
    float y = fract(h.y + G[31].x * speed);
    float t = U_TIME;
    float sw = sin(t * (0.6 + h2.x) + h.x * TAU + y * 7.0) * 0.6 + sin(t * (1.5 + h2.y * 1.4) + h.y * 20.0) * 0.22;
    float sx = cos(t * (0.6 + h2.x) + h.x * TAU + y * 7.0) * 0.6;
    float x = fract(h.x + G[31].y * (0.02 + 0.03 * h2.z)) * 2.0 - 1.0;
    vec3 P = vec3(U_CAM.x * 0.5 + x * half_w + sw * z * 0.05, lo + y * span, z);
    vec3 v = vec3(sx * 0.6 + G[31].z, (ash ? -0.5 : 1.0) * (0.9 + 1.2 * h.w), 0.0) * 0.024 * (0.4 + 1.3 * U_INTENSITY);

    float px = z * U_TANF * 2.0 / U_RES.y;
    float r = max(mix(0.0035, 0.0125, h2.y * h2.y * h2.y) * (ash ? 1.6 : 1.0), px * 0.85);
    vec2 s = vec2(dot(v, U_RIGHT), dot(v, U_UP)) * (0.35 + 0.65 * h2.x);
    float sl = length(s);
    vec2 ax = s / max(sl, 1e-5);
    vec2 off = vec2(-ax.y, ax.x) * q.x * r + ax * q.y * (r + sl * 0.5);
    float life = smoothstep(0.0, 0.12, y) * smoothstep(1.0, 0.55, y);
    float flick = 0.55 + 0.45 * sin(t * (7.0 + 9.0 * h2.z) + h.w * TAU);
    float temp = mix(0.55, 1.15, h2.x) * (1.0 - 0.45 * y);
    // A few embers burn sulphur blue.
    vec3 c = h2.z > 0.93 ? vec3(0.12, 0.38, 1.6) : heat(temp);
    v_q = q;
    v_e = vec4(y, h.w, h.x * TAU + t * (h.w - 0.5) * 3.0, 0.0);
    if (ash) {
        v_kind = 3.0;
        v_col = vec4(U_FOG_COOL * 0.35 + 0.012, 0.75 * life * G[32].z);
    } else {
        v_kind = 0.0;
        v_col = vec4(c * 1.5 * flick, life * G[31].w);
    }
    gl_Position = project(P + U_RIGHT * off.x + U_UP * off.y);
}
