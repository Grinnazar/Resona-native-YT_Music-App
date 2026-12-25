layout(location = 0) in vec4 i_a;   // xyz, radius
layout(location = 1) in vec4 i_b;
layout(location = 2) in vec4 i_c;   // rgb, specular (negative = emissive)
centroid out vec3 v_wp;
centroid out vec3 v_n;
centroid out vec4 v_c;
centroid out vec4 v_x;
centroid out vec3 v_op;

// 8 sides x 5 bands: cap, cap, body, cap, cap.
const float RING_T[6] = float[6](0.0, 0.0, 0.0, 1.0, 1.0, 1.0);
const float RING_A[6] = float[6](-1.5708, -0.70, 0.0, 0.0, 0.70, 1.5708);

void main() {
    int band = gl_VertexID / 48;
    int side = (gl_VertexID % 48) / 6;
    int k = gl_VertexID % 6;
    int up = (k == 1 || k == 2 || k == 4) ? 1 : 0;
    int rt = (k == 2 || k == 4 || k == 5) ? 1 : 0;
    vec3 ax = i_b.xyz - i_a.xyz;
    float len = length(ax);
    vec3 d = len > 1e-5 ? ax / len : vec3(0.0, 1.0, 0.0);
    vec3 u = normalize(cross(d, abs(d.y) < 0.9 ? vec3(0.0, 1.0, 0.0) : vec3(1.0, 0.0, 0.0)));
    vec3 w = cross(d, u);
    float ang = float(side + rt) / 8.0 * TAU;
    float t = RING_T[band + up], el = RING_A[band + up];
    vec3 rad = u * cos(ang) + w * sin(ang);
    vec3 n = rad * cos(el) + d * sin(el);
    float r = mix(i_a.w, i_b.w, t);
    v_wp = mix(i_a.xyz, i_b.xyz, t) + n * r;
    v_n = n;
    v_c = vec4(sqrt(max(i_c.rgb, 0.0)), max(i_c.w, 0.0));
    v_x = vec4(i_c.w < 0.0 ? -i_c.w : 0.0, 0.0, 0.0, 0.0);
    v_op = v_wp;
    gl_Position = project(v_wp);
}
