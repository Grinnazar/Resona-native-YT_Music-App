in vec2 a_pos;
in vec2 a_uv;
in vec4 a_info;    // kind, age 0..1, seed, heat
in vec4 a_color;
uniform vec4 u_view;
out vec2 v_uv;
out vec2 v_p;
flat out vec4 v_info;
flat out vec4 v_color;

void main() {
    v_uv = a_uv;
    v_p = a_pos;
    v_info = a_info;
    v_color = a_color;
    gl_Position = vec4(a_pos * u_view.xy + u_view.zw, 0.0, 1.0);
}
