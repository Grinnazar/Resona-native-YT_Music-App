layout(location = 0) in vec3 a_pos;
layout(location = 1) in vec3 a_nrm;
layout(location = 2) in vec4 a_col;
layout(location = 3) in vec4 a_bones;
layout(location = 4) in vec4 a_weights;
uniform sampler2D u_bones;
uniform int u_first;
centroid out vec3 v_wp;
centroid out vec3 v_n;
centroid out vec4 v_c;
centroid out vec4 v_x;
centroid out vec3 v_op;
void main() {
    int row = u_first + gl_InstanceID;
    vec4 r0 = vec4(0.0), r1 = vec4(0.0), r2 = vec4(0.0);
    for (int k = 0; k < 4; k++) {
        float w = a_weights[k];
        if (w <= 0.0) continue;
        int b = int(a_bones[k] + 0.5) * 3;
        r0 += texelFetch(u_bones, ivec2(b, row), 0) * w;
        r1 += texelFetch(u_bones, ivec2(b + 1, row), 0) * w;
        r2 += texelFetch(u_bones, ivec2(b + 2, row), 0) * w;
    }
    vec4 tint = texelFetch(u_bones, ivec2(72, row), 0);   // rgb gain, eye/skin emission
    vec4 misc = texelFetch(u_bones, ivec2(73, row), 0);   // molten amount, seed, detail scale, scale
    vec4 p = vec4(a_pos, 1.0);
    v_wp = vec3(dot(r0, p), dot(r1, p), dot(r2, p));
    v_n = normalize(vec3(dot(r0.xyz, a_nrm), dot(r1.xyz, a_nrm), dot(r2.xyz, a_nrm)));
    v_c = vec4(a_col.rgb * sqrt(tint.rgb), a_col.a);
    v_x = vec4(tint.w, misc.x, misc.y, misc.z);
    v_op = a_pos + misc.y;
    gl_Position = project(v_wp);
}
