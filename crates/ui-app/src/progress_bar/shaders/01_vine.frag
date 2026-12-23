// 01 · CALM / AMBIENT — Growing Botanical Vine (Stitch: progress_slim_01_vine.jpg)
// Woody organic vine stem + 22 independently growing veined 2.5D botanical branches
// (fastest near current playhead, completing over next 30% of song) + glowing emerald bud.

float vine_center_y(float bx) {
    float s = u_extra.z * 6.0;
    return 2.6 * sin(bx * 19.0 + s) + 1.3 * cos(bx * 37.0 + 0.6)
        + 0.45 * sin(bx * 11.0 - u_time * 0.75) * smoothstep(0.0, 0.15, bx);
}

// Evaluates a sculpted 2.5D botanical leaf at local coordinates `lp` (x along leaf 0..len, y across).
// Returns vec4(color.rgb, alpha) with central midrib, lateral veins, top-lit specular & fresh glow.
vec4 eval_leaf(vec2 lp, float len, float wid, float freshness, float leaf_seed) {
    if (lp.x < -1.0 || lp.x > len + 1.2 || abs(lp.y) > wid + 1.5) {
        return vec4(0.0);
    }
    float u = clamp(lp.x / max(len, 0.001), 0.0, 1.0);
    // Authentic pointed almond-botanical leaf profile (narrow petiole, lush belly, pointed apex)
    float profile = sin(pow(u, 0.76) * PI) * (1.0 - 0.14 * u);
    float half_w = wid * profile;
    // Slight natural banana curve along leaf axis
    float curve_y = lp.y - sin(u * PI) * wid * 0.14 * (leaf_seed - 0.5);
    float d = abs(curve_y) - half_w;
    // Smooth tip & base cap
    float cap_d = max(-lp.x, lp.x - len);
    float sdf = max(d, cap_d * 0.65);

    float alpha = smoothstep(0.85, -0.55, sdf);
    if (alpha <= 0.002) return vec4(0.0);

    // 2.5D leaf surface lighting: upper blade sunlit, lower blade shadowed across central midrib
    float v_norm = clamp(curve_y / max(half_w, 0.2), -1.0, 1.0);
    float midrib = exp(-abs(curve_y) * 2.6) * smoothstep(0.95, 0.1, u);
    // Delicate angled lateral veins branching forward from midrib
    float vein_wave = sin((u * 14.0 - abs(v_norm) * 2.6) * PI);
    float veins = smoothstep(0.78, 0.98, vein_wave) * (1.0 - abs(v_norm) * 0.55) * 0.25;

    // Color palette matching Stitch 01 (`progress_slim_01_vine.jpg`): deep forest -> vibrant leaf -> fresh bud green
    vec3 deep_green = vec3(0.11, 0.30, 0.14);
    vec3 mid_green = vec3(0.24, 0.58, 0.27);
    vec3 bright_green = vec3(0.54, 0.88, 0.44);
    vec3 sprout_lime = vec3(0.72, 0.98, 0.58);

    float light_side = smoothstep(-0.85, 0.95, v_norm * 0.65 + (1.0 - u) * 0.25 + 0.35);
    vec3 col = mix(deep_green, mid_green, light_side);
    col = mix(col, bright_green, smoothstep(0.45, 1.0, light_side) * 0.75 + u * 0.18);
    // Sunlit specular highlight along upper edge & crisp dark underside shadow
    float rim = smoothstep(0.55, 1.0, abs(v_norm)) * step(0.0, v_norm);
    col += vec3(0.14, 0.26, 0.11) * rim;
    col = mix(col, vec3(0.68, 0.92, 0.56), midrib * 0.55 + veins);
    // Newly sprouting branches near the playhead glow brighter fresh chartreuse-green!
    col = mix(col, sprout_lime, freshness * 0.48);

    return vec4(col, alpha);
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

    // 1. Subtle unplayed guide hairline (right of playhead, matching Stitch 01)
    if (bx >= u_progress && bx <= 1.0) {
        float guide_d = abs(py);
        float guide_a = smoothstep(0.95, 0.0, guide_d) * 0.16 * smoothstep(1.0, 0.96, bx);
        solid_rgb = mix(solid_rgb, vec3(0.58, 0.64, 0.60), guide_a);
        solid_a = max(solid_a, guide_a);
    }

    // 2. Woody 2.5D main botanical stem (growing smoothly up to `head_x`)
    if (px >= -2.0 && px <= head_x + 3.0) {
        float cy = vine_center_y(bx);
        // Estimate tangent for true perpendicular distance
        float cy_next = vine_center_y(bx + 0.004);
        float slope = (cy_next - cy) / max(0.004 * bar_w, 0.001);
        float perp_d = (py - cy) / sqrt(1.0 + slope * slope);

        // Taper stem gently from thick woody base (left) to delicate fresh green shoot near tip!
        float tip_dist = max(head_x - px, 0.0);
        float tip_taper = smoothstep(0.0, 28.0, tip_dist);
        float base_thick = mix(2.15, 1.35, clamp(bx, 0.0, 1.0)) * (0.55 + 0.45 * tip_taper);
        // Subtle organic woody knots
        float bark_wobble = 0.18 * sin(px * 0.24 + u_extra.z * 9.0);
        float radius = base_thick + bark_wobble;

        float stem_clip = smoothstep(head_x + 1.5, head_x - 1.0, px) * smoothstep(-1.5, 1.0, px);
        float stem_a = smoothstep(radius + 0.7, radius - 0.55, abs(perp_d)) * stem_clip;
        if (stem_a > 0.002) {
            float n_y = clamp(perp_d / max(radius, 0.2), -1.0, 1.0);
            float bark = fbm3(vec2(px * 0.18, perp_d * 1.4));
            // Cylindrical 2.5D woody bark lighting (warm sunlit top, deep shadowed bottom)
            vec3 bark_dark = vec3(0.20, 0.16, 0.10);
            vec3 bark_mid = vec3(0.42, 0.34, 0.21);
            vec3 bark_hi = vec3(0.62, 0.55, 0.36);
            vec3 young_shoot = vec3(0.32, 0.66, 0.28);

            vec3 bark_col = mix(bark_dark, bark_mid, smoothstep(-0.9, 0.4, n_y));
            bark_col = mix(bark_col, bark_hi, smoothstep(0.25, 0.9, n_y) * (0.65 + 0.35 * bark));
            // Fresh green shoot near the growing bud tip!
            bark_col = mix(young_shoot, bark_col, smoothstep(4.0, 42.0, tip_dist));
            // Soft drop shadow underneath stem
            solid_rgb = mix(solid_rgb, bark_col, stem_a);
            solid_a = max(solid_a, stem_a);
        }
        // Subtle shadow directly beneath stem
        float sh_a = smoothstep(radius + 2.2, 0.0, abs(perp_d + 1.6)) * 0.24 * stem_clip * (1.0 - stem_a);
        solid_a = max(solid_a, sh_a);
    }

    // 3. 22 Independently Growing Botanical Branches & Veined 2.5D Leaves!
    for (int i = 0; i < 22; i++) {
        vec4 br0 = fetch_data(i, 0); // (branch_x, growth, side*angle, sway)
        vec4 br3 = fetch_data(i, 3); // (len_px, leaf_count, freshness, curl)
        float growth = br0.y;
        if (growth <= 0.005) continue;

        float anchor_x = br0.x * bar_w;
        // Fast horizontal bounding cull
        if (abs(px - anchor_x) > br3.x + 18.0) continue;

        float anchor_y = vine_center_y(br0.x);
        vec2 origin = vec2(anchor_x, anchor_y);

        float side = sign(br0.z);
        float base_ang = abs(br0.z);
        float sway = br0.w;
        float freshness = br3.z;
        float curl = br3.w;

        // Growing twig length scales smoothly with front-loaded `growth`
        float cur_len = br3.x * (0.14 + 0.86 * growth);
        // Young twigs curl slightly closer to the stem and unfurl gracefully outward!
        float ang = side * (base_ang * (0.58 + 0.42 * growth) + sway);
        vec2 dir = vec2(cos(ang), sin(ang));
        vec2 nrm = vec2(-dir.y, dir.x);

        // Gently arched 2-segment curved twig
        vec2 mid_pt = origin + dir * (cur_len * 0.52) + nrm * (side * (2.6 + curl * 3.5));
        vec2 tip_pt = origin + dir * cur_len + nrm * (side * (1.2 - curl * 2.0));

        // Draw delicate tapered green-wood twig
        vec2 s1 = sd_segment_t(p_pt, origin, mid_pt);
        vec2 s2 = sd_segment_t(p_pt, mid_pt, tip_pt);
        float twig_d = min(s1.x, s2.x);
        float twig_t = (s1.x < s2.x) ? s1.y * 0.5 : 0.5 + s2.y * 0.5;
        float twig_r = mix(1.05, 0.42, twig_t) * (0.55 + 0.45 * growth);
        float twig_a = smoothstep(twig_r + 0.6, twig_r - 0.35, twig_d);
        if (twig_a > 0.002) {
            vec3 twig_col = mix(vec3(0.36, 0.32, 0.19), vec3(0.32, 0.62, 0.27), twig_t * 0.65 + freshness * 0.45);
            solid_rgb = mix(solid_rgb, twig_col, twig_a);
            solid_a = max(solid_a, twig_a);
        }

        // Draw 3-4 staggered veined leaves along the growing branch (each unfurls sequentially!)
        int n_leaves = int(br3.y + 0.5);
        for (int li = 0; li < 4; li++) {
            if (li >= n_leaves) break;
            float lf = float(li);
            // Leaf onset staggered along branch growth so leaves visibly sprout one by one!
            float leaf_start = lf * 0.17;
            float leaf_g = clamp((growth - leaf_start) / max(1.0 - leaf_start, 0.2), 0.0, 1.0);
            leaf_g = 1.0 - pow(1.0 - leaf_g, 2.2);
            if (leaf_g <= 0.02) continue;

            float frac_along = (li == n_leaves - 1) ? 0.98 : (0.34 + lf * 0.26);
            vec2 l_origin = mix(
                mix(origin, mid_pt, clamp(frac_along * 2.0, 0.0, 1.0)),
                mix(mid_pt, tip_pt, clamp(frac_along * 2.0 - 1.0, 0.0, 1.0)),
                step(0.5, frac_along)
            );
            float l_side = (li == n_leaves - 1) ? 0.0 : ((li % 2 == 0) ? 1.0 : -1.0);
            float open_ang = ang + l_side * (0.48 + 0.26 * leaf_g) + sway * 0.55;
            vec2 l_dir = vec2(cos(open_ang), sin(open_ang));
            vec2 l_perp = vec2(-l_dir.y, l_dir.x);

            vec2 rel = p_pt - l_origin;
            vec2 lp = vec2(dot(rel, l_dir), dot(rel, l_perp));
            float l_len = (10.2 + 3.4 * hash11(float(i) * 7.1 + lf * 3.3)) * leaf_g;
            float l_wid = l_len * (0.41 + 0.06 * leaf_g);
            float l_fresh = clamp(freshness * 0.7 + (1.0 - leaf_g) * 0.85, 0.0, 1.0);

            vec4 leaf = eval_leaf(lp, l_len, l_wid, l_fresh, hash11(float(i * 5 + li)));
            if (leaf.a > 0.002) {
                solid_rgb = mix(solid_rgb, leaf.rgb, leaf.a);
                solid_a = max(solid_a, leaf.a);
                // Soft fresh bioluminescent glow on newly sprouting leaves!
                if (l_fresh > 0.15) {
                    glow_rgb += vec3(0.20, 0.65, 0.30) * leaf.a * l_fresh * 0.22;
                }
            }
        }
    }

    // 4. Luminous Glowing Emerald Tip Bud right at the playhead (`head_x`) matching Stitch 01!
    if (u_progress > 0.004) {
        vec2 bud_pos = vec2(head_x - 3.5, vine_center_y(u_progress));
        vec2 d_bud = p_pt - bud_pos;
        float dist_bud = length(d_bud);
        // Sculpted glowing emerald leaf-bud pair hugging the growing vine tip
        float pulse = 0.88 + 0.14 * sin(u_time * 3.2) + u_audio.z * 0.25;
        vec4 bud1 = eval_leaf(vec2(d_bud.x + 3.0, d_bud.y - 1.1), 8.2, 3.2, 1.0, 0.8);
        vec4 bud2 = eval_leaf(vec2(d_bud.x + 3.0, -d_bud.y - 1.1), 7.6, 2.9, 1.0, 0.2);
        float bud_a = max(bud1.a, bud2.a);
        if (bud_a > 0.002) {
            vec3 bud_col = mix(vec3(0.48, 0.96, 0.50), vec3(0.92, 1.0, 0.88), smoothstep(5.5, 0.0, dist_bud));
            solid_rgb = mix(solid_rgb, bud_col, bud_a);
            solid_a = max(solid_a, bud_a);
        }
        // Soft radial emerald bioluminescent aura around the growing tip
        glow_rgb += vec3(0.28, 0.92, 0.48) * exp(-dist_bud * 0.13) * 0.72 * pulse;
        glow_rgb += vec3(0.72, 1.0, 0.80) * exp(-dist_bud * 0.40) * 0.65 * pulse;
    }

    // 5. Floating luminous emerald pollen / dew motes
    int pcount = int(u_interact.w + 0.5);
    for (int i = 0; i < 64; i++) {
        if (i >= pcount) break;
        vec4 p1 = fetch_data(i, 1);
        vec4 p2 = fetch_data(i, 2);
        vec2 pt = vec2(p1.x * bar_w, p1.y);
        vec2 dp = p_pt - pt;
        float r_max = p2.x * 5.0 + 3.0;
        if (abs(dp.x) > r_max || abs(dp.y) > r_max) continue;

        float d = length(dp);
        float life_env = smoothstep(0.0, 0.22, p2.y) * smoothstep(1.0, 0.75, p2.y);
        float twinkle = 0.65 + 0.35 * sin(u_time * 5.0 + fract(p2.w) * TAU);
        vec3 col = mix(vec3(0.35, 0.88, 0.45), vec3(0.82, 1.0, 0.78), p2.z);
        glow_rgb += col * (exp(-d / max(p2.x * 0.55, 0.25)) * 0.65 + exp(-d / (p2.x * 2.1)) * 0.22) * life_env * twinkle;
    }

    frag_color = compose_output(solid_rgb, solid_a, glow_rgb);
}
