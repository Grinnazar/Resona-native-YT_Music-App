// Vapour in depth layers. Each pass mixes sheets that move in different directions.
uniform sampler2D u_glow;
uniform vec4 u_fog;    // layer 0..2, density, unused, unused
uniform vec4 u_shade;  // text shade: centre x, centre y, half width, half height
in vec2 v_p;
out vec4 frag;

float sheet(vec2 p, vec2 scale, vec2 drift, float bend) {
    float t = u_time.x;
    float w = texture(u_noise, p * scale * 0.45 + drift * t * 0.4 + 0.17).r - 0.5;
    vec2 q = p * scale + drift * t + vec2(w, -w * 0.6) * bend;
    return texture(u_noise, q).r * 0.62 + texture(u_noise, q * 2.3 + vec2(-w, t * 0.013)).g * 0.46;
}

float band(float y, float lo, float mid, float hi) {
    return smoothstep(lo, mid, y) * (1.0 - smoothstep(mid, hi, y));
}

void main() {
    vec2 p = v_p;
    float layer = u_fog.x;
    float a = 0.0;
    float sides = smoothstep(120.0, 760.0, abs(p.x - 1280.0));
    if (layer < 0.5) {
        // Far: haze rolling over the lake towards the volcano, and steam climbing off it.
        float d = sheet(p, vec2(0.00085, 0.0024), vec2(-0.014, 0.016), 0.24);
        float up = sheet(p + vec2(300.0, 0.0), vec2(0.0019, 0.00085), vec2(0.008, 0.050), 0.34);
        a = smoothstep(0.50, 0.92, d) * band(p.y, 850.0, 1040.0, 1190.0) * 0.66
          + smoothstep(0.56, 0.96, up) * band(p.y, 640.0, 1010.0, 1200.0) * 0.55;
    } else if (layer < 1.5) {
        // Middle: hugs the ground between the crowd and the front rocks, drifting the other way.
        float d = sheet(p, vec2(0.0011, 0.0031), vec2(0.021, 0.010), 0.28);
        float up = sheet(p + vec2(900.0, 100.0), vec2(0.0023, 0.0011), vec2(-0.012, 0.062), 0.40);
        a = smoothstep(0.50, 0.90, d) * band(p.y, 1120.0, 1235.0, 1400.0) * 0.72
          + smoothstep(0.60, 0.97, up) * band(p.y, 960.0, 1230.0, 1460.0) * 0.46;
        a *= 0.45 + 0.55 * sides;
    } else {
        // Near: big soft billows in front of everything, thick along the bottom and the corners.
        float d = sheet(p, vec2(0.00066, 0.0017), vec2(-0.026, 0.012), 0.34);
        float back = sheet(p + vec2(1300.0, 700.0), vec2(0.0010, 0.0021), vec2(0.031, 0.022), 0.30);
        float up = sheet(p + vec2(50.0, 0.0), vec2(0.0016, 0.00075), vec2(0.010, 0.074), 0.46);
        float low = smoothstep(1190.0, 1480.0, p.y) * (0.40 + 0.60 * sides);
        float edge = smoothstep(780.0, 1290.0, abs(p.x - 1280.0)) * smoothstep(820.0, 1330.0, p.y);
        a = smoothstep(0.50, 0.92, d) * low * 0.62 + smoothstep(0.54, 0.96, back) * max(low, edge) * 0.55
          + smoothstep(0.58, 0.96, up) * max(low, edge * 0.8) * 0.56;
    }
    float lake = texture(u_glow, p / vec2(2560.0, 1600.0)).a;
    a = clamp(a * u_fog.y * (0.84 + 0.36 * u_music.x + 0.10 * u_music.z), 0.0, 0.86);
    float lit = lake * (0.40 + 0.25 * u_music.x + 0.16 * u_music.z) + 0.7 * eruption_light(p);
    vec3 cold = mix(vec3(0.42, 0.335, 0.41), vec3(0.62, 0.54, 0.57), layer * 0.5);
    vec3 col = mix(cold, vec3(1.0, 0.50, 0.22), clamp(lit, 0.0, 0.85));
    vec4 outc = vec4(col * a, a);

    if (layer > 1.5) {
        // Finish: vignette, calm backdrop for the song title, eruption flash.
        vec2 v = (p - vec2(1280.0, 840.0)) / vec2(1560.0, 1010.0);
        float dark = 0.42 * smoothstep(0.55, 1.35, dot(v, v));
        vec2 s = (p - u_shade.xy) / max(u_shade.zw, vec2(1.0));
        dark = max(dark, 0.56 * exp(-dot(s, s) * 1.3));
        outc = vec4(outc.rgb * (1.0 - dark), outc.a + dark * (1.0 - outc.a));
        float flash = u_erupt.z * 0.34;
        outc.rgb += vec3(1.0, 0.70, 0.40) * flash;
    }
    frag = outc * u_light.w;
}
