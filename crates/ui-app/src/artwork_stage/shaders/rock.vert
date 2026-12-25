layout(location = 0) in vec3 a_pos;
layout(location = 1) in vec3 a_nrm;
layout(location = 2) in vec4 a_col;
out vec3 v_wp;
out vec3 v_n;
out vec4 v_c;
void main() {
    v_wp = a_pos;
    v_n = a_nrm;
    v_c = a_col;
    gl_Position = project(a_pos);
}
