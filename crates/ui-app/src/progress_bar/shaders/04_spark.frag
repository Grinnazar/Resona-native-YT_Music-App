// 04 · ELECTRONIC / EDM — BPM Electric Spark Arc (Stitch: progress_slim_04_spark.jpg)
// Detailed multi-tier high-voltage plasma (thick white-cyan main bolt + 2 lighter dynamic arcs
// + Lichtenberg forked branches) + balanced radial cyan & amber ionization sparks on BPM!

void main() {
    float bar_w = u_rect.w;
    float bx = (v_uv.x - u_rect.x) / max(u_rect.y - u_rect.x, 0.0001);
    float px = bx * bar_w;
    float py = (v_uv.y - u_rect.z) * u_size.y;
    vec2 p_pt = vec2(px, py);
    float head_x = u_progress * bar_w;

    vec3 solid_rgb = vec3(0.0);
    float solid_a = 0.0;
    vec3 glow_rgb = vec3(0.0);

    float energy = 0.78 + u_audio.y * 0.45 + u_audio2.z * 0.45;
    vec3 cyan_deep = vec3(0.04, 0.48, 0.96);
    vec3 cyan_mid = vec3(0.28, 0.84, 1.00);
    vec3 white_hot = vec3(0.94, 0.99, 1.00);

    // 1. Sleek conductive silver-cyan guide rail ahead of the discharge node (Stitch 04)
    if (bx >= u_progress && bx <= 1.0) {
        float d_wire = abs(py);
        float wire_fade = smoothstep(1.0, 0.88, bx);
        float near_charge = exp(-(px - head_x) * 0.032);
        glow_rgb += mix(vec3(0.32, 0.42, 0.50), cyan_mid, near_charge)
            * exp(-d_wire * 1.45) * (0.28 + near_charge * 0.55) * wire_fade;
    }

    // 2. Main High-Voltage Jagged Arc + 2 Lighter Dynamic Secondary Plasma Arcs!
    if (px >= -2.0 && px <= head_x + 6.0 && u_progress > 0.005) {
        // Sample neighbor cells to compute true perpendicular segment distance (zero thin-slope dropouts!)
        float step_u = 1.0 / 127.0;
        float u_clamped = clamp(bx, 0.0, u_progress);
        float i_f = u_clamped * 127.0;
        int i0 = clamp(int(floor(i_f)), 0, 126);
        int i1 = min(i0 + 1, 127);

        vec4 a0 = fetch_data(i0, 0); // (main_y, thick, light1_y, light2_y)
        vec4 a1 = fetch_data(i1, 0);
        float x0 = (float(i0) * step_u) * bar_w;
        float x1 = min((float(i1) * step_u) * bar_w, head_x);

        // Micro-scale high-voltage plasma crackle texture layered onto the CPU polyline
        float micro_noise = (noise2(vec2(px * 0.25, u_time * 28.0)) - 0.5) * 1.35;
        float d_main = sd_segment(p_pt, vec2(x0, a0.x), vec2(x1, a1.x));
        float d_l1 = sd_segment(p_pt, vec2(x0, a0.z), vec2(x1, a1.z));
        float d_l2 = sd_segment(p_pt, vec2(x0, a0.w), vec2(x1, a1.w));

        // Also check one neighbor segment left & right so steep vertical kinks render seamlessly crisp!
        if (i0 > 0) {
            vec4 am = fetch_data(i0 - 1, 0);
            float xm = (float(i0 - 1) * step_u) * bar_w;
            d_main = min(d_main, sd_segment(p_pt, vec2(xm, am.x), vec2(x0, a0.x)));
            d_l1 = min(d_l1, sd_segment(p_pt, vec2(xm, am.z), vec2(x0, a0.z)));
            d_l2 = min(d_l2, sd_segment(p_pt, vec2(xm, am.w), vec2(x0, a0.w)));
        }
        if (i1 < 127) {
            vec4 ap = fetch_data(i1 + 1, 0);
            float xp = min((float(i1 + 1) * step_u) * bar_w, head_x);
            if (xp > x1) {
                d_main = min(d_main, sd_segment(p_pt, vec2(x1, a1.x), vec2(xp, ap.x)));
                d_l1 = min(d_l1, sd_segment(p_pt, vec2(x1, a1.z), vec2(xp, ap.z)));
                d_l2 = min(d_l2, sd_segment(p_pt, vec2(x1, a1.w), vec2(xp, ap.w)));
            }
        }

        float end_mask = smoothstep(head_x + 3.0, head_x - 0.5, px) * smoothstep(-2.0, 1.5, px);
        float thick = mix(a0.y, a1.y, fract(i_f));

        // Main bolt: razor-crisp white-hot jagged core + tight electric cyan sheath + restrained bloom!
        float main_core = exp(-d_main / (0.62 * thick));
        float main_sheath = exp(-d_main / (2.0 * thick));
        float main_bloom = exp(-d_main / (7.5 * thick));
        float plasma_tex = 0.82 + 0.26 * noise2(vec2(px * 0.20 - u_time * 18.0, py * 0.28));

        glow_rgb += (white_hot * main_core * 1.48
            + cyan_mid * main_sheath * 0.82
            + cyan_deep * main_bloom * 0.30) * end_mask * plasma_tex;

        // Lighter secondary filament arcs weaving dynamically around the main arc!
        float l1_flick = 0.55 + 0.45 * sin(u_time * 31.0 + bx * 14.0);
        float l2_flick = 0.48 + 0.52 * cos(u_time * 27.0 - bx * 19.0);
        float d1_j = max(d_l1 + micro_noise * 0.25, 0.0);
        float d2_j = max(d_l2 - micro_noise * 0.25, 0.0);

        glow_rgb += (white_hot * exp(-d1_j / 0.48) * 0.72 + cyan_mid * exp(-d1_j / 1.9) * 0.48)
            * end_mask * l1_flick * (0.65 + u_audio.w * 0.55);
        glow_rgb += (white_hot * exp(-d2_j / 0.40) * 0.52 + cyan_deep * exp(-d2_j / 2.2) * 0.36)
            * end_mask * l2_flick * (0.55 + u_audio.z * 0.55);
    }

    // 3. Forked Lichtenberg Side-Branches sprouting from sharp kinks along the arc (`Row 3`)
    for (int i = 0; i < 18; i++) {
        vec4 br = fetch_data(i, 3); // (x0_bar, y0_px, x1_bar, y1_px)
        if (br.z <= br.x + 0.001) continue;
        vec2 a = vec2(br.x * bar_w, br.y);
        vec2 b = vec2(br.z * bar_w, br.w);
        if (px < min(a.x, b.x) - 6.0 || px > max(a.x, b.x) + 6.0) continue;
        vec2 st = sd_segment_t(p_pt, a, b);
        float taper = 1.0 - st.y * 0.75;
        float flick = 0.5 + 0.5 * sin(u_time * 38.0 + float(i) * 4.3);
        glow_rgb += (white_hot * exp(-st.x / (0.45 * taper)) * 0.58
            + cyan_mid * exp(-st.x / (1.8 * taper)) * 0.38) * taper * flick * (0.55 + u_audio.w * 0.65);
    }

    // 4. Intense Playhead Plasma Discharge Node (Stitch 04 radiant cyan-white corona!)
    if (u_progress > 0.005) {
        vec2 node = vec2(head_x, 0.0);
        vec2 dn = p_pt - node;
        float dist_n = length(dn);
        float ang = atan(dn.y, dn.x);
        // Starburst plasma needle rays radiating out of the discharge center (Stitch 04!)
        float rays = pow(abs(cos(ang * 7.0 + u_time * 3.5)), 12.0) * 0.85
            + pow(abs(sin(ang * 13.0 - u_time * 5.2)), 16.0) * 0.72;
        float corona = exp(-dist_n * 0.088) * (0.55 + rays * 1.15) * energy;
        float core = exp(-dist_n * 0.34) * 1.55 * energy;
        float outer = exp(-dist_n * 0.045) * 0.38 * energy;
        glow_rgb += white_hot * core + cyan_mid * corona + cyan_deep * outer;
    }

    // 5. Balanced Dynamic Radial Sparks & Ionization Needles (`Row 1 & 2`)
    int pcount = int(u_interact.w + 0.5);
    for (int i = 0; i < 110; i++) {
        if (i >= pcount) break;
        vec4 p1 = fetch_data(i, 1);
        vec4 p2 = fetch_data(i, 2);
        vec2 pt = vec2(p1.x * bar_w, p1.y);
        float sz = p2.x;
        vec2 vel_pt = vec2(p1.z * bar_w, p1.w);
        float streak_len = clamp(length(vel_pt) * 0.14, 1.5, 11.0);
        float r_max = streak_len + sz * 3.5 + 3.0;
        vec2 dp = p_pt - pt;
        if (abs(dp.x) > r_max || abs(dp.y) > r_max) continue;

        float life = p2.y;
        float env = smoothstep(0.0, 0.15, life) * smoothstep(1.0, 0.78, life);
        int shape = int(floor(p2.w));
        vec3 col = (p2.z > 0.85)
            ? vec3(1.0, 0.72, 0.30) // exact subtle warm amber ionization flecks from Stitch 04!
            : mix(cyan_mid, white_hot, p2.z * 1.4);

        if (shape == 1) {
            vec2 dir_v = (length(vel_pt) > 0.1) ? normalize(vel_pt) : vec2(1.0, 0.0);
            vec2 tail = pt - dir_v * streak_len;
            vec2 st = sd_segment_t(p_pt, tail, pt);
            float w = max(sz * 0.35 * (0.4 + 0.6 * st.y), 0.22);
            glow_rgb += col * (exp(-st.x / w) * 1.15 + exp(-st.x / (w * 3.2)) * 0.32) * env;
        } else {
            float d = length(dp);
            glow_rgb += col * (exp(-d / max(sz * 0.45, 0.22)) * 1.1 + exp(-d / (sz * 2.0)) * 0.35) * env;
        }
    }

    frag_color = compose_output(solid_rgb, solid_a, glow_rgb);
}
