// What the everyday scenes share. Each one is a picture computed for every pixel: nothing in it is a file.
// `p` runs from -0.5 to 0.5 from bottom to top, and as far to the sides as the strip is wide.
cbuffer C : register(b0) { // `Told` in gfx/decor.rs
    float2 Size;     // in pixels
    float T;         // seconds
    float Mode;      // 0: a strip that melts into the notch. 1: a picture with edges of its own, on a white one. 2: the whole notch.
                     // 3: the same with everything that lies on it, straight onto the screen
    float2 Mid;      // where the middle of the story is, in pixels
    float2 At;       // where the picture begins on what it is drawn on
    float4 Quiet[4]; // where words and signs are: left, top, right, bottom in pixels. There it never gets bright.
    float4 Ground;   // the colour of the notch itself, if the picture lies straight on it
    float Fade;      // how far the film has faded in
    float3 Rest;
};
Texture2D Over : register(t0);  // the words and signs, for mode 3
Texture2D Shape : register(t1); // and the notch's outline
static const float PI = 3.14159265, TAU = 6.28318531;
// What is the same for the whole picture (the camera, where everything is) is not worked out for every pixel, but once for
// each picture by the program, in the .rs file of the same name. A film names these numbers with #define.
cbuffer Kept : register(b1) { float4 K[256]; };
// Many small things are sorted into columns (`Stage::sort`): from which entry to which are those at x.
int2 those(int table, float x) { int c = (int)clamp((x + 4) * 4, 0, 31); float4 v = K[table + c / 2]; return (int2)(c & 1 ? v.zw : v.xy); }
static float W = 1 / Size.y; // the width of a pixel
static float2 Ends = float2(-Mid.x, Size.x - Mid.x) / Size.y; // from where to where it reaches: -1 to 1 on the small strip
static float Half = max(-Ends.x, Ends.y);
static float4 Back = 0; // what `back(p)` gave, if a scene defines BACK

// A film whose places have little in common says how many it has (PARTS) and is compiled once for each of them, PART being its
// number. The chip then knows only the one it shows: that is quicker, and the film comes sooner. K[0].y says which it is.
#ifdef PART
#define PLACE PART
#else
#define PLACE ((int)K[0].y)
#endif

// Chance that is the same on every graphics chip.
float h11(float p) { p = frac(p * .1031); p *= p + 33.33; p *= p + p; return frac(p); }
float h21(float2 p) { float3 q = frac(p.xyx * .1031); q += dot(q, q.yzx + 33.33); return frac((q.x + q.y) * q.z); }
float2 h22(float2 p) { float3 q = frac(p.xyx * float3(.1031, .1030, .0973)); q += dot(q, q.yzx + 33.33); return frac((q.xx + q.yz) * q.zy); }
float h31(float3 p) { p = frac(p * .1031); p += dot(p, p.zyx + 31.32); return frac((p.x + p.y) * p.z); }
float n1(float x) { float i = floor(x), f = x - i; f = f * f * (3 - 2 * f); return lerp(h11(i), h11(i + 1), f); }
float n2(float2 p) {
    float2 i = floor(p), f = p - i;
    f = f * f * (3 - 2 * f);
    return lerp(lerp(h21(i), h21(i + float2(1, 0)), f.x), lerp(h21(i + float2(0, 1)), h21(i + 1), f.x), f.y);
}
float n3(float3 p) {
    float3 i = floor(p), f = p - i;
    f = f * f * (3 - 2 * f);
    return lerp(lerp(lerp(h31(i), h31(i + float3(1, 0, 0)), f.x), lerp(h31(i + float3(0, 1, 0)), h31(i + float3(1, 1, 0)), f.x), f.y),
                lerp(lerp(h31(i + float3(0, 0, 1)), h31(i + float3(1, 0, 1)), f.x), lerp(h31(i + float3(0, 1, 1)), h31(i + 1), f.x), f.y), f.z);
}
float fbm(float2 p, int n) {
    float a = .5, s = 0;
    [loop] for (int i = 0; i < n; i++) { s += a * n2(p); p = float2(p.x * 1.6 - p.y * 1.2, p.x * 1.2 + p.y * 1.6) + 7.3; a *= .5; }
    return s;
}
float fbm3(float3 p, int n) {
    float a = .5, s = 0;
    [loop] for (int i = 0; i < n; i++) { s += a * n3(p); p = p * 2.02 + 5.1; a *= .5; }
    return s;
}

float sq(float x) { return x * x; }
float ss(float a, float b, float x) { return smoothstep(a, b, x); }
// 1 inside, 0 outside, with an edge `w` wide.
float cut(float d, float w) { return saturate(.5 - d / w); }
float2 turn(float2 p, float a) { float s = sin(a), c = cos(a); return float2(c * p.x - s * p.y, s * p.x + c * p.y); }
float smin(float a, float b, float k) { float h = saturate(.5 + .5 * (b - a) / k); return lerp(b, a, h) - k * h * (1 - h); }
float smax(float a, float b, float k) { return -smin(-a, -b, k); }
// Distance to a line from a to b, and how far along it.
float2 seg(float2 p, float2 a, float2 b) { float2 q = p - a, d = b - a; float h = saturate(dot(q, d) / max(dot(d, d), 1e-9)); return float2(length(q - d * h), h); }
float box(float2 p, float2 b) { float2 q = abs(p) - b; return length(max(q, 0)) + min(max(q.x, q.y), 0); }
float tri(float x) { return abs(frac(x) - .5) * 2; }
// Goes up at a, stays, and comes down at b.
float during(float t, float a, float b, float w) { return ss(a, a + w, t) * (1 - ss(b - w, b, t)); }

// The camera, worked out before (`Cam::held`): what it looks at comes to the middle. `beyond(d)` is the same point for
// things d times as far away: they move less.
static float2 Screen = 0, Cam = 0;
static float Near = 1;
#define HELD(v, p) { Screen = p; Cam = (v).xy; Near = (v).z; W = 1 / Size.y / Near; p = Cam + p / Near; }
float2 beyond(float d) { return Cam / d + Screen / lerp(1, Near, 1 / d); }

float3 hex(uint c) { float3 v = float3((c >> 16) & 255, (c >> 8) & 255, c & 255) / 255.; return v * v * (v * .305306 + .682171) + v * .012523; }
// Bright light rolls off as on film.
float3 film(float3 x) { x = max(x, 0); return saturate(x * (2.51 * x + .03) / (x * (2.43 * x + .59) + .14)); }
// `over` with what lies under it already in place: b is the nearer one.
float4 over(float4 a, float4 b) { return b + a * (1 - b.a); }
float4 lay(float4 a, float3 c, float k) { return float4(lerp(a.rgb, c, k), a.a + (1 - a.a) * k); }

// Stars: `p` in cells.
float stars(float2 p, float much, float size) {
    float2 i = floor(p), f = p - i, r = h22(i);
    float on = step(1 - much, h21(i + 31.7));
    float2 d = f - .2 - .6 * r;
    return on * exp(-dot(d, d) / (size * size)) * (.35 + .65 * h21(i + 9.1)) * (.75 + .25 * sin(T * (1 + 3 * r.x) + r.y * 40));
}
