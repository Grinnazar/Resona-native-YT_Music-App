// Light in the air: strips that always face the camera, or lie on the ground.
uniform sampler2D u_data;
uniform int u_base;
out vec3 v_p;
out vec3 v_at;
flat out vec4 v_color;
flat out vec4 v_extra;
flat out int v_kind;
out float v_thin;

vec4 row(int i) { i += u_base + gl_InstanceID * 4; return texelFetch(u_data, ivec2(i & 255, i >> 8), 0); }

void main() {
    vec4 a = row(0), b = row(1);
    v_color = row(2);
    v_extra = row(3);
    v_kind = int(b.w + 0.5);
    vec2 q = vec2(gl_VertexID & 1, gl_VertexID >> 1) * 2.0 - 1.0;
    vec3 way = b.xyz - a.xyz, mid = (a.xyz + b.xyz) * 0.5;
    float len = length(way) * 0.5, r = a.w;
    // A line never gets thinner than a dot of the screen, only fainter.
    v_thin = 1.0;
    float wide = 1.0;
    if (v_kind == 1 || v_kind == 11) {
        vec3 end = v_kind == 1 ? (q.x < 0.0 ? a.xyz : b.xyz) : mid;
        float least = distance(end, EYE) * UP.w * (v_kind == 1 ? 2.6 : 1.7) / SIZE.y;
        v_thin = min(r / least, 1.0);
        wide = max(least / r, 1.0);
        if (v_kind == 11) { r *= wide; wide = 1.0; }
    }
    vec3 x, y;
    if (v_kind == 7 || v_kind == 9) { x = vec3(1.0, 0.0, 0.0); y = vec3(0.0, 1.0, 0.0); len = 0.0; }
    else if (len > 1e-4) { x = way / (len * 2.0); y = cross(x, EYE - mid); y = dot(y, y) > 1e-9 ? normalize(y) : UP.xyz; }
    else { x = RIGHT.xyz; y = UP.xyz; }
    // A cone is wide at its end.
    if (v_kind == 8) wide = mix(0.12, 1.0, q.x * 0.5 + 0.5);
    float over = v_kind == 8 ? 0.0 : r;
    v_p = vec3(q.x * (len + over) / r, q.y, len / r);
    v_at = mid + x * q.x * (len + over) + y * q.y * r * wide;
    gl_Position = place(v_at);
}
