// A national day, two and a half minutes, all of it in the colours of the country: jets, the great flag, balloons, a parade,
// two hundred drones, and a sky on fire.
#define SPP 3
#define SOFT float2(.34, .11)
#include "common.hlsli"
#include "figures.hlsli"
#include "party.hlsli"

static float t;
#define Dusk K[0].y
#define Night K[0].z
#define Dark K[0].w
#define CamNow K[1]
#define Raised K[1].w
#define Colour(i) K[2 + (i)].xyz
#define Jets K[5]
#define Heart K[6]
#define Parade K[7]
#define Drones K[8]
#define Shell(i) K[9 + (i)]
#define BITS 20
static const float G = -.345;
float3 col3(float u) { int i = (int)clamp(floor(u * 3), 0, 2); return K[2 + i].xyz; }

// Smoke in three stripes behind the formation, thinning out as it drifts.
void trails(inout float3 c, float2 p) {
    [branch] if (Jets.z > 0) { [loop] for (int i = 0; i < 5; i++) { float2 o = float2(Jets.x - abs(i - 2.) * .105, Jets.y + (i - 2) * .060), q = p - o; float y0 = .26 + .10 * ss(0, 1, saturate((p.x - Jets.x) * .2 + .6)) + (i - 2) * .060; float back = -q.x, w = .010 + .030 * (1 - exp(-max(back, 0) * 1.3)) + .004 * max(Jets.w - 8, 0); float yy = Jets.y + (i - 2) * .060 - .05 * sq(max(back, 0) * .35), n = fbm(float2(p.x * 5 + T * .10, p.y * 9 + i), 3); if (i % 2u == 0) { float a = ss(w, w * .1, abs(p.y - yy + .05 * (n - .5))) * step(.045, back) * ss(0, .1, back - .045) * Jets.z * saturate(.35 + n); c = lerp(c, K[2 + (i / 2)].xyz * .85 + .06, a * .82); }
        q /= .060; float d = max(abs(q.y) - .10 * (1 - q.x * .9), abs(q.x) - .95); d = min(d, max(abs(q.y) - .55 * saturate(.45 - q.x * .9), max(q.x - .35, -q.x - .45))); d = min(d, max(q.y - .42 * saturate(-q.x - .35) * 2, max(-q.y, abs(q.x + .7) - .22))); c = lerp(c, lit(float3(.34, .37, .42), normalize(float3(0, q.y * 3 + .3, .8))), cut(d * .060, W)); c += float3(1.4, .8, .3) * exp(-dot(q + float2(1.05, 0), q + float2(1.05, 0)) * 22); } }
    // Two others meet at its point and have drawn a heart.
    [branch] if (Heart.y > 0) { float2 q = (p - float2(0, .13)) / .30; float2 v = float2(abs(q.x), q.y + .55); float hd = v.x + v.y > 1 ? length(v - float2(.25, .75)) - .3535 : min(length(v - float2(0, 1)), length(v - .5 * max(v.x + v.y, 0))); float way = saturate(atan2(v.x, -(q.y - .05)) / PI), n = fbm(p * float2(8, 9) + T * .1, 3), done = Heart.x; way = 1 - way; float w = .030 + .012 * max(Heart.z - 7, 0) * .5; c = lerp(c, (q.x < 0 ? Colour(0) : Colour(2)) * .85 + .08, ss(w, w * .1, abs(hd) + .10 * (n - .5)) * step(way, done) * Heart.y * .85); [branch] if (done > 0 && done < 1) { [loop] for (int s = -1; s <= 1; s += 2) { float a = (1 - done) * PI; float2 o = float2(s * .245 * sin(a) * 1.25, .135 - .03 - cos(a) * .15 + .04 * sin(a)); c += float3(1.5, 1.3, 1) * exp(-dot(p - o, p - o) * 3500) * 0; } } }
}
// The cloth: three stripes that roll in the wind, light on their shoulders.
void banner(inout float3 c, float2 p, float2 o, float2 size, float seed, float a) {
    float2 q = (p - o) / size; [branch] if (a <= 0 || q.x < -.05 || q.x > 1.1 || abs(q.y) > .85) return; float w1 = sin(q.x * 6.5 - T * 4.2 + seed + q.y * .8), w2 = sin(q.x * 12 - T * 6.9 + seed * 2), am = ss(0, .35, q.x) * (.45 + .55 * q.x); float y = q.y + (.085 * w1 + .028 * w2) * am, x = q.x + .012 * w1; float d = max(abs(y) - .5, max(-x, x - 1)) * size.y; float sl = (cos(q.x * 6.5 - T * 4.2 + seed + q.y * .8) * .75 + cos(q.x * 12 - T * 6.9 + seed * 2) * .35) * am; float3 f = col3(.5 - y); f = lerp(f, float3(0, 0, 0), 0); float3 l = f * (Fill * 1.3 + Key * (.62 + .42 * sl)) + Key * .22 * pow(saturate(sl), 4); l *= .93 + .07 * step(.5, frac(y * 60 + x * 60)); c = lerp(c, Line, cut(d - .004, W) * a * .8); c = lerp(c, l, cut(d, W) * a);
}

float4 paint(float2 p, float k) {
    t = K[0].x; HELD(CamNow, p)
    float2 b = beyond(4); float3 day = lerp(float3(.36, .50, .62), float3(.040, .19, .50), ss(-.15, .5, b.y)), eve = lerp(lerp(float3(1.05, .42, .14), float3(.46, .15, .24), ss(-.2, .14, b.y)), float3(.075, .060, .20), ss(.05, .5, b.y)), ni = lerp(float3(.045, .055, .13), float3(.007, .011, .042), ss(-.2, .5, b.y)); float3 c = lerp(lerp(day, eve, Dusk), ni, Night), sun = lerp(lerp(float3(1.0, .94, .80), float3(1.05, .50, .24), Dusk), float3(.14, .16, .26), Night), air_ = lerp(lerp(float3(.28, .33, .39), float3(.26, .17, .22), Dusk), float3(.045, .052, .10), Night);
    float2 s = b - float2(-.40, lerp(.05 + .30 * ss(0, 40, t), -.05, Dusk)); c += (1 - Night) * float3(1.3, .85, .48) * (.24 * exp(-length(s) * 3.4) + 2 * cut(length(s) - .060, W * 2)); c += Night * stars(b * 12, .2, .07);
    float2 g = float2(b.x * 1.3 + T * .012, b.y * 4.4); float n = fbm(g, 4), n_ = fbm(g + float2(.12, .3), 3); c = lerp(c, lerp(air_, sun * .85 + air_ * .3, saturate(.45 + (n - n_) * 3.2)), ss(.52, .78, n) * .7 * (1 - .6 * Night));
    KeyFrom = float3(-.45, .62, .64); Key = sun * .95; Fill = air_; Rim = sun * .4;
    trails(c, p); [loop] for (int i = 0; i < 7; i++) c += rocket(p, Shell(i), K[2 + (int)fmod(Shell(i).w, 3)].xyz * 1.5 + .05);
    // Drones: every light knows its place. A globe, a bird, the flag.
    [branch] if (Drones.x > 0) { float2 q = (p - float2(Half > 1.3 ? .42 : .30, .15)) / .0200, id = floor(q), e = q - id - .5; float2 v = id / 11; float r = length(v); float3 m = float3(v, sqrt(saturate(1 - r * r))); float lon = atan2(m.x, m.z) + T * .5, lat = asin(clamp(m.y, -1, 1)); float globe = step(r, 1.0) * max(step(.90, r), max(step(.80, frac(lon / TAU * 10)), step(.78, frac(lat / PI * 6 + .1)))); float2 w = id / float2(15, 9); float fl = .55 * sin(T * 2.6); float bird = step(abs(w.y - abs(w.x) * fl * 1.1 * (1 - .35 * abs(w.x)) + .05) - .22 * (1 - abs(w.x)) - .04, 0) * step(abs(w.x), 1); float flag_ = step(abs(id.x + .5), 15) * step(abs(id.y + .5 - 1.2 * sin(id.x * .35 - T * 2.4)), 9); float on = lerp(lerp(globe, bird, step(h21(id), Drones.y)), flag_, step(h21(id + 3), Drones.z)); float3 cl = lerp(lerp(float3(.5, .8, 1.6), 1.3, Drones.y), col3(.5 - (id.y + .5 - 1.2 * sin(id.x * .35 - T * 2.4)) / 18) * 1.6, Drones.z); c += Drones.x * on * cl * (1.2 * exp(-dot(e, e) * 17) + .05); }
    // The town, its monument in the country's colours after dark.
    [loop] for (int j = 0; j < 2; j++) { float2 v = beyond(2.5 - .8 * j); float wd = .17 + .05 * j, x = v.x / wd + j * 2.7, m = floor(x), u = (x - m - .5) * wd, h = -.20 - .05 * j + .17 * sq(h11(m * 1.9 + j * 5)), d = max(v.y - h, abs(u) - wd * .48); float2 w = float2(u * 34, v.y * 26), id = floor(w); w = abs(w - id - .5); float3 wall = lerp(float3(.72, .62, .54), float3(.52, .58, .66), h11(m + 3)) * (air_ + sun * (.30 + .35 * ss(-.05, .05, -u))); wall = lerp(wall, lerp(wall * .45, float3(1.2, .78, .36), Night * step(.5, h21(id + m))), ss(.42, .25, w.x) * ss(.40, .22, w.y)); c = lerp(c, lerp(wall, air_, .42 - .22 * j), cut(d, W * 1.4)); }
    { float2 q = p - float2(.60, G + .02); float x = abs(q.x), d = max(x - .135, max(-q.y, q.y - .30)); d = max(d, -max(x - .060, max(q.y - .145 - sqrt(saturate(.0036 - x * x)), -q.y))); d = min(d, max(x - .150, abs(q.y - .305) - .012)); d = min(d, max(x - .145, abs(q.y - .255) - .008)); float3 st = float3(.78, .70, .58) * (air_ + sun * .62) * (.9 + .15 * step(.5, frac(q.y * 30))); st += Night * col3(saturate((q.x + .15) / .30)) * .75 * (.4 + .6 * ss(.32, .0, q.y)); c = lerp(c, st, cut(d, W)); }
    // Lawn, people with small flags, and the parade before them.
    float y = G + .06, d = y - p.y; c = lerp(c, lerp(float3(.12, .30, .075), float3(.17, .38, .10), n2(float2(p.x * 30, p.y * 90))) * (air_ + sun * .6), cut(-d, W)); float rd = max(abs(p.y - G + .025) - .050, -9); c = lerp(c, float3(.30, .30, .32) * (air_ + sun * .55), cut(rd, W));
    [loop] for (int row = 0; row < 2; row++) { float2 q = float2(p.x * 9.5 + row * .5, p.y - y + .004 + .034 * row); float id = floor(q.x), h = h11(id + 2 + row * 31), u = frac(q.x) - .5, jump = .012 * abs(sin(T * 5 + h * 20)) * (Parade.y + Raised); q.y -= jump + .012 * h; float bd = min(length(float2(u / 9.5, q.y - .060)) - .0200, max(length(float2(u / 9.5, (q.y - .012) * .8)) - .036, -q.y - .05)); c = lerp(c, Line, cut(bd - .004, W)); c = lerp(c, lit(length(float2(u / 9.5, q.y - .060)) < .0205 ? lerp(float3(.80, .52, .38), float3(.42, .24, .15), h11(id + 7)) : lerp(K[2 + (int)(h * 2.99)].xyz, .7, .15), normalize(float3(u * 2, .3, .8))), cut(bd, W)); float2 f = float2(u / 9.5 - .030, q.y - .090); f = turn(f, .35 * sin(T * 6 + h * 30)); c = lerp(c, .2, cut(max(abs(f.x) - .0016, abs(f.y) - .028), W) * step(.4, h)); float fb = max(abs(f.x - .018) - .017, abs(f.y - .016) - .012); c = lerp(c, col3(.5 - (f.y - .016) / .024) * (Fill + Key * .8), cut(fb, W) * step(.4, h)); }
    // A rail along the street, hung with cloth.
    { float e = p.y - G - .002, bow = .030 + .018 * (1 - sq(frac(p.x * 3.3) * 2 - 1)); c = lerp(c, .30 * (air_ + sun * .6), cut(abs(e) - .006, W)); c = lerp(c, K[2 + (int)fmod(abs(floor(p.x * 3.3)) , 3)].xyz * (air_ * .9 + sun * .6) * (.8 + .25 * sin(p.x * 90)), cut(max(e, -e - bow), W)); }
    // The great flag on its pole.
    { float2 o = float2(-.60, G + .03); c = lerp(c, lit(float3(.80, .80, .84), float3(-.4, .1, .9)), cut(max(abs(p.x - o.x) - .0075, max(o.y - p.y, p.y - o.y - .76)), W)); c = lerp(c, lit(float3(1.0, .75, .25), float3(-.3, .5, .8)), cut(length(p - o - float2(0, .775)) - .017, W)); banner(c, p, float2(o.x + .008, lerp(o.y + .16, o.y + .60, Raised)), float2(.52, .285), 0, 1); }
    // Drummers, dancers with ribbons, a float with a globe of light.
    [branch] if (Parade.y > 0) { float x = p.x + Parade.x, n0 = floor(x / .165), u = x - (n0 + .5) * .165; float2 q = float2(u, p.y - G + .045) / .165; float kind = fmod(abs(n0), 7), px = W / .165, a = Parade.y, st = T * 6 + n0;
        if (kind < 6) { q.y -= .03 * abs(sin(st)); float sw = .12 * sin(st); float legs = min(seg(q, float2(-.03, .40), float2(-.07 + sw, .05)).x, seg(q, float2(.03, .40), float2(.07 - sw, .05)).x) - .065, body = seg(q, float2(0, .48), float2(0, .80)).x - .135, hd = length(q - float2(0, 1.08)) - .135; float3 coat = K[2 + (int)fmod(kind, 3)].xyz; c = lerp(c, Line, cut(min(legs, min(body, hd)) - .035, px) * a); c = lerp(c, lit(.80, float3(0, .1, .95)), cut(legs, px) * a); c = lerp(c, lit(coat, bulge(float2(q.x * 4, 0))), cut(body, px) * a); c = lerp(c, lit(float3(.78, .50, .36), bulge((q - float2(0, 1.08)) * 5)), cut(hd, px) * a); float hat = max(abs(q.x) - .125, abs(q.y - 1.25) - .09); c = lerp(c, lit(coat * .8, float3(0, .3, .95)), cut(hat, px) * a);
            if (kind < 3) { float2 dr = (q - float2(.16, .58)) / float2(.20, .17); float dm = max(abs(dr.x), abs(dr.y)) - 1; c = lerp(c, lit(lerp(coat, .9, step(.55, abs(dr.y))), normalize(float3(dr.x, .1, .7))), cut(dm * .17, px) * a); [loop] for (int h = 0; h < 2; h++) c = lerp(c, .75, ss(px * 1.3, 0, seg(q, float2(.02, .78), float2(.22 + .1 * h, .78 + .14 * abs(sin(st * 2 + h * 1.6)))).x) * a); }
            else { float2 r = q - float2(.0, .95); float wv = .30 * sin(r.x * 7 - T * 8) * abs(r.x); c = lerp(c, lerp(coat, .95, .2) * (Fill + Key), cut(abs(r.y - .45 - wv + .3 * sq(r.x)) - .030, px) * step(abs(r.x), .95) * a); } }
    }
    int2 w2 = those(BITS, p.x); [loop] for (int m2 = w2.x; m2 < w2.y; m2++) { float2 o = K[m2].xy; float r = K[m2].z, h = K[m2].w; if (h < 9) paper(c, p, o, r, h * 7, K[2 + (int)h].xyz * (air_ + sun * .8) * 1.1); else { float2 e = (p - o) / r; [branch] if (dot(e, e) > 12) continue; float3 cl = K[2 + (int)(h - 10)].xyz; c = lerp(c, .7 * (Fill + Key * .5), ss(W * .9, 0, abs(e.x - .12 * sin(e.y * 3 + T * 3)) * r) * step(e.y, -1.1) * step(-3, e.y) * .7); float d = length(e * float2(1.12, 1 + .08 * step(e.y, 0))) - 1; c = lerp(c, Line, cut((d - .07) * r, W)); c = lerp(c, lit(cl, bulge(e * .95)) + .5 * Key * exp(-dot(e - float2(-.35, .42), e - float2(-.35, .42)) * 18), cut(d * r, W)); } }
    c *= 1 - Dark; return float4(c, 1);
}
#include "frame.hlsli"
