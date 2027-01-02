// The festival of kites, two and a half minutes: a pink city wakes, the sky fills with paper, two fight until one is cut and
// the children run, a dragon swims over the roofs, and at night lanterns climb the lines.
#define SPP 3
#define SOFT float2(.34, .11)
#include "common.hlsli"
#include "figures.hlsli"
#include "party.hlsli"

static float t;
#define Day K[0].y
#define Dusk K[0].z
#define Night K[0].w
#define CamNow K[1]
#define Dark K[1].w
#define Kite(i) K[2 + (i) * 2]   // where, how large, how it lies in the wind
#define Line_(i) K[3 + (i) * 2]  // from whose hand, which colour, whether it still has a line
#define Body_(i) K[48 + (i)]
#define Many K[64].x
#define People K[64].y
#define Cut_ K[64].z
#define Lamps K[65].x
#define Kid(i) K[66 + (i)]
#define NEAR_ 80

// Roofs, domes and little towers of the old town: how high they stand at x, layer i.
float3 town(float3 c, float2 v, int i, float3 sun, float3 air_) {
    float wd = .30 - .05 * i, x = v.x / wd + i * 3.7, n = floor(x), u = (x - n - .5) * wd, h0 = h11(n * 2.3 + i * 7), base = -.20 - .095 * i, hi = base + .07 + .10 * h0 * (1 - .25 * i), d = v.y - hi; bool dome = h0 > .62;
    float top = d; if (dome) { float r = wd * .30, y = v.y - hi; top = min(d, max(length(float2(u, (y - .012) * (y > 0 ? 1.0 : 1))) - r * (1 - .10 * ss(r * .7, r, y)), -y)); top = min(top, max(abs(u) - .0035, y - r - .035)); } else { float bt = max(abs(frac(u * 26) - .5) / 26 - .012, d - .018); top = min(d, bt); [loop] for (int s = -1; s <= 1; s += 2) { float2 q = float2(u - s * wd * .40, v.y - hi); top = min(top, min(max(abs(q.x) - .017, q.y - .050), max(length(q - float2(0, .054)) - .021, .050 - q.y))); } }
    [branch] if (top > W * 2) return c; float3 wall = lerp(float3(.76, .33, .24), float3(.90, .62, .42), h11(n + i * 3)); float2 g = float2(frac(u * 15) - .5, (v.y - hi + .055) * 15); float win = max(abs(g.x) - .22, max(-g.y - .32, g.y - .10 - .22 * sqrt(saturate(1 - sq(g.x / .22))))); float lit_ = step(.35, h21(float2(floor(u * 15), n + i * 5)));
    wall *= air_ * 1.0 + sun * (.30 + .45 * ss(-wd * .5, wd * .5, u)); wall = lerp(wall, lerp(wall * .30, float3(1.6, .78, .24), Night * lit_), cut(win / 15, W * 1.3)); wall *= 1 - .25 * ss(.006, .0, abs(v.y - hi + .012)) + .12 * step(.5, frac(v.y * 60)); return lerp(c, lerp(wall, air_ * .8, .42 - .20 * i), cut(top, W * 1.3));
}
void kite(inout float3 c, float2 p, float4 k, float4 l, int i) {
    [branch] if (k.z <= 0) return; float ca = cos(k.w), sa = sin(k.w); float2 q = p - k.xy; 
    // The line sags from the hand up to it, and sings in the wind.
    [branch] if (l.w > 0) { float2 a = l.xy, d = k.xy - a; float u = saturate((p.y - a.y) / max(d.y, .01)); float x = a.x + d.x * u + .10 * u * (1 - u) * sign(d.x + .01) + .003 * sin(u * 30 - T * 20); c = lerp(c, lerp(float3(.95, .93, .9), float3(.75, .6, .4), Dusk) * (1 - .5 * Night), ss(W * .85, 0, abs(p.x - x) / sqrt(1 + sq(d.x / max(d.y, .01)))) * step(a.y, p.y) * step(p.y, k.y) * .55);
        // Lanterns on it after dark.
        [branch] if (Lamps > 0) { float s = u * 5 - .6 - .25 * (i % 3u), id = floor(s); if (id >= 0 && id < 4) { float v = (id + .5 + .6 + .25 * (i % 3u)) / 5; float2 o = float2(a.x + d.x * v + .10 * v * (1 - v) * sign(d.x + .01), a.y + d.y * v), e = (p - o) / (.016 + k.z * .10); float on = Lamps * ss(id * .2, id * .2 + .3, Lamps), r = max(abs(e.x) - .75 - .2 * sq(e.y) * -1, abs(e.y) - 1); c = lerp(c, float3(1.7, .72, .18) * (.7 + .4 * ss(1, -1, e.y)), cut(r * .016, W) * on); c += on * float3(1.3, .55, .13) * .24 * exp(-length(e) * .9); } } }
    q = float2(ca * q.x + sa * q.y, ca * q.y - sa * q.x) / k.z; [branch] if (dot(q, q) > 9) return; float px = W / k.z;
    float3 A = hue(l.z) * .85 + .12, B = lerp(float3(1.0, .82, .25), .95, step(.5, frac(l.z * 7)));
    // A diamond with a bow, in tissue that lets the light through, and a tail.
    float d = abs(q.x) * .92 + abs(q.y) * .92 - .92; d /= 1.3; float pat = i % 3u == 0 ? step(0, q.x * q.y) : i % 3u == 1 ? step(.45, abs(q.x) + abs(q.y)) : step(length(q - float2(0, .12)), .34); float3 col = lerp(A, B, pat) * (.62 + .30 * Day) * (1 - .62 * Night) * (.85 + .25 * q.y); col = lerp(col, .10, ss(px * 1.3, 0, min(abs(q.x), abs(length(q - float2(0, -1.25)) - 1.45))) * .7); float tu = max(abs(q.x) - .16 - .32 * (-q.y - .92), max(q.y + .90, -q.y - 1.34));
    c = lerp(c, Line, cut(min(d, tu) - .055, px)); c = lerp(c, B * (.6 + .3 * Day) * (1 - .6 * Night), cut(tu, px)); c = lerp(c, col, cut(d, px)); float tail = abs(q.x - .22 * sin(q.y * 4.2 + T * 7 + i) * ss(-1.2, -2.6, q.y)) - .045 * ss(-2.9, -1.3, q.y); c = lerp(c, A * (1 - .6 * Night), cut(max(tail, max(q.y + 1.3, -q.y - 2.9)), px) * .9);
}

float4 paint(float2 p, float k0) {
    t = K[0].x; HELD(CamNow, p)
    float2 b = beyond(4.5); float3 morn = lerp(lerp(float3(1.0, .60, .36), float3(.52, .42, .50), ss(-.2, .12, b.y)), float3(.10, .20, .46), ss(.05, .55, b.y)), noon = lerp(float3(.30, .46, .60), float3(.030, .165, .48), ss(-.15, .5, b.y)), eve = lerp(lerp(float3(1.1, .40, .10), float3(.55, .15, .20), ss(-.2, .14, b.y)), float3(.095, .065, .22), ss(.08, .55, b.y)), dark = lerp(float3(.040, .045, .11), float3(.007, .011, .042), ss(-.2, .5, b.y));
    float3 c = lerp(lerp(lerp(morn, noon, Day), eve, Dusk), dark, Night), sun = lerp(lerp(lerp(float3(1.0, .62, .40), float3(1.0, .93, .78), Day), float3(1.1, .50, .20), Dusk), float3(.10, .11, .20), Night), air_ = lerp(lerp(lerp(float3(.33, .27, .30), float3(.19, .24, .31), Day), float3(.30, .17, .19), Dusk), float3(.040, .045, .09), Night);
    c += Night * stars(b * 12, .22, .07) * 1.1; float2 s = b - float2(.34, lerp(lerp(-.02, .33, Day), -.06, max(Dusk, Night))); c += (1 - Night) * float3(1.3, .78, .38) * (.22 * exp(-length(s) * 3.4) + 1.9 * cut(length(s) - .062, W * 2));
    float2 g = float2(b.x * 1.2 + T * .012, b.y * 4.2 + 2); float n = fbm(g, 4), up = fbm(g + float2(.13, .30), 3); c = lerp(c, lerp(air_ * .9, sun * .85 + air_ * .2, saturate(.45 + (n - up) * 3.2)), ss(.50, .76, n) * .75 * (1 - .6 * Night));
    // Far off hundreds of others, no more than dots.
    { float2 v = beyond(3.4); v += float2(.02 * sin(T * .6), 0); float2 h = v * float2(7, 9), id = floor(h), e = h - id - .5 - .5 * (h22(id) - .5) - .07 * float2(sin(T * .8 + id.x * 3), cos(T * 1.1 + id.y * 5)); float on = step(.45, h21(id + 3)) * ss(-.10, .05, v.y) * ss(0, .6, Day) * (1 - .7 * Night); float d = (abs(e.x) + abs(e.y) - .085); c = lerp(c, lerp(hue(h21(id + 9)) * .7 + .1, air_, .35), cut(d / 8, W * 1.2) * on); }
    [loop] for (int r = 0; r < 4; r++) c += rocket(p, K[76 + r], hue(h11(K[76 + r].w * 1.7 + 4)) * 1.1 + .1);
    [loop] for (int i = 0; i < 2; i++) c = town(c, beyond(2.3 - .75 * i), i, sun, air_);
    KeyFrom = float3(.45, .62, .64); Key = sun * .85; Fill = air_ * .9; Rim = sun * .4; Line = float3(.030, .018, .024);
    // The dragon: round scales one behind the other, a tail of silk, and its head.
    [branch] if (Body_(0).z > 0) { [loop] for (int j = 15; j >= 0; j--) { float2 o = Body_(j).xy, nx = Body_(max(j - 1, 0)).xy; float R = j ? .070 - .0026 * j : .088; float2 e = (p - o) / R; [branch] if (dot(e, e) > 9) continue; float2 dir = normalize(j ? nx - o : o - Body_(1).xy); float2 q = float2(dot(e, dir), dot(e, float2(-dir.y, dir.x))); float rr = length(e); float3 col = j % 2u ? float3(.92, .10, .06) : float3(1.0, .66, .10); float fr = length(float2(q.x, abs(q.y) - 1.25) / float2(.42, .62)) - 1; c = lerp(c, lit(float3(.10, .62, .42), float3(0, .4, .9)), cut(fr * .42 * R, W) * step(1, j)); c = lerp(c, Line, cut((rr - 1.10) * R, W)); float3 sc = lit(col, bulge(e * .9)); sc = lerp(sc, lit(float3(1.0, .86, .35), float3(0, .3, .95)), ss(.10, .05, abs(rr - .62))); c = lerp(c, sc, cut((rr - 1) * R, W));
        if (!j) { float mo = seg(q, float2(.6, .12), float2(1.55, .22)).x - .34, m2 = seg(q, float2(.5, -.42), float2(1.30, -.62 - .12 * sin(T * 3))).x - .22; c = lerp(c, Line, cut((min(mo, m2) - .09) * R, W)); c = lerp(c, lit(float3(.92, .10, .06), normalize(float3(q.x * .2, q.y, .8))), cut(min(mo, m2) * R, W)); c = lerp(c, .95, cut((length(q - float2(.42, .52)) - .27) * R, W)); c = lerp(c, .01, cut((length(q - float2(.50, .54)) - .13) * R, W)); [loop] for (int f = 0; f < 3; f++) { float2 a = float2(-.25 - .35 * f, .75 - .1 * f); c = lerp(c, lit(f % 2u ? float3(.10, .62, .42) : float3(1.0, .66, .10), float3(0, .4, .9)), cut((seg(q, a, a + float2(-.75, .75 - .25 * f + .12 * sin(T * 6 + f))).x - .15) * R, W)); } c = lerp(c, lit(float3(1.0, .86, .35), float3(0, .4, .9)), ss(.09, .03, abs(q.y - .05 - .22 * sin(q.x * 3 - T * 7) - .35)) * step(1.5, q.x) * step(q.x, 2.7)); } } }
    int2 w_ = those(NEAR_, p.x); [loop] for (int m_ = w_.x; m_ < w_.y; m_++) { int m = (int)K[m_].x; kite(c, p, Kite(m), Line_(m), m); }
    // Where the glass of one line cuts the other.
    [branch] if (t > Cut_ && t < Cut_ + 2) { float u = t - Cut_; float2 e = p - lerp(Kite(0).xy, Line_(0).xy, .25); c += exp(-u * 6) * float3(1.6, 1.3, .8) * (1.5 * exp(-dot(e, e) * 1500) + ss(.5, .2, abs(frac(atan2(e.y, e.x) * 1.9) - .5)) * ss(.16, .02, length(e))); }
    // The near roof and the children on it.
    float roof = p.y + .345 - .030 * step(.5, frac(p.x * 1.15 + .2)); float3 wl = float3(.80, .40, .28) * (.8 + .25 * n2(p * float2(40, 90))) * (air_ + sun * .55); wl *= 1 - .4 * cut(length(float2(frac(p.x * 7) - .5, (p.y + .415) * 7)) / 7 - .035, W); c = lerp(c, wl, cut(roof, W));
    [loop] for (int h = 0; h < (int)People; h++) {
        float2 o = float2(Kid(h).x, -.345 + .030 * step(.5, frac(Kid(h).x * 1.15 + .2))), q = (p - o) / .125; [branch] if (abs(q.x) > 1 || q.y > 1.9 || q.y < -.1) continue; float a = Kid(h).z, run = Kid(h).y; float face_ = run > .1 ? 1 : (h % 2u ? -1 : 1); q.x *= face_; q.y -= .05 * abs(sin(a)) * run; float3 shirt = hue(h11(h + 3.3)) * .75 + .12, skin = float3(.66, .38, .24); float px = W / .125, sw = sin(a) * .22 * run;
        float legs = min(seg(q, float2(-.05, .42), float2(-.09 - sw, .05)).x, seg(q, float2(.05, .42), float2(.09 + sw, .05)).x) - .075, body = seg(q, float2(0, .48), float2(.02, .80)).x - .175, hd = length(q - float2(.04, 1.17)) - .185, pull = .10 * sin(T * 4.5 + h * 2) * (1 - run); float2 ha = lerp(float2(.36 + pull, 1.02), float2(.30, 1.38), run), hb = lerp(float2(.24 - pull, .80), float2(.34, 1.25), run); float arms = min(seg(q, float2(.02, .86), ha).x, seg(q, float2(.02, .84), hb).x) - .060;
        c = lerp(c, Line, cut(min(min(legs, body), min(hd, arms)) - .045, px)); c = lerp(c, lit(float3(.10, .14, .30), float3(0, .1, .95)), cut(legs, px)); c = lerp(c, lit(shirt, bulge(float2(q.x, 0) * 3)), cut(body, px)); c = lerp(c, lit(skin, bulge((q - float2(.04, 1.17)) * 4)), cut(hd, px)); c = lerp(c, .025, cut(max(length(q - float2(.01, 1.21)) - .200, .18 - (q.y - 1.0) + .75 * max(q.x - .02, 0)), px)); c = lerp(c, lit(shirt * .9, float3(0, .4, .9)), cut(arms, px));
    }
    c *= 1 - Dark; return float4(c, 1);
}
#include "frame.hlsli"
