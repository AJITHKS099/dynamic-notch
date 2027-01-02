// A basketball story of two and a quarter minutes: a jump shot, a dunk, a ball that circles the rim, one against one,
// a throw with the last second, tricks and a pass on a street court at sunset, a shot in the rain, a dunk that breaks
// the board, and the cup.
#define SPP 3
#define SOFT float2(.34, .12)
#define BACK
#include "common.hlsli"

static const float F = -.365, R = .060; // the floor, and the ball
static const float2 RIM = float2(.52, .235);
static const float WIDE = .098;
static const float3 KEY = float3(1.25, 1.12, .92), EDGE = float3(.30, .55, 1.25);
#define t K[0].x
#define Spin K[0].y
#define NetNow K[0].z
#define ShakeNow K[0].w
#define Behind K[1].x     // the ball is behind the net; or behind him
#define Under K[1].y
#define Deep K[1].z
#define Cheer K[1].w
#define Street K[2].x
#define Rain K[2].y
#define Night K[2].z
#define Clock K[2].w
#define Broken K[3].x
#define Paper K[3].y
#define Cup K[3].z
#define Slow K[3].w
#define Ball K[4].xy
#define Splash K[4].z     // since the ball last hit wet ground; lightning
#define Flash K[4].w
#define Shot K[5].xyz     // where the camera is, and how near
#define Dark K[5].w
#define Kit2 K[6].xyz     // what the other one wears
#define Man(i) K[7 + (i)] // where the two stand: x, whether they are there, how high their feet are
#define Hands K[9].xy
#define Room(i) K[10 + (i)] // the middle and half size of each of them
#define Limb(i) K[12 + (i)] // from where, and which way
#define Thick(i) K[48 + (i)] // radius at both ends, colour and light, 1 / length squared
#define Shard(i) K[84 + (i)]
#define PAPERS 110
static float Net, Shake;
static float3 Beams = 0;

// Each one round, lit from the front left, with a cold edge from behind.
float4 player(float2 p, int o, float3 kit) {
    float4 c = 0;
    float2 off = abs(p - Room(o / 18).xy) - Room(o / 18).zw;
    [branch] if (max(off.x, off.y) > 0) return c;
    const float3 HUE[5] = { o ? float3(.46, .235, .135) : float3(.34, .155, .080), kit, o ? float3(.75, .75, .78) : float3(.85, .36, .05), float3(.85, .85, .85), o ? float3(.10, .045, .020) : float3(.018, .014, .014) };
    float3 key = lerp(KEY, lerp(float3(1.35, .62, .30), float3(.60, .46, .30), Night), Street), cold = lerp(EDGE, lerp(float3(.95, .32, .22), float3(.24, .36, .70), Night), Street);
    float3 L = normalize(lerp(float3(-.35, .75, .55), float3(.55, .70, .45), Street * (1 - Night)));
    [loop] for (int i = o; i < o + 18; i++) {
        float2 a = Limb(i).xy, d = Limb(i).zw;
        float h = saturate(dot(p - a, d) * Thick(i).w), r = lerp(Thick(i).x, Thick(i).y, h);
        float2 q = p - a - d * h;
        float l = length(q), in_ = cut(l - r, W / Shot.z * 1.15);
        [branch] if (in_ > 0) {
            float3 n = float3(q / r, sqrt(saturate(1 - l * l / (r * r))));
            float3 s = HUE[(uint)Thick(i).z] * frac(Thick(i).z) * 2 * (.07 + key * saturate(dot(n, L)) * .95);
            c = lay(c, s + cold * pow(saturate(1 - n.z), 2.2) * saturate(n.x * .8 + n.y * .3 + .15) * .9, in_);
        }
    }
    return c;
}

float4 leather(float2 p) {
    float r = R * Deep;
    float2 d = (p - Ball) / r;
    float k = dot(d, d);
    [branch] if (k > 1.2) return 0;
    float3 n = float3(d, sqrt(saturate(1 - k))), o = n;
    o.yz = turn(o.yz, .5); o.xy = turn(o.xy, -Spin); o.xz = turn(o.xz, .6 + Spin * .13);
    float line_ = min(abs(o.x), min(abs(o.y), abs(abs(o.x) - lerp(.45, .80, sq(o.y)))));
    float w = .050 + .5 * W / (Shot.z * r);
    float3 c = float3(.78, .255, .050) * (.86 + .28 * n3(o * 15));
    c = lerp(c, .012, ss(w, w * .45, line_) * .92);
    float3 key = lerp(KEY, lerp(float3(1.35, .70, .38), float3(.80, .62, .42), Night), Street);
    c *= .060 + key * saturate(dot(n, normalize(float3(-.40, .75, .52)))) * 1.15;
    c += .26 * key * pow(saturate(dot(n, normalize(float3(-.28, .55, .80)))), 22) + EDGE * pow(1 - n.z, 2.5) * saturate(n.x * .7 - n.y * .1 + .35) * .8 * (1 - Street * .6);
    return float4(c, cut((sqrt(k) - 1) * r, W / Shot.z * 1.2));
}

// A digit of seven bars.
float seven(float2 p, int n) {
    static const uint BARS[10] = { 0x3F, 0x06, 0x5B, 0x4F, 0x66, 0x6D, 0x7D, 0x07, 0x7F, 0x6F };
    uint b = BARS[(uint)n % 10];
    float d = 9; float2 h = float2(.019, .0), v = float2(0, .019);
    if (b & 1) d = min(d, seg(p, float2(0, .048) - h, float2(0, .048) + h).x);
    if (b & 2) d = min(d, seg(p, float2(.024, .024) - v, float2(.024, .024) + v).x);
    if (b & 4) d = min(d, seg(p, float2(.024, -.024) - v, float2(.024, -.024) + v).x);
    if (b & 8) d = min(d, seg(p, float2(0, -.048) - h, float2(0, -.048) + h).x);
    if (b & 16) d = min(d, seg(p, float2(-.024, -.024) - v, float2(-.024, -.024) + v).x);
    if (b & 32) d = min(d, seg(p, float2(-.024, .024) - v, float2(-.024, .024) + v).x);
    if (b & 64) d = min(d, seg(p, -h, h).x);
    return d;
}

// Rows of people in the dark, flashes among them, and the lit floor with its lines.
float3 hall(float2 p) {
    float3 c = lerp(float3(.007, .009, .022), float3(.003, .003, .009), ss(-.1, .5, p.y));
    float2 g = float2(p.x * 21 + floor(p.y * 17) * .5, p.y * 17);
    float2 i = floor(g), f = frac(g) - .5;
    float who = h21(i), jump = Cheer * .22 * abs(sin(T * 9 + who * 30)) * (1 - Slow);
    f.y -= jump - .05;
    float head = ss(.34, .20, length(f * float2(1, 1.05))) + .8 * ss(.44, .34, abs(f.x)) * step(f.y, -.2);
    float3 cloth = .5 + .5 * cos(TAU * (who * 3.1 + float3(0, .2, .55)));
    c += saturate(head) * (.012 + .030 * cloth * cloth) * (.55 + .7 * Cheer) * ss(-.34, -.20, p.y) * (.4 + 1.1 * ss(.45, -.2, p.y));
    float fl = floor(T * 7 + who * 9), lucky = step(1 - .0016 * (1 + 9 * Cheer + 14 * Slow), h21(i + fl * 7.1));
    c += lucky * (exp(-dot(f, f) * 34) * 2.2 + .35 * exp(-dot(f, f) * 7)) * float3(1.3, 1.5, 2.0) * ss(-.29, -.24, p.y);
    // A band of light round the stands.
    float band = cut(abs(p.y + .215) - .0155, W);
    float run = .5 + .5 * sin(p.x * 7 - T * 2.2), w = step(.5, frac(p.x * 3.3 - T * .5)) * step(.3, frac(p.x * 23));
    c = lerp(c, lerp(float3(.02, .30, .62), float3(.70, .20, .03), lerp(run, .5 + .5 * sin(T * 18), Cheer)) * (.5 + .8 * w), band);
    c += Beams;
    // The clock, while there is something to count.
    if (Clock >= 0) {
        float2 q = p - float2(-.17, .335);
        c = lerp(c, .008, cut(box(q, float2(.135, .085)) - .010, W));
        c = lerp(c, .10, ss(.010, .004, abs(box(q, float2(.135, .085)) - .012)));
        int a = (int)floor(Clock), b = (int)floor(frac(Clock) * 10);
        float d = min(seven((q - float2(-.058, 0)) / 1.05, a), seven((q - float2(.055, 0)) / 1.05, b));
        d = min(d, length(q - float2(0, -.050)) - .004);
        float3 hue = Clock <= 0 ? float3(2.8, .10, .06) : float3(2.4, .55, .08);
        c += hue * (ss(.0095, .005, d) + .22 * exp(-d * 34)) * (Clock <= 0 ? .6 + .4 * step(.5, frac(T * 3)) : 1);
    }
    return c;
}
// A court between houses: sky, roofs, a wall with a painting on it, wire.
float3 yard(float2 p) {
    float3 dusk = lerp(float3(1.0, .36, .085), lerp(float3(.46, .115, .15), float3(.085, .050, .150), ss(.16, .48, p.y)), ss(-.10, .22, p.y));
    float3 dark = lerp(float3(.022, .022, .048), float3(.005, .006, .019), ss(-.1, .5, p.y));
    float3 c = lerp(dusk, dark, Night);
    float2 s = p - float2(-.52, .065 - .16 * Night);
    c += (1 - Night) * (float3(1.5, .52, .13) * .45 * exp(-length(s) * 3.5) + cut(length(s) - .080, W) * float3(2.8, 1.5, .5));
    c += Night * (1 - Rain) * stars(p * 12, .16, .07) * .7;
    [loop] for (int l = 0; l < 2; l++) {
        float x = p.x + 3 + l * 1.7, cell = .26 - .05 * l, n = floor(x / cell), fx = x - (n + .5) * cell;
        float top = -.02 + .28 * h11(n + l * 9) * (1 - .35 * l), in_ = cut(max(abs(fx) - cell * .48, p.y - top), W);
        float2 g = float2(fx / .033, p.y / .042), id = floor(g); g -= id + .5;
        float on = step(lerp(.86, .45, Night), h21(id + n * 5)) * ss(.36, .22, max(abs(g.x), abs(g.y))) * step(abs(fx), cell * .40) * step(p.y, top - .02);
        float3 h = lerp(lerp(float3(.17, .060, .085), float3(.075, .028, .050), l), float3(.010, .010, .020), Night) + on * float3(1.3, .72, .24) * (.35 + .5 * Night);
        c = lerp(c, h, in_);
    }
    // The wall: bricks, and a big bright bird someone sprayed on them.
    float w = cut(p.y + .085, W);
    float2 b = float2(p.x * 19, p.y * 34); b.x += .5 * fmod(abs(floor(b.y)), 2);
    float3 br = float3(.20, .070, .045) * (.75 + .5 * h21(floor(b))) * (1 - .45 * ss(.10, .02, min(min(frac(b.x), 1 - frac(b.x)), min(frac(b.y), 1 - frac(b.y)))));
    float2 q = p - float2(-.03, -.205);
    float a = atan2(q.y, q.x), r = length(q * float2(.62, 1));
    float wave = frac(r * 13 - a * 1.1);
    float3 pt = .5 + .5 * cos(TAU * (float3(.0, .33, .67) + floor(r * 13 - a * 1.1) * .19 + .15));
    br = lerp(br, pt * float3(.42, .30, .36), ss(.145, .12, r + .020 * sin(a * 5)) * (.55 + .45 * ss(.1, .2, wave)));
    br *= lerp(1, .22, Night);
    c = lerp(c, br, w);
    // Wire mesh in front of it, and the lamp.
    float2 m = float2(p.x + p.y, p.x - p.y) * 17;
    float wire = max(ss(.44, .5, abs(frac(m.x) - .5)), ss(.44, .5, abs(frac(m.y) - .5))) * step(p.y, .10) * .30;
    c = lerp(c, lerp(float3(.11, .085, .10), float3(.05, .055, .07), Night), wire);
    c = lerp(c, .05, ss(W * 1.5, 0, abs(p.y - .10)));
    float2 d = p - float2(-.02, .435);
    float cone = exp(-sq(d.x / (.03 + .34 * max(-d.y, 0)))) * step(d.y, 0);
    c += Night * (float3(1.3, .90, .45) * (cone * .085 * (1 + Rain) + 1.5 * exp(-dot(d, d) * 2600) + .16 * exp(-length(d) * 9)));
    return c;
}
float4 back(float2 p) {
    p = p / Shot.z + Shot.xy; Beams = 0;
    if (p.y < F + .075) p.y = 2 * (F + .075) - p.y + .05;
    // Beams from the roof.
    [branch] if (Street < .5) {
        float near_ = round((p.x + .95) / .62);
        [loop] for (float j = near_ - 2; j <= near_ + 2; j++) {
            float2 d = p - float2(-.95 + .62 * j, .62);
            float a = clamp(j - 1.4, -2.4, 2.4) * -.16 + .10 * sin(T * .35 + j);
            float2 ax = float2(sin(a), -cos(a));
            float l = dot(d, ax), s = d.x * ax.y - d.y * ax.x;
            Beams += float3(.42, .48, .62) * .115 * exp(-sq(s / (.018 + .13 * l))) * ss(1.35, .1, l) * (1 + .8 * Cup);
        }
    }
    return 0;
}
float3 behind(float2 p) { return Street > .5 ? yard(p) : hall(p); }
float3 boards(float2 p) {
    float deep = (F + .075 - p.y) / .22;              // 0 at the back of the court
    float z = 1 / (.55 + deep), x = (p.x - .1) * z;
    if (Street > .5) {
        float3 g = float3(.060, .056, .060) * (.7 + .6 * n2(float2(x * 60, z * 50))) * lerp(float3(1.9, 1.0, .75), float3(.45, .48, .62), Night);
        float l = max(ss(.014, .007, abs(x - .19)), ss(.012, .006, abs(x + .42 + .15 * sq(z - 1.2))));
        g = lerp(g, lerp(float3(.52, .36, .26), float3(.13, .13, .15), Night), l * .7 * step(.25, n2(float2(x * 30, z * 20))));
        return g + Night * float3(.50, .34, .17) * .30 * exp(-sq(p.x * 1.7));
    }
    float3 wood = float3(.34, .165, .062) * (.72 + .45 * h21(float2(floor(x * 15), floor(z * 5 + h11(floor(x * 15)) * 3)))) * (.9 + .2 * n2(float2(x * 120, z * 9)));
    float key = step(.19, x) * step(x, .62);
    wood = lerp(wood, float3(.020, .105, .165), key * .88);
    float ln = max(ss(.014, .007, abs(x - .19)), ss(.012, .006, abs(x + .42 + .15 * sq(z - 1.2))));
    wood = lerp(wood, .62, ln * .8);
    return wood * (.18 + .80 * exp(-sq((p.x - .05) * .95))) * KEY * .62;
}

// The glass board, seen from the side and a little from the front.
float4 glass(float2 p) {
    float4 c = 0;
    float2 b0 = RIM + float2(WIDE + .030, .020);
    float2 q = p - b0;
    q.x -= Shake * .008 * sin(T * 41);
    float u = q.x / .125, v = q.y - u * .020;
    float px = W / Shot.z;
    c = lay(c, float3(.035, .035, .045), cut(seg(p, b0 + float2(.10, .03), b0 + float2(.46, -.06)).x - .020, px));
    c = lay(c, float3(.030, .030, .040) + EDGE * .05, cut(abs(p.x - b0.x - .44) - .030, px) * step(p.y, b0.y - .03));
    float edge_ = max(max(-u, u - 1) * .125, max(-.045 - v, v - .235));
    float3 key = lerp(KEY, lerp(float3(1.1, .62, .42), float3(.42, .38, .34), Night), Street);
    if (Broken <= 0) {
        float pane = cut(edge_, px);
        c = lay(c, lerp(float3(.10, .13, .17) + .35 * ss(.06, .0, abs(u * .6 + v * 2.2 - .45 + .1 * sin(T * .3))) * float3(.5, .6, .8), key * .42, Street), pane * lerp(.42, .95, Street));
        float sq_ = max(abs(u - .5) * .125 - .032, abs(v - .060) - .048);
        c = lay(c, lerp(.78 * key, float3(.62, .075, .035) * key, Street), cut(abs(sq_) - .0060, px));
    }
    c = lay(c, .78 * key, cut(abs(edge_ + .009) - .0075, px));
    float red = ss(.03, .0, abs(edge_)) * (Cheer * (1 - Street) + (Clock == 0 ? 1 : 0));
    c.rgb += float3(2.2, .12, .05) * red * step(.5, frac(T * 3)) * .8;
    return c;
}
// Cords of the net, in front (+1) or behind (-1). On the street it is a chain.
float4 net(float2 p, float side) {
    float2 q = p - RIM;
    q.y += Shake * .012 * sin(T * 41);
    float len = .150 + .030 * Net;
    float v = -q.y / len;
    if (v < -.02 || v > 1.05) return 0;
    float flip = Net * sin(saturate(v) * 5 - T * 15) * .014 * v;
    float bulge = R * .55 * Net * exp(-sq((p.y - Ball.y) / .07)) + .016 * Net * sin(v * 7 - T * 21) * v;
    float r = WIDE * lerp(.96, .50, pow(saturate(v), .7)) + bulge;
    float u = (q.x - flip) / r;
    if (abs(u) > 1.04) return 0;
    float a = asin(clamp(u, -1, 1)) * side / PI;
    float w = lerp(.16, .11, v) * (1 + .6 / Shot.z);
    float s0 = abs(frac(a * 5 + v * 2.05 + .25) - .5), s1 = abs(frac(a * 5 - v * 2.05 + .25) - .5);
    float cord = max(ss(w, w * .25, abs(s0)), ss(w, w * .25, abs(s1)));
    float3 key = lerp(KEY, lerp(float3(.95, .50, .30), float3(.50, .46, .42), Night) * (.8 + .9 * step(.75, frac(a * 31 + v * 23 + T * 3 * Net))), Street);
    return float4(float3(.80, .80, .84) * (side > 0 ? .95 : .42) * (key * (.55 + .3 * u * -1)), cord * (side > 0 ? .92 : .6) * ss(1.05, .97, v));
}
float4 ring(float2 p, float side) {
    float2 q = p - RIM;
    q.y += Shake * (.014 * sin(T * 41) + .030 * exp(-Shake) * saturate(-q.x / WIDE * .5 + .5)) + ss(0, .5, Broken) * .035 * saturate(-q.x / WIDE * .5 + .5);
    float2 e = q / float2(WIDE, WIDE * .24);
    float l = length(e);
    float d = abs(l - 1) * l / max(length(e / float2(WIDE, WIDE * .24)), .01);
    float in_ = cut(d - .0068, W / Shot.z * 1.2) * step(0, -side * q.y + .002);
    float3 c = float3(1.0, .165, .028) * (side > 0 ? KEY * lerp(.95, .7 - .35 * Night, Street) : .34) + .28 * (side > 0) * exp(-sq((q.x / WIDE + .4) * 3)) * (1 - Street * .7);
    return float4(c, in_);
}
float4 trophy(float2 p) {
    float2 q = p - Hands - float2(0, .055);
    float y = q.y, r = y > .0 ? .034 + .022 * ss(.0, .075, y) : lerp(.010, .034, ss(-.032, .0, y)); if (y < -.032) r = .030;
    float d = max(abs(q.x) - r, max(-.055 - y, y - .082));
    float ear = abs(length((abs(q.x) > 0 ? float2(abs(q.x) - .052, y - .040) : 0) * float2(1, .8)) - .022) - .0060;
    d = min(d, ear);
    float v = clamp(q.x / max(r, .01), -1, 1);
    float3 g = float3(.95, .58, .12) * (.20 + 1.1 * exp(-sq((v + .35) / .28)) + .35 * exp(-sq((v - .6) / .15))) + .5 * exp(-sq((v + .38) / .08));
    return float4(g, cut(d, W / Shot.z));
}

// Everything in the air and on the boards, without the hall.
float4 play(float2 p) {
    float4 c = 0, b = leather(p), n;
    // The basket; and across the court the other one, where nothing happens.
    float2 o = p; Net = NetNow; Shake = ShakeNow;
    if (p.x < -1.2) { o.x = -1.95 - p.x; Net = Shake = 0; }
    [branch] if (o.x > RIM.x - .15 && o.x < RIM.x + .62) {
        c = glass(o);
        n = ring(o, -1); c = lay(c, n.rgb, n.a);
        n = net(o, -1); c = lay(c, n.rgb, n.a);
        if (Behind > .5) c = lay(c, b.rgb, b.a);
        n = net(o, 1); c = lay(c, n.rgb, n.a);
        n = ring(o, 1); c = lay(c, n.rgb, n.a);
    } else if (Behind > .5) c = lay(c, b.rgb, b.a);
    [branch] if (Man(1).y > .5) { n = player(p, 18, Kit2); c = lay(c, n.rgb / max(n.a, .001), n.a); }
    if (Under > .5) c = lay(c, b.rgb, b.a);
    if (Cup > .5) { n = trophy(p); c = lay(c, n.rgb, n.a); }
    [branch] if (Man(0).y > .5) { n = player(p, 0, float3(.02, .26, .33)); c = lay(c, n.rgb / max(n.a, .001), n.a); }
    if (Behind < .5 && Under < .5) c = lay(c, b.rgb, b.a);
    return c;
}

float4 paint(float2 p, float k) {
    float2 s0 = p;
    p = p / Shot.z + Shot.xy;
    float far = F + .075;
    bool low = p.y < far;
    // Polished boards: what stands on them is seen again below. So do puddles.
    float wet = Street > .5 ? .10 + .70 * Rain * ss(.35, .6, n2(float2(p.x * 5, p.y * 21))) : .42;
    float2 q = float2(p.x + (n2(float2(p.x * 40, p.y * 90 - T * 3 * Rain)) - .5) * (.006 + .016 * Rain), 2 * F - p.y);
    float3 c = behind(low ? float2(q.x, 2 * far - p.y + .05) : p);
    [loop] for (int i = low ? 0 : 1; i < 2; i++) {
        float4 a = play(i ? p : q);
        c = lerp(c, a.rgb / max(a.a, .001), a.a);
        if (!i) {
            c = boards(p) * (1 - .18 * (1 - Street)) + c * wet;
            float2 s = p - float2(Ball.x, F - .004);
            float high = saturate((Ball.y - F - R) * 2.4);
            c *= 1 - .7 * (1 - high) * exp(-dot(s / float2(R * (.9 + high), .012), s / float2(R * (.9 + high), .012)));
            [loop] for (int n = 0; n < 2; n++) {
                s = p - float2(Man(n).x, F - .004);
                high = saturate(Man(n).z - F) * 4;
                c *= 1 - .6 * (1 - saturate(high) * .7) * Man(n).y * exp(-dot(s / float2(.11, .014), s / float2(.11, .014)));
            }
        }
    }
    // Glass, falling.
    [branch] if (Broken > 0 && Broken < 3.5) [loop] for (int g = 0; g < 26; g++) {
        float4 G = Shard(g); float2 e = p - G.xy;
        [branch] if (dot(e, e) > .003) continue;
        e = turn(e, G.z) / frac(G.w);
        float d = max(abs(e.x) * .9 + e.y * .5, -e.y) - .55;
        c += ss(.15, -.1, d) * float3(.55, .72, .95) * floor(G.w) * .01;
    }
    // Paper from the roof.
    [branch] if (Paper > 0) {
        int2 w = those(PAPERS, s0.x);
        [loop] for (int i = w.x; i < w.y; i++) {
            float4 P = K[i]; float2 e = s0 - P.xy;
            [branch] if (dot(e, e) > .0005) continue;
            e = turn(e, P.z) / float2(.014, .010 * (.25 + .75 * abs(cos(P.z * 1.3)))); uint m = (uint)P.w;
            float3 hue = m == 0 ? float3(.95, .14, .06) : m == 1 ? float3(.95, .72, .10) : m == 2 ? float3(.05, .55, .62) : .85;
            c = lerp(c, hue, ss(1.3, .8, max(abs(e.x), abs(e.y))) * frac(P.w));
        }
    }
    [branch] if (Rain > 0) {
        // Every bounce throws the water up.
        if (Splash < .42) [loop] for (int w0 = 0; w0 < 9; w0++) { float h0 = h11(w0 * 1.7 + floor(t * 2)), sd = w0 % 2u ? 1 : -1; float2 o = float2(Ball.x + sd * (.018 + (.16 + .24 * h0) * Splash), F + .006 + (.52 + .50 * h11(w0 + 9)) * Splash - 2.5 * Splash * Splash), g = p - o; if (o.y > F) c += Rain * float3(.75, .78, .85) * exp(-dot(g, g) * 26000) * (1 - Splash / .42); }
        if (Splash < .30) { float2 g = (p - float2(Ball.x, F)) * float2(1, 4.5); c += Rain * float3(.35, .36, .40) * exp(-sq((length(g) - .02 - .42 * Splash) / .010)) * (1 - Splash / .30); }
        c = c * (1 + 1.3 * Flash) + Flash * float3(.10, .12, .19) * ss(-.25, .35, p.y);
        float fast = lerp(6.0, .55, Slow);
        float2 rn = float2(s0.x * 31 + s0.y * 2, s0.y * 2.3 * (1 + Slow * 3) + T * fast + h11(floor(s0.x * 31 + s0.y * 2)) * 9);
        c += Rain * step(.55, h21(floor(rn))) * ss(.24, .0, abs(frac(rn.x) - .5)) * ss(.5, .0, abs(frac(rn.y) - .5)) * (float3(.085, .090, .115) + float3(.60, .42, .22) * exp(-sq(s0.x * 2.3)) * .55);
    }
    return float4(c * Dark, 1);
}
#include "frame.hlsli"
