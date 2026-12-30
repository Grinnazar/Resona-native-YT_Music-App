in vec4 v_color;
void main() {
    float a = v_color.a;
    if (MIRROR.x > 0.0) {
        // Water: the picture is cut into strips.
        float deep = (v_p.y - MIRROR.x) / 300.0;
        float strip = cloud(vec2(v_p.x * 0.25 + TIME * 6.0, v_p.y * 2.6));
        a *= smoothstep(0.10, 0.34, strip + 0.40 - 0.42 * deep);
    }
    print(v_color.rgb, a);
}
