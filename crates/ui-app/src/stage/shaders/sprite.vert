#define MAX_BONES 32
in vec2 a_pos;     // canvas px * 8
in vec2 a_uv;
in vec4 a_bone;
in vec4 a_weight;
uniform vec4 u_view;
uniform vec4 u_bones[MAX_BONES * 2];
out vec2 v_uv;
out vec2 v_p;

void main() {
    vec3 p = vec3(a_pos * 0.125, 1.0);
    vec4 rx = vec4(0.0), ry = vec4(0.0);
    for (int i = 0; i < 4; i++) {
        int b = int(a_bone[i] + 0.5) * 2;
        rx += u_bones[b] * a_weight[i];
        ry += u_bones[b + 1] * a_weight[i];
    }
    v_p = vec2(dot(rx.xyz, p), dot(ry.xyz, p));
    v_uv = a_uv;
    gl_Position = vec4(v_p * u_view.xy + u_view.zw, 0.0, 1.0);
}
