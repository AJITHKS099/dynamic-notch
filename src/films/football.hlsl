// Ronaldo against Messi, two and a half minutes of one great night: dribbles, a header that hangs in the air, free kicks over
// the wall, an overhead kick in the rain, penalties, both cups, and a game of chess on a suitcase.
#define SPP 3
#define SOFT float2(.34, .11)
#include "common.hlsli"
#include "figures.hlsli"

static float t;
#define PARTS 3
#define Place PLACE
#define Roar K[0].z
#define Rain K[0].w
#define CamNow K[1]
#define Dark K[1].w
#define Goal K[2].x
#define Along K[2].y
#define Slow K[2].z
#define Trail K[3]
#define Ball K[4]
#define Cups K[5]
#define Cup2 K[6].xy
#define Move K[6].z
#define Score K[7].xy
#define SEVEN 14
#define TEN 25
#define OTHER(i) (36 + (i) * 11)
#define BITS 69
static const float G = -.37;

// The stadium from the air, a bowl of light in the dark city.
float3 above(float2 p) {
    float z = lerp(.52, 1.25, ss(0, 7.4, t)); float2 b = (p - float2(.0, -.06)) / z, q = b * float2(1, 1.9); float a0 = .35 + t * .05, r = length(q * float2(.86, 1)), an = atan2(q.y, q.x * .86);
    float3 c = lerp(float3(.030, .036, .085), float3(.008, .012, .036), ss(-.1, .5, b.y));
    // The city, street by street.
    [branch] if (b.y < .33) { float2 v = float2(b.x / (.62 - b.y), 1 / (.62 - b.y)); v = turn(v, a0); float2 g = v * float2(9, 9), id = floor(g), e = frac(g) - .5; float st = ss(.42, .5, max(abs(e.x), abs(e.y))); c = float3(.014, .017, .034) + float3(1.1, .55, .18) * st * (.16 + .30 * step(.72, h21(floor(g * 3 + T)))) + float3(1.0, .72, .38) * step(.84, h21(floor(g * 3))) * .16 * (1 - st) * h21(id); c *= ss(.34, .1, b.y); }
    // Bowl: roof, tiers full of people, the pitch.
    float rim = .46; [branch] if (r < .62) {
        float3 s = float3(.17, .19, .25) * (.6 + .5 * step(.5, frac(an / TAU * 46))) + float3(.45, .7, 1.3) * .8 * ss(.014, .0, abs(r - .445)); float tier = ss(.43, .28, r); float2 cell = floor(float2(an * 46, r * 62)); float3 folk = lerp(float3(.75, .07, .05), float3(.28, .55, .95), step(0, q.x + .05 * sin(r * 40))) * (.25 + .8 * h21(cell)); folk += 1.6 * step(.985, h21(cell + floor(T * 9) * 3));
        s = lerp(s, folk * (.35 + .6 * (1 - tier)), cut(r - .425, W * 2)); float2 m = q / float2(.285, .235); float pi_ = max(abs(m.x), abs(m.y)) - 1; float3 grass = lerp(float3(.050, .24, .045), float3(.075, .33, .065), step(.5, frac(m.x * 4))) * 1.25; float ln = min(abs(m.x), min(abs(length(m * float2(1, .82)) - .26), min(abs(pi_ + .05), abs(max(abs(abs(m.x) - 1) - .26, abs(m.y) - .5)))));
        grass = lerp(grass, .8, ss(.030, .012, ln)); s = lerp(s, grass, cut(pi_ * .2, W * 2)); c = lerp(c, s, cut(r - rim, W * 2));
    }
    c += float3(.40, .60, 1.1) * .34 * exp(-max(r - .44, 0) * 7) * step(.44, r);
    // Lights from its four corners, fireworks over the rim.
    [loop] for (int i = 0; i < 4; i++) { float2 o = float2((i & 1 ? 1 : -1) * .46, (i & 2 ? .155 : -.115)), d = b - o; float a = atan2(d.x, d.y) + .35 * sin(T * .5 + i * 1.9); c += float3(.5, .65, 1.0) * (.30 * exp(-sq(a / .10)) * exp(-length(d) * 2.2) * step(0, d.y) + 1.6 * exp(-dot(d, d) * 1500)); }
    [loop] for (int k = 0; k < 5; k++) { float u = frac(T * .42 + k * .29), id = floor(T * .42 + k * .29); float2 o = float2(lerp(-.55, .55, h11(id + k * 3.1)), .24 + .12 * h11(id + k)), e = b - o + float2(0, .10 * u * u); float l = length(e), R = .13 * (1 - exp(-u * 5)), a = atan2(e.y, e.x) / TAU * 14; c += (.5 + .5 * cos(TAU * (float3(0, .33, .67) + h11(id + k * 1.7))) + .2) * ss(.5, .05, abs(frac(a) - .5) * l * 14) * ss(.022, .0, abs(l - R)) * ss(1, .2, u) * 2; }
    return c;
}
float3 pitch(float2 p) {
    float2 b = beyond(2.4); b.x += Along * .30; float3 c = float3(.012, .016, .040);
    // Two tiers of people, flags, and the flashes of their cameras.
    [loop] for (int i = 0; i < 2; i++) {
        float y0 = i ? -.17 : .125, hi = i ? .25 : .30; [branch] if (b.y < y0 || b.y > y0 + hi) continue;
        float lamp = (.16 + .34 * ss(y0 + hi, y0, b.y)) * (1 + .5 * Roar); c = float3(.014, .016, .030) + folk(float2(b.x * (36 + 8 * i), (b.y - y0) * (31 + 6 * i)), i * 31, Roar, float3(.60, .050, .045), float3(.24, .48, .84), ss(.3, -.3, sin(b.x * 1.9 + .8 + i))) * lamp;
        float2 f = float2(b.x * 3.1 + i * .4, b.y - y0 - .16), fi = float2(floor(f.x), 0); f.x = frac(f.x) - .5; f.y += .015 * sin(f.x * 14 - T * 6) ; if (h11(fi.x + i * 5) > .62) c = lerp(c, lerp(float3(.55, .03, .03), float3(.30, .60, .95), step(.5, h11(fi.x + 3))) * .7 + .25 * step(abs(f.y), .010), cut(max(abs(f.x) - .24, abs(f.y) - .030), W * 2));
    }
    c = lerp(c, float3(.040, .048, .080) + .25 * float3(.5, .7, 1.2) * step(.7, frac(b.x * 9)), cut(abs(b.y - .103) - .022, W)); c = lerp(c, float3(.020, .024, .045), ss(.40, .46, b.y));
    // Floodlights in the corners of the roof, and the board with the goals.
    [loop] for (int s = 0; s < 2; s++) { float2 q = b - Along * float2(.30, 0) - float2(s ? .80 : -.80, .415); float2 l = float2((frac(q.x * 21) - .5) / 21, (frac(q.y * 24) - .5) / 24); c += float3(1.3, 1.45, 1.8) * (1.5 * exp(-dot(l, l) * 16000) * step(max(abs(q.x) - .12, abs(q.y) - .042), 0) + .34 * exp(-length(q) * 4.0)); }
    float2 sb = (beyond(2.4) - float2(.0, .318)) / .041; [branch] if (abs(sb.x) < 7 && abs(sb.y) < 2.6) { float bd = max(abs(sb.x) - 5.6, abs(sb.y) - 1.9); c = lerp(c, float3(.010, .012, .022) + .10 * ss(-.35, 0, bd), cut(bd, W / .041)); float d = min(digit(sb + float2(1.9, 0), (int)Score.x), digit(sb - float2(1.9, 0), (int)Score.y)); d = min(d, min(length(sb - float2(0, .45)), length(sb + float2(0, .45))) - .02); c += float3(1.7, 1.0, .25) * (ss(.27, .12, d) + .14 * exp(-max(d, 0) * 4.5)); c = lerp(c, sb.x < 0 ? float3(.62, .035, .035) : float3(.30, .60, .95), cut(box(float2(abs(sb.x) - 4.1, sb.y), float2(.75, 1.0)), W / .041)); }
    // Boards of light along the line.
    float y = G + .125; float2 v = p; v.x += Along; float n = floor(v.x / .9), u = frac(v.x / .9); float3 hue = .5 + .5 * cos(TAU * (float3(0, .33, .67) + h11(n + floor(T * .25)))); float txt = step(.45, h21(float2(floor(u * 34), floor((p.y - y) * 90) + n * 9))) * step(abs(u - .5), .36) * step(abs(p.y - y - .030), .016);
    c = lerp(c, hue * .10 + hue * .9 * txt + .012, cut(max(y - p.y, p.y - y - .062), W) * step(y, p.y)); 
    // Grass in stripes, with the lines on it, wet when it rains.
    float d = y - p.y; [branch] if (d > -W) {
        float2 g = float2((p.x - CamNow.x) / (d + .35) + CamNow.x / .475 + Along / .475, .35 / (d + .35)); float st = step(.5, frac(g.x * 1.15)), bl = n2(float2(g.x * 46, d * 110)); float3 gr = lerp(float3(.034, .17, .030), float3(.052, .25, .045), st) * (.55 + .65 * bl) * (1.05 + .35 * ss(.0, .25, d)); gr = lerp(gr, .55, ss(W * 1.2, .0, abs(d - .012) - .002) * .8);
        float gx = (Goal - .30 - p.x) + .35 * d; gr = lerp(gr, .55, ss(W * 1.2, 0, abs(gx) - .003) * .7 * step(Goal, 50)); 
        gr += Rain * (float3(.35, .45, .60) * .35 * ss(.72, .95, n2(float2(p.x * 9, d * 70))) + hue * .12 * exp(-d * 10)); 
        [loop] for (int f = 0; f < 5; f++) { int k = f == 0 ? SEVEN : f == 1 ? TEN : OTHER(f - 2); float2 o = Hip(k); float w = Seen(k) * ss(.55, .2, o.y - G); gr *= 1 - .50 * w * exp(-sq((p.x - o.x) / .085) - sq((p.y - G + .004) / .016)); gr *= 1 - .22 * w * exp(-sq((p.x - o.x - .13 - .8 * (G - p.y)) / .07)) * ss(-.09, .0, p.y - G) * step(p.y, G + .01); }
        gr *= 1 - .5 * exp(-sq((p.x - Ball.x) / .030) - sq((p.y - G + .004) / .010)) * ss(.5, .0, Ball.y - G); c = lerp(c, gr, cut(-d, W * 1.5));
    }
    return c;
}
// The goal, seen from the side of the field.
void net(inout float3 c, float2 p, bool front) {
    float2 q = p - float2(Goal, G + .035); [branch] if (q.x < -.06 || q.x > .44) return; float shake_ = .010 * Roar * sin(T * 30 + q.y * 30); q.x += shake_ * ss(.1, .3, q.x);
    float top = .42 - .55 * max(q.x - .16, 0) - .10 * q.x, in_ = max(-q.x, max(q.x - .36, max(-q.y - .2 * q.x * 0, q.y - top)));
    if (!front) { float2 g = float2(q.x + .3 * q.y, q.y - .35 * q.x) * 26; float m = max(ss(.14, .05, abs(frac(g.x) - .5) * -1 + .5), ss(.14, .05, abs(frac(g.y) - .5) * -1 + .5)); c = lerp(c, .42, m * .42 * cut(in_, W)); }
    else { float d = min(seg(q, 0, float2(0, .42)).x, min(seg(q, float2(0, .42), float2(.16, .404)).x, seg(q, float2(.16, .02), float2(.16, .404)).x + .002)); c = lerp(c, lit(float3(.85, .86, .88), float3(-.3, .4, .85)), cut(d - .0078, W)); }
}
void player(inout float3 c, float2 p, int f, int kit) {
    [branch] if (!near_by(p, f)) return;
    Wear w; float3 skin = kit == 0 ? float3(.86, .52, .33) : kit == 9 ? float3(.95, .64, .46) : float3(.80, .50, .34), tone = kit == 9 ? float3(.16, .075, .035) : float3(.030, .022, .018);
    w.chest = kit == 0 ? float3(.66, .020, .030) : kit == 9 ? float3(.82, .84, .86) : kit == 1 ? float3(.050, .065, .24) : kit == 2 ? float3(.45, .95, .10) : float3(.92, .66, .05);
    w.belt = kit == 0 ? float3(.50, .012, .020) : kit == 9 ? float3(.030, .032, .045) : w.chest * .5; w.sleeve = w.chest; w.arm = skin; w.hand = kit == 2 ? float3(.9, .9, .92) : skin; w.glove = .86; w.thigh = w.belt; w.shin = kit == 9 ? float3(.80, .82, .85) : w.chest * .9; w.foot = kit == 0 ? float3(1.0, .75, .1) : kit == 9 ? float3(1.1, .28, .05) : float3(.9, .9, .9); w.boot = .93; w.stout = kit == 9 ? .98 : 1.03;
    arm(c, p, f, w, true); leg(c, p, f, w, true); leg(c, p, f, w, false); torso(c, p, f, w);
    float z = Tall(f), k = Seen(f); float2 a = Hip(f), b = Neck(f), up = normalize(b - a + 1e-6), e = p - lerp(a, b, .5), v = float2(dot(e, float2(up.y, -up.x)), dot(e, up)) / z;
    // Bare knees, the stripes of one shirt, the collar of the other, and their numbers.
    [loop] for (int i = 0; i < 2; i++) { int j = f + (i ? 9 : 7); float2 s = seg(p, lerp(K[j].xy, K[j].zw, .62), lerp(K[j].zw, K[j + 1].xy, .18)); if (i == 0) c = lerp(c, lit(skin, bulge((p - lerp(lerp(K[j].xy, K[j].zw, .62), lerp(K[j].zw, K[j + 1].xy, .18), s.y)) / (.052 * z))), cut(s.x - .050 * z, W) * k); }
    float in_ = cut(max(abs(v.x) - .080, abs(v.y - .02) - .125), W / z) * k; if (kit == 9) c = lerp(c, float3(.24, .56, .90) * (Fill + Key * .55), in_ * ss(.30, .42, abs(frac(v.x * 11 + .25) - .5)) * .95); 
    if (kit == 0) c = lerp(c, float3(.02, .30, .10) * (Fill + Key * .6), in_ * step(abs(v.y + .118), .020)); if (kit == 0 || kit == 9) { float2 g = (v - float2(0, .045)) / .030; g.x *= Face(f) > 0 ? 1 : 1; float n_ = kit == 0 ? digit(g, 7) : min(digit(g + float2(.75, 0), 1), digit(g - float2(.55, 0), 0)); c = lerp(c, kit == 0 ? float3(.95, .80, .25) : float3(.03, .035, .06), cut(n_ - .16, W / z / .030) * k * .95); }
    float2 q = heading(p, f); float px = headpx(f); skull(c, p, f, skin, tone, .05, .85);
    float face_ = length((q - float2(.62, -.34)) * float2(1, .92)) - (kit == 0 ? 1.02 : .96), h = max(length((q - float2(-.08, .10)) * float2(.97, .93)) - 1.05, max(-face_, -q.y - .25)); if (kit == 0) h = min(h, length((q - float2(.42, .92)) * float2(.9, 1.5)) - .40); 
    c = lerp(c, Line, cut(h - Pen / .112, px) * k * step(-.3, q.y)); c = lerp(c, lit(tone, normalize(float3(q.x * .6 * Face(f), q.y * .7, .6))) + tone * .7 * ss(.3, .7, n1(atan2(q.y, q.x) * 12)), cut(h, px) * k);
    if (kit == 9) { float bd = max(length((q - float2(.32, -.42)) * float2(.9, 1)) - .72, max(q.y + .30 - .25 * abs(q.x - .5), -(length(q - float2(.62, -.56)) - .16))); c = lerp(c, lit(tone * 1.3, float3(.1, -.1, .98)), cut(bd, px) * k * .92); }
    arm(c, p, f, w, false);
}
void football(inout float3 c, float2 p, float2 o, float a) {
    float2 q = (p - o) / .027; float r = length(q); [branch] if (r > 1.5) return; float2 s = turn(q, -a); float3 n = bulge(q * .98); float2 m = s * (1 + .35 * r * r), e = float2(atan2(m.y, m.x) / TAU * 5, length(m)); float spot = min(length(m) - .30, length(float2((frac(e.x) - .5) * e.y * 1.25, e.y - .98)) - .22); c = lerp(c, Line, cut((r - 1.14) * .027, W)); c = lerp(c, lit(lerp(.95, .030, cut(spot, W / .027)), n), cut((r - 1) * .027, W));
}
// The cup, and how the light runs over it.
void cup(inout float3 c, float2 p, float2 o, float a, bool big) {
    float2 q = (p - o) / .105; [branch] if (a <= 0 || dot(q, q) > 3) return; float d = big ? min(length(q - float2(0, .62)) - .36, max(abs(q.x) - .13 - .16 * sq(q.y * 1.3) - .05 * sin(q.y * 9), abs(q.y + .02) - .42)) : min(length(q - float2(0, .46)) - .40, max(abs(q.x) - .20, abs(q.y + .18) - .22)); float3 m = float3(1.0, .68, .16); float3 n = normalize(float3(q.x * 2.2, q.y * .6, .7)); c = lerp(c, Line, cut((d - .07) * .105, W) * a); c = lerp(c, lit(m, n) + m * (.25 + 1.3 * exp(-sq((q.x + q.y * .4 - 1.6 * sin(T * 1.9)) * 4))), cut(d * .105, W) * a); c = lerp(c, lit(float3(.05, .30, .14), n), cut(max(d, abs(q.y + .34) - .05) * .105, W) * a * big); c += a * float3(1.2, .8, .25) * .16 * exp(-length(q) * 1.6);
}
// A quiet room afterwards: a suitcase for a table, and the board on it.
float3 room(float2 p, inout float3 front, inout float cover) {
    float2 b = beyond(2); float3 c = lerp(float3(.13, .060, .035), float3(.050, .026, .030), ss(-.3, .5, b.y)) * (.85 + .25 * step(.5, frac(b.x * 5))); float lamp = length((b - float2(-.62, .22)) * float2(1, 1.1)), l2 = length((b - float2(.64, .22)) * float2(1, 1.1)); c += float3(1.1, .55, .20) * (.50 * exp(-lamp * 3.6) + .50 * exp(-l2 * 3.6));
    [loop] for (int s = 0; s < 2; s++) { float2 q = b - float2(s ? .64 : -.62, .19); float sh = max(abs(q.x) - .085 + .16 * q.y, abs(q.y) - .062); c = lerp(c, float3(1.9, 1.15, .50) * (.7 + .3 * ss(-.06, .05, -q.y)), cut(sh, W)); c = lerp(c, .05, cut(max(abs(q.x) - .005, abs(q.y + .25) - .19), W)); }
    // A shelf with what they have won.
    float2 h = b - float2(0, .165); c = lerp(c, float3(.17, .075, .035) + .05, cut(box(h, float2(.37, .008)), W)); c = lerp(c, float3(.17, .075, .035) + .05, cut(box(h - float2(0, .155), float2(.37, .008)), W)); [loop] for (int r = 0; r < 2; r++) { float2 v = h - float2(0, .008 + .155 * r); float n = clamp(floor(v.x / .056), -6, 5); v.x -= (n + .5) * .056; float g = min(length(v - float2(0, .052)) - .020, max(abs(v.x) - .010, abs(v.y - .018) - .018)); c = lerp(c, lit(float3(1.0, .66, .15), normalize(float3(v.x * 40, .3, .8))) * (.8 + .9 * exp(-sq((n + .5) * .056 * 4 - 1.7 * sin(T * .7)) * 9)), cut(g, W)); }
    c = lerp(c, float3(.090, .040, .030) * (.6 + .5 * step(.5, frac(p.x * 6 + p.y * 9))), cut(p.y - G - .010, W));
    // Seats.
    c = lerp(c, lit(float3(.24, .13, .085), normalize(float3(frac(p.x * 3) - .5, .5, .8))), cut(box(float2(abs(p.x) - .33, p.y - G - .045), float2(.105, .042)) - .012, W));
    float2 q = p - float2(0, G + .060); float cs = box(q, float2(.155, .066)) - .010; front = float3(.25, .115, .045) * (.75 + .4 * n2(p * 60)) * (Fill + Key * .8); front = lerp(front, float3(.62, .42, .17) * (Fill + Key), step(.93, abs(frac((q.x + q.y) * 16) - .5) * 2) * .5 + step(.93, abs(frac((q.x - q.y) * 16) - .5) * 2) * .5); front = lerp(front, float3(.80, .55, .20), cut(min(box(float2(abs(q.x) - .135, abs(q.y) - .048), float2(.014, .014)), box(q - float2(0, .058), float2(.016, .006))), W)); cover = cut(cs, W);
    // The board, from the side, and the pieces, which move one after the other.
    float bo = box(q - float2(0, .086), float2(.118, .0085)); front = lerp(front, lerp(float3(.09, .045, .025), float3(.85, .72, .50), step(.5, frac(p.x * 17))) * (Fill + Key * .9), cut(bo, W)); cover = max(cover, cut(bo, W));
    [loop] for (int i = 0; i < 9; i++) { float h0 = h11(i * 3.7), mv = floor((Move + i * .6) / 2.3), x = -.100 + .0245 * i + .012 * sin(mv * 2.1 + i), u = frac((Move + i * .6) / 2.3); float2 v = q - float2(x, .095); float hi = .030 + .018 * h0, pc = min(max(abs(v.x) - .0095 + .10 * v.y * step(v.y, .03), max(-v.y, v.y - hi * .6)), length(v - float2(0, hi * .78)) - .0085); pc = min(pc, max(abs(v.x) - .0028, abs(v.y - hi) - .008)); float k = cut(pc, W); front = lerp(front, lit(i % 2u ? float3(.85, .76, .60) : float3(.055, .035, .030), normalize(float3(v.x * 90, .2, .8))), k); cover = max(cover, k); }
    return c;
}

float4 paint(float2 p, float k) {
    t = K[0].x; HELD(CamNow, p)
    float3 c, front = 0; float cover = 0; KeyFrom = float3(-.42, .66, .62); RimFrom = float2(.75, .65);
    if (Place == 0) { c = above(p); c *= 1 - Dark; return float4(c, 1); }
    Key = float3(.98, 1.0, 1.06); Fill = float3(.17, .19, .24); Rim = float3(.65, .8, 1.1) * .7;
    if (Place == 2) { Key = float3(1.05, .68, .38); Fill = float3(.17, .095, .075); Rim = float3(1.2, .6, .22) * .7; KeyFrom = float3(.05, .55, .83); c = room(p, front, cover); player(c, p, SEVEN, 0); player(c, p, TEN, 9); c = lerp(c, front, cover); c *= 1 - Dark; return float4(c, 1); }
    c = pitch(p); [branch] if (Goal < 50) net(c, p, false);
    // The tunnel they come out of.
    [branch] if (t < 14) { float2 q = p - float2(0, G + .10); float in_ = max(abs(q.x) - .58, abs(q.y - .18) - .30); c = lerp(float3(.030, .034, .050) * (1 + .6 * step(.5, frac(p.x * 7))), c * 1.15, cut(in_, W * 2)); c += float3(.5, .65, 1.0) * .35 * ss(.012, .0, abs(in_)); c = lerp(c, float3(.10, .11, .14), cut(box(p - float2(0, G + .005), float2(.045, .075)) , W)); }
    football(c, p, float2(Ball.x, Ball.y), t < 14 ? 0 : Ball.z);
    [loop] for (int i = 2; i >= 0; i--) [branch] if (Seen(OTHER(i)) > 0) player(c, p, OTHER(i), (int)More(OTHER(i)));
    player(c, p, TEN, 9); player(c, p, SEVEN, 0);
    [branch] if (Trail.z > 0) { float2 s = seg(p, Trail.xy, Ball.xy); c += float3(.9, 1.0, 1.2) * .55 * ss(.022 * s.y + W, .0, s.x) * sq(s.y); football(c, p, Ball.xy, Ball.z); }
    [branch] if (Goal < 50) net(c, p, true);
    cup(c, p, float2(Cups.y, Cups.z + .065), Cups.x, false); cup(c, p, Cup2 + float2(0, .065), Cups.x, true);
    int2 w = those(BITS, p.x);
    [loop] for (int n = w.x; n < w.y; n++) { float s0 = T * 4 + K[n].w * 7; float2 e = turn(p - K[n].xy, s0 * .6); float r = K[n].z; e.y /= .2 + .8 * abs(cos(s0)); float h = h11(K[n].w); float3 hue = h < .25 ? float3(.85, .05, .05) : h < .5 ? float3(.28, .62, 1.0) : h < .75 ? .95 : float3(1.0, .75, .15); c = lerp(c, hue * (.45 + .6 * abs(cos(s0))), cut(box(e, float2(r, r * .62)), W)); }
    [branch] if (Rain > 0) c += Rain * rain(p, -.16) * (1 - .55 * Slow) * float3(.24, .28, .36);
    // The moment everybody will talk about: all else falls silent.
    c = lerp(c, dot(c, float3(.3, .6, .1)) * float3(.85, .95, 1.15), Slow * .45); c *= 1 - Dark;
    return float4(c, 1);
}
#include "frame.hlsli"
