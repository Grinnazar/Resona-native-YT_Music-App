uniform sampler2D u_atlas;   // premultiplied
uniform vec4 u_tint;
uniform vec4 u_look;         // rim, lava heat, haze, waterline y
uniform vec4 u_side;         // mirror, atlas texel x, atlas texel y, unused
in vec2 v_uv;
in vec2 v_p;
out vec4 frag;

void main() {
    vec4 t = texture(u_atlas, v_uv);
    if (t.a < 0.004) discard;
    vec3 col = t.rgb;

    // Rim light: compare coverage a few texels towards the light. Lava glows from below all the
    // time, the volcano takes over while it erupts.
    float e = eruption_light(v_p);
    vec2 up = normalize(CRATER - v_p);
    up.x *= u_side.x;
    float under = t.a * (1.0 - texture(u_atlas, v_uv + vec2(0.0, 4.0) * u_side.yz).a);
    float crest = t.a * (1.0 - texture(u_atlas, v_uv + up * 4.5 * u_side.yz).a);
    float beat = u_music.z * u_music.y;
    col *= vec3(1.0) + vec3(0.40, 0.10, -0.04) * e;
    col += t.a * vec3(0.075, 0.022, 0.004) * (e * 1.6 + beat * 0.5 + u_erupt.z * 3.0);
    col += vec3(1.0, 0.42, 0.12) * u_look.x * (under * (0.30 + 0.25 * u_music.x + 0.35 * beat) + crest * (0.12 + 1.35 * e));

    // Lava in the golem's cracks brightens with its rage.
    if (u_look.y > 0.0) {
        float crack = smoothstep(0.22, 0.62, t.r - t.b * 0.9);
        float flow = texture(u_noise, v_uv * 5.0 + vec2(0.0, u_time.x * 0.16)).r;
        col += (t.rgb * 0.42 + vec3(0.24, 0.07, 0.01) * t.a) * crack * min(u_look.y, 1.0) * (0.35 + 1.1 * flow);
    }

    col = mix(col, vec3(0.42, 0.30, 0.33) * t.a, u_look.z * (1.0 - 0.5 * e));
    vec4 c = vec4(col, t.a) * vec4(u_tint.rgb * u_tint.a, u_tint.a);

    float wave = (texture(u_noise, vec2(v_p.x * 0.006, u_time.x * 0.13)).r - 0.5) * 34.0;
    float dry = 1.0 - smoothstep(-34.0, 4.0, v_p.y + wave - u_look.w);
    // Glowing hot where it meets the lava.
    if (u_look.w < 9000.0) c.rgb += vec3(1.0, 0.42, 0.10) * t.a * 0.55 * smoothstep(-130.0, 0.0, v_p.y + wave - u_look.w);
    frag = c * dry * u_light.w;
}
