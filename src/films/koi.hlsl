// A garden pond from above, through a day and a night: petals on the water, feeding time, a shower of rain, a frog, a
// dragonfly, red leaves, lanterns on the dark water, and a lotus that opens in the morning. Two and a half minutes.
#define SPP 2
#define SOFT float2(.34, .12)
#define BACK
#include "common.hlsli"

static const float LAP = 150;
#define Now K[0].x
#define Rain K[0].y
#define Night K[0].z
#define Eve K[0].w
#define Food K[1].x
#define Dawn K[1].y
#define Rings K[1].z          // how many rings are on the water
#define Fishes K[1].w
#define LeafLight K[2].xyz
#define Above K[3].xyz        // the sky in the water
#define Frog K[4]             // where it is, and which way it looks
#define High K[5].x
#define Legs K[5].y
#define Dive K[5].z
#define FrogOn K[5].w
#define Petal(i) K[6 + (i)]   // where, and how it is turned
#define Drift(i) K[9 + (i)]   // how much of it is seen, its size, how flat, how high
#define Fly K[12]             // the dragonfly: where, and which way
#define FlyOn K[13].x
#define Wing K[13].y
#define Autumn K[13].z
#define Open K[13].w          // the lotus
#define Ring(i) K[14 + (i)]   // where, since when, how strong
#define Pad(i) K[28 + (i)]    // where, size, where its cleft is
#define Lamp(i) K[44 + (i)]   // where, and how it is turned
#define Fire(i) K[53 + (i)]   // where, how bright; w belongs to the lantern of the same number
#define Box(j) K[69 + (j)]    // where fish j is: middle and half size
#define Fin(j) K[74 + (j)]    // how its fins and its tail stand
#define Spine(j, i) K[79 + (j) * 13 + (i)] // its back, head first: a point, and the way to the next

static const int M = 13;
static const float LONG[5] = { .60, .56, .42, .52, .47 };

// The slope of the surface.
float2 rings(float2 p) {
    float2 g = .0022 * float2(cos(p.x * 31 + T * 1.1 + 3 * n2(p * 4)), cos(p.y * 37 - T * 1.3 + 3 * n2(p * 5 + 4)));
    [branch] if (Rain > 0) [loop] for (int k = 0; k < 2; k++) {
        float2 c = p * (5.5 + 2.5 * k) + k * 3.7, id = floor(c); float h = h21(id + k * 9), l = frac(T * (.9 + .5 * h) + h * 7);
        float2 o = (id + .5 + (h22(id + floor(T * (.9 + .5 * h) + h * 7)) - .5) * .6 - k * 3.7) / (5.5 + 2.5 * k), d = p - o; float r = length(d), w = r - l * .085;
        g += Rain * d / max(r, .01) * sin(w * 110) * exp(-sq(w * 34)) * (1 - l) * .030;
    }
    [loop] for (int i = 0; i < (int)Rings; i++) {
        float2 d = p - Ring(i).xy; float r = length(d), w = r - Ring(i).z * .155;
        g += d / max(r, .01) * sin(w * 62) * exp(-sq(w * 11) - Ring(i).z * .72) * .020 * Ring(i).w;
    }
    return g;
}

float3 skin(int j, float s, float v) {
    // White with red; gold; slate blue with an orange belly; white, black and red; platinum.
    float n = n2(float2(s * 7.0 + j * 9.1, v * 1.1 + j * 3)) + .22 * n2(float2(s * 21, v * 3.5));
    if (j == 0) return lerp(float3(.93, .90, .86), float3(.92, .085, .020), ss(.60, .66, n) * ss(.97, .88, s));
    if (j == 1) return lerp(float3(.95, .46, .050), float3(1.0, .70, .20), .5 + .4 * (n - .5));
    if (j == 3) return lerp(lerp(float3(.93, .90, .86), float3(.02, .02, .03), ss(.68, .74, n)), float3(.88, .10, .02), ss(.44, .38, n));
    if (j == 4) return lerp(float3(.80, .84, .88), float3(.98, .95, .88), n);
    return lerp(lerp(float3(.60, .70, .80), float3(.20, .32, .46), ss(.40, .62, n) * ss(.9, .5, abs(v))), float3(.95, .36, .10), ss(.62, .95, abs(v)) * .8);
}

// Fish j at p. Alpha is its cover; `shadow` asks only for that.
float4 koi(float2 p, int j, bool shadow) {
    float2 out_ = abs(p - Box(j).xy) - Box(j).zw;
    [branch] if (max(out_.x, out_.y) > 0) return 0;
    float L = LONG[j], best = 9, at = 0;
    float2 way = float2(1, 0), c0 = 0;
    [loop] for (int i = 0; i < M - 1; i++) {
        float4 s = Spine(j, i); float2 q = p - s.xy; float h = saturate(dot(q, s.zw) / dot(s.zw, s.zw)); q -= s.zw * h; float d = dot(q, q);
        if (d < best) { best = d; at = i + h; way = s.zw; c0 = q; }
    }
    at /= M - 1; best = sqrt(best);
    [branch] if (best > L * .30) return 0;
    float2 dir = -normalize(way);
    float2 q = float2(dot(c0, dir), dot(c0, float2(-dir.y, dir.x))) / L;
    float ahead = (at < .001 ? q.x : 0);
    float wide = .098 * (at < .26 ? pow(saturate(1 - sq(1 - (at + .035) / .295)), .55) : pow(saturate(1 - (at - .26) / .78), .72)) + .006;
    float4 o = 0;
    float px = W / L * 1.25;
    // Fins like veils: two at the front that row slowly, two smaller ones, and the tail.
    float s0 = at + (at > .999 ? -q.x : 0), av = abs(q.y);
    float f0 = (s0 - .245) - av * lerp(.55, 1.05, Fin(j).x);
    float fan = max(abs(f0 + .005) - .055 - av * .18, max(av - .215, .05 - av));
    float f1 = s0 - .60 - av * .9;
    fan = min(fan, max(abs(f1) - .030 - av * .10, max(av - .105, .03 - av)));
    float4 te = Spine(j, M - 2); float2 td = normalize(te.zw), tq = p - te.xy - .5 * te.zw;
    tq = float2(dot(tq, td), dot(tq, float2(-td.y, td.x))) / L;
    tq.y -= Fin(j).y * tq.x * .9;
    float u = tq.x / .27;
    float tail = max(abs(tq.y) - .022 - .135 * pow(saturate(u), .85), max(-tq.x, tq.x - .27 + .11 * (1 - saturate(abs(tq.y) / .13))));
    float k = cut(tail, px) * (.85 - .45 * saturate(u));
    float body = length(float2(max(ahead, 0) * 1.2, q.y)) - wide, in_ = cut(body, px);
    if (shadow) return max(max(cut(fan, px) * .4, k * .7), in_);
    float3 veil = skin(j, .5, 0) * .6 + .12;
    o = lay(o, veil * (.72 + .28 * sin(atan2(av, s0 - .20) * 60)), cut(fan, px) * .62);
    o = lay(o, veil * (.75 + .25 * sin(atan2(tq.y, tq.x + .05) * 42)) * 1.1, k);
    // The body.
    [branch] if (in_ > 0) {
        float v = clamp(q.y / wide, -1, 1);
        float3 n = normalize(float3(-dir.y * v, dir.x * v, .85 * sqrt(1.001 - v * v)));
        float3 col = skin(j, at, v);
        float2 g = float2(at * 46, v * 3.2); g.x += .5 * fmod(abs(floor(g.y)), 2);
        float scale = .84 + .24 * ss(.55, .2, length(frac(g) - .5)) * ss(.2, .3, at);
        float l = saturate(dot(n, normalize(float3(-.4, .55, .75))));
        col = col * scale * (.20 + .95 * l) + .26 * pow(saturate(dot(n, normalize(float3(-.25, .35, .9)))), 30);
        // Back fin, and eyes at the sides of the head.
        col *= 1 - .30 * ss(.16, .05, abs(v)) * ss(.28, .36, at) * ss(.66, .55, at);
        float2 e = float2(at - .070 - ahead, abs(q.y) - .046);
        col = lerp(col, .01, ss(.020, .010, length(e)));
        o = lay(o, col, in_);
    }
    return o;
}

// The bed: pebbles under green water, with light moving over them. Once for each pixel.
float4 back(float2 p) {
    float2 q = p + rings(p) * 1.3, g = q * float2(9, 11) + .7 * n2(q * 5), i0 = floor(g);
    float d1 = 9; float2 id = 0;
    [loop] for (int y = -1; y <= 1; y++) [loop] for (int x = -1; x <= 1; x++) {
        float2 c0 = i0 + float2(x, y), o = c0 + .5 + .38 * (h22(c0) - .5) * 2;
        float d = length((g - o) * float2(1, 1.15)) - .18 * h21(c0 + 3);
        if (d < d1) { d1 = d; id = c0; }
    }
    float stone = ss(.55, .25, d1), tone = h21(id);
    float3 c = lerp(float3(.004, .020, .022), lerp(float3(.018, .060, .058), float3(.060, .082, .066), tone) * (.62 + .5 * ss(.5, .0, d1)), stone * .50);
    [branch] if (Night < 1) {
        float w1 = abs(sin(q.x * 9 + 3.2 * n2(q * 4 + T * .16) + T * .3)), w2 = abs(sin(q.y * 11 - 3.1 * n2(q * 5 - T * .14) - T * .24));
        c += float3(.045, .125, .095) * pow(1 - w1 * w2, 7) * .9 * (1 - Rain * .8) * (1 - Night);
    }
    float2 m = p * float2(.75, 1.2); m.x = max(abs(m.x) - 1.3, 0) + min(abs(m.x), .75);
    c *= .55 + .55 * exp(-dot(m, m) * 1.1);
    return float4(c * (1 - .35 * Rain), .28 + .5 * n2(p * 2.2 + T * .03));
}

float4 paint(float2 p, float k) {
    float t = Now;
    float2 sl = rings(p), q = p + sl * 1.3, nrm = sl * 46;
    float3 c = Back.rgb;
    // Shadows first, lying deeper and to the side; then the fish, the small one lowest.
    [loop] for (int j = (int)Fishes - 1; j >= 0; j--) c *= 1 - .60 * koi(q - float2(.035, -.050) * (j == 2 ? .6 : 1), j, true).a;
    [loop] for (int f = (int)Fishes - 1; f >= 0; f--) {
        float4 s = koi(q, f, false);
        float3 wet = lerp(s.rgb / max(s.a, .001), float3(.02, .09, .085), (f == 2 ? .40 : .12) + .22 * Rain);
        c = lerp(c, wet, s.a);
    }
    // The sky on the surface: soft clouds, and glints on every ring. By evening less is seen of what lies below.
    c *= 1 - .45 * Eve - .74 * Night - .25 * Dawn;
    c += Above * Back.a * (.55 + .6 * Eve + .5 * Dawn);
    c += lerp(float3(1.0, .96, .84), float3(1.0, .62, .30), Eve) * pow(saturate(dot(normalize(float3(nrm, 1)), normalize(float3(-.50, .62, 1)))), 60) * .55 * (1 - .6 * Night) * (1 - .80 * Rain);
    c += Rain * float3(.20, .27, .28) * saturate(dot(nrm, float2(-.6, .8)) * .9);
    // The moon lies in the water and breaks with every ring.
    [branch] if (Night > 0) {
        float2 mo = p + nrm * .055 - float2(.30 - .0035 * (t - 104), .17);
        c += Night * (float3(.85, .84, .72) * ss(.088, .078, length(mo)) * (.9 - .25 * ss(.45, .6, n2(mo * 30))) + float3(.16, .18, .22) * exp(-length(mo) * 7));
    }

    // Lilies. Only those of this part of the pond are looked at.
    int l0 = p.x < -1.22 ? 8 : p.x > 1.24 ? 12 : 0, l1 = p.x < -1.22 || p.x > 1.24 ? l0 + 4 : 8;
    [loop] for (int l = l0; l < l1; l++) {
        float4 P = Pad(l); float2 d = (p - P.xy) / P.z, e = d - float2(.016, -.024) / P.z;
        float r = length(d), r2 = length(e);
        [branch] if (min(r, r2) < 1.1) {
            // Its shadow, then the leaf.
            float a = atan2(e.y, e.x) - P.w; a -= TAU * round(a / TAU);
            c *= 1 - .5 * cut(max(r2 - 1 - .025 * sin(a * 7 + P.x * 9), .10 * r2 + .02 - abs(a) * r2) * P.z, W * 1.2);
            a = atan2(d.y, d.x) - P.w - .03 * sin(T * .3 + l); a -= TAU * round(a / TAU);
            float in_ = cut(max(r - 1 - .025 * sin(a * 7 + P.x * 9), .10 * r + .02 - abs(a) * r) * P.z, W * 1.2);
            float vein = ss(.05, .0, abs(frac(a / TAU * 11 + .5) - .5) * r * .9) * ss(1.0, .5, r);
            float3 s = lerp(float3(.035, .135, .050), float3(.085, .24, .075), ss(.1, .9, r) * .6 + .4 * n2(d * 4 + P.x * 9));
            s = s * (.75 + .45 * saturate(dot(d, normalize(float2(-.5, .7))) * .6 + .5)) + .07 * vein + float3(.20, .30, .14) * ss(.90, .99, r) * .6;
            // Drops run together on the leaves while it rains.
            float2 dr = (p - P.xy) * 40; float2 di = floor(dr); float dd = length(dr - di - .5 - (h22(di) - .5) * .5);
            s += ss(.30, .10, dd) * step(.72, h21(di)) * max(Rain, ss(60, 64, t) * (1 - ss(78, 86, t))) * .22;
            c = lerp(c, s * LeafLight, in_);
        }
    }
    // Lotus: closed at night, open again with the light.
    {
        static const float3 L[4] = { float3(-.72, .335, .115), float3(.74, -.245, .135), float3(-2.46, .30, .135), float3(2.52, -.27, .140) };
        int b = p.x < -1.6 ? 2 : p.x > 1.6 ? 3 : p.x > 0;
        float2 d = p - L[b].xy;
        float r = length(d) / (L[b].z * lerp(.55, 1, (Open - .28) / .72));
        [branch] if (r < 1.1) {
            float a = atan2(d.y, d.x) + b;
            [loop] for (int n = 0; n < 3; n++) {
                float pet = abs(frac((a + n * .39) / TAU * 8) - .5) * 2, edge_ = (1 - .27 * n) * (1 - .42 * pow(pet, 2.3));
                float3 pink = lerp(float3(1.0, .80, .84), float3(.92, .24, .42), saturate(r / edge_ * .9 - .12 + .25 * pet)) * (.52 + .26 * n + .30 * saturate(dot(d, float2(-4, 5))));
                c = lerp(c, pink * LeafLight * (1 + .5 * Dawn), cut((r - edge_) * .12, W * 1.2));
            }
            c = lerp(c, float3(1.0, .70, .10) * (.8 + .4 * sin(a * 9)) * LeafLight, cut((r - .19 * ss(.4, .9, Open)) * .12, W));
        }
    }
    // Food: thrown from the side, it lands, and is gone when they have been there.
    [branch] if (Food > 0 && abs(p.x + .06) < .7) [loop] for (int e = 0; e < 7; e++) {
        float st = 25.5 + e * 2.05, u = t - st; if (u < 0 || u > 5) continue;
        float2 o = float2(-.06, 0) + (h22(float2(e, 3.1)) - .5) * float2(.62, .36);
        [loop] for (int n = 0; n < 4; n++) {
            float2 h = h22(float2(n, e * 5.1)), at = o + (h - .5) * .15; float a = saturate(u / .6);
            at = lerp(float2(-.30, .85), at, a) + float2(0, .25 * 4 * a * (1 - a)); at += max(u - .6, 0) * (h - .5) * .010;
            float gone = 1 - ss(2.0 + 2.6 * h.x, 2.3 + 2.6 * h.x, u), size = .0125 * (1 + .7 * (1 - a));
            c *= 1 - .35 * gone * ss(size * 1.6, 0, length(p - at - float2(.008, -.012)));
            c = lerp(c, float3(.52, .27, .085) * (.7 + .6 * saturate(.5 - (p.x - at.x) * 40)), cut(length(p - at) - size, W) * gone);
        }
    }
    // The frog.
    [branch] if (FrogOn && length(p - Frog.xy - float2(0, .05 * High)) < .17) {
        float2 x = Frog.zw, f2 = p - Frog.xy - float2(0, .055 * High); float2 q2 = float2(dot(f2, x), dot(f2, float2(-x.y, x.x))) / (1 + .28 * High);
        q2.y = abs(q2.y);
        float d = length(q2 / float2(.052, .032)) - 1; d *= .032;
        d = smin(d, length(q2 - float2(.040, .0)) - .0235, .012);
        float2 knee = lerp(float2(-.022, .046), float2(-.058, .034), Legs), ft = lerp(float2(-.046, .030), float2(-.112, .042), Legs);
        d = min(d, min(seg(q2, float2(-.034, .018), knee).x - .0125, seg(q2, knee, ft).x - .0080)); d = min(d, seg(q2, float2(.024, .020), lerp(float2(.040, .046), float2(.070, .032), Legs)).x - .0070);
        float eye = length(q2 - float2(.048, .0165)) - .0090;
        float3 gr = lerp(float3(.13, .36, .045), float3(.34, .56, .10), ss(.012, .0, q2.y)) * (.75 + .5 * n2(f2 * 90)) * LeafLight;
        float2 sh = p - Frog.xy - float2(.02, -.03) * (1 + 2 * High); c *= 1 - .4 * (1 - Dive) * ss(.05, .01, length(sh));
        c = lerp(c, lerp(gr, float3(.02, .09, .085), .55 * Dive), cut(d, W));
        c = lerp(c, float3(.85, .62, .10), cut(eye, W)); c = lerp(c, 0, cut(eye + .0045, W));
    }
    // What falls from the trees.
    [loop] for (int e2 = 0; e2 < 3; e2++) {
        float4 P = Petal(e2), D = Drift(e2); float2 r = p - P.xy;
        [branch] if (D.x > 0 && abs(r.x) < .30 && abs(r.y) < .34) {
            float2 d = float2(P.z * r.x - P.w * r.y, P.w * r.x + P.z * r.y); d.y *= D.z;
            float a = atan2(d.y, d.x), shape;
            if (Autumn > .5) { shape = length(d) - .46 - .46 * pow(abs(cos(a * 2.5)), 1.5) * (1 - .35 * abs(a) / PI); shape = min(shape, max(abs(d.y) - .05, abs(d.x + .75) - .35)); }
            else shape = length(d * float2(.72, 1.15)) - 1 + .35 * ss(.3, 0, abs(d.y)) * ss(.6, 1.4, d.x);
            r -= float2(.05, -.07) * (D.w * 3 + .25); float2 sh = float2(P.z * r.x - P.w * r.y, P.w * r.x + P.z * r.y);
            c *= 1 - .35 * D.x * ss(.35, -.2, length(sh * float2(.72, 1.15)) - 1);
            float3 pc = Autumn > .5 ? lerp(float3(.75, .050, .025), float3(.98, .26, .04), saturate(.5 + d.x * .5)) * (1 - .35 * ss(.08, .0, abs(d.y))) : lerp(float3(1.0, .62, .72), float3(1.0, .88, .90), saturate(.5 + d.x * .5));
            c = lerp(c, pc * .92 * lerp(1, LeafLight, .6), cut(shape * D.y, W) * D.x);
        }
    }
    // The dragonfly.
    [branch] if (FlyOn && abs(p.x - Fly.x) < .22) {
        float2 f2 = p - Fly.xy, dir = Fly.zw, q2 = float2(dot(f2, dir), dot(f2, float2(-dir.y, dir.x))) / 1.15;
        float2 sh = f2 - float2(.05, -.08); float2 qs = float2(dot(sh, dir), dot(sh, float2(-dir.y, dir.x)));
        c *= 1 - .30 * ss(.016, .004, seg(qs, float2(-.10, 0), float2(.03, 0)).x);
        float bd = min(seg(q2, float2(-.105, 0), float2(.0, 0)).x - .0052, min(length(q2 * float2(.8, 1)) - .0125, length(q2 - float2(.021, 0)) - .0095));
        float y = abs(q2.y);
        float w3 = min(length((float2(q2.x - .004 - .12 * y, y - .058)) / float2(.0125, .055)) - 1, length((float2(q2.x + .016 + .12 * y, y - .052)) / float2(.0145, .050)) - 1);
        c = lerp(c, c + float3(.45, .62, .68) * .45 * LeafLight + .2 * ss(-.2, .0, w3), ss(.12, -.12, w3) * (.55 + .35 * Wing));
        c = lerp(c, lerp(float3(.02, .42, .60), float3(.10, .75, .55), step(.5, frac(q2.x * 62))) * (LeafLight * .9 + .1), cut(bd, W));
    }
    // Lanterns drift by in the dark, each with its light on the water.
    [branch] if (Night > 0) {
        int far = Half > 1.3;
        [loop] for (int n = 0; n < (far ? 9 : 5); n++) {
            float4 L = Lamp(n); float2 d = p - L.xy; float fl = Fire(n).w;
            [branch] if (abs(d.x) < .9) {
                c += Night * float3(1.0, .42, .10) * fl * (.16 * exp(-length(d + nrm * .03) * 7) + .30 * exp(-length(d + nrm * .05) * 17));
                float2 q2 = float2(L.z * d.x - L.w * d.y, L.w * d.x + L.z * d.y); float sqr = box(q2, .044) - .006;
                c = lerp(c, lerp(float3(1.7, .85, .26), float3(1.0, .30, .06), saturate(length(q2) / .055)) * fl, cut(sqr, W) * Night);
                c = lerp(c, float3(.35, .09, .02), ss(.0075, .0035, min(abs(sqr + .002), min(abs(q2.x), abs(q2.y)) + .0035)) * cut(sqr, W) * Night * .7);
            }
        }
        [loop] for (int m = 0; m < (far ? 16 : 9); m++) {
            float2 d = p - Fire(m).xy; float d2 = dot(d, d);
            [branch] if (d2 < .01) c += Night * Fire(m).z * (exp(-d2 * 9000) * 1.7 + exp(-d2 * 800) * .18) * float3(.75, 1.0, .25);
        }
    }
    // Mist of the morning.
    [branch] if (Dawn > 0) c = lerp(c, float3(.27, .20, .19), Dawn * .42 * ss(.35, .75, fbm(p * float2(1.6, 2.6) + float2(t * .06, 0), 3)));
    return float4(c, 1);
}
#include "frame.hlsli"
