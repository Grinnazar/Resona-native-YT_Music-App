// 03 · METAL / HARD ROCK — Molten Lava Fissure (Stitch: progress_slim_03_lava.jpg)
// Dense viscous magma slowly sloshing left/right with real fluid advection, dark tectonic
// basalt fracture ahead, bulbous molten head, smoky orange plumes, and 150 heavy fire embers!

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

    // Sample 128-cell viscous lava fluid state
    vec4 fl0 = sample_row_linear(bx, 128, 0); // (height_h, vel_x, temperature, drift_phase)
    vec4 fl3 = sample_row_linear(bx, 128, 3); // (bubble_swell, fissure_y, smoke_density, 0)
    float h_fluid = fl0.x;
    float temp = fl0.z;
    float drift = fl0.w;
    float bubble = fl3.x;
    float fis_y = fl3.y;

    // 1. Unplayed Tectonic Dark Crack ahead of the lava (right of playhead, matching Stitch 03!)
    if (bx >= u_progress && bx <= 1.0) {
        float crack_wob = (fbm3(vec2(bx * 26.0, u_extra.z * 10.0)) - 0.5) * 4.5;
        float main_crack_y = fis_y + crack_wob;
        float d_crack = abs(py - main_crack_y);
        // Subtle branching hair-cracks
        float branch_y = main_crack_y + sin(bx * 54.0 + 1.2) * 3.8 * smoothstep(0.3, 0.8, noise2(vec2(bx * 18.0, 2.0)));
        float d_branch = abs(py - branch_y) + 0.55;
        float d_c = min(d_crack, d_branch);
        float c_mask = smoothstep(1.35, 0.15, d_c) * smoothstep(1.0, 0.96, bx);
        solid_rgb = mix(solid_rgb, vec3(0.02, 0.02, 0.03), c_mask * 0.85);
        solid_a = max(solid_a, c_mask * 0.85);
        // Faint molten heat bleeding slightly into the freshly splitting crack right ahead of head!
        float near_head = exp(-(px - head_x) * 0.065) * step(head_x, px);
        glow_rgb += vec3(1.0, 0.24, 0.04) * c_mask * near_head * 0.85;
    }

    // 2. Dense Viscous Molten Magma Channel (left of playhead, moving left/right with `drift`!)
    if (px >= -2.0 && px <= head_x + 14.0) {
        // Domain-warped magma coordinates ADVECTED by horizontal fluid momentum `drift`!
        vec2 magma_uv = vec2(bx * 15.0 - drift * 1.15, py * 0.19);
        float warp1 = fbm3(magma_uv + vec2(u_time * 0.08, -u_time * 0.05));
        float warp2 = fbm4(magma_uv * 2.2 + vec2(warp1 * 2.1, -warp1 * 1.6));
        float crust_cells = fbm4(magma_uv * 3.4 - vec2(warp2 * 1.4, u_time * 0.06));

        // Channel center undulates organically like a split molten tectonic fissure (Stitch 03!)
        float center_y = fis_y * 1.35 + h_fluid * 1.15 + (warp1 - 0.5) * 3.8;
        // Dense magma thickness swells where fluid converges & bubbles pop
        float base_half_w = (4.1 + clamp(h_fluid * 0.75, -1.1, 2.3) + bubble * 2.4)
            * smoothstep(-1.0, 4.0, px);

        // Bulbous incandescent molten magma head droplet at `head_x` (exact Stitch 03 silhouette!)
        vec2 head_c = vec2(head_x - 3.5, fis_y + h_fluid * 0.45);
        float neck_pinch = 1.0 - 0.36 * exp(-pow((px - (head_x - 13.0)) / 6.0, 2.0));
        float d_channel = abs(py - center_y) - base_half_w * neck_pinch;
        float channel_end = px - (head_x - 4.0);
        float sdf_chan = max(d_channel, channel_end);
        // Smoothly merge bulbous molten drop at playhead using polynomial smooth-min!
        float head_r = 5.4 + u_audio.y * 1.1 + u_audio2.y * 0.9;
        float sdf_head = length((p_pt - head_c) * vec2(0.80, 1.06)) - head_r;
        float k_smin = 3.4;
        float h_sm = clamp(0.5 + 0.5 * (sdf_head - sdf_chan) / k_smin, 0.0, 1.0);
        float sdf_lava = mix(sdf_head, sdf_chan, h_sm) - k_smin * h_sm * (1.0 - h_sm);

        // Dark cracked basalt cooling lip hugging the molten edge
        float crust_lip = smoothstep(2.8, 0.1, sdf_lava) * smoothstep(-1.5, 0.6, sdf_lava);
        if (crust_lip > 0.002 && px <= head_x + 6.0) {
            float rock_tex = fbm3(vec2(px * 0.32, py * 0.32));
            vec3 basalt = mix(vec3(0.05, 0.02, 0.02), vec3(0.24, 0.05, 0.02), rock_tex);
            solid_rgb = mix(solid_rgb, basalt, crust_lip * 0.88);
            solid_a = max(solid_a, crust_lip * 0.88);
        }

        // Dense viscous glowing magma interior with rich dark-crimson basalt islands & glowing orange fissures!
        float lava_a = smoothstep(0.85, -0.65, sdf_lava);
        if (lava_a > 0.002) {
            // Core depth (1 at center, 0 at crust rim)
            float depth = clamp(-sdf_lava / max(base_half_w, 1.5), 0.0, 1.0);
            // High-contrast molten veins vs darker dense slag islands (exact Stitch 03 volcanic texture!)
            float molten_vein = pow(smoothstep(0.28, 0.84, warp2), 1.45);
            float crust_island = smoothstep(0.56, 0.80, crust_cells) * (1.0 - depth * 0.45);
            float head_boost = exp(-length(p_pt - head_c) * 0.15) * 0.48;
            float local_t = clamp(
                0.24 + depth * 0.36 + molten_vein * 0.56 - crust_island * 0.48 + bubble * 0.25 + head_boost,
                0.10,
                1.18
            );

            // Surface normal bump from convection texture for heavy viscous liquid sheen
            float eps = 0.09;
            float nx = fbm3(magma_uv * 2.2 + vec2(eps, 0.0)) - warp2;
            float ny = fbm3(magma_uv * 2.2 + vec2(0.0, eps)) - warp2;
            float spec = pow(clamp(dot(normalize(vec3(nx * 6.0, ny * 6.0, 1.0)), normalize(vec3(-0.2, 0.7, 0.7))), 0.0, 1.0), 10.0);

            vec3 magma_col = blackbody_ramp(local_t);
            magma_col += vec3(1.0, 0.75, 0.32) * spec * 0.28;
            solid_rgb = mix(solid_rgb, magma_col, lava_a);
            solid_a = max(solid_a, lava_a);

            // Restrained core emission so dark-red/orange volcanic marbling NEVER washes out to flat white!
            float hot_only = smoothstep(0.58, 1.12, local_t);
            glow_rgb += blackbody_ramp(local_t) * lava_a * (0.14 + hot_only * 0.46 + head_boost * 0.55);
        }

        // Volumetric deep-orange molten glow radiating above & below the fissure (unclipped!)
        float glow_d = max(sdf_lava, 0.0);
        float wide_glow = exp(-glow_d * 0.14) * smoothstep(head_x + 16.0, head_x - 2.0, px);
        float tight_glow = exp(-glow_d * 0.48) * smoothstep(head_x + 10.0, head_x - 1.0, px);
        glow_rgb += vec3(0.95, 0.18, 0.02) * wide_glow * (0.34 + u_audio.y * 0.20);
        glow_rgb += vec3(1.0, 0.46, 0.08) * tight_glow * 0.38;

        // Rising volumetric smoky orange heat haze billowing above the fissure (Stitch 03!)
        if (py > -3.0 && px <= head_x + 8.0) {
            float up_h = clamp((py + 2.0) / 28.0, 0.0, 1.0);
            float smoke_n = fbm4(vec2(bx * 11.0 - drift * 0.28, py * 0.085 - u_time * 0.42));
            float smoke_mask = smoothstep(0.28, 0.76, smoke_n)
                * sin(up_h * PI) * smoothstep(head_x + 6.0, head_x - 14.0, px)
                * smoothstep(-1.0, 12.0, px);
            glow_rgb += vec3(0.82, 0.22, 0.04) * smoke_mask * 0.36 * fl3.z;
        }
    }

    // 3. Heavy Fire Particles (150 sparks, glowing ember cinders, & warm smoke wisps!)
    int pcount = int(u_interact.w + 0.5);
    for (int i = 0; i < 160; i++) {
        if (i >= pcount) break;
        vec4 p1 = fetch_data(i, 1); // (x_bar, y_px, vx_bar, vy_px)
        vec4 p2 = fetch_data(i, 2); // (size, life, color_temp, shape+phase)
        vec2 pt = vec2(p1.x * bar_w, p1.y);
        float sz = p2.x;
        int shape = int(floor(p2.w));
        float r_max = (shape == 2) ? (sz * 2.2) : (sz * 4.2 + 5.0);
        vec2 dp = p_pt - pt;
        if (abs(dp.x) > r_max || abs(dp.y) > r_max) continue;

        float life = p2.y;
        float env = smoothstep(0.0, 0.18, life) * smoothstep(1.0, 0.84, life);
        if (shape == 2) {
            // Soft rising orange-lit smoke puff
            float d = length(dp) / max(sz, 1.0);
            float puff = exp(-d * d * 2.4) * env;
            glow_rgb += vec3(0.75, 0.22, 0.05) * puff * 0.17;
        } else if (shape == 1) {
            // Heavy molten glowing cinder ember
            float d = length(dp);
            float cool_t = clamp(p2.z * (0.35 + 0.75 * life), 0.12, 1.15);
            vec3 ec = blackbody_ramp(cool_t);
            float core = smoothstep(sz * 0.9, 0.0, d);
            float halo = exp(-d / max(sz * 1.4, 0.5));
            glow_rgb += ec * (core * 1.15 + halo * 0.52) * env;
        } else {
            // Sharp velocity-streaked fire spark!
            vec2 vel_pt = vec2(p1.z * bar_w, p1.w);
            float vlen = length(vel_pt);
            vec2 tail = pt - (vlen > 0.5 ? (vel_pt / vlen) * min(vlen * 0.09, sz * 3.2) : vec2(0.0, -sz));
            float d = sd_segment(p_pt, tail, pt);
            float flick = 0.72 + 0.28 * sin(u_time * 24.0 + fract(p2.w) * TAU);
            float spark_t = clamp(p2.z * (0.45 + 0.75 * life), 0.22, 1.25);
            vec3 sc = blackbody_ramp(spark_t);
            glow_rgb += sc * (exp(-d / max(sz * 0.42, 0.22)) * 1.25 + exp(-d / max(sz * 1.5, 0.6)) * 0.35) * env * flick;
        }
    }

    frag_color = compose_output(solid_rgb, solid_a, glow_rgb);
}
