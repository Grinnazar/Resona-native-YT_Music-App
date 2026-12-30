// Evening over a canal that runs to the horizon; everything meets in one point.
//   u[1] that point, way travelled, seed. u[2] sky above, u[3] sky below, u[4] shade of the clouds and how strong
//   u[5] field in the light, u[6] in the shade, u[7] dark land, u[8] water, u[9] ink, u[10] light
//   u[11] edges aside: fields, canal from, canal to, path. u[12] stars, beat ring, strength
uniform vec4 u[32];

void main() {
    vec2 p = unseen(v_p), d = p - u[1].xy;
    float seed = u[1].w;
    vec3 col;
    if (d.y < 0.0) {
        float up = -d.y / max(u[1].y, 1.0);
        col = mix(u[3].rgb, u[2].rgb, smoothstep(0.0, 1.05, up));
        // Clouds throw long shadows towards us.
        float a = atan(d.x, -d.y);
        float n = cloud(vec2(a * 96.0 + seed * 200.0 + u[1].z * 0.8, 3.0)) * 0.7 + 0.3 * cloud(vec2(a * 260.0, 9.0 + u[1].z));
        float ray = smoothstep(0.47, 0.54, n);
        float r = length(d);
        col = mix(col, u[4].rgb, ray * u[4].w * smoothstep(20.0, 240.0, r) * (1.0 - 0.55 * smoothstep(500.0, 1200.0, r)));
        // Laid on thickly with a broad knife.
        vec2 q = turn(p, 0.35 + 0.5 * cloud(p * 0.05));
        float thick = cloud(q * vec2(0.35, 1.7)) - cloud(q * vec2(0.35, 1.7) + vec2(0.0, 1.6));
        col *= 1.0 + 0.30 * thick;
        col += u[10].rgb * (0.30 * exp(-r / 130.0) + 0.10 * PULSE * exp(-r / 260.0));
        col += starfield(p, 1.0) * u[12].x * smoothstep(0.12, 0.75, up) * (1.0 - 0.6 * ray);
        float ring = (r - u[12].y) / 26.0;
        col += u[10].rgb * u[12].z * 0.35 * exp(-ring * ring);
        print(col, 1.0);
        return;
    }
    float R = max(d.y, 0.5), X = d.x / R, Z = 1000.0 / R + u[1].z;
    float dz = 1000.0 / (R * R) * PX / EYE.z, dx = PX / (R * EYE.z);
    float mist = exp(-R / 34.0);
    if (X < u[11].x) {
        // Dark land without end.
        float n = cloud(vec2(X * 60.0, Z * 34.0)) * 0.6 + cloud(vec2(X * 150.0, Z * 90.0)) * 0.4;
        col = u[7].rgb * (0.55 + 0.9 * smoothstep(0.35, 0.75, mix(n, 0.5, smoothstep(0.1, 0.8, dz))));
        float row = lines(Z * 1.6 + 0.8 * n, 0.22, dz * 1.6);
        col = mix(col, u[9].rgb, row * 0.45);
        col = mix(col, u[9].rgb, sat(1.0 - (u[11].x - X) / (dx * 2.0 + 0.03)));
    } else if (X < u[11].y) {
        // Fields, each ploughed another way.
        float n = floor(Z * 0.62 + 0.10 * sin(X * 3.0));
        float f = fract(Z * 0.62 + 0.10 * sin(X * 3.0));
        vec2 h = hash2(vec2(n, seed * 50.0));
        float cut = mix(u[11].x, u[11].y, 0.35 + 0.4 * h.x);
        float half_ = step(cut, X) * step(0.35, h.y);
        float look = hash(vec2(n, half_ + 4.0));
        col = mix(u[6].rgb, u[5].rgb, 0.35 + 0.65 * look);
        float rows = look < 0.5 ? X * 34.0 : Z * 9.0 + X * 4.0, dg = look < 0.5 ? dx * 34.0 : dz * 9.0;
        col = mix(col, u[6].rgb, lines(rows, 0.30, dg) * 0.55);
        col *= 0.90 + 0.35 * (cloud(vec2(X * 50.0, Z * 30.0)) - 0.4);
        // Waves of wind and of the bass run over them.
        col *= 1.0 + (0.16 + 0.4 * BASS) * smoothstep(0.55, 0.8, cloud(vec2(X * 14.0 - TIME * 3.0, Z * 10.0 - TIME * 9.0)));
        float hedge = max(sat(1.0 - min(f, 1.0 - f) / (dz * 0.62 + 0.035)), sat(1.0 - abs(X - cut) / (dx + 0.012)) * step(0.35, h.y));
        hedge = max(hedge, sat(1.0 - (X - u[11].x) / (dx + 0.03)));
        col = mix(col, u[7].rgb * 0.5, hedge * (0.7 + 0.3 * cloud(vec2(Z * 90.0, X * 90.0))));
    } else if (X < u[11].z) {
        // The canal: it keeps the light of the sky, first of all far away.
        float t = (X - u[11].y) / (u[11].z - u[11].y);
        float w = cloud(vec2(X * 40.0, Z * 46.0 + TIME * 5.0)), l = lines(Z * 11.0 + 3.0 * w + X * 4.0, 0.26 + 0.2 * w, dz * 11.0);
        col = mix(u[8].rgb, u[3].rgb, exp(-R / 120.0) * 0.95 + 0.10);
        col = mix(col, u[9].rgb, l * 0.45);
        float glit = smoothstep(0.66, 0.80, w) * smoothstep(0.9, 0.3, abs(t - 0.45) * 2.0);
        col += u[10].rgb * glit * (0.10 + 0.7 * bandat(1.0 - sat(R / 420.0)));
        col += starfield(vec2(p.x, p.y * 1.5), 0.8) * u[12].x * 0.7;
        float bank = min(t, 1.0 - t) * (u[11].z - u[11].y);
        col = mix(col, u[9].rgb, sat(1.0 - bank / (dx * 1.5 + 0.016)));
    } else {
        // Path and the ground under the trees.
        float n = cloud(vec2(X * 60.0, Z * 40.0));
        vec3 path = mix(u[5].rgb, u[3].rgb, 0.45) * (0.75 + 0.5 * n);
        col = mix(path, u[7].rgb * (0.4 + 0.5 * n), smoothstep(u[11].w - 0.04, u[11].w + 0.05, X + 0.05 * (n - 0.5)));
    }
    col = mix(col, u[3].rgb, mist * 0.8);
    float lit = (R - u[12].y * 0.8) / 30.0;
    col += u[10].rgb * u[12].z * 0.22 * exp(-lit * lit);
    print(col, 1.0);
}
