// A northern night in two and a half minutes: dusk, the first green glow, a wolf that answers it, reindeer on the ice, the
// sky in full storm, a sledge with its dogs, snow, the moon, and the morning.
#define SPP 2
#define SOFT float2(.36, .12)
#include "common.hlsli"

static const float LAKE = -.235;
static float t;
#define Strong K[0].y      // how the northern light burns; evening, morning, clouds, the moon
#define Dusk K[0].z
#define Dawn K[0].w
#define Cloud K[1].x
#define Moon K[1].y
#define Howl K[1].z
#define Lamp K[1].w        // the light in the window
#define MoonAt K[2].xy
#define Wolf K[2].zw
#define Fall K[3]          // a falling star
#define FallOn K[4].x
#define Deer K[4].y
#define Sledge K[4].zw
#define SledgeWay K[5].w
#define Curtain(i) K[5 + (i)]   // how far each curtain has moved, and how bright it is
#define PEAKS 8
#define Reindeer(n) K[24 + (n)]

// Curtains of light. Each hangs from a slow winding line, in rays that run along it; between them the sky stays dark.
float3 curtains(float2 p) {
    float3 c = 0;
    [branch] if (Curtain(0).z > 0) [loop] for (int i = 0; i < 3; i++) {
        float t = Curtain(i).x, x = p.x * (.80 + .18 * i) + i * 3.3;
        float a = n1(x * 1.3 + t * 1.9), b = n1(x * 1.3 + t * 1.9 + .05);
        float foot = -.085 + .135 * i + (a - .5) * .42 + (n1(x * 3.1 - t * 2.2 + 7) - .5) * .10;
        float d = p.y - foot;
        // Seen along its length where it turns, it is brighter.
        float turn_ = .45 + 1.5 * saturate(abs(b - a) * 14);
        float u = x + (a - .5) * .9;
        float ray = .25 + 1.25 * n1(u * 21 + t * 9) * n1(u * 8 - t * 6) + .55 * sq(n1(u * 47 - t * 13));
        float here = ss(.30, .68, n1(x * .9 - t * 1.7 + 11 + i * 4)) * Curtain(i).y;
        [branch] if (here < .002 || d < -.03) continue;
        float tall = .085 + .15 * n1(u * 2.3 + t * 3 + 5) + .05 * ray;
        float v = exp(-max(d, 0) / tall) * ss(-.028, .012, d);
        float h = saturate(d / (tall * 2.6));
        float3 col = lerp(float3(.045, 1.0, .33), float3(.06, .55, .62), ss(.10, .50, h));
        col = lerp(col, float3(.62, .09, .72), ss(.34, .95, h));
        c += col * v * ray * turn_ * here * (1.0 - .18 * i);
        c += float3(1.0, .14, .32) * exp(-sq((d + .002) / .012)) * ray * here * .30 * Strong;
    }
    // What it leaves in the whole sky.
    return c * Curtain(0).z + float3(.004, .040, .030) * Strong * ss(-.3, .1, p.y) * ss(.6, .0, p.y);
}

float3 land(float2 p, float3 glow) {
    float3 c = lerp(float3(.010, .024, .048), float3(.002, .005, .017), ss(-.2, .5, p.y));
    float dim = (1 - .6 * saturate(glow.g)) * (1 - Dusk) * (1 - Dawn) * (1 - Cloud);
    float3 ev = lerp(float3(.62, .205, .090), lerp(float3(.19, .075, .150), float3(.018, .026, .080), ss(.08, .46, p.y)), ss(-.20, .14, p.y));
    float3 mo = lerp(float3(.72, .36, .26), lerp(float3(.30, .25, .36), float3(.060, .110, .220), ss(.05, .46, p.y)), ss(-.20, .16, p.y));
    c = lerp(lerp(c, ev, Dusk), mo, Dawn);
    [branch] if (Cloud > 0) c = lerp(c, float3(.034, .046, .066) * (.8 + .5 * fbm(p * float2(2, 4) + t * .05, 3)), Cloud * .85);
    float2 mn = p - MoonAt;
    float md = length(mn);
    [branch] if (Moon > 0) c += Moon * (cut(md - .062, W * 1.2) * float3(1.0, .96, .84) * (md < .08 ? 1 - .4 * ss(.42, .62, fbm(mn * 24 + 3, 2)) : 1) + float3(.24, .30, .40) * .45 * exp(-md * 6));
    c += Dawn * float3(1.4, .62, .30) * .40 * exp(-length(p - float2(.10, -.20)) * 3.0);
    [branch] if (dim > 0) c += (stars(p * 11 + 2, .17, .065) * float3(.9, .95, 1.1) * 1.1 + stars(p * 17 + 7, .14, .08) * .28) * dim;
    [branch] if (FallOn > 0) { float2 s = seg(p, Fall.xy, Fall.zw); c += exp(-s.x * s.x * 16000) * s.y * s.y * FallOn * 1.6; }
    c += glow;
    // Mountains cut by frost: one side of each takes the light, the other lies in shade.
    int2 w_ = those(PEAKS, p.x);
    [branch] if (p.y < .20) [loop] for (int n_ = w_.x; n_ < w_.y; n_++) {
        float3 k = K[n_].xyz; float i = K[n_].w;
        float2 q = p - float2(k.x, LAKE);
        [branch] if (q.y > k.y - (abs(q.x) - .008) * k.z + W) continue;
        float jag = (n2(float2(q.x * 15, q.y * 11) + i * 7) - .5), y = k.y - q.y;
        float top = k.y - abs(q.x + .012 * jag) * k.z - .018 * n1(q.x * 31 + i);
        float in_ = cut(q.y - top, W * 1.3);
        [branch] if (in_ > 0) {
            // The ridge between both sides runs down in steps; lesser ribs branch from it.
            float side = q.x - y * .18 * sin(y * 17 + i * 2) - .05 * y * tri(y * 9 + i);
            float rib = tri(q.x * 9 / (y * 2.2 + .25) + y * 3.1 + i) - .5;
            float face = ss(-.012, .012, side + .035 * rib * saturate(y * 5));
            float snow = ss(.34, .10, y + .15 * jag + .09 * rib);
            float3 cold = float3(.030, .046, .082), light = float3(.075, .110, .165) + float3(.02, .34, .17) * Strong * .55 * (1 - Dusk) * (1 - Dawn) * (1 - Cloud) + glow * .15 + Dusk * float3(.42, .15, .10) + Dawn * float3(.72, .40, .30) + Moon * float3(.10, .13, .18);
            cold += (Dusk + Dawn) * float3(.055, .035, .070);
            float3 m = lerp(float3(.006, .011, .024), float3(.014, .024, .044), face);
            m = lerp(m, lerp(light, cold, face), saturate(.18 + snow));
            c = lerp(c, lerp(m, float3(.012, .030, .046) + Dusk * float3(.16, .06, .07) + Dawn * float3(.30, .18, .17), ss(.14, .0, q.y) * .75), in_);
        }
    }
    // The wood on the far shore.
    float tree = LAKE + .022 + .060 * n1(p.x * 13 + 3) + .034 * tri(p.x * 27 + n1(p.x * 9)) ;
    c = lerp(c, float3(.002, .008, .012) + .02 * glow + (Dusk + Dawn) * float3(.020, .018, .026), cut(p.y - tree, W * 1.4));
    // A cabin, its window and its smoke.
    float2 q = p - float2(.53, LAKE + .006);
    [branch] if (Half > 1.3) { if (p.x > 1.35) q.x = 1.62 - q.x; if (p.x < -1.0) q.x = -2.02 - q.x; } // in a wide picture there are neighbours
    [branch] if (abs(q.x) < .36) {
    float roof = .118 - abs(q.x) * .78;
    c = lerp(c, float3(.022, .012, .010) + float3(.20, .07, .015) * ss(.07, .0, abs(q.x - .03)) * .35, cut(max(abs(q.x) - .074, max(-q.y, q.y - .066)), W));
    c = lerp(c, float3(.085, .125, .175) + (float3(.02, .22, .12) * (1 - Dusk) * (1 - Dawn) + .2 * glow) * (.4 + Strong * .6) + Dawn * float3(.35, .20, .16), cut(max(q.y - roof, max(.052 - q.y, abs(q.x) - .098)), W));
    float lamp = Lamp;
    c = lerp(c, float3(3.0, 1.35, .32) * lamp, cut(box(q - float2(-.026, .036), float2(.0155, .0140)), W) + cut(box(q - float2(.034, .030), float2(.0115, .030)), W) * .75);
    c = lerp(c, float3(.03, .018, .016), cut(box(q - float2(.046, .100), float2(.0085, .028)), W));
    c += float3(1.1, .46, .10) * lamp * (.28 * exp(-length(q - float2(-.02, .035)) * 13));
    float2 s = q - float2(.046, .130);
    float drift = .05 * sin(s.y * 11 - T * .8) * s.y * 4 + s.y * .35;
    c += (.045 + .16 * glow) * exp(-sq((s.x - drift) / (.008 + .14 * s.y))) * ss(0, .03, s.y) * ss(.34, .05, s.y) * (.5 + .7 * n2(float2(s.x * 30, s.y * 16 - T * .9)));
    }
    return c;
}

// The wolf: 1 inside. `h` lifts its head to the sky.
float wolf(float2 q, float h) {
    float d = seg(q, float2(-.052, .066), float2(.034, .074)).x - .0230;
    d = smin(d, length((q - float2(.030, .070)) / float2(1, 1.15)) - .0270, .012);
    // Legs, tail, neck and head.
    d = min(d, seg(q, float2(.038, .062), float2(.040, .0)).x - .0075);
    d = min(d, seg(q, float2(.022, .060), float2(.019, .0)).x - .0070);
    d = min(d, min(seg(q, float2(-.056, .066), float2(-.068, .034)).x - .0100, seg(q, float2(-.068, .034), float2(-.057, .0)).x - .0065));
    d = min(d, min(seg(q, float2(-.048, .062), float2(-.050, .032)).x - .0090, seg(q, float2(-.050, .032), float2(-.040, .0)).x - .0060));
    d = smin(d, seg(q, float2(-.070, .070), float2(-.100, .036 + .004 * sin(T * 1.7))).x - .0095, .010);
    float2 head = lerp(float2(.078, .098), float2(.062, .124), h), nose = head + lerp(float2(.040, -.010), float2(.024, .040), h);
    d = smin(d, seg(q, float2(.036, .082), head).x - .0165, .012);
    d = smin(d, seg(q, head, nose).x - .0085, .010);
    float2 back = normalize(head - nose), up = float2(back.y, -back.x);
    d = min(d, seg(q, head + back * .004 + up * .010, head + back * .016 + up * .024).x - .0045);
    return cut(d, W * 1.1);
}

float4 paint(float2 p, float k) {
    t = K[0].x;
    float shore = LAKE + .004 * sin(p.x * 23);
    bool lake = p.y < shore;
    float2 q = p;
    float deep = 0;
    if (lake) {
        // Still water, drawn long by small waves.
        deep = shore - p.y;
        q.y = shore + deep * 1.55;
        q.x += (n2(float2(p.x * 9 + T * .25, deep * 62 - T * .7)) - .5) * (.010 + .20 * deep);
    }
    float3 glow = curtains(q), c = land(q, glow);
    if (lake) {
        c = c * float3(.58, .66, .74) + float3(.001, .004, .009);
        // Floes of ice drift by.
        float2 f = float2(p.x * 3.2 + T * .035, 1 / (deep + .10) * .62);
        float ice = ss(.63, .67, n2(f * float2(1.5, 1.3) + 5) + .12 * n2(f * 5)) * ss(.02, .07, deep);
        c = lerp(c, float3(.055, .085, .125) + float3(.03, .30, .17) * Strong * .55 + .16 * glow, ice * .6);
    }
    // The near bank: snow over rock, and the wolf on it.
    float bank = -.50 + .44 * ss(-.10, -.50, p.x) + .020 * n1(p.x * 15) - .05 * ss(-.62, -1.0, p.x);
    bank = max(bank, -.44 + .07 * ss(.45, 1.0, p.x) + .012 * n1(p.x * 15));
    float in_ = cut(p.y - bank, W * 1.3);
    [branch] if (in_ > 0) {
        float lie = n2(float2(p.x * 8, p.y * 26)), edge_ = exp((p.y - bank) * 24);
        float3 snow = float3(.012, .020, .038) * (.4 + .8 * lie) + (float3(.05, .11, .14) + float3(.02, .22, .12) * Strong) * (.10 * lie + .60 * edge_ * edge_);
        c = lerp(c, snow, in_);
    }
    // It comes up the rock, stays most of the night, and is gone before the day.
    float howl = Howl; float2 w = (p - float2(-.66, -.056)) / 1.75 + Wolf; float stay = Curtain(2).w;
    [branch] if (stay > 0 && abs(w.x) < .20 && w.y > -.02 && w.y < .36) {
    c = lerp(c, float3(.0015, .003, .006) + glow * .015, wolf(w, howl));
    // A breath of cold light round its back, and its breath in the air.
    float2 b = w - float2(.100, .182);
    c += howl * .11 * step(.5, stay) * (.6 + .6 * Strong) * float3(.6, 1, .85) * exp(-sq((b.x - b.y * .6) / (.012 + .22 * abs(b.y)))) * ss(-.01, .02, b.y) * ss(.16, .0, b.y) * n2(float2(b.x * 40, b.y * 24 - T * 2.4)) * 1.6;
    }
    // Reindeer cross the ice, one behind the other.
    [branch] if (Deer > 0) [loop] for (int n = 0; n < (int)Deer; n++) {
        float X = Reindeer(n).x, z = Reindeer(n).z, g = Reindeer(n).w; float2 r = (p - Reindeer(n).xy) / z; r.x = -r.x;
        [branch] if (abs(r.x) > .13 || r.y > .22 || r.y < -.05) continue;
        float d = seg(r, float2(-.046, .078), float2(.036, .082)).x - .0200;
        [loop] for (int l = 0; l < 4; l++) { float a = sin(g + l * 1.6) * .024, bx = l < 2 ? .032 : -.044; d = min(d, seg(r, float2(bx, .074), float2(bx + a, .002 + .008 * max(0, cos(g + l * 1.6)))).x - .0052); }
        float nod = .004 * sin(g * .5); d = smin(d, seg(r, float2(.040, .086), float2(.070, .118 + nod)).x - .0112, .010); d = smin(d, seg(r, float2(.070, .118 + nod), float2(.096, .106 + nod)).x - .0078, .008);
        if (n != 4) { float2 h = float2(.066, .124 + nod); d = min(d, min(seg(r, h, h + float2(-.022, .038)).x, min(seg(r, h + float2(-.022, .038), h + float2(-.006, .066)).x, seg(r, h + float2(-.012, .022), h + float2(.014, .044)).x)) - .0028); }
        c = lerp(c, float3(.003, .005, .008) + float3(.16, .62, .46) * ss(-.0095, .0, d) * ss(.02, .09, r.y) * (.35 + Strong), cut(d, W / z * 1.1) * (1 - in_));
        float2 m = p - float2(X, -.318 - .020 * ((uint)n % 2u)); c *= 1 - .35 * exp(-sq(m.y / .010)) * ss(.10, .03, abs(m.x)) * (1 - in_);
    }
    // A sledge with four dogs and a lantern, home before the weather turns.
    [branch] if (t > 71 && t < 88 && p.y < -.05 && p.x > Sledge.x - .55 && p.x < Sledge.x + .55) {
        float g = t * 15; float2 o = Sledge;
        float rest = ss(85.0, 86, t);
        [loop] for (int n = 0; n < 4; n++) {
            float2 r = float2((p.x - o.x) * SledgeWay, p.y - o.y) - float2(.145 + .062 * n, .004 * sin(g + n * 2) * (1 - rest));
            if (abs(r.x) > .05 || r.y > .08) continue;
            float d = seg(r, float2(-.016, .024), float2(.014, .026)).x - .0078;
            d = min(d, seg(r, float2(.014, .024), float2(.014 + .018 * sin(g + n) * (1 - rest), 0)).x - .0028); d = min(d, seg(r, float2(-.016, .024), float2(-.016 - .018 * sin(g + n) * (1 - rest), 0)).x - .0028);
            d = min(d, seg(r, float2(.016, .030), float2(.030, .036)).x - .0056); d = min(d, seg(r, float2(-.022, .030), float2(-.033, .044 + .004 * sin(g))).x - .0028);
            c = lerp(c, float3(.006, .008, .010) + glow * .03, cut(d, W) * (1 - in_));
        }
        float2 r = float2((p.x - o.x) * SledgeWay, p.y - o.y);
        float sl = min(seg(r, float2(-.075, .010), float2(.050, .010)).x, min(seg(r, float2(.050, .010), float2(.072, .030)).x, seg(r, float2(-.066, .010), float2(-.074, .066)).x)) - .0036;
        sl = min(sl, max(box(r - float2(-.010, .030), float2(.040, .013)), -1)); sl = min(sl, seg(r, float2(.060, .020), float2(.335, .024)).x - .0014);
        float who = min(seg(r, float2(-.082, .012), float2(-.084, .070)).x - .0120, length(r - float2(-.082, .094)) - .0135); who = min(who, seg(r, float2(-.082, .070), float2(-.066, .062)).x - .005);
        c = lerp(c, float3(.060, .030, .016) + float3(.5, .25, .08) * .3, cut(sl, W) * (1 - in_)); c = lerp(c, float3(.050, .012, .010) + float3(.55, .24, .07) * .5 * ss(-.02, .01, r.x + .080), cut(who, W) * (1 - in_));
        float2 l = r - float2(.060, .052); c += float3(1.5, .80, .28) * (1.3 * exp(-dot(l, l) * 6000) + .30 * exp(-length(l) * 17)) * (.9 + .1 * n1(t * 9)) * (1 - in_);
        c += float3(.5, .6, .65) * .35 * exp(-sq((r.y - .004) / .012)) * ss(-.08, -.12, r.x) * ss(-.42, -.12, r.x) * n2(float2(r.x * 40 - t * 9, r.y * 90)) * (1 - rest) * (1 - in_);
    }
    // Snow that thickens and passes. And always a few flakes.
    [branch] if (Cloud > 0) [loop] for (int s = 0; s < 3; s++) {
        float2 g = float2(p.x + .05 * sin(t * .7 + p.y * 4 + s) + t * (.10 + .03 * s), p.y + t * (.20 + .06 * s)) * (11 - 2.5 * s) + s * 6.1, i = floor(g), e = g - i - .2 - .6 * h22(i);
        c = lerp(c, float3(.30, .36, .42), Cloud * ss(.17, .05, length(e)) * step(.50, h21(i)) * .85);
    }
    [loop] for (int l = 0; l < 2; l++) {
        float2 g = float2(p.x + .05 * sin(T * .5 + p.y * 4 + l) + T * .012, p.y + T * (.035 + .02 * l)) * (7 + 4 * l) + l * 9.1;
        float2 i = floor(g), e = g - i - .2 - .6 * h22(i);
        c += exp(-dot(e, e) * 190) * step(.84, h21(i + 3)) * float3(.12, .18, .20) * (1 + Strong);
    }
    return float4(c, 1);
}
#include "frame.hlsli"
