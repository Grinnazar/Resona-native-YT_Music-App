layout(location = 0) in vec4 i_p;
layout(location = 1) in vec4 i_s;
layout(location = 2) in vec4 i_c;
layout(location = 3) in vec4 i_e;
out vec2 v_q;
flat out vec4 v_e;
flat out vec4 v_col;
flat out float v_kind;

void main() {
    int k = gl_VertexID % 6;
    vec2 q = vec2((k == 1 || k == 2 || k == 4) ? 1.0 : -1.0, (k == 2 || k == 4 || k == 5) ? 1.0 : -1.0);
    vec3 P = i_p.xyz;
    float dist = max(dot(P - U_CAM, U_FWD), 0.1);
    // Never thinner than a pixel and a bit, so distant sparks do not flicker.
    float px = dist * U_TANF * 2.0 / U_RES.y;
    float r = max(i_p.w, px * (i_s.w < 0.5 ? 1.1 : 0.6));
    vec2 s = vec2(dot(i_s.xyz, U_RIGHT), dot(i_s.xyz, U_UP));
    float sl = length(s);
    vec2 ax = sl > 1e-5 ? s / sl : vec2(0.0, 1.0);
    if (i_s.w > 1.5 && i_s.w < 3.5) ax = vec2(cos(i_e.z), sin(i_e.z));
    vec2 side = vec2(-ax.y, ax.x);
    float half_len = r + sl * 0.5;
    vec2 off = side * q.x * r + ax * q.y * half_len;
    vec3 wp = P + U_RIGHT * off.x + U_UP * off.y;
    v_q = q;
    v_e = i_e;
    v_col = i_c;
    v_kind = i_s.w;
    gl_Position = project(wp);
}
