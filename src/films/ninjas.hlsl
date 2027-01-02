// Naruto against Sasuke at the waterfall between two stone giants, two and a half minutes: fists and throwing stars, copies,
// a ball of fire, wind against lightning, the fox against the warrior of light, the last blows in the rain, and home.
#define SPP 3
#define SOFT float2(.34, .11)
#include "common.hlsli"
#include "figures.hlsli"

static float t;
#define PARTS 2
#define Home PLACE
#define Storm K[0].z
#define Rain K[0].w
#define CamNow K[1]
#define Dark K[1].w
#define Dawn K[2].x
#define White K[2].y
#define Fox K[3]
#define Spirit K[4]
#define Wind K[5]      // the ball in his hand
#define Bolt K[6]      // the lightning in the other's; when they meet, and how dark the middle of it becomes
#define Fire K[7]
#define Puff(i) K[8 + (i)]
#define Blow(i) K[11 + (i)]
#define Cloak K[13].x
#define Bomb K[13].yzw
#define NARUTO 14
#define SASUKE 25
#define CLONE(i) (36 + (i) * 11)
#define BITS 69
static const float G = -.36;

// One of the two stone giants, seen from the front: how far to its edge.
float stone(float2 q, float broken) {
    float x = abs(q.x), d = length(float2(x, (q.y + .055) * .92)) - .098;                // head, and hair to the shoulders
    d = min(d, max(x - .105 - .05 * ss(.0, -.16, q.y), max(q.y + .02, -q.y - .17)));
    d = smin(d, max(x - .215 + .25 * max(q.y + .20, 0), max(q.y + .150, -q.y - .55)), .03); // shoulders and body
    d = max(d, -(max(abs(x - .165) - .010, max(q.y + .26, -q.y - .5))));                 // the arms stand off
    return max(d, q.y + broken * (.20 + .13 * n1(q.x * 21 + 3) + .05 * n1(q.x * 63)));
}
// How high the cliffs stand, layer by layer. Far out to both sides, where a wide picture goes on, they open again.
float cliff(float x, int i) { float a = abs(x); return -.02 + .46 * ss(.17 + .12 * i, .42 + .2 * i, a) - .10 * i - (.20 + .26 * n1(x * 1.9 + 3)) * ss(.85, 1.35, a); }
float3 valley(float2 p) {
    float y = G + .004 * sin(p.x * 17 + T * 2) * (1 + Storm), d = y - p.y; bool wet = d > 0; float2 q = p;
    if (wet) { q.y = y + d * 1.6; q.x += (n2(float2(p.x * 8 + T * .4, d * 60 - T * 1.2)) - .5) * (.012 + .26 * d); }
    float2 b = (q - p) + beyond(4); float3 c = 0;
    float3 day = lerp(float3(.46, .60, .68), float3(.045, .19, .46), ss(-.15, .5, b.y)), grim = lerp(float3(.105, .105, .140), float3(.020, .022, .040), ss(-.15, .5, b.y)), rose = lerp(float3(.95, .46, .26), float3(.15, .17, .38), ss(-.18, .48, b.y));
    float3 sun = lerp(lerp(float3(1.1, .98, .80), float3(.16, .17, .24), Storm), float3(1.15, .62, .34), Dawn), air_ = lerp(lerp(float3(.30, .40, .47), float3(.055, .058, .085), Storm), float3(.48, .26, .24), Dawn);
    // Where the near cliff stands, nothing behind it needs to be worked out.
    float2 v1 = (q - p) + beyond(1.4); float wall = v1.y - cliff(v1.x, 1);
    [branch] if (wall > -.005) {
    c = lerp(lerp(day, grim, Storm), rose, Dawn);
    float2 g = float2(b.x * 1.3 + T * (.012 + .05 * Storm), b.y * 3.4); float n = fbm(g, 4), n_ = fbm(g + float2(.12, .3), 3);
    c = lerp(c, lerp(air_ * .55, sun * .62 + air_ * .4, saturate(.42 + (n - n_) * 3.4)), ss(.60 - .34 * Storm, .86 - .28 * Storm, n + .10 * b.y));
    float fl = Storm * step(.90, h11(floor(T * 2.3))) * ss(.0, .4, h11(floor(T * 19))); c += fl * float3(.35, .38, .60) * (.4 + n);
    }
    // Cliffs to both sides, in layers, with pines on their edge.
    [loop] for (int i = 0; i < 2; i++) {
        float2 v = (q - p) + beyond(2.1 - .7 * i); float top = cliff(v.x, i) + .05 * n1(v.x * 5 + i * 9) + .022 * tri(v.x * 15 + i) * n1(v.x * 31);
        float e = v.y - top; [branch] if (e > W * 2 || (i == 0 && wall < -.005)) continue;
        float big = n2(float2(v.x * 9, v.y * 2.6) + i * 5), cr = big * .6 + n2(float2(v.x * 26, v.y * 7)) * .4, side = saturate(.5 + (n2(float2(v.x * 9 - .5, v.y * 2.6) + i * 5) - big) * 2.4);
        float3 rock = lerp(float3(.13, .115, .105), float3(.34, .30, .25), cr) * (air_ * .9 + sun * .62 * side); rock = lerp(rock, float3(.060, .125, .045) * (air_ + sun * .7), ss(-.085, -.02, e) * ss(.35, .55, n2(v * float2(23, 15))));
        c = lerp(c, lerp(rock, air_, .45 - .32 * i), cut(e, W * 1.5));
    }
    // The fall.
    float fx = q.x / .205; if (Half > 1.3 && abs(q.x) > 1) { float2 o = q.x < 0 ? float2(-1.62, .07) : float2(2.02, .06); fx = (q.x - o.x) / (q.y < o.y + .03 * n1(q.x * 30) ? .075 : 0.0001); }
    float edge_ = 1 - .10 * n1(q.y * 9 + T * 3) - .03 * n1(q.y * 31 + T * 7); [branch] if (abs(fx) < 1.1) {
        float s = n2(float2(q.x * 36, q.y * 2.4 + T * 1.7)) * .55 + n2(float2(q.x * 88, q.y * 5 + T * 3.1)) * .45, fa = ss(edge_, edge_ - .14, abs(fx)) * step(q.y, .30 + .03 * n1(q.x * 20));
        c = lerp(c, lerp(air_ * .75, sun * .85 + air_, ss(.30, .78, s)), fa * (.80 + .2 * s));
    }
    [branch] if (abs(q.x) < 1.3 && q.y < .10) { float mist = fbm(float2(q.x * 3.2 + T * .05, q.y * 4 - T * .22), 3); c = lerp(c, sun * .55 + air_ * .8, ss(.34, .0, q.y - G + .10 * (1 - mist)) * exp(-sq(q.x * 2.1)) * mist * 1.1); }
    // A rainbow in it while the sun is out.
    float rb = length(q - float2(.10, G - .06)) - .42; c += (1 - Storm) * (1 - Dawn) * .11 * saturate(1 - abs(rb / .030 - float3(.8, 0, -.8))) * ss(G, .1, q.y) * ss(.55, .1, abs(q.x));
    // The giants.
    float hit = ss(85.4, 86.2, t); [loop] for (int s = 0; s < 2; s++) {
        float2 v = q - float2(s ? .56 : -.56, .060); [branch] if (abs(v.x) > .26) continue;
        float e = stone(v, hit); [branch] if (e > W * 2) continue;
        float cr = n2(v * 19 + s * 7) * .6 + n2(v * 47) * .4, r = saturate(.5 - v.x * (s ? 2.2 : 2.2)); float3 st = lerp(float3(.34, .325, .30), float3(.60, .57, .51), cr) * (air_ * .75 + sun * (.18 + .62 * r) * ss(.0, -.03, e)); st *= 1 - .75 * ss(-.012, -.002, e);
        // Faces under long hair, folded hands, a little moss.
        float face_ = length((v + float2(0, .068)) * float2(1, .84)) - .058; st *= 1 - .45 * ss(.006, .0, abs(face_)) - .30 * step(0, face_) * step(-.16, v.y) * step(.5, frac(v.x * 46));
        st *= 1 - .75 * cut(box(float2(abs(v.x) - .026, v.y + .058), float2(.013, .0035)), W) - .6 * cut(box(v + float2(0, .102), float2(.017, .003)), W) - .30 * cut(box(v + float2(0, .078), float2(.004, .014)), W);
        st *= 1 - .6 * ss(.008, .002, abs(length((v + float2(0, .31)) * float2(1, 1.25)) - .060)) - .5 * ss(.006, .002, abs(abs(v.x) - .095 + .1 * (v.y + .3))) * ss(-.18, -.22, v.y);
        st = lerp(st, float3(.08, .15, .05) * (air_ + sun * .6), ss(.66, .82, n2(v * 27 + 3)) * .5 * ss(.3, .6, n2(v * 7))); c = lerp(c, lerp(st, air_, .12), cut(e, W * 1.4));
    }
    if (wet) {
        c = c * lerp(float3(.50, .66, .72), float3(.62, .58, .62), Dawn) + sun * float3(.05, .09, .10) * .35; float s = n2(float2(p.x * 24 - T * .6, d * 130 + T)) ; c += sun * .30 * ss(.72, .95, s) * (.4 + exp(-sq(p.x * 2.6)));
        // Rings where they stand on it.
        [loop] for (int f = 0; f < 2; f++) { float2 o = Hip(f ? SASUKE : NARUTO), e = float2(p.x - o.x, d * 4.2); float r = length(e); c += sun * .34 * ss(.5, .2, o.y - G) * ss(.022, .0, abs(frac(r * 5 - T * 1.3) - .5) * .2) * exp(-r * 7) * (1 - Dawn); }
        c += Rain * .30 * air_ * 3 * ss(.85, .98, n2(float2(p.x * 60, d * 160) + floor(T * 14) * 3.7));
    }
    // In the morning they lie on a slab of rock.
    [branch] if (Dawn > 0 && t > 116) { float e = max(p.y - G - .012 * n1(p.x * 9) + .8 * max(abs(p.x) - .56, 0), -1); float cr = n2(p * float2(12, 40)) * .6 + n2(p * float2(40, 90)) * .4; c = lerp(c, lerp(float3(.13, .12, .125), float3(.36, .33, .32), cr) * (air_ + sun * (.35 + .5 * ss(-.02, .0, e))), cut(e, W * 1.4)); }
    return c;
}
// The gate of the village, the mountain with its faces, and the road that leads in.
float3 village(float2 p) {
    float2 b = beyond(5); float3 sun = float3(1.15, .92, .62), air_ = float3(.42, .46, .46);
    float3 c = lerp(float3(.86, .62, .38), float3(.090, .29, .56), ss(-.20, .46, b.y)); float cl = fbm(float2(b.x * 1.4 + T * .01, b.y * 4.5 + 2), 4); c = lerp(c, sun * .9, ss(.52, .78, cl) * .7);
    float2 v = beyond(3.2); float top = .165 + .03 * n1(v.x * 9) - .55 * max(abs(v.x - .02) - .44, 0), e = v.y - top;
    [branch] if (e < W * 2) {
        float k = v.x * 4.6 + .4, n = floor(k); float2 f = float2((k - n - .5) / 4.6, v.y - .045); float in_ = length(f * float2(1, .80)) - .075, br = f.y - .035 - .1 * abs(f.x);
        float3 rock = float3(.46, .36, .27) * (air_ * .6 + sun * (.40 + .45 * n2(v * 17))); rock *= 1 + .30 * ss(.0, -.04, in_) * (f.x < 0 ? 1 : -.8); rock *= 1 - .55 * cut(min(box(float2(abs(f.x) - .030, f.y - .012), float2(.014, .004)), min(box(f + float2(0, .036), float2(.020, .003)), box(f + float2(0, .008), float2(.005, .016)))), W); rock *= 1 - .30 * ss(.010, .0, abs(in_)); 
        c = lerp(c, lerp(rock, air_, .25), cut(e, W * 1.5));
    }
    // Roofs and trees of the village.
    [loop] for (int i = 0; i < 2; i++) { float2 u = beyond(2.2 - .7 * i); float x = u.x * (4 + i) + i * 3.3, n = floor(x), h = -.16 + .10 * h11(n * 2.3 + i) - .07 * i, f = abs(frac(x) - .5), r = u.y - h - .05 * ss(.5, .0, f); float3 w = lerp(float3(.62, .48, .32), float3(.66, .56, .44), h11(n + 5)), roof = lerp(float3(.50, .13, .06), float3(.10, .26, .32), step(.55, h11(n + 9))); w *= 1 - .6 * cut(max(abs(f - .2) - .05, abs(u.y - h + .05) - .018), W * 2); float3 s = lerp(w, roof, step(h - .012, u.y)) * (air_ * .5 + sun * .50); s = lerp(s, float3(.075, .19, .050) * (air_ + sun * .8) * (.6 + .8 * n2(u * 30)), step(h11(n + 3), .30)); c = lerp(c, lerp(s, air_, .30 - .2 * i), cut(r - step(h11(n + 3), .30) * .03 * n1(u.x * 40), W * 1.4)); }
    float y = G + .012, d = y - p.y; float2 g = float2(p.x / (d + .16), .16 / (d + .16)); float3 road = lerp(float3(.20, .29, .085), float3(.60, .47, .31), ss(.95, .60, abs(g.x + .3 * (n2(g * float2(2, 9)) - .5)))) * (.62 + .6 * n2(g * float2(5, 21))) * (air_ * .5 + sun * .42);
    road *= 1 - .5 * ss(.06, .0, abs(p.y - G)) * (exp(-sq((p.x - Hip(NARUTO).x - .05) / .12)) + exp(-sq((p.x - Hip(SASUKE).x - .05) / .12))); c = lerp(c, road, cut(-d, W * 1.5));
    // The gate itself.
    float x = abs(p.x); float post = min(box(float2(x - .66, p.y + .02), float2(.050, .40)), box(float2(x - .80, p.y + .06), float2(.030, .36))), beam_ = box(p - float2(0, .335), float2(.90, .026)), roof = max(abs(p.y - .405 - .05 * x * x) - .034, x - .98), leaf = max(x - .612, max(x < .50 ? 1 : -1, abs(p.y + .07) - .28));
    float3 wood = float3(.34, .15, .070) * (.7 + .5 * n2(float2(p.x * 60, p.y * 6))) * (air_ * .5 + sun * .55);
    c = lerp(c, float3(.050, .20, .110) * (air_ + sun) * (.7 + .5 * step(.5, frac(p.y * 30))), cut(leaf, W)); c = lerp(c, wood, cut(min(post, beam_), W)); c = lerp(c, float3(.10, .25, .16) * (.6 * air_ + sun * .7) * (.7 + .4 * step(.5, frac(p.x * 24))), cut(roof, W));
    float2 m = p - float2(0, .335); c = lerp(c, float3(.80, .74, .60) * (air_ * .4 + sun * .6), cut(length(m) - .050, W)); c = lerp(c, float3(.60, .05, .03), cut(abs(length(m + float2(.004, 0)) - .024 - .010 * frac(atan2(m.y, m.x) / TAU)) - .0055, W)); return c;
}

void band(inout float3 c, float2 q, int f, float px) {
    float e = max(abs(q.y - .36 - .04 * q.x) - .15, length(q * float2(1, .9)) - 1.05); c = lerp(c, lit(float3(.022, .030, .085), bulge(float2(q.x * Face(f), q.y - .36) * .9)), cut(e, px) * Seen(f));
    e = max(box(q - float2(.50, .385), float2(.34, .09)) - .02, length(q * float2(1, .9)) - 1.06); c = lerp(c, lit(float3(.62, .66, .72), normalize(float3(.3, .5 + q.y, .8))) + .15 * ss(.06, .0, abs(q.x - .36)), cut(e, px) * Seen(f));
}
void naruto(inout float3 c, float2 p, int f) {
    [branch] if (!near_by(p, f)) return;
    float3 skin = float3(.98, .66, .46); Wear w; w.chest = float3(1.05, .33, .030); w.belt = float3(.022, .022, .030); w.sleeve = float3(.026, .026, .036); w.arm = w.chest; w.hand = skin; w.glove = .86; w.thigh = w.chest * .97; w.shin = w.thigh; w.foot = float3(.020, .022, .040); w.boot = .82; w.stout = 1.02;
    arm(c, p, f, w, true); leg(c, p, f, w, true); leg(c, p, f, w, false); torso(c, p, f, w);
    float z = Tall(f), k = Seen(f), px = headpx(f); float2 b = Neck(f), a = Hip(f), up = normalize(b - a);
    float yoke = max(length((p - b + up * .045 * z) * float2(1, 1)) - .088 * z, 0); c = lerp(c, lit(w.sleeve, bulge((p - b + up * .045 * z) / (.09 * z))), cut(length(p - b + up * .030 * z) - .070 * z, W) * k);
    c = lerp(c, w.sleeve * (Fill + Key * .5), ss(W * 1.4, 0, seg(p, a + float2(Face(f) * .030 * z, .02 * z), b + float2(Face(f) * .040 * z, -.06 * z)).x) * k);
    float2 q = heading(p, f); float d = spikes(q / float2(.84, .80), .74); float3 tone = float3(1.10, .70, .085);
    c = lerp(c, Line, cut(d - Pen / .112, px) * k); skull(c, p, f, skin, tone * .5, .18, .95);
    [loop] for (int i = 0; i < 3; i++) c = lerp(c, skin * .22, cut(seg(q, float2(.05 - .03 * i, -.22 - .13 * i), float2(.30 - .02 * i, -.25 - .12 * i)).x - .018, px) * k * .8);
    float face_ = length((q - float2(.50, -.38)) * float2(1, .90)) - .82, hair = max(d, -face_);
    c = lerp(c, tone * (Fill * 1.3 + Key * .62) * (.66 + .50 * ss(.1, 1.7, q.y) + .3 * ss(.10, .0, abs(d + .14))) + Rim * .3 * ss(-.16, -.02, hair), cut(hair, px) * k); band(c, q, f, px);
    arm(c, p, f, w, false);
}
void sasuke(inout float3 c, float2 p, int f) {
    [branch] if (!near_by(p, f)) return;
    float3 skin = float3(.95, .72, .58); Wear w; w.chest = float3(.60, .61, .68); w.belt = float3(.30, .095, .50); w.sleeve = w.chest; w.arm = float3(.050, .060, .14); w.hand = skin; w.glove = .80; w.thigh = float3(.035, .044, .105); w.shin = w.thigh; w.foot = float3(.030, .030, .045); w.boot = .74; w.stout = .96;
    arm(c, p, f, w, true); leg(c, p, f, w, true); leg(c, p, f, w, false); torso(c, p, f, w);
    float z = Tall(f), k = Seen(f), px = headpx(f); float2 a = Hip(f), b = Neck(f), up = normalize(b - a);
    // The open collar, and the rope round his waist.
    c = lerp(c, skin * (Fill + Key * .55), cut(max(abs(dot(p - b, float2(up.y, -up.x)) - Face(f) * .035 * z) - .020 * z * saturate(1 + dot(p - b, up) / (.17 * z)), abs(dot(p - b, up) + .09 * z) - .08 * z), W) * k);
    float2 s = seg(p, a + up * .035 * z - float2(.07, 0) * z, a + up * .035 * z + float2(.07, 0) * z); c = lerp(c, lit(w.belt * (.7 + .5 * step(.5, frac(s.y * 9 + p.y * 30))), float3(0, .3, .95)), cut(s.x - .020 * z, W) * k);
    float2 q = heading(p, f), h = turn(q, -.30); float d = spikes(h / float2(.86, .84), .10); d = min(d, min(seg(q, float2(.25, .75), float2(.12, -.52)).x - .13 * (1 - .5 * ss(0, -.5, q.y)), seg(q, float2(.70, .70), float2(.98, -.30)).x - .10)); float3 tone = float3(.026, .030, .060);
    c = lerp(c, Line, cut(d - Pen / .112, px) * k); skull(c, p, f, skin, tone, .30, .80);
    // His eyes turn red when it becomes serious.
    float e0 = step(13.8, t) * step(t, 117); [loop] for (int i = 0; i < 2; i++) { float2 e = q - float2(i ? .80 : .33, -.03); e.x /= i ? .62 : 1; c += k * e0 * float3(1.6, .05, .03) * 1.3 * ss(.13, .05, length(e)); }
    float face_ = length((q - float2(.52, -.36)) * float2(1, .92)) - .80, hair = max(d, -max(face_, -min(abs(q.x - .18) - .10, 9)));
    c = lerp(c, tone * (Fill * 1.5 + Key) * (.8 + 1.6 * ss(.10, .0, abs(d + .15))) + Rim * .35 * ss(-.16, -.02, hair), cut(hair, px) * k);
    arm(c, p, f, w, false);
}
// The fox: a head of fire with long ears, and tails that never rest.
void fox(inout float3 c, float2 p, float4 o) {
    float2 q = p - o.xy; float a = o.z; [branch] if (abs(q.x) > .80) return;
    float n = n2(float2(q.x * 9, q.y * 7 - T * 3)) * .6 + n2(float2(q.x * 23, q.y * 17 - T * 6)) * .4, tail = 9;
    [loop] for (int i = 0; i < 6; i++) { float b = 2.1 + i * .33 + .10 * sin(T * 1.1 + i * 1.7); float2 v = float2(-.06, -.24); [loop] for (int j = 0; j < 4; j++) { float2 u = v + float2(cos(b), sin(b)) * .15; tail = min(tail, seg(q, v, u).x - .040 * (1 - .20 * j) - .012 * n); b -= .32 + .15 * sin(T * 1.3 + i + j); v = u; } }
    float3 fire_ = lerp(float3(1.0, .16, .02), float3(1.5, .72, .12), ss(.35, .8, n)); c = lerp(c, fire_ * .62, cut(tail, W * 2) * a * .88); c += a * float3(1.2, .28, .04) * .30 * exp(-max(tail, 0) * 16);
    float d = length((q - float2(.02, -.22)) / float2(1, 1.25)) - .17; d = smin(d, length((q - float2(.10, .10)) / float2(1.05, .92)) - .125, .07); d = smin(d, seg(q, float2(.15, .07), float2(.30, .035)).x - .050 + .05 * (q.x - .15), .05);
    [loop] for (int e = 0; e < 2; e++) { float2 r = seg(q, float2(.05 + .07 * e, .18), float2(-.06 + .09 * e, .41)); d = smin(d, r.x - .036 * (1 - r.y), .02); }
    d = min(d, seg(q, float2(.10, -.16), float2(.30 + .12 * o.w, -.17 + .10 * sin(T * 1.7))).x - .050); d -= .018 * (n - .4);
    c = lerp(c, lerp(float3(1.1, .25, .025), float3(1.9, 1.05, .24), ss(-.02, -.10, d) * .5 + .5 * n) * .85, cut(d, W * 1.5) * a); c += a * float3(1.3, .36, .05) * (.55 * exp(-max(d, 0) * 13) + .6 * ss(.012, .0, abs(d)));
    float2 y = q - float2(.165, .125); c = lerp(c, .01, cut(max(abs(y.y - .35 * y.x) - .016, abs(y.x) - .040), W) * a); c += a * float3(1.9, .12, .05) * ss(.011, .004, length(y)); float m = max(abs(q.y - .030 - .10 * (q.x - .2)) - .010 - .020 * o.w, abs(q.x - .245) - .070); c = lerp(c, .02, cut(m, W) * a); c = lerp(c, 1.1, cut(max(m + .002, .010 - abs(frac(q.x * 30) - .5) * .05), W) * a * .8);
}
// The warrior of light: armour and wings of violet fire round whoever it guards.
void spirit(inout float3 c, float2 p, float4 o) {
    float2 q = p - o.xy; q.x = -q.x; float a = o.z; [branch] if (abs(q.x) > .80) return;
    float n = n2(float2(q.x * 11 + 4, q.y * 8 - T * 2.6)) * .6 + n2(float2(q.x * 27, q.y * 19 - T * 5)) * .4, wing = 9;
    [loop] for (int i = 0; i < 4; i++) { float b = 2.25 + i * .34 + .06 * sin(T * 1.6); wing = min(wing, max(abs(dot(q - float2(-.08, .06), float2(-sin(b), cos(b))) + .10 * sq(length(q - float2(-.08, .06)))) - .050 + .07 * length(q - float2(-.08, .06)), abs(dot(q - float2(-.08, .06), float2(cos(b), sin(b))) - .26) - .25)); }
    c = lerp(c, float3(.17, .055, .46) * (.6 + n), cut(wing, W * 1.5) * a * .72); c += a * float3(.42, .16, 1.1) * .8 * ss(.010, .0, abs(wing));
    float d = length((q - float2(0, -.16)) / float2(1, 1.45)) - .155; d = smin(d, length(q - float2(-.10, .08)) - .085, .03); d = smin(d, length(q - float2(.11, .07)) - .080, .03); float head_ = length((q - float2(.035, .215)) / float2(.92, 1)) - .082; head_ = min(head_, seg(q, float2(.08, .215), float2(.20, .195)).x - .020 * (1 - .5 * ss(.1, .2, q.x))); head_ = min(head_, seg(q, float2(-.02, .28), float2(-.10, .42)).x - .022 * (1 - ss(.28, .44, q.y))); head_ = min(head_, seg(q, float2(.05, .29), float2(.06, .43)).x - .020 * (1 - ss(.28, .45, q.y)));
    float sw = -.35 + 1.15 * o.w + .08 * sin(T * 1.2); float2 hand = float2(.27 + .05 * o.w, -.05), dir = float2(cos(.9 - sw), sin(.9 - sw)); float arm_ = min(seg(q, float2(.12, .06), float2(.21, -.07)).x, seg(q, float2(.21, -.07), hand).x) - .038, blade = seg(q, hand - dir * .06, hand + dir * .50).x - .016 * (1 - .8 * ss(.2, .5, dot(q - hand, dir)));
    d = min(min(d, head_), arm_); float pl = ss(.012, .0, abs(frac((q.y + .15 * abs(q.x)) * 9) - .5) * .12); float3 v = float3(.22, .075, .62) * (.45 + .9 * n) + float3(.30, .14, .8) * pl * .5;
    c = lerp(c, v, cut(d, W * 1.5) * a * .88); c += a * float3(.50, .20, 1.3) * (.95 * ss(.011, .0, abs(d)) + .42 * exp(-max(d, 0) * 13)); c = lerp(c, float3(1.2, .85, 1.9), cut(blade, W * 1.2) * a); c += a * float3(.55, .25, 1.4) * .6 * exp(-max(blade, 0) * 30);
    c += a * float3(1.9, 1.5, .4) * ss(.012, .004, length(q - float2(.075, .232)));
}

float4 paint(float2 p, float k) {
    t = K[0].x; HELD(CamNow, p)
    float3 c; KeyFrom = float3(-.52, .60, .61); RimFrom = float2(.8, .6);
    if (Home > .5) { c = village(p); Key = float3(.98, .82, .60); Fill = float3(.20, .22, .22); Rim = float3(1.1, .8, .45) * .4; }
    else { c = valley(p); Key = lerp(lerp(float3(.96, .88, .74), float3(.40, .42, .55), Storm), float3(1.0, .64, .42), Dawn); Fill = lerp(lerp(float3(.19, .24, .29), float3(.085, .088, .13), Storm), float3(.20, .15, .18), Dawn); Rim = lerp(float3(.5, .6, .7), float3(.25, .28, .42), Storm); }
    [branch] if (Fox.z > 0) { fox(c, p, Fox); spirit(c, p, Spirit); }
    // Light of fire, wind and lightning on both of them.
    Rim += Fire.w * float3(1.7, .6, .12) + Wind.w * float3(.3, .6, 1.2) * .7;
    [loop] for (int i = 0; i < 3; i++) [branch] if (Seen(CLONE(i)) > 0) naruto(c, p, CLONE(i));
    c += aura(p, NARUTO, float3(1.5, .42, .05), Cloak, .13) + aura(p, SASUKE, float3(.45, .14, 1.3), Cloak, .13);
    sasuke(c, p, SASUKE); naruto(c, p, NARUTO);
    [loop] for (int i1 = 0; i1 < 3; i1++) smoke(c, p, Puff(i1).xy, Puff(i1).z, .24, float3(.86, .88, .90));
    [branch] if (Wind.w > 0) {
        float3 far = float3(.55, .32, 1.4); float dk = Bolt.w * Bolt.z;
        c += orb(p, float4(Wind.xyz, Wind.w), lerp(float3(.10, .42, 1.5), far, .5 * Bolt.z), 1);
        [loop] for (int i = 0; i < 4; i++) { float a = TAU * h11(i * 3.3 + floor(T * 17)), l = (.10 + .12 * h11(i + floor(T * 17) * 2)) * (1 + 2.0 * Bolt.z); c += Wind.w * spark(p, Bolt.xy, Bolt.xy + float2(cos(a), sin(a)) * l, i + floor(T * 17), float3(.45, .65, 1.6)); }
        float2 e = p - Bolt.xy; c += Wind.w * float3(.5, .7, 1.7) * (1.4 * exp(-dot(e, e) * 2600) + .40 * exp(-length(e) * 13));
        // When both meet, a sphere grows between them, and its middle turns black.
        [branch] if (Bolt.z > 0) { float R = .05 + .42 * dk, r = length(e), n = n2(float2(atan2(e.y, e.x) * 5, r * 9 - T * 5)); c = lerp(c, e.x < 0 ? float3(.10, .32, 1.1) * (.5 + n) : float3(.34, .12, 1.0) * (.5 + n), cut(r - R, W * 3) * .55); c = lerp(c, .004, cut(r - R * ss(.35, 1, dk) * .86, W * 4)); c += float3(.85, .90, 1.6) * (1.5 * exp(-sq((r - R) / (.010 + .02 * dk))) + .35 * exp(-abs(r - R) * 11)); }
    }
    [branch] if (Fire.w > 0) {
        float2 e = (p - Fire.xy) / Fire.z; float r = length(e), a = atan2(e.y, e.x), n = fbm(float2(e.x * 2.2 + T * 1.5, e.y * 2.2 - T * 2.4), 4), d = r - .62 - .62 * n;
        float h = ss(.25, -.62, d); c = lerp(c, lerp(float3(.9, .09, .01), lerp(float3(1.9, .58, .06), float3(2.6, 1.9, .9), ss(.55, 1, h)), ss(.1, .6, h)), ss(.05, -.12, d) * Fire.w); c += Fire.w * float3(1.6, .48, .08) * .50 * exp(-max(d, 0) * 2.8);
        float2 m = Head(SASUKE) + float2(Face(SASUKE) * .05, -.015), s = seg(p, m, Fire.xy); c += Fire.w * float3(2.0, .8, .15) * ss(.02 + .20 * s.y, .0, s.x - .02 * n) * .8;
    }
    int2 w = those(BITS, p.x);
    [loop] for (int n = w.x; n < w.y; n++) {
        float2 e = p - K[n].xy; float r = K[n].z; [branch] if (dot(e, e) > 9 * r * r) continue;
        if (K[n].w < 30) { float2 q = turn(e, T * 26 + K[n].w); float a = frac(atan2(q.y, q.x) / TAU * 4) - .5, s = length(q) - r * (1.15 - 1.55 * abs(a)); c = lerp(c, lit(float3(.34, .36, .42), float3(.2, .5, .8)) + .15, cut(max(s, r * .18 - length(q)), W)); }
        else if (K[n].w < 60) c += .8 * (Fill * 2 + Key * .5) * exp(-dot(e, e) / (r * r) * 1.6);
        else { float s0 = T * 2 + K[n].w * 7; float2 q = turn(e, s0); q.y /= .25 + .75 * abs(cos(s0 * 1.3)); float u = q.x / r, lf = max(abs(q.y) - r * .46 * (1 - u * u), abs(q.x) - r); c = lerp(c, lit(h11(K[n].w) < .6 ? float3(.16, .46, .09) : float3(.70, .46, .08), normalize(float3(q / r, .8))), cut(lf, W)); }
    }
    [loop] for (int i2 = 0; i2 < 2; i2++) c += blow(p, Blow(i2).xy, Blow(i2).z, Blow(i2).w, float3(1.2, 1.0, .7));
    [branch] if (Rain > 0) c += Rain * rain(p, -.24) * float3(.16, .18, .25);
    // A black ball, gathered before the fox's mouth, and cut in two; both halves burst behind the mountains.
    [branch] if (Bomb.z > 0) { float2 e = p - Bomb.xy; float r = length(e) / Bomb.z, n = n2(e / Bomb.z * 2 + T * 3); c = lerp(c, lerp(float3(.010, .002, .016), float3(.30, .020, .14), ss(.5, 1, r) * n), cut((r - 1) * Bomb.z, W * 1.5)); c += float3(1.2, .12, .45) * (.9 * exp(-sq((r - 1.04) * 9)) + .30 * exp(-max(r - 1, 0) * 2)); }
    [branch] if (t > 73.6 && t < 76.4) { float u = t - 73.7; [loop] for (int s = -1; s <= 1; s += 2) { float2 e = p - float2(s * (Half > 1.3 ? 1.35 : .66) , -.02); float r = length(e), R = .55 * (1 - exp(-max(u, 0) * 2.4)); c += step(0, u) * float3(1.5, .55, .35) * (1.1 * ss(R + .02, R - .2, r) * exp(-u * 2.2) + .9 * exp(-sq((r - R) / .03)) * exp(-u * 1.8)); } }
    c = c * (1 - .5 * White) + White * float3(.50, .53, .62); c *= 1 - Dark;
    return float4(c, 1);
}
#include "frame.hlsli"
