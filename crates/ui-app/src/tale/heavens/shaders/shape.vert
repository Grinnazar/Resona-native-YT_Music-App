in vec2 a_at;
in vec4 a_color;
out vec2 v_p;
out vec4 v_color;
void main() {
    v_p = seen(a_at);
    v_color = a_color;
    gl_Position = place(v_p);
}
