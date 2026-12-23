// 05 · LO-FI / CHILLHOP — Flowing Liquid Water Wave (Stitch: progress_slim_05_water.jpg)
// Sculptural translucent cyan-teal flowing liquid ribbon driven by real wave-equation physics,
// internal glowing water caustics, crisp Fresnel specular highlights, glowing teardrop head,
// and just a handful of playful glassy droplets popping off crests!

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

    vec3 deep_teal = vec3(0.03, 0.28, 0.32);
    vec3 aqua_mid = vec3(0.11, 0.72, 0.72);
    vec3 cyan_hi = vec3(0.45, 0.96, 0.94);
    vec3 foam_white = vec3(0.90, 1.00, 1.00);

    // 1. Calm thin silver-aqua horizon guide line (right of playhead, matching Stitch 05)
    if (bx >= u_progress && bx <= 1.0) {
        float guide_a = smoothstep(0.9, 0.0, abs(py)) * 0.24 * smoothstep(1.0, 0.95, bx);
        solid_rgb = mix(solid_rgb, vec3(0.50, 0.65, 0.68), guide_a);
        solid_a = max(solid_a, guide_a);
    }

    // 2. Sculptural Flowing Translucent Liquid Water Ribbon (left of playhead)
    if (px >= -2.0 && px <= head_x + 14.0 && u_progress > 0.004) {
        vec4 w0 = sample_row_linear(bx, 128, 0); // (surface_y, thickness, vel_y, caustic)
        vec4 w3 = sample_row_linear(bx, 128, 3); // (crest_curl, slope, inner_wave_y, 0)

        float surf_y = w0.x;
        float thick = w0.y;
        float slope = w3.y;
        float curl = w3.x;

        // Smooth taper into the luminous teardrop head right at `head_x`
        float dist_to_head = max(head_x - px, 0.0);
        float head_taper = smoothstep(0.0, 22.0, dist_to_head);
        // Sculptural playful multi-crest wave silhouette matching Stitch 05 (`progress_slim_05_water.jpg`)!
        float sculptural_wave = 5.4 * sin(bx * 15.5 - u_time * 1.85 + u_extra.z * 5.0)
            + 2.4 * cos(bx * 29.0 - u_time * 2.9);
        float ribbon_y = mix(1.5 + 1.4 * sin(u_time * 2.6), surf_y * 0.75 + sculptural_wave * 0.65, head_taper);
        // Playful cresting curl wave lip
        float crest_swell = 1.0 + 0.55 * smoothstep(1.5, 8.5, ribbon_y);
        float half_th = (thick * 0.92 * crest_swell) * (0.48 + 0.52 * head_taper) * smoothstep(-1.0, 4.0, px);

        // True perpendicular distance to the undulating water ribbon
        float perp_scale = 1.0 / sqrt(1.0 + slope * slope * 0.22);
        float dy = (py - ribbon_y) * perp_scale;

        // Secondary curling translucent liquid splash strand breaking playfully over wave peaks!
        float strand_y = ribbon_y + (2.6 + curl * 2.8) * sin(bx * 22.0 - u_time * 2.7 + 0.7) * head_taper + 1.8;
        float d_strand = abs(py - strand_y) - (1.25 + curl * 0.95);

        float sdf_body = max(abs(dy) - half_th, px - (head_x - 3.0));
        // Playful wobbling glossy teardrop bead at the leading tip (`head_x`, exact Stitch 05!)
        float head_y = 1.8 + 1.5 * sin(u_time * 2.8) + w0.x * 0.18;
        vec2 head_c = vec2(head_x - 3.5, head_y);
        float wob_x = 0.78 + 0.08 * sin(u_time * 5.2);
        float wob_y = 1.12 - 0.08 * sin(u_time * 5.2);
        float sdf_head = length((p_pt - head_c) * vec2(wob_x, wob_y)) - (4.8 + u_audio.z * 0.9);

        // Smooth liquid surface-tension blend between ribbon, curling strand, and leading teardrop!
        float k_sm = 3.6;
        float h1 = clamp(0.5 + 0.5 * (sdf_head - sdf_body) / k_sm, 0.0, 1.0);
        float sdf = mix(sdf_head, sdf_body, h1) - k_sm * h1 * (1.0 - h1);

        float sdf_strand_clipped = max(d_strand, px - (head_x - 4.0));
        float h2 = clamp(0.5 + 0.5 * (sdf_strand_clipped - sdf) / 2.2, 0.0, 1.0);
        sdf = mix(sdf_strand_clipped, sdf, h2) - 2.2 * h2 * (1.0 - h2);

        float liquid_a = smoothstep(0.95, -0.55, sdf);
        if (liquid_a > 0.002) {
            // Physically inspired translucent water glass shading:
            // - Deep refractive teal interior
            // - Flowing internal aqua caustic ribbons
            // - Crisp bright white-cyan Fresnel specular edge rim
            float depth = clamp(-sdf / max(half_th, 1.5), 0.0, 1.2);
            float rim = pow(clamp(1.0 - depth, 0.0, 1.0), 1.8);
            float top_lit = smoothstep(-half_th, half_th, dy);

            float caust1 = sin(bx * 32.0 - u_time * 3.8 + dy * 0.55) * 0.5 + 0.5;
            float caust2 = fbm3(vec2(bx * 18.0 - u_time * 0.9, py * 0.22));
            float caustic_ribbon = pow(caust1 * 0.65 + caust2 * 0.55, 3.2);

            vec3 water_col = mix(deep_teal, aqua_mid, 0.35 + 0.55 * rim + 0.25 * top_lit);
            water_col = mix(water_col, cyan_hi, caustic_ribbon * 0.72 + rim * top_lit * 0.65);

            // Sharp specular glossy highlight along upper crest & leading water drop
            float spec_crest = pow(clamp(rim * top_lit, 0.0, 1.0), 2.4);
            float head_spec = exp(-length(p_pt - (head_c + vec2(0.8, 1.6))) * 0.75);
            water_col = mix(water_col, foam_white, clamp(spec_crest * 0.88 + head_spec * 0.95, 0.0, 1.0));

            // Translucent glass alpha (more transparent in deep center, crisp luminous rim!)
            float glass_a = liquid_a * mix(0.58, 0.92, rim * 0.75 + spec_crest * 0.25);
            solid_rgb = mix(solid_rgb, water_col, glass_a);
            solid_a = max(solid_a, glass_a);

            glow_rgb += cyan_hi * liquid_a * (caustic_ribbon * 0.32 + spec_crest * 0.42 + head_spec * 0.55);
        }

        // Soft glowing aqua underwater halo around ribbon & luminous droplet head
        float glow_d = max(sdf, 0.0);
        glow_rgb += aqua_mid * exp(-glow_d * 0.16) * 0.30 * smoothstep(head_x + 14.0, head_x - 2.0, px);
        glow_rgb += cyan_hi * exp(-length(p_pt - head_c) * 0.13) * 0.58;
    }

    // 3. Minimal clean glassy water droplets popping playfully off wave crests (~18 max)
    int pcount = int(u_interact.w + 0.5);
    for (int i = 0; i < 24; i++) {
        if (i >= pcount) break;
        vec4 p1 = fetch_data(i, 1);
        vec4 p2 = fetch_data(i, 2);
        vec2 pt = vec2(p1.x * bar_w, p1.y);
        float sz = p2.x;
        vec2 dp = p_pt - pt;
        float r_max = sz * 3.5 + 2.0;
        if (abs(dp.x) > r_max || abs(dp.y) > r_max) continue;

        float d = length(dp);
        float env = smoothstep(0.0, 0.18, p2.y) * smoothstep(1.0, 0.78, p2.y);
        float drop_a = smoothstep(sz + 0.5, sz - 0.45, d) * env;
        if (drop_a > 0.002) {
            float rim = clamp(d / max(sz, 0.2), 0.0, 1.0);
            float glint = exp(-length(dp - vec2(-sz * 0.28, sz * 0.32)) * 1.4);
            vec3 dcol = mix(aqua_mid, cyan_hi, rim * 0.75) + foam_white * glint * 0.9;
            solid_rgb = mix(solid_rgb, dcol, drop_a * 0.82);
            solid_a = max(solid_a, drop_a * 0.82);
        }
        glow_rgb += cyan_hi * exp(-d / max(sz * 1.25, 0.4)) * 0.32 * env;
    }

    frag_color = compose_output(solid_rgb, solid_a, glow_rgb);
}
