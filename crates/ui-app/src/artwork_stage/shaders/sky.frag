in vec2 v_uv;
out vec4 frag;

void main() {
    vec3 dir = view_ray(v_uv);
    float h = max(dir.y, 0.0);
    vec3 col = mix(U_HORIZON * 0.75, U_ZENITH, pow(sat(h * 2.6), 0.55));

    // Ember glow hugging the horizon around the crater.
    vec3 cd = normalize(vec3(U_CRATER.x, 0.0, U_CRATER.z));
    float az = max(dot(normalize(vec3(dir.x, 0.0, dir.z)), cd), 0.0);
    col += LAVA_LIGHT * pow(az, 9.0) * exp(-h * 6.5) * (0.03 + 0.10 * U_CRATER_GLOW + 0.45 * U_ERUPT);

    // Nebula veil drifting behind the storm: two hues so the night is never flat.
    vec2 np = dir.xy / (0.35 + dir.z);
    float n1 = texture(u_noise2, np * 0.55 + vec2(U_TIME * 0.0006, U_SEED)).r;
    float n2 = texture(u_noise2, np * 1.25 - vec2(U_SEED * 3.0, U_TIME * 0.0009)).r;
    float veil = smoothstep(0.46, 0.80, n1 * 0.65 + n2 * 0.35 + h * 0.10);
    col += mix(U_MOON_COL, U_BOLT_COL, n2) * veil * (0.035 + 0.05 * U_AUDIO.w) * sat(h * 4.0);

    // Stars: round, slightly coloured, twinkling with the cymbals.
    vec2 sg = np * 150.0;
    vec2 cell = floor(sg);
    vec2 r = hash22(cell + 7.0);
    if (r.x > 0.90) {
        vec2 q = fract(sg) - 0.5 - (r.yx - 0.5) * 0.6;
        float tw = 0.6 + 0.4 * sin(U_TIME * (1.5 + 4.0 * r.y) + r.x * 90.0);
        float mag = pow(hash11(r.y * 91.0 + r.x), 5.0);
        col += mix(vec3(0.6, 0.8, 1.0), vec3(1.0, 0.8, 0.6), r.y) * exp(-dot(q, q) * 90.0)
            * (0.15 + 2.6 * mag) * tw * sat(h * 5.0) * U_STARS * (1.0 - veil * 0.6);
    }

    // The moon crosses the sky with the track and is slowly eaten by an eclipse.
    float cosm = dot(dir, U_MOON_DIR);
    float ang = acos(clamp(cosm, -1.0, 1.0));
    float rad = U_MOON_SIZE;
    if (ang < rad * 1.02) {
        vec3 mx = normalize(cross(vec3(0.0, 1.0, 0.0), U_MOON_DIR));
        vec3 my = cross(U_MOON_DIR, mx);
        vec2 m = vec2(dot(dir, mx), dot(dir, my)) / sin(rad);
        float r2 = dot(m, m);
        float z = sqrt(max(1.0 - r2, 0.0));
        vec2 sp = m / (0.55 + 0.45 * z);
        float maria = texture(u_noise2, sp * 0.16 + 0.3).r;
        float pits = texture(u_noise2, sp * 0.34 + 0.1).g;
        float rays = texture(u_noise2, sp * 0.9).r;
        float alb = mix(0.34, 1.0, smoothstep(0.36, 0.62, maria)) * (0.72 + 0.4 * smoothstep(0.1, 0.45, pits)) * (0.85 + 0.3 * rays);
        // Terminator from the eclipse: umbra slides across the disc.
        float um = length(m - vec2(mix(2.3, 0.25, U_ECLIPSE), mix(0.9, 0.12, U_ECLIPSE)));
        float lit = smoothstep(0.92, 1.30, um);
        vec3 umbra = vec3(0.55, 0.10, 0.035) * (0.55 + 0.45 * maria);
        vec3 disc = mix(umbra, normalize(U_MOON_COL + 1e-3) * 1.75, lit) * alb * (0.45 + 0.55 * z);
        col = mix(col, disc, smoothstep(1.0, 0.975, sqrt(r2)));
    }
    float halo = exp(-max(ang - rad, 0.0) * 9.0) * 0.10 + exp(-max(ang - rad, 0.0) * 34.0) * 0.20;
    col += U_MOON_COL * halo * (1.0 - 0.55 * U_ECLIPSE);
    frag = vec4(col, 1.0);
}
