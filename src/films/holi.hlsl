// Holi, two and a half minutes: the fire of the night before, and then a white street with everybody in white, until nothing
// and nobody is white any more.
#define SPP 3
#define SOFT float2(.34, .11)
#include "common.hlsli"
#include "figures.hlsli"
#include "party.hlsli"

static float t;
#define PARTS 2
#define Day PLACE
#define U K[0].z
#define Dark K[0].w
#define CamNow K[1]
#define Many K[1].w
#define Jets K[2].x
#define Aim K[2].y
#define Bow K[2].z
#define Twist K[2].w
#define Wall K[3].x       // how much of the street has been coloured
#define Cloud_(i) K[4 + (i)]
#define One(i) K[12 + (i) * 2]
#define Stain(i) K[13 + (i) * 2]
#define BITS 36
static const float G = -.36;
// The powders: pink, yellow, green, blue, violet, orange.
float3 gulal(float h) { h = frac(h) * 6; return h < 1 ? float3(1.0, .045, .32) : h < 2 ? float3(1.0, .66, .02) : h < 3 ? float3(.08, .72, .16) : h < 4 ? float3(.03, .36, 1.0) : h < 5 ? float3(.50, .09, .92) : float3(1.0, .26, .02); }

float3 bonfire(float2 p) {
    float2 b = beyond(4); float fl = .85 + .2 * n1(T * 7); float3 c = lerp(float3(.075, .045, .085), float3(.008, .011, .042), ss(-.25, .4, b.y)) + stars(b * 12, .22, .07) * ss(-.1, .2, b.y); float2 m = b - float2(.52, .30); c += cut(length(m) - .075, W * 2) * float3(1, .96, .84) + float3(.3, .32, .42) * .3 * exp(-length(m) * 6);
    [loop] for (int i = 0; i < 2; i++) { float2 v = beyond(2.4 - .8 * i); float wd = .30, x = v.x / wd + i * 1.6, n = floor(x), u = (x - n - .5) * wd, h = -.10 - .05 * i + .13 * h11(n * 2.3 + i), d = max(v.y - h, abs(u) - wd * .49); float3 w = float3(.10, .060, .060) * (.4 + .3 * i) + float3(1.2, .42, .10) * fl * .20 * exp(-abs(v.x) * 1.6) * (.5 + .7 * ss(-.2, .1, h - v.y)); float2 g = float2(frac(u * 11) - .5, (v.y - h + .06) * 11); w = lerp(w, float3(1.3, .65, .20), cut(max(abs(g.x) - .2, abs(g.y) - .3) / 11, W) * step(.4, h21(float2(floor(u * 11), n)))); c = lerp(c, w, cut(d, W * 1.4)); }
    c = lerp(c, float3(.085, .050, .035) + float3(1.1, .40, .09) * fl * .42 * exp(-abs(p.x) * 2.2), cut(p.y - G - .01, W));
    float2 q = p - float2(0, G + .01); float lg = 9; [loop] for (int l = 0; l < 7; l++) { float a = (l - 3) * .17; lg = min(lg, seg(q, float2(a * .85, 0), float2(-a * .25, .26 - .02 * abs(l - 3.))).x - .014); } c = lerp(c, float3(.14, .060, .025) * (.5 + fl), cut(lg, W)); float n = n2(float2(q.x * 12, q.y * 5 - T * 2.6)) * .6 + n2(float2(q.x * 29, q.y * 11 - T * 5.2)) * .4, hi = .52 * (1 - sq(q.x / .30)) * (.85 + .2 * n1(T * 2.3)), h = ss(.10, -.55, q.y / max(hi, .01) - 1.05 * n + .05) * step(-.02, q.y); c = lerp(c, lerp(float3(1.3, .20, .02), lerp(float3(2.0, .75, .08), float3(2.6, 1.8, .7), ss(.5, 1, h)), ss(.1, .6, h)), ss(.02, .35, h)); c += float3(1.3, .45, .09) * fl * .50 * exp(-length(q - float2(0, .18)) * 2.7);
    // People in a ring round it, dark against the light, arms in the air.
    [loop] for (int k = 0; k < (Half > 1.3 ? 14 : 8); k++) { float x = (k - (Half > 1.3 ? 4.5 : 3.5)) * .235 + .03 * sin(T * 1.1 + k); if (abs(x) < .16) continue; float2 e = (p - float2(x, G - .035 + .010 * abs(sin(T * 4 + k)))) / .155; [branch] if (abs(e.x) > .8 || e.y > 2.1) continue; float s = x < 0 ? 1 : -1, sw = .15 * sin(T * 4 + k * 1.3); float d = max(abs(e.x) - .20 - .16 * (.75 - e.y) * (k % 2u), max(-e.y, e.y - .95)); d = min(d, length(e - float2(0, 1.20)) - .17); d = min(d, min(seg(e, float2(-.12, .88), float2(-.34 + sw, 1.50)).x, seg(e, float2(.12, .88), float2(.34 + sw, 1.45)).x) - .055); float rim = ss(.0, -.06, d) ; c = lerp(c, float3(.020, .012, .018), cut(d * .155, W)); c += float3(1.3, .50, .12) * fl * ss(-.075, -.0, d) * cut(d * .155, W) * ss(-.1, .25, e.x * s) * .85; }
    return c;
}
float3 street(float2 p) {
    float2 b = beyond(3.5); float3 c = lerp(float3(.34, .48, .60), float3(.040, .19, .50), ss(-.1, .5, b.y)), sun = float3(1.0, .92, .76), air_ = float3(.20, .24, .31); c = lerp(c, .80, ss(.52, .78, fbm(float2(b.x * 1.3 + T * .012, b.y * 4.5), 4)) * .6);
    // What stands behind the near houses need not be painted.
    float2 fr = beyond(1.2); float fx = fr.x / .46 + 2, fn_ = floor(fx); bool hid = max(fr.y - (.09 + .13 * h11(fn_ * 2.3 + 4)), abs((fx - fn_ - .5) * .46) - .46 * .495) < -.004 || p.y < G;
    [loop] for (int i = 0; i < 2; i++) { if (i == 0 && hid) continue; float2 v = beyond(1.8 - .6 * i); float wd = .52 - .06 * i, x = v.x / wd + i * 1.5 + .5, n = floor(x), u = (x - n - .5) * wd, h = .13 - .04 * i + .13 * h11(n * 2.3 + i * 4), d = max(v.y - h, abs(u) - wd * .495); [branch] if (d > W * 2) continue; float3 w = .78 * (air_ * 1.1 + sun * (.34 + .22 * ss(wd * .5, -wd * .5, u))); 
        // Balconies and arches of old houses; flags between them; and all the powder that has hit the walls.
        float2 g = float2(frac(u * 7.5) - .5, frac((v.y + .36) * 5.2) - .45); float ar = max(abs(g.x) - .24, max(-g.y - .36, g.y - .16 - .22 * sqrt(saturate(1 - sq(g.x / .24))))); w = lerp(w, w * float3(.30, .33, .42), cut(ar / 7, W)); w *= 1 - .25 * ss(.03, .0, abs(frac((v.y + .36) * 5.2) - .93)); w = lerp(w, lerp(w, .9, .3), step(h - .020, v.y));
        [loop] for (int l = 0; l < 2; l++) { float2 k = float2(v.x, v.y) * (3.1 + 1.7 * l) + i * 7 + l * 4, id = floor(k), e = k - id - .5 - .4 * (h22(id) - .5); float hh = h21(id + 2), big = .55 * ss(hh * .9, hh * .9 + .12, Wall), r = length(e) + .24 * (n2(k * 5) - .5); w = lerp(w, w * gulal(h21(id + 9)) * 1.35, ss(big, big * .4, r) * .85 * step(.02, big)); } c = lerp(c, lerp(w, air_, .22 - .2 * i), cut(d, W * 1.3)); }
    { float2 v = beyond(1.4); [loop] for (int s = 0; s < 2; s++) { float y = .30 - .05 * s - .05 * cos(v.x * 2.4 + s * 2), x = v.x * 15 + s * .5, id = floor(x); float2 e = float2((frac(x) - .5) / 15, v.y - y); float fl = max(abs(e.x) - .020 * (1 + e.y / .045), max(e.y, -e.y - .045)); c = lerp(c, .3, ss(W, 0, abs(e.y))); c = lerp(c, gulal(h11(id + s * 9)) * (air_ + sun * .7), cut(fl, W)); } }
    float d = G + .035 - p.y; float2 g = float2(p.x / (d + .2), .2 / (d + .2)); float3 f = .62 * (air_ + sun * .55) * (.78 + .3 * n2(g * float2(4, 15))); [loop] for (int l = 0; l < 2; l++) { float2 k = g * float2(2.1, 5.5) * (1 + .6 * l) + l * 5, id = floor(k), e = k - id - .5 - .4 * (h22(id) - .5); float hh = h21(id + 5), big = .62 * ss(hh * .8, hh * .8 + .1, Wall); f = lerp(f, f * gulal(h21(id + 3)) * 1.4, ss(big, big * .3, length(e) + .25 * (n2(k * 4) - .5)) * .9 * step(.02, big)); } c = lerp(c, f, cut(-d, W * 1.5));
    // And at last a bow over all of it.
    float rb = length(b - float2(.1, -.42)) - .78; c += Bow * .30 * saturate(1 - abs(rb / .034 - float3(1, 0, -1))) * ss(-.05, .25, b.y); return c;
}
// Somebody in white. `s` is what the powder has left: a colour, how much, the one before it.
void dancer(inout float3 c, float2 p, int i) {
    float4 o = One(i), st = Stain(i); float z = o.y; float2 q = (p - float2(o.x, G)) / z; [branch] if (abs(q.x) > .62 || q.y > 1.45 || q.y < -.05) return; float a = o.z, hop = .045 * abs(sin(a)), sw = .13 * sin(a); q.y -= hop; bool she = i % 2 == 1; float px = W / z;
    float3 skin = lerp(float3(.72, .44, .28), float3(.52, .30, .19), h11(i + 3.3)), cloth = .92, A = gulal(st.x), B = gulal(st.z + .17); float n = fbm(q * 4.3 + i * 7, 3); float3 pat = lerp(A, B, ss(.40, .60, n)); cloth = lerp(cloth, pat, saturate(st.y * ss(.72 - .62 * st.y, .90 - .62 * st.y, n2(q * 5.5 + i * 3) * .6 + .4 * n2(q * 13)) * 1.3)); float3 face = lerp(skin, A, st.y * .75 * ss(.35, .6, n2(q * 9 + i)));
    float2 hipp = float2(.02 * sin(a), .44), nk = float2(-.02 * sin(a), .80), hd = nk + float2(0, .125); float legs, body;
    if (she) { legs = max(abs(q.x - sw * .5 * (1 - q.y / .5)) - .09 - .17 * (1 - q.y / .50), max(-q.y - .0, q.y - .52)); body = seg(q, float2(hipp.x, .50), nk).x - .088; } else { legs = min(seg(q, hipp + float2(-.04, 0), float2(-.10 - sw * .6, .03 + .05 * max(cos(a), 0))).x, seg(q, hipp + float2(.04, 0), float2(.10 + sw * .6, .03 + .05 * max(-cos(a), 0))).x) - .052; body = min(seg(q, hipp - float2(0, .06), nk).x - .105, 9); }
    float th = o.w, up = .5 + .5 * sin(a * .5 + i); float2 h1 = th < 0 ? float2(-.28, .62) : lerp(float2(.24, .96 + .30 * up), float2(.38, 1.05), th), h2 = float2(-.26, .92 + .34 * (1 - up)); float arms = min(seg(q, nk + float2(.07, -.03), h1).x, seg(q, nk + float2(-.07, -.03), h2).x) - .036; float head_ = length(q - hd) - .092;
    c *= 1 - .4 * exp(-sq((p.x - o.x) / (.30 * z)) - sq((p.y - G) / .012)); c = lerp(c, Line, cut(min(min(legs, body), min(arms, head_)) - .018, px)); c = lerp(c, lit(she ? cloth : cloth * .92, normalize(float3(q.x * 3, .1, .8))) * (she ? .85 + .2 * step(.5, frac(q.x * 16)) : 1), cut(legs, px)); c = lerp(c, lit(cloth, bulge(float2((q.x - lerp(hipp.x, nk.x, .5)) * 8.5, 0))), cut(body, px)); c = lerp(c, lit(length(q - h1) < .09 || length(q - h2) < .09 ? face : cloth, float3(0, .4, .9)), cut(arms, px)); c = lerp(c, lit(face, bulge((q - hd) / .095)), cut(head_, px));
    float hr = she ? min(max(length(q - hd - float2(0, .012)) - .104, hd.y - .005 - q.y + .5 * abs(q.x - hd.x)), seg(q, hd + float2(-.07, .02), float2(-.13 - sw * .4, .58)).x - .030) : max(length(q - hd - float2(0, .010)) - .102, hd.y + .020 - q.y); c = lerp(c, lerp(.025, A, st.y * .55 * step(.5, n2(q * 31))), cut(hr, px)); c = lerp(c, .02, cut(min(length(q - hd - float2(-.032, -.004)), length(q - hd - float2(.032, -.004))) - .011, px)); c = lerp(c, .9, cut(max(abs(length(q - hd - float2(0, -.018)) - .038) - .007, q.y - hd.y + .030), px));
}
void powder(inout float3 c, float2 p, float4 k) {
    float u = k.z; [branch] if (u > 6.2) return; float3 col = gulal(frac(k.w)); float2 e = p - k.xy; if (u < .55) { c = lerp(c, col * .9, cut(length(e) - .020, W)); float2 b = e + float2(0, .0); c = lerp(c, col, ss(.07, .0, length(b)) * .5); return; }
    float v = u - .55, R = .11 + .22 * (1 - exp(-v * 3.0)) + .012 * v, d = length(e * float2(1, 1.15)) / R; [branch] if (d > 1.5) return; float2 g = e / R; float n = fbm(g * 1.9 + k.w + float2(0, -v * .12), 4), a = ss(1.05, .15, d + 1.15 * (.52 - n)) * ss(6.2, 1.4, u); float l = saturate(.55 + 2.2 * (n - fbm(g * 1.9 + k.w + float2(-.25, .30 - v * .12), 3))); c = lerp(c, col * (.50 + .62 * l) + .05, a * .93);
    // Grains that fly ahead of it.
    float an = atan2(e.y, e.x), r = length(e), ang = floor(an * 6), h = h11(ang + floor(k.w) * 3); c = lerp(c, col, ss(.35, .1, abs(frac(an * 6) - .5)) * ss(.020, .004, abs(r - R * (1.0 + .5 * h) * (1 - .3 * exp(-v * 4)))) * ss(1.3, .2, v) * .9);
}
float4 paint(float2 p, float k) {
    t = K[0].x; HELD(CamNow, p) KeyFrom = float3(-.35, .68, .64); Key = float3(.92, .84, .68); Fill = float3(.24, .26, .32); Line = float3(.06, .04, .06); float3 c;
    if (Day < .5) { c = bonfire(p); int2 w = those(BITS, p.x); [loop] for (int n = w.x; n < w.y; n++) { float2 e = p - K[n].xy; c += float3(2.2, .8, .15) * exp(-dot(e, e) / max(sq(K[n].z * .6), 1e-7)) * exp(-abs(K[n].x) * 2.2); } }
    else {
        c = street(p); [loop] for (int j = 0; j < 8; j += 2) powder(c, p, Cloud_(j)); [loop] for (int i = 0; i < (int)Many; i++) dancer(c, p, i);
        // Syringes as long as an arm, and what comes out of them.
        [branch] if (Jets > 0) [loop] for (int s = -1; s <= 1; s += 2) { float2 o = float2(s * (Half > 1.3 ? 1.05 : .78), -.10); float an = (s > 0 ? PI - .35 : .35) - s * .35 * (Aim - .5); float2 d = float2(cos(an), sin(an)), e = p - o; float l = dot(e, d), h = dot(e, float2(-d.y, d.x)); float3 col = gulal(floor(t * .5) * .29 + (s > 0 ? .5 : 0)); c = lerp(c, lit(float3(.95, .66, .18), float3(0, .5, .85)), cut(max(abs(h) - .019, max(-l - .16, l - .05)), W)); float y = .42 * l * l * 1.0, u = l - .05; float2 v = p - (o + d * max(l, 0) - float2(0, y)); float w0 = .006 + .050 * u, jet = ss(w0, w0 * .2, abs(v.y) * abs(d.x)) * step(0, u) * ss(1.25, .5, u) * (.55 + .7 * n2(float2(l * 30 - T * 16, h * 60))); c = lerp(c, col * 1.1 + .1, saturate(jet) * Jets * .85); }
        // Everything turns: a whirl of all the colours over the street.
        [branch] if (Twist > 0) { float2 e = (p - float2(0, .18)) * float2(1, 2.1); float r = length(e), a = atan2(e.y, e.x) - T * 2.3 + 3.2 * r, n = fbm(float2(r * 7 - T * .3, sin(a) * 1.3 + 3), 3), R = Half > 1.3 ? 1.5 : .75, m = ss(R, R * .45, r + .3 * (n - .5)) * ss(.08, .30, r); c = lerp(c, gulal(a / TAU + .2 * n + r * .6) * (.55 + .8 * n), m * Twist * .50 * ss(.35, .7, n)); }
        [loop] for (int j1 = 1; j1 < 8; j1 += 2) powder(c, p, Cloud_(j1));
        int2 w = those(BITS, p.x); [loop] for (int n = w.x; n < w.y; n++) { float2 e = p - K[n].xy; float r = K[n].z, h = K[n].w; if (h >= 2000) c = lerp(c, gulal(h * .29) * 1.1 + .1, cut(length(e) - r, W) * .9); else if (h >= 1000) { float3 col = gulal(h * .29); float d = length(e * float2(1, .9)) - r; c = lerp(c, Line, cut(d - .005, W)); c = lerp(c, lit(col, bulge(e / r * .95)) + .5 * ss(.35, .1, length(e / r - float2(-.3, .4))), cut(d, W)); } else c = lerp(c, gulal(h * .37), ss(r, r * .2, length(e)) * .75 * ss(.03, .3, Wall)); }
        [branch] if (Bow > 0) { float2 r = p * float2(46, 3.1); r.y += T * 4.6 + h11(floor(r.x)) * 9; c = lerp(c, gulal(h11(floor(r.x) * 1.7)) * 1.1, Bow * ss(148, 142, t) * step(.62, h21(floor(r))) * ss(.3, .05, abs(frac(r.x) - .5)) * ss(.5, .1, abs(frac(r.y) - .5)) * .6); }
    }
    c *= 1 - Dark; return float4(c, 1);
}
#include "frame.hlsli"
