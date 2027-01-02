// Goku against Saitama, two and a half minutes: a quarrel in the desert that goes through three rocks, up above the clouds,
// by way of the Moon, and ends over noodles.
#define SPP 3
#define SOFT float2(.34, .11)
#include "common.hlsli"
#include "figures.hlsli"

static float t;
#define PARTS 3
#define Place PLACE // 0 the desert and the air above it, 1 the Moon, 2 the noodle stall
#define High K[0].z         // how high above the land
#define White K[0].w
#define CamNow K[1]
#define Dark K[1].w
#define Dusk K[2].x
#define Night K[2].y
#define Gone K[2].z         // how far the land has raced past, and how fast it does
#define Race K[2].w
#define Power K[3].x
#define Hue K[3].y
#define Burn K[3].z
#define Cape K[4].xy
#define Serious K[4].z
#define Bag K[4].w
#define Wave K[5]
#define WaveOn K[6].x
#define Gather K[6].y
#define WaveWide K[6].z
#define Ball K[7]
#define Blow(i) K[8 + (i)]
#define GOKU 14
#define SAITAMA 25
#define DUST 50
#define BITS 66
static const float G = -.40;

// Flat-topped rocks, `i` the layer: how high they stand at x.
float mesa(float x, int i) { float v = n1(x * 1.7 + i * 13.7) + .10 * n1(x * 9 + i); return .17 * ss(.46, .54, v) + .10 * ss(.66, .71, v) + .015 * n1(x * 14); }

float3 heaven(float2 b) {
    float h = b.y + High * .55;
    float3 day = lerp(lerp(float3(.72, .36, .135), float3(.235, .285, .40), ss(-.22, .14, h)), float3(.022, .075, .27), ss(-.05, .70, h));
    float3 eve = lerp(lerp(float3(.95, .25, .055), float3(.29, .070, .15), ss(-.22, .10, h)), float3(.022, .017, .085), ss(-.02, .50, h));
    float3 dark = lerp(float3(.030, .040, .090), float3(.004, .007, .026), ss(-.25, .4, h));
    float3 c = lerp(lerp(day, eve, Dusk), dark, Night);
    c = lerp(c, float3(.002, .003, .010), ss(.9, 2.2, High + b.y * .5));
    float out_ = max(Night, ss(.8, 1.9, High));
    [branch] if (out_ > 0) c += out_ * stars(b * 12 + 4, .22, .070) * float3(.9, .95, 1.1) * 1.2;
    // The sun, low over the land.
    float2 s = b - float2(.62, lerp(.16, -.10, Dusk) - High * .42);
    c += (1 - Night) * lerp(float3(1.3, .78, .36), float3(1.5, .42, .11), Dusk) * (.34 * exp(-length(s) * 3.6) + 2.2 * cut(length(s) - .060, W * 2));
    return c;
}

float3 desert(float2 p) {
    float2 b = beyond(3.5);
    float3 c = heaven(b), air_ = lerp(lerp(float3(.52, .285, .165), float3(.38, .105, .085), Dusk), float3(.020, .026, .060), Night);
    float3 sun = lerp(lerp(float3(1.22, .80, .47), float3(1.20, .36, .13), Dusk), float3(.10, .13, .24), Night);
    // Long clouds, and above them a sea of clouds to fight over.
    float cl = fbm(float2(b.x * 1.1 + T * .012 + 3, (b.y + High * .5) * 5.5), 3);
    c = lerp(c, air_ * .5 + sun * .55, ss(.52, .80, cl) * ss(-.05, .16, b.y + High * .5) * .55 * (1 - ss(1.1, 1.6, High)) * (1 - Night * .7));
    [branch] if (High < .8) {
        [loop] for (int i = 0; i < 3; i++) {
            float deep = .32 + .24 * i, x = (p.x + Gone * (.35 + .5 * i)) * deep + i * 5.3, foot = -.235 - .045 * i - High * (.35 + .35 * i);
            float m = mesa(x, i), top = foot + m * (.75 + .30 * i), d = p.y - top;
            [branch] if (d > W * 2) continue;
            float side = saturate(.5 + (mesa(x - .02, i) - mesa(x + .02, i)) * 7), strata = n1((p.y - foot) * (70 - 14 * i) + n1(x * 5) * 3);
            float3 rock = lerp(float3(.40, .155, .070), float3(.60, .30, .15), strata) * (.24 * air_ + sun * (.16 + .62 * side * ss(.0, .05, m)));
            c = lerp(c, lerp(rock, air_ * .62, .62 - .26 * i), cut(d, W * 1.4));
        }
        // The ground, cracked by the heat, and dented by what falls on it.
        float y = G + .028 - High * 1.15, dent = .030 * exp(-sq(p.x * 3.2)) * ss(114.4, 115, t); y -= dent;
        float2 g = float2((p.x + Gone * 2.2) / (y - p.y + .16), .16 / (y - p.y + .16));
        float k = n2(g * float2(1.6, 9)) * .55 + n2(g * float2(4.1, 23)) * .45, cr = ss(.06, .0, abs(n2(g * float2(2.3, 11) + 7) - .5)) * (.6 + .6 * ss(114.4, 115, t));
        float3 soil = lerp(float3(.36, .165, .080), float3(.58, .32, .17), k) * (.30 * air_ + sun * .48) * (1 - .55 * cr);
        soil *= 1 - .55 * (exp(-sq((p.x - Hip(GOKU).x + .06) / .16)) * Seen(GOKU) * ss(.5, .25, Hip(GOKU).y - G) + exp(-sq((p.x - Hip(SAITAMA).x + .06) / .16)) * Seen(SAITAMA) * ss(.5, .25, Hip(SAITAMA).y - G)) * ss(.10, .0, abs(p.y - G + .005));
        c = lerp(c, soil, cut(p.y - y, W * 1.5));
    }
    [branch] if (High > .12) {
        [loop] for (int j = 0; j < 3; j++) {
            float2 g = float2(p.x * (1.3 + .5 * j) + T * (.05 + .05 * j) + j * 5, p.y * 3.0), q = p - float2(0, .02);
            float n = fbm(g, 4), up = fbm(g + float2(.13, .32), 3), top = lerp(-.9, -.27 - .075 * j, ss(.1, 1, High)) - ss(1.0, 1.7, High) * (.25 + .2 * j) + .17 * (n - .45);
            // Every blow up here tears a hole into it.
            top -= .16 * ss(75, 76, t) * ss(83, 79, t) * exp(-sq((p.x - .1) * 2.2));
            float l = saturate(.42 + (n - up) * 3.6);
            c = lerp(c, lerp(air_ * .45, sun * .55 + air_ * .30, l) * lerp(1, .6, ss(top, -.6, p.y)), ss(top + .02, top - .035, p.y) * .96);
        }
    }
    // Speed: everything becomes lines.
    [branch] if (Race > 0) c = lerp(c, c * (.7 + .8 * n1(p.y * 46)) + .25 * sun * ss(.62, .9, n2(float2(p.x * .8 - T * 11, p.y * 60))), Race * .8);
    return c;
}

// Grey dust, black sky, and the blue ball where he came from.
float3 moon(float2 p) {
    float2 b = beyond(5);
    float3 c = float3(.002, .0025, .006) + stars(b * 12 + 9, .24, .070) * float3(.9, .95, 1.1) * 1.3;
    float2 q = (b - float2(.47, .19)) / .165; float r = dot(q, q);
    c += float3(.10, .32, 1.0) * .45 * exp(-max(sqrt(r) - 1, 0) * 9) * step(1, r);
    [branch] if (r < 1.05) {
        float3 n = float3(q, sqrt(saturate(1 - r))), w = n; w.xz = turn(w.xz, .4 + T * .02);
        float land = ss(.50, .56, fbm3(w * 2.3 + 3, 4)), cloud = ss(.47, .72, fbm3(w * float3(2.6, 4.6, 2.6) + 9, 4)), l = saturate(dot(n, float3(-.62, .45, .64)));
        c = lerp(c, lerp(lerp(float3(.008, .070, .26), float3(.07, .16, .045), land), .85, cloud * .85) * (l * 1.5 + .01) + pow(1 - n.z, 3) * float3(.1, .35, 1) * l, cut((sqrt(r) - 1) * .165, W));
    }
    float y = G + .045 + .030 * sin(p.x * 1.3 + 1) + .012 * n1(p.x * 7) - .055 * exp(-sq(p.x * 4.4)) * ss(85.5, 85.7, t) + .028 * exp(-sq((abs(p.x) - .30) * 11)) * ss(85.5, 85.7, t);
    float2 g = float2(p.x / (y - p.y + .20), .20 / (y - p.y + .20)) * 3; float k = fbm(g * float2(1, 3.2), 3), pit = 0;
    [loop] for (int i = 0; i < 2; i++) { float2 h = g * float2(1, 2.6) * (1 + i) + i * 5, c0 = floor(h), e = h - c0 - .5 - .3 * (h22(c0) - .5); float l = length(e), z = .16 + .2 * h21(c0 + 2); pit += (ss(z, z * .7, l) - ss(z * .7, z * .2, l) * .8) * dot(e / max(l, .01), float2(.8, .6)) * step(.45, h21(c0 + 8)); }
    // When he jumps off, it cracks.
    float crack = ss(.05, .0, abs(n2(g * float2(1.3, 4) + 3) - .5)) * ss(96.9, 97.2, t) * ss(1.2, .1, abs(p.x));
    float3 dust = float3(.42, .41, .40) * (.35 + .75 * k) * (1 + .7 * pit) * (1 - .8 * crack); dust *= 1 - .6 * exp(-sq((p.x - Hip(SAITAMA).x - .07) / .13)) * ss(.05, .0, abs(p.y - G)) * ss(.5, .2, Hip(SAITAMA).y - G);
    return lerp(c, dust, cut(p.y - y, W * 1.4));
}

// A stall with a red lantern, steam over the pot, and a tower of bowls that grows.
float3 stall(float2 p, inout float3 front, inout float cover) {
    float2 b = beyond(4); float3 c = heaven(b);
    // The town behind, its lights out of focus.
    float x = b.x * 4.2, n = floor(x), hi = -.06 + .24 * h11(n * 1.7);
    c = lerp(c, float3(.014, .014, .032), ss(.03, -.03, b.y - hi) * .85);
    [loop] for (int l = 0; l < 3; l++) {
        float2 g = b * (5.2 + 1.6 * l) + l * 7.7, i0 = floor(g), e = g - i0 - .5 - .45 * (h22(i0) - .5); float h0 = h21(i0 + 3);
        float3 hue = h0 < .45 ? float3(1.0, .52, .18) : h0 < .7 ? float3(1.0, .25, .12) : h0 < .88 ? float3(.95, .80, .55) : float3(.25, .55, 1.0);
        c += hue * step(.50, h21(i0 + 9)) * ss(.30, .24, length(e)) * (.55 + .45 * ss(.12, .28, length(e))) * ss(.20, .0, b.y + .02 * l) * .17 * (.85 + .15 * sin(T * (1 + h0) + h0 * 40));
    }
    float sway = .006 * sin(T * 1.3); float2 lamp = float2(.66 + sway * 2, .17), lamp2 = float2(-.66 + sway * 2, .17);
    float glow = .9 + .1 * n1(T * 5);
    c = lerp(c, float3(.040, .030, .034) + float3(.20, .10, .045) * glow * exp(-sq(p.x * 1.1)), cut(p.y - G - .02, W));
    // Posts, roof and the curtain with its stripes.
    float post = min(box(p - float2(.80, -.10), float2(.016, .34)), box(p - float2(-.80, -.10), float2(.016, .34)));
    c = lerp(c, float3(.10, .045, .022) * (.5 + 1.2 * glow), cut(post, W));
    float hem = .235 - .012 * abs(sin(p.x * 21)) + .006 * sin(T * 2 + p.x * 8), cloth = max(abs(p.x) - .88, max(hem - p.y, p.y - .36));
    float3 red = lerp(float3(.52, .030, .022), float3(.80, .74, .62), step(.5, frac(p.x * 3.4 + .25))) * (.25 + .75 * ss(.40, .20, p.y)) * glow;
    c = lerp(c, red, cut(cloth, W)); c = lerp(c, float3(.060, .030, .020), cut(box(p - float2(0, .375), float2(.94, .022)), W));
    [loop] for (int i = 0; i < 2; i++) {
        float2 o = i ? lamp : lamp2, e = (p - o) / float2(.060, .078); float r = length(e);
        c += float3(1.5, .34, .09) * glow * .42 * exp(-length(p - o) * 5.5);
        c = lerp(c, float3(2.1, .34, .09) * glow * (.55 + .55 * sqrt(saturate(1 - r * r))) * (.86 + .14 * sin(e.y * 22)), cut((r - 1) * .06, W));
    }
    // The pot, and its steam.
    float2 q = p - float2(.0, -.195); float pot = max(abs(q.x) - .105 - .10 * q.y, max(-q.y - .06, q.y - .05));
    c = lerp(c, float3(.16, .15, .15) * (.3 + 1.1 * ss(.1, -.1, abs(q.x + .03))) + float3(.4, .2, .08) * .3, cut(pot, W));
    float st = fbm(float2(q.x * 6 + .6 * sin(q.y * 5 - T), q.y * 4 - T * .9), 3);
    c += float3(.55, .42, .34) * ss(.38, .78, st) * exp(-sq(q.x / (.07 + .30 * max(q.y, 0)))) * ss(.04, .10, q.y) * ss(.48, .1, q.y) * .65;
    // The counter in front of them, bowls on it: one pile on his side, a tower on the other.
    float3 wood = float3(.30, .14, .055) * (.55 + .5 * n2(float2(p.x * 7, p.y * 90))) * (.35 + .9 * glow * exp(-sq(p.x * .9)));
    float board = box(p - float2(0, G + .095), float2(.72, .016)), legs = min(box(p - float2(.62, G + .03), float2(.014, .06)), box(p - float2(-.62, G + .03), float2(.014, .06)));
    float o_ = cut(min(board, legs), W); front = wood; cover = o_;
    [loop] for (int s = 0; s < 2; s++) {
        float count = s ? floor(1 + 3 * ss(134, 142, t)) : floor(1 + 9 * ss(134, 142.6, t)); float2 e = p - float2(s ? .47 : -.50, G + .111); e.x += .004 * sin(floor(e.y / .026) * 2.2);
        float row = clamp(floor(e.y / .026), 0, count - 1); e.y -= row * .026;
        float bowl = max(abs(e.x) - .030 - .85 * e.y, max(-e.y, e.y - .028)); float3 glaze = lerp(float3(.72, .70, .66), float3(.60, .05, .03), ss(.006, .004, abs(e.y - .018))) * (.35 + .8 * ss(.05, -.05, abs(e.x + .01)));
        float k = cut(bowl, W); front = lerp(front, glaze * glow, k); cover = max(cover, k);
    }
    return c;
}

void goku(inout float3 c, float2 p, int f) {
    [branch] if (!near_by(p, f)) return;
    Wear w; w.chest = float3(1.05, .27, .022); w.belt = float3(.022, .080, .36); w.sleeve = w.chest; w.arm = float3(.94, .60, .40); w.hand = w.arm; w.glove = 2; w.thigh = float3(1.0, .25, .020); w.shin = w.thigh; w.foot = float3(.025, .085, .38); w.boot = .55; w.stout = 1;
    float z = Tall(f);
    arm(c, p, f, w, true); leg(c, p, f, w, true); leg(c, p, f, w, false); torso(c, p, f, w);
    // The blue shirt shows at the neck.
    float2 nk = Neck(f) - normalize(Neck(f) - Hip(f)) * .030 * z; c = lerp(c, lit(float3(.022, .080, .36), float3(0, .2, .98)), cut(length((p - nk) / float2(1, .8)) - .034 * z, W) * Seen(f));
    float3 tone = Hue < 1.5 ? float3(1.25, .78, .10) : Hue < 2.5 ? float3(.10, .62, 1.35) : float3(.78, .84, .95); tone = lerp(float3(.022, .022, .030), tone, Power);
    float2 q = heading(p, f); float px = headpx(f), d = spikes(q, Power);
    c = lerp(c, Line, cut(d - Pen / .112, px) * Seen(f));
    skull(c, p, f, w.arm, tone * .6, .34, .9);
    // The hair lies over the forehead but leaves the face free.
    float face_ = length((q - float2(.52, -.34)) * float2(1, .92)) - .80, hair = max(d, -face_);
    float shine = .55 + .6 * ss(.2, 1.9, q.y) + .5 * ss(.10, .0, abs(d + .14));
    c = lerp(c, tone * (Fill * 1.2 + Key * .62) * shine + Power * tone * .50 + Rim * .30 * ss(-.16, -.02, hair) * ss(-.3, .6, q.y), cut(hair, px) * Seen(f));
    arm(c, p, f, w, false);
    // Bands round the wrists.
    { float2 a = lerp(K[f + 4].zw, K[f + 5].xy, .62), b = lerp(K[f + 4].zw, K[f + 5].xy, .90); float2 s = seg(p, a, b); c = lerp(c, lit(float3(.022, .080, .36), bulge((p - lerp(a, b, s.y)) / (.036 * z))), cut(s.x - .036 * z, W) * Seen(f)); }
}
void saitama(inout float3 c, float2 p, int f) {
    float z = Tall(f);
    // The cape, held at both shoulders and blown by the wind.
    [branch] if (Seen(f) > 0 && length(p - lerp(Neck(f), Cape, .5)) < .48 * z) {
        float2 a = Neck(f) - float2(0, .035 * z), d = Cape - a; float l = max(length(d), .01); d /= l; float2 q = float2(dot(p - a, d), dot(p - a, float2(-d.y, d.x)));
        float u = q.x / l, wv = .020 * z * sin(u * 7 - T * 5) * u, half_ = (.075 + .085 * u) * z, e = max(abs(q.y - wv) - half_, max(-q.x, q.x - l + .016 * z * sin(q.y / z * 60)));
        float fold = sin(q.y / z * 46 + u * 3 + sin(T * 2)); c = lerp(c, Line, cut(e - Pen * z, W) * Seen(f));
        c = lerp(c, lit(float3(.88, .87, .84), normalize(float3(fold * .6 * u + .2, .1, .9))), cut(e, W) * Seen(f));
    }
    [branch] if (!near_by(p, f)) return;
    Wear w; w.chest = float3(1.02, .68, .030); w.belt = float3(.020, .018, .020); w.sleeve = w.chest; w.arm = w.chest; w.hand = float3(.80, .030, .024); w.glove = .30; w.thigh = w.chest * .96; w.shin = w.thigh; w.foot = w.hand; w.boot = .38; w.stout = .88;
    float3 skin = float3(.96, .66, .48);
    arm(c, p, f, w, true); leg(c, p, f, w, true); leg(c, p, f, w, false); torso(c, p, f, w);
    float2 h = Hip(f) + normalize(Neck(f) - Hip(f)) * .02 * z; c = lerp(c, lit(float3(1.0, .74, .16), float3(0, .2, .98)), cut(length((p - h - float2(Face(f) * .045 * z, 0)) / float2(1.2, 1)) - .017 * z, W) * Seen(f));
    skull(c, p, f, skin, skin * lerp(.62, .05, Serious), lerp(-.02, .42, Serious), lerp(.52, .62, Serious));
    // The shine on his head.
    float2 q = heading(p, f); c += Seen(f) * (1.3 * exp(-dot(q - float2(.10, .62), q - float2(.10, .62)) * 22)) * (Key + .2);
    arm(c, p, f, w, false);
}

float4 paint(float2 p, float k) {
    t = K[0].x; HELD(CamNow, p)
    float3 front = 0, c; float cover = 0;
    if (Place == 1) c = moon(p); else if (Place == 2) c = stall(p, front, cover); else c = desert(p);
    // The light on both of them.
    float3 tone = Hue < 1.5 ? float3(1.4, .85, .18) : Hue < 2.5 ? float3(.12, .60, 1.5) : float3(.80, .88, 1.1);
    if (Place == 1) { Key = float3(1.35, 1.3, 1.2); Fill = float3(.05, .055, .075); Rim = float3(.15, .35, .9) * .6; }
    else if (Place == 2) { KeyFrom = float3(-.35, .62, .70); Key = float3(1.05, .62, .32); Fill = float3(.13, .085, .085); Rim = float3(1.0, .30, .10) * .7; }
    else { Key = lerp(lerp(float3(.88, .73, .54), float3(.86, .44, .27), Dusk), float3(.34, .42, .66), Night); Fill = lerp(lerp(float3(.175, .17, .22), float3(.155, .095, .16), Dusk), float3(.050, .060, .12), Night); Rim = lerp(float3(1.2, .78, .40), float3(1.4, .42, .14), Dusk) * .55 * (1 - Night) + tone * Burn * .5; KeyFrom = float3(.50, .58, .64); RimFrom = float2(.85, .5); }
    c += aura(p, GOKU, tone, Burn * Seen(GOKU), .17);
    [branch] if (Burn > .3 && Hue > 1.5) { float2 o = Hip(GOKU); [loop] for (int s = 0; s < 3; s++) { float a = TAU * h11(floor(T * 7) + s * 5.1), a2 = a + 1.1; c += .6 * spark(p, o + float2(cos(a), sin(a) * 1.3 + .3) * .13, o + float2(cos(a2), sin(a2) * 1.3 + .3) * .27, s + floor(T * 7), tone); } }
    // The ball of everyone's strength, over their heads.
    [branch] if (Ball.w > 0) {
        float2 q = (p - Ball.xy) / Ball.z; float r = length(q), n = fbm(float2(atan2(q.y, q.x) * 1.9, r * 3 - T * 1.6), 3);
        c += float3(.25, .60, 1.5) * (.55 * exp(-max(r - 1, 0) * 3.2) * (.7 + .6 * n));
        c = lerp(c, lerp(float3(.25, .70, 1.9), 2.4, ss(1, .15, r + .35 * (n - .5))), cut((r - 1) * Ball.z, W * 2));
    }
    saitama(c, p, SAITAMA); goku(c, p, GOKU);
    c = lerp(c, front, cover);
    // The great wave.
    [branch] if (Gather > 0) { float2 e = p - Wave.xy; float r = length(e); c += Gather * float3(.30, .75, 1.7) * (2.4 * exp(-r * r * 1900) + .55 * exp(-r * 17) * (.7 + .5 * sin(T * 40))); [loop] for (int i = 0; i < 4; i++) { float a = i * 1.57 + T * 3, l = .10 + .05 * sin(T * 9 + i); c += Gather * .5 * float3(.3, .8, 1.6) * ss(W * 1.2, 0, seg(p, Wave.xy, Wave.xy + float2(cos(a), sin(a)) * l).x); } }
    [branch] if (WaveOn > 0) {
        c += WaveOn * beam(p, Wave.xy, Wave.zw, WaveWide, float3(.16, .50, 1.5));
        // Where it strikes, it splits in two and goes on to both sides of him.
        float2 d = normalize(Wave.zw - Wave.xy), q = p - Wave.zw; q = float2(dot(q, d), dot(q, float2(-d.y, d.x)));
        float fan = abs(abs(q.y) - .035 - .55 * max(q.x + .02, 0)) - .016 * WaveWide * 20; c += WaveOn * step(-.02, q.x) * float3(.25, .65, 1.6) * (1.5 * exp(-sq(max(fan, 0) * 70)) + .5 * exp(-max(fan, 0) * 16)) * exp(-max(q.x, 0) * 1.1);
        c += WaveOn * float3(.5, .85, 1.5) * (1.8 * exp(-dot(q, q) * 180) + .5 * exp(-length(q) * 6));
    }
    // Small things in the air, and what they say about light: above forty they shine.
    int2 w = those(BITS, p.x);
    [loop] for (int n = w.x; n < w.y; n++) {
        float2 e = p - K[n].xy; float r = K[n].z, d = length(e);
        if (K[n].w > 30) c += float3(.45, .80, 1.5) * (1.9 * ss(r, r * .4, d) + .35 * exp(-d * 30) * ss(0, .01, r)) * (frac(K[n].w) > .6 ? float3(1.6, 1.1, .5) : 1);
        else { float a = atan2(e.y, e.x); c = lerp(c, lit(float3(.42, .22, .12), bulge(e / r * .8)), cut(d - r * (.75 + .3 * n1(a * 2 + K[n].w * 7)), W)); }
    }
    int2 v = those(DUST, p.x);
    [loop] for (int m = v.x; m < v.y; m++) {
        float2 e = (p - K[m].xy) / K[m].z; float d = dot(e, e); [branch] if (d > 1.7) continue;
        float f = fbm(e * 1.3 + floor(K[m].w) * 3.1, 3), a = frac(K[m].w) * 2; d *= 1.9 - 1.9 * f + .2;
        float3 puff = Place == 1 ? float3(.34, .33, .32) : lerp(float3(.72, .46, .28), float3(.34, .16, .12), Dusk) * (1 - Night * .6);
        c = lerp(c, puff * (.45 + .55 * saturate(.5 + e.y * .6 + e.x * .4)), ss(1, .05, d) * a * .72);
    }
    [branch] if (t > 114.3 && t < 118) {
        float u = t - 114.4, R = 2.1 * (1 - exp(-max(u, 0) * 1.25)); float2 e = (p - float2(.08, G)) / float2(1, .82); float r = length(e);
        c += float3(.45, .80, 1.6) * step(0, u) * (1.3 * ss(R + .02, R - .25, r) * exp(-u * 2.1) * (.5 + .5 * ss(.2, 1, r / max(R, .01))) + 1.5 * exp(-sq((r - R) / .035)) * exp(-u * 1.3));
        c += float3(1.5, 1.2, .9) * step(0, u) * exp(-sq(p.x - .08) * lerp(900, 60, ss(0, .7, u))) * exp(-u * 2.6) * 1.1;
    }
    // His way home, as a streak from the Moon; and where he comes in.
    [branch] if (t > 97.3 && t < 102.9) {
        float u = (t - 97.3) / 4.2; float2 to = float2(.455, .16), a = float2(0, .1), m = float2(.02, .62); float v = 1 - sq(1 - saturate(u)), v2_ = max(v - .10 - .25 * (1 - v), 0);
        float2 h = lerp(lerp(a, m, v), lerp(m, to, v), v), g = lerp(lerp(a, m, v2_), lerp(m, to, v2_), v2_), s = seg(Screen, g, h); float z = lerp(.020, .003, v);
        c += step(u, 1) * (float3(1.5, .95, .45) * exp(-sq(s.x / z)) * sq(s.y) * 2 + 2.5 * exp(-sq(length(Screen - h) / (z * 1.3))));
        float k2 = t - 101.5; c += step(0, k2) * float3(1.4, .8, .4) * exp(-k2 * 3) * (2 * exp(-dot(Screen - to, Screen - to) * 1800) + .8 * exp(-sq((length(Screen - to) - .11 * (1 - exp(-k2 * 4))) / .008)));
    }
    [loop] for (int i = 0; i < 6; i++) c += blow(p, Blow(i).xy, Blow(i).z, Blow(i).w * 2.2, float3(1.3, 1.0, .55));
    // His shopping waits at the side.
    [branch] if (Bag > 0) { float2 q = p - float2(.60, G); float b = max(abs(q.x) - .036 - .12 * max(.05 - q.y, 0), max(-q.y, q.y - .085)); c = lerp(c, lit(float3(.85, .84, .78), normalize(float3(q.x * 20, .1, 1))), cut(b, W) * Bag); c = lerp(c, lit(float3(.10, .42, .10), float3(0, 0, 1)), cut(seg(q, float2(.012, .08), float2(.030, .15)).x - .009, W) * Bag); c = lerp(c, lit(float3(.80, .10, .05), float3(0, 0, 1)), cut(length(q - float2(0, .04)) - .016, W) * Bag); }
    c = c * (1 - .5 * White) + White * float3(.95, .85, .70); c *= 1 - Dark;
    return float4(c, 1);
}
#include "frame.hlsli"
