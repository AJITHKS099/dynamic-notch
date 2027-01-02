// A steam train on a long way round: by night through a snowy wood, over a viaduct and past a village, into the morning
// along a lake, by day through fields of wheat, over a canyon at sunset, and through the lights of a city.
#define SPP 3
#define SOFT float2(.34, .12)
#define BACK
#include "common.hlsli"

static const float LAP = 104, RAIL = -.262, Z = .93; // the way round, in strip heights
#define Way K[0].x
#define Dawn K[0].y
#define Day K[0].z
#define Eve K[0].w
#define lap K[1].x
#define Night K[1].y
#define Fire K[1].z
#define Pan K[1].w        // the eye wanders back along the carriages and forward again
#define Light K[2].xyz    // moon or sun, the sky's own light, and where the first comes from
#define Air K[3].xyz
#define To K[4].xyz
#define CamNow K[5]
#define SunAt K[6].xy
#define Falls K[6].z      // snow
// Once for a pixel: clouds, and the smoke of the engine, which are soft.
static float Clouds = 0; static float4 Smoke = 0;

void put(inout float4 c, float3 col, float k) { c = float4(lerp(c.rgb, col, k), max(c.a, k)); }
void wheel(inout float4 c, float2 q, float2 o, float r, float a) {
    float2 d = q - o;
    float l = length(d), in_ = cut(l - r, W);
    if (in_ <= 0) return;
    float2 t = turn(d, a);
    float n = r > .07 ? 7 : 5;
    float spoke = ss(.030, .012, abs(frac(atan2(t.y, t.x) / TAU * n) - .5) / n * TAU * l);
    float solid = max(max(ss(r * .70, r * .80, l), ss(r * .36, r * .26, l)), spoke);
    float up = saturate(.5 + d.y / r * .6);
    float3 w = lerp(float3(.003, .003, .005), float3(.46, .040, .022) * (Air * 1.3 + Light * (.25 + .5 * up)), solid);
    w = lerp(w, (Air + Light * (.3 + .6 * up)) * .55, ss(r * .84, r * .92, l));
    put(c, w, in_);
}
// Lit like a tube lying on its side; v from -1 below to 1 above.
float3 tube(float3 base, float v, float shine) {
    v = clamp(v, -1, 1);
    float nz = sqrt(1 - v * v);
    return base * (Air * (.9 + .9 * v) + Light * saturate(v * .80 + nz * .35)) + (Light + Air) * shine * exp(-sq((v - .58) / .20));
}
static const float3 BRASS = float3(.85, .48, .11), RED = float3(.36, .018, .014), BLACK = float3(.050, .052, .064);
// Snow lying on a roof: `d` above its top, `x` beyond its end.
void snowcap(inout float4 c, float d, float x) { put(c, Light * .50 + Air * 1.4, cut(max(abs(d) - .0080, x), W)); }

// Everything that rolls. `q` from the rail under the locomotive's middle; forward is right.
float4 train(float2 q, float fire) {
    float4 c = 0;
    float a = Way / .088 / Z;
    q.y -= .0024 * sin(Way * 21) * step(.1, q.y);
    [branch] if (q.x > -.415) {
        // Behind everything: the frame, and the guard at the front.
        put(c, BLACK * (Air + Light * .3), cut(box(q - float2(.01, .108), float2(.350, .030)), W));
        put(c, RED * (Air + Light * (.5 + .5 * ss(.4, .6, tri(q.x * 22 + q.y * 14)))) * 1.3, cut(max(q.y - .105, max(.008 - q.y, q.x - .372 - (.105 - q.y) * .85)), W) * step(.33, q.x));
        // Cab, with the fire's light inside and the driver at the window.
        put(c, RED * (Air * 1.6 + Light * (.25 + 1.4 * saturate(q.y - .12))) * 1.35, cut(box(q - float2(-.238, .258), float2(.112, .142)), W));
        float2 win = q - float2(-.235, .315);
        float3 glow = float3(2.1, .86, .20) * (.45 + .55 * fire) * (.6 + .8 * saturate(.5 - win.y * 8));
        float man = min(length(win - float2(.020, .004)) - .0195, seg(win, float2(.004, -.06), float2(.014, -.022)).x - .022);
        put(c, BRASS * (Air + Light * .6), cut(box(win, float2(.064, .050)) - .006, W));
        put(c, lerp(glow, float3(.04, .014, .010), cut(man, W)), cut(box(win, float2(.056, .042)) - .004, W));
        float roof = box(q - float2(-.240, .408 - .9 * sq(q.x + .240)), float2(.142, .010)) - .004;
        put(c, BLACK * (Air * 2 + Light * 2), cut(roof, W));
        snowcap(c, q.y - (.421 - .9 * sq(q.x + .240)), abs(q.x + .240) - .138);
        // The boiler with two bands, and the black smokebox.
        float v = (q.y - .226) / .080;
        put(c, tube(RED * 1.9, v, .55), cut(box(q - float2(.075, .226), float2(.205, .080)), W));
        put(c, tube(BRASS, v, .9), cut(abs(abs(q.x - .072) - .088) - .0068, W) * cut(abs(q.y - .226) - .080, W));
        put(c, tube(BLACK * 1.5, v * .96, .42), cut(box(q - float2(.312, .226), float2(.052, .082)) - .004, W));
        // Chimney, dome, sand dome.
        float fl = .026 + .013 * ss(.385, .440, q.y);
        put(c, tube(BLACK * 1.5, .3 - (q.x - .312) / fl, .42), cut(max(abs(q.x - .312) - fl, max(.300 - q.y, q.y - .444)), W));
        put(c, BRASS * (Air + Light * 1.1), cut(max(abs(q.x - .312) - .041, abs(q.y - .440) - .0085), W));
        float2 dm = (q - float2(.115, .298)) / float2(.045, .066);
        float3 dn = float3(dm, sqrt(saturate(1 - dot(dm, dm))));
        put(c, BRASS * (Air * 1.5 + Light * saturate(dot(dn, normalize(float3(To.x, .7, .6))))) * 1.1 + (Light + Air) * pow(saturate(dot(dn, normalize(float3(To.x * .7, .6, .75)))), 20) * 1.2, cut((length(dm) - 1) * .045, W) * step(.292, q.y));
        float2 sd = (q - float2(-.025, .298)) / float2(.034, .042);
        put(c, tube(RED * 1.9, sd.y, .5), cut((length(sd) - 1) * .034, W) * step(.292, q.y));
        // Wheels, the cylinder and the rods that join them.
        wheel(c, q, float2(.322, .046), .046, a * 1.9);
        [loop] for (int i = 0; i < 3; i++) wheel(c, q, float2(-.232 + .184 * i, .088), .087, a);
        put(c, tube(BLACK * 1.8, (q.y - .112) / .036, .35), cut(box(q - float2(.285, .112), float2(.046, .032)) - .004, W));
        float2 pin = .044 * float2(cos(a), -sin(a)), m = float2(-.048, .088) + pin;
        float cross_ = .195 + pin.x * .8;
        float3 steel = (Light * .55 + Air * 1.6 + fire * float3(.16, .055, .015)) * .8;
        put(c, steel, cut(box(q - m, float2(.184, .0075)) - .002, W));
        put(c, steel * 1.2, cut(seg(q, m + float2(.184, 0) * 0, float2(cross_, .112)).x - .0072, W) * .9);
        // The running board and the lamp.
        put(c, BRASS * (Air + Light * .8), cut(box(q - float2(.125, .150), float2(.235, .0052)), W));
        put(c, float3(2.8, 2.2, 1.3), cut(length(q - float2(.380, .250)) - .019, W));
        c.rgb += float3(1.5, .52, .10) * fire * exp(-dot((q - float2(-.135, .135)) * float2(1, 1.4), (q - float2(-.135, .135)) * float2(1, 1.4)) * 620) * c.a;
    } else if (q.x > -.755) {
        // The tender with its coal.
        float x = q.x + .590;
        put(c, float3(.014, .014, .018) + (Light * .30 + Air * .5) * ss(.5, .9, n2(q * 70)), cut(max(q.y - .272 - .046 * (1 - sq(x / .15)) - .014 * n2(float2(x * 50, 3)), abs(x) - .140), W) * step(.2, q.y));
        put(c, RED * 1.35 * (Air * 1.6 + Light * (.3 + 1.7 * saturate(q.y - .08))), cut(box(float2(x, q.y - .185), float2(.150, .088)) - .004, W));
        put(c, BRASS * (Air + Light * .7), cut(abs(box(float2(x, q.y - .188), float2(.122, .056))) - .0042, W));
        put(c, BLACK * (Air + Light * .4), cut(box(float2(x, q.y - .082), float2(.150, .014)), W));
        [loop] for (int i = 0; i < 2; i++) wheel(c, q, float2(-.590 + (i ? .082 : -.082), .050), .050, a * 1.75);
    } else {
        float n = floor(-(q.x + .775) / .94), x = -(q.x + .775) - n * .94 - .455; // from a carriage's middle, backward
        put(c, BLACK * (Air + Light * .3), cut(box(float2(x, q.y - .078), float2(.435, .016)), W));
        float3 green = float3(.018, .062, .060);
        float3 col = green * (Air * 2 + Light * (.35 + 2.0 * saturate(q.y - .08)));
        col = lerp(col, BRASS * (Air + Light * .6), max(cut(abs(q.y - .168) - .0046, W), cut(abs(q.y - .290) - .0040, W)));
        float at = (x + .44) / .176, wn = floor(at), wx = (at - wn - .5) * .176, who = h21(float2(wn, n + 3));
        float3 in3 = float3(2.0, 1.02, .32) * (.40 + .8 * ss(.18, .285, q.y)) * (.88 + .12 * n1(T * 3 + wn));
        float2 f = float2(wx + .024 * (who - .5) + .003 * sin(T * .7 + wn * 2), q.y - .222);
        float person = min(length(f) - .0185, seg(f, float2(0, -.06), float2(0, -.026)).x - .026);
        in3 = lerp(in3, in3 * float3(.09, .06, .08), cut(person, W) * step(.45, who));
        col = lerp(col, BRASS * (Air + Light * .5), cut(box(float2(wx, q.y - .230), float2(.056, .042)) - .010, W));
        col = lerp(col, in3, cut(box(float2(wx, q.y - .230), float2(.050, .036)) - .008, W));
        put(c, col, cut(box(float2(x, q.y - .192), float2(.440, .112)) - .004, W));
        float top = .322 - .14 * sq(x);
        put(c, BLACK * (Air * 2 + Light * 1.5), cut(box(float2(x, q.y - top), float2(.446, .016)) - .005, W));
        snowcap(c, q.y - top - .016, abs(x) - .442);
        [loop] for (int i = 0; i < 4; i++) wheel(c, float2(x, q.y), float2((i < 2 ? -1 : 1) * .310 + ((i & 1) ? .058 : -.058), .046), .046, -a * 1.9);
    }
    return c;
}

float ridge(float x) { return n1(x) * .58 + n1(x * 2.3 + 3) * .27 + n1(x * 5.1 + 8) * .15; }

// Zones of the way: 1 inside, and how it is there.
float zone(float w, float a, float b, float e) { return ss(a - e, a + e, w) * (1 - ss(b - e, b + e, w)); }

// Houses by the thousand: one row of a city, dark with lit windows.
void towers(inout float3 c, float2 p, float x, float cell, float low, float high, float3 dark, float lit, float seed) {
    float n = floor(x / cell), r = h11(n * 1.7 + seed), fx = x - (n + .5) * cell;
    float top = RAIL + low + (high - low) * r * r, w = cell * (.34 + .15 * h11(n + seed + 5));
    float spire = step(.78, r) * max(0, 1 - abs(fx) / .007) * .07;
    float in_ = cut(max(abs(fx) - w, p.y - top - spire), W);
    if (in_ <= 0) return;
    float2 g = float2(fx / .0235, (p.y - RAIL) / .030), id = floor(g); g -= id + .5;
    float on = step(.52, h21(id + n * 7 + seed)) * step(abs(fx), w - .008) * step(p.y, top - .012);
    float3 col = dark * (1 + .8 * saturate(.5 - fx / w)) + on * ss(.36, .24, max(abs(g.x), abs(g.y))) * lit * (h21(id + n + seed) > .75 ? float3(.55, .85, 1.5) : float3(1.7, .95, .36));
    if (spire > 0 && p.y > top) col = float3(1.8, .1, .08) * step(.5, frac(T * .6 + r * 3));
    c = lerp(c, col, in_);
}

float4 back(float2 p) {
    Clouds = 0; Smoke = 0; p = CamNow.xy + p / CamNow.z;
    float w0 = frac((p.x + Way) / LAP) * LAP, fire = Fire;
    if (w0 > 42.3 && w0 < 61 && p.y < RAIL - .05) p.y = RAIL - .05 + (RAIL - .05 - p.y) * 1.25;
    [branch] if (Day + Eve + Dawn > 0 && p.y > RAIL + .12) Clouds = fbm(float2(p.x * 1.4 + Way * .02, p.y * 4.5), 3);
    float2 q = (p - float2(.37 + Pan, RAIL)) / Z;
    // The smoke, standing in the air it was left in, rolling as it spreads.
    float back = .312 - q.x;
    [branch] if (back > -.06 && q.y > .36) {
        float age = max(back, 0) / .50, beat = .5 + .5 * cos((T * 3.2 - max(back, 0) * 5.2) * TAU);
        float mid = .470 + .175 * (1 - exp(-age * 1.9)) + .030 * sin(back * 7 + T * .7) * saturate(age), wide = .030 + .110 * (1 - exp(-age * 1.25));
        float2 f = float2((q.x + T * .46) * 6.0, q.y * 7.5 - T * .10);
        float n = fbm(f, 4), m = fbm(f + To.xy * .32, 3);
        float d = sqrt(sq((q.y - mid) / wide) + sq(min(back + .01, 0) / .030));
        float dense = ss(1.05, .25, d * (1.62 - 1.35 * n)) * ss(3.6, .5, age) * (1 - .45 * beat * exp(-age * 1.1));
        float lit = saturate(.45 + (n - m) * 3.2 + .35 * (q.y - mid) / wide);
        float3 s = Air * 1.5 + Light * (.06 + .62 * lit) + fire * float3(1.6, .52, .10) * exp(-age * 7) * .9;
        Smoke = float4(s, dense * .93);
    }
    return 0;
}

float4 paint(float2 p, float k) {
    float night = Night, fire = Fire;
    HELD(CamNow, p)
    // Along the lake everything stands on its head below the shore.
    float w0 = frac((p.x + Way) / LAP) * LAP;
    float lake = ss(42.2, 42.8, w0 + .15 * sin(p.y * 50)) * ss(61, 60.4, w0);
    const float SHORE = RAIL - .050;
    bool mirror = lake > .5 && p.y < SHORE;
    if (mirror) {
        float deep = SHORE - p.y;
        p.y = SHORE + deep * 1.25;
        p.x += (n2(float2(p.x * 6 + T * .3, deep * 70 - T * 1.2)) - .5) * (.012 + .22 * deep);
    }
    // Which country lies behind the train here, and how far into each.
    float there = frac((Way + p.x) / LAP) * LAP;
    float fields = zone(there, 62, 76, .8), canyon = zone(there, 77, 89, .6), town = zone(there, 90, 100.5, .7);
    float winter = 1 - zone(there, 61, 100.5, .8);
    bool via = w0 > 13.2 && w0 < 24.6, steel = w0 > 79.2 && w0 < 87.2;
    float2 q = (p - float2(.37 + Pan, RAIL)) / Z;
    float4 tr = 0; [branch] if (q.y > -.02 && q.y < .47 && q.x < .48) tr = train(q, fire);
    float3 c = 0;
    [branch] if (tr.a < 1) {

    // The sky, its stars, moon and sun.
    float h = p.y - RAIL;
    float3 sky = lerp(float3(.028, .048, .100), float3(.004, .009, .030), ss(.1, .70, h));
    sky = lerp(sky, lerp(float3(.105, .060, .075), float3(.008, .010, .030), ss(.05, .60, h)), town * night);
    float3 morn = lerp(float3(1.05, .40, .11), float3(.40, .125, .15), ss(.06, .34, h));
    morn = lerp(morn, float3(.055, .055, .15), ss(.24, .74, h));
    float3 noon = lerp(float3(.34, .36, .32), float3(.050, .135, .255), ss(.02, .62, h));
    float3 even = lerp(float3(1.15, .33, .060), float3(.42, .085, .120), ss(.05, .32, h));
    even = lerp(even, float3(.060, .030, .115), ss(.24, .72, h));
    sky = night * sky + Dawn * morn + Day * noon + Eve * even;
    c = sky;
    c += stars(float2(p.x + Way * .004, p.y) * 11, .20, .070) * float3(.9, .95, 1.1) * night * (1 - town * .8);
    float2 mo = p - float2(-.50, .285);
    float moon = length(mo);
    c += night * (float3(.26, .33, .46) * .42 * exp(-moon * 6) + cut(moon - .064, W * 1.2) * float3(1.0, .97, .86) * (moon < .07 ? 1 - .45 * ss(.42, .62, fbm(mo * 24 + 3, 2)) : 1));
    float2 su = p - SunAt;
    float sun = saturate(Dawn + Eve);
    c += (sun + Day * .35) * (lerp(float3(1.3, .48, .12), float3(1.5, .42, .08), Eve) * .55 * exp(-length(su) * 3.4) + cut(length(su) - .070, W * 2) * float3(3, 1.7, .6));
    float cl = Clouds;
    c = lerp(c, sky * .7 + Light * .22, ss(.50, .74, cl) * ss(.12, .40, h) * (Day * .8 + Eve * .6 + Dawn * .3));

    // Mountains under snow, two ranges, each slower than the nearer one; round hills over the fields.
    [branch] if (canyon + town < 1) [loop] for (int i = 0; i < 2; i++) {
        float x = (p.x + Way * (.030 + .055 * i)) * (1.25 + .5 * i) + 3 + i * 17;
        float r = ridge(x), top = RAIL + (i ? .10 + .36 * r : .16 + .62 * r * sqrt(r));
        float flat_ = saturate(fields + canyon + town);
        top = lerp(top, RAIL + (i ? .13 + .070 * sin(x * 1.3) : .22 + .060 * sin(x * .9 + 2)), flat_);
        [branch] if (p.y > top + W * 1.3) continue;
        float3 rock = (night * float3(.016, .026, .058) + Dawn * float3(.085, .050, .095) + Day * float3(.05, .07, .10) + Eve * float3(.10, .04, .07)) * (1 - i * .35);
        // Light lies on the slopes that face it, in facets.
        float2 f = float2(x * 3.5, p.y * 7 + x * 2.2);
        float face = ss(-.05, .05, (ridge(x + .05) - r) * (To.x > 0 ? -1 : 1) + .16 * (n2(f) - .5));
        float snow = ss(.30, .52, (p.y - RAIL) * (i ? 1.1 : .9) + .38 * n2(float2(x * 9, p.y * 16)) - (i ? .10 : .0));
        float3 m3 = lerp(rock, Light * (.07 + .30 * face) + Air * .55, snow * (i ? .6 : 1));
        // Patchwork of meadows and crops.
        float2 pt = float2(x * 5 + p.y * 9, p.y * 21 - x * 1.5); float pc = h21(floor(pt) + i * 9);
        float3 crop = pc < .35 ? float3(.20, .33, .085) : pc < .6 ? float3(.50, .40, .10) : pc < .8 ? float3(.13, .24, .075) : float3(.40, .27, .085);
        m3 = lerp(m3, crop * (Air * 1.3 + Light * .55) * (.85 + .25 * n2(pt * 9)), flat_);
        m3 = lerp(m3, sky, .22 - .1 * i + .15 * flat_);
        c = lerp(c, m3, cut(p.y - top, W * 1.3) * (1 - canyon) * (1 - town));
    }
    // Mist in the valley.
    c = lerp(c, night * float3(.040, .062, .120) + Dawn * float3(.55, .25, .17) + Day * float3(.24, .26, .26) + Eve * float3(.50, .17, .11), (.55 - .35 * Day) * exp(-sq((h - .02) * 8)) * (.4 + .8 * n2(float2(p.x * 2 + Way * .1, p.y * 7))) * (1 - town));

    // Fields of wheat with windmills, bales and a few trees.
    [branch] if (fields > .01) {
        float x = p.x + Way * .30;
        float top = RAIL + .205 + .035 * sin(x * 1.9) + .010 * sin(x * 5.3);
        float g = cut(p.y - top, W * 1.3) * fields, dd = top - p.y;
        float wind = n2(float2(x * 7 - T * .7, dd * 15));
        float3 wheat = lerp(float3(.50, .33, .075), float3(.86, .62, .18), wind) * (Air * 1.3 + Light * .62) * (.85 + .2 * sin((x * 16 + dd * 90)));
        // Mills: a white tower, a dark cap, four sails that turn.
        float cell = 1.15, n = floor(x / cell), r = h11(n + 3);
        float2 q = float2(x - (n + .5 + .25 * (r - .5)) * cell, p.y - RAIL - .19) / 1.55;
        float tw = cut(max(abs(q.x) - lerp(.040, .024, saturate(q.y / .22)), max(-q.y, q.y - .215)), W) * fields;
        c = lerp(c, float3(.62, .58, .50) * (Air * 1.5 + Light * saturate(.45 + q.x * 12 * sign(To.x))), tw);
        c = lerp(c, float3(.085, .030, .022) + Light * .05, cut(length((q - float2(0, .218)) * float2(1, 1.25)) - .030, W) * step(.208, q.y) * fields);
        float2 s = turn(q - float2(0, .212), T * .85 + r * 5);
        s = abs(s.x) > abs(s.y) ? s : float2(s.y, -s.x); s.y *= sign(s.x); s.x = abs(s.x);
        float sail = max(abs(s.y - .012) - .0135, max(.030 - s.x, s.x - .152));
        c = lerp(c, float3(.55, .48, .38) * (Air * 1.5 + Light * .7) * (.75 + .25 * step(.5, frac(s.x * 42))), cut(sail, W) * fields * .95);
        c = lerp(c, float3(.06, .035, .02), cut(max(abs(s.y) - .0032, s.x - .155), W) * fields);
        c = lerp(c, wheat, g);
        // Bales of straw, and poplars along a lane.
        float2 b = float2((frac(x / .47 + .2) - .5) * .47, p.y - RAIL - .062 - .020 * h11(floor(x / .47 + .2)));
        float bl = length(b * float2(1, 1.1)) - .030;
        c = lerp(c, lerp(float3(.55, .37, .10), float3(.95, .70, .25), saturate(.5 + dot(b, To.xy) * 18)) * (Air + Light * .7) * (.85 + .15 * sin(length(b) * 420)), cut(bl, W) * fields * step(.35, h11(floor(x / .47 + .2) + 4)));
        float2 po = float2((frac(x / .215) - .5) * .215, p.y - RAIL - .10);
        float pr = h11(floor(x / .215) + 8), pop = length(po * float2(1, .235) - float2(.004 * sin(T * 1.3 + pr * 9) * po.y * 9, .022)) - .0215;
        c = lerp(c, lerp(float3(.030, .075, .026), float3(.15, .24, .060), saturate(.5 + po.x * To.x * 30)) * (Air + Light * .8) * (.7 + .6 * n2(po * 70)), cut(pop, W) * fields * step(.66, pr));
    }
    // Red tablelands.
    [branch] if (canyon > .01) {
        [loop] for (int i = 0; i < 2; i++) {
            float x = p.x + Way * (.08 + .13 * i) + i * 3.3, cell = .95 - .25 * i, n = floor(x / cell), r = h11(n * 2.3 + i * 7);
            float fx = abs(x - (n + .5) * cell), wide = cell * (.24 + .16 * r), hi = (.46 + .26 * r) * (1 - .22 * i);
            // Steep cliffs over a slope of rubble.
            float top = RAIL + .03 + max(hi * ss(wide + .035, wide, fx + .010 * n2(float2(x * 30, p.y * 30))), (hi * .45) * ss(wide + .24, wide, fx));
            float band = frac((p.y + .010 * sin(x * 9)) * 17);
            float3 rk = lerp(float3(.46, .115, .045), float3(.70, .27, .11), ss(.3, .6, band)) * (.75 + .4 * n2(float2(x * 40, p.y * 9)));
            float side = (x - (n + .5) * cell) * sign(To.x) / cell;
            rk *= Air * 1.5 + Light * saturate(.45 + side * 1.6) * .85;
            c = lerp(c, lerp(rk, sky, .34 - .22 * i), cut(p.y - top, W * 1.3) * canyon);
        }
        // A cactus or two.
        float x = p.x + Way * .55, n = floor(x / .8);
        float2 q = float2(x - (n + .5 + .5 * (h11(n) - .5)) * .8, p.y - RAIL);
        float ca = min(seg(q, 0, float2(0, .17)).x - .0135, min(seg(q, float2(0, .075), float2(.040, .080)).x, seg(q, float2(.040, .080), float2(.040, .125)).x) - .0095);
        ca = min(ca, min(seg(q, float2(0, .055), float2(-.034, .060)).x, seg(q, float2(-.034, .060), float2(-.034, .095)).x) - .0085);
        c = lerp(c, float3(.020, .040, .022) + Light * .12 * ss(.0, -.012, q.x), cut(ca, W) * canyon * step(.3, h11(n + 5)));
    }
    // The city, three rows deep, with its lights in the mist.
    [branch] if (town > .01) {
        float3 before = c;
        towers(c, p, p.x + Way * .05, .120, .18, .62, float3(.026, .026, .045), .32, 3);
        towers(c, p, p.x + Way * .11 + 4, .165, .10, .46, float3(.016, .016, .030), .62, 11);
        towers(c, p, p.x + Way * .26 + 9, .230, .05, .27, float3(.010, .010, .019), 1.0, 23);
        // Neon signs on some roofs, a street of cars between them.
        float x = p.x + Way * .26 + 9, n = floor(x / .69);
        float2 q = float2(x - (n + .5) * .69, p.y - RAIL - .175);
        float3 hue = h11(n) < .4 ? float3(1.9, .15, .45) : h11(n) < .7 ? float3(.15, 1.3, 1.5) : float3(1.7, 1.0, .1);
        float sg = abs(box(q, float2(.060, .021)) - .004);
        c += hue * (exp(-sg * 300) * .9 + exp(-max(box(q, float2(.06, .02)), 0) * 22) * .10 + ss(.007, .003, abs(q.y)) * step(abs(q.x), .046) * step(.3, frac(q.x * 46))) * step(.25, frac(T * .7 + h11(n + 2)) + .2);
        c = lerp(before, c, town);
    }

    // The wood, thinning out toward the viaduct, the village and the lake.
    [loop] for (int j = 0; j < 2; j++) {
        float pace = .24 + .26 * j, x = p.x + Way * pace, cell = .150 + .07 * j;
        float wood = (1 - ss(11, 13, there) * (1 - ss(25, 27, there)) - ss(28, 30, there) * (1 - ss(39, 41, there)) * .9 - .72 * ss(43, 44, there) * (1 - ss(60, 61.5, there))) * winter;
        [branch] if (wood > 0 && p.y < RAIL + .80) [loop] for (int i = -1; i <= 1; i++) {
            float id = floor(x / cell) + i, r = h11(id + j * 51.3);
            if (r > wood) continue;
            float hi = (.34 + .26 * h11(id * 3.1 + j)) * (1 + .28 * j);
            float2 q = (float2(x - (id + .3 + .4 * r) * cell, p.y - RAIL + .012)) / hi;
            if (abs(q.x) > .3 || q.y > 1.05 || q.y < 0) continue;
            float tier = frac(q.y * 5.5 + .2), w = (1 - q.y) * .25 * (.62 + .55 * (1 - tier));
            float snow = ss(.75, .10, tier) * (.20 + .9 * n2(q * 21 + id)) * ss(1.2, .1, abs(q.x) / max(w, .001));
            float side = saturate(.5 + sign(To.x) * q.x * 4);
            float3 col = float3(.004, .012, .018) * (1 + Dawn) + (Light * (.10 + .34 * side) + Air) * snow * (.55 + .30 * j);
            c = lerp(c, lerp(col, c, .22 * (1 - j)), cut(abs(q.x) - w, W / hi * 1.2));
        }
    }
    // The village: gabled houses with lights on, and a church.
    [branch] if (lap > 20 && lap < 50 && p.y < RAIL + .75) {
        float x = p.x + Way * .5 - 17.0;
        [loop] for (int i = -1; i <= 1; i++) {
            float id = clamp(floor(x / .33) + i, -4, 5), r = h11(id + 2.2);
            float2 q = float2(x - (id + .5) * .33, p.y - RAIL);
            float w = .100 + .036 * r, wall = .27 + .06 * r, slope = wall + .125 * (1 - abs(q.x) / (w + .02));
            c = lerp(c, float3(.050, .036, .042) * (.7 + .6 * r) + Light * .030, cut(max(abs(q.x) - w, q.y - wall), W));
            float2 g = float2(q.x / .078 + .5, (q.y - .030) / .085), gi = floor(g);
            g -= gi + .5;
            float on = step(.38, h21(gi + id * 7));
            c = lerp(c, float3(1.9, .92, .25), cut(max(abs(g.x) * .078 - .0165, abs(g.y) * .085 - .0210), W) * on * step(abs(q.x), w - .018) * step(q.y, wall - .02));
            c = lerp(c, (Light * .55 + Air * 1.2) * (.72 + .3 * (q.x * To.x > 0 ? 1 : -.8)), cut(q.y - slope, W) * step(wall - .004, q.y) * step(abs(q.x), w + .02));
            if (abs(id - 1) < .1) {
                float2 t = q - float2(-w - .05, 0);
                c = lerp(c, float3(.060, .048, .052) + Light * .06 * step(t.x, 0), cut(max(abs(t.x) - .040, t.y - .46), W));
                c = lerp(c, Light * .42 + Air, cut(t.y - .46 - .20 * (1 - abs(t.x) / .050), W) * step(.46, t.y) * step(abs(t.x), .050));
                c = lerp(c, float3(2.2, 1.15, .35), cut(length((t - float2(0, .395)) * float2(1, .7)) - .0165, W));
            }
            float2 s = q - float2(w * .45, slope);
            c += .16 * (Light + Air) * exp(-sq((s.x + s.y * .5 - .02 * sin(s.y * 24 - T * 1.5)) / (.010 + .13 * s.y))) * ss(0, .03, s.y) * ss(.26, .03, s.y) * step(.4, r);
        }
    }

    // The bank the rails lie on, the viaduct, or the steel bridge over the canyon.
    float deck = RAIL - .004, deepy = deck - p.y;
    if (via) {
        float x = (w0 - 13.2) / .57, f = (frac(x) - .5) * .57;
        float arch = length(float2(f, max(.150 - deepy, 0) * 1.5)) - .225;
        // Far below the river, with the moon on it.
        float3 val = lerp(float3(.006, .012, .028), float3(.020, .036, .075), ss(.05, .24, deepy));
        val += float3(.60, .72, .95) * ss(.55, .9, n2(float2((p.x + Way * .2) * 15, p.y * 80 - T * .6))) * exp(-sq((p.x + .50) * 2.6)) * ss(.10, .2, deepy);
        val = lerp(val, float3(.040, .060, .115), .55 * exp(-sq((deepy - .10) * 16)) * n2(float2(p.x * 3 + Way * .5, 2)));
        c = lerp(c, val, cut(p.y - deck, W));
        float2 b = float2(w0 * 15 + .5 * fmod(floor(deepy * 26), 2), deepy * 26);
        float stone = .72 + .5 * h21(floor(b));
        float3 s3 = float3(.42, .38, .37) * stone * (Air * 1.5 + Light * (.34 + .55 * ss(.05, 0, deepy)));
        float lip = ss(.030, .008, arch) * step(0, arch);
        s3 = lerp(s3, float3(.5, .46, .44) * (Air * 1.5 + Light * .75), lip);
        c = lerp(c, float3(.02, .022, .03) * 1.0, cut(arch, W) * ss(-.075, -.045, arch) * step(f, 0) * step(p.y, deck));
        c = lerp(c, s3, cut(p.y - deck, W) * (1 - cut(arch, W)));
        c = lerp(c, Light * .50 + Air, cut(abs(deepy - .006) - .009, W));
    } else if (steel) {
        float x = (w0 - 79.2) / .50, f = (frac(x) - .5) * .50;
        // The gorge, a river of evening light at its bottom.
        float3 val = lerp(float3(.16, .040, .035), float3(.055, .018, .030), ss(.0, .22, deepy)) * (.7 + .5 * n2(float2((p.x + Way * .3) * 9, p.y * 22)));
        val = lerp(val, float3(1.1, .38, .10) * (.45 + .5 * n2(float2((p.x + Way * .3) * 14, p.y * 90 - T * .7))), ss(.165, .185, deepy));
        c = lerp(c, val, cut(p.y - deck, W));
        float leg = abs(f) - .030 - .10 * deepy, l = f / (.030 + .10 * deepy), v = frac(deepy / .085), cr = abs(abs(l) - abs(v * 2 - 1));
        float tr = max(cut(abs(abs(f) - .028 - .10 * deepy) - .0060, W), max(cut((cr - .16) * .030, W) * step(abs(l), 1), cut(abs(v - .5) * .085 - .040, W) * 0));
        tr = max(tr, step(abs(l), 1) * ss(.10, .04, min(v, 1 - v)));
        float gi = deepy < .050 ? max(cut(abs(deepy - .045) - .006, W), ss(.20, .08, abs(tri(w0 * 11) - deepy / .045))) : 0;
        float3 iron = float3(.11, .035, .024) + Light * .26 * ss(.3, -.6, l * -To.x);
        c = lerp(c, iron, max(tr * step(.0, deepy), gi * step(0, deepy)));
        c = lerp(c, iron * 1.6, cut(abs(deepy - .006) - .009, W));
    } else if (!mirror) {
        float xw = p.x + Way, deep = deepy;
        // Drifts of snow, closer ones going by faster; grass, sand or the lit stone of the city.
        float drift = n1(xw * 1.7 + deep * 3) * .6 + .4 * n1(xw * 4.1 - deep * 9);
        float3 snow = Light * (.050 + .20 * ss(.3, .9, drift) * ss(.24, .0, deep) + .10 * ss(.02, 0, deep)) + Air * (.7 + .5 * drift);
        float gr = n2(float2(xw * 34, deep * 70));
        float3 grass = lerp(float3(.10, .17, .040), float3(.30, .33, .085), gr) * (Air * 1.2 + Light * .55);
        float pop = step(.90, h21(floor(float2(xw * 24, deep * 52)))) * ss(.45, .2, length(frac(float2(xw * 24, deep * 52)) - .5));
        grass = lerp(grass, (h21(floor(float2(xw * 24, deep * 52)) + 3) > .5 ? float3(.95, .10, .05) : float3(.95, .80, .25)) * (Air + Light * .6), pop);
        float3 sand = lerp(float3(.33, .115, .050), float3(.60, .25, .105), drift) * (Air * 1.4 + Light * .45);
        float3 wall = float3(.055, .050, .060) * (.7 + .5 * step(.06, frac(xw * 3.1)) * step(.12, frac(deep * 14)));
        float lampx = (frac(xw / .9) - .5) * .9;
        wall += float3(1.3, .72, .26) * .42 * exp(-sq(lampx * 5.5)) * exp(-deep * 9);
        float3 g3 = lerp(lerp(lerp(snow, grass, fields), sand, canyon), wall, town);
        c = lerp(c, g3, cut(p.y - deck, W));
        c = lerp(c, float3(.016, .013, .015) + Light * .02, cut(abs(deep - .012) - .008, W) * (.6 + .25 * sin(xw * 80)));
    }
    if (!mirror) c = lerp(c, Light * .50 + Air, cut(abs(p.y - RAIL + .002) - .0035, W));

    // Light thrown out of the windows and by the fire onto the snow.
    if (!via && !steel) c += (1 - Day * .9) * ss(.0, -.03, q.y) * exp(q.y * 10) * (float3(1.3, .60, .17) * .14 * step(q.x, -.775) * (.55 + .45 * cos((q.x + .775 - .015) * TAU / .176)) + fire * float3(1.5, .5, .1) * .42 * exp(-sq((q.x + .13) * 8)));
    // The beam of its lamp.
    float2 b = q - float2(.390, .250);
    c += float3(1.05, .82, .46) * step(0, b.x) * exp(-sq((b.y + .07 * b.x) / (.012 + .17 * b.x))) * exp(-b.x * 2.2) * .55;

    }
    c = lerp(c, tr.rgb, tr.a);
    c += float3(1.5, 1.1, .55) * .50 * exp(-dot(q - float2(.390, .250), q - float2(.390, .250)) * 300);

    c = lerp(c, Smoke.rgb, Smoke.a);
    // Steam let off at the cylinder.
    float2 st = q - float2(.30, .060);
    [branch] if (abs(st.x + .18) < .24 && abs(st.y) < .13) c += (Light * .5 + Air) * 1.1 * exp(-sq((st.y + .01) / .045)) * ss(.05, -.05, st.x) * ss(-.40, -.02, st.x) * ss(.40, .8, fbm(float2(st.x * 8 + T * 4, st.y * 14), 2)) * (.5 + .5 * sin(T * 3.2 * PI));

    // Snow falling in the wood.
    float snowing = Falls;
    [branch] if (snowing > 0) {
        [loop] for (int l = 0; l < 2; l++) {
            float2 f = float2(p.x + Way * (1.15 - .3 * l) + .05 * sin(T + p.y * 5 + l), p.y + T * (.26 - .06 * l)) * (7 + 4 * l) + l * 13.1;
            float2 i = floor(f), g = f - i - .2 - .6 * h22(i);
            c += snowing * exp(-dot(g * float2(.7, 1), g * float2(.7, 1)) * (l ? 90 : 120)) * step(.80, h21(i + 3)) * (Light * .9 + .1) * (1 - .3 * l);
        }
    }
    // A station in the city: lamps, a roof on columns, people who wait.
    [branch] if (town > .01 && !mirror) {
        float xw = (frac((p.x + Way) / .9) - .5) * .9, st = zone(w0, 93.5, 97.5, .05);
        float2 l = float2(xw, p.y - RAIL);
        c += town * float3(1.6, .95, .42) * (1 - st) * (.9 * exp(-dot(l - float2(0, .255), l - float2(0, .255)) * 2200) + .16 * exp(-length(l - float2(0, .255)) * 13));
        c = lerp(c, float3(.014, .012, .016), town * (1 - st) * cut(max(abs(l.x) - .0045, max(-.06 - l.y, l.y - .245)), W));
    }
    if (mirror) c = c * float3(.55, .60, .70) + lerp(float3(.003, .006, .014), float3(.03, .014, .02), Dawn);
    return float4(c, 1);
}
#include "frame.hlsli"
