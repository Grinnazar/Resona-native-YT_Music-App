// Additive light ribbons: a white-hot core inside a coloured sheath.
centroid in vec3 v_wp;
centroid in vec4 v_t;
centroid in vec4 v_c;
out vec4 frag;
void main() {
    float x = abs(v_c.a);
    float core = exp(-x * x * 60.0), sheath = exp(-x * x * 7.0) * (1.0 - x);
    vec3 c = v_c.rgb * (sheath * 0.9 + core * 3.0) + vec3(1.0) * core * dot(v_c.rgb, vec3(0.6));
    frag = vec4(c * sat(v_t.x), 0.0);
}
