uniform sampler2D u_plate;
uniform sampler2D u_maps;
uniform sampler2D u_glow;
uniform sampler2D u_flow;
in vec2 v_p;
out vec4 frag;

const vec2 CANVAS = vec2(2560.0, 1600.0);
const float HORIZON = 1006.0;
const vec3 MOON = vec3(668.0, 318.0, 84.0);

vec3 plate(vec2 p) { return texture(u_plate, p / CANVAS).rgb; }

// Painted clouds drift for real: two copies slide along the wind and cross-fade before they stretch.
vec3 drifting_sky(vec2 p, float t) {
    vec2 wind = vec2(17.0, -1.5) * 10.0;
    vec2 curl = (texture(u_noise, p * 0.0004 + t * 0.003).rg - 0.5) * 60.0;
    float a = fract(t / 10.0), b = fract(t / 10.0 + 0.5);
    return mix(plate(p - (wind + curl) * (a - 0.5)), plate(p - (wind + curl) * (b - 0.5)), abs(2.0 * a - 1.0));
}

vec3 moon(vec2 p, vec3 sky, float cloud) {
    vec2 d = (p - MOON.xy) / MOON.z;
    float r = length(d);
    vec3 pale = mix(vec3(0.98, 0.90, 0.80), vec3(1.0, 0.36, 0.20), u_light.z);
    float cover = smoothstep(0.38, 0.80, cloud);
    float disc = 1.0 - smoothstep(0.975, 1.015, r);
    float maria = texture(u_noise, d * 0.13 + 0.31).r * 0.6 + texture(u_noise, d * 0.30 + 0.7).g * 0.4;
    float limb = sqrt(max(1.0 - r * r, 0.0));
    vec3 face = pale * (0.60 + 0.42 * limb) * (1.0 - 0.34 * smoothstep(0.38, 0.68, maria));
    float halo = exp(-max(r - 1.0, 0.0) * 1.5) * 0.36 + exp(-max(r - 1.0, 0.0) * 0.42) * 0.15;
    sky += pale * vec3(0.95, 0.80, 0.92) * halo * (1.0 - 0.45 * cover);
    return mix(sky, mix(face, sky * 1.25, 0.80 * cover), disc);
}

vec3 lava_lake(vec2 p, vec3 paint, float shore) {
    float t = u_time.x;
    float z = 0.60 / max(p.y - (HORIZON - 150.0), 40.0);
    vec2 g = vec2((p.x - 1280.0) * z, 1500.0 * z);
    vec2 flow = vec2(t * 0.0060, -t * 0.0125);
    vec2 warp = texture(u_noise, g * 0.42 + flow).rg - 0.5;
    vec2 q = g + warp * 0.30;
    float slow = texture(u_noise, q * 0.62 + flow * 1.6).r;
    float swirl = texture(u_noise, q * 1.35 - flow * 1.9 + warp * 0.25).a;
    float veins = smoothstep(0.60, 0.92, swirl + 0.24 * (slow - 0.5));
    float thin = smoothstep(0.80, 0.97, texture(u_noise, q * 2.7 + flow * 2.7).a) * smoothstep(1080.0, 1300.0, p.y);
    float heat = 0.44 + 0.46 * (slow - 0.5) + 0.34 * veins + 0.16 * thin + 0.24 * shore * shore;
    heat += 0.07 * u_music.x + 0.08 * u_music.z * slow + 0.08 * u_erupt.x;
    // Cooling crust floats on top with glowing seams.
    float crust = texture(u_noise, q * 0.95 + flow * 0.8 + 0.37).g + 0.28 * (0.5 - slow);
    float plateau = smoothstep(0.50, 0.60, crust);
    float seam = smoothstep(0.42, 0.52, crust) * (1.0 - plateau);
    heat = mix(heat, 0.15 + 0.16 * slow, plateau * 0.80 * (1.0 - 0.7 * shore)) + 0.17 * seam;
    // Slightly stepped tones match the painted look.
    float steps = 7.0 * heat;
    heat = mix(heat, (floor(steps) + smoothstep(0.30, 0.70, fract(steps))) / 7.0, 0.55);
    vec3 c = mix(lava_ramp(heat), paint * 1.06, 0.14);
    float far = 1.0 - smoothstep(0.0, 210.0, p.y - HORIZON);
    return mix(c, vec3(0.80, 0.30, 0.13), 0.38 * far);
}

// Lava streams down the small volcano: distance along the closest one and distance across it.
const int STREAM_POINTS = 30;
const vec2 STREAMS[STREAM_POINTS] = vec2[STREAM_POINTS](
    vec2(619, 857), vec2(622, 868), vec2(612, 881), vec2(616, 895), vec2(630, 909), vec2(645, 934),
    vec2(622, 858), vec2(641, 882), vec2(664, 903), vec2(684, 919), vec2(700, 944), vec2(706, 968),
    vec2(629, 860), vec2(655, 879), vec2(690, 897), vec2(724, 915), vec2(758, 928), vec2(792, 936),
    vec2(603, 857), vec2(588, 872), vec2(577, 890), vec2(562, 911), vec2(552, 934), vec2(538, 958),
    vec2(610, 862), vec2(603, 884), vec2(600, 906), vec2(592, 929), vec2(594, 952), vec2(586, 974)
);
vec2 far_stream(vec2 p) {
    vec2 best = vec2(1.0e4, 1.0e4);
    for (int k = 0; k < STREAM_POINTS / 6; k++) {
        float run = 0.0;
        for (int i = 0; i < 5; i++) {
            vec2 a = STREAMS[k * 6 + i], d = STREAMS[k * 6 + i + 1] - a;
            float l = length(d);
            float u = clamp(dot(p - a, d) / (l * l), 0.0, 1.0);
            float off = length(p - a - d * u);
            if (off < best.y) best = vec2(run + u * l + float(k) * 9.0, off);
            run += l;
        }
    }
    return best;
}

void main() {
    float t = u_time.x;
    vec2 p = v_p;

    // Heat shimmer above the lake and around the crater.
    float hot = smoothstep(800.0, 1060.0, p.y) * (1.0 - 0.6 * smoothstep(1250.0, 1600.0, p.y));
    hot += 1.1 * exp(-length((p - CRATER) * vec2(0.8, 1.0)) / 190.0);
    vec2 wob = texture(u_noise, vec2(p.x * 0.0030, p.y * 0.0042 + t * 0.21)).rb - 0.5;
    p += wob * vec2(9.0, 5.0) * hot * (0.65 + 0.55 * u_music.x + 0.8 * u_erupt.x);

    vec4 maps = texture(u_maps, p / CANVAS);
    vec4 glow = texture(u_glow, p / CANVAS);
    vec3 col = plate(p);

    // ── sky ──
    float cone = 150.0 + max(p.y - 330.0, 0.0) * 1.02;
    float open = smoothstep(cone, cone + 230.0, abs(p.x - CRATER.x) + 260.0 * (1.0 - smoothstep(120.0, 300.0, p.y)));
    float sky = (1.0 - smoothstep(560.0, 745.0, p.y)) * open;
    float cloud = texture(u_noise, p * vec2(0.00052, 0.00098) + vec2(-t * 0.0062, t * 0.0007)).r;
    float wisps = texture(u_noise, p * vec2(0.0011, 0.0021) + vec2(-t * 0.0125, 0.2) + cloud * 0.10).g;
    float cover = cloud * 0.75 + wisps * 0.45;
    if (sky > 0.003) {
        vec3 air = drifting_sky(p, t);
        air = moon(p, air, cover);
        float dark = smoothstep(0.55, 0.88, cover);
        vec3 bank = mix(vec3(0.105, 0.090, 0.140), vec3(0.23, 0.16, 0.23), wisps);
        bank += vec3(0.42, 0.16, 0.06) * exp(-length(p - CRATER) / 640.0) * (0.35 + 0.5 * u_music.x);
        air = mix(air, bank, dark * (0.50 + 0.25 * u_erupt.x));
        // Silver lining next to the moon.
        float near_moon = exp(-length(p - MOON.xy) / 210.0);
        air += vec3(0.55, 0.46, 0.50) * near_moon * smoothstep(0.46, 0.60, cover) * (1.0 - dark) * 0.35;
        col = mix(col, air, sky);
    }
    // Sheet lightning rolls through the clouds on hard hits, plus one jagged bolt in the ash.
    float storm = u_erupt.w * (1.0 - smoothstep(500.0, 800.0, p.y)) * (1.0 - glow.b);
    if (storm > 0.004) {
        float where_x = fract(floor(u_time.w * 0.5) * 0.618);
        float patch_ = exp(-abs(p.x - mix(200.0, 2400.0, where_x)) / 520.0);
        col += vec3(0.50, 0.42, 0.72) * storm * patch_ * (0.25 + 1.1 * cover);
        float jag = (texture(u_noise, vec2(p.y * 0.0021, where_x)).r - 0.5) * 260.0
                  + (texture(u_noise, vec2(p.y * 0.012, where_x + 0.3)).b - 0.5) * 46.0;
        float bx = abs(p.x - (mix(1700.0, 2440.0, where_x) + jag));
        float bolt = (1.0 - smoothstep(1.0, 4.5, bx)) + 0.35 * exp(-bx / 26.0);
        col += vec3(0.95, 0.80, 1.0) * bolt * storm * smoothstep(0.35, 0.75, u_erupt.w) * (1.0 - smoothstep(300.0, 620.0, p.y));
    }

    // ── lava lake ──
    if (maps.r > 0.004) {
        col = mix(col, lava_lake(p, col, glow.a < 0.999 ? 1.0 - smoothstep(0.45, 1.0, glow.a) : 0.0), maps.r);
    }

    // ── volcano ──
    // Stream coordinates: s runs down from the crater, l across the main vein (both in pixels).
    vec2 stream = texture(u_flow, (p - vec2(1560.0, 330.0)) / vec2(1000.0, 680.0)).rg;
    float s = stream.x * 1800.0;
    float l = (stream.y - 0.5) * 160.0;
    // Overflow: during the eruption lava spills past the banks, running down from the crater.
    float front = smoothstep(0.0, 220.0, u_erupt.y * 340.0 - s) * u_erupt.x * step(0.001, u_erupt.x);
    float ripple = texture(u_noise, vec2(l * 0.0062, s * 0.0030 - u_time.y * 0.135)).r;
    float streak = texture(u_noise, vec2(l * 0.0170 + 0.3, s * 0.0040 - u_time.y * 0.235)).a;
    float lumps = texture(u_noise, vec2(l * 0.0078 + 0.6, s * 0.0024 - u_time.y * 0.120)).g;
    // Volume decides how far lava has run down: dry rock when quiet, every vein full when loud.
    float uneven = 80.0 * (texture(u_noise, p * 0.0031).r - 0.5);
    float behind = u_veins.x - s - uneven;                     // distance behind the running front
    float wet = smoothstep(20.0, 90.0, u_veins.x);
    float hot_ = smoothstep(0.0, 210.0, behind);               // the front itself is already crusting over
    float main_v = maps.g * smoothstep(0.0, 26.0, behind - 0.09 * l * l) * wet;
    float flood = smoothstep(0.60 - 0.30 * front, 0.82 - 0.26 * front, glow.r + 0.20 * (ripple - 0.5)) * front;
    float river = max(main_v, flood);
    float river_heat = 0.70 + 0.34 * (ripple - 0.5) + (0.46 + 0.24 * u_erupt.x) * (streak - 0.5) + 0.09 * u_music.z + 0.10 * u_music.x - 0.07 * u_erupt.x;
    river_heat -= 0.22 * smoothstep(0.52, 0.74, lumps) * (1.0 + 0.3 * u_erupt.x);
    river_heat -= 0.20 * smoothstep(10.0, 40.0, abs(l)) * (1.0 - front);
    river_heat *= mix(0.66, 1.0, smoothstep(0.25, 0.95, river)) * mix(0.58, 1.0, max(hot_, front));
    river_heat -= 0.26 * smoothstep(870.0, 970.0, p.y);        // sinks into the haze as a dull red glow
    col = mix(col, lava_ramp(river_heat), river * smoothstep(0.0, 0.5, river));

    // Small veins: black cracks in the rock, lit exactly as bright as the song is loud right now.
    float lit = max(u_veins.z, u_erupt.x);
    float crack_ = (0.5 - maps.b) * 24.0;                      // px from the vein's edge, negative inside
    float thin_out = (1.0 - main_v) * (1.0 - 0.65 * smoothstep(800.0, 960.0, p.y));
    float cold = (1.0 - smoothstep(-1.1, 1.1, crack_)) * thin_out;
    col = mix(col, vec3(0.022, 0.015, 0.020), 0.80 * cold);
    float rim_ = crack_ + mix(1.2, -1.4 - 0.8 * u_music.z * lit, lit);
    float small_v = (1.0 - smoothstep(-1.1, 1.1, rim_)) * thin_out;
    float run = texture(u_noise, vec2((p.x + p.y * 0.4) * 0.006, s * 0.0062 - u_time.z * 0.40)).r;
    float pulse = pow(0.5 + 0.5 * sin(s * 0.024 - u_time.z * 7.0), 5.0);
    float vein_heat = 0.42 + 0.26 * lit + 0.40 * (run - 0.45) + lit * (0.16 * pulse + 0.08 * u_music.z);
    vein_heat -= 0.24 * smoothstep(-3.6, 0.4, rim_);           // darker, cooler banks
    col = mix(col, lava_ramp(vein_heat), small_v * lit);
    float shine = wet * smoothstep(-20.0, 120.0, behind);
    col += vec3(1.0, 0.33, 0.07) * (shine * glow.r * (0.06 + 0.10 * u_music.x + 0.10 * u_music.z * u_music.y + 0.14 * u_erupt.x)
                                  + glow.g * lit * (0.16 + 0.12 * u_music.z * lit)) * (1.0 - river * 0.6);

    // ── small volcano on the horizon ──
    vec2 fd = p - FAR_CRATER;
    float fr = length(fd * vec2(0.8, 1.0));
    if (fr < 260.0) {
        // Its painted streaks are redder than the rock around them.
        float streak_ = smoothstep(0.06, 0.24, col.r - col.b) * smoothstep(-6.0, 4.0, fd.y) * smoothstep(190.0, 40.0, fr);
        float crawl = 0.55 + 0.9 * texture(u_noise, vec2(p.x * 0.008, p.y * 0.008 - t * 0.09)).r;
        col += vec3(1.0, 0.34, 0.07) * u_veins.y * (streak_ * 0.75 * crawl + 0.55 * exp(-fr / 20.0) + 0.16 * exp(-fr / 85.0));
        if (u_far.x > 0.5) {
            vec2 wob_ = (texture(u_noise, p * 0.016).rg - 0.5) * 9.0;
            vec2 st = far_stream(p + wob_);
            float lead = u_far.x - st.x;
            float wide = mix(5.6, 2.6, clamp(st.x / 150.0, 0.0, 1.0)) * smoothstep(0.0, 26.0, lead);
            float body = smoothstep(wide + 0.9, wide - 0.9, st.y) * step(0.0, lead);
            float melt = texture(u_noise, vec2(st.x * 0.012 - t * 0.21, st.y * 0.03 + 0.4)).r;
            col *= 1.0 - 0.42 * smoothstep(40.0, 5.0, st.y) * smoothstep(0.0, 30.0, lead);   // scorched rock
            float haze_ = 1.0 - 0.75 * smoothstep(930.0, 985.0, p.y);
            col = mix(col, lava_ramp(0.78 + 0.46 * (melt - 0.45) - 0.20 * st.y / max(wide, 0.5) + 0.12 * u_far.y), body * haze_);
            col += vec3(1.0, 0.33, 0.07) * exp(-st.y / 8.0) * smoothstep(-8.0, 30.0, lead) * 0.26 * haze_;
        }
    }
    // Its eruption lights up the hills and the clouds around it.
    if (u_far.y > 0.0) {
        float flick = 0.85 + 0.15 * sin(t * 17.0) * sin(t * 7.3);
        col += vec3(0.62, 0.20, 0.06) * u_far.y * flick * (0.42 * exp(-fr / 120.0) + 0.24 * exp(-fr / 330.0)) * (0.35 + 1.3 * dot(col, vec3(0.4)));
    }

    // Boiling crater.
    vec2 cd = (p - CRATER) * vec2(1.0, 1.9);
    float boil = texture(u_noise, p * 0.006 + vec2(0.0, -t * 0.12)).r;
    float pit = exp(-dot(cd, cd) / 9500.0);
    col += vec3(1.0, 0.50, 0.13) * pit * (0.10 + 0.30 * (boil - 0.4) + 0.24 * u_music.x + 0.22 * u_music.z * u_music.y + 0.45 * max(u_erupt.x, u_veins.w));
    col += vec3(1.0, 0.36, 0.10) * exp(-length(cd) / 260.0) * (0.06 + 0.16 * u_music.x + 0.20 * max(u_erupt.x, u_veins.w));

    // Light shafts fanning out of the crater: a faint shimmer that every loud kick pushes higher.
    vec2 rd = p - CRATER - vec2(0.0, 24.0);
    float fan = atan(rd.x, -rd.y);
    float shafts = texture(u_noise, vec2(fan * 0.34, t * 0.045)).r + 0.6 * texture(u_noise, vec2(fan * 0.95 + 0.4, 0.5 - t * 0.07)).g;
    float push_ = 0.16 + 0.34 * u_music.y + 0.30 * u_music.y * u_music.z + 0.90 * u_erupt.x;
    float shaft = smoothstep(0.72, 1.16, shafts) * smoothstep(1.15, 0.35, abs(fan)) * exp(-length(rd) / (70.0 + 210.0 * push_));
    col += vec3(1.0, 0.47, 0.13) * shaft * push_ * 1.25;

    // Cracks in the islands breathe with the bass.
    float crack_run = texture(u_noise, p * 0.0052 + vec2(0.0, -t * 0.045)).r;
    col += lava_ramp(0.55 + 0.4 * crack_run) * maps.a * (0.10 + 0.62 * u_light.x * u_music.x + 0.30 * u_erupt.x);

    // Global light: eruption, flash, a touch of exposure with the music.
    // During the eruption the far sky goes darker and redder, everything near the crater burns.
    float e = eruption_light(p);
    float close_ = exp(-length((p - CRATER) * vec2(1.0, 0.8)) / 520.0);
    col *= mix(vec3(1.0), mix(vec3(0.86, 0.56, 0.50), vec3(1.22, 0.92, 0.80), smoothstep(0.12, 0.75, close_)), u_erupt.x);
    col += vec3(0.30, 0.066, 0.010) * e * (0.22 + 0.80 * close_ * close_);
    col += vec3(1.0, 0.72, 0.42) * u_erupt.z * (0.30 + 0.7 * exp(-length(p - CRATER) / 700.0));
    col *= 0.90 + 0.11 * u_music.x + 0.05 * u_music.z * u_music.y;
    frag = vec4(col, 1.0) * u_light.w;
}
