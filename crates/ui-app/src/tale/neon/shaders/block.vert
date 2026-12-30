// Boxes and cards out of nothing but a list of numbers.
uniform sampler2D u_data;
uniform int u_base;
out vec3 v_at;
out vec3 v_p;
flat out vec3 v_half;
flat out vec3 v_n;
flat out vec3 v_x;
flat out vec3 v_y;
flat out vec4 v_color;
flat out vec4 v_glow;
flat out vec4 v_pic;
flat out vec4 v_turn;
flat out ivec2 v_id;
flat out float v_seed;

vec4 row(int i) { i += u_base + gl_InstanceID * 6; return texelFetch(u_data, ivec2(i & 255, i >> 8), 0); }

void main() {
    vec4 a = row(0), b = row(1);
    v_turn = row(2);
    v_color = row(3);
    v_glow = row(4);
    v_pic = row(5);
    int face = gl_VertexID / 6, k = gl_VertexID % 6;
    vec2 q = vec2(k == 1 || k == 2 || k == 4 ? 1.0 : -1.0, k == 2 || k == 4 || k == 5 ? 1.0 : -1.0);
    // Front, back, right, left, top, bottom.
    vec3 n, x, y;
    if (face == 0) { n = vec3(0.0, -1.0, 0.0); x = vec3(1.0, 0.0, 0.0); y = vec3(0.0, 0.0, 1.0); }
    else if (face == 1) { n = vec3(0.0, 1.0, 0.0); x = vec3(-1.0, 0.0, 0.0); y = vec3(0.0, 0.0, 1.0); }
    else if (face == 2) { n = vec3(1.0, 0.0, 0.0); x = vec3(0.0, 1.0, 0.0); y = vec3(0.0, 0.0, 1.0); }
    else if (face == 3) { n = vec3(-1.0, 0.0, 0.0); x = vec3(0.0, -1.0, 0.0); y = vec3(0.0, 0.0, 1.0); }
    else if (face == 4) { n = vec3(0.0, 0.0, 1.0); x = vec3(1.0, 0.0, 0.0); y = vec3(0.0, 1.0, 0.0); }
    else { n = vec3(0.0, 0.0, -1.0); x = vec3(1.0, 0.0, 0.0); y = vec3(0.0, -1.0, 0.0); }
    v_half = vec3(dot(abs(x), b.xyz), dot(abs(y), b.xyz), dot(abs(n), b.xyz));
    vec3 p = (n + x * q.x + y * q.y) * b.xyz;
    // From here on: along the face, up the face.
    v_p = vec3(q * v_half.xy, 0.0);
    v_n = turn(v_turn, n);
    v_x = turn(v_turn, x);
    v_y = turn(v_turn, y);
    v_at = a.xyz + turn(v_turn, p);
    v_id = ivec2(int(a.w + 0.5), face);
    v_seed = b.w;
    gl_Position = place(v_at);
    // A card has no sides.
    if (b.y <= 0.0 && face > 0) gl_Position = vec4(2.0, 2.0, 2.0, 1.0);
}
