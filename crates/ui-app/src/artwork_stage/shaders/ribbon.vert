layout(location = 0) in vec3 a_pos;
layout(location = 1) in vec4 a_t;
layout(location = 2) in vec4 a_c;
centroid out vec3 v_wp;
centroid out vec4 v_t;
centroid out vec4 v_c;
void main() {
    v_wp = a_pos;
    v_t = a_t;
    v_c = a_c;
    gl_Position = project(a_pos);
}
