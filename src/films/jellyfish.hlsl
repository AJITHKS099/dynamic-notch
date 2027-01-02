// Two and a half minutes in the deep, drawn by nothing but their own light: jellyfish, a swarm of small ones, a whale that
// passes singing, an angler with its lamp, a giant with arms like a curtain, and a diving boat that looks at them.
#define SPP 2
#define SOFT float2(.30, .10)
#include "common.hlsli"

// One of them. `q` in its own size, bell on top; `t` its clock, `h` its colours.
float3 jelly(float2 q, float t, float seed, float3 skin, float3 heart, float blur, inout float shade) {
    [branch] if (abs(q.x) > 1.5 || q.y > 1.0 || q.y < -3.6) return 0;
    // It draws the bell together quickly and opens it slowly.
    float beat = frac(t), press = beat < .32 ? ss(0, .32, beat) : 1 - ss(.32, 1, beat);
    float3 c = 0;
    float wide = lerp(.80, .56, press), high = lerp(.56, .74, press);
    float e = .035 + blur;
    // The bell: a dome, thin in the middle and bright at the rim.
    float y = q.y, x = q.x / wide;
    float dome = (length(float2(x, max(y, 0) / high)) - 1) * wide;
    float skirt = -.15 - .045 * cos(x * 9.4) - .10 * press + .12 * x * x;
    float in_ = ss(e, -e, dome) * ss(skirt - e, skirt + e * .6, y);
    [branch] if (in_ > 0) {
        float rr = length(float2(x, y / high));
        float rim = pow(saturate(rr), 5), nz = sqrt(saturate(1 - min(rr, 1)));
        // Ribs run from the crown to the hem.
        float rib = pow(abs(cos(asin(clamp(x / max(sqrt(saturate(1 - sq(max(y, 0) / high))), .05), -1, 1)) * 6.5)), 7);
        float3 b = skin * (.10 + .85 * rim + .30 * rib * (.3 + rim)) + heart * .05;
        b += skin * 1.1 * exp(-sq((y - skirt - .035) / .050)) * (.5 + .5 * abs(cos(x * 9.4)));
        // Light from above lies on the crown.
        b += .55 * (skin + .25) * exp(-sq((rr - .80) / .13)) * ss(.15, .9, y / high) * ss(.75, -.5, x);
        // Four loops in its middle, like a clover.
        float2 m = float2(q.x / wide * 1.25, (y - .20 * high) / high * 1.35);
        float loops = 0;
        [loop] for (int i = -1; i <= 2; i++) { float2 o = m - float2((i - .5) * .37, .12 - .10 * sq(i - .5)); loops += exp(-sq((length(o * float2(1, .85)) - .155) / .050)); }
        b += heart * loops * (.75 + .6 * press) * nz;
        // Specks that light up one after the other.
        b += heart * 1.3 * ss(.80, .97, n2(q * 15 + seed)) * (.5 + .5 * sin(T * 2.6 + q.x * 7 - y * 9));
        c += b * in_;
        shade = max(shade, in_ * .75);
    }
    // Arms of lace under the bell.
    float d = -(y - skirt) ;
    [branch] if (d > -.06) {
    [loop] for (int a = 0; a < 4; a++) {
        float u = (a - 1.5) * .17, l = 1.35 + .35 * h11(a + seed);
        float s = saturate(d / l);
        float sway = .17 * sin(d * 3.1 - t * 3.0 + a * 1.3 + seed) * s + .08 * sin(d * 7.3 - t * 5 + a) * s;
        float w = (.085 + .050 * sin(d * 19 - t * 4 + a * 2)) * (1 - .65 * s) + blur;
        float g = ss(w, w * .2, abs(q.x - u * (1 + .4 * s) - sway)) * step(-.06, d) * ss(1, .55, s);
        c += (heart * .42 + skin * .25) * g * (.55 + .45 * sin(d * 27 - t * 6 + a * 3));
    }
    // Long threads; sparks of light run down them with every beat.
    [loop] for (int n = 0; n < 9; n++) {
        float u = (n - 4) / 4., l = 2.5 + .9 * h11(n * 1.7 + seed);
        float s = saturate(d / l);
        float sway = .30 * sin(d * 1.9 - t * 2.1 + n * .55 + seed) * s + .11 * sin(d * 4.7 - t * 3.7 + n * 1.9) * s;
        float x0 = u * wide * (.92 - .25 * s) + sway;
        float w = .012 + blur * .8, g = abs(q.x - x0);
        float run = exp(-sq((s - frac(t * .5 + h11(n + seed) * .3)) * 9));
        c += (skin * .55 + heart * run * 2.4) * (exp(-sq(g / w)) * .9 + exp(-g / .07) * .10) * step(-.03, d) * ss(1, .2, s);
    }
    }
    // The glow around it.
    c += skin * .11 * exp(-length(q - float2(0, .15)) * 2.1) * (.75 + .6 * press);
    return c;
}

static float t;
#define Black K[0].y       // the dark around the angler, and the rise at the end
#define Rise K[0].z
#define Jellies K[0].w
#define CamNow K[1]
#define Whale K[2].xy
#define Combs K[2].z
#define Anglers K[3].xy    // where it is, and its lamp
#define Lure K[3].zw
#define Small K[4].xy
#define Flees K[4].z
#define Giant K[5].xy
#define Boat K[5].zw
#define Comb(n) K[6 + (n)]
#define Place(j) K[16 + (j) * 4]  // each jellyfish: where, how large, how bright; how it leans, its clock, its number; its colours
#define Lean(j) K[17 + (j) * 4]
#define Skin(j) K[18 + (j) * 4]
#define Heart(j) K[19 + (j) * 4]

// A small fish, seen from the side; nose at +x.
float fishy(float2 q, float beat) { q.y += .10 * sin(beat - q.x * 3) * (.5 - q.x); float d = length(q * float2(.55, 1.5)) - .30; return min(d, max(abs(q.y) - (-.42 - q.x) * .75, max(q.x + .42, -.80 - q.x))); }

float4 paint(float2 p, float k) {
    t = K[0].x; HELD(CamNow, p)
    float black = Black, rise = Rise;
    // Deep water: a last blue from above, slow shafts, drifting snow.
    float3 c = lerp(float3(.0012, .0035, .016), float3(.004, .026, .060), ss(-.5, .62, p.y)) * (1 - .85 * black);
    float a = (p.x + .2) / (1.3 - p.y);
    c += float3(.010, .060, .095) * n1(a * 9 + T * .07) * n1(a * 19 - T * .10) * ss(-.5, .55, p.y) * .9 * (1 - black) * (1 + 3.5 * rise);
    c += rise * float3(.010, .085, .125) * ss(-.3, .6, p.y);
    c += float3(.030, .006, .045) * fbm(p * 1.9 + float2(T * .02, -T * .015), 3) * .55;
    [loop] for (int l = 0; l < 2; l++) {
        float2 g = float2(p.x + T * .012 * (l + 1), p.y + T * (.010 + .012 * l) + rise * 1.5 * (t - 138)) * (8 + 5 * l) + l * 7.7, i = floor(g), e = g - i - .2 - .6 * h22(i);
        c += exp(-dot(e, e) * 210) * step(.80, h21(i)) * float3(.06, .13, .17) * (.6 + .4 * sin(T * .9 + h21(i) * 30));
    }

    // The whale: a darkness with an edge, larger than the picture. Its song goes out in rings.
    [branch] if (t > 47 && t < 74) {
        float2 o = Whale;
        float2 q = (p - o) / 2.3; q.x = -q.x;
        float s = .5 - q.x; q.y -= .030 * sin(t * .8 - s * 2.4) * s;
        float back = .070 * pow(saturate(s / .30), .5) * (1 - .8 * ss(.34, 1.02, s)) + .006, belly = .100 * pow(saturate((s + .01) / .26), .62) * (1 - .9 * ss(.28, .98, s)) + .005;
        float d = max(max(q.y - back, -q.y - belly), max(-s, s - 1));
        float2 f = float2(s - .97, abs(q.y)); d = min(d, max(abs(f.y - .45 * f.x) - .022 * ss(.17, .0, f.x), max(-f.x, f.x - .17)));
        float2 w = turn(float2(s - .32, q.y + .055), .75 + .2 * sin(t * .5)); d = min(d, max(abs(w.y) - .022 * sqrt(saturate(1 - w.x / .24)), max(-w.x, w.x - .24)));
        float in_ = cut(d, W / 2.3 * 1.5), v = q.y / max(q.y > 0 ? back : belly, .01);
        float3 b = float3(.0015, .006, .017) + float3(.030, .105, .165) * ss(.45, 1, v) * .9 + float3(.05, .15, .22) * exp(-sq(d / .0035)) * step(-.01, q.y + .05);
        b += float3(.03, .09, .13) * ss(.35, .15, abs(frac(q.y * 95) - .5)) * ss(-.25, -.55, v) * ss(.03, .08, s) * ss(.50, .36, s) * .8;
        b += float3(.5, .8, .9) * exp(-dot(float2(s - .215, q.y + .030), float2(s - .215, q.y + .030)) * 60000);
        c = lerp(c, b, in_);
        float2 h = o + float2(-.40 * 2.3, -.05); float r = length(p - h);
        [loop] for (int n = 0; n < 4; n++) { float age = frac(t * .22 + n * .25); c += float3(.06, .26, .36) * exp(-sq((r - .10 - age * 1.5) / .020)) * (1 - age) * during(t, 50, 66, 2) * .8; }
    }

    // A swarm: hundreds of them, no bigger than coins, carried upward in a slow whirl.
    float swarm = during(t, 27, 52, 4);
    [branch] if (swarm > 0) [loop] for (int z0 = 0; z0 < 3; z0++) {
        float size = .235 - .060 * z0;
        float2 g = float2(p.x + .10 * sin(p.y * 3 + t * .25 + z0) + .02 * t * (z0 - 1), p.y - t * (.060 + .020 * z0)) / size + z0 * 9.1, id = floor(g);
        float h = h21(id + z0 * 3); if (h < .46) continue;
        float2 q = (g - id - .5 - (h22(id) - .5) * .42) * 3.5;
        float b = frac(t * (.55 + .3 * h) + h * 7), pr = b < .32 ? ss(0, .32, b) : 1 - ss(.32, 1, b);
        float wide = lerp(.72, .52, pr), r = length(float2(q.x / wide, max(q.y, 0) / .55));
        float bell = ss(1.08, .92, r) * ss(-.24, -.10, q.y) * (.18 + .9 * pow(saturate(r), 4)) + .8 * exp(-sq((length(q * float2(1.1, 1.5) - float2(0, .22)) - .20) / .07));
        float arm = ss(.10, .03, abs(abs(q.x) - .22 - .07 * sin(q.y * 6 + t * 3 + h * 9))) * ss(-1.25, -.3, q.y) * step(q.y, -.12) * .5;
        c += swarm * (bell + arm) * lerp(float3(.28, .55, 1.0), float3(.85, .40, .95), h21(id + 5)) * (.62 - .16 * z0) * step(abs(q.x), 1.3);
    }

    // A comb jelly: glass, with rows of small oars that break the light into all its colours.
    [branch] if (Combs > 0) [loop] for (int n0 = 0; n0 < (int)Combs; n0++) {
        float in2 = Comb(n0).w; float2 o = Comb(n0).xy; [branch] if (abs(p.x - o.x) > .62) continue;
        float2 q = turn(p - o, Comb(n0).z - .10 * sin(t * .7)) / .155; float y = q.y, wd = .60 * sqrt(saturate(1 - y * y)) * (1 - .18 * y);
        [loop] for (int s1 = -1; s1 <= 1; s1 += 2) { float y1 = -.1 - q.y; float x1 = s1 * (.30 + .10 * y1) + .16 * sin(y1 * 2.2 - t * 1.6 + s1) * saturate(y1); c += in2 * float3(.20, .42, .60) * .55 * ss(.055, .0, abs(q.x - x1)) * step(0, y1) * ss(3.6, .6, y1) * (.6 + .4 * sin(y1 * 30)); }
        float ed = length(float2(q.x / max(wd, .02), 0)); float in_ = step(abs(y), 1) * cut((ed - 1) * wd * .155, W);
        c += in2 * in_ * (float3(.05, .13, .20) * (.35 + 1.5 * pow(saturate(ed), 4)) + float3(.16, .10, .22) * exp(-dot(q * float2(3.4, 1.5), q * float2(3.4, 1.5))));
        [loop] for (int r1 = -2; r1 <= 2; r1++) { float x1 = wd * sin(r1 * .56 + .22 * sin(t * .5)); float ln = ss(.075, .018, abs(q.x - x1)) * step(abs(y), .93); float3 hue = saturate(.5 + .62 * cos(TAU * (float3(0, .33, .67) + y * .95 - t * .62 + r1 * .11))); c += in2 * ln * hue * (.35 + 1.15 * sq(.5 + .5 * sin(y * 34 + t * 8))) * 1.15; }
    }
    // The angler. First nothing but its lamp; then what is behind it.
    [branch] if (t > 73 && t < 95) {
        float u = t - 73, come = ss(5, 11, u), leave = ss(17, 21.5, u);
        float2 o = Anglers, q = p - o;
        float2 lure = Lure; float2 e = p - lure; float l = length(e);
        float blink = (.75 + .25 * sin(t * 3.1)) * ss(0, 1.5, u) * (1 - .0 * leave);
        // Head like a boulder, a mouth full of needles.
        float gape = .10 + .16 * during(u, 13.2, 14.6, .25) + .03 * sin(t * 1.1);
        float body = length((q - float2(.17, 0)) / float2(.36, .25)) - 1; body *= .24;
        float ja = atan2(q.y + .02, -(q.x - .16)), jaw = max(abs(ja) - gape - .12, 0);
        float m = max(abs(q.y + .02) - (.16 - q.x) * (gape + .22), q.x - .13);
        float in_ = cut(body, W * 1.3) * (1 - cut(-(-m), W));
        float li = 1 / (1 + 30 * l * l);
        float3 skin = float3(.16, .115, .095) * (.5 + .8 * n2(q * 31)) * li * blink * (.3 + 1.1 * saturate(.6 - q.x * 1.3)) + float3(.02, .05, .06) * exp(-sq(body / .010));
        c = lerp(c, skin * come, in_ * come);
        [loop] for (int n = 0; n < 7; n++) {
            float X = -.17 + .045 * n, e2 = (.16 - X) * (gape + .22);
            float up = max(abs(q.x - X) - .0085 * (1 - (e2 - (q.y + .02)) / .070), max(e2 - .070 - (q.y + .02), (q.y + .02) - e2)), dn = max(abs(q.x - X - .020) - .0085 * (1 - ((q.y + .02) + e2) / .085), max(-(q.y + .02) - e2, (q.y + .02) + e2 - .085));
            c = lerp(c, float3(.75, .80, .72) * li * blink * 1.5, cut(min(up, dn), W) * come * step(length((float2(X, e2) - float2(.17, 0)) / float2(.36, .25)), 1.05));
        }
        float ey = length(q - float2(.075, .135)); c = lerp(c, float3(.55, .62, .45) * li * 1.6, cut(ey - .024, W) * come); c = lerp(c, 0, cut(ey - .012, W) * come);
        float2 s0 = o + float2(.10, .225); float rod = min(seg(p, s0, float2(lerp(s0.x, lure.x, .45), s0.y + .10)).x, seg(p, float2(lerp(s0.x, lure.x, .45), s0.y + .10), lure).x);
        c += float3(.05, .11, .12) * ss(.007, .002, rod) * come;
        c += blink * (float3(.35, 1.2, .95) * (1.6 * ss(.024, .008, l) + .50 * exp(-l * 9)) + 1.1 * ss(.011, .004, l));
        // Someone small and curious.
        float2 w = Small; float fl = Flees;
        float2 g = (p - w) / .105; if (fl > 0) g.x = -g.x;
        c = lerp(c, float3(.10, .20, .26) * (.3 + 6 * li * blink), cut(fishy(g, t * (fl > 0 ? 24 : 9)), W / .105)); c += .5 * exp(-dot(g - float2(.34, .06), g - float2(.34, .06)) * 260);
    }

    // The three that matter, weaving slowly past one another; small ones far away. Gone while it is black.
    [loop] for (int j = 0; j < (int)Jellies; j++) {
        float2 q = p - Place(j).xy; q = float2(Lean(j).x * q.x - Lean(j).y * q.y, Lean(j).y * q.x + Lean(j).x * q.y) / Place(j).z;
        [branch] if (abs(q.x) > 2.3 || q.y > 2.3 || q.y < -3.8) continue;
        float shade = 0;
        float3 g = jelly(q, Lean(j).z, Lean(j).w, Skin(j).xyz, Heart(j).xyz, Skin(j).w, shade);
        c = c * (1 - shade * .55) + g * Place(j).w;
    }
    // The giant: a red dome that hardly fits, and behind it a curtain that takes half a minute to pass.
    [branch] if (t > 93 && t < 122) {
        float2 o = Giant, q = p - o;
        q = turn(q, -1.02); q /= .50; float tj = t * .30; float shade = 0;
        float3 g = jelly(q, tj, 5.5, float3(1.0, .26, .10), float3(1.0, .62, .22), .02, shade);
        c = c * (1 - shade * .8) + g * 1.0;
        float2 w = p - o; float d = w.x - .10 - .18 * sin(w.y * 3 + t * .4);
        [branch] if (w.x > .05 && w.x < 2.5) [loop] for (int n = 0; n < 15; n++) {
            float Y = (n - 7) * .062 - .05, sway = .05 * sin(w.x * 3.3 - t * 1.1 + n * .8) + .020 * sin(w.x * 8 - t * 1.9 + n * 2.1);
            float s2 = abs(w.y - Y - sway * saturate(w.x * 2)), run = exp(-sq((frac(w.x * .42 - t * .20 + h11(n)) - .5) * 9));
            c += step(.05, w.x) * ss(2.5, .6, w.x) * (exp(-sq(s2 / .0042)) * (.30 + 1.6 * run) + .05 * exp(-s2 * 40)) * lerp(float3(1.0, .30, .12), float3(1.0, .70, .30), run) * .8;
        }
    }
    // The diving boat.
    [branch] if (t > 117 && t < 142) {
        float2 o = Boat, q = p - o;
        float hull = length(q / float2(1.25, 1)) - .115, dome = length(q - float2(.055, .012)) - .078;
        float skid = min(seg(q, float2(-.12, -.145), float2(.12, -.145)).x, min(seg(q, float2(-.07, -.10), float2(-.08, -.145)).x, seg(q, float2(.07, -.10), float2(.08, -.145)).x)) - .0085;
        float tail = min(box(q - float2(-.165, .01), float2(.035, .045)) - .008, box(q - float2(0, .125), float2(.045, .020)) - .006);
        float l = saturate(.5 + q.y * 5);
        [loop] for (int n = 0; n < 2; n++) {
            float2 b = turn(p - o - float2(.135, n ? .05 : -.06), (n ? .10 : -.16) + .07 * sin(t * .5 + n));
            c += float3(.85, .95, 1.0) * step(0, b.x) * exp(-sq(b.y / (.012 + .17 * b.x))) * exp(-b.x * 1.5) * .38;
        }
        c = lerp(c, float3(.10, .075, .015) * (.3 + l), cut(min(skid, tail), W));
        c = lerp(c, float3(.75, .48, .035) * (.10 + .75 * l * l), cut(hull, W));
        c = lerp(c, lerp(float3(.03, .09, .12), float3(.55, .42, .20), ss(.06, -.03, length(q - float2(.045, -.010)))) + .5 * ss(.022, .0, length(q - float2(.075, .050))), cut(dome, W));
        c = lerp(c, float3(.02, .02, .025), cut(length(q - float2(.045, -.005)) - .021, W) + cut(box(q - float2(.045, -.045), float2(.022, .018)) - .008, W));
        c += float3(1.5, 1.5, 1.3) * (exp(-dot(q - float2(.135, .05), q - float2(.135, .05)) * 4200) + exp(-dot(q - float2(.135, -.06), q - float2(.135, -.06)) * 4200));
        c += float3(1.6, .1, .06) * exp(-dot(q - float2(0, .150), q - float2(0, .150)) * 9000) * step(.5, frac(t * .8));
        [loop] for (int m = 0; m < 8; m++) { float lf = frac(t * .42 + m * .125); float2 e = q - float2(-.17 + .03 * sin(m * 3 + t), .02 + .55 * lf); c += ss(W * 1.3, 0, abs(length(e) - .006 - .010 * h11(m) * (1 + lf))) * .30 * (1 - lf) * float3(.6, .95, 1); }
    }
    float e0 = ss(0, 1.2, t) * (1 - ss(148.8, 150, t));
    return float4(c * (.25 + .75 * e0), 1);
}
#include "frame.hlsli"
