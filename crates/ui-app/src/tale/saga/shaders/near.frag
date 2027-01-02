// A small copy of what the lamp sees: one over the distance of the nearest thing.
uniform sampler2D u_depth;
out vec4 o_color;
void main() {
    ivec2 at = ivec2(gl_FragCoord.xy) * 4;
    float best = 1.0;
    // Every other one, like a chess board: nothing slips through that.
    for (int y = 0; y < 4; y++) for (int x = y & 1; x < 4; x += 2) best = min(best, texelFetch(u_depth, at + ivec2(x, y), 0).r);
    o_color = vec4((best * 2.0 - 1.0 - g[22].z) / g[22].w, 0.0, 0.0, 1.0);
}
