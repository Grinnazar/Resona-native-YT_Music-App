// 02 · CLASSICAL / PIANO — Silent Piano Key Roll (Stitch: progress_slim_02_piano.jpg)
// Full miniature 2.5D grand piano keyboard (52 white keys + authentic 2-3 black key octaves)
// with warm candlelight amber glow on played keys, cool graphite unplayed keys, and tactile
// spring-loaded mechanical clicking animation!

bool has_black_after(int wi) {
    int m = wi - (wi / 7) * 7;
    return (m == 0 || m == 1 || m == 3 || m == 4 || m == 5);
}

void main() {
    float bar_w = u_rect.w;
    float bx = (v_uv.x - u_rect.x) / max(u_rect.y - u_rect.x, 0.0001);
    float px = bx * bar_w;
    float py = (v_uv.y - u_rect.z) * u_size.y;

    vec3 solid_rgb = vec3(0.0);
    float solid_a = 0.0;
    vec3 glow_rgb = vec3(0.0);

    const int N_WHITE = 52;
    float key_w = bar_w / float(N_WHITE);
    float half_h = 10.5; // 21px tall sleek 2.5D piano key roll matching Stitch 02!

    // 1. Soft unclipped warm candlelight amber aura radiating above & below played keys
    if (bx >= -0.02 && bx <= u_progress + 0.05) {
        float played_mask = smoothstep(u_progress + 0.035, u_progress - 0.02, bx)
            * smoothstep(-0.02, 0.015, bx);
        float y_fall = exp(-max(abs(py) - half_h * 0.65, 0.0) * 0.14);
        float breath = 0.85 + 0.15 * sin(u_time * 2.4 + bx * 8.0) + u_audio.z * 0.22;
        glow_rgb += vec3(0.96, 0.56, 0.14) * played_mask * y_fall * 0.34 * breath;
    }

    // Only shade keyboard pixels inside horizontal bounds
    if (px >= -1.0 && px <= bar_w + 1.0 && abs(py) <= half_h + 6.0) {
        int wi = clamp(int(floor(px / key_w)), 0, N_WHITE - 1);
        float local_x = px - (float(wi) + 0.5) * key_w;
        vec4 wk = fetch_data(wi, 0); // (press_depth, warm_glow, impact_flash, is_lit)
        float press = clamp(wk.x, 0.0, 1.0);
        float glow = wk.y;
        float flash = wk.z;
        float lit = clamp(wk.w, 0.0, 1.0);

        // Tactile 2.5D key-click mechanics: pressed key sinks down (-y), tilts slightly darker
        // along the top seam, compresses its front 3D lip, and radiates deeper warm amber!
        float sink_y = press * 2.6;
        float lip_h = mix(2.7, 0.9, press);
        float key_half_w = key_w * 0.5 - 0.55;
        vec2 q_w = vec2(local_x, py + sink_y * 0.55);
        float d_white = sd_round_box(q_w, vec2(key_half_w, half_h - sink_y * 0.25), 1.4);
        float w_a = smoothstep(0.65, -0.45, d_white);

        // Recessed dark key-bed slot visible behind/around depressed keys
        float bed_d = sd_round_box(vec2(local_x, py), vec2(key_w * 0.5, half_h + 0.6), 1.6);
        float bed_a = smoothstep(0.8, -0.3, bed_d) * 0.72;
        solid_rgb = vec3(0.03, 0.035, 0.05);
        solid_a = bed_a;

        if (w_a > 0.002) {
            float top_y = half_h - sink_y * 0.8;
            float bot_y = -half_h - sink_y * 0.3;
            float v_t = clamp((py - bot_y) / max(top_y - bot_y, 1.0), 0.0, 1.0);
            float is_front_lip = smoothstep(lip_h + 0.6, lip_h - 0.5, py - bot_y);

            // Unplayed cool obsidian-slate ivory vs Played warm illuminated ivory-gold (exact Stitch 02!)
            vec3 unlit_top = mix(vec3(0.18, 0.22, 0.28), vec3(0.28, 0.33, 0.41), v_t);
            vec3 unlit_lip = vec3(0.11, 0.14, 0.19);
            vec3 unlit_col = mix(unlit_top, unlit_lip, is_front_lip);

            // Crisp razor cutoff right at playhead pill so lit glow never spills past the needle!
            float key_lit = lit * smoothstep(u_progress * bar_w + 1.5, u_progress * bar_w - 1.5, px);
            vec3 lit_ivory = mix(vec3(0.98, 0.78, 0.40), vec3(1.0, 0.96, 0.82), pow(v_t, 0.65));
            // Pressed key deepens into rich glowing golden-amber just like Stitch 02!
            vec3 pressed_amber = mix(vec3(0.94, 0.50, 0.10), vec3(1.0, 0.78, 0.30), v_t);
            vec3 lit_top = mix(lit_ivory, pressed_amber, press * 0.82);
            vec3 lit_lip = mix(vec3(0.76, 0.46, 0.14), vec3(0.58, 0.28, 0.06), press);
            vec3 lit_col = mix(lit_top, lit_lip, is_front_lip);

            vec3 col = mix(unlit_col, lit_col, key_lit);
            // Crisp specular top catchlight + recessed shadow along key sides when depressed
            float edge_shade = smoothstep(key_half_w, key_half_w - 1.4, abs(local_x));
            col *= mix(0.84, 1.0, edge_shade);
            // Hammer impact highlight flash right on key click!
            col += vec3(1.0, 0.92, 0.70) * flash * 0.42;
            // Subtle warm top bevel shadow when pressed down into the keybed
            col *= 1.0 - press * smoothstep(0.65, 1.0, v_t) * 0.30;

            solid_rgb = mix(solid_rgb, col, w_a);
            solid_a = max(solid_a, w_a);

            // Emissive warm amber glow escaping around struck keys
            if (key_lit > 0.05 || press > 0.05) {
                glow_rgb += vec3(1.0, 0.65, 0.18) * w_a * (glow * key_lit * 0.24 + press * 0.32 + flash * 0.45);
            }
        }

        // 2. Authentic Raised 2.5D Black Sharp/Flat Keys overlapping white key seams!
        // Check seam to left (wi - 1) and seam to right (wi)
        for (int s = 0; s < 2; s++) {
            int bi = wi - 1 + s;
            if (bi < 0 || bi >= N_WHITE - 1) continue;
            if (!has_black_after(bi)) continue;

            float seam_x = float(bi + 1) * key_w;
            vec4 bk = fetch_data(bi, 3); // (press_depth, warm_glow, impact_flash, is_lit)
            float b_press = clamp(bk.x, 0.0, 1.0);
            float b_glow = bk.y;
            float b_flash = bk.z;
            float b_lit = clamp(bk.w, 0.0, 1.0);

            float bk_w = key_w * 0.62;
            float bk_h = half_h * 1.24; // covers upper ~62% of white keys
            float bk_top = half_h + 0.4 - b_press * 1.4;
            float bk_center_y = bk_top - bk_h * 0.5;
            vec2 q_b = vec2(px - seam_x, py - bk_center_y);

            // Soft 2.5D cast drop shadow onto adjacent white keys beneath the raised black key
            float d_sh = sd_round_box(q_b - vec2(1.1, -1.5), vec2(bk_w * 0.5, bk_h * 0.5), 1.2);
            float sh_a = smoothstep(2.0, -0.5, d_sh) * (0.58 - b_press * 0.28);
            solid_rgb *= (1.0 - sh_a * 0.65);

            float d_blk = sd_round_box(q_b, vec2(bk_w * 0.5, bk_h * 0.5), 1.1);
            float blk_a = smoothstep(0.6, -0.45, d_blk);
            if (blk_a > 0.002) {
                float bv = clamp((py - (bk_top - bk_h)) / max(bk_h, 1.0), 0.0, 1.0);
                // Inner top bevel face vs sloped front face of ebony key
                float bevel_front = smoothstep(0.24, 0.06, bv);
                float side_hi = smoothstep(bk_w * 0.5, bk_w * 0.18, abs(q_b.x));

                vec3 unlit_ebony = mix(vec3(0.05, 0.06, 0.08), vec3(0.13, 0.15, 0.19), bv * 0.8 + side_hi * 0.25);
                vec3 lit_ebony = mix(vec3(0.24, 0.15, 0.06), vec3(0.58, 0.36, 0.12), bv * 0.55 + side_hi * 0.3);
                // Pressed black key lights with warm golden-bronze top sheen!
                vec3 b_col = mix(unlit_ebony, lit_ebony, b_lit * 0.85 + b_press * 0.35);
                // Crisp vertical specular catchlight on black key top ridge
                b_col += mix(vec3(0.16, 0.20, 0.26), vec3(0.95, 0.72, 0.34), b_lit)
                    * smoothstep(0.65, 1.0, side_hi) * (1.0 - bevel_front) * 0.45;
                b_col += vec3(1.0, 0.86, 0.50) * (b_press * 0.32 + b_flash * 0.55);

                solid_rgb = mix(solid_rgb, b_col, blk_a);
                solid_a = max(solid_a, blk_a);
                if (b_lit > 0.05 || b_glow > 0.05) {
                    glow_rgb += vec3(1.0, 0.68, 0.18) * blk_a * (b_press * 0.35 + b_flash * 0.45);
                }
            }
        }
    }

    // 3. Soft golden dust motes rising off struck piano keys
    int pcount = int(u_interact.w + 0.5);
    for (int i = 0; i < 32; i++) {
        if (i >= pcount) break;
        vec4 p1 = fetch_data(i, 1);
        vec4 p2 = fetch_data(i, 2);
        vec2 dp = vec2(px - p1.x * bar_w, py - p1.y);
        float r_max = p2.x * 4.5 + 2.0;
        if (abs(dp.x) > r_max || abs(dp.y) > r_max) continue;
        float d = length(dp);
        float env = smoothstep(0.0, 0.2, p2.y) * smoothstep(1.0, 0.7, p2.y);
        glow_rgb += vec3(1.0, 0.78, 0.34) * exp(-d / max(p2.x * 0.8, 0.3)) * env * 0.55;
    }

    frag_color = compose_output(solid_rgb, solid_a, glow_rgb);
}
