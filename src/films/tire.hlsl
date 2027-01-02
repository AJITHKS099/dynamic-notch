// The rear wheel of a sports car and what it goes through: a burnout in neon light, rain at speed, a change of wheels,
// gravel and dust in the evening, ice under the northern lights, and home again. Two and a half minutes.
#define SPP 4
#define SOFT float2(.34, .12)
#define BACK
#include "common.hlsli"

// The places: 0 garage, 1 street in the rain, 2 workshop, 3 gravel, 4 ice.
#define Where ((int)K[0].x)
#define t K[0].y
#define u K[0].z
#define Dark K[0].w
#define SpinNow K[1].xy   // the angle of the wheel, and where the car is, as the shutter opens and closes
#define PlaceNow K[1].zw
#define Lift K[2].x
#define Rate K[2].y       // how fast the wheel turns
#define Heat K[2].z
#define Smoke K[2].w
#define Gas K[3].x
#define Stop K[3].y
#define Steer K[3].z
#define Hot K[3].w
#define Off K[4].x        // the wheel while it is changed: how far off, the nut, and which one it is
#define Nut K[4].y
#define Gold K[4].z
#define Bark K[4].w
#define PINK K[5].xyz     // the lights of the place
#define BLUE K[6].xyz
#define WARM K[7].xyz
#define Gun K[8]          // the nut gun: where, how near, how hard it works
#define Flick K[5].w
#define Bit(j) K[9 + (j)] // what flies off the floor: where, how far along, which one
#define Fly(j) K[23 + (j)].xy
static float Spin, Place;
// Once for a pixel: the smoke behind the wheel and in front of it.
static float4 Fume = 0; static float Front = 0;

// Coloured tubes of light around it, for what shines.
float3 neon(float3 n) {
    float3 c = PINK * 2.6 * exp(-sq((n.x + .62) / .16)) * ss(-.5, .2, n.y) + BLUE * 2.8 * exp(-sq((n.x - .60) / .18)) * ss(-.5, .2, n.y);
    return c + WARM * 1.5 * exp(-sq((n.y - .74) / .13)) + float3(.020, .022, .045) * (1 + n.y);
}

// The wheel in strip heights around its middle. It is turned a little away, so that its tread shows at the right.
float4 wheel(float2 p) {
    const float R = .330, wide = .085;
    float yaw = .46 - Steer;
    float s = sin(yaw), c0 = cos(yaw);
    float4 o = 0;
    float2 f = float2((p.x + wide * s) / c0, p.y);          // on its outer face
    float fr = length(f);
    // The tread: where the eye meets the cylinder between both faces.
    float hx = sqrt(max(R * R - p.y * p.y, 0));
    float z = (p.x - c0 * hx) / s;                           // -wide outside, +wide inside
    if (abs(p.y) < R && abs(z) < wide + W && fr > R - .02) {
        float2 n2_ = float2(hx, p.y) / R;
        float3 n = float3(n2_.x * c0, n2_.y, n2_.x * s);
        float a = atan2(p.y, hx) - Spin;
        float smear = saturate(Rate * .012 * 9);
        float groove = ss(.10, .03, abs(abs(z / wide) - .36)) + ss(.05, .0, abs(z / wide));
        float block = lerp(ss(.16, .05, abs(frac(a * 7 + abs(z) * 9) - .5)), .18, smear);
        float3 rub = float3(.026, .026, .030) * (1 - .8 * saturate(max(groove, block)));
        float3 c = rub * (.35 + 9 * saturate(n.x * .7 + n.y * .5) * BLUE + 4 * saturate(n.y) * WARM) + neon(n) * .020 * (1 - groove);
        c += float3(1.5, .36, .06) * Smoke * step(12, Rate) * ss(-.80, -1, n2_.y) * .5;
        o = float4(c, cut(abs(p.y) - R, W) * cut(z - wide, W / s));
    }
    // The side: a round shoulder, letters, then the rim's edge.
    float face = cut(fr - R, W);
    if (face > 0) {
        float a = atan2(f.y, f.x) - Spin;
        float b = (fr - .285) / .050;                        // over the sidewall's bulge
        float3 n = normalize(float3(f / max(fr, .001) * clamp(b, -1, 1) * .9, .7));
        float3 c = float3(.020, .020, .023) * (.5 + 5 * saturate(dot(n, normalize(float3(-.5, .6, .6)))) * PINK * .9 + 5 * saturate(dot(n, normalize(float3(.55, .6, .5)))) * BLUE + 3 * saturate(n.y) * WARM) + neon(n) * .030;
        float smear = saturate(Rate * .05 - .1);
        float word = ss(.010, .005, abs(fr - .293)) * step(.30, abs(frac(a / TAU * 2) - .5) * 2 * 1.0) * step(.35, frac(a * 9));
        c += lerp(word, .12 * ss(.010, .005, abs(fr - .293)), smear) * .30;
        // Inside the rim, layer by layer.
        const float RIM = .252;
        float lip = ss(.013, .007, abs(fr - RIM + .004));
        if (fr < RIM) {
            float2 d = float2((p.x - .030 * s) / c0, p.y);     // the disc, deeper in
            float dr = length(d), da = atan2(d.y, d.x);
            c = float3(.010, .010, .014) + .05 * neon(float3(-f / RIM, .2)) * ss(.16, .25, fr);
            float disc = ss(.196, .190, dr) * ss(.070, .078, dr);
            float holes = ss(.0075, .0045, length(float2(frac((da - Spin) / TAU * 18 + floor((dr - .09) / .034) * .5) - .5, 0) * dr * TAU / 18 * float2(1, 0) + float2(0, (frac((dr - .09) / .034) - .5) * .034)));
            float3 steel = float3(.13, .13, .145) * (.6 + 2.2 * pow(abs(cos(da * 1 + .6)), 14) * BLUE + 1.8 * pow(abs(cos(da - 1.0)), 14) * PINK + .8 * WARM * pow(abs(sin(da)), 10)) * (1 - .8 * holes * (1 - smear));
            steel += float3(4.2, .85, .09) * Heat * ss(.08, .19, dr) * (1 - .6 * holes);
            c = lerp(c, steel, disc);
            // The caliper holds still.
            float ca = da - 2.5;
            ca -= TAU * round(ca / TAU);
            float cal = ss(.008, 0, max(abs(dr - .158) - .048, abs(ca) * dr - .070));
            float3 red = float3(.75, .30, .010) * (.40 + .9 * saturate(d.y / dr * .6 + .5)) + .35 * ss(.006, .002, abs(dr - .188));
            red = lerp(red, .9, ss(.006, .003, abs(dr - .156)) * step(abs(ca) * dr, .036) * step(.4, frac(ca * 14)));
            c = lerp(c, red, cal);
            // Ten spokes in five pairs, sloping down to the nut.
            float deep = lerp(.050, -.070, saturate(fr / RIM));
            float2 g = float2((p.x - deep * s) / c0, p.y);
            float r = length(g), ga = atan2(g.y, g.x) - Spin;
            float part = TAU / 5, w = ga - part * round(ga / part);
            float2 q = r * float2(cos(w), abs(sin(w)));
            float arm = abs(q.y - lerp(.020, .062, saturate((r - .05) / .19))) - lerp(.0135, .0105, r / RIM);
            float on = cut(arm, W) * ss(.030, .040, r);
            float ridge = saturate(1 - abs(arm + .012) / .012), up = (q.y - lerp(.020, .062, saturate((r - .05) / .19))) / .0135;
            float ang = ga + Spin, sgn = sin(w) > 0 ? 1 : -1;
            float3 sn = normalize(float3(g / max(r, .001) * -.35 + float2(-sin(ang), cos(ang)) * clamp(up, -1, 1) * .75 * sgn, .75));
            float3 tint = lerp(float3(1, 1, 1), float3(1.25, .82, .30), Gold);
            float3 metal = (float3(.19, .195, .22) * (.35 + .9 * saturate(sn.y + .2)) + neon(sn) * .42) * tint;
            float share = saturate(.040 / max(r, .03) * 1.6);
            float3 mean = (float3(.10, .105, .12) + neon(float3(g / RIM * .75, .6)) * .17) * tint;
            c = lerp(c, lerp(metal, mean, smear), lerp(on, share, smear));
            // The middle: a single nut.
            float2 h = float2((p.x + .005 * s) / c0, p.y);
            float hr = length(h);
            c = lerp(c, float3(.12, .125, .14) * (.5 + .9 * saturate(h.y / .05 + .5)) + .15 * neon(float3(h / .05, .5)), cut(hr - .046, W));
            float hex_ = cos(atan2(h.y, h.x) - Spin) ;
            c = lerp(c, float3(.95, .32, .012) * (.45 + .8 * saturate(h.y / .03 + .5)) * (.8 + .2 * lerp(hex_, 0, smear)), cut(hr - .026, W) * step(Nut, .5));
        }
        c = lerp(c, float3(.20, .21, .24) + neon(float3(f / RIM * .8, .5)) * .75, lip);
        o = lay(o, c, face);
    }
    return o;
}

static const float GROUND = -.400;

// An underground garage: a wet floor, tubes of light in the distance.
float3 garage(float2 p) {
    float3 c = float3(.006, .006, .014) + PINK * .050 * exp(-sq(min(p.x + .85, 0) * .6 + max(p.x + .85, 0) * 1.7)) + BLUE * .060 * exp(-sq(max(p.x - .85, 0) * .6 + min(p.x - .85, 0) * 1.7));
    float near_ = clamp(round((p.x + 1.05) / .7), -3, 6);
    [loop] for (int i = (int)near_ - 1; i <= (int)near_ + 1; i++) {
        float x = -1.05 + .7 * i, w = .016 + .010 * (i & 1);
        float on = (i == 2) ? Flick : 1;
        float d = abs(p.x - x), v = ss(-.28, -.24, p.y) * ss(.44, .40, p.y);
        c += (x < 0 ? PINK : BLUE) * on * (cut(d - w, W * 2) * v * 1.9 + exp(-d * 9) * .10 * v);
    }
    // The floor mirrors the tubes, long and torn.
    if (p.y < GROUND + .03) {
        float deep = GROUND + .03 - p.y, rip = n2(float2(p.x * 34, p.y * 120)) - .5;
        c = float3(.005, .005, .010);
        [loop] for (int i = (int)near_ - 1; i <= (int)near_ + 1; i++) {
            float x = -1.05 + .7 * i, d = abs(p.x - x + rip * .12 * (.3 + deep * 8));
            c += (x < 0 ? PINK : BLUE) * (exp(-d * 15) * .50 + exp(-d * 4) * .07) * (.55 + .8 * n2(float2(p.x * 60, p.y * 200)));
        }
        // Rubber left behind.
        float mark = ss(.030, .008, abs(p.y - GROUND + .012)) * ss(.30, -.1, p.x - .15) * (t > 31 ? 1 : ss(6, 15, t));
        c *= 1 - .85 * mark;
    }
    return c;
}
// A wet street at speed: everything is a streak.
float3 street(float2 p) {
    bool low = p.y < GROUND + .03;
    float2 g = p;
    if (low) { g.y = 2 * (GROUND + .03) - p.y; g.y = lerp(g.y, g.y * 3.2 + .8, .55); g.x += (n2(float2(p.x * 5 - u * 9, p.y * 90)) - .5) * .25; }
    float3 c = lerp(float3(.020, .022, .040), float3(.005, .006, .016), ss(-.3, .5, g.y));
    // Shop windows and signs, smeared.
    float a = n2(float2(g.x * .75 - u * 2.6, floor(g.y * 15) * 7.7)), b = n2(float2(g.x * 1.3 - u * 4.1 + 30, floor(g.y * 24 + .4) * 3.1));
    float row = ss(.0, .25, frac(g.y * 15)) * ss(1, .7, frac(g.y * 15));
    c += float3(1.1, .55, .18) * ss(.62, .90, a) * row * ss(.36, -.05, g.y) * .55;
    c += lerp(float3(1.3, .12, .26), float3(.10, .55, 1.3), step(.5, h11(floor(g.y * 24 + .4)))) * ss(.74, .95, b) * ss(.0, .3, frac(g.y * 24 + .4)) * .75 * ss(.48, .10, g.y);
    // Street lamps overhead.
    float l = frac(g.x * .42 - u * 1.15) - .5;
    c += float3(1.5, .95, .45) * exp(-sq(l / .07)) * exp(-sq((g.y - .40) / .035)) * 1.3;
    if (low) {
        c = c * .62 + float3(.006, .007, .012);
        c += float3(.55, .58, .62) * ss(.016, .006, abs(p.y - GROUND + .052)) * step(.45, frac(p.x * .55 - u * 2.9)) * .5;
    }
    return c;
}
float ringed(float2 p, float r, float w) { return abs(length(p) - r) - w; }
// A workshop: tiles, a lamp, tools on the wall, a stack of tyres.
float3 shop(float2 p) {
    float3 c = float3(.115, .105, .092) * (.35 + 1.1 * exp(-dot(p - float2(-.15, .30), p - float2(-.15, .30)) * 1.6));
    float2 g = p * float2(9, 13); g.x += .5 * fmod(abs(floor(g.y)), 2);
    c *= 1 - .22 * ss(.10, .03, min(min(frac(g.x), 1 - frac(g.x)), min(frac(g.y), 1 - frac(g.y))));
    if (p.y < -.10) c = lerp(c, float3(.055, .095, .100) * (.6 + .5 * n2(p * 30)), cut(p.y + .14, W));
    // The board: spanners, a hammer, a saw, each in its outline.
    float2 b = p - float2(-.62, .22);
    c = lerp(c, float3(.15, .085, .045) * (.8 + .3 * n2(b * float2(60, 9))), cut(box(b, float2(.27, .135)), W));
    [loop] for (int i = 0; i < 6; i++) {
        float2 e = b - float2(-.205 + .082 * i, .0);
        float d = i % 3 == 0 ? min(seg(e, float2(0, -.06), float2(0, .05)).x - .008, max(length(e - float2(0, .068)) - .022, -(length(e - float2(0, .080)) - .011)))
            : i % 3 == 1 ? min(seg(e, float2(0, -.075), float2(0, .055)).x - .0075, box(e - float2(.004, .065), float2(.028, .012))) : min(seg(e, float2(0, -.07), float2(0, .0)).x - .012, seg(e, float2(0, .0), float2(0, .08)).x - .004);
        c = lerp(c, i % 3 == 1 ? float3(.40, .09, .04) : float3(.38, .39, .42), cut(d, W));
    }
    // Tyres in a rack.
    [loop] for (int j = 0; j < 3; j++) {
        float2 e = p - float2(.80, -.285 + .155 * j);
        float d = box(e, float2(.155, .060)) - .018;
        float3 r3 = float3(.020, .020, .023) * (1 + 3 * ss(-.02, .07, e.y)) * (.75 + .25 * step(.5, frac(e.x * 21 + step(0, e.y) * .5)));
        c = lerp(c, r3, cut(d, W));
    }
    // A hanging lamp.
    float2 l = p - float2(-.15 + .012 * sin(T * .8), .41);
    c += float3(1.3, .95, .55) * (exp(-length(l) * 9) * .7 + .10 * ss(.7, 0, abs(l.x) + l.y * .8) * step(l.y, 0));
    c = lerp(c, float3(.05, .09, .08), cut(max(abs(l.x) - .035 + .7 * (l.y - .01), max(-l.y, l.y - .035)), W));
    if (p.y < GROUND + .03) {
        float dp = GROUND + .03 - p.y;
        c = float3(.085, .078, .070) * (.45 + .5 * n2(float2(p.x * 40, p.y * 130))) * (.5 + .9 * exp(-sq((p.x + .15) * 1.3)));
        c = lerp(c, float3(.55, .42, .04), ss(.012, .006, abs(dp - .058)) * .6);
    }
    return c;
}
// Gravel at sunset.
float3 track(float2 p) {
    float3 c = lerp(float3(.95, .33, .070), float3(.34, .095, .115), ss(-.25, .10, p.y));
    c = lerp(c, float3(.060, .035, .085), ss(.02, .46, p.y));
    float2 s = p - float2(.55, -.02);
    c += float3(1.6, .62, .16) * .45 * exp(-length(s) * 3.2) + float3(3, 1.9, .8) * cut(length(s) - .075, W * 2);
    float x = p.x - u * .35;
    c = lerp(c, float3(.15, .050, .060), cut(p.y + .17 - .12 * n1(x * 1.7 + 3) - .02 * n1(x * 9), W * 2));
    // Firs rush past, blurred.
    float y = p.x * 2.6 - u * 4.2, n = floor(y), f = frac(y) - .5, h = .22 + .30 * h11(n);
    float fir = ss(.05, -.02, abs(f) * .38 - (1 - saturate((p.y + .30) / h)) * .11) * step(p.y + .30, h) * step(.25, h11(n + 7));
    c = lerp(c, float3(.016, .016, .018), fir * .9);
    c = lerp(c, lerp(float3(.10, .060, .024), float3(.26, .15, .05), n2(float2(p.x * 9 - u * 21, p.y * 40))), cut(p.y + .29 - .035 * n2(float2(p.x * 6 - u * 9, 1)), W * 2));
    if (p.y < GROUND + .05) {
        float dp = GROUND + .05 - p.y, gr = n2(float2(p.x * 2.2 - u * 17, dp * 160)) * .55 + .45 * n2(float2(p.x * 15 - u * 60, dp * 240));
        c = lerp(float3(.105, .052, .026), float3(.50, .265, .120), gr) * (.45 + .75 * exp(-sq((p.x - .5) * 1.1)));
    }
    return c;
}
// A frozen road, snow on both sides, and the sky alight.
float3 frost(float2 p) {
    float3 c = lerp(float3(.010, .034, .052), float3(.003, .006, .020), ss(-.2, .5, p.y)) + stars(p * 12, .22, .07) * .9;
    [loop] for (int i = 0; i < 2; i++) {
        float x = p.x * (1.1 + .3 * i) + i * 3 - T * .03, a = n1(x * 1.5 + T * .10), ft = -.02 + .20 * i + (a - .5) * .42, d = p.y - ft;
        float ray = .3 + 1.2 * n1(x * 17 + a * 9) * n1(x * 6 - T * .3);
        c += lerp(float3(.05, 1.0, .40), float3(.55, .12, .85), ss(.02, .24, d)) * exp(-max(d, 0) * 8) * ss(-.03, .015, d) * ray * .60;
    }
    float x = p.x - u * .22;
    c = lerp(c, float3(.060, .100, .145), cut(p.y + .20 - .20 * tri(x * .42) * tri(x * .42 + .2) - .05 * n1(x * 5), W * 1.5));
    float y = p.x * 2.2 - u * 2.1, n = floor(y), f = frac(y) - .5, h = .24 + .28 * h11(n + 2), v = saturate((p.y + .31) / h);
    float w = (1 - v) * .135 * (.7 + .5 * (1 - frac(v * 4.5)));
    float fir = ss(.03, -.01, abs(f) * .45 - w) * step(p.y + .31, h) * step(.3, h11(n + 5));
    c = lerp(c, lerp(float3(.008, .022, .030), float3(.33, .48, .56), ss(.55, .15, frac(v * 4.5)) * .7), fir * .95);
    float bank = -.275 + .030 * n1(p.x * 2.4 - u * 2.6);
    c = lerp(c, lerp(float3(.10, .17, .24), float3(.34, .50, .58), n2(float2(p.x * 5 - u * 6, p.y * 25))) * (1 + .5 * ss(-.03, 0, p.y - bank)), cut(p.y - bank, W * 1.6));
    if (p.y < GROUND + .05) {
        float dp = GROUND + .05 - p.y;
        // Ice mirrors the green of the sky.
        c = float3(.030, .060, .085) + float3(.03, .42, .22) * (.18 + .42 * n2(float2(p.x * 3 - u * 4, dp * 45))) * exp(-sq(p.x * .9)) + .22 * ss(.72, .95, n2(float2(p.x * 9 - u * 27, dp * 200)));
    }
    return c;
}

float4 back(float2 p) {
    Place = (PlaceNow.x + PlaceNow.y) / 2; Fume = 0; Front = 0;
    [branch] if (Smoke <= 0) return 0;
    float speed = Where == 0 || Where == 2 ? 1 : 2.7;
    // What the tyre throws up: smoke, water, dust or snow. It rolls back from where it meets the floor.
    float2 v = p - float2(-.02 + (Where ? Place : 0), GROUND);
    float reach = .25 + 1.5 * Smoke;
    float shape = ss(-.24 - .9 * Smoke * (Where ? .0 : ss(10, 17, t)), .14, v.x) * ss(reach, reach * .45, v.x) * ss(.20 + 1.15 * Smoke * saturate(.40 + v.x * 1.5), .0, v.y * .9 - .02);
    [branch] if (shape <= 0) return 0;
    float2 flow = float2(T * .62 * speed, T * .16);
    float2 wr = float2(n2(v * 2.6 - flow * .8 + 3), n2(v * 2.6 - flow * .8 + 17)) - .5;
    float n = fbm(v * float2(3.0, 3.6) - flow + wr * 1.3, 4), n_ = fbm(v * float2(3.0, 3.6) - flow + wr * 1.3 + float2(.16, .20), 3);
    float dense = ss(.62 - .42 * shape, .98 - .42 * shape, n + .18 * shape) * saturate(shape * 2.2) * saturate(Smoke * 1.5);
    float rel = (n - n_) * 3.4, lit = saturate(.34 + rel);
    float3 fume;
    if (Where == 0) {
        fume = float3(.030, .030, .045) + PINK * (.07 + .40 * saturate(.28 - rel + wr.x * .4)) * ss(.70, -.8, p.x) + BLUE * (.07 + .52 * saturate(.24 + rel)) * ss(-.5, .7, p.x) + WARM * .20 * saturate(rel + .1) * ss(-.2, .4, p.y);
        fume += float3(1.5, .40, .10) * exp(-dot(v * float2(1, 1.6), v * float2(1, 1.6)) * 60) * saturate((Rate - 8) / 10) * step(t, 17.6) * .7;
    } else if (Where == 1) fume = lerp(float3(.050, .060, .090), float3(.40, .44, .52), lit) + float3(.9, .05, .03) * Stop * .4 * exp(-sq((p.x - .6) * 2));
    else if (Where == 3) fume = lerp(float3(.16, .070, .036), float3(.95, .50, .20), lit) * (.55 + .6 * exp(-sq((p.x - .55) * 1.2)));
    else fume = lerp(float3(.070, .125, .17), float3(.66, .86, .94), lit) * .85 + float3(.0, .20, .10) * lit;
    Fume = float4(fume, dense * .85);

    // The other half of the cloud comes round in front, thinner.
    float front = ss(.55, .95, fbm(v * float2(2.3, 2.9) - flow * 1.25 + 9 + wr, 3) + .30 * shape) * saturate(shape * 1.8) * saturate(Smoke * 1.2) * ss(.55, -.05, v.y);
    Front = front * .80;
    return 0;
}

float4 paint(float2 p, float k) {
    Spin = lerp(SpinNow.x, SpinNow.y, k); Place = lerp(PlaceNow.x, PlaceNow.y, k);
    float2 q = p - float2(Place, Lift), m = q - float2(-.06, GROUND + .328);
    q = turn(q - float2(.4, 0), -Lift * (Where == 3 ? 1.1 : 0)) + float2(.4, 0);
    bool ahead = m.x < -1.3; if (ahead) m.x += 2.56;
    float tail = .60 - .10 * sq((q.y + .02) / .30) - .05 * ss(.10, .30, q.y);
    float sill = lerp(-.235, -.205, ss(.3, .6, q.x));
    float arch = length(m - float2(0, .010)) - .372;
    float in_ = Place > -2.6 && Place < 2.8 ? cut(max(max(q.x - tail, sill - q.y), -arch), W * 1.2) : 0;
    float3 c = 0; [branch] if (in_ < 1) c = Where == 0 ? garage(p) : Where == 1 ? street(p) : Where == 2 ? shop(p) : Where == 3 ? track(p) : frost(p);
    c = lerp(c, Fume.rgb, Fume.a);

    // The car: dark paint that lives from what it mirrors. Its tail is at the right.
    [branch] if (Place > -2.6 && Place < 2.8) {
        // Round over the wheel, falling away to the tail and under a crease.
        float crease = .120 + .030 * q.x;
        float bulge = exp(-sq((length(m) - .40) / .07));
        float3 n3_ = float3(.25 * ss(.25, .58, q.x) * 3 - .15 + .5 * bulge * m.x / .40, (q.y - crease) * 2.1 + .35 * bulge * saturate(m.y / .4 + .2) - .34 * ss(crease + .012, crease - .03, q.y), .8);
        n3_ = normalize(n3_);
        float3 paint_ = float3(.010, .007, .022) + neon(n3_) * float3(.34, .30, .42);
        paint_ += BLUE * .55 * exp(-sq((q.x * .55 + q.y * 1.1 - .50 + .06 * sin(T * .4)) / .045)) + PINK * .40 * exp(-sq((q.x * .7 + q.y * .5 + .52 + .05 * sin(T * .31)) / .06));
        paint_ += .30 * WARM * exp(-sq((q.y - crease - .006) / .008)) * ss(.58, .3, q.x);
        // Lamps pass over it in the street; mud and snow cling to it elsewhere.
        if (Where == 1) paint_ += WARM * .75 * exp(-sq((q.x + .25 * q.y - lerp(-1.5, 1.5, frac(u * 1.15 + .3))) / .16)) * (.35 + .65 * ss(crease - .05, crease + .2, q.y));
        if (Where == 3 || Where == 4) {
            float dirt = ss(.50, .25, n2(q * 13) * .8 + .45 * n2(q * 37) + 2.3 * (q.y + .12)) * ss(.0, .8, u * .08);
            paint_ = lerp(paint_, Where == 3 ? float3(.20, .105, .050) : float3(.42, .56, .64), dirt * .8);
        }
        paint_ *= 1 - .75 * ss(.018, .0, arch);
        // The gap of the door, the diffuser, and the lights at the back.
        paint_ *= 1 - .7 * ss(.006, .002, abs(q.x + .62 - .10 * q.y));
        paint_ = lerp(paint_, float3(.008, .008, .010) + .02 * BLUE, ss(-.140, -.150, q.y));
        float lamp = ss(.012, .004, abs(q.y - .185 + .05 * (q.x - .40))) * ss(.27, .31, q.x);
        paint_ += float3(5.2, .16, .09) * lamp * (.16 + .84 * Stop);
        c = lerp(c, paint_, in_);
        // The dark inside the wheel's house.
        c = lerp(c, float3(.003, .003, .005), cut(arch, W) * step(sill, q.y));
        c += float3(1.7, .05, .03) * (.10 + .9 * Stop) * exp(-length((q - float2(.50, .18)) * float2(.8, 1.5)) * 5.5) * .55;
        [branch] if (q.x > .30) {
        // Exhaust: a pipe with a blue flame when it barks.
        float2 e = q - float2(.455, -.212);
        c = lerp(c, float3(.10, .10, .12) + neon(float3(0, e.y / .024, .6)) * .4, cut(box(e, float2(.045, .020)) - .006, W));
        float bark = Bark;
        float2 fl = e - float2(.055, 0);
        float y = saturate(fl.x / (.10 + .16 * bark));
        float flame = bark * step(0, fl.x) * exp(-sq(fl.y / (.004 + .024 * sqrt(y) * (1 - y * .7)))) * (1 - y);
        c += flame * lerp(float3(.5, .9, 3.2), float3(3.2, 1.1, .2), y) * 1.6;
        }
        // The shadow under the car, then the wheel.
        c *= 1 - .8 * exp(-sq((p.y - GROUND + .010) / .020)) * ss(.34, .10, abs(m.x)) * (1 - 2.2 * min(Lift, .2));
        if (Where == 2) {
            // The jack, and what is left when the wheel is off: disc, caliper, hub.
            float2 j = p - float2(Place - .50, GROUND);
            float top = sill + Lift - GROUND;
            float jack = min(box(j - float2(0, .010), float2(.060, .010)), min(box(j - float2(0, top * .5), float2(.017, top * .5)), box(j - float2(0, top - .012), float2(.040, .012))));
            c = lerp(c, float3(.62, .045, .025) * (.4 + .6 * ss(-.02, .02, j.x + .01)), cut(jack, W) * ss(1.4, 2, u) * (1 - ss(23, 24, u)));
            if (Off > .01 && !ahead) {
                float r = length(m * float2(1.08, 1)), a = atan2(m.y, m.x);
                float3 st = float3(.20, .20, .22) * (.6 + 1.6 * pow(abs(cos(a + .5)), 10)) * (1 - .6 * ss(.35, .2, length(float2(frac(a / TAU * 16 + floor(r * 30) * .5) - .5, frac(r * 30) - .5))));
                c = lerp(c, st, cut(r - .196, W) * step(.05, r));
                c = lerp(c, float3(.75, .30, .010) * (.5 + .7 * saturate(m.y * 4 + .3)), cut(max(abs(r - .165) - .046, abs(a - 2.5) * r - .070), W));
                c = lerp(c, .16 + .15 * ss(-.03, .04, m.y), cut(r - .062, W));
                c = lerp(c, .42, cut(length(float2(r - .040, (abs(frac(a / TAU * 5) - .5) - 0) * r * TAU / 5)) - .0085, W));
            }
        }
        float off = ahead ? 0 : Off; float2 mw = m - float2(.86 * off + .22 * off * off, -Lift * ss(0, .22, off));
        Spin -= (.86 * off + .22 * off * off) / .33; if (ahead && Where == 0) Spin = Place / .33;
        // Turned in while it slides.
        float2 sw = mw - float2(0, Where == 3 && Lift > .03 ? -.022 : 0);
        float4 w = 0; [branch] if (dot(sw, sw) < .18) w = wheel(sw);
        if (off > .02) c *= 1 - .6 * exp(-sq((p.y - GROUND + .008) / .016)) * ss(.30, .06, abs(mw.x));
        c = lerp(c, w.rgb, w.a);
        [branch] if (Where == 2 && Gun.z > 0) {
            // The gun: it brings the nut, or takes it along.
            float on = Gun.z, work = Gun.w; float2 g = p - Gun.xy;
            float gun = min(box(g - float2(.085, .0), float2(.060, .034)) - .010, min(box(g - float2(.022, .0), float2(.020, .015)), box(turn(g - float2(.118, -.075), .18), float2(.019, .060)) - .006));
            float arm = min(seg(g, float2(.125, -.090), float2(.42, -.30)).x - lerp(.036, .060, saturate(g.x * 2.4)), length(g - float2(.118, -.080)) - .036);
            c = lerp(c, float3(.055, .10, .22) * (.45 + 1.1 * saturate(.5 + (g.y + .2 + .7 * (g.x - .27)) * 9)), cut(arm, W) * step(.01, on));
            c = lerp(c, float3(.030, .028, .026), cut(length(g - float2(.118, -.080)) - .034, W) * step(.01, on));
            c = lerp(c, lerp(float3(.70, .075, .030), float3(.10, .10, .11), step(g.x, .040)) * (.45 + 1.0 * saturate(.5 + g.y * 14)), cut(gun, W) * step(.01, on));
            c = lerp(c, float3(.95, .32, .012), cut(length(g - float2(.0, .0)) - .024, W) * step(.5, Nut) * on * step(8.7, u) + cut(length(g) - .024, W) * step(.5, Nut) * step(u, 8.7) * step(.01, on));
            c += work * float3(1.4, .9, .4) * .35 * exp(-dot(g, g) * 600) * (.5 + .5 * sin(T * 90));
        }
    }

    c = lerp(c, Fume.rgb * 1.15 + .02, Front);
    if (Where == 1) {
        // A sheet of water off the tread, and rain.
        float2 e = p - float2(Place + .02, GROUND);
        float a = atan2(e.y, e.x), r = length(e);
        float fan = ss(-.02, .10, a) * ss(1.15, .30, a) * ss(.05, .16, r) * ss(1.0, .25, r);
        c += fan * ss(.55, .90, n2(float2(a * 26, r * 7 - T * 11))) * float3(.42, .46, .55) * (.5 + .9 * saturate(Steer * 4 + Stop));
        float2 rn = turn(p, -.62) * float2(30, 2.0); rn.y += T * 6 + h11(floor(rn.x)) * 9;
        c += step(.60, h21(floor(rn))) * ss(.24, .0, abs(frac(rn.x) - .5)) * ss(.5, .0, abs(frac(rn.y) - .5)) * float3(.13, .14, .18);
    }
    if (Where == 4) {
        [loop] for (int l = 0; l < 2; l++) {
            float2 f = float2(p.x - u * (1.1 - .3 * l) , p.y + T * .16) * (8 + 4 * l) + l * 5, id = floor(f), e = f - id - .2 - .6 * h22(id);
            c += exp(-dot(e * float2(.5, 1), e * float2(.5, 1)) * 110) * step(.78, h21(id)) * float3(.30, .42, .48);
        }
    }

    // Bits of rubber and sparks off the floor; stones; chips of ice; drops.
    float hot = Hot;
    [branch] if (hot > 0 && abs(p.x - Place - .4) < 1.3) {
        [loop] for (int j = 0; j < 14; j++) {
            float2 a = Bit(j).xy, e = seg(p, a, Fly(j)); float life = Bit(j).z, id = Bit(j).w, on = step(GROUND - .03, a.y) * saturate(hot * 1.3);
            if (Where == 3) c = lerp(c, lerp(float3(.07, .035, .020), float3(.42, .20, .08), h11(id + 2)), cut(length(p - a) - (.006 + .013 * h11(id + 8)), W * 1.2) * on);
            else c += on * exp(-e.x * e.x * 24000) * (1 - life) * (Where == 0 ? float3(3.8, 1.35, .25) : Where == 1 ? float3(.6, .68, .8) : float3(.9, 1.3, 1.4));
        }
    }
    return float4(c * Dark, 1);
}
#include "frame.hlsli"
