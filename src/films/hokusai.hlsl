// A walk through Hokusai's views of Mount Fuji, printed around 1831, set in motion, two and a half minutes long: the great
// wave, the red Fuji on a clear morning, the thunderstorm below its summit, a gust of wind that takes hats and papers, a
// bridge in the evening with lanterns, and the first snow.
#define SPP 4
#define SOFT float2(.40, .13)
#include "common.hlsli"

// K[0]: which sheet, which one follows, how far the brush has come (or -9); then 120 numbers for each of the two.
#define Sheet ((int)K[0].x)
#define Next ((int)K[0].y)
#define Brush K[0].z
static int Side = 0;
#define Q(i) K[4 + Side * 120 + (i)]
#define View Q(0)          // the camera, and in w how long the sheet has been seen
static float U;
// The inks of the print.
static const float3 NIGHT = float3(.010, .028, .085), INDIGO = float3(.022, .078, .215), SEA = float3(.085, .225, .375), PALE = float3(.33, .47, .53), FOAM = float3(.76, .71, .59), PAPER = float3(.205, .150, .086);

struct Swell { float cx, high, lean, curl; };
// The water's height under a swell, without its curl: long behind, steep in front.
float bell(float x, Swell s) { x -= s.cx; return s.high * (x < 0 ? exp(-sq(x / .50)) : exp(-sq(x / (.235 + .10 * (1 - s.curl))))); }
static const float SEA0 = -.300;
Swell wave(int i) { Swell s; s.cx = Q(1 + i).x; s.high = Q(1 + i).y; s.lean = Q(1 + i).z; s.curl = Q(1 + i).w; return s; }

// One swell: the distance to its edge (negative inside), and where we are on it. Foam is what it throws.
void swell(inout float3 c, float2 p, int who, float seed) {
    Swell s = wave(who);
    float2 o = float2(s.cx, SEA0);
    float y = p.y - SEA0, lift = saturate(y / max(s.high, .05));
    // It leans the more, the higher.
    float x = p.x - s.lean * lift * lift;
    float body = (p.y - SEA0 - bell(x, s) - .014 * sin(x * 7 - T * 1.1)) * .62;
    // The hollow under its crest, and the lip that curls over it, thinning out to a hook.
    float R = .225 * s.curl * saturate(s.high / .55) + .001;
    float2 C = o + float2(s.lean + .150 + .035 * s.curl, s.high - R * 1.18);
    float2 d = p - C;
    float r = length(d), a = atan2(d.y, d.x), b = a / PI;           // .5 is straight up
    float hollow = R - r;
    body = smax(body, hollow, .030);
    float tip = lerp(.30, .02, s.curl), thick = .120 * s.curl * ss(tip, .66, b) + .006;
    float lip = max(hollow, max(r - R - thick * (1 + .10 * sin(a * 23 + seed)), (tip - b) * .5));
    if (b < .0 || b > .80 || s.curl < .03) lip = 9;
    body = smin(body, lip, .020);
    float in_ = cut(body, W * 1.15);

    // Stripes run up the face, round the hollow, and along the back.
    float around_ = r - R, flow = lerp(x * 1.1 + y * .55, around_ * 1.25 - .06 * atan2(d.y, -d.x), s.curl * ss(.36, .05, around_));
    float st = frac(flow * 9.0 + .30 * sin(y * 7 + seed) + .22 * n2(float2(x * 3, y * 5)));
    float3 w = lerp(INDIGO, SEA, ss(.55, .42, st) * ss(.0, .10, st));
    w = lerp(w, PALE, ss(.13, .04, abs(st - .27)) * .62 * ss(-.02, .14, y));
    w = lerp(w, NIGHT, ss(.10, .0, abs(st - .74)) * .75);
    w = lerp(w, NIGHT, .55 * ss(.14, -.02, y));
    w *= .92 + .14 * n2(float2(p.x * 9, p.y * 120));          // the grain of the block

    // Foam on the crest: a pale rim with a scalloped border.
    float crest = ss(.34, .62, lift) * s.curl + .35 * ss(.55, .9, lift) * (1 - s.curl) * ss(.10, .30, s.high);
    float sc = abs(sin(a * 9 + seed)) * .5 + abs(sin(x * 41 + y * 23)) * .5;
    float rim = (.022 + .030 * sc) * crest + .030 * s.curl * step(lip, .004);
    float fo = cut(-body - rim, W * 1.3) * in_ * step(.01, crest);
    w = lerp(w, NIGHT, ss(.011, .004, abs(-body - rim)) * in_ * step(.05, crest) * .8);
    w = lerp(w, FOAM, fo);
    c = lerp(c, w, in_);

    // Claws: fingers of foam that reach from the lip into the hollow, smaller ones between them.
    float span = ss(tip, tip + .10, b) * ss(.86, .62, b) * s.curl;
    if (span > .02 && r < R + .01) {
        float reach = 0, dark = 0;
        [loop] for (int l = 0; l < 2; l++) {
            // Each bends forward as it grows, like a hooked finger.
            float n = l ? 23 : 11, u = (b + (R - r) / R * .17) * n + l * .4 + seed, id = floor(u), f = frac(u) - .5;
            float len = R * (l ? .26 : .52) * (.50 + .80 * h11(id + l * 7 + seed)) * span * (1 + .14 * sin(T * 1.3 + id * 2));
            float k = max(R - r, 0) / max(len, .002);
            float fw = .44 * sqrt(saturate(1 - k));
            reach = max(reach, ss(fw + .12, fw - .08, abs(f)) * step(k, 1));
            dark = max(dark, ss(fw + .34, fw + .05, abs(f)) * ss(1.25, 1.0, k));
        }
        c = lerp(c, NIGHT, dark * .8 * (1 - reach) * ss(R + .004, R - .004, r));
        c = lerp(c, FOAM, reach * ss(R + .006, R - .002, r));
    }
    // An outline, as the knife left it.
    c = lerp(c, NIGHT, ss(W * 1.5, W * .3, abs(body + .001)) * (1 - crest * .35) * .85 * ss(-.03, .03, y));
    // Spray: dots flung from the crest, falling in an arc.
    [branch] if (s.high > .25 && length(p - C) < .62) {
        [loop] for (int i = 0; i < 26; i++) { float4 S = Q(6 + who * 26 + i); c = lerp(c, FOAM, cut(length(p - S.xy) - S.z, W) * S.w); }
    }
}

// A long, slender boat with its rowers bent low.
void boat(inout float3 c, float2 p, int n, float z) {
    float4 B = Q(4 + n); float2 q = p - B.xy; q = float2(B.z * q.x + B.w * q.y, -B.w * q.x + B.z * q.y) / z;
    [branch] if (abs(q.x) > .36 || abs(q.y) > .12) return;
    float keel = .55 * q.x * q.x, d = max(q.y - keel - .018 - .020 * ss(.20, .33, abs(q.x)), keel * 1.25 - q.y - .018);
    d = max(d, abs(q.x) - .315);
    float px = W / z * 1.1;
    [loop] for (int i = 0; i < 6; i++) {
        float2 m = q - float2(-.17 + .062 * i, .030 + .004 * sin(T * 2.2 + i));
        c = lerp(c, NIGHT * .9, cut(length(m * float2(1, 1.1)) - .0235, px));
        c = lerp(c, float3(.55, .36, .22), cut(length(m - float2(.012, .018)) - .0115, px));
        float2 r = q - float2(-.17 + .062 * i, .010);
        float row = .5 * sin(T * 2.2);
        c = lerp(c, float3(.42, .30, .15), cut(seg(r, 0, float2(-.045 + .03 * row, -.050)).x - .0030, px) * .9);
    }
    c = lerp(c, lerp(float3(.50, .345, .165), float3(.70, .52, .27), step(.0, q.y - keel)), cut(d, px));
    c = lerp(c, NIGHT, ss(px * 1.3, 0, abs(d)) * .7);
}

float3 greatWave(float2 p) {
    U = View.w;
    HELD(View, p)
    // Paper: lighter at the horizon, darkened by hand above, with its fibres.
    float3 c = PAPER * lerp(1.05, .42, ss(-.10, .50, p.y));
    c = lerp(c, float3(.085, .080, .088), .62 * ss(.10, -.24, p.y) * ss(1.0, .1, abs(p.x - .30)));
    float cl = ss(.50, .66, fbm(float2(p.x * 1.3 - T * .006, p.y * 3.4 + 2), 3));
    c = lerp(c, PAPER * 1.25 * lerp(1, .55, ss(.0, .5, p.y)), cl * .50);
    c *= .93 + .12 * n2(float2(p.x * 70, p.y * 190));
    // Fuji, small and still.
    float2 f = p - float2(.33, SEA0 + .010);
    float side = abs(f.x), top = .258 - side * .78 + .30 * side * side - .008 * step(side, .026);
    float snow = .258 - .088 - .020 * tri(f.x * 23 + .2) - .012 * sin(f.x * 61);
    c = lerp(c, lerp(float3(.060, .105, .180), FOAM * .88, ss(-.006, .006, f.y - snow)), cut(f.y - top, W * 1.2));

    // The open sea behind, in flat bands.
    float y1 = SEA0 + .034 + .010 * sin(p.x * 9 + T * .5);
    c = lerp(c, lerp(SEA * .62, INDIGO, step(.5, frac((p.y + .006 * sin(p.x * 14 + T)) * 46))), cut(p.y - y1, W));

    // Boats ride low in the trough; the great ones roll over them, and they come up again behind.
    boat(c, p, 0, .62); boat(c, p, 1, .80);
    swell(c, p, 1, 4.1); swell(c, p, 0, 1.7);

    // The near water, with foam drawn in lines.
    float y2 = -.392 + .022 * sin(p.x * 5.5 - T * .8) + .012 * sin(p.x * 12 + T * 1.2);
    float in_ = cut(p.y - y2, W * 1.1), dd = y2 - p.y;
    float3 w = lerp(INDIGO, NIGHT, ss(.0, .10, dd));
    float ln = frac(dd * 26 + .35 * sin(p.x * 9 - T * .8) + .2);
    w = lerp(w, SEA, ss(.22, .10, abs(ln - .5)) * .9);
    float lace = ss(.50, .62, n2(float2(p.x * 12 - T * .25, dd * 34)) + .25 * ss(.03, .0, dd));
    w = lerp(w, FOAM * .92, lace * ss(.085, .0, dd));
    c = lerp(c, w, in_);
    c = lerp(c, NIGHT, ss(W * 1.4, W * .2, abs(p.y - y2)) * .7);
    return c;
}

float grain(float2 p) { return .93 + .12 * n2(float2(p.x * 70, p.y * 190)); }
// The mountain: its slope, slightly hollow, with a flat top.
float fuji(float2 p, float2 o, float high, float wide) { float x = abs(p.x - o.x) / wide; return p.y - o.y - high * (1 - x * (1.42 - .42 * x)) * step(x, 1.69) + .020 * high * step(x, .055) * sin(p.x * 90); }

// Fine wind, clear morning.
float3 redFuji(float2 p, float u) {
    HELD(View, p) float2 B = beyond(2.2);
    float dawn = ss(1, 12, u);
    float3 c = lerp(float3(.300, .255, .175), float3(.030, .085, .190), ss(-.15, .45, B.y)) * lerp(.55, 1, dawn);
    // Rows of small clouds, like fish scales, drifting.
    float y = B.y * 15 + .6 * sin(B.x * 2 + 1), row = floor(y); float x = B.x * (2.6 + .7 * h11(row)) - u * (.030 + .020 * h11(row + 3)) + h11(row) * 9; float cl = ss(.44, .62, n2(float2(x * 2.1, row * 3.7)) + .22 * n2(float2(x * 9, row)));
    float ed = ss(.50, .28, abs(frac(y) - .5) + .10 * sin(x * 11)); c = lerp(c, float3(.66, .60, .46) * lerp(.5, 1, dawn), cl * ed * ss(-.22, .0, B.y) * .85);
    float2 o = float2(.24, -.42); float d = fuji(p, o, .80, .98), h = (p.y - o.y) / .80;
    float side = (p.x - o.x) / (1.02 - h);
    float3 red = lerp(lerp(float3(.26, .060, .030), float3(.50, .135, .050), ss(.1, .75, h)), float3(.13, .070, .060), ss(.80, 1.0, h)) * lerp(.45, 1, dawn) * (1 + .22 * ss(.1, -.6, side)); red = lerp(red, float3(.10, .050, .085), .45 * (1 - dawn));
    // Snow in the gullies near the top, woods at the foot.
    float gully = ss(.16, .05, abs(frac((p.x - o.x) * 13 / (1.18 - h) + .35 * sin(h * 21)) - .5) * (1.9 - 1.2 * h)) * ss(.60, .86, h + .10 * n1(p.x * 21)); red = lerp(red, float3(.72, .68, .58) * lerp(.6, 1, dawn), gully);
    float line_ = .19 + .09 * sin(p.x * 4 + 2) + .05 * n1(p.x * 15); float gr = ss(.03, -.03, h - line_), sp = step(.35, h21(floor(float2(p.x * 52, p.y * 64)))) ; red = lerp(red, lerp(float3(.022, .075, .045), float3(.050, .135, .060), sp) * lerp(.5, 1, dawn), gr);
    c = lerp(c, red, cut(d, W)); c = lerp(c, NIGHT, ss(W * 1.3, W * .2, abs(d)) * .6);
    // Cranes pass over in the early light.
    [loop] for (int n = 0; n < 6; n++) { float2 q = p - Q(1 + n).xy; [branch] if (abs(q.x) > .09 || abs(q.y) > .08) continue; float fl = Q(1 + n).z; float w = min(seg(q, 0, float2(-.030, .050 * fl)).x, seg(q, 0, float2(.012, .052 * fl)).x) - .0065, b = min(seg(q, float2(-.045, .004), float2(.050, .010)).x - .0055, seg(q, float2(.045, .010), float2(.066, .012)).x - .003); c = lerp(c, FOAM, cut(min(w, b), W)); c = lerp(c, NIGHT, cut(length(q - float2(-.030, .050 * fl)) - .0085, W) + cut(length(q - float2(.060, .012)) - .0042, W)); }
    return c * grain(p);
}
// Rainstorm beneath the summit.
void wanderer(inout float3 c, float2 p, float2 o, float face, float step_, float3 coat, bool hat, float blown);
float3 storm(float2 p, float u) {
    HELD(View, p) float2 B = beyond(2.2), S0 = Screen;
    float fl = Q(1).x;
    float3 c = lerp(float3(.285, .235, .150), float3(.028, .065, .140), ss(.02, .42, B.y));
    float cl = fbm(float2(B.x * 1.7 - u * .045, B.y * 4.6), 4); float puff = ss(.50, .56, cl) * ss(.34, .10, B.y) * ss(-.25, .0, B.y); c = lerp(c, float3(.58, .53, .41), puff); c = lerp(c, NIGHT, ss(.020, .006, abs(cl - .50)) * ss(.34, .10, B.y) * .35);
    float2 o = float2(-.10, -.44); float d = fuji(p, o, .84, .96), h = (p.y - o.y) / .84;
    float3 m = lerp(float3(.018, .016, .022), float3(.34, .105, .045), ss(.30, .82, h)); float gully = ss(.16, .05, abs(frac((p.x - o.x) * 13 / (1.18 - h) + .35 * sin(h * 21)) - .5) * (1.9 - 1.2 * h)) * ss(.66, .90, h + .10 * n1(p.x * 21)); m = lerp(m, float3(.72, .68, .58), gully);
    // Lightning, cut like a crack into the dark foot of the mountain.
    float dd = 9;
    [branch] if (fl > .01 && d < 0) { [loop] for (int n = 0; n < 14; n++) { float4 B = Q(2 + n); dd = min(dd, seg(p, B.xy, B.zw).x - Q(16 + n).x); } }
    m += fl * float3(.10, .05, .02); m = lerp(m, float3(1.5, .62, .16), cut(dd, W) * saturate(fl * 2.2)); m += fl * float3(.60, .20, .05) * exp(-max(dd, 0) * 28) * .6;
    c = lerp(c, m, cut(d, W)); c = lerp(c, NIGHT, ss(W * 1.3, W * .2, abs(d)) * .6);
    // A village at its foot: thatch, one lit window each, pines that bend, and somebody running home.
    float fo_ = -.400 + .018 * sin(p.x * 5); c = lerp(c, lerp(float3(.035, .060, .048), float3(.060, .095, .060), step(.5, n2(float2(p.x * 11, p.y * 60)))) * (1 + fl), cut(p.y - fo_, W) * ss(-.15, .10, p.x));
    [branch] if (p.y < -.24 && p.x > .0 && p.x < .92) [loop] for (int h1 = 0; h1 < 5; h1++) { float2 q = (p - float2(.16 + .145 * h1, -.402 + .022 * sin(h1 * 2.3))) / (1.02 - .10 * (h1 % 3u)); float wl = box(q - float2(0, .020), float2(.044, .022)), rf = max(q.y - .096 + abs(q.x) * .95, .036 - q.y - abs(q.x) * .12); c = lerp(c, float3(.120, .085, .055) * (1 + fl * 1.5), cut(wl, W)); c = lerp(c, float3(1.25, .62, .18), cut(box(q - float2(.010, .020), float2(.014, .0095)), W)); c = lerp(c, .02, cut(min(abs(q.x - .010), abs(q.y - .020)) - .0014, W) * cut(box(q - float2(.010, .020), float2(.014, .0095)), W)); c = lerp(c, float3(.235, .175, .095) * (.8 + .4 * step(.5, frac(q.x * 60 + q.y * 20))) * (1 + fl * 1.5), cut(rf, W)); c = lerp(c, NIGHT, ss(W * 1.2, W * .2, abs(rf)) * .7); }
    [branch] if (p.y < -.20 && p.x > .0 && p.x < .95) [loop] for (int n1_ = 0; n1_ < 4; n1_++) { float2 b0 = float2(.09 + .225 * n1_ + .02 * sin(n1_ * 5), -.405); float y = (p.y - b0.y) / .165, bend = (.030 + .012 * sin(u * 5 + n1_)) * y * y; if (y < 0 || y > 1.1) continue; float2 q = float2(p.x - b0.x - bend, p.y - b0.y); c = lerp(c, float3(.06, .035, .025), cut(abs(q.x) - .0042 * (1.2 - y), W) * step(y, 1)); [loop] for (int l1 = 0; l1 < 3; l1++) { float2 g2 = q - float2((l1 % 2u ? 1 : -1) * .011, .075 + .034 * l1); c = lerp(c, lerp(float3(.018, .060, .045), float3(.045, .125, .080), step(.0, g2.y)) * (1 + fl), cut(length(g2 * float2(1, 2.3)) - (.036 - .006 * l1), W)); } }
    wanderer(c, p, float2(Q(1).y, -.420), 1, u * 9, float3(.34, .27, .13), true, 1);
    c += fl * .05;
    float2 r = turn(S0, .22) * float2(34, 1.9); r.y += u * 5 + h11(floor(r.x)) * 9; c = lerp(c, float3(.13, .16, .22), step(.50, h21(floor(r))) * ss(.22, .05, abs(frac(r.x) - .5)) * step(abs(frac(r.y) - .5), .36) * ss(-.02, -.20, p.y) * .60);
    return c * grain(p);
}
// A traveller bent against the wind: straw hat, coat, two legs.
void wanderer(inout float3 c, float2 p, float2 o, float face, float step_, float3 coat, bool hat, float blown) {
    float2 q = (p - o); q.x *= face; [branch] if (abs(q.x) > .14 || q.y > .22 || q.y < -.02) return;
    float2 hip = float2(0, .066), neck = float2(.030, .122), s = float2(sin(step_), cos(step_));
    float lg = min(seg(q, hip, float2(.030 * s.x, .0 + .008 * max(s.y, 0))).x, seg(q, hip, float2(-.030 * s.x, .008 * max(-s.y, 0))).x) - .0080;
    float bd = max(seg(q, hip, neck).x - lerp(.030, .020, saturate((q.y - .066) / .056)), -9), fl = max(abs(q.y - .078 - .012 * sin(q.x * 50 + T * 11)) - .016, max(-q.x - .085 * blown, q.x)); bd = min(bd, fl);
    c = lerp(c, float3(.50, .36, .22), cut(lg, W)); c = lerp(c, coat, cut(bd, W)); c = lerp(c, NIGHT, ss(W * 1.2, W * .2, abs(bd)) * .5); c = lerp(c, float3(.58, .42, .28), cut(length(q - float2(.040, .136)) - .0135, W));
    if (hat) { float2 h = turn(q - float2(.043, .148), .35); c = lerp(c, float3(.60, .46, .22), cut(max(h.y - .016 * (1 - abs(h.x) / .034), -h.y - .003), W)); } else c = lerp(c, NIGHT, cut(length(q - float2(.036, .141)) - .0115, W));
}
// A gust of wind on the plain.
float3 gust(float2 p, float u) {
    HELD(View, p) float2 B = beyond(1.7);
    float g = .25 + .75 * ss(4.5, 6, u); float3 c = lerp(float3(.330, .275, .180), float3(.110, .130, .140), ss(.0, .5, p.y));
    float2 o = float2(.50, -.13); float d = fuji(B, o, .40, .52); c = lerp(c, NIGHT, ss(W * 1.4, W * .2, abs(d)) * .55 * step(o.y, B.y));        // only an outline, as he drew it
    // Marsh and a winding path.
    float top = -.13 + .020 * sin(p.x * 4 + 1); c = lerp(c, lerp(float3(.150, .185, .085), float3(.075, .120, .085), ss(-.14, -.45, p.y)) * (.9 + .25 * step(.5, n2(float2(p.x * 9, p.y * 46)))), cut(p.y - top, W));
    float dp = (-.13 - p.y) / .37, cx = .30 * sin(dp * 4.6 + .6) * (1 - .3 * dp) + .10, wd = lerp(.018, .145, dp); c = lerp(c, float3(.44, .36, .22), cut(abs(p.x - cx) - wd, W) * step(0, dp)); c = lerp(c, NIGHT, ss(.005, .001, abs(abs(p.x - cx) - wd)) * step(0, dp) * .5);
    // Two tall thin trees bow; their leaves go with the wind.
    [branch] if (p.x < .1 && p.x > -.85) [loop] for (int n = 0; n < 2; n++) { float2 b = float2(n ? -.52 : -.66, -.34 + .03 * n); float y = (p.y - b.y) / (n ? .74 : .82), sw = (.075 + .05 * sin(u * 2.3 + n) + .025 * sin(u * 6.1 + n * 2)) * g; float x = b.x + sw * y * y * 2.0 + .025 * sin(y * 5 + n); if (y > 0 && y < 1) c = lerp(c, float3(.085, .050, .030), cut(abs(p.x - x) - .0105 * (1.2 - y), W));
        [loop] for (int l = 0; l < 9; l++) { float ly = .45 + .062 * l; float2 a = float2(b.x + sw * ly * ly * 2.0 + .025 * sin(ly * 5 + n), b.y + ly * (n ? .74 : .82)), e = p - a - float2(.030 + .020 * (l % 3u) + .012 * sin(u * 9 + l), .012 * sin(l * 4 + u * 7)); c = lerp(c, float3(.050, .135, .075), cut(length(e * float2(.55, 1)) - .0155, W)); } }
    // People on the path; the front one's papers fly out of her robe, a hat is off.
    wanderer(c, p, float2(-.20, -.395), -1, u * 3.0, INDIGO * 1.6, false, g); wanderer(c, p, float2(.02, -.335), -1, u * 3.0 + 1, float3(.34, .30, .21), true, g); wanderer(c, p, float2(.235 , -.290), 1, u * 2.6 + 2, float3(.085, .20, .24), u < 5.4, g); wanderer(c, p, float2(.345, -.235), 1, u * 2.8, float3(.24, .11, .075), true, g * .7);
    [loop] for (int m = 0; m < 24; m++) { float4 S = Q(20 + m); float2 e = p - S.xy; [branch] if (dot(e, e) > .0012) continue; e = turn(e, S.z); e.y /= .35 + .65 * S.w; c = lerp(c, FOAM * (.75 + .25 * S.w), cut(box(e, float2(.0165, .0115)), W)); c = lerp(c, NIGHT, ss(W, 0, abs(box(e, float2(.0165, .0115)))) * .45); }
    { float2 h = p - Q(1).xy; [branch] if (Q(1).w > 0 && dot(h, h) < .002) { h = turn(h, Q(1).z); c = lerp(c, float3(.60, .46, .22), cut(max(h.y - .018 * (1 - abs(h.x) / .036), -h.y - .004), W)); } }
    [loop] for (int l2 = 0; l2 < 14; l2++) { float2 e = p - Q(2 + l2).xy; [branch] if (dot(e, e) > .0004) continue; e = turn(e, Q(2 + l2).z); c = lerp(c, float3(.050, .135, .075), g * cut(max(abs(e.y) - .006 * (1 - sq(e.x / .013)), abs(e.x) - .013), W)); }
    return c * grain(p);
}
// The bridge in the evening: people with lanterns, a boat below, stars coming out.
float3 bridge(float2 p, float u) {
    HELD(View, p) float2 B = beyond(2.5);
    float n0 = ss(2, 14, u); float3 c = lerp(lerp(float3(.44, .20, .095), float3(.075, .085, .150), ss(-.10, .34, B.y)), lerp(float3(.070, .090, .155), float3(.012, .022, .065), ss(-.10, .40, B.y)), n0);
    c += n0 * stars(B * 12, .22, .07) * ss(.0, .2, B.y); float2 mo = B - float2(.60, .12 + .010 * u); c = lerp(c, FOAM * 1.05, cut(length(mo) - .060, W * Near)); c += FOAM * .10 * n0 * exp(-length(mo) * 6);
    float2 o = float2(.10, -.16); float d = fuji(B, o, .27, .40); c = lerp(c, lerp(float3(.075, .085, .145), FOAM * .55, ss(-.006, .006, B.y - o.y - .185 - .018 * tri(B.x * 21))) * lerp(1, .62, n0), cut(d, W) * step(o.y, B.y));
    // River, printed in waves.
    float w = -.155; float3 rv = lerp(lerp(SEA * .55, INDIGO * .6, n0), NIGHT, ss(w, -.5, p.y)); float ln = frac((w - p.y) * 34 + .25 * sin(p.x * 21 - u * 1.4)); rv = lerp(rv, rv * 1.9 + .010, ss(.20, .08, abs(ln - .5))); rv += FOAM * .35 * n0 * exp(-sq((p.x - .60) * 9)) * step(.5, n2(float2(p.x * 12, p.y * 70 - u))); c = lerp(c, rv, cut(p.y - w, W));
    // The arch.
    float ar = .175 - .235 * p.x * p.x, dk = abs(p.y - ar + .012) - .0145, rail = min(abs(p.y - ar - .050) - .0042, max(abs(frac(p.x * 11) - .5) / 11 - .0038, abs(p.y - ar - .025) - .027)); float post = 9; [branch] if (abs(p.x) < .95) [loop] for (int i = 0; i < 6; i++) { float X = -.78 + .312 * i; post = min(post, max(abs(p.x - X - .012 * sign(X) * (ar - p.y) * 3) - .0145, max(p.y - .175 + .235 * X * X, -.5 - p.y))); post = min(post, max(abs(p.y - (-.03)) - .0075, abs(p.x - X) - .030)); }
    float3 wd = lerp(float3(.150, .060, .035), float3(.040, .024, .038), n0); c = lerp(c, wd * .75, cut(post, W)); 
    // Who crosses it: each with a lantern that swings.
    [loop] for (int m = 0; m < 7; m++) { float4 M = Q(1 + m); float X = M.x, y = M.y; float2 q = p - float2(X, y); q.x *= M.z; [branch] if (abs(q.x) > .16 || q.y > .17) continue; float st = M.w; float bd = min(seg(q, float2(0, .040), float2(.004, .078)).x - .0155, seg(q, float2(0, .035), float2(.012 * st, .004)).x - .0065), hat = max(q.y - .104 + abs(q.x - .005) * .42, .088 - q.y); c = lerp(c, lerp(float3(.060, .10, .19), float3(.16, .075, .050), h11(m + 4)) * lerp(1.2, .5, n0), cut(bd, W)); c = lerp(c, float3(.42, .32, .16) * lerp(1, .5, n0), cut(hat, W)); float2 l = q - float2(.036, .048); c = lerp(c, float3(1.5, .62, .16), cut(length(l * float2(1, .8)) - .0105, W) * n0); c += n0 * float3(1.0, .42, .10) * .30 * exp(-length(l) * 24); c += n0 * float3(1.0, .42, .10) * .22 * exp(-sq((p.x - X) * 24)) * step(p.y, w) * step(.45, n2(float2(p.x * 9, p.y * 60 - u * 2))); }
    c = lerp(c, wd, cut(min(dk, rail), W));
    // A long boat goes under it, with one lamp.
    [branch] if (abs(p.x - Q(8).x) < .55 && p.y < .05) { float2 q = (p - Q(8).xy) / 1.05; float kl = .30 * q.x * q.x, hl = max(q.y - kl - .020, max(kl * 1.5 - q.y - .020, abs(q.x) - .235)), man = min(seg(q, float2(-.165, .03), float2(-.155, .095)).x - .0155, length(q - float2(-.150, .122)) - .0135), pl = seg(q, float2(-.120, .175), float2(-.205, -.090)).x - .0032, rf = max(abs(q.y - .060 + .6 * q.x * q.x) - .0060, abs(q.x - .05) - .075); c = lerp(c, .02, cut(pl, W)); c = lerp(c, float3(.045, .035, .050), cut(man, W)); c = lerp(c, float3(.34, .23, .12) * lerp(1, .55, n0), cut(min(hl, rf), W)); c = lerp(c, NIGHT, ss(W * 1.2, W * .2, abs(hl)) * .6); float2 l = q - float2(.17, .055); c += n0 * float3(1.2, .52, .14) * (1.5 * exp(-dot(l, l) * 5200) + .28 * exp(-length(l) * 13)); }
    return c * grain(p);
}
// Snow on the roofs, a tea house by the river, hills gone quiet.
float3 snowMorning(float2 p, float u) {
    HELD(View, p) float2 B = beyond(2), S0 = Screen; float ev = ss(10, 17, u), lamp = 0;
    float3 c = lerp(float3(.300, .290, .270), float3(.070, .105, .165), ss(-.05, .46, B.y)); float2 o = float2(.42, -.15); float d = fuji(B, o, .33, .46); float2 rv0 = float2((B.x - o.x) * 16 / (1.3 - (B.y - o.y) / .33), B.y * 9); c = lerp(c, lerp(FOAM * .80, float3(.30, .38, .47), ss(.42, .30, abs(frac(rv0.x + .2 * sin(rv0.y * 3)) - .5) + .25 * n2(rv0 * 3)) * ss(.30, -.10, B.y) * .55), cut(d, W) * step(o.y, B.y)); c = lerp(c, NIGHT, ss(W * 1.3, W * .2, abs(d)) * .35 * step(o.y, B.y));
    [loop] for (int i = 0; i < 2; i++) { float tp = -.145 - .050 * i + .035 * sin(p.x * (3 + i) + i * 2) + .010 * n1(p.x * 23); c = lerp(c, lerp(float3(.50, .50, .46), FOAM * .88, i), cut(p.y - tp, W)); c = lerp(c, NIGHT, ss(W * 1.2, W * .2, abs(p.y - tp)) * .30); float tr = frac(p.x * 9 + i * .4) - .5, id = floor(p.x * 9 + i * .4); float pn = max(abs(tr) / 9 - .016 * (1 - saturate((p.y - tp) / .060)), max(tp - p.y, p.y - tp - .060)); c = lerp(c, lerp(float3(.045, .085, .080), FOAM * .8, step(.45, frac((p.y - tp) * 40))), cut(pn, W) * step(.45, h11(id + i * 9))); }
    float wl = -.315 + .012 * sin(p.x * 3); c = lerp(c, lerp(SEA * .75, INDIGO, step(.55, frac((p.y + .004 * sin(p.x * 18 + u)) * 40))), cut(p.y - wl, W));
    // The house: three wings, deep snow, people at the rail; someone points.
    [branch] if (p.x < .02 && p.x > -1.12) [loop] for (int h = 0; h < 3; h++) { float2 q = p - float2(-.86 + .32 * h, -.330 + .020 * h); float w = .150, wall = max(abs(q.x) - w, abs(q.y - .085) - .085), rf = max(q.y - .270 + .62 * abs(q.x), .158 - q.y - .05 * abs(q.x)); c = lerp(c, float3(.33, .22, .12), cut(wall, W)); float wi = cut(box(q - float2(-.005, .105), float2(.110, .036)), W); c = lerp(c, float3(1.0, .60, .24) * .85, wi); lamp = max(lamp, wi * (.7 + .3 * n2(q * 50))); c = lerp(c, float3(.14, .070, .040), ss(.0045, .0015, abs(frac((q.x + .11) * 13.6) - .5) / 13.6) * cut(box(q - float2(-.005, .105), float2(.110, .036)), W)); c = lerp(c, float3(.16, .080, .045), cut(abs(q.y - .060) - .0050, W) * step(abs(q.x), w)); c = lerp(c, FOAM * 1.02, cut(rf, W)); c = lerp(c, NIGHT, ss(W * 1.3, W * .2, abs(rf)) * .5); c = lerp(c, float3(.55, .56, .56), cut(rf, W) * ss(.18, .15, q.y) * .6);
        [loop] for (int m = 0; m < 2; m++) { float2 g = q - float2(-.06 + .11 * m, .062); float bd = min(seg(g, 0, float2(.002, .030)).x - .0125, length(g - float2(.003, .050)) - .0100); if (h == 2 && m == 1) bd = min(bd, seg(g, float2(.005, .028), float2(.045, .045 + .006 * sin(u * 2))).x - .0048); c = lerp(c, lerp(INDIGO * 1.5, float3(.45, .085, .055), h11(h * 3 + m)), cut(bd, W)); } }
    // Across the river: a boatman poles his boat home, white with snow.
    [branch] if (abs(p.x - Q(1).x) < .5 && p.y < .0) { float2 q = (p - Q(1).xy) / 1.05; q.x = -q.x; float kl = .34 * q.x * q.x, hl = max(q.y - kl - .016, max(kl * 1.5 - q.y - .020, abs(q.x) - .165)); float st = sin(u * 1.9); float2 hp = float2(-.100, .010), nk = float2(-.090 + .010 * st, .082); float cp = max(seg(q, hp, nk).x - lerp(.027, .014, saturate((q.y - .01) / .07)), -9), pl = seg(q, float2(-.060 + .020 * st, .150), float2(-.130 - .030 * st, -.080)).x - .0030, ht = max(q.y - .122 + abs(q.x - nk.x - .003) * .42, .100 - q.y); c = lerp(c, .03, cut(pl, W)); c = lerp(c, float3(.36, .27, .13) * (.75 + .5 * step(.5, frac(q.x * 90))), cut(cp, W)); c = lerp(c, NIGHT, ss(W * 1.2, W * .2, abs(cp)) * .5); c = lerp(c, FOAM * .95, cut(ht, W)); c = lerp(c, float3(.20, .12, .07), cut(hl, W)); c = lerp(c, FOAM, cut(abs(q.y - kl - .018) - .0050, W) * step(abs(q.x), .165)); c = lerp(c, float3(.42, .30, .16), cut(max(abs(q.y - .052 + 1.3 * sq(q.x - .045)) - .006, abs(q.x - .045) - .060), W)); c = lerp(c, FOAM, cut(max(abs(q.y - .060 + 1.3 * sq(q.x - .045)) - .0042, abs(q.x - .045) - .058), W)); float2 l = q - float2(.120, .046); lamp = max(lamp, cut(length(l * float2(1.2, 1)) - .0125, W) * 1.5); lamp += .30 * exp(-length(l) * 18) * ev; }
    // The evening comes, and the windows with it.
    c = lerp(c, c * float3(.30, .38, .72), ev * .85); c = lerp(c, float3(1.35, .66, .20) * lamp, saturate(lamp) * ev * .8);
    // Two ravens in the white, and the flakes.
    [loop] for (int n = 0; n < 2; n++) { float2 q = p - Q(2 + n).xy; q.x = abs(q.x); [branch] if (q.x > .05) continue; float wg = abs(q.y - .020 * Q(2 + n).z * sin(saturate(q.x / .042) * 2.4)) - .0068 * (1 - q.x / .044); c = lerp(c, NIGHT * .6, cut(max(wg, q.x - .042), W)); }
    [loop] for (int l = 0; l < 3; l++) { float2 g = float2(S0.x + Cam.x * .6 + .05 * sin(u * .6 + S0.y * 4 + l), S0.y + Cam.y * .6 + u * (.075 + .03 * l)) * (12 - 2.5 * l) + l * 6.1, id = floor(g), e = g - id - .2 - .6 * h22(id); c = lerp(c, FOAM * 1.12, ss(.19, .07, length(e)) * step(.55, h21(id))); }
    return c * grain(p);
}
float3 print(int n, float2 p) {
    float3 c = 0; float u = View.w;
    [branch] if (n == 0) c = greatWave(p); else if (n == 1) c = redFuji(p, u); else if (n == 2) c = storm(p, u); else if (n == 3) c = gust(p, u); else if (n == 4) c = bridge(p, u); else c = snowMorning(p, u);
    return c;
}

float4 paint(float2 p, float k) {
    // A broad wet brush wipes from one sheet to the next.
    float at = 9;
    [branch] if (Brush > -9) { float2 h = p + float2(.14 * p.y + .05 * n2(float2(p.y * 11, Sheet)) + .03 * n2(float2(p.y * 47, Sheet + 3)), 0); at = h.x - Brush; }
    Side = at < 0 ? 1 : 0;
    float3 c = print(Side ? Next : Sheet, p);
    c = lerp(c, NIGHT, ss(.10, .0, abs(at - .02)) * (.55 + .45 * n2(float2(p.y * 60, p.x * 5))));
    return float4(c, 1);
}
#include "frame.hlsli"
