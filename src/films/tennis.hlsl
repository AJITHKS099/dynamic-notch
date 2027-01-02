// Federer against Nadal, two and a half minutes: clay in Paris, grass in London, a rain break, the last game in the last
// light, two cups in the dark, and the bench on which both of them cried.
#define SPP 3
#define SOFT float2(.34, .11)
#include "common.hlsli"
#include "figures.hlsli"

static float t;
#define PARTS 6
#define Place PLACE // 0 clay, 1 grass, 2 rain, 3 dusk, 4 the ceremony, 5 the bench
#define Late K[0].z        // how late it has become
#define Dark K[0].w
#define CamNow K[1]
#define His K[2]           // his racket and the other's: the hand, and which way it points
#define Other K[3]
#define Ball K[4]
#define Rackets K[5].x
#define Rain K[5].y
#define Cup K[5].z
#define Silver K[5].w
#define Noise K[6].x
#define Board K[6].z
#define CupAt K[7].xy
#define FED 14
#define RAFA 25
#define BITS 40
static const float G = -.37;

float3 ground(float2 p, float top) {
    float d = top - p.y, far = .34 / (d + .30); float2 g = float2(p.x * far * 1.15, far); float3 c, line_ = .74; float n = n2(float2(p.x * 42, d * 120)) * .5 + .5 * n2(float2(p.x * 9, d * 30));
    if (Place == 0) { c = lerp(float3(.50, .165, .060), float3(.64, .24, .095), n) * (.95 + .12 * step(.5, frac(d * 9))); c = lerp(c, c * .72, ss(.55, .8, n2(float2(p.x * 7, d * 50 + 3)))); }
    else if (Place == 5) { c = lerp(float3(.018, .020, .030), float3(.030, .036, .055), n); }
    else { float st = step(.5, frac(g.x * 2.6)); c = lerp(float3(.070, .215, .040), float3(.100, .285, .055), st) * (.75 + .45 * n); c = lerp(c, float3(.33, .29, .13) * (.7 + .5 * n), ss(.16, .0, abs(abs(p.x) - .62 + .1 * d)) * ss(.02, .08, d) * ss(.40, .65, n2(float2(p.x * 11, d * 40))) * .8); }
    // Its lines: along both sides, across at the ends, and the boxes.
    float x = abs(p.x), end_ = .80 + .5 * (d - .11), mid_ = .42 + .25 * (d - .11);
    float ln = min(max(min(abs(d - .034), abs(d - .196)), x - end_), min(max(abs(x - end_), max(.034 - d, d - .196)), min(max(abs(x - mid_), max(.050 - d, d - .176)), max(abs(d - .108), x - mid_)))); if (Place != 2) c = lerp(c, line_, ss(W * .85, W * .15, ln - .0015) * .72);
    if (Place == 2) { float2 v = float2(p.x, d); float wv = .012 * sin(p.x * 9 + T * .8) + .010 * sin(p.x * 23 - T * 1.1); c = lerp(float3(.060, .13, .11), float3(.11, .21, .18), saturate(.5 + 30 * (sin((p.x + .01) * 9 + T * .8) - sin(p.x * 9 + T * .8)) * .1 + .5 * step(.5, frac(p.x * 1.7 + d)))) + float3(.30, .36, .40) * .35 * ss(.55, .9, n2(float2(p.x * 13, d * 90 + T * .3))) ; c += float3(.5, .55, .6) * .5 * ss(.90, .99, n2(float2(p.x * 60, d * 170) + floor(T * 13) * 3.1)); }
    return c;
}
float3 court(float2 p) {
    float top = G + .205; float2 b = beyond(1.9); float3 sun = float3(1.0, .93, .78), air_ = float3(.24, .28, .34), c;
    if (Place == 2) { sun = float3(.17, .18, .20); air_ = float3(.20, .215, .245); } else if (Place == 3) { sun = lerp(float3(.95, .50, .24), float3(.05, .06, .10), Late); air_ = lerp(float3(.20, .17, .21), float3(.055, .065, .11), Late); } else if (Place == 1) { sun *= 1 - Late * .35; } else if (Place == 4) { sun = float3(.06, .07, .11); air_ = float3(.045, .052, .09); } else if (Place == 5) { sun = float3(.05, .06, .09); air_ = float3(.03, .035, .06); }
    // The sky over the roof, the roof, and everybody under it.
    c = Place == 2 ? float3(.16, .175, .205) * (.7 + .6 * fbm(float2(b.x * 1.5 + T * .04, b.y * 4), 3)) : Place == 3 ? lerp(lerp(float3(.85, .36, .17), float3(.16, .13, .28), ss(.25, .50, b.y)), float3(.018, .026, .070), Late) : Place == 4 ? float3(.008, .012, .035) : Place == 5 ? .006 : lerp(float3(.46, .62, .74), float3(.11, .31, .60), ss(.28, .52, b.y));
    if (Place == 4 || Place == 3) c += Late * stars(b * 12, .2, .07);
    float3 in_ = float3(.035, .040, .050) * (air_ * 2 + sun * .3); float lamp = (Place == 5 ? .16 : .20) + .95 * dot(sun, .33) * ss(.30, -.1, b.y + .25 * sin(b.x * .9 + 1)) + dot(air_, .33); in_ += folk(float2(b.x * 32, b.y * 27), Place * 3, Noise, Place == 0 ? float3(.72, .60, .40) : float3(.50, .54, .62), Place == 0 ? float3(.80, .78, .72) : float3(.62, .60, .56), .5) * lamp * .60; in_ *= 1 - .5 * step(.93, frac(b.x * .9)); 
    c = lerp(c, in_, cut(b.y - .36 - .03 * b.x * b.x * .2, W * 2)); float roof = abs(b.y - .385) - .030; c = lerp(c, (Place == 0 ? float3(.52, .50, .46) : float3(.030, .095, .050)) * (air_ + sun * .7), cut(roof, W * 2) * (Place != 5));
    // The wall behind the court, with names on it; lights if it is a hall.
    float wl = p.y - top; float3 wall = Place == 0 ? float3(.022, .15, .085) : Place == 5 ? float3(.018, .050, .17) : float3(.018, .085, .035); wall *= (air_ * 1.3 + sun * .8) * (.85 + .3 * n2(p * float2(60, 20)) * (Place == 1 || Place == 3)) * (Place == 5 ? 5 : 1); float n_ = floor(p.x / .62), u = frac(p.x / .62) - .5; wall = lerp(wall, (Place == 5 ? float3(.55, .75, 1.3) : .62) * (Place == 5 ? 1 : (air_ + sun * .6)), step(.42, h21(float2(floor(u * 30), n_ * 7 + floor((wl - .05) * 90)))) * step(abs(u), .26) * step(abs(wl - .065), .016) * .8);
    c = lerp(c, wall, cut(max(-wl, wl - .125), W));
    if (Place == 5) [loop] for (int s = 0; s < 3; s++) { float2 o = float2((s - 1) * .62, .56), d = p - o; float a = atan2(d.x, -d.y) - (s - 1) * -.38; c += float3(.45, .65, 1.2) * .30 * exp(-sq(a / .15)) * exp(-length(d) * .8); }
    // Who sits up there and counts, and the score.
    float2 q = p - float2(.0, top + .005); float ch = min(max(abs(abs(q.x) - .038 - .05 * (.20 - q.y)) - .005, max(-q.y, q.y - .20)), box(q - float2(0, .205), float2(.042, .008))); if (Place < 5) { c = lerp(c, float3(.035, .11, .055) * (air_ * 2 + sun), cut(ch, W)); float who = min(seg(q, float2(0, .225), float2(0, .275)).x - .024, length(q - float2(0, .318)) - .020); c = lerp(c, lerp(float3(.05, .07, .16), float3(.80, .52, .38), step(.300, q.y)) * (air_ * 1.4 + sun * .7), cut(who, W)); }
    float2 sb = (beyond(1.9) - float2(.52, .30)) / .030; if (Place > 0 && Place < 5 && abs(sb.x) < 5 && abs(sb.y) < 2.4) { float bd = box(sb, float2(3.6, 1.7)) - .15; c = lerp(c, float3(.008, .016, .012), cut(bd, W / .030)); int a = Board > .1 ? 7 : Place == 1 ? (t < 42 ? 4 : 6) : 7, e = Board > .6 ? 9 : Place == 1 ? (t < 42 ? 6 : 4) : Place == 3 ? (t < 97 ? 8 : 9) : 7; float d = min(digit(sb + float2(1.6, 0), a), digit(sb - float2(1.6, 0), e)); c += float3(1.5, 1.05, .25) * (ss(.28, .12, d) + .15 * exp(-max(d, 0) * 4)); }
    float3 g = ground(p, top) * (air_ * 1.25 + sun * .72);
    if (Place == 5) g += float3(.25, .40, .9) * .30 * exp(-sq(p.x * 1.5)) * ss(-.02, .10, top - p.y) + float3(.3, .5, 1) * .10 * ss(.2, .0, abs(frac(p.x * 1.1) - .5)) * exp(-(top - p.y) * 9);
    [loop] for (int f = 0; f < 2; f++) { int k = f ? RAFA : FED; float2 o = Hip(k); g *= 1 - .55 * exp(-sq((p.x - o.x) / .085) - sq((p.y - G + .004) / .016)); g *= 1 - .32 * dot(sun, .33) * exp(-sq((p.x - o.x - .12 + .9 * (p.y - G)) / .06)) * ss(-.10, -.02, p.y - G) * step(p.y, G); }
    g *= 1 - .6 * exp(-sq((p.x - Ball.x) / .020) - sq((p.y - G + .002) / .007)) * ss(.6, .0, Ball.y - G); return lerp(c, g, cut(wl, W * 1.5));
}
void net(inout float3 c, float2 p, bool near_) {
    // From post to post it runs away from us.
    float2 q = p - float2(0, G - .035); float u = saturate(q.y / .235); float x = q.x - .020 * u; [branch] if (abs(x) > .06) return; float3 l = Fill * 1.3 + Key * .55;
    if (!near_) { float in_ = max(abs(x) - .0045, max(-q.y, q.y - .335)); float mesh = .45 + .4 * step(.5, frac(q.y * 46)); c = lerp(c, .06 * l, cut(in_, W) * mesh); c = lerp(c, .85 * l, cut(max(abs(x) - .0065, abs(q.y - .115 - .215 * ss(0, 1, 0)) - .012), W) * 0); }
    else { float in_ = max(abs(x) - .0060, max(-q.y, q.y - .125)); c = lerp(c, .05 * l, cut(in_, W) * (.55 + .4 * step(.5, frac(q.y * 70)))); c = lerp(c, .90 * l, cut(max(abs(x) - .0085, abs(q.y - .122) - .010), W)); }
}
void racket(inout float3 c, float2 p, float4 k, float3 col) {
    [branch] if (Rackets <= 0) return; float2 d = k.zw, q = p - k.xy; q = float2(dot(q, d), dot(q, float2(-d.y, d.x))) / .50; [branch] if (q.x < -.1 || q.x > .52 || abs(q.y) > .2) return; float px = W / .50; float2 h = (q - float2(.335, 0)) / float2(.125, .096); float r = length(h), ring = abs(r - 1) * .10 - .014, hand = seg(q, float2(-.03, 0), float2(.19, 0)).x - .012, th = seg(q, float2(.17, 0), float2(.235, .045)).x - .008; th = min(th, seg(q, float2(.17, 0), float2(.235, -.045)).x - .008);
    c = lerp(c, .85 * (Fill + Key * .6), cut((r - 1) * .10, px) * .34 * max(step(.66, frac(q.x * 46)), step(.66, frac(q.y * 46))) * Rackets); float e = min(ring, min(hand, th)); c = lerp(c, Line, cut(e - .007, px) * Rackets); c = lerp(c, lit(q.x < .15 ? .06 : col, normalize(float3(-.3, .5, .8))), cut(e, px) * Rackets);
}
void player(inout float3 c, float2 p, int f, bool rafa) {
    [branch] if (!near_by(p, f)) return;
    Wear w; float3 skin = rafa ? float3(.80, .47, .29) : float3(.90, .60, .43), tone = rafa ? float3(.050, .028, .018) : float3(.060, .036, .024), shirt = Place == 5 ? float3(.030, .075, .34) : Place == 0 ? (rafa ? float3(.20, .68, .24) : float3(.050, .17, .62)) : float3(.88, .88, .86);
    w.chest = shirt; w.belt = Place == 0 && !rafa ? .85 : Place == 5 ? float3(.02, .03, .10) : .86; w.sleeve = rafa ? skin : shirt; w.arm = skin; w.hand = skin; w.glove = .86; w.thigh = w.belt; w.shin = rafa && Place != 5 ? w.belt : skin; w.foot = .86; w.boot = rafa && Place != 5 ? .55 : .74; w.stout = rafa ? 1.08 : .96; if (rafa && Place != 5) w.foot = float3(.84, .82, .80);
    arm(c, p, f, w, true); leg(c, p, f, w, true); leg(c, p, f, w, false); torso(c, p, f, w); float z = Tall(f), k = Seen(f);
    // A bit of gold at his collar; bands at the other's wrists.
    if (!rafa && Place != 5) c = lerp(c, lit(float3(.85, .60, .18), float3(0, .3, .95)), cut(abs(length(p - Neck(f)) - .050 * z) - .006 * z, W) * k * cut(dot(p - Neck(f), Neck(f) - Hip(f)), W));
    float2 q = heading(p, f); float px = headpx(f); skull(c, p, f, skin, tone, .08, .85); float h = max(length((q - float2(-.08, .08)) * float2(.95, .92)) - 1.08, max(-(length((q - float2(.64, -.34)) * float2(1, .92)) - 1.0), -q.y - .20)); h = min(h, max(length((q - float2(-.62, -.32)) * float2(1, rafa ? .62 : .8)) - (rafa ? .46 : .40), q.x + .12)); h += .035 * sin(atan2(q.y, q.x) * 21);
    c = lerp(c, Line, cut(h - Pen / .112, px) * k * step(-1, q.y)); c = lerp(c, lit(tone, normalize(float3(q.x * .6 * Face(f), q.y * .7, .6))) + tone * .6, cut(h, px) * k); float bd = max(abs(q.y - .33 - .07 * q.x) - .085, length(q * float2(1, .93)) - 1.06); c = lerp(c, lit(Place == 5 ? shirt : rafa && Place == 0 ? float3(.95, .75, .1) : .90, bulge(float2(q.x * Face(f), q.y - .4) * .9)), cut(bd, px) * k);
    // Tears, on that last evening.
    if (Place == 5) { float u = frac(T * .55 + (rafa ? .5 : 0)); c += k * .9 * ss(.075, .02, length(q - float2(.42, -.12 - .75 * u))) * ss(1, .6, u) * float3(.6, .8, 1.2); }
    arm(c, p, f, w, false); float2 s = seg(p, lerp(K[f + 4].zw, K[f + 5].xy, .72), lerp(K[f + 4].zw, K[f + 5].xy, .88)); c = lerp(c, lit(Place == 0 && rafa ? float3(.95, .75, .1) : .9, float3(0, .3, .95)), cut(s.x - .037 * z, W) * k);
}

float4 paint(float2 p, float k) {
    t = K[0].x; HELD(CamNow, p)
    KeyFrom = float3(-.40, .68, .61); RimFrom = float2(.75, .65); Key = float3(.98, .88, .70); Fill = float3(.20, .23, .28); Rim = float3(.6, .6, .55) * .6;
    if (Place == 2) { Key = float3(.38, .40, .44); Fill = float3(.19, .205, .235); } else if (Place == 3) { Key = lerp(float3(1.0, .60, .36), float3(.36, .40, .55), Late); Fill = lerp(float3(.18, .155, .19), float3(.085, .095, .15), Late); Rim = lerp(float3(1.3, .7, .3), float3(.4, .5, .9), Late) * .7; } else if (Place >= 4) { Key = float3(.72, .78, .98); Fill = float3(.085, .095, .16); Rim = float3(.5, .7, 1.3) * .7; KeyFrom = float3(-.1, .80, .60); }
    float3 c = court(p);
    if (Place == 2) {
        // Two chairs, two umbrellas, and the whole world waits.
        [loop] for (int i = 0; i < 2; i++) { float2 q = p - float2(i ? .44 : -.44, G); q.x *= i ? -1 : 1; c = lerp(c, lit(float3(.10, .24, .14), float3(0, .4, .9)), cut(min(box(q - float2(0, .070), float2(.075, .010)), min(box(q - float2(-.075, .11), float2(.008, .11)), min(box(q - float2(-.060, .03), float2(.006, .035)), box(q - float2(.060, .03), float2(.006, .035))))), W)); }
    }
    if (Place == 5) { float2 q = p - float2(0, G); c = lerp(c, lit(float3(.16, .18, .24), float3(0, .5, .8)), cut(min(box(q - float2(0, .070), float2(.34, .012)), min(box(float2(abs(q.x) - .29, q.y - .03), float2(.010, .035)), box(q - float2(0, .155), float2(.34, .020)))), W)); }
    if (Place == 4) { float2 q = p - float2(0, G + .01); c = lerp(c, float3(.10, .020, .10) * (Fill * 2 + Key * .5), cut(max(abs(q.x) - .62 + .3 * q.y, max(-q.y - .05, q.y - .045)), W)); }
    if (Place < 4) net(c, p, false);
    player(c, p, RAFA, true); racket(c, p, Other, float3(1.0, .72, .05)); player(c, p, FED, false); racket(c, p, His, float3(.72, .05, .05));
    if (Place < 4) net(c, p, true);
    if (Place == 2) [loop] for (int i = 0; i < 2; i++) { float2 o = Head(i ? RAFA : FED) + float2(i ? -.02 : .02, .135 + .004 * sin(T * 1.7 + i)), q = (p - o) / .185; float u = max(length(q * float2(1, 1.5) - float2(0, -.55)) - 1.02, -.02 * cos(q.x * 14) - q.y - .04); float3 col = step(.5, frac(atan2(q.x, q.y + 1.4) * 4.6 + .25)) > .5 ? (i ? float3(.10, .35, .16) : float3(.30, .07, .34)) : .82; c = lerp(c, .14, cut(seg(p, o - float2(0, .20), o).x - .004, W)); c = lerp(c, Line, cut(u * .185 - .006, W)); c = lerp(c, lit(col, normalize(float3(q.x * .8, .7, .5))), cut(u * .185, W)); }
    // The ball, and the line it draws.
    { float2 s = seg(p, Ball.zw, Ball.xy); c += float3(.85, 1.0, .15) * .55 * ss(.0125 * s.y + W * .6, 0, s.x) * s.y * step(.002, length(Ball.zw - Ball.xy)); float r = length(p - Ball.xy); c = lerp(c, Line, cut(r - .0155, W)); c = lerp(c, lit(float3(.95, 1.15, .12), bulge((p - Ball.xy) / .0135)) + float3(.10, .13, .0), cut(r - .0135, W)); }
    [branch] if (Cup > 0) { float2 q = (p - CupAt) / .095; float gold = 1 - Silver; float d = min(length((q - float2(0, .35)) * float2(1, .9)) - .50, min(max(abs(q.x) - .12, abs(q.y + .25) - .22), max(abs(q.x) - .30, abs(q.y + .50) - .07))); d = min(d, abs(length((float2(abs(q.x), q.y) - float2(.55, .42))) - .20) - .05); d = min(d, length(q - float2(0, .95)) - .11); float3 m = lerp(float3(.74, .76, .80), float3(1.0, .70, .18), gold); float3 n = normalize(float3(q.x * 1.6, q.y * .6, .7)); c = lerp(c, Line, cut((d - .08) * .095, W) * Cup); c = lerp(c, lit(m, n) + m * (.20 + 1.4 * exp(-sq((q.x + q.y * .4 - 1.6 * sin(T * 1.7)) * 4))), cut(d * .095, W) * Cup); c += Cup * m * .22 * exp(-length(q) * 1.5); }
    int2 w = those(BITS, p.x);
    [loop] for (int n = w.x; n < w.y; n++) { float2 e = p - K[n].xy; float r = K[n].z, h = K[n].w; if (h < 1.5) { float d = dot(e, e) / (r * r); c = lerp(c, Place == 0 ? float3(.62, .28, .14) : float3(.55, .52, .40), ss(1, .0, d) * h * .8 * (.5 + .7 * n2(e * 60))); } else { float s0 = T * 4 + h * 7; e = turn(e, s0 * .6); e.y /= .2 + .8 * abs(cos(s0)); c = lerp(c, (h11(h) < .5 ? float3(.85, .87, .95) : float3(.95, .72, .2)) * (.35 + .6 * abs(cos(s0))), cut(box(e, float2(r, r * .62)), W) * .9); } }
    [branch] if (Rain > 0) c += Rain * rain(p, -.10) * float3(.22, .24, .28);
    c *= 1 - Dark; return float4(c, 1);
}
#include "frame.hlsli"
