// A day of hot-air balloons, two and a half minutes long: filled by the light of their flames before dawn, up over a land
// of stone towers, out above a sea of clouds, down to a river that mirrors them, and at night a glow to music and fireworks.
#define SPP 2
#define SOFT float2(.42, .13)
#include "common.hlsli"

static float t;
#define Morning K[0].y     // how light it is, how high above the land, whether there is a river
#define High K[0].z
#define River K[0].w
#define Sun K[1].xyz
#define Air K[2].xyz
#define Low K[3].xyz
#define Disc K[1].w        // how high the sun is
#define Bursts K[2].w
#define Many K[3].w
#define Where(b) K[8 + (b) * 3]      // where, how large, which one
#define Hang(b) K[9 + (b) * 3]       // how it leans, how empty it is, how its flame burns
#define Light(b) K[10 + (b) * 3].x
#define Bird(n) K[62 + (n)]
#define Burst(n) K[72 + (n)]

// One balloon. `q` in its own size: the envelope is about 1 high, its middle at 0.
float4 balloon(float2 q, int kind, float fire, float px, float haze) {
    [branch] if (abs(q.x) > .62 || q.y > .62 || q.y < -1.02) return 0;
    float4 o = 0;
    // Round above, drawn in to the mouth below.
    float y = q.y, r = y > 0 ? .5 * sqrt(saturate(1 - sq(y / .52))) : lerp(.5, .115, pow(saturate(-y / .58), 1.55)) * (1 - .0 * y);
    float env = max(abs(q.x) - r, max(y - .52, -.58 - y)), in_ = cut(env, px);
    [branch] if (in_ > 0) {
        float u = clamp(q.x / max(r, .01), -1, 1), a = asin(u) / PI + .5;    // 0 to 1 across what we see
        float gore = a * 8 + kind * .5, bulge = frac(gore) - .5;
        float3 A, B;
        if (kind == 0) { A = float3(.92, .13, .050); B = float3(1.0, .66, .12); }
        else if (kind == 1) { A = float3(.020, .33, .40); B = float3(.95, .88, .72); }
        else if (kind == 2) { A = float3(.55, .085, .40); B = float3(1.0, .48, .20); }
        else { A = float3(.10, .16, .58); B = float3(.92, .30, .24); }
        float stripe = kind == 1 ? step(.5, frac(gore * .5)) : kind == 2 ? step(0, sin(y * 17 + (abs(bulge) - .25) * 4)) : kind == 3 ? step(.5, frac(gore * .5 + y * 1.6)) : step(.5, frac(gore * .5)) * step(abs(y + .02), .30) + step(.30, abs(y + .02)) * step(y, 0);
        float3 col = lerp(A, B, stripe);
        float3 n = normalize(float3(u * .95 + bulge * .22, y * 1.5 + .12, sqrt(saturate(1 - u * u)) + .15));
        float l = saturate(dot(n, normalize(float3(.72, .28, .42))));
        float3 c = col * (Air * (.9 + .6 * n.y) + Sun * l * 1.15);
        // The flame makes the whole of it glow from within, most near the mouth.
        float glow = fire * (.25 + 1.25 * exp(-dot(float2(q.x, y + .42) * float2(1.5, 1.1), float2(q.x, y + .42) * float2(1.5, 1.1)) * 3.2)) * (.72 + .28 * sqrt(saturate(1 - u * u)));
        c += (col + .03) * float3(1.9, 1.0, .42) * glow;
        // Seams.
        c *= 1 - .22 * ss(.44, .5, abs(bulge)) * ss(1.0, .8, abs(u));
        o = float4(c, in_);
    }
    // Ropes, basket, people, flame.
    float rope = min(abs(abs(q.x) - lerp(.050, .108, saturate((y + .86) / .28))) - .0045, 9);
    o = lay(o, float3(.05, .035, .03) + Sun * .06, cut(max(rope, max(-.86 - y, y + .58)), px) * .9);
    float2 f = q - float2(0, -.70);
    float fl = exp(-sq(f.x / (.030 * saturate(1 - f.y / .17) + .003))) * step(0, f.y) * ss(.19, .02, f.y);
    o.rgb += fl * fire * float3(4.5, 2.2, .7); o.a = max(o.a, fl * fire);
    float ppl = min(length(q - float2(-.026, -.835)) - .021, length(q - float2(.030, -.830)) - .021);
    o = lay(o, float3(.03, .02, .02) + Sun * .05, cut(ppl, px));
    float b = box(q - float2(0, -.905), float2(.062, .050)) - .010;
    float weave = .75 + .25 * sin(q.x * 190) * sin(q.y * 190);
    o = lay(o, float3(.34, .165, .065) * weave * (Air * 1.3 + Sun * (.45 + 4.5 * max(q.x, 0)) + fire * float3(.9, .45, .15) * .35), cut(b, px));
    return o;
}

float4 paint(float2 p, float k) {
    t = K[0].x;
    const float BANK = -.265;
    bool wet = River > .5 && p.y < BANK; float2 P0 = p;
    if (wet) { float deep = BANK - p.y; p.y = BANK + deep * 1.45; p.x += (n2(float2(p.x * 7 + t * .3, deep * 64 - t * .8)) - .5) * (.008 + .16 * deep); }
    float2 land = p + float2(0, High * .62);
    float3 high = lerp(float3(.006, .009, .034), float3(.028, .040, .112), Morning);

    float h = p.y + .17 + .12 * High;
    float3 c = lerp(Low, lerp(Low * .35 + high * .5, high, ss(.10, .42, h)), ss(-.02, .34, h));
    [branch] if (Morning < 1 && p.y > -.05) c += (1 - Morning) * stars(p * 12 + 6, .20, .070) * ss(-.05, .25, p.y) * float3(.9, .95, 1.1);
    float2 s = p - float2(.56, Disc);
    c += Morning * (float3(1.3, .52, .16) * .55 * exp(-length(s) * 3.0) + float3(3.2, 2.0, .9) * cut(length(s) - .062, W * 2));
    [branch] if (p.y > 0) { float cl = fbm(float2(p.x * 1.5 - T * .010, p.y * 8), 3);
    c = lerp(c, Low * .95 + Sun * .10, ss(.50, .78, cl) * ss(.0, .14, p.y) * .5); }

    // Ridges and chimneys of stone, each layer deeper in the mist.
    [loop] for (int i = 0; i < 3; i++) {
        float x = land.x * (1.0 + .25 * i) + i * 4.1 + T * .0016 * (i + 1);
        float top = -.185 - .075 * i + .075 * n1(x * 2.1 + 3) + .020 * n1(x * 9);
        float cell = .155 + .045 * i, n = floor(x / cell), r = h11(n + i * 23);
        float cx = (x - (n + .3 + .4 * r) * cell), hi = (.060 + .115 * h11(n * 3.3 + i)) * step(.28, r);
        // A cone with a cap of harder rock.
        float cone = top + hi * (1 - pow(saturate(abs(cx) / (.022 + .30 * hi)), 1.4));
        float cap = max(abs(cx) - .017 - .05 * hi, abs(land.y - top - hi * .97) - .010);
        float edge_ = min(land.y - max(top, cone), cap); [branch] if (edge_ > W) continue;
        float side = saturate(.45 + cx * 18);
        float3 rock = lerp(float3(.115, .062, .050), float3(.17, .095, .065), h11(n + 9)) * (.8 + .4 * n2(float2(x * 20, land.y * 60)));
        float3 col = rock * (Air * 2.1 + Sun * (.20 + .95 * side * step(top - .01, land.y)));
        // A few windows cut into the stone have a light in them at night.
        float win = cut(box(float2(cx, land.y - top - hi * .45), float2(.0048, .0068)), W) * step(.6, r) * step(.05, hi);
        col += win * (1 - Morning) * float3(1.7, .80, .22);
        float mist = lerp(.62, .12, i / 2.);
        col = lerp(col, Low * .62, saturate(mist + .5 * ss(top + .02, top - .07, land.y)));
        c = lerp(c, col, cut(edge_, W * 1.3));
    }
    // The sea of clouds they come out of.
    [branch] if (High > 0) [loop] for (int c1 = 0; c1 < 3; c1++) {
        float2 g = float2(p.x * (1.5 + .5 * c1) + t * (.020 + .020 * c1) + c1 * 5, p.y * 3.2); float n = fbm(g, 4), n_ = fbm(g + float2(-.12, .32), 3), tp = lerp(-.75, -.165 - .095 * c1, High) + .17 * (n - .45), l = saturate(.42 + (n - n_) * 3.6);
        c = lerp(c, lerp(high * .9 + Low * .22, Low * .75 + Sun * .42, l) * lerp(1, .55, ss(tp, -.6, p.y)), ss(tp + .022, tp - .035, p.y) * .95);
    }
    float ms = 0; [branch] if (p.y < -.20) ms = n2(float2(p.x * 2.2 + T * .05, p.y * 9)) * .6 + .4 * n2(float2(p.x * 5 - T * .04, p.y * 15));
    [branch] if (p.y < -.20) c = lerp(c, Low * .74 + Sun * .05, ss(-.20, -.44, p.y) * (.25 + .75 * ms) * .8 * (1 - High));

    // The balloons, far ones first.
    [loop] for (int b = 0; b < (int)Many; b++) {
        float z = Where(b).z, burn = Hang(b).w, flat2 = Hang(b).z, fire = Light(b); float2 at = Where(b).xy;
        float2 q = p - at + float2(0, flat2 * .33 * z);
        [branch] if (abs(q.x) > z * 2.4) continue;
        q = float2(Hang(b).x * q.x - Hang(b).y * q.y, Hang(b).y * q.x + Hang(b).x * q.y) / z; q /= float2(lerp(1, .42, flat2), lerp(1, .80, flat2));
        float far = saturate(1.15 - z * 3.2);
        float4 s4 = balloon(q, (int)Where(b).w, fire, W / z * 1.15, far);
        float3 col = lerp(s4.rgb / max(s4.a, .001), Low * .75 + high * .3, far * .42 * (1 - .5 * saturate(fire)));
        c = lerp(c, col, s4.a);
        c += float3(1.5, .68, .20) * burn * (1 - .6 * Morning) * z * .55 * exp(-length(p - at + float2(0, .30 * z)) / z * 2.6);
    }
    // Fireworks over the glow.
    [branch] if (Bursts > 0) [loop] for (int f1 = 0; f1 < (int)Bursts; f1++) {
        float u = Burst(f1).z; float2 o = Burst(f1).xy; [branch] if (abs(p.x - o.x) > .36) continue;
        float3 hue = f1 % 4u == 0 ? float3(1.0, .55, .18) : f1 % 4u == 1 ? float3(.30, .75, 1.0) : f1 % 4u == 2 ? float3(1.0, .28, .55) : float3(.55, 1.0, .40);
        float up2 = saturate(u / .7); if (up2 < 1) { float2 e = p - float2(o.x, lerp(-.3, o.y, 1 - sq(1 - up2))); c += exp(-dot(e * float2(1, .35), e * float2(1, .35)) * 9000) * float3(1.6, 1.1, .6); continue; }
        u -= .7; float2 e = p - o + float2(0, .09 * u * u); float r = length(e); [branch] if (r > .36) continue; float a2 = atan2(e.y, e.x) / TAU * 20 + f1, rc = .25 * (1 - exp(-u * 2.6)) * (.78 + .44 * h11(floor(a2) + f1 * 31)); c += hue * (ss(.5, .0, abs(frac(a2) - .5) * r * 9) * ss(.040, .0, abs(r - rc)) * 2.6 + .10 * exp(-r * 7)) * ss(2.4, .3, u) * (.75 + .25 * sin(u * 40 + a2 * 9));
    }
    if (wet) c = c * float3(.66, .66, .72) + Low * .035 + Morning * float3(1.2, .55, .2) * .25 * exp(-sq((P0.x - .56) * 4)) * ss(.5, .9, n2(float2(P0.x * 16, P0.y * 70 + t * 2)));
    else if (River > .01) { c = lerp(c, Low * .30, River * ss(.012, .0, abs(p.y - BANK)) * .7); float rd = n1(p.x * 60) * .055 * step(.4, n1(p.x * 3 + 4)); c = lerp(c, float3(.035, .040, .020) * (1 + Morning), River * cut(p.y - BANK - rd, W) * step(BANK, p.y)); }
    // Birds in the morning.
    [branch] if (Morning > 0) [loop] for (int n = 0; n < (Half > 1.3 ? 10 : 5); n++) {
        float2 q = p - Bird(n).xy; q.x = abs(q.x); [branch] if (q.x > .03) continue;
        float wing = .010 * sin(T * 7 + n * 1.3);
        float dd = abs(q.y - wing * sin(saturate(q.x / .022) * PI * .7)) ;
        c = lerp(c, float3(.03, .022, .035), cut(dd - .0030, W) * step(q.x, .021) * Morning * .85);
    }
    return float4(c * ss(0, 1.2, t) * (1 - ss(148.8, 150, t)), 1);
}
#include "frame.hlsli"
