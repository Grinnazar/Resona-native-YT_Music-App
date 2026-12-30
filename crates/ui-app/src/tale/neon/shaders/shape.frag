flat in int v_kind;
out vec4 o_color;

void main() {
    // Worn paint on the road has holes.
    if ((v_kind & 2) != 0) discard;
    o_color = vec4(0.0);
}
