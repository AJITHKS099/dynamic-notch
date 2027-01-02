// A night and a day at a lighthouse, two and a half minutes: a storm, a small boat that finds its way in, dolphins in the
// moonlight, fog with a great ship in it, a morning full of gulls, and the next storm.
#define SPP 2
#define SOFT float2(.36, .12)
#include "common.hlsli"

static const float2 LAMP = float2(.52, .195);
static float t;
#define Storm K[0].y       // the weather, lightning, the time of day, and whether the light is on
#define Flash K[0].z
#define Fog K[0].w
#define Dawn K[1].x
#define Day K[1].y
#define On K[1].z
#define Face K[1].w        // it shines right at us
#define CamNow K[2]
#define Ray(s) K[3 + (s)]  // the two beams
#define Lantern K[2].w
#define Boat K[5]          // where it is and how it leans; 1 in the storm, -1 in the morning
#define Early K[6].x
#define Liner K[6].y
#define SunUp K[6].z
#define Bolt(i) K[7 + (i)]
#define Dolphins K[6].w
#define Dolphin(n) K[20 + (n) * 2]
#define Splash(n) K[21 + (n) * 2]
#define Gulls K[18].x
#define Gull(g) K[40 + (g)]

// Height of the sea's surface for row i, 0 far to 4 near.
float swell(float x, int i) {
    float a = (.010 + .017 * i) * (.38 + .80 * Storm), f = 9.5 / (1 + i * .62), v = (.35 + .16 * i);
    float u = x * f + T * v + i * 2.1;
    // Sharp crests and broad troughs.
    float w = 1 - abs(sin(u + .5 * sin(u * .6 + T * .2)));
    float w2 = 1 - abs(sin(u * 1.9 - T * .6 + i));
    return -.155 - .070 * i + a * (w * w * 1.5 + w2 * .45 - .6);
}

float3 sky(float2 p) {
    float3 c = lerp(float3(.022, .034, .060), float3(.005, .008, .022), ss(-.15, .5, p.y));
    c = lerp(float3(.030, .045, .090), c, .4 + .6 * Storm) ;
    [branch] if (Storm < 1 && Fog < 1 && p.y > -.15) c += (1 - Storm) * (1 - Fog) * stars(p * 12 + 3, .26, .070) * float3(.9, .95, 1.1) * 1.2 * ss(-.15, .1, p.y);
    c *= 1 - Dawn; c += Dawn * lerp(lerp(float3(.66, .28, .13), lerp(float3(.28, .12, .17), float3(.050, .070, .165), ss(.08, .5, p.y)), ss(-.16, .14, p.y)), lerp(float3(.150, .200, .250), float3(.022, .065, .145), ss(-.16, .45, p.y)), Day) * (1 - .55 * Storm);
    float2 su = p - float2(-.34, SunUp); c += Dawn * (1 - Storm) * (float3(1.4, .66, .26) * .36 * exp(-length(su) * 3.3) + cut(length(su) - .058, W) * float3(2.6, 1.7, .9));
    float2 m = p - float2(-.55, .27);
    [branch] if (Storm < 1 && Dawn < 1 && Fog < 1) c += (1 - Storm) * (1 - Dawn) * (1 - Fog) * (cut(length(m) - .055, W * 1.3) * float3(1.0, .96, .84) * (dot(m, m) < .005 ? .9 - .3 * ss(.45, .62, fbm(m * 26, 2)) : 0) + float3(.25, .30, .42) * .40 * exp(-length(m) * 6));
    // Towering cloud, lit from inside by lightning.
    float2 g = float2(p.x * 1.5 + T * .035, p.y * 2.6);
    g += .7 * n2(g * 1.3 + T * .02); float n = fbm(g, 4), n_ = fbm(g + float2(.1, .3), 3);
    float dense = ss(.62 - .34 * Storm, .92 - .30 * Storm, n + .18 * p.y);
    float3 cl = lerp(float3(.010, .014, .028), float3(.060, .078, .115), saturate(.35 + (n - n_) * 3.5));
    cl += Dawn * lerp(float3(.30, .13, .09), float3(.20, .22, .25), Day) * (1 - .5 * Storm);
    cl += Flash * float3(.62, .70, 1.0) * saturate(.25 + (n - n_) * 3.0 + .5 * exp(-sq((p.x + .35) * 2.2)));
    return lerp(c, cl, dense);
}

float4 paint(float2 p, float k) {
    t = K[0].x; HELD(CamNow, p)
    float3 c = 0;
    // What lies under the nearest waves needs no sky.
    [branch] if (p.y > -.36) c = sky(p);
    // In a wide picture there is a coast far off, with a few lights.
    [branch] if (Half > 1.3) {
        float far = -.172 + .075 * ss(1.35, 2.5, p.x) * (.55 + .6 * n1(p.x * 5)) + .05 * ss(-1.3, -2.1, p.x) * (.6 + .5 * n1(p.x * 7));
        c = lerp(c, lerp(float3(.010, .014, .024), lerp(float3(.20, .12, .13), float3(.10, .15, .20), Day), Dawn) + Flash * .05, cut(p.y - far, W * 1.5) * (1 - .9 * Fog));
        float2 g = float2(p.x * 9, p.y * 40), v = g - floor(g) - .5; c += float3(1.5, .85, .35) * step(.66, h21(floor(g) + 5)) * ss(.16, .0, length(v * float2(.5, .8))) * step(p.y, far - .012) * (1 - Dawn) * (1 - Fog) * .8;
    }

    // A bolt now and then.
    [branch] if (Flash > .04) {
        float d = 9;
        [loop] for (int i = 0; i < 11; i++) d = min(d, seg(p, Bolt(i).xy, Bolt(i).zw).x + (i > 8 ? .002 : 0));
        c += Flash * float3(.75, .82, 1.0) * (exp(-d * 260) * 5 + exp(-d * 24) * .5) * step(-.16, p.y);
    }

    // The turning light. It sweeps past us once a round; there are two beams, opposite each other.
    float face = Face;
    [branch] if (On > 0) [loop] for (int s = 0; s < 2; s++) {
        float cx = Ray(s).z, toward = Ray(s).w;
        float2 d = p - LAMP, ax = Ray(s).xy;
        float l = dot(d, ax), h = dot(d, float2(-ax.y, ax.x));
        [branch] if (l <= 0) continue;
        float wide = .012 + (.075 + .17 * saturate(toward) + .05 * saturate(-toward)) * l / max(cx, .22);
        float beam = exp(-sq(h / wide)) * exp(-l * (1.25 - .55 * saturate(toward)) / max(cx, .25));
        [branch] if (beam < .0015) continue;
        float haze = .45 + .9 * fbm(float2(p.x * 4 + T * .5, p.y * 7), 3);
        c += On * float3(1.15, .92, .56) * beam * (.34 + .46 * max(Storm, Fog * 1.25)) * haze * ss(0, .25, cx + .1);
    }
    float2 d0 = p - LAMP;
    [branch] if (On > 0) c += On * float3(1.3, 1.0, .58) * (.50 * exp(-length(d0) * 15) + face * (.50 * exp(-length(d0) * 4.6) + .9 * exp(-abs(d0.y) * 46) * exp(-abs(d0.x) * 2.6)));

    // Far rows of the sea.
    float3 shine = float3(1.0, .80, .48) * On;
    float3 dl = Dawn * lerp(float3(.46, .25, .18), float3(.42, .42, .42), Day);
    [loop] for (int i = 0; i < 2; i++) {
        float y = swell(p.x, i), dy = y - p.y; [branch] if (dy < -W || dy > .16) continue;
        float3 w = lerp(float3(.010, .030, .048) + Dawn * float3(.035, .060, .075), float3(.030, .075, .105) + Dawn * lerp(float3(.24, .11, .09), float3(.10, .20, .24), Day), ss(.05, .0, dy)) * (.7 + .6 * n2(float2(p.x * 22 + T * .3, dy * 90))) + Flash * .07;
        w += float3(.55, .68, .76) * ss(.0085, .001, dy) * ss(.52 - .2 * Storm, .8, n2(float2(p.x * 11 + T * (.4 + i * .2), i * 7))) * (.16 + .45 * Storm);
        w += shine * .16 * exp(-sq((p.x - LAMP.x) * 3.2)) * n2(float2(p.x * 30, p.y * 120 + T));
        c = lerp(c, w, cut(-dy, W * 1.3));
    }

    // Fog, and something very large that moves in it, with rows of lights and a deep voice.
    [branch] if (Fog > 0) {
        float fg = .45 + .8 * fbm(float2(p.x * 1.6 + t * .07, p.y * 4 - t * .03), 3);
        [branch] if (t > 76 && t < 101 && abs(p.x - Liner) < .8) {
            float2 o = float2(Liner, -.145), q = p - o;
            float hull = max(abs(q.x) - .74 + .9 * max(.05 - q.y, 0) * step(q.x, 0), max(-q.y - .03, q.y - .105)), deck = max(abs(q.x - .05) - .56, max(.100 - q.y, q.y - .205)), top2 = max(abs(q.x - .10) - .36, max(.20 - q.y, q.y - .255)), fun = min(max(abs(q.x - .02 - .15 * (q.y - .25)) - .048, max(.25 - q.y, q.y - .345)), max(abs(q.x - .26 - .15 * (q.y - .25)) - .048, max(.25 - q.y, q.y - .345)));
            float d = min(min(hull, deck), min(top2, fun)); c = lerp(c, float3(.030, .036, .050), cut(d, W * 2) * (.55 + .35 * ss(1.2, .2, abs(o.x))) * Fog);
            float2 w = float2(q.x * 21, q.y * 34); float lw = ss(.30, .18, max(abs(frac(w.x) - .5), abs(frac(w.y) - .5) * .9)) * step(.14, h21(floor(w) + 2)) * step(max(min(min(hull, deck), top2) + .012, 0), 0) * step(.02, q.y); c += lw * float3(1.5, .95, .42) * .75 * Fog;
            c += Fog * (float3(1.8, .12, .06) * exp(-dot(q - float2(-.66, .12), q - float2(-.66, .12)) * 2200) + float3(1.5, 1.3, .9) * (exp(-dot(q - float2(-.30, .30), q - float2(-.30, .30)) * 2600) + .12 * exp(-length(q - float2(-.30, .30)) * 9)));
        }
        c = lerp(c, float3(.075, .088, .110) + shine * .10 * exp(-length(p - LAMP) * 3), Fog * saturate(fg) * .55);
    }
    // The rock and the tower upon it.
    float2 q = p - float2(LAMP.x, 0);
    [branch] if (abs(q.x + .02) < .60) {
    float top = -.120 + .034 * n1(p.x * 9 + 2) + .018 * n1(p.x * 27) - 1.15 * sq(max(abs(q.x + .02) - .135, 0) * 2.0) - .30 * max(abs(q.x + .02) - .10, 0);
    float rock = cut(p.y - top, W * 1.3);
    float fac = n2(float2(p.x * 16, p.y * 13)) * .6 + .4 * n2(float2(p.x * 37 + 3, p.y * 31));
    c = lerp(c, float3(.020, .022, .030) * (.45 + 1.5 * fac) + float3(.05, .065, .095) * ss(-.04, .0, p.y - top) + Flash * .16 * fac + dl * float3(.34, .30, .28) * fac, rock);
    // A keeper's house with a light.
    float2 h = p - float2(LAMP.x - .125, -.075);
    c = lerp(c, float3(.075, .070, .080) + Flash * .3 + dl * .9, cut(box(h, float2(.046, .026)), W));
    c = lerp(c, float3(.110, .030, .026) + Flash * .15 + dl * float3(.7, .14, .10), cut(max(h.y - .060 + abs(h.x) * .62, .026 - h.y), W) * step(abs(h.x), .056));
    c = lerp(c, float3(2.0, 1.05, .32), cut(box(h - float2(-.016, .0), float2(.0085, .0095)), W));
    float y = p.y + .100, hi = .262, r = lerp(.0440, .0285, saturate(y / hi));
    float tower = cut(max(abs(q.x) - r, max(-y, y - hi)), W);
    float v = q.x / r, round_ = sqrt(saturate(1 - v * v));
    float band = step(.5, frac(y / hi * 2.5 + .0));
    float3 coat = lerp(float3(.70, .68, .66), float3(.52, .035, .028), band);
    c = lerp(c, coat * (float3(.085, .105, .150) * (.5 + .8 * round_) + float3(.30, .36, .48) * saturate(-v * .8 + .2) * (.30 + .5 * (1 - Storm)) + Flash * (.5 + .5 * -v) * 1.1 + dl * 1.5 * (.35 + .65 * saturate(.5 - v * .6)) + shine * .5 * ss(hi - .05, hi, y)), tower);
    c = lerp(c, float3(1.5, .8, .25), cut(box(float2(q.x + .004, y - .105), float2(.0055, .0100)), W) + cut(box(float2(q.x - .002, y - .190), float2(.0050, .0085)), W));
    // Gallery, lantern room, roof.
    c = lerp(c, float3(.030, .030, .040) + Flash * .2, cut(box(q - float2(0, .165), float2(.040, .0055)), W) + cut(box(q - float2(0, .224), float2(.027, .0050)), W));
    c = lerp(c, lerp(float3(.25, .30, .34), float3(3.6, 2.7, 1.35) * (Lantern + face), On), cut(box(q - float2(0, .195), float2(.0190, .0250)), W));
    c = lerp(c, float3(.42, .030, .024) + Flash * .3, cut(max(q.y - .252 + abs(q.x) * .95, .227 - q.y), W));
    }

    // A small boat: thrown about in the storm, later back with the fishermen in the morning.
    [branch] if (Early != 0 && abs(p.x - Boat.x) < .22 && p.y < .12) {
        bool early = Early > 0; float2 q = p - Boat.xy; q = float2(Boat.z * q.x - Boat.w * q.y, Boat.w * q.x + Boat.z * q.y) / 1.15; if (!early) q.x = -q.x;
        float hull = max(abs(q.x) - .062 - .30 * q.y, max(-q.y - .012, q.y - .020 - 1.6 * q.x * q.x)), mast = seg(q, float2(.0, .0), float2(.0, .135)).x - .0028, sail = max(max(-(q.x - .006), q.x - .006 - .062 * saturate((.125 - q.y) / .095)), max(.030 - q.y, q.y - .125)), jib = max(max(q.x + .006, -(q.x + .006) - .040 * saturate((.110 - q.y) / .080)), max(.030 - q.y, q.y - .110));
        float3 lt = float3(.10, .13, .18) + dl * 1.3 + Flash * .8 + shine * .35 * exp(-length(p - LAMP) * 1.6); c = lerp(c, lt * (early ? float3(.85, .80, .72) : float3(1.0, .42, .20)) * 1.5, cut(min(sail, jib), W)); c = lerp(c, lt * .4, cut(mast, W)); c = lerp(c, lt * float3(.55, .22, .14), cut(hull, W)); float2 lp = q - float2(-.050, .034); c += float3(1.6, .8, .25) * (exp(-dot(lp, lp) * 6000) + .18 * exp(-length(lp) * 22)) * (early ? 1 : 0);
    }
    // Dolphins.
    [branch] if (Dolphins > 0) [loop] for (int n1_ = 0; n1_ < (int)Dolphins; n1_++) {
        float2 o = Dolphin(n1_).xy, q = p - o; [branch] if (dot(q, q) > .04) continue;
        q = float2(Dolphin(n1_).z * q.x - Dolphin(n1_).w * q.y, Dolphin(n1_).w * q.x + Dolphin(n1_).z * q.y) / 1.35; q.y += 2.2 * q.x * q.x * .5;
        float s0 = .078 - q.x, h2 = .0235 * pow(saturate(s0 / .060), .62) * (1 - .90 * ss(.060, .158, s0)) + .0016, d = max(abs(q.y) - h2, max(-s0, s0 - .156)), bk = seg(q, float2(.070, -.003), float2(.094, -.005)).x - .0046;
        float fin = max(abs(q.x + .006 - .62 * (q.y - .018)) - .0135 * (1 - (q.y - .018) / .028), max(.014 - q.y, q.y - .046)), tl = max(abs(q.y + .001) - (s0 - .140) * .80, max(.140 - s0, s0 - .178 + .5 * abs(q.y))), sd = max(abs(dot(q - float2(.022, -.014), float2(.80, -.60))) - .0062, abs(dot(q - float2(.022, -.014), float2(-.60, -.80)) - .014) - .016);
        float v = q.y / max(h2, .002); float3 dk = float3(.050, .078, .120), bd2 = lerp(float3(.52, .58, .62), float3(.17, .225, .30), ss(-.62, -.18, v)); bd2 = lerp(bd2, dk, ss(.0, .38, v)) + float3(.42, .50, .62) * ss(.72, 1.0, v) * .55;
        c = lerp(c, dk * .9, cut(min(fin, tl), W)); c = lerp(c, bd2, cut(min(d, bk), W)); c = lerp(c, dk * 1.4, cut(sd, W)); c = lerp(c, .01, cut(length(q - float2(.050, .002)) - .0028, W)); if (o.y < -.24) { float2 e = p - float2(o.x, Splash(n1_).x); c += exp(-dot(e * float2(1, 1.6), e * float2(1, 1.6)) * 900) * float3(.45, .52, .60) * n2(p * 70 + t * 9); }
    }
    // The keeper comes out to polish the glass, and waves to the boats; washing dries between the house and the tower.
    [branch] if (t > 117 && t < 138 && abs(p.x - LAMP.x + .06) < .12) {
        float out3 = ss(117, 119, t) * (1 - ss(135.5, 137.5, t)); float3 l3 = dl * 1.9; float2 a = p - (LAMP + float2(-.050 + .006 * sin(t * .9), -.046)); float wv = during(t, 126.5, 130.5, .4); float d = min(seg(a, float2(0, .006), float2(0, .030)).x - .0085, seg(a, float2(0, .028), lerp(float2(.016, .034 + .006 * sin(t * 5)), float2(-.014 + .005 * sin(t * 10), .050), wv)).x - .0036);
        c = lerp(c, float3(.10, .17, .36) * l3, cut(d, W) * out3); c = lerp(c, float3(.72, .46, .34) * l3, cut(length(a - float2(0, .043)) - .0078, W) * out3); c = lerp(c, float3(.85, .85, .80) * l3, cut(length(a - float2(0, .037)) - .0062, W) * out3 * step(a.y, .037)); c = lerp(c, float3(.06, .08, .16) * l3, cut(max(length(a - float2(0, .046)) - .0086, .046 - a.y), W) * out3);
        float2 l0 = float2(.415, -.020), l1 = float2(.487, .000); float2 sg = seg(p, l0, l1); c = lerp(c, .4 * l3, ss(W, 0, sg.x) * .6 * out3); [loop] for (int m0 = 0; m0 < 4; m0++) { float2 o = lerp(l0, l1, .18 + .21 * m0), q = p - o; q.x -= .010 * sin(t * 3.1 + m0) * saturate(-q.y / .030); c = lerp(c, (m0 == 0 ? float3(.85, .20, .18) : m0 == 1 ? float3(.88, .88, .86) : m0 == 2 ? float3(.20, .45, .80) : float3(.90, .72, .25)) * l3 * (.8 + .3 * sin(q.x * 400 + t * 3)), cut(box(q - float2(0, -.014), float2(.0064, .0135 + .002 * (m0 % 2u))), W) * out3); }
    }
    // Gulls round the tower.
    [branch] if (Gulls > 0) [loop] for (int g1 = 0; g1 < (int)Gulls; g1++) { float2 q = (p - Gull(g1).xy) / Gull(g1).z; q.x = abs(q.x); [branch] if (q.x > .034 || abs(q.y) > .05) continue; float fl = Gull(g1).w; c = lerp(c, lerp(float3(.55, .50, .48), .90, Day) * (.6 + .4 * Dawn), cut(abs(q.y - fl * sin(saturate(q.x / .030) * 2.4) - .006 * saturate(q.x / .01)) - .0042 * (1 - q.x / .034), W) * step(q.x, .032)); }

    // Near rows; where they meet the rock they burst.
    [loop] for (int n = 2; n < 5; n++) {
        float ys = swell(p.x, n), dy = ys - p.y, z = (n - 1) / 3.; [branch] if (dy > -W && dy < .26) {
        float slope = (swell(p.x + .01, n) - ys) / .01;
        float3 w = lerp(float3(.006, .024, .038) + Dawn * float3(.020, .055, .070), float3(.040, .125, .145) + Dawn * lerp(float3(.20, .11, .10), float3(.05, .20, .22), Day), exp(-max(dy, 0) * lerp(34, 19, z))) * (.72 + .55 * n2(float2(p.x * 15 + T * .5, dy * 50 + n * 3)));
        w += float3(.10, .20, .24) * saturate(-slope * .9) * .22 + Flash * float3(.10, .13, .17);
        // Foam on the crests, and streaks of it down their backs.
        float lace = n2(float2(p.x * 19 + T * .8, dy * 32 + n * 5)) * .6 + .4 * n2(float2(p.x * 45 + T, dy * 70));
        float foam = ss(.030, .0, dy) * ss(.60 - .30 * Storm, .86 - .24 * Storm, lace + .14 * ss(.1, -.3, slope)) + .40 * Storm * ss(.60, .82, lace) * exp(-max(dy, 0) * 9);
        w = lerp(w, float3(.46, .56, .62) * (.48 + .30 * (1 - Storm)) + Flash * .5, saturate(foam) * .85);
        float glit = ss(.74, .96, n2(float2(p.x * 26, p.y * 75 + T * 1.5)));
        w += glit * (shine * .34 * exp(-sq((p.x - LAMP.x) * 2.4)) + (1 - Storm) * float3(.55, .62, .75) * .42 * exp(-sq((p.x + .55) * 4.2)));
        c = lerp(c, w, cut(-dy, W * 1.3));
        }
        [branch] if (n == 2 && abs(p.x - LAMP.x + .215) < .30 && p.y < .07) {
            // Spray thrown up at the foot of the rock.
            float beat = frac(T * .24 + .1), up = sin(saturate(beat * 1.5) * PI);
            float2 e = p - float2(LAMP.x - .215, -.265);
            float fan = exp(-sq((e.x + .03 - e.y * .12) / (.045 + .24 * max(e.y, 0)))) * ss(.06 + .27 * up * (.4 + .6 * Storm), .0, e.y);
            float sp = ss(.38, .78, fbm(float2(e.x * 15, e.y * 12 - T * 1.1 + beat * 3), 3)) * fan * up * (.15 + .85 * Storm);
            c = lerp(c, float3(.50, .60, .66) * .75 + Flash * .5 + shine * .22 * ss(-.05, .25, e.y), saturate(sp * 1.5) * .9);
        }
    }
    // Rain, driven by the wind.
    float2 rn = turn(p, -.42) * float2(30, 2.1); rn.y += T * 5.6 + h11(floor(rn.x)) * 9;
    [branch] if (Storm > 0) c += Storm * (1 - Dawn * .8) * step(.55, h21(floor(rn))) * ss(.24, .0, abs(frac(rn.x) - .5)) * ss(.5, .0, abs(frac(rn.y) - .5)) * (float3(.070, .085, .110) + Flash * .3 + shine * .25 * exp(-length(d0) * 5));
    return float4(c, 1);
}
#include "frame.hlsli"
