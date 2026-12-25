layout(location = 0) in vec3 a_pos;
layout(location = 1) in vec3 a_nrm;
layout(location = 2) in vec4 a_col;
layout(location = 4) in vec4 i_r0;
layout(location = 5) in vec4 i_r1;
layout(location = 6) in vec4 i_r2;
layout(location = 7) in vec4 i_tint;   // rgb albedo gain, w = emission
centroid out vec3 v_wp;
centroid out vec3 v_n;
centroid out vec4 v_c;
centroid out vec4 v_x;
centroid out vec3 v_op;
void main() {
    vec4 p = vec4(a_pos, 1.0);
    v_wp = vec3(dot(i_r0, p), dot(i_r1, p), dot(i_r2, p));
    vec3 n = vec3(dot(i_r0.xyz, a_nrm), dot(i_r1.xyz, a_nrm), dot(i_r2.xyz, a_nrm));
    v_n = n / max(length(n), 1e-5);
    v_c = vec4(a_col.rgb * sqrt(i_tint.rgb), a_col.a);
    // Negative emission marks basalt columns: its magnitude is the heat rising between them.
    v_x = vec4(max(i_tint.w, 0.0), 0.0, max(-i_tint.w, 0.0), 0.0);
    v_op = i_tint.w < 0.0 ? a_pos * vec3(1.0, i_r1.y, 1.0) : v_wp;
    gl_Position = project(v_wp);
}
