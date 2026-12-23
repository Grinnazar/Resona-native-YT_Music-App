// 07 · HIP-HOP / TRAP — Hydraulic 808 Bass Equalizer (Stitch: progress_slim_07_eq.jpg)
// 44 machined brushed-chrome metal + translucent ruby-crimson glass columns with real
// inter-bar crimson light reflection onto metallic chrome & playful jelly squash-and-stretch!

void main() {
    float bar_w = u_rect.w;
    float bx = (v_uv.x - u_rect.x) / max(u_rect.y - u_rect.x, 0.0001);
    float px = bx * bar_w;
    float py = (v_uv.y - u_rect.z) * u_size.y;

    vec3 solid_rgb = vec3(0.0);
    float solid_a = 0.0;
    vec3 glow_rgb = vec3(0.0);

    const int N_BARS = 64;
    float slot_w = bar_w / float(N_BARS);
    float base_y = -9.5; // sleek baseline so tall slender 808 bars punch upward freely unclipped!

    vec3 ruby_deep = vec3(0.32, 0.015, 0.07);
    vec3 ruby_mid = vec3(0.86, 0.07, 0.22);
    vec3 ruby_core = vec3(1.00, 0.28, 0.42);
    vec3 chrome_dark = vec3(0.14, 0.16, 0.21);
    vec3 chrome_mid = vec3(0.68, 0.72, 0.80);
    vec3 chrome_hi = vec3(0.98, 0.99, 1.00);

    // Evaluate nearby columns (i-1, i, i+1) so ruby glass light & reflection blooms cleanly across gaps!
    int ci_center = clamp(int(floor(px / slot_w)), 0, N_BARS - 1);
    for (int off = -2; off <= 2; off++) {
        int ci = ci_center + off;
        if (ci < 0 || ci >= N_BARS) continue;

        float col_cx = (float(ci) + 0.5) * slot_w;
        float lx = px - col_cx;
        vec4 c0 = fetch_data(ci, 0); // (height_px, squash_w, cap_y_px, energy_glow)
        vec4 c3 = fetch_data(ci, 3); // (is_chrome, neighbor_crimson_spill, refract_phase, lit_alpha)

        float h_px = c0.x;
        float squash_w = clamp(c0.y, 0.72, 1.35);
        float cap_y = c0.z;
        float energy = c0.w;
        bool is_chrome = (c3.x > 0.5);
        float crimson_spill = c3.y;
        float refract_ph = c3.z;
        float lit = c3.w;

        // 1. Unplayed recessed dark-slate horizontal dash waiting to jelly-pop up! (Stitch 07)
        float dash_hw = slot_w * 0.34;
        if (lit < 0.98 && off == 0) {
            float d_dash = sd_round_box(vec2(lx, py - (base_y + 1.4)), vec2(dash_hw, 1.35), 0.9);
            float dash_a = smoothstep(0.65, -0.45, d_dash) * (1.0 - lit);
            if (dash_a > 0.002) {
                float top_hi = smoothstep(0.0, 1.4, py - (base_y + 1.4));
                vec3 dash_col = mix(vec3(0.14, 0.16, 0.21), vec3(0.28, 0.31, 0.38), top_hi);
                solid_rgb = mix(solid_rgb, dash_col, dash_a);
                solid_a = max(solid_a, dash_a);
            }
        }

        if (h_px < 0.4 || lit < 0.01) continue;

        // Jelly-squashed slender vertical bar width (exact Stitch 07 slender hydraulic columns!)
        float bar_hw = clamp(slot_w * 0.31 * squash_w, 2.0, min(slot_w * 0.39, 5.2));
        float body_h = max(h_px, 1.2);
        float body_cy = base_y + body_h * 0.5;
        vec2 q_body = vec2(lx, py - body_cy);
        float d_body = sd_round_box(q_body, vec2(bar_hw, body_h * 0.5), 1.3);

        // Soft glowing crimson-glass light emission & underside floor reflection from every lit bar!
        float glow_d = max(d_body, 0.0);
        if (!is_chrome) {
            glow_rgb += vec3(0.95, 0.08, 0.24) * exp(-glow_d * 0.24) * energy * lit * 0.26;
            // Ruby light spilling onto dark obsidian floor right under the bar
            float floor_d = length(vec2(lx * 0.75, (py - (base_y - 2.0)) * 1.45));
            glow_rgb += vec3(0.98, 0.10, 0.26) * exp(-floor_d * 0.26) * energy * lit * 0.26;
        } else {
            // Brushed chrome reflects soft silver + neighbor crimson bounce onto floor!
            glow_rgb += mix(vec3(0.68, 0.74, 0.84), ruby_mid, clamp(crimson_spill * 0.5, 0.0, 0.7))
                * exp(-glow_d * 0.34) * energy * lit * 0.14;
        }

        // Only shade solid glass/metal body & floating cap for the immediate column (`off == 0`)
        if (off != 0) continue;

        float body_a = smoothstep(0.65, -0.45, d_body) * lit;
        if (body_a > 0.002) {
            float u_x = clamp(lx / max(bar_hw, 0.1), -1.0, 1.0); // -1..1 across bar width
            float v_y = clamp((py - base_y) / max(body_h, 1.0), 0.0, 1.0); // 0..1 bottom..top
            float edge_fresnel = pow(abs(u_x), 2.2);

            if (is_chrome) {
                // ---- MACHINED BRUSHED-CHROME METAL MATERIAL ----
                float brush = 0.90 + 0.10 * noise2(vec2(lx * 0.4, py * 4.2));
                float spec_band = exp(-pow((u_x + 0.26) * 3.8, 2.0));
                float dark_refl = exp(-pow((u_x - 0.34) * 2.6, 2.0));
                vec3 mcol = mix(chrome_dark, chrome_mid, 0.28 + 0.55 * v_y);
                mcol = mix(mcol, chrome_hi, spec_band * 0.94);
                mcol *= (1.0 - dark_refl * 0.56);
                mcol *= brush;
                // Crisp Fresnel metallic rim highlight
                mcol += chrome_hi * edge_fresnel * 0.28;
                // REAL COLORED LIGHT BOUNCE: neighboring ruby-glass bars reflect crimson onto the chrome edges!
                float bounce_mask = 0.20 + 0.80 * edge_fresnel;
                mcol += vec3(0.98, 0.10, 0.28) * crimson_spill * bounce_mask * 0.42;
                // Top machined chamfer bevel catchlight
                mcol += vec3(1.0) * smoothstep(0.88, 1.0, v_y) * 0.28;

                solid_rgb = mix(solid_rgb, mcol, body_a);
                solid_a = max(solid_a, body_a);
            } else {
                // ---- TRANSLUCENT REFRACTIVE RUBY-CRIMSON GLASS MATERIAL (Stitch 07!) ----
                // Deep dark-ruby smoked bevel edges with glowing backlit crimson glass center!
                float core_trans = (1.0 - edge_fresnel * 0.86) * (0.30 + 0.70 * v_y);
                vec3 gcol = mix(ruby_deep, ruby_mid, core_trans);
                // Crisp vertical/diagonal glass specular streak + subtle refraction ripple
                float diag_spec = exp(-pow((u_x * 1.4 - (v_y - 0.5) * 0.55 + (refract_ph - 0.5) * 0.18) * 5.2, 2.0));
                gcol = mix(gcol, ruby_core, smoothstep(0.32, 0.98, core_trans * energy) * 0.58);
                // Crisp Fresnel glass rim & razor specular highlight (keeps rich deep crimson color!)
                gcol += vec3(1.0, 0.72, 0.78) * (diag_spec * 0.34 + edge_fresnel * 0.24 + smoothstep(0.90, 1.0, v_y) * 0.42);
                // Semi-translucent ruby glass body
                float glass_a = body_a * mix(0.74, 0.96, edge_fresnel * 0.70 + 0.18);

                solid_rgb = mix(solid_rgb, gcol, glass_a);
                solid_a = max(solid_a, glass_a);
                glow_rgb += ruby_mid * body_a * (0.20 * core_trans * energy + diag_spec * 0.18);
            }
        }

        // 2. Floating Machined Peak Cap Tile sitting clearly above each hydraulic bar! (Exact Stitch 07!)
        float cap_h = 2.8;
        float cap_cy = base_y + cap_y + cap_h * 0.5;
        vec2 q_cap = vec2(lx, py - cap_cy);
        float d_cap = sd_round_box(q_cap, vec2(bar_hw, cap_h * 0.5), 0.95);
        float cap_a = smoothstep(0.6, -0.45, d_cap) * lit;
        if (cap_a > 0.002) {
            float cu = clamp(lx / max(bar_hw, 0.1), -1.0, 1.0);
            float cv = clamp((py - (cap_cy - cap_h * 0.5)) / cap_h, 0.0, 1.0);
            bool bright_ruby_cap = (!is_chrome) || (h_px > 15.0);
            vec3 ccol = bright_ruby_cap
                ? mix(ruby_mid, ruby_core, cv * 0.70 + (1.0 - abs(cu)) * 0.22)
                : mix(chrome_mid, chrome_hi, cv * 0.78 + (1.0 - abs(cu)) * 0.20);
            solid_rgb = mix(solid_rgb, ccol, cap_a);
            solid_a = max(solid_a, cap_a);
            if (bright_ruby_cap) {
                glow_rgb += ruby_mid * cap_a * 0.45 * energy;
            }
        }
        // Subtle glow halo directly around the floating peak cap
        glow_rgb += (is_chrome && h_px <= 14.0 ? vec3(0.7, 0.78, 0.92) : ruby_mid)
            * exp(-max(d_cap, 0.0) * 0.35) * lit * 0.28;
    }

    frag_color = compose_output(solid_rgb, solid_a, glow_rgb);
}
