// Ballistic lava thrown out of the crater. Every droplet loops through its own launch.
out vec2 v_q;
flat out vec4 v_e;
flat out vec4 v_col;
flat out float v_kind;

void main() {
    float id = float(gl_InstanceID);
    vec4 h = hash41(id * 0.77 + 11.0);
    int k = gl_VertexID % 6;
    vec2 q = vec2((k == 1 || k == 2 || k == 4) ? 1.0 : -1.0, (k == 2 || k == 4 || k == 5) ? 1.0 : -1.0);
    float life = 2.6 + 3.4 * h.x;
    float cyc = U_TIME / life + h.y;
    float age = fract(cyc) * life;
    vec4 r = hash41(id * 3.3 + floor(cyc) * 17.0);
    float f = U_FOUNTAIN;
    float a = r.x * TAU;
    // Mostly a tight jet with a wide skirt of bombs.
    float spread = mix(0.10, 0.55, r.y * r.y * r.y);
    float v0 = (95.0 + 115.0 * r.z) * sqrt(max(f, 0.0));
    vec3 vel = vec3(cos(a) * spread, 1.0, sin(a) * spread) * v0;
    const float g = 34.0;
    vec3 P = U_CRATER + vec3(cos(a), 0.0, sin(a)) * 28.0 * r.w + vel * age;
    P.y += -30.0 - 0.5 * g * age * age;
    vec3 v = vel - vec3(0.0, g * age, 0.0);
    float dist = max(dot(P - U_CAM, U_FWD), 0.1);
    float px = dist * U_TANF * 2.0 / U_RES.y;
    float rad = max(mix(2.2, 6.0, r.w * r.w), px * 1.1);
    vec2 s = vec2(dot(v, U_RIGHT), dot(v, U_UP)) * 0.16;
    float sl = length(s);
    vec2 ax = s / max(sl, 1e-4);
    vec2 off = vec2(-ax.y, ax.x) * q.x * rad + ax * q.y * (rad + sl * 0.5);
    float cool = age / life;
    v_q = q;
    v_e = vec4(cool, r.x, 0.0, 0.0);
    v_kind = 0.0;
    float on = smoothstep(0.02, 0.10, f) * smoothstep(1.0, 0.7, cool);
    v_col = vec4(heat(1.35 - 0.85 * cool) * 1.5, on);
    gl_Position = on > 0.001 ? project(P + U_RIGHT * off.x + U_UP * off.y) : vec4(2.0, 2.0, 2.0, 1.0);
}
