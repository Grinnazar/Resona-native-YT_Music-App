// Shared by every stage shader. Positions are canvas pixels (2560 x 1600, y down).
uniform sampler2D u_noise;   // R clouds, G billows, B grain, A filaments (all tile)
uniform vec4 u_time;         // seconds, main vein flow, small vein flow, beat
uniform vec4 u_music;        // energy, loud, kick, snare
uniform vec4 u_erupt;        // envelope, seconds since start, flash, lightning
uniform vec4 u_light;        // bass, hit, moon redness, appear

uniform vec4 u_veins;        // lava front (px from the crater), small volcano glow, volume 0..1, eruption coming 0..1
uniform vec4 u_far;          // small volcano: lava front (px from its crater), eruption, unused x2

const vec2 CRATER = vec2(2076.0, 368.0);
const vec2 FAR_CRATER = vec2(615.0, 855.0);

vec3 lava_ramp(float h) {
    h = clamp(h, 0.0, 1.2);
    vec3 c = mix(vec3(0.10, 0.015, 0.02), vec3(0.50, 0.06, 0.025), smoothstep(0.0, 0.28, h));
    c = mix(c, vec3(0.88, 0.25, 0.045), smoothstep(0.22, 0.52, h));
    c = mix(c, vec3(1.00, 0.55, 0.10), smoothstep(0.48, 0.74, h));
    c = mix(c, vec3(1.00, 0.86, 0.40), smoothstep(0.70, 0.95, h));
    return mix(c, vec3(1.00, 0.98, 0.82), smoothstep(0.95, 1.2, h));
}

// Light thrown over the whole scene by the eruption, strongest around the crater.
float eruption_light(vec2 p) {
    float flicker = 0.86 + 0.14 * sin(u_time.x * 23.0) * sin(u_time.x * 9.7);
    float far = u_far.y * (1.8 - flicker) * 0.75 * exp(-length((p - FAR_CRATER) * vec2(0.8, 1.0)) / 210.0);
    return u_erupt.x * flicker * (0.25 + 0.95 * exp(-length((p - CRATER) * vec2(1.0, 0.85)) / 620.0)) + far;
}
