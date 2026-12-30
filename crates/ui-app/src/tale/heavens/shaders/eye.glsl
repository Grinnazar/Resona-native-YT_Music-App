// Known to every shader. The picture is 1000 units high, y points down.
uniform vec4 g[16];
#define WIDE g[0].x
#define TIME g[0].y
#define PX g[0].z       // units per pixel of the screen
#define SEED g[0].w
#define RMS g[1].x
#define BASS g[1].y
#define MID g[1].z
#define HIGH g[1].w
#define LOUD g[2].x
#define PULSE g[2].y
#define FLASH g[2].z
#define EYE g[13]       // middle of the view, zoom, tilt
#define MIRROR g[14].xy // water line, waves
#define FRESH g[14].z

vec2 turn(vec2 p, float a) {
    float s = sin(a), c = cos(a);
    return vec2(c * p.x - s * p.y, s * p.x + c * p.y);
}
// From the world to the picture and back.
vec2 seen(vec2 p) { return turn(p - EYE.xy, EYE.w) * EYE.z + vec2(WIDE * 0.5, 500.0); }
vec2 unseen(vec2 p) { return turn((p - vec2(WIDE * 0.5, 500.0)) / EYE.z, -EYE.w) + EYE.xy; }
vec4 place(vec2 p) { return vec4(p.x / WIDE * 2.0 - 1.0, 1.0 - p.y / 500.0, 0.0, 1.0); }
