// 08 · SYNTHWAVE / RETRO — Neon Horizon Laser Grid (Stitch: progress_slim_08_synthwave.jpg)
// Real coherent magenta->violet->cyan high-energy laser firing straight into the LEFT FACE of
// the playhead control rectangle, melting it white-hot & physically pushing it forward while
// high-velocity molten ablation sparks ricochet backward off the cap above the perspective grid!

void main() {
    float bar_w = u_rect.w;
    float bx = (v_uv.x - u_rect.x) / max(u_rect.y - u_rect.x, 0.0001);
    float px = bx * bar_w;
    float py = (v_uv.y - u_rect.z) * u_size.y;
    vec2 p_pt = vec2(px, py);

    vec4 l0 = sample_row_linear(bx, 64, 0); // (intensity, grid_scroll, recoil_x, melt_heat)
    float beam_power = l0.x;
    float grid_scroll = l0.y;
    float recoil_x = u_accent.w;
    float melt_heat = u_extra.x;

    // The playhead control rectangle sits at `head_x + recoil_x`, width ~8px -> left wall at `-3.8px`!
    float head_x = u_progress * bar_w + recoil_x;
    float impact_x = max(head_x - 3.6, 0.0);

    vec3 solid_rgb = vec3(0.0);
    float solid_a = 0.0;
    vec3 glow_rgb = vec3(0.0);

    vec3 magenta = vec3(1.00, 0.14, 0.76);
    vec3 violet = vec3(0.56, 0.30, 1.00);
    vec3 cyan = vec3(0.10, 0.88, 1.00);
    vec3 white_hot = vec3(0.95, 0.99, 1.00);

    // Laser spectral gradient along played span [0 -> impact_x]
    float grad_t = clamp(px / max(impact_x, 1.0), 0.0, 1.0);
    vec3 laser_col = (grad_t < 0.52)
        ? mix(magenta, violet, grad_t / 0.52)
        : mix(violet, cyan, (grad_t - 0.52) / 0.48);

    // 1. Subtle 3D Perspective Synthwave Horizon Grid & Calibrated Ruler Ticks below beam (Stitch 08!)
    if (py < -1.0 && py > -18.5 && bx >= 0.0 && bx <= 1.0) {
        float depth = clamp((-py - 1.0) / 16.5, 0.02, 1.0);
        // Perspective projection spreading smoothly below the beam
        float persp_x = (px - impact_x * 0.55) / (0.42 + depth * 0.95);
        float z_coord = 1.6 / (depth + 0.18) + grid_scroll * 1.4;

        float v_lines = smoothstep(0.93, 0.995, abs(cos(persp_x * 0.062)));
        float h_lines = smoothstep(0.92, 0.995, abs(cos(z_coord * 2.2)));
        float grid = max(v_lines, h_lines * 0.78);

        // Calibrated synthwave horizon ruler tick marks right along the bottom grid skirt
        float tick_zone = smoothstep(-10.5, -13.5, py) * smoothstep(-17.5, -14.0, py);
        float major_tick = smoothstep(0.96, 0.998, abs(cos(px * 0.09))) * tick_zone;
        float minor_tick = smoothstep(0.96, 0.998, abs(cos(px * 0.45))) * tick_zone * smoothstep(-12.2, -14.8, py) * 0.55;

        // Beam illumination pool lights the perspective grid brightly near played beam & impact!
        float lit_pool = smoothstep(impact_x + 56.0, impact_x - 8.0, px) * smoothstep(-2.0, 24.0, px)
            * (0.45 + 0.55 * exp(-abs(px - impact_x) * 0.010));
        float depth_fade = (1.0 - depth * 0.55) * smoothstep(0.0, 0.14, depth);
        vec3 grid_tint = mix(laser_col, cyan, exp(-abs(px - impact_x) * 0.018));
        glow_rgb += grid_tint * (grid * depth_fade * 0.52 + (major_tick + minor_tick) * 0.62) * lit_pool;
    }

    // 2. Unplayed Cold Steel-Cyan Target Guide Wire ahead of the control rectangle
    if (px >= head_x + 2.0 && bx <= 1.0) {
        float wire_a = smoothstep(0.95, 0.0, abs(py)) * 0.24 * smoothstep(1.0, 0.94, bx);
        solid_rgb = mix(solid_rgb, vec3(0.38, 0.52, 0.58), wire_a);
        solid_a = max(solid_a, wire_a);
    }

    // 3. REAL COHERENT HIGH-ENERGY LASER BEAM firing into the left face of the playhead cap!
    if (px >= -2.0 && px <= impact_x + 2.5 && u_progress > 0.005) {
        float beam_end = smoothstep(impact_x + 1.8, impact_x - 0.4, px) * smoothstep(-2.0, 1.5, px);
        // Subtle high-frequency laser-cavity energy wave racing from left emitter to impact face
        float wave = 0.88 + 0.12 * sin(px * 0.22 - u_time * 36.0) + 0.08 * cos(px * 0.55 - u_time * 58.0);
        // Beam tightens & intensifies right as it focuses onto the melting wall!
        float focus_boost = 1.0 + 0.65 * exp(-(impact_x - px) * 0.035);
        float d_beam = abs(py);

        float core = exp(-d_beam * 1.45) * 1.55;
        float sheath = exp(-d_beam * 0.48) * 0.92;
        float bloom = exp(-d_beam * 0.14) * 0.36;

        // Core solid white-hot filament
        float core_solid = smoothstep(1.05, 0.15, d_beam) * beam_end;
        solid_rgb = mix(solid_rgb, mix(laser_col, white_hot, 0.78), core_solid);
        solid_a = max(solid_a, core_solid * 0.85);

        glow_rgb += (white_hot * core + laser_col * sheath + laser_col * bloom)
            * beam_end * wave * focus_boost * (0.78 + beam_power * 0.35);
    }

    // 4. MOLTEN IMPACT FLARE & LENS RING RIGHT ON THE LEFT FACE OF THE PLAYHEAD RECTANGLE!
    if (u_progress > 0.005) {
        vec2 impact_pt = vec2(impact_x, 0.0);
        vec2 di = p_pt - impact_pt;
        float dist_i = length(di);

        // White-hot ablation plasma splash pressed flat against the vertical left face of the cap!
        float splash_y = length(vec2(di.x * 2.1, di.y * 0.75));
        float molten_core = exp(-splash_y * 0.42) * (1.25 + melt_heat * 0.65);
        float cyan_corona = exp(-dist_i * 0.12) * (0.68 + beam_power * 0.30);
        float outer_halo = exp(-dist_i * 0.048) * 0.34;

        // Subtle molten orange-white ablation heat right along the vertical contact line!
        vec3 ablation_hot = mix(vec3(1.0, 0.56, 0.16), white_hot, exp(-splash_y * 0.55));
        glow_rgb += ablation_hot * molten_core * 0.92;
        glow_rgb += cyan * cyan_corona + mix(violet, cyan, 0.6) * outer_halo;

        // Iconic concentric cyan optical lens flare ring around laser impact (exact Stitch 08 detail!)
        float ring_r = 13.0 + beam_power * 2.0;
        float ring = exp(-pow(abs(dist_i - ring_r) * 0.78, 2.0)) * 0.36;
        float ring2 = exp(-pow(abs(length(di + vec2(17.0, -2.0)) - 7.5) * 0.85, 2.0)) * 0.22;
        glow_rgb += cyan * (ring + ring2);
    }

    // 5. High-Velocity Molten Ablation & Ricochet Sparks Spraying BACKWARD off the Cap! (`Row 1 & 2`)
    int pcount = int(u_interact.w + 0.5);
    for (int i = 0; i < 140; i++) {
        if (i >= pcount) break;
        vec4 p1 = fetch_data(i, 1);
        vec4 p2 = fetch_data(i, 2);
        vec2 pt = vec2(p1.x * bar_w, p1.y);
        float sz = p2.x;
        vec2 vel_pt = vec2(p1.z * bar_w, p1.w);
        float vlen = length(vel_pt);
        float streak = clamp(vlen * 0.12, 1.2, 10.5);
        float r_max = streak + sz * 3.0 + 3.0;
        vec2 dp = p_pt - pt;
        if (abs(dp.x) > r_max || abs(dp.y) > r_max) continue;

        float life = p2.y;
        float env = smoothstep(0.0, 0.14, life) * smoothstep(1.0, 0.84, life);
        int shape = int(floor(p2.w));

        vec2 dir_v = (vlen > 0.2) ? (vel_pt / vlen) : vec2(-1.0, 0.0);
        vec2 tail = pt - dir_v * streak;
        vec2 st = sd_segment_t(p_pt, tail, pt);
        float w = max(sz * 0.38 * (0.35 + 0.65 * st.y), 0.22);

        vec3 scol;
        if (shape == 1) {
            // Molten incandescent metal droplet sheared off the melting fader cap!
            scol = blackbody_ramp(0.45 + p2.z * 0.78 * (0.4 + 0.6 * life));
        } else if (shape == 2) {
            // Hot magenta-cyan plasma mist spark
            scol = mix(magenta, cyan, p2.z * 1.6);
        } else {
            // Blinding white-cyan coherent laser ricochet streak
            scol = mix(cyan, white_hot, 0.45 + life * 0.55);
        }
        glow_rgb += scol * (exp(-st.x / w) * 1.22 + exp(-st.x / (w * 3.0)) * 0.34) * env;
    }

    frag_color = compose_output(solid_rgb, solid_a, glow_rgb);
}
