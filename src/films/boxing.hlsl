// Ali against Frazier, two and a half minutes: the ring in New York, a butterfly and a bee, the left hook of the fifteenth
// round, the corners, the heat of Manila, photographs, a towel, an embrace, and gloves on a nail.
#define SPP 3
#define SOFT float2(.34, .11)
#include "common.hlsli"
#include "figures.hlsli"

static float t;
#define PARTS 6
#define Place PLACE
#define Dark K[0].z
#define Out K[0].w         // at the end the lights go out one by one
#define CamNow K[1]
#define Snap K[1].w
#define Slow K[2].x
#define Mic K[3].x
#define Towel K[3].yz
#define Folded K[3].w
#define Round K[4].x
#define Count K[4].y
#define Wings K[5]
#define Bee K[6]
#define Blow(i) K[8 + (i)]
#define ALI 14
#define FRAZIER 25
#define THIRD 36
#define BITS 50
static const float G = -.36;

float3 hall(float2 p) {
    float2 b = beyond(2.2); bool hot = Place == 3; float3 c = hot ? float3(.085, .042, .020) : float3(.010, .012, .024);
    // Thousands in the dark, smoke over them, and lamps on a frame.
    [branch] if (b.y < .30) { float3 f = folk(float2(b.x * 31, b.y * 26), 3, .35 + Slow, hot ? float3(.62, .50, .34) : float3(.34, .36, .44), hot ? float3(.66, .30, .16) : float3(.45, .40, .38), .5); c += f * (hot ? float3(.34, .22, .13) : float3(.10, .11, .16)) * ss(.30, -.05, b.y) * (1 - .8 * Out); }
    float sm = fbm(float2(b.x * 1.5 + T * .03, b.y * 2.6 - T * .05), 4); c += (hot ? float3(.34, .16, .060) : float3(.055, .070, .125)) * sm * ss(-.4, .5, b.y) * (1 - .7 * Out);
    [loop] for (int i = 0; i < 5; i++) { float on = 1 - ss(.16 * i, .16 * i + .10, Out - .02); if (i == 2) on = max(on, 1 - ss(.97, 1, Out) * .2); float2 o = float2((i - 2) * (Half > 1.3 ? .62 : .36), .47), d = p - o; float a = d.x / max(-d.y + .06, .01); c += on * (hot ? float3(1.2, .78, .42) : float3(.80, .88, 1.15)) * (.16 * exp(-sq(a / .34)) * exp(d.y * .9) * step(d.y, .03) * (.6 + .8 * sm) + 1.5 * exp(-dot(d, d) * 900) + .9 * ss(.006, .0, abs(d.y)) * ss(.085, .07, abs(d.x))); }
    c = lerp(c, .012, cut(min(abs(p.y - .495) - .012, max(abs(frac(p.x * 6 + p.y * 9) - .5) * .09 - .006, abs(p.y - .475) - .03)), W) * .9);
    // The canvas, and the light that falls on it.
    float top = G + .135, d = top - p.y; [branch] if (d > -W) { float lit_ = (.55 * exp(-sq(p.x * .75)) + .30) * (1 - .55 * Out); float3 cv = (hot ? float3(.60, .50, .36) : float3(.50, .56, .66)) * lit_ * (.85 + .25 * n2(float2(p.x * 13, d * 60))); cv *= 1 - .35 * ss(.45, .8, n2(float2(p.x * 5 + 3, d * 21))); float2 g = float2(p.x / (d + .35), .35 / (d + .35)); cv = lerp(cv, (hot ? float3(.55, .06, .04) : float3(.06, .14, .42)) * lit_, ss(.02, .0, abs(length((g - float2(0, .80)) * float2(1, 1.9)) - .42) - .03) * .55);
        [loop] for (int f = 0; f < 3; f++) { int k = f == 0 ? ALI : f == 1 ? FRAZIER : THIRD; float2 o = Hip(k); float w = Seen(k); cv *= 1 - .55 * w * exp(-sq((p.x - o.x) / .10) - sq((p.y - G + .004) / .018)); cv *= 1 - .25 * w * (exp(-sq((p.x - o.x - .16 - .9 * (G - p.y)) / .07)) + exp(-sq((p.x - o.x + .16 + .9 * (G - p.y)) / .07))) * step(p.y, G + .02); }
        c = lerp(c, cv, cut(-d, W * 1.5)); float ap = d - .205; c = lerp(c, (hot ? float3(.30, .05, .03) : float3(.05, .06, .20)) * (.7 + .5 * step(.5, frac(p.x * 2))), cut(-ap, W)); }
    return c;
}
// Posts and ropes: those behind, and those before them.
void ropes(inout float3 c, float2 p, bool near_) {
    float x0 = Half > 1.3 ? .92 : .80; [loop] for (int i = 0; i < 3; i++) { float y = near_ ? G + .10 + .145 * i : G + .245 + .105 * i, sag = near_ ? .010 : .004; if (near_) y -= .135; y -= sag * (1 - sq(p.x / x0)) + (near_ ? 0 : .025 * exp(-sq((p.x + .54) * 9)) * ss(82.4, 83, t) * ss(94, 93, t)); float d = max(abs(p.y - y) - (near_ ? .0072 : .0048), abs(p.x) - x0); float3 col = i == 0 ? float3(.10, .20, .75) : i == 1 ? .85 : float3(.80, .06, .05); c = lerp(c, lit(col * (near_ ? .75 : 1), float3(0, clamp((p.y - y) * 120, -.9, .9), .6)) * (1 - .6 * Out), cut(d, W) * (near_ ? .88 : 1)); }
    float2 q = float2(abs(p.x) - x0, p.y - G); float po = near_ ? max(abs(q.x) - .018, max(-q.y - .20, q.y - .33)) : max(abs(q.x) - .014, max(.10 - q.y, q.y - .50)); c = lerp(c, lit(float3(.30, .31, .34), float3(clamp(q.x * 50, -.8, .8), .1, .6)), cut(po, W)); float pad = max(abs(q.x + .004) - .026, abs(q.y - (near_ ? .15 : .36)) - (near_ ? .17 : .12)); c = lerp(c, lit(p.x < 0 ? float3(.78, .05, .04) : float3(.06, .14, .62), float3(clamp(q.x * 34, -.8, .8), .1, .6)) * (1 - .6 * Out), cut(pad, W));
}
void fighter(inout float3 c, float2 p, int f, bool ali) {
    [branch] if (!near_by(p, f)) return;
    Wear w; float3 skin = ali ? float3(.50, .27, .145) : float3(.30, .150, .085), tone = float3(.016, .012, .012); bool hot = Place >= 3 && Place < 5; w.chest = skin; w.belt = ali ? float3(.030, .030, .036) : hot ? float3(.05, .11, .38) : float3(.62, .45, .09); w.sleeve = skin; w.arm = skin; w.hand = ali ? float3(.78, .030, .028) : float3(.50, .020, .030); w.glove = .74; w.thigh = ali ? float3(.86, .85, .82) : hot ? float3(.10, .19, .52) : float3(.055, .34, .12); w.shin = skin; w.foot = ali ? .84 : float3(.05, .05, .06); w.boot = .55; w.stout = ali ? 1.04 : 1.14;
    float z = Tall(f), k = Seen(f); arm(c, p, f, w, true); knob(c, p, Hand2(f), .060 * z, w.hand * .75, Pen * z, k); leg(c, p, f, w, true); leg(c, p, f, w, false); torso(c, p, f, w);
    // The muscles of his chest, and the shine of sweat on them.
    float2 up = normalize(Neck(f) - Hip(f) + 1e-6), e = p - lerp(Hip(f), Neck(f), .62), v = float2(dot(e, float2(up.y, -up.x)) * Face(f), dot(e, up)) / z; c *= 1 - .40 * k * cut(max(abs(v.x) - .085, abs(v.y) - .10), W / z) * max(ss(.012, .004, abs(v.y + .020 + .9 * sq(v.x - .03))), ss(.010, .004, abs(v.x - .030)) * step(v.y, -.01) * .7); c += k * (Key + Rim) * (hot ? .30 : .16) * skin * 2 * exp(-sq((v.x + .035) / .016) - sq((v.y - .035) / .030));
    float2 q = heading(p, f); float px = headpx(f); skull(c, p, f, skin, tone, ali ? .12 : .26, hot ? .62 : .85); float h = max(length((q - float2(-.06, .10)) * float2(.98, .92)) - (ali ? 1.07 : 1.05), max(-(length((q - float2(.66, -.34)) * float2(1, .92)) - .97), -q.y - .22)); h += .020 * sin(atan2(q.y, q.x) * 31); c = lerp(c, Line, cut(h - Pen / .112, px) * k * step(-.4, q.y)); c = lerp(c, lit(tone, normalize(float3(q.x * .6 * Face(f), q.y * .7, .6))) + tone * 1.2, cut(h, px) * k);
    if (!ali) { float bd = max(length((q - float2(.36, -.44)) * float2(.9, 1)) - .70, max(q.y + .36 - .2 * abs(q.x - .5), -(length(q - float2(.64, -.56)) - .15))); c = lerp(c, tone * (Fill + Key) * 1.6, cut(bd, px) * k * .85); }
    arm(c, p, f, w, false); knob(c, p, Hand(f), .066 * z, w.hand, Pen * z, k); c = lerp(c, .85 * (Fill + Key * .6), cut(seg(p, lerp(K[f + 4].zw, K[f + 5].xy, .62), lerp(K[f + 4].zw, K[f + 5].xy, .70)).x - .034 * z, W) * k);
    // Robes, until the fight begins.
    [branch] if (t < 7.4) { float a = k * (1 - ss(6.4, 7.4, t)); float2 s = seg(p, Hip(f) - float2(0, .12 * z), Neck(f) - float2(0, .03 * z)); float d = s.x - lerp(.115, .095, s.y) * z; c = lerp(c, Line, cut(d - Pen * z, W) * a); c = lerp(c, lit(ali ? .84 : float3(.06, .30, .13), bulge((p - lerp(Hip(f) - float2(0, .12 * z), Neck(f) - float2(0, .03 * z), s.y)) / (.115 * z))) * (.85 + .2 * sin(p.x * 130)), cut(d, W) * a); }
}
void third(inout float3 c, float2 p) {
    [branch] if (!near_by(p, THIRD)) return; Wear w; float3 skin = float3(.82, .54, .40); bool help = More(THIRD) > 1.5; w.chest = help ? float3(.78, .76, .72) : float3(.52, .66, .82); w.belt = .03; w.sleeve = w.chest; w.arm = help ? skin : w.chest; w.hand = skin; w.glove = .8; w.thigh = float3(.035, .035, .045); w.shin = w.thigh; w.foot = .03; w.boot = .85; w.stout = 1; arm(c, p, THIRD, w, true); leg(c, p, THIRD, w, true); leg(c, p, THIRD, w, false); torso(c, p, THIRD, w); skull(c, p, THIRD, skin, .1, 0, .8); float2 q = heading(p, THIRD); float h = max(length((q - float2(-.10, .10)) * float2(.97, .95)) - 1.05, max(-(length((q - float2(.60, -.30)) * float2(1, .9)) - 1.02), -q.y - .2)); c = lerp(c, lit(help ? .30 : .07, float3(0, .5, .8)), cut(h, headpx(THIRD)) * Seen(THIRD));
    if (!help) { float2 b = (p - Neck(THIRD) + float2(0, .008)) / Tall(THIRD); c = lerp(c, .01, cut(max(abs(b.y) - .012 - .25 * abs(b.x), abs(b.x) - .038), W / Tall(THIRD))); } arm(c, p, THIRD, w, false); if (help) { float2 b = (p - Hand(THIRD)) / .05; c = lerp(c, lit(float3(.85, .75, .25), bulge(b * .8)), cut((length(b * float2(1, .8)) - .7) * .05, W)); }
}
// Night flowers, and the two of them as what he said they are.
float3 garden(float2 p) {
    float3 c = lerp(float3(.020, .052, .085), float3(.008, .012, .045), ss(-.3, .5, p.y)) + stars(p * 11, .15, .07) * .6; float m = length(p - float2(.34, .26)); c += float3(.75, .80, .95) * (cut(m - .085, W * 2) * (1 - .3 * ss(.4, .6, fbm(p * 21, 2))) + .22 * exp(-m * 4.5));
    // Ropes that have become vines.
    [loop] for (int r = 0; r < 3; r++) { float y = -.02 - .125 * r + .030 * sin(p.x * 3.1 + r * 2 + T * .3); float d = abs(p.y - y) - .0065; c = lerp(c, float3(.030, .17, .075), cut(d, W)); float x = p.x * 5.1 + r * 1.7, n = floor(x), h = h11(n + r * 13); float2 q = float2((x - n - .5) / 5.1, p.y - y - .012); q = turn(q, .5 * (h - .5) + .12 * sin(T * .9 + n)); float a = atan2(q.y, q.x), R = length(q), open = ss(0, 3.4, t - 34.9 - h * 2.4); float pe = (.028 + .018 * h) * open * (.72 + .36 * abs(cos(a * 2.5))); float3 f = h < .33 ? float3(.95, .20, .34) : h < .66 ? float3(.95, .80, .88) : float3(.42, .30, 1.0); c = lerp(c, f * (.35 + .75 * R / max(pe, .001)), cut(R - pe, W) * step(.28, h11(n * 3 + r))); c = lerp(c, float3(1.2, .8, .15), cut(R - .009 * open, W) * step(.28, h11(n * 3 + r))); float2 l = q - float2(.045, -.006); c = lerp(c, float3(.045, .26, .10), cut(max(abs(l.y) - .014 * (1 - sq(l.x / .034)), abs(l.x) - .034), W)); }
    // The butterfly: wings like his robe, white with a red edge.
    float2 q = turn(p - Wings.xy, -clamp(.35 * cos(Wings.z), -.4, .4)) / .235; float fl = lerp(.30, 1, Wings.w); [branch] if (dot(q, q) < 3) { float2 w = float2(abs(q.x) / fl, q.y); float2 u = turn(w - float2(.05, .05), -.62), v = turn(w - float2(.05, -.03), .55); float fw = length((u - float2(.48, 0)) / float2(.50, .27)) - 1, hw = length((v - float2(.33, 0)) / float2(.35, .24)) - 1; fw *= .27; hw *= .24; float d = min(fw, hw); float3 wing = lerp(.92, float3(.85, .05, .05), ss(-.075, -.045, d)); wing = lerp(wing, .03, ss(.012, .0, abs(d + .085)) + ss(-.018, -.006, d)); wing = lerp(wing, float3(.10, .25, .90), ss(.065, .045, length(w - float2(.58, .40)))); wing *= .55 + .5 * Wings.w + .2 * ss(.02, .0, abs(frac(atan2(w.y, w.x) * 3.4) - .5) * .2); c = lerp(c, Line, cut(d - .03, W / .235)); c = lerp(c, wing, cut(d, W / .235)); c += float3(.7, .75, 1.0) * .10 * exp(-max(d, 0) * 5); float body = length(q / float2(.05, .30)) - 1; c = lerp(c, .02, cut(body * .05, W / .235)); c = lerp(c, .02, cut(min(seg(float2(abs(q.x), q.y), float2(.01, .26), float2(.14, .50)).x - .010, length(float2(abs(q.x), q.y) - float2(.14, .50)) - .022), W / .235)); }
    // And the bee, which carries its sting before it.
    float2 e = p - Bee.xy; e.x *= Bee.z; e /= .125; [branch] if (dot(e, e) < 6) { float px = W / .125; float d = length(e / float2(.62, .42)) - 1; d *= .42; c = lerp(c, .75, cut((length((e - float2(-.06, .52)) / float2(.22, .40 * (.5 + .5 * abs(sin(T * 61))))) - 1) * .2, px) * .55); float st = max(abs(e.y) - .05 * (1 - (e.x - .6) / .34), max(.55 - e.x, e.x - .94)); c = lerp(c, 1.1, cut(st, px)); c = lerp(c, Line, cut(d - .06, px)); c = lerp(c, lit(lerp(float3(1.1, .68, .06), .025, step(.5, frac(e.x * 2.1 + .1))), bulge(e / float2(.66, .46) * .9)), cut(d, px)); float hd = length(e - float2(-.60, .06)) - .27; c = lerp(c, lit(float3(.05, .04, .04), bulge((e - float2(-.6, .06)) / .3)), cut(hd, px)); c += .8 * ss(.07, .03, length(e - float2(-.70, .12))); c += ss(.5, .2, abs(Bee.w - 5.5)) * float3(1.3, 1.0, .5) * 1.3 * exp(-length(e - float2(.95, 0)) * 3.5); }
    float g = p.y + .40 - .05 * n1(p.x * 9) - .06 * n1(p.x * 41) * n1(p.x * 5); return lerp(c, float3(.008, .030, .022), cut(g, W * 2));
}
// What is left: two pairs of gloves on one nail, and a bulb that swings.
float3 locker(float2 p) {
    float sw = .30 * sin((t - 141.5) * 1.9) * exp(-(t - 141.5) * .16); float2 bulb = float2(sin(sw) * .42, .56 - cos(sw) * .30), d = p - bulb; float l = 1 / (1 + 5.5 * dot(d, d)); float3 warm = float3(1.15, .66, .28) * l * (1 - .3 * ss(148, 149.6, t)); float pl = frac(p.x * 4.2), n = floor(p.x * 4.2); float3 c = float3(.18, .12, .085) * (.55 + .6 * n2(float2(p.x * 50, p.y * 3 + n * 5))) * (.75 + .3 * h11(n)) * warm * 1.5; c *= 1 - .7 * ss(.06, .0, min(pl, 1 - pl));
    float2 nail = float2(0, .13); float shx = -(bulb.x - nail.x) * .22; [loop] for (int part_ = 0; part_ < 2; part_++) [loop] for (int i = 0; i < 4; i++) { float2 o = nail + float2((i - 1.5) * .105, -.27 - .035 * (i % 2u)), q = p - o - (part_ ? 0 : float2(shx + .02, -.03)); q = turn(q, (i - 1.5) * .17 + .03 * sin(T * .8 + i)); float g = min(length(q * float2(1, .82)) - .070, seg(q, float2(0, .05), float2(0, .105)).x - .042); float th = seg(q, float2(.055, -.01), float2(.050, .055)).x - .024; g = smin(g, th, .012); float lace = seg(p - (part_ ? 0 : float2(shx + .02, -.03)), nail, o + float2(0, .12)).x - .0030; if (!part_) { c *= 1 - .6 * max(ss(.03, -.02, g), ss(.012, 0, lace)); continue; } c = lerp(c, .6 * warm, cut(lace, W)); float3 col = i < 2 ? float3(.78, .035, .030) : float3(.45, .020, .030); Key = warm * 1.5; Fill = warm * .18 + .010; KeyFrom = normalize(float3(d.x * -2 + 0, .7, .6)); c = lerp(c, .004, cut(g - .006, W)); c = lerp(c, lit(col, normalize(float3(q.x * 11, q.y * 8 + .1, .55))) + .5 * warm * exp(-dot(q - float2(-.022, .022), q - float2(-.022, .022)) * 2600), cut(g, W)); c = lerp(c, .75 * warm, cut(max(g, .078 - q.y), W)); }
    c = lerp(c, .4 * warm, cut(length(p - nail) - .010, W)); c = lerp(c, .01, cut(seg(p, float2(0, .60), bulb + float2(0, .03)).x - .0022, W)); c += float3(1.5, .95, .45) * (2.2 * ss(.030, .016, length(d)) + .45 * exp(-length(d) * 9)); return c;
}

float4 paint(float2 p, float k) {
    t = K[0].x; HELD(CamNow, p)
    float3 c; if (Place == 1) { KeyFrom = float3(.4, .6, .7); Key = float3(.75, .80, .95); Fill = float3(.14, .17, .24); c = garden(p); } else if (Place == 5) c = locker(p); else {
        bool hot = Place == 3; KeyFrom = float3(-.25, .82, .52); RimFrom = float2(.8, .55); Key = (hot ? float3(1.15, .80, .50) : float3(.98, 1.02, 1.15)) * (1 - .35 * Out); Fill = (hot ? float3(.19, .115, .070) : float3(.095, .11, .17)) * (1 - .5 * Out); Rim = (hot ? float3(1.4, .75, .30) : float3(.6, .8, 1.3)) * .75 * (1 - .4 * Out);
        c = hall(p); ropes(c, p, false); [branch] if (Seen(THIRD) > 0 && More(THIRD) < 1.5) third(c, p);
        // Stools in the corners.
        if (Place == 2 || t > 126) { float2 q = float2(abs(p.x) - .50, p.y - G); if (t < 126 || p.x > 0) { c = lerp(c, lit(float3(.45, .06, .05), float3(0, .6, .7)), cut(min(box(q - float2(0, .105), float2(.060, .010)), box(float2(abs(q.x) - .040, q.y - .05), float2(.007, .05))), W)); } }
        fighter(c, p, FRAZIER, false); fighter(c, p, ALI, true); [branch] if (Seen(THIRD) > 0 && More(THIRD) > 1.5) third(c, p);
        [loop] for (int i = 0; i < 3; i++) c += blow(p, Blow(i).xy, Blow(i).z, Blow(i).w, hot ? float3(1.3, .9, .5) : float3(1.1, 1.0, .9)) * .8;
        [branch] if (Towel.x < 9) { float2 q = p - Towel; float land = ss(.98, 1, Folded); q = turn(q, (1 - land) * (t * 5)); float w = .018 * sin(q.x * 40 + T * 9) * (1 - land), d = max(abs(q.y - w) - lerp(.045, .016, land), abs(q.x) - .075); c = lerp(c, Line, cut(d - .006, W)); c = lerp(c, lit(.90, normalize(float3(cos(q.x * 40 + T * 9) * .5, .5, .8))), cut(d, W)); }
        [branch] if (Mic < .6) { float2 q = p - float2(0, Mic); c = lerp(c, .01, cut(max(abs(q.x) - .0025, -q.y), W)); float d = seg(q, float2(0, -.045), float2(0, .0)).x - .020; c = lerp(c, Line, cut(d - .006, W)); c = lerp(c, lit(float3(.52, .54, .58), normalize(float3(q.x * 40, .3, .8))) * (.7 + .4 * step(.5, frac(q.y * 70))), cut(d, W)); }
        ropes(c, p, true);
        // The number of the round, and of the seconds he has been lying there.
        float2 b = (Screen - float2(0, .335)) / .050; [branch] if (Count > 0) { float d = digit(b, (int)Count); c += float3(1.6, 1.3, .9) * (ss(.24, .10, d) + .16 * exp(-max(d, 0) * 4)) * ss(0, .1, frac((t - 54.4) / 1.05)) * ss(1, .7, frac((t - 54.4) / 1.05)); }
        if (Place == 2) { float cd = box(b, float2(2.1, 1.7)) - .1; c = lerp(c, .88 * (Fill * 2 + Key * .5), cut(cd, .42)); c = lerp(c, .02, ss(.26, .12, min(digit((b + float2(.75, 0)) / 1.0, 1), digit((b - float2(.65, 0)) / 1.0, 5)))); }
        // Time almost stops, and only the two of them have any colour.
        c = lerp(c, dot(c, float3(.3, .6, .1)) * float3(.9, .95, 1.1), Slow * .6);
        if (Place == 4) { float g = dot(c, float3(.35, .55, .10)); g = pow(g * 1.5, 1.15); c = g * float3(1.05, .98, .86); c += Snap * 1.1; float2 e = abs(Screen) - float2(Half > 1.3 ? 1.25 : .78, .40); float f = max(e.x, e.y); c = lerp(c, float3(.80, .78, .72), step(0, f) * step(f, .035)); c = lerp(c, .010, step(.035, f)); c *= .88 + .24 * h21(floor(Screen * 90) + floor(T * 18) * 7); c += .35 * step(.997, n1(Screen.x * 190 + floor(T * 12) * 31)); }
    }
    int2 w = those(BITS, p.x); [loop] for (int n = w.x; n < w.y; n++) { float2 e = p - K[n].xy; float r = K[n].z; c += K[n].w < 1 ? (Key + .2) * .9 * ss(r * 1.6, r * .3, length(e)) * (Place != 4) : float3(.85, 1.0, .35) * (1.4 * exp(-dot(e, e) / max(r * r, 1e-7)) + .25 * exp(-length(e) * 40) * step(.001, r)) * step(.0005, r); }
    c *= 1 - Dark; return float4(c, 1);
}
#include "frame.hlsli"
