// New Year, two and a half minutes: a city by the river waits for midnight, the last ten seconds, the sky in flames, lanterns,
// two glasses, the finale, and the first morning.
#define SPP 3
#define SOFT float2(.34, .11)
#include "common.hlsli"
#include "figures.hlsli"
#include "party.hlsli"

static float t;
#define Glasses K[0].y
#define Dark K[0].z
#define Dawn K[0].w
#define CamNow K[1]
#define Left K[2].x
#define Second K[2].y
#define Stroke K[2].z
#define Happy K[2].w
#define Boat1 K[3].x
#define Boat2 K[3].y
#define Drones K[3].z
#define Clink K[3].w
#define Shell(i) K[4 + (i)]
#define Rain_ K[13].x
#define Fans K[13].y
#define BITS 20
static const float WATER = -.225;

// All that burns in the sky at p.
float3 sky_fire(float2 p) {
    float3 c = 0; [loop] for (int i = 0; i < 9; i++) c += rocket(p, Shell(i), hue(h11(Shell(i).w * 1.7 + 2)) * 1.15 + .08);
    // Fans from the roofs, golden rain from the bridge.
    [branch] if (Fans > 0) [loop] for (int s = 0; s < (Half > 1.3 ? 5 : 3); s++) { float2 o = float2((s - (Half > 1.3 ? 1.5 : 1)) * .62, WATER + .03), e = p - o; float a = atan2(e.x, e.y), r = length(e), id = floor(T * 3.1 + s * .37), b = (h11(id + s * 7) - .5) * 1.5, u = frac(T * 3.1 + s * .37); c += Fans * hue(h11(id * 1.3 + s)) * (1.5 * exp(-sq((a - b) * r / .010)) * ss(u * .62, u * .62 - .20, r) * step(r, u * .62) * (1 - u) + .25 * exp(-r * 9)); }
    return c;
}
float3 city(float2 p) {
    float2 b = beyond(4); float3 c = lerp(lerp(float3(.060, .050, .13), float3(.008, .012, .046), ss(-.2, .5, b.y)), lerp(float3(1.05, .50, .22), lerp(float3(.44, .25, .34), float3(.060, .10, .26), ss(.05, .5, b.y)), ss(-.22, .12, b.y)), Dawn);
    c += (1 - Dawn) * stars(b * 12 + 3, .16, .066) * .9; float2 s = b - float2(.30, lerp(-.38, -.03, Dawn)); c += Dawn * float3(1.5, .8, .35) * (.42 * exp(-length(s) * 3.3) + 2 * cut(length(s) - .070, W * 2)); float cl = fbm(float2(b.x * 1.3 + T * .01, b.y * 4.5), 3); c = lerp(c, lerp(float3(.050, .050, .095), float3(.85, .42, .28), Dawn), ss(.50, .80, cl) * .5);
    float3 fire = sky_fire(p); float glow = saturate(dot(fire, .33)); c += fire;
    // Smoke that hangs about after all of it.
    c += (Rain_ + Fans) * .05 * fbm(float2(p.x * 2 - T * .05, p.y * 3), 3) * float3(1, .7, .6);
    [loop] for (int i = 0; i < 3; i++) {
        float2 v = beyond(2.9 - .75 * i); float wd = .105 + .030 * i, x = v.x / wd + i * 3.3, n = floor(x), u = (x - n - .5) * wd, h0 = h11(n * 1.7 + i * 9), hi = -.13 + (.10 + .24 * h0 * h0) * (1 - .18 * i) - .035 * i; if (i == 2 && abs(v.x) < .17) hi = -.9; if (h0 > .84) hi += .05 * step(abs(u), .006);
        float d = max(v.y - hi, abs(u) - wd * .47); [branch] if (d > W * 2) continue; float2 w = float2(u * (38 - 8 * i), v.y * (29 - 6 * i)), id = floor(w); w = abs(w - id - .5); float on = step(.70 + .15 * Dawn, h21(id + n * 7.3 + i)) * (1 - Dawn * .9), pane = ss(.46, .16, w.x) * ss(.44, .12, w.y); float3 wall = lerp(float3(.014, .016, .036) * (1 + .5 * i), float3(.20, .115, .11), Dawn) + .05 * fire + Dawn * float3(.5, .25, .12) * ss(.0, wd * .5, u) * .5; wall += (h21(id + 3) < .75 ? float3(1.1, .70, .32) : float3(.42, .68, 1.1)) * on * pane * (.15 + .22 * i) * (.5 + .7 * h21(id + 8)); wall += float3(1.5, .1, .08) * step(.84, h0) * exp(-dot(float2(u, v.y - hi), float2(u, v.y - hi)) * 9000) * step(.5, frac(T * .7 + h0 * 9)) * 2; c = lerp(c, wall, cut(d, W * 1.3)); }
    // The tower with the clock everybody looks at.
    float2 q = p - float2(0, WATER); float x = abs(q.x), tw = max(x - .066 - .010 * step(q.y, .05), q.y - .36); tw = min(tw, max(x - .080, abs(q.y - .365) - .012)); tw = min(tw, max(q.y - .375 - (.070 - x) * 2.3, max(.37 - q.y, x - .070))); tw = min(tw, max(x - .0030, q.y - .60)); float3 st = lerp(float3(.13, .10, .085) * 1.1, float3(.50, .32, .22), Dawn) * (.55 + .5 * ss(.06, -.06, q.x)) * (.75 + .3 * step(.3, frac(q.x * 60)) * step(.2, frac(q.y * 26))); st += float3(1.0, .60, .24) * .42 * (1 - Dawn) * exp(-sq((q.y - .05) / .16)) + .10 * fire; c = lerp(c, st, cut(tw, W));
    float2 k = q - float2(0, .292); float r = length(k); c = lerp(c, float3(.04, .035, .03), cut(r - .060, W)); float3 face = lerp(float3(1.5, 1.28, .88), float3(1.2, 1.0, .8), Dawn) * (1 + .7 * Stroke); float a = atan2(k.x, k.y); face *= 1 - .85 * ss(.0035, .0010, abs(frac(a / TAU * 12 + .5) - .5) / 12 * TAU * r) * step(.041, r) * step(r, .049); float m = -max(Left, -999) / 60 * TAU / 60 * 60 / 60, hh = m / 12; float2 dm = float2(sin(m), cos(m)), ds = float2(sin(-Left / 60 * TAU), cos(-Left / 60 * TAU)); float hd = min(seg(k, 0, dm * .046).x - .0026, seg(k, 0, float2(sin(hh), cos(hh)) * .030).x - .0036); face = lerp(face, .02, cut(hd, W)); face = lerp(face, float3(.9, .05, .03), cut(seg(k, -ds * .010, ds * .047).x - .0013, W)); c = lerp(c, face, cut(r - .053, W)); c += (1 - Dawn) * float3(1.2, .95, .55) * (.18 + .30 * Stroke) * exp(-max(r - .05, 0) * 13);
    return c;
}
float3 river(float2 p) {
    [branch] if (p.y > WATER) return city(p);
    float d = WATER - p.y; float2 q = float2(p.x + (n2(float2(p.x * 7 + T * .3, d * 52 - T * .9)) - .5) * (.010 + .30 * d) + (n2(float2(p.x * 23, d * 150 + T * 2)) - .5) * .012, WATER + d * 1.75); float3 c = city(q) * lerp(float3(.50, .55, .68), float3(.62, .56, .58), Dawn) + lerp(float3(.003, .006, .018), float3(.060, .040, .045), Dawn); c += Dawn * float3(1.4, .75, .35) * .5 * ss(.72, .95, n2(float2(p.x * 21, d * 140 + T * 1.4))) * exp(-sq((p.x - .3) * 2.5)); return c;
}
void boats(inout float3 c, float2 p) {
    [loop] for (int i = 0; i < 2; i++) { float2 o = float2(i ? Boat2 : Boat1, WATER - (i ? .030 : .085) + .004 * sin(T * 1.1 + i)), q = p - o; if (i) q.x = -q.x; q /= i ? .8 : 1.25; [branch] if (abs(q.x) > .21 || q.y > .17 || q.y < -.05) continue; float hull = max(abs(q.x) - .135 - .35 * q.y, max(-q.y - .008, q.y - .022)), cab = max(abs(q.x + .01) - .092, max(.020 - q.y, q.y - .052)), deck = max(abs(q.x + .01) - .105, abs(q.y - .055) - .004); float3 w = lerp(float3(.030, .030, .045), float3(.35, .24, .20), Dawn); c = lerp(c, w, cut(min(hull, min(cab, deck)), W)); c = lerp(c, float3(1.6, 1.0, .42) * (1 - .6 * Dawn), cut(max(cab + .007, abs(frac(q.x * 42) - .5) / 42 - .0085), W)); float l = q.x * 24, id = floor(l); float2 e = float2((frac(l) - .5) / 24, q.y - .062 - .028 * (1 - sq(q.x / .12)) - .0); c += step(abs(q.x + .01), .11) * hue(h11(id + i * 9)) * (1.5 * exp(-dot(e, e) * 26000) + .12 * exp(-length(e) * 60)) * (1 - .7 * Dawn); c += float3(1.3, .8, .35) * .16 * exp(-length(q - float2(0, .03)) * 15) * (1 - Dawn); }
}
// Two glasses before all of it, and the moment they touch.
float3 balcony(float2 p) {
    float u = t - 97; float3 c = city(float2(p.x * .62 + .22, p.y * .62 + .05)); c = lerp(c, dot(c, .33), .1) * .62; float tap = Clink, sh = exp(-max(t - 102.9, 0) * 5) * step(102.9, t) * .012 * sin(t * 90);
    [loop] for (int s = 0; s < 2; s++) {
        float dir = s ? -1 : 1; float2 o = float2(dir * lerp(-.62, -.118, tap) + sh, -.06 + .018 * sin(T * 1.3 + s)), q = p - o; q = turn(q, dir * lerp(.05, -.20, tap)); float x = abs(q.x), y = q.y, wd = .072 * sqrt(saturate((y + .135) / .10)) * (y < -.035 ? 1 : 1) - .020 * ss(.05, .26, y), bowl = max(x - wd, max(-y - .135, y - .26)), stem = min(max(x - .0055, abs(y + .235) - .105), max(x - .060, abs(y + .345) - .006 - .006 * (1 - x / .06))); float in_ = cut(bowl, W);
        // Bubbles that climb in strings, and the light of the sky in the wine.
        float fill = y - .165 - .010 * sin(q.x * 30 + T * 2) * (1 + 20 * abs(sh)); float3 wine = float3(1.05, .72, .24) * (.55 + .5 * ss(-.1, .2, y)) + .5 * sky_fire(p * .62 + float2(.22, .05)); float2 g = float2(q.x * 46, y * 15 - T * (1.2 + h11(floor(q.x * 46)))), id = floor(g); float bub = ss(.34, .12, length((g - id - .5) * float2(1, 3.1))) * step(.42, h21(id)); wine += bub * 1.3; c = lerp(c, lerp(c * .85 + .03, wine, .74), in_ * cut(fill, W)); c = lerp(c, 1.2, ss(W * 1.4, 0, abs(fill)) * in_ * .7); c += in_ * (.55 * exp(-sq((q.x + wd * .62) / .010)) + .30 * exp(-sq((q.x - wd * .72) / .006))) + .55 * ss(W * 1.1, 0, abs(bowl)) * step(-.14, y); c = lerp(c, lerp(c, float3(.75, .80, .95), .45), cut(stem, W)); c += .5 * ss(W * 1.2, 0, abs(x - .003)) * cut(stem, W);
        // The hands that hold them.
        float2 h = q - float2(0, -.245); float hand = min(length(h * float2(1, 1.25)) - .050, min(seg(h, float2(dir * -.02, .0), float2(dir * -.30, -.22)).x - .040, 9)); [loop] for (int f = 0; f < 3; f++) hand = min(hand, seg(h, float2(dir * -.03, .024 - .024 * f), float2(dir * .040, .030 - .024 * f)).x - .0135); float sl = dot(h, normalize(float2(dir * -.30, -.22))) - .10; c = lerp(c, Line, cut(hand - .005, W)); c = lerp(c, lit(sl > 0 ? (s ? float3(.55, .04, .09) : float3(.030, .035, .070)) : float3(.92, .60, .44), normalize(float3(h.x * 9, h.y * 9 + .2, .7))) + .18 * sky_fire(p * .62 + float2(.22, .05)), cut(hand, W));
    }
    float2 e = p - float2(0, .125); float v = t - 102.9; c += step(0, v) * exp(-v * 3) * float3(1.5, 1.3, .9) * (1.5 * exp(-dot(e, e) * 900) + .8 * ss(.012, 0, abs(length(e) - .30 * (1 - exp(-v * 4)))) + .8 * exp(-abs(e.y) * 160) * exp(-abs(e.x) * 14)); return c;
}

float4 paint(float2 p, float k) {
    t = K[0].x; HELD(CamNow, p)
    KeyFrom = float3(.2, .7, .68); Key = float3(.75, .62, .55); Fill = float3(.13, .13, .22); float3 c;
    [branch] if (Glasses > .5) c = balcony(Screen); else {
        c = river(p); boats(c, p);
        // The bridge, and golden rain from it.
        float2 q = p - float2(0, WATER); float ar = .050 + .020 * cos(q.x * 9), br = max(abs(q.y - .030 - .010) - .0065, -9); float pier = max(abs(frac(q.x / .7 + .5) - .5) * .7 - .012, max(q.y - .04, -q.y - .02)); c = lerp(c, lerp(float3(.035, .034, .050), float3(.35, .22, .18), Dawn), cut(min(br, max(pier, .17 - abs(q.x))), W) * step(.085, abs(q.x))); float l = q.x * 13; c += (1 - Dawn) * float3(1.4, .9, .4) * exp(-sq((frac(l) - .5) / 13 / .0045) - sq((q.y - .056) / .0045)) * step(.085, abs(q.x));
        [branch] if (Rain_ > 0 && q.y < .04 && q.y > -.02 - .03) c += Rain_ * float3(1.6, .95, .32) * step(.085, abs(q.x)) * sq(n2(float2(q.x * 90, q.y * 16 + T * 4))) * 1.6 * ss(-.04, .03, q.y);
        // Drones: every light finds its place, and together they are a heart.
        [branch] if (Drones > 0) { float2 g = (p - float2(0, .27 + .01 * sin(T * .7))) / .0190, id = floor(g), e = g - id - .5; float2 v = float2(abs(g.x / 8.5), g.y / 7.5 + .28); v.y -= .1; float hz = v.x + v.y > 1 ? length(v - float2(.25, .75)) - .3535 : min(length(v - float2(0, 1)), length(v - .5 * max(v.x + v.y, 0))) * sign(v.x - v.y); float on = Drones * ss(0, .25, Drones - .5 * h21(id)); c += on * lerp(float3(1.5, .25, .55), float3(.3, .8, 1.6), ss(-.3, .5, sin(T * 1.1 + id.x * .3))) * (abs(hz) < .075 ? 1.4 : step(.93, h21(id + 5)) * step(hz, 0) * .6) * exp(-dot(e, e) * 16); }
        // Numbers, as large as the sky, for the last ten seconds.
        [branch] if (Left < 10 && Left > -.0) { float2 g = (Screen - float2(Second > 9.5 ? .47 : .44, .02)) / (.150 + .045 * Stroke); float a = .25 + .75 * Stroke, d = Second > 9.5 ? min(digit(g + float2(.75, 0), 1), digit(g - float2(.65, 0), 0)) : digit(g, (int)Second); c += a * float3(1.5, 1.05, .45) * (.85 * ss(.20, .08, d) + .28 * exp(-max(d, 0) * 3.2)); }
    }
    int2 w = those(BITS, p.x); [loop] for (int n = w.x; n < w.y; n++) { float2 o = K[n].xy; float r = K[n].z, h = K[n].w; if (h < 1) { float2 e = (p - o) / r; [branch] if (dot(e, e) > 14) continue; float d = max(abs(e.x) - .78 - .16 * e.y, abs(e.y) - 1); float fl = .85 + .15 * sin(T * 7 + o.x * 40); c = lerp(c, float3(1.6, .68, .16) * fl * (.45 + .75 * ss(1, -1.1, e.y)), cut(d * r, W) * h * 2); c += h * 2 * float3(1.3, .55, .14) * .28 * exp(-length(e) * 1.3) * fl; } else paper(c, p, o, r, h, hue(h11(floor(h))) * .9 + .08); }
    c *= 1 - Dark; return float4(c, 1);
}
#include "frame.hlsli"
