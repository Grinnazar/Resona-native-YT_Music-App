// 09 · ACOUSTIC / FOLK — Warm Firefly & Ember Trail (Stitch: progress_slim_09_firefly.jpg)
// Luminous amber-gold filament + animated half-transparent golden silk ribbon weaving gently
// through the bar + 148 fairy-style particles (4 distinct shapes, 4 lighting palettes, 3 drop/flight physics)!

vec3 fairy_palette(float c) {
    if (c < 0.28) return vec3(1.00, 0.74, 0.22); // warm honey firefly gold
    if (c < 0.56) return vec3(1.00, 0.94, 0.72); // pale fairy champagne ivory
    if (c < 0.80) return vec3(1.00, 0.54, 0.18); // soft sunset rose-amber
    return vec3(0.96, 0.98, 0.80);               // luminous sunlit dew-white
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

    vec3 amber_deep = vec3(0.76, 0.36, 0.06);
    vec3 amber_gold = vec3(1.00, 0.72, 0.22);
    vec3 ivory_hot = vec3(1.00, 0.96, 0.82);

    // 1. Clean fine warm-gray unplayed acoustic thread ahead of playhead (Stitch 09)
    if (bx >= u_progress && bx <= 1.0) {
        float thread_a = smoothstep(0.85, 0.0, abs(py)) * 0.24 * smoothstep(1.0, 0.95, bx);
        solid_rgb = mix(solid_rgb, vec3(0.56, 0.54, 0.50), thread_a);
        solid_a = max(solid_a, thread_a);
    }

    // 2. Luminous Golden Trail + Animated Half-Transparent Weaving Silk Ribbon! (`Row 0`)
    if (px >= -2.0 && px <= head_x + 6.0 && u_progress > 0.004) {
        vec4 r0 = sample_row_linear(bx, 128, 0); // (ribbon1_y, ribbon2_y, ribbon_alpha, strum)
        float w1_y = r0.x;
        float w2_y = r0.y;
        float rib_a = r0.z;
        float strum = r0.w;

        float clip_x = smoothstep(head_x + 1.5, head_x - 2.0, px) * smoothstep(-1.5, 4.0, px);
        // Intensity gently swells toward the luminous growing tip (exact Stitch 09 taper!)
        float prog_bright = 0.45 + 0.55 * smoothstep(0.0, max(u_progress, 0.05), bx);

        // Soft dreamy golden mist enveloping the played trail
        float mist_n = fbm3(vec2(bx * 10.0 - u_time * 0.35, py * 0.11));
        float mist = exp(-pow(py / (9.5 + strum * 4.5), 2.0)) * (0.45 + 0.55 * mist_n) * clip_x * prog_bright;
        glow_rgb += amber_deep * mist * 0.42;

        // ---- ANIMATED HALF-TRANSPARENT SILK WAVE RIBBON WEAVING THROUGH PROGRESS BAR ----
        // Filled gossamer veil between the centerline & undulating silk crest + shimmering wave edge!
        float d_r1 = abs(py - w1_y * 1.35);
        float d_r2 = abs(py - w2_y * 1.25);
        // Translucent silk curtain filling softly between wave 1 and the core trail
        float lo1 = min(0.0, w1_y * 1.35);
        float hi1 = max(0.0, w1_y * 1.35);
        float in_veil1 = smoothstep(lo1 - 1.5, lo1 + 0.8, py) * smoothstep(hi1 + 1.5, hi1 - 0.8, py);
        float lo2 = min(0.0, w2_y * 1.25);
        float hi2 = max(0.0, w2_y * 1.25);
        float in_veil2 = smoothstep(lo2 - 1.2, lo2 + 0.6, py) * smoothstep(hi2 + 1.2, hi2 - 0.6, py);

        float silk_shimmer = 0.68 + 0.32 * sin(px * 0.08 - u_time * 3.8 + py * 0.3);
        float veil_alpha = (in_veil1 * 0.42 + in_veil2 * 0.28) * rib_a * clip_x * silk_shimmer;
        // Translucent veil blends smoothly (both slight solid alpha + golden emissive sheen!)
        solid_rgb = mix(solid_rgb, amber_gold, veil_alpha * 0.62);
        solid_a = max(solid_a, veil_alpha * 0.52);
        glow_rgb += amber_gold * veil_alpha * 0.92;

        // Crisp glowing gossamer silk rim lines along both undulating ribbons!
        float rim1 = exp(-d_r1 * 0.92) * 0.82 + exp(-d_r1 * 0.30) * 0.34;
        float rim2 = exp(-d_r2 * 1.10) * 0.60 + exp(-d_r2 * 0.36) * 0.24;
        glow_rgb += mix(amber_gold, ivory_hot, 0.50) * (rim1 + rim2) * rib_a * clip_x;

        // Core glowing golden-amber progress line
        float d_core = abs(py);
        float core_solid = smoothstep(1.25, 0.15, d_core) * clip_x * prog_bright;
        solid_rgb = mix(solid_rgb, mix(amber_gold, ivory_hot, 0.72), core_solid);
        solid_a = max(solid_a, core_solid * 0.9);
        glow_rgb += (ivory_hot * exp(-d_core * 1.35) * 1.05
            + amber_gold * exp(-d_core * 0.45) * 0.72
            + amber_deep * exp(-d_core * 0.16) * 0.35) * clip_x * prog_bright;

        // Warm concentrated luminous tip right at `head_x`
        float tip_d = length(p_pt - vec2(head_x - 1.0, 0.0));
        glow_rgb += ivory_hot * exp(-tip_d * 0.42) * 0.95 + amber_gold * exp(-tip_d * 0.14) * 0.55;
    }

    // 3. 148 Multi-Shape, Multi-Lighting, Multi-Drop-Physics Fairy Particles! (`Row 1 & 2`)
    int pcount = int(u_interact.w + 0.5);
    for (int i = 0; i < 156; i++) {
        if (i >= pcount) break;
        vec4 p1 = fetch_data(i, 1);
        vec4 p2 = fetch_data(i, 2);
        vec2 pt = vec2(p1.x * bar_w, p1.y);
        float sz = p2.x;
        float r_max = sz * 4.5 + 4.0;
        vec2 dp = p_pt - pt;
        if (abs(dp.x) > r_max || abs(dp.y) > r_max) continue;

        float life = p2.y;
        float env = smoothstep(0.0, 0.18, life) * smoothstep(1.0, 0.78, life);
        int shape = int(floor(p2.w));
        float ph = fract(p2.w);
        // Independent fairy bioluminescent flicker per particle!
        float pulse = 0.52 + 0.48 * sin(u_time * (3.2 + float(shape) * 1.6) + ph * TAU);
        vec3 pcol = fairy_palette(p2.z);

        if (shape == 0) {
            // Shape 0: Dreamy glowing firefly bokeh orb (bright hot center + lush warm halo)
            float d = length(dp);
            float core = exp(-pow(d / max(sz * 0.48, 0.25), 2.0)) * 1.35;
            float halo = exp(-d / max(sz * 1.45, 0.6)) * 0.52;
            glow_rgb += (ivory_hot * core + pcol * halo) * env * pulse;
        } else if (shape == 1) {
            // Shape 1: Crisp 4-point twinkling fairy star!
            float ang = ph * TAU * 0.5;
            float ca = cos(ang);
            float sa = sin(ang);
            vec2 rp = vec2(ca * dp.x - sa * dp.y, sa * dp.x + ca * dp.y);
            float ray_x = exp(-abs(rp.y) / max(sz * 0.18, 0.16)) * exp(-abs(rp.x) / max(sz * 1.85, 0.8));
            float ray_y = exp(-abs(rp.x) / max(sz * 0.18, 0.16)) * exp(-abs(rp.y) / max(sz * 1.85, 0.8));
            float center = exp(-length(dp) / max(sz * 0.42, 0.22));
            glow_rgb += (ivory_hot * (center * 1.2 + (ray_x + ray_y) * 0.55) + pcol * (ray_x + ray_y) * 0.65) * env * pulse;
        } else if (shape == 2) {
            // Shape 2: Rotating elongated fairy diamond / petal (tumbling sparkle!)
            float ang = u_time * 1.9 + ph * TAU;
            float ca = cos(ang);
            float sa = sin(ang);
            vec2 rp = vec2(ca * dp.x - sa * dp.y, sa * dp.x + ca * dp.y);
            float diam = abs(rp.x) * 0.72 + abs(rp.y) * 1.45;
            float facet = smoothstep(sz * 0.95, 0.0, diam);
            float bloom = exp(-diam / max(sz * 1.35, 0.5));
            glow_rgb += (mix(pcol, ivory_hot, facet * 0.7) * (facet * 1.15 + bloom * 0.42)) * env * (0.65 + 0.35 * pulse);
        } else {
            // Shape 3: High-frequency pinpoint fairy stardust mote
            float d = length(dp);
            float glint = pow(pulse, 2.2);
            glow_rgb += mix(pcol, ivory_hot, 0.6) * exp(-d / max(sz * 0.48, 0.22)) * 1.15 * env * glint;
        }
    }

    frag_color = compose_output(solid_rgb, solid_a, glow_rgb);
}
