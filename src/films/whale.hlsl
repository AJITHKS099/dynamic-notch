// A whale made of night sky and its calf, on a journey of two and a half minutes above the clouds: geese at dusk, a
// breath of stars, a ship that sails the sky, falling stars, the northern lights, a dive, a city of lanterns, and the dawn.
#define SPP 2
#define SOFT float2(.34, .12)
#define BACK
#include "common.hlsli"

static float t;
#define Dusk K[0].y
#define Dawn K[0].z
#define Deep K[0].w
#define Green K[1].x      // the northern lights
#define Burst K[1].y      // it breaks through the clouds, since when, and where
#define Since K[1].z
#define BurstX K[1].w
#define Her K[2]           // the whale: where, and how it is turned
#define Swim(i) K[3 + (i)]  // for her and the calf: cos and sin of the beat at the tail, the tail fin's turn, how open it is
#define Fin(i) K[5 + (i)]   // the long side fin: where it starts and which way it goes
#define Calf K[7]
#define Moon K[8].xy
#define Sun K[8].zw
#define Goose(i) K[9 + (i)]
#define Ship K[18]        // where, and how it is turned
#define ShipOn K[19].x
#define Lanterns K[19].y
#define Blow K[19].z
#define Hole K[20].xy
#define Dust(i) K[21 + (i)]
#define Drop(i) K[37 + (i)]
#define Lamp(i) K[67 + (i)]
#define Streak(i) K[107 + (i)]
#define Lit(i) K[113 + (i)].x
#define Puff(i) K[119 + (i)]
// Once for a pixel: the clouds, which are soft.
static float4 Cloud[3];

// What shows inside it: a galaxy drifting slowly, with stars.
float3 inside(float2 q, float rim) {
    float2 g = q * 2.6 + float2(T * .030, T * .012);
    float a = fbm(g + 1.3 * n2(g * 1.4 + 3), 4), b = fbm(g * 1.7 + 9 - a, 3);
    float3 c = lerp(float3(.006, .012, .050), float3(.030, .090, .28), ss(.30, .70, a));
    c += float3(.52, .10, .46) * sq(ss(.42, .85, b)) * 1.3 + float3(.10, .42, .55) * sq(ss(.50, .85, a)) * 1.1;
    c += stars(q * 21 + 3, .42, .12) * float3(.95, .97, 1.1) * 1.9 + stars(q * 34 + 8, .35, .16) * .7;
    return c;
}

// The whale from the side, one length from nose (x = .5) to the root of its tail. Returns light and cover.
float4 whale(float2 q, int who, float px) {
    [branch] if (abs(q.x + .09) > .74 || abs(q.y) > .46) return 0;
    float t = Swim(who).x, seed = who * 7;
    float u = .5 - q.x;
    float bend = (.012 + .085 * u * u) * sin(t - u * 2.5), slope = (.170 * u) * sin(t - u * 2.5) - (.012 + .085 * u * u) * 2.5 * cos(t - u * 2.5);
    float y = q.y - bend;
    // Back and belly: a long flat head, a full throat, then ever slimmer.
    float s = saturate(u);
    float back = .088 * pow(saturate(s / .30), .48) * (1 - .80 * ss(.34, 1.02, s)) + .010;
    float belly = .122 * pow(saturate((s + .010) / .26), .62) * (1 - .88 * ss(.28, .98, s)) + .008;
    float d = max(max(y - back, -y - belly), max(-u, u - 1.0));
    // The small fin on its back.
    float fin = max(y - back - .032 * ss(.70, .655, u) * ss(.60, .655, u), max(.60 - u, u - .70));
    d = min(d, max(fin, -y));
    // The flukes: they tilt as the tail beats, so that one sees now more of them, now less.
    float2 f = q - float2(-.5, .097 * sin(t - 2.5)); f = turn(f, Swim(who).y);
    float open_ = Swim(who).z;
    float fl = 9;
    [loop] for (int i = -1; i <= 1; i += 2) {
        float2 g = float2(-f.x, f.y * i) ;
        float2 e = g - float2(-.02, 0);
        float lx = e.x + .25 * e.y, v = e.y - open_ * .66 * pow(saturate(e.x / .22), .85) * .30 * 1.0;
        float blade = abs(e.y - open_ * .78 * e.x * (1 - 1.1 * e.x)) - .040 * pow(saturate(1 - e.x / .245), .55) * ss(-.03, .05, e.x);
        fl = min(fl, max(blade, max(-e.x - .02, e.x - .245)));
    }
    d = smin(d, fl, .020);
    // The long side fin, rowing.
    float2 a = Fin(who).xy, ax = Fin(who).zw;
    float2 h = q - a;
    float along = dot(h, ax), across = dot(h, float2(-ax.y, ax.x)) + .18 * along * along;
    float l = .285, paddle = max(abs(across + .010) - .034 * sqrt(saturate(1 - along / l)) * ss(-.02, .06, along), max(-along, along - l));
    float in_ = cut(d, px), pin = cut(paddle, px);
    float4 o = 0;
    [branch] if (in_ > 0) {
        float v = y > 0 ? y / back : y / belly;
        float edge_ = ss(-.030, .0, d);
        float3 c = inside(q + seed, 0) * (1.1 - .35 * edge_);
        // Moonlight on its back; the grooves of its throat, shining faintly.
        c += float3(.52, .74, 1.0) * (ss(.40, 1.0, v) * .30 + exp(-sq(d / .0085)) * (v > 0 ? .95 : .35));
        float groove = ss(.34, .10, abs(frac((y + .012 * u) * 46) - .5)) * ss(-.10, -.35, v) * ss(.02, .07, u) * ss(.50, .36, u);
        c += float3(.38, .62, .95) * groove * .42 + float3(.20, .36, .62) * ss(-.2, -1, v) * .16;
        // The line of its mouth, and its eye.
        float mouth = abs(y + .020 + .20 * u * u - .03 * ss(.16, .24, u)) ;
        c = lerp(c, float3(.004, .008, .030), ss(.0065, .002, mouth) * ss(.0, .03, u) * ss(.235, .215, u) * .9);
        float2 e = float2(u - .225, y + .036);
        c += float3(1.3, 1.0, .62) * exp(-dot(e, e) * 16000) * 1.8;
        // Lines between some of its stars.
        float2 k0 = float2(.10, .025), k1 = float2(-.02, .05), k2 = float2(-.12, .012), k3 = float2(-.24, .030);
        float2 b = float2(q.x, y);
        float ln = min(seg(b, k0, k1).x, min(seg(b, k1, k2).x, seg(b, k2, k3).x));
        float dots = exp(-sq(min(min(length(b - k0), length(b - k1)), min(length(b - k2), length(b - k3))) / .0095));
        c += float3(.62, .85, 1.1) * (exp(-sq(ln / .0035)) * .22 + dots * (1.1 + .5 * sin(T * 2 + u * 9)));
        o = float4(c, in_);
    }
    [branch] if (pin > 0) {
        float3 c = inside(q * 1.3 + 5 + seed, 0) * .9 + float3(.50, .72, 1.0) * (.60 * exp(-sq(paddle / .0080)) + .10);
        o = lay(o, c, pin);
    }
    return o;
}

float4 back(float2 p) {
    // Clouds far below, in layers, and one more in front, which it brushes with its belly.
    [loop] for (int i = 0; i < 3; i++) {
        float top0 = i < 2 ? -.205 - .085 * i : -.375; Cloud[i] = 0;
        [branch] if (p.y > top0 + .14) continue;
        float2 g = i < 2 ? float2(p.x * (1.5 + .5 * i) + T * (.030 + .028 * i) + i * 5, p.y * 3.4) : float2(p.x * 1.7 + T * .105, p.y * 3.1);
        float n = fbm(g, 4), n_ = fbm(g + (i < 2 ? float2(.10, .34) : float2(.12, .36)), 3);
        float top = top0 + (i < 2 ? .15 * (n - .45) : .17 * (n - .42)), lit = saturate((i < 2 ? .42 : .40) + (n - n_) * (i < 2 ? 3.4 : 3.6));
        float3 hi2 = i < 2 ? Dusk * lerp(float3(.62, .30, .36), float3(.34, .30, .52), i) + Deep * (float3(.135, .165, .290) + Green * float3(.02, .20, .10)) + Dawn * lerp(float3(.85, .46, .30), float3(.60, .36, .36), i)
            : Dusk * float3(.40, .25, .42) + Deep * (float3(.090, .110, .215) + Green * float3(.01, .13, .07)) + Dawn * float3(.66, .36, .30);
        float3 lo = i < 2 ? float3(.060, .046, .125) * (1 - .6 * Deep) : float3(.030, .026, .085);
        Cloud[i] = float4(lerp(lo, hi2, lit) * lerp(1, i < 2 ? .55 : .4, ss(top, i < 2 ? -.58 : -.6, p.y)), i < 2 ? ss(top + .020, top - .030, p.y) * .92 : ss(top + .030, top - .045, p.y) * .95);
    }
    return 0;
}

float4 paint(float2 p, float k) {
    t = K[0].x;

    // Late dusk: rose at the edge of the clouds, then blue, then night.
    float h = p.y + .28;
    float3 c = lerp(float3(.34, .105, .150), float3(.085, .050, .155), ss(-.02, .20, h));
    c = lerp(c, float3(.012, .018, .066), ss(.12, .50, h));
    c = lerp(c, float3(.004, .006, .026), ss(.40, .85, h));
    float3 nt = lerp(float3(.030, .036, .095), float3(.003, .005, .022), ss(.0, .6, h)), mo = lerp(float3(.55, .265, .150), lerp(float3(.25, .13, .19), float3(.040, .060, .150), ss(.18, .7, h)), ss(-.02, .28, h));
    c = lerp(lerp(c, nt, Deep), mo, Dawn);
    // Green curtains, for a while.
    float au = Green;
    [branch] if (au > 0) [loop] for (int q0 = 0; q0 < 2; q0++) {
        float x = p.x * (.9 + .25 * q0) + q0 * 3 - t * .03, a1 = n1(x * 1.4 + t * .11), ft = .02 + .17 * q0 + (a1 - .5) * .40, d = p.y - ft;
        float ray = .3 + 1.2 * n1(x * 19 + a1 * 8) * n1(x * 7 - t * .35);
        c += au * lerp(float3(.05, 1.0, .40), float3(.60, .12, .80), ss(.02, .26, d)) * exp(-max(d, 0) * 7.5) * ss(-.03, .015, d) * ray * .52;
    }
    float up = ss(-.10, .25, p.y) * (1 - Dawn * .9) * (1 - au * .5);
    c += up * (stars(float2(p.x + T * .004, p.y) * 12 + 1, .24, .070) * float3(.9, .95, 1.1) * 1.2 + stars(float2(p.x + T * .003, p.y) * 19 + 5, .22, .09) * .35);
    // A thin moon.
    float2 m = p - Moon;
    float mo2 = cut(length(m) - .070, W) * (1 - cut(length(m - float2(-.030, .016)) - .062, W * 1.5));
    c += mo2 * float3(1.0, .93, .76) + float3(.30, .30, .42) * .20 * exp(-length(m) * 7);

    c = lerp(c, Cloud[0].rgb, Cloud[0].a); c = lerp(c, Cloud[1].rgb, Cloud[1].a);

    // The calf keeps close below.
    float2 b = p - Calf.xy; b = float2(Calf.z * b.x + Calf.w * b.y, -Calf.w * b.x + Calf.z * b.y) / .46; if (Lit(0) > .5) b.x = -b.x;
    float4 s = whale(b, 1, W / .46 * 1.2);
    c = lerp(c, s.rgb, s.a);
    float2 q = p - Her.xy; q = float2(Her.z * q.x + Her.w * q.y, -Her.w * q.x + Her.z * q.y) / 1.24;
    s = whale(q, 0, W / 1.24 * 1.2);
    c += float3(.10, .20, .42) * .22 * exp(-length(q * float2(.8, 1.9)) * 4.2);
    c = lerp(c, s.rgb, s.a);

    // Star dust from its tail, and the breath of stars.
    [branch] if (length(p - Dust(0).xy) < 1.0) [loop] for (int n = 0; n < 16; n++) {
        float2 d = p - Dust(n).xy; c += exp(-dot(d, d) * 11000) * Dust(n).z * float3(.75, .9, 1.15);
    }
    float blow = Blow;
    [branch] if (blow > 0 && blow < 4.5) {
        float2 hole = Hole;
        [loop] for (int j = 0; j < 30; j++) {
            float2 d = p - Drop(j).xy; c += exp(-dot(d, d) * 9000) * Drop(j).z * lerp(float3(.8, .95, 1.2), float3(1.2, .9, .6), Drop(j).w);
        }
        c += float3(.35, .48, .75) * .20 * exp(-sq((p.x - hole.x + .03 * blow) * 11)) * ss(-.02, .04, p.y - hole.y) * ss(.34, .05, p.y - hole.y) * ss(3.4, .4, blow) * ss(0, .3, blow);
    }
    // Geese on their way, in a wedge.
    [branch] if (Goose(0).w > 0 && p.y > .15) [loop] for (int g1 = 0; g1 < 9; g1++) {
        float2 q = p - Goose(g1).xy; q.x = abs(q.x);
        c = lerp(c, float3(.030, .018, .045), cut(abs(q.y - .016 * Goose(g1).z * sin(saturate(q.x / .030) * 2.4)) - .0032, W) * step(q.x, .029));
    }
    // A ship with lit windows sails past on the clouds.
    [branch] if (ShipOn) {
        float2 o = Ship.xy, q = turn(p - o, Ship.z);
        [branch] if (abs(q.x) < .32 && q.y < .42 && q.y > -.10) {
            float hull = max(abs(q.x + .2 * q.y) - .175 - .35 * q.y - .05 * ss(.0, .2, -q.x), max(-q.y - .055, q.y - .012 - .25 * q.x * q.x));
            float mast = min(abs(q.x - .005) - .0035, min(abs(q.x - .095) - .0030, abs(q.x + .095) - .0030)); mast = max(mast, max(-q.y, q.y - .33));
            float sail = 9;
            [loop] for (int r = 0; r < 3; r++) [loop] for (int l = 0; l < 3; l++) { float X = (r - 1) * .095 + .005, h0 = (r == 1 ? .30 : .255) - .078 * l, wd = .034 + .009 * l; float2 e = float2(q.x - X + .018 * (1 - sq((q.y - h0 + .033) / .033)), q.y - h0 + .033); sail = min(sail, max(abs(e.x) - wd, abs(e.y) - .032)); }
            float lit2 = saturate(.55 - q.x * 1.5 + q.y);
            c = lerp(c, float3(.040, .022, .024), cut(mast, W)); c = lerp(c, lerp(float3(.13, .11, .20), float3(.70, .60, .55), lit2) * (.55 + .5 * Dusk), cut(sail, W) * .95);
            c = lerp(c, float3(.055, .028, .030) + float3(.12, .05, .03) * ss(-.02, .01, q.y), cut(hull, W));
            c += float3(1.7, .85, .25) * cut(max(abs(frac(q.x * 21) - .5) / 21 - .0075, abs(q.y + .022) - .0075), W) * step(abs(q.x), .13);
            c += float3(1.5, .7, .2) * (exp(-dot(q - float2(-.205, .055), q - float2(-.205, .055)) * 3800) + .22 * exp(-length(q - float2(-.205, .055)) * 16));
        }
        c += float3(.9, .45, .15) * .10 * exp(-dot((p - o) * float2(2.6, 7), (p - o) * float2(2.6, 7)));
    }
    // Falling stars, more and more.
    [branch] if (t > 60 && t < 76) [loop] for (int s1 = 0; s1 < 6; s1++) {
        float2 e = seg(p, Streak(s1).xy, Streak(s1).zw);
        c += exp(-e.x * e.x * 15000) * e.y * e.y * Puff(-6 + s1).y * float3(1, 1.05, 1.25) * 1.7;
    }
    // Where it breaks through the clouds, they fly up like water.
    float brk = Burst;
    [branch] if (brk > .02 && abs(p.x - BurstX) < .9) {
        [loop] for (int f1 = 0; f1 < 22; f1++) { float2 e = p - Puff(f1).xy; float sz = Puff(f1).z; c = lerp(c, lerp(float3(.12, .15, .28), float3(.50, .56, .74), saturate(.5 + e.y * 18)), ss(sz, sz * .3, length(e)) * brk * .8); c += brk * exp(-dot(e - .01, e - .01) * 8000) * float3(.8, .9, 1.2); }
    }
    // Lanterns rise from a city under the clouds.
    float lan = Lanterns;
    [branch] if (lan > 0) [loop] for (int l1 = 0; l1 < (Half > 1.3 ? 40 : 20); l1++) {
        float z2 = Lamp(l1).z; float2 d = (p - Lamp(l1).xy) / z2; [branch] if (abs(d.x) > .4) continue;
        float bd = max(abs(d.x) - .0155 - .10 * max(d.y + .02, 0) * .5, abs(d.y) - .0215); float fl = Lamp(l1).w;
        c += lan * float3(1.0, .42, .12) * .22 * exp(-length(d) * 17) * fl; c = lerp(c, lerp(float3(2.0, 1.05, .34), float3(1.1, .34, .08), saturate((d.y + .0215) * 24)) * fl, cut(bd, W / z2) * lan);
    }
    // The sun.
    float2 su = p - Sun; c += Dawn * (float3(1.3, .60, .26) * .45 * exp(-length(su) * 3.4) + cut(length(su) - .070, W * 1.5) * float3(2.6, 1.7, .9) * (1 - s.a));
    c = lerp(c, Cloud[2].rgb, Cloud[2].a);
    return float4(c, 1);
}
#include "frame.hlsli"
