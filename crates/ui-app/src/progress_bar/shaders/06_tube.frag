// 06 · JAZZ / SOUL — Warm Vacuum Tube Filament (Stitch: progress_slim_06_tube.jpg)
// Authentic 3D helical coiled tungsten filament + central cathode bar driven by a real
// 1D heat-conduction + invisible-cold-wind PDE! Warmth spreads organically across the
// whole song as more coils turn on, with subtle local cooling pockets and rising thermal haze.

void main() {
    float bar_w = u_rect.w;
    float bx = (v_uv.x - u_rect.x) / max(u_rect.y - u_rect.x, 0.0001);
    float px = bx * bar_w;
    float py = (v_uv.y - u_rect.z) * u_size.y;
    vec2 p_pt = vec2(px, py);

    vec3 solid_rgb = vec3(0.0);
    float solid_a = 0.0;
    vec3 glow_rgb = vec3(0.0);

    // Sample 1D thermal PDE state (`temp`, `haze`, `swell`, `grad`)
    vec4 th = sample_row_linear(bx, 128, 0);
    float temp = th.x;
    float haze = th.y;
    float swell = th.z;
    float global_warmth = u_extra.y;

    float coil_amp = 8.4;   // 16.8px tall tungsten coil helix matching Stitch 06!
    float coil_pitch = 10.5; // crisp readable helix turns across any bar width
    float omega = TAU / coil_pitch;

    // 1. Wide Volumetric Tube Cavity Warmth & Rising Thermal Shimmer Haze (spreads across whole song!)
    if (bx >= -0.02 && bx <= 1.02) {
        float x_env = smoothstep(-0.02, 0.02, bx) * smoothstep(1.02, 0.98, bx);
        float y_band = exp(-pow(py / (11.5 + global_warmth * 7.5), 2.0));
        // Subtle rising convection shimmer wisps modulated by local temperature `temp` + `haze`
        float shimmer_n = fbm4(vec2(px * 0.055, py * 0.08 - u_time * 0.55));
        float upward_bias = smoothstep(-10.0, 14.0, py);
        float haze_vis = (0.35 + 0.65 * shimmer_n) * (0.65 + 0.55 * upward_bias);

        // Ambient cavity glow steadily increases over the song & reflects local wind-cooled pockets!
        vec3 warm_amber = vec3(0.98, 0.42, 0.06);
        vec3 warm_gold = vec3(1.00, 0.72, 0.24);
        glow_rgb += warm_amber * y_band * haze * haze_vis * 0.64 * x_env * swell;
        glow_rgb += warm_gold * exp(-pow(py / 6.5, 2.0)) * pow(clamp(temp, 0.0, 1.3), 1.35) * 0.42 * x_env;
    }

    // Helper: distance to 3D helix wire segments (back pass vs front pass for genuine 3D coil depth!)
    // Parametric 3D helix: x(t) = t * pitch / TAU + lean * sin(t), y(t) = amp * cos(t), z(t) = sin(t)
    // Back half: sin(t) < 0 (behind central rod); Front half: sin(t) >= 0 (in front of rod!)
    float coil_start_x = bar_w * 0.04;
    float coil_end_x = bar_w * 0.96;
    bool in_coil_zone = (px >= coil_start_x - 4.0 && px <= coil_end_x + 4.0);

    // 2. BACK HALF of 3D Tungsten Helix (occluded behind central cathode rod)
    if (in_coil_zone && abs(py) <= coil_amp + 5.0) {
        float min_d_back = 1e6;
        float t_center = (px - coil_start_x) * omega;
        float k_base = floor(t_center / PI);
        for (int s = -2; s <= 2; s++) {
            float k = k_base + float(s);
            // Odd half-cycles [PI, 2PI] have sin(t) < 0 -> BACK wire pass!
            float t0 = k * PI;
            float mid_sin = sin(t0 + PI * 0.5);
            if (mid_sin >= 0.0) continue;
            // Sample 5 crisp sub-segments along this back half-turn
            vec2 prev_pt = vec2(coil_start_x + t0 / omega + 1.2 * sin(t0), coil_amp * cos(t0));
            for (int m = 1; m <= 5; m++) {
                float tm = t0 + (float(m) / 5.0) * PI;
                vec2 cur_pt = vec2(coil_start_x + tm / omega + 1.2 * sin(tm), coil_amp * cos(tm));
                min_d_back = min(min_d_back, sd_segment(p_pt, prev_pt, cur_pt));
                prev_pt = cur_pt;
            }
        }
        float wire_r = 0.88;
        float back_clip = smoothstep(coil_start_x - 1.0, coil_start_x + 2.0, px)
            * smoothstep(coil_end_x + 1.0, coil_end_x - 2.0, px);
        float back_a = smoothstep(wire_r + 0.65, wire_r - 0.35, min_d_back) * back_clip;
        if (back_a > 0.002) {
            float bspec = smoothstep(wire_r, 0.0, min_d_back);
            vec3 cold_back = mix(vec3(0.22, 0.25, 0.31), vec3(0.46, 0.50, 0.58), bspec * 0.85);
            cold_back += vec3(0.55, 0.28, 0.08) * global_warmth * 0.32 * bspec;
            vec3 hot_back = blackbody_ramp(temp * 0.90);
            vec3 bcol = mix(cold_back, hot_back, smoothstep(0.06, 0.62, temp)) * 0.84;
            solid_rgb = mix(solid_rgb, bcol, back_a);
            solid_a = max(solid_a, back_a);
        }
        glow_rgb += blackbody_ramp(temp * 0.92) * exp(-min_d_back * 0.85) * smoothstep(0.10, 0.95, temp) * 0.36 * back_clip;
    }

    // 3. Central Horizontal Tungsten Cathode Core Rod (runs right through center of helix, Stitch 06!)
    if (px >= -1.0 && px <= bar_w + 1.0) {
        float d_rod = abs(py);
        float rod_r = 1.15;
        float rod_a = smoothstep(rod_r + 0.65, rod_r - 0.4, d_rod)
            * smoothstep(-1.0, 2.0, px) * smoothstep(bar_w + 1.0, bar_w - 2.0, px);
        if (rod_a > 0.002) {
            float rod_hi = smoothstep(rod_r, -rod_r, py);
            vec3 cold_rod = mix(vec3(0.12, 0.14, 0.18), vec3(0.32, 0.36, 0.42), rod_hi);
            // Warm bounce reflection onto cold metal rod from nearby heated coils!
            cold_rod += vec3(0.45, 0.22, 0.06) * global_warmth * 0.35;
            vec3 hot_rod = blackbody_ramp(temp * 1.12);
            vec3 rcol = mix(cold_rod, hot_rod, smoothstep(0.05, 0.55, temp));
            solid_rgb = mix(solid_rgb, rcol, rod_a);
            solid_a = max(solid_a, rod_a);
        }
        glow_rgb += blackbody_ramp(temp * 1.15) * exp(-d_rod * 0.62) * smoothstep(0.08, 0.85, temp) * 0.62 * swell;
    }

    // 4. FRONT HALF of 3D Tungsten Helix (bright foreground coils with cylindrical specular!)
    if (in_coil_zone && abs(py) <= coil_amp + 5.0) {
        float min_d_front = 1e6;
        float best_z = 0.5;
        float t_center = (px - coil_start_x) * omega;
        float k_base = floor(t_center / PI);
        for (int s = -2; s <= 2; s++) {
            float k = k_base + float(s);
            float t0 = k * PI;
            float mid_sin = sin(t0 + PI * 0.5);
            if (mid_sin < 0.0) continue; // Even half-cycles -> FRONT wire pass!
            vec2 prev_pt = vec2(coil_start_x + t0 / omega + 1.2 * sin(t0), coil_amp * cos(t0));
            for (int m = 1; m <= 5; m++) {
                float tm = t0 + (float(m) / 5.0) * PI;
                vec2 cur_pt = vec2(coil_start_x + tm / omega + 1.2 * sin(tm), coil_amp * cos(tm));
                vec2 seg = sd_segment_t(p_pt, prev_pt, cur_pt);
                if (seg.x < min_d_front) {
                    min_d_front = seg.x;
                    best_z = sin(mix(tm - PI / 5.0, tm, seg.y));
                }
                prev_pt = cur_pt;
            }
        }
        float wire_r = 1.05;
        float front_clip = smoothstep(coil_start_x - 1.0, coil_start_x + 2.0, px)
            * smoothstep(coil_end_x + 1.0, coil_end_x - 2.0, px);
        float front_a = smoothstep(wire_r + 0.65, wire_r - 0.4, min_d_front) * front_clip;
        if (front_a > 0.002) {
            float cyl_spec = smoothstep(wire_r, 0.0, min_d_front);
            vec3 cold_metal = mix(vec3(0.20, 0.23, 0.28), vec3(0.55, 0.59, 0.68), cyl_spec * (0.5 + 0.5 * best_z));
            // Warm amber bounce light reflected onto unlit metallic coil loops!
            cold_metal += vec3(0.95, 0.52, 0.14) * clamp(temp * 1.4 + global_warmth * 0.35, 0.0, 0.7) * cyl_spec;

            vec3 hot_wire = blackbody_ramp(temp * 1.08 + cyl_spec * 0.22);
            vec3 fcol = mix(cold_metal, hot_wire, smoothstep(0.08, 0.58, temp));
            solid_rgb = mix(solid_rgb, fcol, front_a);
            solid_a = max(solid_a, front_a);
        }
        // Bright incandescent filament core halo & warm coil corona!
        float glow_pow = smoothstep(0.08, 0.90, temp);
        glow_rgb += blackbody_ramp(temp * 1.12) * (exp(-min_d_front * 0.95) * 0.95 + exp(-min_d_front * 0.26) * 0.36)
            * glow_pow * front_clip * swell;
    }

    // 5. Tiny warm glowing tungsten dust flecks drifting inside the warm filament halo
    int pcount = int(u_interact.w + 0.5);
    for (int i = 0; i < 36; i++) {
        if (i >= pcount) break;
        vec4 p1 = fetch_data(i, 1);
        vec4 p2 = fetch_data(i, 2);
        vec2 dp = p_pt - vec2(p1.x * bar_w, p1.y);
        float r_max = p2.x * 4.5 + 2.0;
        if (abs(dp.x) > r_max || abs(dp.y) > r_max) continue;
        float d = length(dp);
        float env = smoothstep(0.0, 0.2, p2.y) * smoothstep(1.0, 0.75, p2.y);
        glow_rgb += blackbody_ramp(0.55 + p2.z * 0.55) * exp(-d / max(p2.x * 0.7, 0.28)) * env * 0.7;
    }

    frag_color = compose_output(solid_rgb, solid_a, glow_rgb);
}
