// A slow journey through a watch, two and a half minutes long: the balance that lets the wheels on tick by tick, a
// tourbillon turning in its cage, the moon behind blue enamel, a stopwatch that starts, stops and flies back, hammers that
// strike the hour on steel gongs, and the spring that is wound up again at the end.
#define SPP 3
#define SOFT float2(.30, .10)
#include "common.hlsli"

static const float3 BRASS = float3(.94, .57, .20), STEEL = float3(.50, .53, .58), ROSE = float3(.96, .50, .33);
#define Sun K[1].xyz      // where the light comes from
#define Tick K[0].y       // teeth the escapement has let through, and ticks so far
#define Beat K[0].z
#define Swing K[0].w
#define Way K[2].xy       // how far along the watch we are
#define Seen K[2].z
#define Work(i) K[8 + (i)]   // what is to be seen: which mechanism, where, and its own time
#define Shine K[1].w      // which way the light falls on round polish
#define Press K[3].x      // the stopwatch: its button, its hand, its column wheel
#define Hand K[3].y
#define Column K[3].z
#define Lever K[3].w
#define Idle K[4].x
#define Strike K[5]       // the gongs: how long ago each was struck, and how far its hammer is drawn
#define Wound K[6]        // the spring: turns of the crown, how tight, the click
#define Day K[4].y

// Metal under a window: `n` its slope, `grain` the way it was polished.
float3 metal(float3 col, float3 n, float gloss) {
    float3 r = reflect(float3(0, 0, -1), n);
    float band = exp(-sq((dot(r.xy, Sun.xy) - .42) / .20)) + .55 * exp(-sq((dot(r.xy, Sun.xy) + .55) / .14));
    float d = saturate(dot(n, Sun));
    return col * (.085 + .48 * d + gloss * band * 1.15) + gloss * band * band * .30;
}
// Brushed in circles: light lies on it like the hands of a clock.
float3 turned(float3 col, float2 d, float gloss) {
    float a = atan2(d.y, d.x), s = Shine;
    float f = pow(abs(cos(a - s)), 18) + .45 * pow(abs(cos(a - s + 1.15)), 26);
    float g = .92 + .16 * n1(length(d) * 260);
    return col * (.16 + .42 * f * gloss * g + .13 * g);
}

struct Wheel { float2 at; float r, teeth, turn_, high; };
// Draws a wheel with its teeth, five arms and hub, and its shadow on what lies below.
void wheel(inout float3 c, float2 p, Wheel w, float3 col, int arms, bool saw) {
    float2 d = p - w.at;
    float r = length(d), pitch = TAU * w.r / w.teeth;
    float2 sd = d - float2(.016, -.022) * w.high * (Sun.x < 0 ? 1 : -1) * float2(1, 1);
    float sr = length(sd);
    [branch] if (min(r, sr) > w.r + .06) return;
    c *= 1 - .62 * ss(w.r + .030 * w.high, w.r - .012, sr) * ss(w.r * .58 - .03, w.r * .66, sr);
    c *= 1 - .40 * ss(w.r * .30, w.r * .12, sr);
    [branch] if (r > w.r + pitch) return;
    float a = atan2(d.y, d.x) - w.turn_;
    float t = frac(a / TAU * w.teeth), tooth = saw ? ss(.0, .85, t) * ss(1.0, .93, t) : ss(.10, .32, abs(t - .5) * 1.0 + .0) * 1.0;
    tooth = saw ? tooth : 1 - ss(.19, .34, abs(t - .5));
    float deep = pitch * (saw ? .72 : .46), edge_ = w.r - deep * .5 + deep * tooth;
    float rim = max(r - edge_, w.r * .72 - r);
    float b = a - TAU / arms * round(a / TAU * arms), side = r * sin(b), along = r * cos(b);
    float arm = max(abs(side) - lerp(.030, .016, r / w.r) * (.5 + w.r * 1.5), r - w.r * .76);
    float hub = r - max(w.r * .20, .030);
    float s = min(rim, min(arm, hub));
    float in_ = cut(s, W);
    [branch] if (in_ > 0) {
        float bevel = saturate(1 + s / .011);
        float2 out_ = d / max(r, .001);
        float2 gr = s == rim ? out_ * (r - edge_ > w.r * .72 - r ? 1 : -1) : s == hub ? out_ : float2(-out_.y, out_.x) * sign(side);
        float3 n = normalize(float3(gr * bevel * .95, 1));
        float3 m = bevel > .02 ? metal(col, n, .9) : turned(col, d, 1.25);
        c = lerp(c, lerp(turned(col, d, 1.25), metal(col, n, .9), saturate(bevel * 1.6)), in_);
        // A groove round the rim.
        c *= 1 - .35 * ss(.006, .002, abs(r - w.r * .80)) * in_;
    }
}
// A ruby in a gold cup, with the pin of a wheel in it.
void jewel(inout float3 c, float2 p, float2 at, float r) {
    float2 d = (p - at) / r;
    float l = length(d);
    [branch] if (l > 1.7) return;
    c = lerp(c, metal(BRASS * 1.05, normalize(float3(d / max(l, .01) * (l > 1.22 ? .9 : -.9), .8)), 1), cut((l - 1.45) * r, W));
    float3 ruby = float3(.50, .008, .040) * (.35 + 1.1 * saturate(.5 - dot(d, Sun.xy) * .75)) + float3(1.0, .25, .32) * .55 * ss(.45, .0, length(d + Sun.xy * .48)) + 1.1 * ss(.24, .05, length(d - Sun.xy * .50));
    c = lerp(c, ruby, cut((l - 1) * r, W));
    c = lerp(c, metal(STEEL, normalize(float3(d, .7)), 1), cut((l - .28) * r, W));
}
// A screw of blue steel.
void screw(inout float3 c, float2 p, float2 at, float r, float slot) {
    float2 d = (p - at) / r;
    float l = length(d);
    [branch] if (l > 1.7) return;
    c *= 1 - .5 * ss(1.35, .95, length(d - float2(.15, -.2)));
    [branch] if (l > 1.2) return;
    float3 n = normalize(float3(d * ss(.55, 1, l) * 1.2, 1));
    float3 b = metal(float3(.045, .14, .62), n, 1.3) + float3(.01, .03, .12);
    b *= 1 - .88 * ss(.20, .10, abs(dot(d, float2(cos(slot), sin(slot)))));
    c = lerp(c, b, cut((l - 1) * r, W));
}

static float t;

// The plate everything stands on: dark steel with broad stripes, each turned a little to the light.
float3 plate(float2 p) {
    float2 q = turn(p, -.52);
    float st = frac(q.x * 7.2), h = (st - .5) * 2;
    float3 c = metal(float3(.19, .205, .245), normalize(float3(turn(float2(h * .34, 0), .52), 1)), .55);
    c *= .86 + .14 * n1(q.y * 130 + floor(q.x * 7.2) * 31);
    return c * (1 - .45 * ss(.06, .0, min(st, 1 - st)));
}
// A lower part, with pearls polished into it, inside an edge that shines.
void pit(inout float3 c, float2 p, float edge_, float2 mid) {
    float2 g = p * 10.5, gd = frac(g) - .5;
    float3 low = float3(.070, .074, .088) * (.42 + .9 * pow(abs(cos(atan2(gd.y, gd.x) - Shine)), 5)) * .8;
    c = lerp(c, low * (1 - .55 * ss(-.05, .0, edge_)), cut(edge_, W));
    c = lerp(c, metal(STEEL * .95, normalize(float3(normalize(p - mid + 1e-4) * -.8, .8)), 1), ss(.013, .006, abs(edge_ - .009)));
}
// The ring that swings, with its screws and its breathing spring; `swing` its angle, `size` its radius.
void balance(inout float3 c, float2 p, float2 b0, float size, float swing, float phase) {
    float2 d = (p - b0) / size * .33;
    [branch] if (dot(d, d) > .16) return;
    float r = length(d), ang = atan2(d.y, d.x), px = W / size * .33;
    float coil = lerp(.0430, .0345, .5 + .5 * sin(phase)), turns = r / coil - ang / TAU;
    c *= 1 - .55 * ss(.335, .300, length(d - float2(.02, -.028))) * ss(.235, .262, length(d - float2(.02, -.028)));
    float spring = ss(.30, .10, abs(frac(turns) - .5)) * ss(.190, .180, r) * ss(.042, .050, r);
    c = lerp(c, metal(float3(.10, .24, .80), normalize(float3(d / max(r, .01) * (frac(turns) - .5) * 3, .8)), 1.5) + .02, spring * .95);
    float ra = ang - swing;
    float2 e = float2(cos(ra), sin(ra)) * r;
    float ring = max(r - .318, .262 - r), arm = max(abs(e.y) - .0165, r - .27), hub = r - .040;
    float bs = min(ring, min(arm, hub));
    float u = ra - TAU / 12 * round(ra / TAU * 12), nut = length(float2(r * cos(u) - .330, r * sin(u))) - .0155;
    c = lerp(c, metal(BRASS * 1.05, normalize(float3(d / max(r, .01) * .8, .7)), 1), cut(nut, px));
    [branch] if (bs < px) {
        float2 o = d / max(r, .001);
        float bv = saturate(1 + bs / .013);
        float3 n = normalize(float3((ring == bs ? o * (r > .290 ? 1 : -1) : arm == bs ? turn(float2(0, sign(e.y)), swing) : o) * bv, .9));
        c = lerp(c, lerp(turned(ROSE * 1.05, d, 1.3), metal(ROSE * 1.05, n, 1.1), saturate(bv * 1.5)), cut(bs, px));
    }
}
// A flat piece of steel with bright edges: `d` its distance, `g` which way is out.
void part(inout float3 c, float d, float2 g, float3 col) {
    [branch] if (d > .03) return;
    c *= 1 - .42 * ss(.022, -.01, d + .010) * step(0, d);
    float bv = saturate(1 + d / .011);
    c = lerp(c, lerp(col * (.20 + .18 * n1((g.x + g.y) * 3)), metal(col, normalize(float3(normalize(g + 1e-4) * bv, 1)), 1), saturate(bv * 1.6)), cut(d, W));
}

// 1. The going train and the balance.
void going(inout float3 c, float2 p, float swing) {
    float edge_ = length((p - float2(.58, .02)) * float2(1, 1.02)) - .435;
    pit(c, p, min(edge_, length(p - float2(-.02, -.52)) - .30), float2(.58, .02));
    // Their teeth mesh: speeds follow from the numbers of teeth.
    float esc = -Tick * TAU / 15;
    Wheel w;
    w.at = float2(-.94, -.06); w.r = .42; w.teeth = 44; w.high = 1.0; w.turn_ = esc * .5 * .30 * -.34 ;
    wheel(c, p, w, BRASS, 6, false);
    w.at = float2(-.385, .175); w.r = .225; w.teeth = 24; w.high = 1.4; w.turn_ = esc * .5 * .30 * .34 * 44 / 24 + .065;
    wheel(c, p, w, ROSE, 5, false);
    w.at = float2(-.245, -.245); w.r = .245; w.teeth = 26; w.high = .8; w.turn_ = -esc * .5 * .30 * .34 * 44 / 26 * 1.0 + .02;
    wheel(c, p, w, BRASS, 5, false);
    w.at = float2(.095, .105); w.r = .165; w.teeth = 15; w.high = 1.2; w.turn_ = esc;
    wheel(c, p, w, STEEL * .95, 4, true);
    // The anchor rocks between its teeth.
    float f = frac(Beat), rock = .15 * (fmod(floor(Beat), 2) < 1 ? 1 : -1) * (1 - 2 * (1 - ss(0, .16, f)));
    float2 a = turn(p - float2(.275, -.060), -rock + .62);
    float an = min(seg(a, float2(-.10, .052), 0).x, seg(a, float2(.10, .052), 0).x) - .0135;
    an = min(an, seg(a, 0, float2(.0, -.115)).x - .0105);
    c *= 1 - .45 * ss(.022, -.01, an + .006) * step(0, an);
    c = lerp(c, metal(STEEL, normalize(float3(.3 * sign(a.x), .2, .9)), 1), cut(an, W));
    [loop] for (int s = -1; s <= 1; s += 2) c = lerp(c, float3(.85, .03, .09) * 1.1 + .25 * ss(.01, .0, abs(a.y - .062)), cut(box(a - float2(.104 * s, .052), float2(.011, .019)), W));
    float2 b0 = float2(.605, .015);
    balance(c, p, b0, .33, swing, Beat * PI + .35);
    // Its bridge, holding the last jewel.
    float2 br = turn(p - b0, .55);
    float bd = max(abs(br.y) - .046 - .035 * ss(.12, .40, abs(br.x)), -br.x - .050);
    bd = smin(bd, length(br) - .066, .03);
    part(c, bd, turn(float2(0, sign(br.y)), -.55), STEEL * .80);
    jewel(c, p, b0, .0330); screw(c, p, b0 + turn(float2(.335, .0), -.55), .0330, .9);
    jewel(c, p, float2(-.385, .175), .0235); jewel(c, p, float2(-.245, -.245), .0235); jewel(c, p, float2(.095, .105), .0195); jewel(c, p, float2(.275, -.060), .0150);
    jewel(c, p, float2(-.94, -.06), .040); screw(c, p, float2(-.06, .395), .0290, 2.2); screw(c, p, float2(-.60, -.37), .0320, .4); screw(c, p, float2(-.63, .395), .0260, 1.4);
}
// 2. The tourbillon: the whole heart of the watch turns once a minute in a cage of three arms.
void whirl(inout float3 c, float2 p, float swing) {
    float2 m = float2(.0, .0); float r = length(p), a = atan2(p.y, p.x), cage = -Tick * TAU / 60 - t * .02;
    pit(c, p, r - .475, m);
    // A fixed wheel with its teeth inward, and blue marks for the seconds.
    Wheel w; w.at = m; w.r = .455; w.teeth = 60; w.high = .3; w.turn_ = 0;
    [branch] if (r > .375 && r < .48) { float tk = ss(.32, .18, abs(frac(a / TAU * 60) - .5)) * ss(.425, .430, r) * ss(.462, .457, r); c = lerp(c, turned(BRASS, p, 1), cut(abs(r - .425) - .045, W)); c = lerp(c, float3(.02, .06, .30), tk); }
    float2 q = turn(p, -cage);
    w.at = float2(.185, .0); w.r = .105; w.teeth = 15; w.high = .7; w.turn_ = -Tick * TAU / 15; wheel(c, q, w, STEEL, 4, true);
    w.at = float2(-.12, -.215); w.r = .125; w.teeth = 20; w.high = .6; w.turn_ = Tick * .12; wheel(c, q, w, BRASS, 4, false);
    balance(c, q, float2(-.045, .025), .235, swing, Beat * PI + .35);
    // The cage: three curved arms from the middle to a slender ring.
    float b = atan2(q.y, q.x), rr = length(q), s3 = b + .9 * (rr - .2) ; s3 -= TAU / 3 * round(s3 / TAU * 3);
    float arm = max(abs(rr * sin(s3)) - lerp(.030, .014, saturate(rr / .36)), rr - .372);
    float cg = min(arm, min(abs(rr - .362) - .0125, rr - .062));
    part(c, cg, turn(cg == arm ? float2(-sin(b), cos(b)) * sign(s3) : float2(cos(b), sin(b)) * (rr > .362 ? 1 : -1), cage), STEEL);
    [loop] for (int i = 0; i < 3; i++) screw(c, q, float2(cos(i * TAU / 3 - .15), sin(i * TAU / 3 - .15)) * .362, .0200, i + 1.);
    jewel(c, p, 0, .0360);
    w.at = float2(-.90, .26); w.r = .36; w.teeth = 38; w.high = 1; w.turn_ = Tick * .022; wheel(c, p, w, ROSE, 6, false); jewel(c, p, w.at, .030);
    w.at = float2(.90, -.28); w.r = .34; w.teeth = 36; w.high = 1; w.turn_ = -Tick * .024; wheel(c, p, w, BRASS, 5, false); jewel(c, p, w.at, .030);
    screw(c, p, float2(-.60, -.36), .030, .3); screw(c, p, float2(.60, .36), .030, 1.9);
}
// 3. Day, date and moon: gold on blue enamel.
void moonwork(inout float3 c, float2 p, float s) {
    float2 m = float2(.0, -.11); float2 d = p - m; float r = length(d);
    // The disk turns behind a window with two round shoulders.
    float turn_ = -.25 + s * .105, ring = max(r - .44, max(-d.y - .02, -min(length(d - float2(-.235, -.02)) - .205, length(d - float2(.235, -.02)) - .205)));
    float3 e = float3(.006, .020, .115) * (.8 + .5 * n2(d * 9)) + float3(.02, .06, .28) * exp(-sq((dot(d, Sun.xy) - .18) / .10));
    float2 g = turn(d, -turn_);
    float a = atan2(g.y, g.x);
    [loop] for (int i = 0; i < 2; i++) {
        float2 o = float2(cos(PI * i + 2.2), sin(PI * i + 2.2)) * .235, f = g - o; float l = length(f);
        float3 n = normalize(float3(f / .135, sqrt(saturate(1 - l * l / .0182)) + .25)); n.xy = turn(n.xy, turn_);
        float face = exp(-dot(f - float2(-.045, .035), f - float2(-.045, .035)) * 1500) + exp(-dot(f - float2(.045, .035), f - float2(.045, .035)) * 1500) + ss(.013, .005, abs(length(f - float2(0, .010)) - .060)) * step(f.y, -.025);
        e = lerp(e, metal(BRASS * 1.1, n, 1.1) * (1 - .55 * saturate(face)) + .05, cut(l - .135, W));
    }
    float2 sg = float2(a * 3.2, r * 11), si = floor(sg); float2 sf = sg - si - .5 - (h22(si) - .5) * .5;
    e += step(.45, h21(si + 3)) * ss(.17, .05, abs(sf.x) + abs(sf.y)) * BRASS * 1.3 * step(.13, abs(length(g - float2(cos(2.2), sin(2.2)) * .235) - .0)) * step(.14, length(g + float2(cos(2.2), sin(2.2)) * .235));
    c = lerp(c, e * (1 - .6 * ss(-.035, .0, ring)), cut(ring, W));
    c = lerp(c, metal(BRASS, normalize(float3(d / max(r, .01) * .8, .8)), 1), ss(.011, .005, abs(ring - .006)));
    // The ring of days round it: thirty-one marks, a hand that jumps at midnight.
    float day = Day;
    float u = atan2(d.x, d.y), k2 = (u / PI + 1) * .5 * 24;
    [branch] if (d.y > -.05 && r > .47 && r < .60) { c = lerp(c, float3(.66, .63, .56) * (.45 + .4 * exp(-sq((dot(d, Sun.xy) - .35) / .22))), cut(abs(r - .535) - .058, W)); c = lerp(c, .02, ss(.30, .18, abs(frac(k2) - .5)) * ss(.040, .030, abs(r - .535) * (fmod(floor(k2), 2) < 1 ? 1 : 2.2))); }
    float ha = -PI * .42 + day * TAU / 24; float2 hv = float2(sin(ha), cos(ha)); float2 hq = float2(dot(d, hv), dot(d, float2(-hv.y, hv.x)));
    float hd = max(abs(hq.y) - .012 * saturate((.585 - hq.x) / .10) - .003, max(.465 - hq.x, hq.x - .585)); c = lerp(c, float3(.75, .05, .03), cut(hd, W));
    Wheel w; w.at = float2(-.86, -.24); w.r = .30; w.teeth = 31; w.high = 1; w.turn_ = -day * TAU / 31; wheel(c, p, w, ROSE, 5, true); jewel(c, p, w.at, .028);
    w.at = float2(.86, -.24); w.r = .28; w.teeth = 28; w.high = 1; w.turn_ = Tick * .03; wheel(c, p, w, BRASS, 5, false); jewel(c, p, w.at, .028);
    // The lever that pushes the day on.
    float push = exp(-frac(s / 2.6) * 9) * .05; float2 l0 = p - float2(-.52, .36), l1 = turn(l0, .9 + push * 3);
    float lv = min(seg(l1, float2(-.20, 0), float2(.17, 0)).x - .020, length(l1) - .036); part(c, lv, float2(l1.y > 0 ? -.6 : .6, .8 * sign(l1.y)), STEEL); screw(c, p, float2(-.52, .36), .022, 1); screw(c, p, float2(.52, .38), .028, 2.3);
}
// 4. The stopwatch: a column wheel, levers, a cam shaped like a heart, a hand that flies back.
void stopwatch(inout float3 c, float2 p, float s) {
    float press = Press, hand = Hand, ct = Column;
    Wheel w; w.at = float2(-.82, .18); w.r = .33; w.teeth = 60; w.high = .8; w.turn_ = -hand; wheel(c, p, w, BRASS, 5, false); jewel(c, p, w.at, .026);
    w.at = float2(-.35 + Idle, -.17); w.r = .165; w.teeth = 30; w.high = 1.1; w.turn_ = hand * 2; wheel(c, p, w, ROSE, 4, false); jewel(c, p, w.at, .020);
    // The dial of the seconds.
    float2 m = float2(.16, .04), d = p - m; float r = length(d), a = atan2(d.x, d.y);
    c *= 1 - .5 * ss(.37, .31, length(d - float2(.02, -.03)));
    float3 face = float3(.016, .018, .026) + .10 * exp(-sq((dot(d, Sun.xy) - .12) / .07)) + .03 * step(.5, frac(r * 60));
    face = lerp(face, .80, ss(.25, .12, abs(frac(a / TAU * 60 + .5) - .5)) * ss(.290, .296, r) * ss(.322, .316, r));
    face = lerp(face, float3(.95, .32, .04), ss(.10, .05, abs(frac(a / TAU * 12 + .5) - .5)) * ss(.262, .268, r) * ss(.322, .316, r));
    c = lerp(c, face, cut(r - .335, W)); c = lerp(c, metal(STEEL, normalize(float3(d / max(r, .01) * (r > .345 ? .8 : -.8), .8)), 1), cut(abs(r - .345) - .014, W));
    float2 hv = float2(sin(hand), cos(hand)), hq = float2(dot(d, hv), dot(d, float2(-hv.y, hv.x)));
    // The heart under the hand: pressed anywhere, it turns to zero.
    float2 he = turn(d, hand + PI) ; he.x = abs(he.x); float hr = length(he), ha2 = atan2(he.x, he.y) / PI; float heart = hr - (.045 + .065 * ha2); part(c, heart, d, float3(.62, .50, .32));
    c *= 1 - .4 * ss(.010, .0, abs(hq.y + .012) - .004) * step(-.09, hq.x) * step(hq.x, .30);
    c = lerp(c, float3(1.3, .30, .03), cut(max(abs(hq.y) - lerp(.0095, .0030, saturate(hq.x / .30)), max(-.10 - hq.x, hq.x - .305)), W)); c = lerp(c, metal(STEEL, normalize(float3(d / .02, .8)), 1), cut(r - .020, W));
    // The column wheel, and the lever that rides on it.
    float2 cw = float2(.77, .20), e = p - cw; float er = length(e), ea = atan2(e.y, e.x) - ct * TAU / 12;
    w.at = cw; w.r = .165; w.teeth = 12; w.high = .8; w.turn_ = ct * TAU / 12; wheel(c, p, w, STEEL, 3, true);
    float cols = max(abs(frac(ea / TAU * 6) - .5) * er * TAU / 6 - .024, abs(er - .085) - .024); part(c, cols, e, float3(.10, .22, .72)); screw(c, p, cw, .030, ct);
    float2 lv = turn(p - float2(.72, -.28), .30 - .10 * press - Lever); float ld = min(seg(lv, float2(-.34, .0), float2(.16, .0)).x - .022, min(seg(lv, float2(.0, 0), float2(.02, .30)).x - .016, length(lv) - .040)); part(c, ld, float2(.4, sign(lv.y)), STEEL * .9); screw(c, p, float2(.72, -.28), .026, .6);
    screw(c, p, float2(-.45, .39), .030, 1.2); screw(c, p, float2(-.72, -.36), .028, 2.6);
}
// 5. The repeater: two hammers, two gongs of blue steel that tremble when they are struck.
void chimes(inout float3 c, float2 p, float s) {
    float2 m = float2(0, .0); pit(c, p, length((p - m) * float2(.72, 1)) - .455, m);
    float a = Strike.x, b = Strike.y, ha = Strike.z, hb = Strike.w;
    [loop] for (int g = 0; g < 2; g++) {
        float ring = g ? b : a, am = exp(-ring * 1.3) * step(ring, 50), f = g ? 46 : 31; float2 d = (p - m) * float2(.72, 1); float r = length(d), an = atan2(d.y, d.x);
        float rr = (g ? .365 : .415) + am * .010 * sin(t * f * 3 + an * 3), gd = abs(r - rr) - .0085; gd = max(gd, -(abs(an + PI / 2) - .28));
        c *= 1 - .4 * ss(.03, .0, gd + .004) * step(0, gd);
        c = lerp(c, metal(float3(.06, .20, .72), normalize(float3(d / max(r, .01) * (r > rr ? .8 : -.8), .7)), 1.4) + am * float3(.20, .45, 1.2) * (.6 + .4 * sin(t * 60)), cut(gd, W));
        // The sound, seen as light.
        c += am * float3(.16, .30, .62) * (.5 * exp(-sq((r - rr - .02 - ring * .55) / .030)) * exp(-ring * 2) + .5 * exp(-abs(r - rr) * 26));
    }
    [loop] for (int h = 0; h < 2; h++) {
        float side = h ? 1 : -1, sw = h ? hb : ha; float2 o = float2(.33 * side, -.285), q = p - o; q.x *= side; q = turn(q, .15 + .62 * sw);
        float hd = min(seg(q, 0, float2(.065, .150)).x - .020, length((q - float2(.100, .215)) * float2(1, .8)) - .060); hd = min(hd, length(q) - .040);
        part(c, hd, float2(side * (q.x - .06), q.y - .1), STEEL); screw(c, p, o, .026, .5 + h); 
    }
    // The snail that tells how often, and the governor that keeps the pace.
    float2 e = p - float2(.0, -.02); float er = length(e), ea = frac((atan2(e.y, e.x) + s * .05) / TAU), sn = er - lerp(.075, .165, floor(ea * 12) / 12); part(c, sn, e, BRASS * .95); jewel(c, p, float2(0, -.02), .024);
    float2 gv = turn(p - float2(.0, .245), s * 9 * ss(1.4, 2.2, s) * (1 - ss(15, 16, s))); float gd2 = min(max(abs(gv.y) - .010, abs(gv.x) - .075), length(float2(abs(gv.x) - .070, gv.y)) - .024); part(c, gd2, gv, ROSE); jewel(c, p, float2(0, .245), .014);
    Wheel w; w.at = float2(-.88, .10); w.r = .30; w.teeth = 34; w.high = 1; w.turn_ = s * .10; wheel(c, p, w, BRASS, 5, false); jewel(c, p, w.at, .028);
    w.at = float2(.90, .14); w.r = .30; w.teeth = 34; w.high = 1; w.turn_ = -s * .10; wheel(c, p, w, ROSE, 5, false); jewel(c, p, w.at, .028);
}
// 6. The barrel, open: the long spring, loose at first, wound tight by the crown.
void barrel(inout float3 c, float2 p, float s) {
    float n = Wound.x, k2 = Wound.y, full = Wound.z;
    float2 m = float2(.28, .0), d = p - m; float r = length(d), a = atan2(d.y, d.x);
    Wheel w; w.at = m; w.r = .470; w.teeth = 58; w.high = .9; w.turn_ = Tick * .010; if (r < .52) { wheel(c, p, w, BRASS, 6, false); }
    c = lerp(c, float3(.045, .040, .038) * (.6 + .5 * n1(r * 90)), cut(r - .385, W));
    c = lerp(c, metal(BRASS, normalize(float3(d / max(r, .01) * (r > .392 ? .8 : -.8), .8)), 1), cut(abs(r - .392) - .012, W));
    // Loose it lies at the wall, wound it hugs the arbor.
    float in_ = lerp(.235, .070, full), out_ = lerp(.375, .250, full), nT = lerp(3.6, 5.6, full), th = (out_ - in_) / nT;
    float q = (r - in_) / th - (a / TAU + k2 * 1.0), ln = abs(frac(q) - .5), band = step(in_, r) * step(r, out_);
    float3 blue = metal(float3(.11, .25, .78), normalize(float3(d / max(r, .01) * (frac(q) - .5) * 2.6, .8)), 1.5) + .015;
    c = lerp(c, blue, band * ss(.44, .26, ln) );
    // Its two ends: to the arbor, and to the wall.
    [loop] for (int e = 0; e < 2; e++) { float u = frac((a + (e ? 1.1 : -k2 * TAU)) / TAU), rr = e ? lerp(out_, .378, u) : lerp(.045, in_, u); c = lerp(c, blue * 1.1, ss(.0105, .004, abs(r - rr)) * ss(0, .03, u) * ss(1, .97, u)); }
    float2 ar = turn(d, -k2 * TAU); part(c, max(max(abs(ar.x), abs(ar.y)) - .030, r - .040), d, STEEL); c = lerp(c, metal(STEEL, normalize(float3(d / .05, .7)), 1), cut(abs(r - .050) - .010, W));
    // Crown wheel, ratchet and click.
    w.at = float2(-.42, .10); w.r = .245; w.teeth = 24; w.high = 1.2; w.turn_ = k2 * TAU / 8; wheel(c, p, w, STEEL, 3, true); screw(c, p, w.at, .052, k2 * .8);
    w.at = float2(-.86, -.10); w.r = .205; w.teeth = 20; w.high = 1.2; w.turn_ = -k2 * TAU / 6.7 + .1; wheel(c, p, w, ROSE, 4, false); screw(c, p, w.at, .042, -k2);
    float cl = Wound.w; float2 ck = turn(p - float2(-.32, -.30), 1.9 + cl); float cd = min(seg(ck, 0, float2(.155, .012)).x - .018 * (1 - .4 * saturate(ck.x / .15)), length(ck) - .032); part(c, cd, float2(.2, sign(ck.y)), STEEL * .9); screw(c, p, float2(-.32, -.30), .022, .3);
    float sp = abs(length((p - float2(-.10, -.40)) * float2(1, 1.4)) - .115) - .0045; c = lerp(c, metal(float3(.1, .24, .8), float3(0, .4, .9), 1.3), cut(max(sp, p.x + .10 - .05), W));
    screw(c, p, float2(-.62, .39), .030, 1.1); screw(c, p, float2(.88, .38), .030, 2.1); screw(c, p, float2(.88, -.38), .030, .4);
    // Wound: a gleam runs round the rim.
    c += BRASS * ss(.985, 1, full) * exp(-max(s - 13.1, 0) * .5) * (exp(-sq(frac(a / TAU - (s - 13) * .5) * 5)) + exp(-sq(frac((s - 13) * .5 - a / TAU) * 17))) * exp(-sq((r - .44) / .05)) * 1.3;
}

float4 paint(float2 p, float k) {
    t = K[0].x;
    float2 w = p + Way;
    float3 c = plate(w);
    [loop] for (int i = 0; i < (int)Seen; i++) {
        float m = Work(i).x, s = Work(i).z; float2 q = p - float2(Work(i).y, -Way.y);
        [branch] if (abs(q.x) > 1.42) continue;
        [branch] if (m < .5) going(c, q, Swing);
        else if (m < 1.5) whirl(c, q, Swing);
        else if (m < 2.5) moonwork(c, q, s);
        else if (m < 3.5) stopwatch(c, q, s);
        else if (m < 4.5) chimes(c, q, s);
        else barrel(c, q, s);
    }
    // A slow gleam goes over everything.
    c *= .80 + .55 * exp(-sq((p.x * .8 + p.y * .5 - (Half > 1.3 ? 2.9 : 1.3) * sin(t * .19)) * 1.7));
    return float4(c * 1.18 * ss(0, 1.0, t) * (1 - ss(148.6, 149.9, t)), 1);
}
#include "frame.hlsli"
