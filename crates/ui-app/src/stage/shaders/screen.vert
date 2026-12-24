uniform vec4 u_view;  // canvas -> clip: scale.xy, offset.zw
out vec2 v_p;
void main() {
    vec2 pos = vec2((gl_VertexID == 1) ? 3.0 : -1.0, (gl_VertexID == 2) ? 3.0 : -1.0);
    gl_Position = vec4(pos, 0.0, 1.0);
    v_p = (pos - u_view.zw) / u_view.xy;
}
