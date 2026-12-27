uniform sampler2D u_atlas;   // premultiplied
uniform vec4 u_tint;
uniform vec4 u_look;         // rim, lava heat, haze, waterline y
uniform vec4 u_side;         // mirror, atlas texel x, atlas texel y, strands of hair
in vec2 v_uv;
in vec2 v_p;
out vec4 frag;

void main() {
    vec4 t = texture(u_atlas, v_uv);
    if (t.a < 0.004) discard;
    vec3 col = t.rgb;

    // Rim light: compare coverage a few texels towards the light (parts
    // that melt softly into their neighbour have no edge there). Lava glows from below all the
    // time, the volcano takes over while it erupts.
    float e = eruption_light(v_p);
    vec2 up = normalize(CRATER - v_p);
    up.x *= u_side.x;
    float under = max(t.a - texture(u_atlas, v_uv + vec2(0.0, 4.0) * u_side.yz).a, 0.0);
    float crest = max(t.a - texture(u_atlas, v_uv + up * 4.5 * u_side.yz).a, 0.0);
    float beat = u_music.z * u_music.y;
    col *= vec3(1.0) + vec3(0.40, 0.10, -0.04) * e;
    col += t.a * vec3(0.075, 0.022, 0.004) * (e * 1.6 + beat * 0.5 + u_erupt.z * 3.0);
    vec3 fire_ = vec3(1.0, 0.42, 0.12);
    if (u_side.w > 0.5) {
        // Hair has no hard edges: a sheen runs over the strands wherever the light hits them from
        // the side. The strips run from root to tip along v.
        vec2 along = vec2(dFdx(v_uv.y), -dFdy(v_uv.y));
        along /= max(length(along), 1e-7);
        float side = 1.0 - pow(abs(dot(along, normalize(CRATER - v_p))), 2.0);
        float glint = smoothstep(0.02, 0.42, dot(t.rgb, vec3(0.4, 0.4, 0.4)));
        col += fire_ * t.a * (0.25 + glint) * pow(side, 4.0) * u_look.x * (0.035 + 0.05 * beat + 0.42 * e);
        under = crest = 0.0;
    }
    col += fire_ * u_look.x * (under * (0.30 + 0.25 * u_music.x + 0.35 * beat) + crest * (0.12 + 1.35 * e));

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
