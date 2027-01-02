uniform vec4 u[12];
uniform sampler2D u_sprites; // three texels per sprite: (pos, axis) (width, shape, p0, p1) (rgb, solid)
uniform int u_base;

out vec2 v_p;
out vec2 v_q;           // position inside the sprite in points, x along its axis
flat out vec2 v_half;   // half size along and across the axis
flat out vec2 v_dir;    // direction of the axis
flat out vec4 v_shape;  // shape, p0, p1, random value
flat out vec4 v_color;

void main() {
    int i = (gl_InstanceID + u_base) * 3;
    vec4 a = texelFetch(u_sprites, ivec2(i % 510, i / 510), 0);
    vec4 b = texelFetch(u_sprites, ivec2(i % 510 + 1, i / 510), 0);
    vec4 c = texelFetch(u_sprites, ivec2(i % 510 + 2, i / 510), 0);
    float len = length(a.zw);
    v_dir = len > 1e-4 ? a.zw / len : vec2(1.0, 0.0);
    v_half = vec2(len > 1e-4 ? len : b.x, b.x);
    v_shape = vec4(b.y, b.z, b.w, fract(float(gl_InstanceID) * 0.6180339));
    v_color = c;
    float s = b.y;
    // Room for whatever reaches beyond the nominal size.
    vec2 room = vec2(1.0);
    if (s > 1.5 && s < 2.5) room.x += b.x;                  // stem: round ends
    else if (s > 2.5 && s < 3.5) room.x += b.x;             // streak: glowing head
    else if (s > 4.5 && s < 5.5) room += b.x * (b.z + 1.0); // star: rays
    else if (s > 5.5 && s < 6.5) room += vec2(b.x * 0.5, b.x); // flame
    else if (s > 6.5 && s < 7.5) room += 3.0;               // playhead: its shadow
    else if (s > 7.5 && s < 8.5) room += b.x * 1.5;         // beam: soft edges
    else if (s > 8.5) room = vec2(0.0);                     // cut-out: exactly its picture
    vec2 corner = vec2((gl_VertexID & 1) == 0 ? -1.0 : 1.0, (gl_VertexID & 2) == 0 ? -1.0 : 1.0);
    v_q = corner * (v_half + room);
    v_p = a.xy + v_dir * v_q.x + vec2(-v_dir.y, v_dir.x) * v_q.y;
    vec2 t = vec2((v_p.x + u[0].w) / (u[0].x + 2.0 * u[0].w), (v_p.y + u[0].z) / (u[0].y + u[0].z));
    gl_Position = vec4(t * 2.0 - 1.0, 0.0, 1.0);
}
