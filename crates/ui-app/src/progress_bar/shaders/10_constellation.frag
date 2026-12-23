// 10 · CINEMATIC / SCORE — Starlight Constellation Score (Stitch: progress_slim_10_constellation.jpg)
// Swirling cosmic nebula water-current + 150 space-dust particles flowing like an underwater river +
// dramatic per-star Supernova activation burst transitioning into 5 UNIQUE default idle star animations!

// Crisp 4-point optical telescope diffraction spikes + core
float diffraction_cross(vec2 dp, float angle, float ray_len, float core_r) {
    float ca = cos(angle);
    float sa = sin(angle);
    vec2 rp = vec2(ca * dp.x - sa * dp.y, sa * dp.x + ca * dp.y);
    float rx = exp(-abs(rp.y) / max(core_r * 0.34, 0.22)) * exp(-abs(rp.x) / max(ray_len, 1.0));
    float ry = exp(-abs(rp.x) / max(core_r * 0.34, 0.22)) * exp(-abs(rp.y) / max(ray_len, 1.0));
    return rx + ry;
}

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

    vec3 indigo_neb = vec3(0.26, 0.28, 0.72);
    vec3 lavender = vec3(0.68, 0.56, 1.00);
    vec3 cyan_star = vec3(0.54, 0.86, 1.00);
    vec3 star_white = vec3(0.96, 0.96, 1.00);

    // 1. Swirling Volumetric Cosmic Space-Dust Nebula River (flowing like a water current!)
    if (bx >= -0.02 && bx <= 1.02) {
        float x_env = smoothstep(-0.02, 0.03, bx) * smoothstep(1.02, 0.97, bx);
        // Sinuous river centerline matching the curl-noise water current
        float stream_y = 4.6 * sin(bx * 11.5 - u_time * 0.65) + 2.0 * cos(bx * 21.0 - u_time * 1.15);
        float d_stream = abs(py - stream_y);
        // Domain-warped nebula filaments flowing smoothly left -> right
        vec2 flow_uv = vec2(bx * 7.5 - u_time * 0.24, (py - stream_y * 0.5) * 0.085);
        float w1 = fbm3(flow_uv);
        float w2 = fbm4(flow_uv * 1.9 + vec2(w1 * 1.6 - u_time * 0.14, w1 * 1.2));

        // Brighter, richer nebula along the played half, subtle deep cosmos ahead!
        float played_boost = mix(0.32, 1.18, smoothstep(u_progress + 0.14, u_progress - 0.04, bx));
        float river_band = exp(-pow(d_stream / 13.5, 2.0));
        float neb_veil = smoothstep(0.24, 0.80, w2) * river_band * x_env * played_boost;
        vec3 neb_col = mix(indigo_neb, mix(lavender, cyan_star, w1), smoothstep(0.40, 0.85, w2));
        glow_rgb += neb_col * neb_veil * (0.58 + u_audio.x * 0.28);
    }

    // 2. Constellation Star-to-Star Beams (`N_STARS = 10`, Row 0 & Row 3)
    const int N_STARS = 10;
    vec2 prev_star = vec2(0.0);
    float prev_x_norm = 0.0;

    for (int i = 0; i < N_STARS; i++) {
        vec4 s0 = fetch_data(i, 0); // (star_x, star_y_px, activation_t, state: 0=unlit,1=act,2=idle)
        vec2 cur_star = vec2(s0.x * bar_w, s0.y);

        if (i > 0) {
            // Draw segment from `prev_star` to `cur_star`
            float seg_min_x = min(prev_star.x, cur_star.x) - 8.0;
            float seg_max_x = max(prev_star.x, cur_star.x) + 8.0;
            if (px >= seg_min_x && px <= seg_max_x) {
                vec2 st = sd_segment_t(p_pt, prev_star, cur_star);
                float seg_x_norm = mix(prev_x_norm, s0.x, st.y);

                // Unplayed faint celestial guide line (Stitch 10 right side!)
                float unlit_line = exp(-st.x * 1.55) * 0.18;
                glow_rgb += vec3(0.42, 0.48, 0.68) * unlit_line;

                // Played luminous constellation energy beam up to `u_progress`!
                if (u_progress > prev_x_norm) {
                    float lit_frac = clamp((u_progress - prev_x_norm) / max(s0.x - prev_x_norm, 0.001), 0.0, 1.0);
                    float lit_mask = smoothstep(lit_frac + 0.02, lit_frac - 0.015, st.y);
                    if (lit_mask > 0.002) {
                        // Travelling starlight energy pulse flowing from star to star!
                        float pulse_wave = 0.78 + 0.28 * sin(seg_x_norm * 36.0 - u_time * 4.5);
                        float beam_core = exp(-st.x * 1.75) * 1.05;
                        float beam_halo = exp(-st.x * 0.42) * 0.46;
                        glow_rgb += (star_white * beam_core + lavender * beam_halo) * lit_mask * pulse_wave;
                    }
                }
            }
        }
        prev_star = cur_star;
        prev_x_norm = s0.x;
    }

    // 3. Constellation Star Nodes: Unlit -> Supernova Activation Burst -> Per-Star Unique Default Idle!
    for (int i = 0; i < N_STARS; i++) {
        vec4 s0 = fetch_data(i, 0); // (star_x, star_y_px, activation_t, state)
        vec4 s3 = fetch_data(i, 3); // (variant 0..4, idle_phase, scale, flash)
        vec2 star_pt = vec2(s0.x * bar_w, s0.y);
        vec2 dp = p_pt - star_pt;
        if (abs(dp.x) > 32.0 || abs(dp.y) > 32.0) continue;

        float dist = length(dp);
        int state = int(s0.w + 0.5);
        float act_t = clamp(s0.z, 0.0, 1.0);
        int variant = int(s3.x + 0.5);
        float phase = s3.y;
        float sc = s3.z;
        float flash = s3.w;

        if (state == 0) {
            // Unlit dim silver-indigo astronomical star node waiting ahead
            float cross = diffraction_cross(dp, 0.0, 3.6 * sc, 0.65);
            float core = exp(-dist * 0.95);
            glow_rgb += vec3(0.42, 0.48, 0.66) * (core * 0.36 + cross * 0.24);
        } else if (state == 1) {
            // ---- DRAMATIC STAR ACTIVATION ANIMATION (Supernova Ignition!) ----
            float burst_env = sin(act_t * PI);
            float ease_out = 1.0 - pow(1.0 - act_t, 3.0);

            // Expanding circular celestial shockwave ring!
            float ring_r = 2.0 + ease_out * 21.0 * sc;
            float ring_w = mix(1.4, 0.45, act_t);
            float shock_ring = exp(-pow(abs(dist - ring_r) / ring_w, 2.0)) * (1.0 - act_t) * 1.15;

            // Rapidly sweeping & stretching supernova diffraction flare!
            float spin = ease_out * PI * 0.75;
            float ray_len = (7.0 + burst_env * 16.0) * sc;
            float spikes1 = diffraction_cross(dp, spin, ray_len, 1.1 + burst_env * 0.8);
            float spikes2 = diffraction_cross(dp, -spin * 0.6 + PI * 0.25, ray_len * 0.62, 0.75);

            float core = exp(-dist / (1.8 + burst_env * 1.6)) * (1.6 + flash * 1.1);
            float corona = exp(-dist / (6.5 + burst_env * 5.0)) * (0.75 + burst_env * 0.65);

            glow_rgb += star_white * (core + spikes1 * 0.95)
                + lavender * (corona + spikes2 * 0.75 + shock_ring * 0.7)
                + cyan_star * shock_ring * 0.85;
        } else {
            // ---- UNIQUE DEFAULT IDLE ANIMATION BASED ON EACH STAR'S VARIANT (0..4) ----
            float swell = 0.85 + u_audio.x * 0.35;
            if (variant == 0) {
                // Variant 0 · Pulsar Beacon: sharp stationary cross + rhythmic double-heartbeat ring!
                float p1 = fract(phase / TAU);
                float pr = 2.6 + p1 * 15.0 * sc;
                float pulse_ring = exp(-pow(abs(dist - pr) * 1.1, 2.0)) * (1.0 - p1) * 0.72;
                float beat = 0.82 + 0.30 * pow(max(sin(phase), 0.0), 4.0);
                float cross = diffraction_cross(dp, 0.0, 14.5 * sc * beat, 1.05);
                glow_rgb += star_white * (exp(-dist * 0.58) * 1.40 * beat + cross * 0.92)
                    + lavender * (exp(-dist * 0.19) * 0.62 + pulse_ring)
                    + cyan_star * pulse_ring * 0.55;
            } else if (variant == 1) {
                // Variant 1 · Rotating Quasar: majestically rotating 8-ray dual diffraction cross!
                float cross1 = diffraction_cross(dp, phase * 0.5, 14.5 * sc * swell, 1.0);
                float cross2 = diffraction_cross(dp, -phase * 0.35 + PI * 0.25, 9.5 * sc, 0.72);
                glow_rgb += star_white * (exp(-dist * 0.62) * 1.32 + cross1 * 0.85)
                    + mix(lavender, cyan_star, 0.45) * (cross2 * 0.75 + exp(-dist * 0.19) * 0.62);
            } else if (variant == 2) {
                // Variant 2 · Binary Twin Star: bright main star with an orbiting luminous companion!
                float orbit_r = 6.8 * sc;
                vec2 comp_pos = vec2(cos(phase), sin(phase) * 0.72) * orbit_r;
                float d_comp = length(dp - comp_pos);
                float cross_main = diffraction_cross(dp, 0.0, 12.5 * sc, 0.95);
                float cross_comp = diffraction_cross(dp - comp_pos, phase, 5.5, 0.55);
                float orbit_trail = exp(-pow(abs(length(vec2(dp.x, dp.y / 0.72)) - orbit_r) * 1.6, 2.0)) * 0.24;
                glow_rgb += star_white * (exp(-dist * 0.62) * 1.30 + cross_main * 0.82)
                    + lavender * (exp(-dist * 0.21) * 0.56 + orbit_trail)
                    + cyan_star * (exp(-d_comp * 0.95) * 1.25 + cross_comp * 0.78);
            } else if (variant == 3) {
                // Variant 3 · Chromatic Diamond Twinkle: lively shimmering diamond facet & prism hues!
                float tw = 0.72 + 0.42 * sin(phase * 2.0) * cos(phase * 1.3);
                float diam = abs(dp.x) + abs(dp.y);
                float prism = exp(-diam / (2.9 * sc * tw));
                float cross = diffraction_cross(dp, 0.0, 15.0 * sc * tw, 0.95);
                vec3 prism_col = mix(vec3(0.88, 0.62, 1.0), vec3(0.58, 0.94, 1.0), sin(phase) * 0.5 + 0.5);
                glow_rgb += star_white * (exp(-dist * 0.65) * 1.35 * tw + cross * 0.85)
                    + prism_col * (prism * 0.78 + exp(-dist * 0.20) * 0.58);
            } else {
                // Variant 4 · Orchestral Corona Swell: deep breathing radiant halo + soft ring!
                float breath = 0.82 + 0.34 * sin(phase) + u_audio.z * 0.35;
                float halo_ring = exp(-pow(abs(dist - 6.4 * sc * breath) * 0.85, 2.0)) * 0.56;
                float cross = diffraction_cross(dp, PI * 0.25, 11.8 * sc * breath, 1.0);
                glow_rgb += star_white * (exp(-dist * 0.56) * 1.35 * breath + cross * 0.78)
                    + lavender * (exp(-dist * 0.16) * 0.72 * breath + halo_ring);
            }
        }
    }

    // 4. 150 Space Dust Particles Flowing Along the Cosmic Water Current! (`Row 1 & 2`)
    int pcount = int(u_interact.w + 0.5);
    for (int i = 0; i < 160; i++) {
        if (i >= pcount) break;
        vec4 p1 = fetch_data(i, 1);
        vec4 p2 = fetch_data(i, 2);
        vec2 pt = vec2(p1.x * bar_w, p1.y);
        float sz = p2.x;
        vec2 vel_pt = vec2(p1.z * bar_w, p1.w);
        float vlen = length(vel_pt);
        float streak = clamp(vlen * 0.08, 0.6, 4.8);
        float r_max = streak + sz * 3.2 + 2.5;
        vec2 dp = p_pt - pt;
        if (abs(dp.x) > r_max || abs(dp.y) > r_max) continue;

        float life = p2.y;
        float env = smoothstep(0.0, 0.16, life) * smoothstep(1.0, 0.82, life);
        float tw = 0.58 + 0.42 * sin(u_time * 4.5 + fract(p2.w) * TAU);
        int shape = int(floor(p2.w));
        // Space dust shines brighter inside the played cosmic river & stays dreamy ahead!
        float river_bright = mix(0.36, 1.0, smoothstep(u_progress + 0.12, u_progress - 0.04, p1.x));
        vec3 dcol = mix(mix(cyan_star, lavender, p2.z), star_white, 0.35);

        if (shape == 1) {
            // Tiny twinkling star-dust cross
            float cr = diffraction_cross(dp, fract(p2.w) * PI, sz * 2.4, sz * 0.45);
            glow_rgb += (star_white * exp(-length(dp) / max(sz * 0.5, 0.2)) * 0.9 + dcol * cr * 0.55)
                * env * tw * river_bright;
        } else {
            // Smooth water-current advected stardust wisp
            vec2 dir_v = (vlen > 0.1) ? (vel_pt / vlen) : vec2(1.0, 0.0);
            float d = sd_segment(p_pt, pt - dir_v * streak, pt);
            glow_rgb += dcol * (exp(-d / max(sz * 0.45, 0.22)) * 0.85 + exp(-d / (sz * 1.6)) * 0.28)
                * env * tw * river_bright;
        }
    }

    frag_color = compose_output(solid_rgb, solid_a, glow_rgb);
}
