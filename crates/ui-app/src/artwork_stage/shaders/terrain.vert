layout(location = 0) in vec3 a_pos;
out vec3 v_wp;
void main() {
    v_wp = a_pos;
    gl_Position = project(a_pos);
}
