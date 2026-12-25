// Depth-aware upsample of the volumetric buffer; blended as src + dst * transmittance.
in vec2 v_uv;
out vec4 frag;
uniform sampler2D u_src;
uniform sampler2D u_depth;

void main() {
    float z = linear_depth(texture(u_depth, v_uv).r);
    if (z < 60.0) { frag = vec4(0.0, 0.0, 0.0, 1.0); return; }
    vec2 sz = vec2(textureSize(u_src, 0));
    vec2 p = v_uv * sz - 0.5;
    vec2 b = floor(p), f = p - b;
    vec4 acc = vec4(0.0);
    float wsum = 0.0;
    float lz = log(z);
    for (int i = 0; i < 4; i++) {
        vec2 o = vec2(float(i & 1), float(i >> 1));
        // Bilinear taps spread over a 4x4 footprint average the interleaved jitter away.
        vec2 uv = (b + o + (o * 2.0 - 1.0) * 0.5 + f * 0.5 + 0.25) / sz;
        vec2 bw = mix(1.0 - f, f, o) * 0.5 + 0.25;
        float zz = log(linear_depth(texture(u_depth, uv).r));
        float w = (bw.x * bw.y + 0.02) / (0.03 + abs(zz - lz));
        acc += texture(u_src, uv) * w;
        wsum += w;
    }
    frag = acc / wsum;
}
