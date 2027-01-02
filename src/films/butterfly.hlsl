// The whole life of a blue butterfly in two and a half minutes: an egg on a leaf, a caterpillar that eats its way, a
// chrysalis through night and day, wings that unfold, flowers and friends, a shower of rain, a dance, and a new egg.
#define SPP 3
#define SOFT float2(.34, .12)
#define BACK
#include "common.hlsli"
#include "visitors.hlsli"

static float t;
#define Shown K[0].y
#define Wind K[0].z
#define CamNow K[1]
// The nursery.
#define Night K[2].x
#define Dusk K[2].y
#define Fast K[2].z       // hours in seconds
#define Dew K[2].w
#define Light K[3].xyz
#define Spark K[3].w      // a firefly: how bright, and where
#define SparkAt K[4].xy
#define MoonAt K[4].zw
#define A0 K[5].xy        // where the two leaves start, and how they are turned
#define A1 K[5].zw
#define Turns K[6]
#define Eaten K[7].x
#define Ant K[8]
#define AntStep K[7].y
#define Egg K[9]
#define Pupa K[10]        // where it hangs, and how it sways
#define PupaIs K[11]      // whether it is there, how clear, how far split, how wide
#define Crawl K[12]       // the ends of the caterpillar
#define CrawlIs K[13]
#define Lady K[14]
#define Bee K[15]
#define Snail K[16].xy
#define SnailOn K[16].z
#define Blue K[17]        // the blue one: where, how large, how it is turned
#define BlueIs K[18]      // pitch, roll, wings, whether it is there
// The meadow.
#define Wet K[2].x
#define After K[2].y
#define Eve K[2].z
#define Late K[2].w
#define SunAt K[3].xy
#define Daisy K[4].xy
#define Seat K[4].zw
#define Puff K[5].xy      // the dandelion
#define Under K[5].z      // it hides from the rain
#define Laid K[5].w
#define EggAt K[6].xy
#define Second K[9]       // two others, and the partner in the dance: where, how turned, their wings
#define Third K[10]
#define Mate K[11]
#define MateIs K[12]      // whether it is there, whether it is in front; roll of the third
#define Bead(n) K[200 + (n)]
#define Seed(m) K[206 + (m)]
#define DISCS 20
#define DUST 126
// Lights out of focus: once for a pixel. `hue` comes with the number of each.
static float3 Discs = 0;

// Wing in its own plane: x along the body toward the head, y outward. Returns distance; part 0 fore, 1 hind.
float wing(float2 q, out int part) {
    // Fore wing: a leading edge that sweeps forward, a slightly hollow outer edge.
    float2 f = turn(q - float2(.02, 0), -.52);
    float fo = length((f - float2(.020, .245)) / float2(.150, .262)) - 1;
    fo = max(fo * .17, -(q.y));
    fo = max(fo, f.x - .125 + .25 * max(f.y - .30, 0));
    fo = smax(fo, f.y - .445 + .55 * sq(f.x), .03);
    // Hind wing: round, its edge in scallops.
    float2 h = turn(q - float2(-.035, 0), .60);
    float a = atan2(h.x, h.y);
    float hi = length((h - float2(-.045, .155)) / float2(.150, .185)) - 1 - .030 * sin(a * 17);
    hi = max(hi * .16, -(q.y));
    part = fo < hi ? 0 : 1;
    return min(fo, hi);
}

// kind 0 morpho, 1 monarch, 2 lemon. `flap` is the angle of the wings, 0 flat and PI/2 closed above.
float4 fly(float2 p, float2 at, float z, float yaw, float pitch, float roll, float flap, int kind, float soft) {
    float2 q = (p - at) / z;
    [branch] if (dot(q, q) > .36) return 0;
    // The body's own directions: ahead, up, to its side.
    float3 B = float3(cos(yaw) * cos(pitch), sin(pitch), sin(yaw) * cos(pitch));
    float3 U = normalize(float3(0, 1, .55) - B * dot(B, float3(0, 1, .55))), S = cross(B, U);
    float3 u2 = U * cos(roll) + S * sin(roll); S = S * cos(roll) - U * sin(roll); U = u2;
    float px = (W * 1.1 + soft) / z, best = -9;
    float4 o = 0;
    [loop] for (int i = -1; i <= 1; i += 2) {
        float3 w = S * i * cos(flap) + U * sin(flap);
        float det = B.x * w.y - B.y * w.x;
        if (abs(det) < .012) continue;
        float2 g = float2(q.x * w.y - q.y * w.x, B.x * q.y - B.y * q.x) / det;
        if (g.y < 0 || g.y > .56) continue;
        int part;
        float d = wing(g, part), in_ = cut(d, px / max(sqrt(abs(det)), .25));
        if (in_ <= 0) continue;
        float depth = g.x * B.z + g.y * w.z;
        float3 n = normalize(cross(B, w)) * i;
        bool upper = n.z * 1 > 0;
        n *= n.z < 0 ? -1 : 1;
        float edge_ = ss(-.060, -.030, d), a = atan2(g.x + (part ? .06 : -.03), g.y + .02), r = length(g);
        float vein = ss(.050, .018, abs(frac(a * (part ? 2.9 : 3.6) + .2) - .5) * r * 1.0) * ss(.03, .10, r);
        float spot = ss(.014, .006, length(float2(frac(a * 7) - .5, (d + .020) * 9) * float2(r * .14, .11)));
        float3 c, L = normalize(float3(-.45, .65, .62));
        float l = .24 + .95 * saturate(dot(n, L));
        if (kind == 0) {
            if (upper) {
                // Blue that is no dye but light: it turns to turquoise and violet with the angle.
                float look = saturate(n.z), glint = pow(saturate(dot(reflect(float3(0, 0, -1), n), L)), 5);
                c = lerp(float3(.13, .10, .95), float3(.015, .36, 1.0), ss(.25, .80, look + .25 * sin(r * 11))) + float3(.10, .75, .95) * glint * 1.1 + float3(.02, .16, .30) * ss(.34, .05, r);
                c *= (.82 + .30 * sin(a * 90 + r * 12) * .25) * (.55 + .75 * l);
                c *= 1 - .45 * vein;
                c = lerp(c, .006, edge_);
                c = lerp(c, .85 * l, spot * ss(-.045, -.03, d) * ss(-.004, -.012, d));
            } else {
                c = float3(.30, .165, .085) * (.7 + .5 * n2(g * 22)) * l;
                float2 e = g - (part ? float2(-.13, .17) : float2(.13, .27)), e2 = g - float2(-.07, .25);
                float ring = min(length(e), length(e2));
                c = lerp(c, float3(1.0, .70, .22) * l, ss(.040, .034, ring));
                c = lerp(c, .008, ss(.031, .026, ring));
                c = lerp(c, .9, ss(.011, .006, ring));
            }
        } else if (kind == 1) {
            c = lerp(float3(1.0, .30, .018), float3(1.0, .52, .05), ss(.05, .35, r)) * l * 1.15;
            c += float3(1.0, .45, .10) * .25 * pow(1 - abs(n.z), 2);
            c *= 1 - .96 * vein;
            c = lerp(c, .006, edge_);
            c = lerp(c, .9 * l, spot * ss(-.045, -.03, d) * ss(-.004, -.012, d));
        } else {
            c = lerp(float3(1.0, .80, .12), float3(1.0, .95, .50), ss(.1, .4, r)) * l * 1.1 * (1 - .18 * vein);
            c = lerp(c, float3(.10, .07, .02), edge_ * (part ? .1 : .8));
        }
        // Evening light falls through the thin wing.
        c += float3(1.0, .42, .12) * .10 * (1 - edge_) * saturate(-n.x * .5 + .5);
        if (depth > best || o.a < .5) { o = depth > best ? lay(o, c, in_) : lay(float4(c, in_), o.rgb, o.a); best = max(best, depth); }
    }
    // Body, head, feelers.
    float2 b0 = -B.xy * .145, b1 = B.xy * .105;
    float2 s = seg(q, b0, b1);
    float bd = s.x - lerp(.011, .019, s.y);
    o = lay(o, float3(.022, .018, .020) + float3(.25, .16, .10) * saturate(dot(normalize(q - lerp(b0, b1, s.y) + 1e-4), float2(-.5, .8))) * .6, cut(bd, px));
    o = lay(o, .02, cut(length(q - B.xy * .125) - .0165, px));
    float2 f = B.xy * .135;
    [loop] for (int j = -1; j <= 1; j += 2) {
        float2 e = f + (B.xy * .11 + U.xy * .075 + S.xy * .045 * j);
        o = lay(o, .03, cut(min(seg(q, f, e).x - .0022, length(q - e) - .0065), px) * .9);
    }
    return o;
}

// A flower on its stalk. kind 0 coneflower, 1 daisy, 2 bluebell-like spike.
void flower(inout float3 c, float2 p, float2 foot, float2 head, float z, int kind, float soft) {
    [branch] if (abs(p.x - (foot.x + head.x) * .5) > .30 * z) return;
    float w = W * 1.1 + soft;
    float2 m = (foot + head) * .5 + float2(.02, 0);
    float st = min(seg(p, foot, m).x, seg(p, m, head).x) - .0055 * z;
    c = lerp(c, float3(.050, .135, .040) * (.6 + .5 * ss(-.45, .1, p.y)), cut(st, w));
    float2 lf = p - lerp(foot, head, .42), l2 = turn(lf, -.75);
    c = lerp(c, float3(.060, .170, .050), cut(max(abs(l2.y) - .020 * z * (1 - sq(l2.x / (.085 * z) - 1)), abs(l2.x - .085 * z) - .085 * z), w));
    float2 q = (p - head) / z;
    [branch] if (dot(q, q) > .05) return;
    if (kind == 2) {
        [loop] for (int i = 0; i < 9; i++) {
            float2 o = float2((i & 1 ? 1 : -1) * (.016 + .004 * (8 - i)), -.10 + .024 * i);
            float d = length((q - o) * float2(1, 1.15)) - (.026 - .0016 * i);
            c = lerp(c, lerp(float3(.20, .085, .62), float3(.52, .30, .98), saturate(.5 + (q.y - o.y) * 25)) * .85, cut(d * z, w));
        }
        return;
    }
    float3 A = kind == 0 ? float3(.80, .16, .42) : float3(.90, .88, .84), B = kind == 0 ? float3(1.0, .46, .62) : float3(1, 1, 1);
    // Petals all around, seen from a low angle, the nearer ones hanging over.
    [loop] for (int n = 0; n < 13; n++) {
        float a = (n + .5) / 13 * TAU, s = sin(a);
        float2 d = float2(cos(a), s * .36 - (kind == 0 ? .34 : .10)) * .135;
        float2 e = q - d * .52, x = normalize(d);
        float u = dot(e, x) / (length(d) * .56), v = dot(e, float2(-x.y, x.x));
        float pd = max(abs(v) - .0240 * sqrt(saturate(1 - u * u)), abs(u) * .07 - .07);
        c = lerp(c, lerp(A, B, saturate(.5 + u * .5)) * (.48 + .42 * saturate(.6 - s * .5)) , cut(pd * z, w));
    }
    float2 e = q - float2(0, .012);
    float d = length(e / float2(1, kind == 0 ? .80 : .50)) - .046;
    float3 core = kind == 0 ? lerp(float3(.30, .075, .020), float3(1.0, .42, .06), saturate(.45 + e.y * 11)) : lerp(float3(.65, .32, .02), float3(1.0, .78, .12), saturate(.5 + e.y * 20));
    c = lerp(c, core * (.7 + .5 * step(.5, frac((e.x + e.y) * 60)) * step(.5, frac((e.x - e.y) * 60))), cut(d * z, w));
}

// The curved stem on which it all begins, and the big leaf: x along the leaf, returns its edge.
float2 stemAt(float y) { return float2(.10 + .16 * (y + .1) * (y + .1) - .045 * sin(y * 3), y); }
float leafEdge(float2 q, float eaten) {
    float u = q.x / .74, w = .150 * pow(saturate(sin(saturate(u) * PI * .96 + .04)), .72) * (1 - .25 * u);
    float d = max(abs(q.y + .035 * u * u) - w, max(-q.x, q.x - .72));
    [branch] if (eaten <= 0 || d > .05) return d;
    // Bites: round, one beside the other, from the tip inward.
    [loop] for (int i = 0; i < 9; i++) { float on = ss(i / 9., i / 9. + .06, eaten); float2 b = float2(.66 - .058 * i, .135 * (1 - .05 * i) * ((i % 2u) ? 1 : .8)); d = max(d, (.072 + .012 * sin(i * 3)) * on - length(q - b)); }
    return d;
}
// The caterpillar: beads along a line that hunches as it walks. a and b are its ends.
void crawler(inout float3 c, float2 p, float2 a, float2 b, float size, float pace, float lift, float show) {
    float2 ax = b - a, nn = normalize(float2(-ax.y, ax.x));
    [loop] for (int i = 0; i < 11; i++) {
        float u = i / 10., hump = max(0, sin(pace - u * 5)) * .42; float2 o = lerp(a, b, u) + nn * size * (1 + hump) + nn * lift * sq(saturate((u - .55) / .45)) * size * 3.4;
        float r = size * (i == 10 ? 1.06 : .92 + .10 * sin(u * PI)); float2 e = (p - o) / r; float l = length(e); if (l > 1.6) continue;
        float3 n = float3(e, sqrt(saturate(1 - l * l))); float li = .30 + .85 * saturate(dot(n, normalize(float3(-.4, .75, .5))));
        float3 col = i == 10 ? float3(.72, .20, .050) : (i % 2u ? float3(.46, .68, .075) : float3(.62, .80, .14)); col = lerp(col, float3(.95, .62, .06), ss(.30, .15, length(e - float2(.0, .38))) * (i < 10)); col = lerp(col, .02, ss(.16, .08, length(e - float2(.35, .15))) * (i == 10));
        c = lerp(c, col * li, cut((l - 1) * r, W) * show);
        if (i < 10) { float2 h = o + nn * r * 1.5; c = lerp(c, float3(.10, .05, .02), ss(W * .8, 0, seg(p, o + nn * r * .8, h).x) * .5 * show); float2 f = o - nn * r * 1.1; c = lerp(c, float3(.18, .12, .03), cut(seg(p, o - nn * r * .7, f).x - r * .16, W) * show); }
    }
}

// Where the camera stands in the first half: second, x, y, nearness as a power of two.
// Close to the stem: egg, caterpillar, chrysalis, and the first minutes with wings.
float3 nursery(float2 p) {
    HELD(CamNow, p)
    // A day, a night, a day: what the light does while it waits.
    float night = Night, dusk2 = Dusk;
    float2 B = beyond(5), S = Screen;
    float3 c = lerp(float3(.060, .100, .046), float3(.014, .030, .026), ss(-.4, .5, S.y));
    float2 s0 = B - float2(-.75, .42); c += float3(.95, .72, .26) * .14 * exp(-dot(s0, s0) * 2.1);
    c = lerp(c, lerp(float3(.34, .12, .050), float3(.060, .035, .080), ss(-.35, .4, S.y)), dusk2 * .8); c = lerp(c, float3(.008, .013, .032), night); c += night * stars(turn(S - float2(.1, -.6), (t - 50) * .035) * 11 + 2, .24, .07) * ss(-.25, .2, S.y);
    // Hours in seconds: clouds race, the moon crosses the whole sky.
    float fast = Fast; [branch] if (fast > 0) c = lerp(c, lerp(lerp(float3(.20, .20, .17), float3(.62, .25, .12), dusk2), float3(.030, .038, .065), night), fast * ss(.50, .78, fbm(float2(S.x * 1.5 - t * .55, S.y * 3.2 + 4), 4)) * ss(-.35, .1, S.y) * .75);
    float2 mo = S - MoonAt; c += night * (cut(length(mo) - .060, W * Near) * float3(1, .95, .82) + .11 * exp(-length(mo) * 6));
    c += Discs;
    float2 fo = SparkAt; float fg = Spark; float3 lt = Light + float3(.95, 1.0, .25) * fg * .55 * exp(-dot(p - fo, p - fo) * 60);
    // Sun and shade of the leaves above move over everything.
    lt *= 1 - .30 * (1 - night) * ss(.45, .65, n2(p * 5 + float2(T * .22, T * .13)));
    float wind = Wind;
    float2 P = p; P.x -= .006 * wind * (p.y + .6);
    // Others of its kind, farther off.
    [branch] if (abs(p.x - .1) > .95) {
        float2 F = P - float2(p.x > 0 ? 1.85 : -1.72, .10 * sign(p.x)); F.x *= p.x > 0 ? -1 : 1; F /= 1.15;
        float2 s1 = stemAt(F.y), g1 = turn(F - stemAt(-.24), .20), g2 = turn(F - stemAt(.10), .50); g1.x = -g1.x;
        float far = min(abs(F.x - s1.x) - .016, min(leafEdge(g1, 0), leafEdge(g2 * 1.1, 0))) * 1.15;
        c = lerp(c, lerp(float3(.030, .085, .022), float3(.085, .19, .045), saturate(.5 + F.y)) * lt, ss(.022, -.022, far) * .9);
    }
    // Stem, with fine hairs.
    float2 st = stemAt(P.y); float sd = abs(P.x - st.x) - .0165; float v = (P.x - st.x) / .0165;
    float3 sg = lerp(float3(.055, .125, .030), float3(.22, .36, .095), saturate(.55 - v * .5)) * (.88 + .24 * n2(float2(v * 2, P.y * 60))) * lt; c *= 1 - .3 * ss(.03, 0, sd - .010);
    c = lerp(c, sg * 1.3, ss(.0022, .0008, abs(frac(P.y * 46) - .5) / 46) * ss(.007, .002, sd) * step(0, sd) * .6); c = lerp(c, sg, cut(sd, W));
    // The big leaf to the left, a second one above to the right.
    float2 a1 = A1, q1 = P - a1; q1 = float2(Turns.z * q1.x - Turns.w * q1.y, Turns.w * q1.x + Turns.z * q1.y);
    float eat = Eaten; float2 a0 = A0, q = P - a0; q = float2(Turns.x * q.x - Turns.y * q.y, Turns.y * q.x + Turns.x * q.y); q.x = -q.x; float ld = leafEdge(q, eat);
    float3 lg = 0; [branch] if (ld < .012 || q1.x > -.02) {
    float vein = min(abs(q.y + .035 * sq(q.x / .74)) - .0035, 9.); float sv = abs(frac((q.x - abs(q.y) * .9) * 11) - .5) / 11 - .0016, tv = abs(frac((q.x + abs(q.y) * 1.3) * 42 + n2(q * 40)) - .5) / 42 - .0006;
    lg = lerp(float3(.060, .20, .040), float3(.17, .40, .085), saturate(.5 + q.y * 3)) * (.80 + .22 * n2(q * 26) + .16 * n2(q * 150)); lg = lerp(lg, float3(.26, .46, .14), .35 * ss(.002, .0, tv) * saturate(Near - 1.5)); lg = lerp(lg, float3(.34, .52, .18), .6 * ss(.006, .0, min(vein, sv + .002)));
    c *= 1 - .35 * ss(.05, -.01, leafEdge(q + float2(-.010, .035), eat)); c = lerp(c, lg * lt, cut(ld, W)); c = lerp(c, lg * lt * 1.6, ss(.010, .002, abs(ld)) * .35);
    float l1 = leafEdge(q1 * 1.15, 0) / 1.15; float v1 = min(abs(q1.y * 1.15 + .035 * sq(q1.x * 1.15 / .74)) - .0035, abs(frac((q1.x - abs(q1.y) * .9) * 12) - .5) / 12); c = lerp(c, lerp(lg, float3(.30, .48, .16), .5 * ss(.006, 0, v1)) * .9 * lt, cut(l1, W));
    }
    // Dew of the morning, twice.
    float dew = Dew; [branch] if (dew > 0) { drop(c, p, a0 + float2(-.325, .060), .0190 * dew, lt); drop(c, p, a0 + float2(-.462, .075), .0125 * dew, lt); drop(c, p, a0 + float2(-.355, .100), .0075 * dew, lt); drop(c, p, a0 + float2(-.520, .035), .0160 * dew, lt); drop(c, p, a0 + float2(-.240, .030), .0110 * dew, lt); drop(c, p, a1 + float2(.10, -.02), .0130 * dew, lt); }
    // An ant finds the egg, feels it, and goes around it.
    [branch] if (Ant.w > 0) ant(c, p, Ant.xy, .0165, Ant.z, AntStep, lt);
    // The egg: a pale ribbed pearl. Something turns in it; then it is open.
    float2 eggAt = Egg.xy; float2 e = (p - eggAt) / float2(.0265, .031); float er = length(e), open_ = Egg.z;
    [branch] if (t < 11 && er < 3) { float3 n = float3(e, sqrt(saturate(1 - er * er))); float li = .35 + .8 * saturate(dot(n, normalize(float3(-.45, .7, .5)))); float3 ec = lerp(float3(.80, .86, .68), float3(.62, .58, .42), ss(3, 7, t) * (1 - open_)) * li * (.84 + .16 * cos(e.x * 15 / max(sqrt(1 - e.y * e.y), .3)));
      float2 in_ = turn(e, .5 * sin(t * 1.1) + .2 * sin(t * 7) * ss(5, 7, t)); float curl = abs(length(in_ - float2(.05, -.05)) - .46) - .16; curl = max(curl, -(in_.x + .25 + in_.y * .4)); ec = lerp(ec, float3(.16, .11, .050) * li, ss(1, 6, t) * (1 - open_) * ss(.16, -.10, curl) * .75);
      float hole = length(e - float2(.35, .55)) - .85 * open_ - .9 * ss(8.6, 10.6, t); c *= 1 - .35 * ss(1.5, .9, length(e - float2(.25, -.3))) * (1 - ss(9.5, 11, t)); c = lerp(c, ec * lt + .30 * ss(.35, .0, length(e - float2(-.35, .4))), cut(max(er - 1, -hole * step(.01, open_)) * .028, W) * (1 - ss(10, 11, t))); }
    // The chrysalis: green with gold dots; at the end one sees the blue through it.
    float ch = PupaIs.x, clear_ = PupaIs.y;
    float2 g = p - Pupa.xy; [branch] if (ch > .01 && dot(g - float2(0, -.1), g - float2(0, -.1)) < .035) {
    g = float2(Pupa.z * g.x - Pupa.w * g.y, Pupa.w * g.x + Pupa.z * g.y); g.y = -g.y; float U = g.y / .215, wc = .058 * pow(saturate(sin(saturate(U * .93 + .05) * PI)), .62) * (1 - .25 * ss(.0, .35, .35 - U)) * lerp(1, .8, ss(.7, 1, U)) * PupaIs.w;
    float cd = max(abs(g.x) - wc, max(-g.y, g.y - .215)), split = PupaIs.z;
    { float vv = g.x / max(wc, .004); float3 n = normalize(float3(vv, .25, sqrt(saturate(1 - vv * vv)) + .2)); float li = .25 + .9 * saturate(dot(n, normalize(float3(-.5, .6, .6)))); float3 cc = lerp(float3(.28, .52, .14), lerp(float3(.13, .10, .09), float3(.05, .20, .55), ss(.25, .7, n2(g * 30))), clear_) * li * (1 - .16 * step(.80, frac(U * 9)) * step(.45, U)); cc += .28 * exp(-sq((vv + .40) / .16)) * (.5 + .5 * clear_);
      float gold = ss(.0062, .003, length(float2(abs(g.x) - .030, g.y - .075))) + ss(.005, .002, abs(g.y - .058)) * step(abs(g.x), wc) * .8; cc = lerp(cc, float3(1.1, .78, .22), gold * (1 - .4 * clear_)); cc = lerp(cc, .01, split * ss(.014, .004, abs(g.x - .010)) * step(.30, U)); cc = lerp(cc, float3(.55, .50, .40) * li, ss(67.5, 70, t) * .7); c = lerp(c, cc * lt, cut(cd, W) * saturate(ch * 2)); } }
    // It hatches, eats, grows, and climbs.
    [branch] if (CrawlIs.w > 0) crawler(c, p, Crawl.xy, Crawl.zw, CrawlIs.x, CrawlIs.y, CrawlIs.z, CrawlIs.w);
    // A ladybird comes along the leaf, meets it, opens up and is gone.
    [branch] if (Lady.z >= 0) ladybird(c, p, Lady.xy, .034, PI, Lady.z, Lady.w, lt);
    // A bee looks in while it climbs.
    [branch] if (Bee.w > 0) bee(c, p, Bee.xy, .052, Bee.z, lt);
    // By night a snail goes up the other leaf: hours, so it seems to run.
    [branch] if (SnailOn) snail(c, p, Snail, .046, -.55, lt * 1.4 + .02);
    // A twig over it, to hang from.
    float tw2 = seg(P, float2(stemAt(.33).x, .33), float2(-.34, .315)).x - .0105; c = lerp(c, sg * .9, cut(tw2, W));
    // Out: first crumpled wings, then they fill, and it tries them.
    [branch] if (BlueIs.w > 0) { float4 b = fly(p, Blue.xy, Blue.z, Blue.w, BlueIs.x, BlueIs.y, BlueIs.z, 0, 0); c = lerp(c, b.rgb * lt, b.a); }
    c += float3(.9, 1.0, .3) * fg * (1.6 * exp(-dot(p - fo, p - fo) * 14000) + .22 * exp(-length(p - fo) * 26));
    return c;
}

// The meadow. What happens in it: flowers and friends, rain, a dance at sunset, an egg.
float3 meadow(float2 p) {
    HELD(CamNow, p)
    float2 S = Screen;
    float wind = Wind, wet = Wet, after = After, eve = Eve, late = Late;
    // Warm light low behind the meadow, everything far away soft.
    float2 F = beyond(4); float3 c = lerp(float3(.045, .066, .034), float3(.012, .020, .026), ss(-.3, .5, S.y));
    c = lerp(c, lerp(float3(.040, .055, .062), float3(.020, .027, .036), ss(-.3, .5, S.y)), wet);
    c = lerp(c, lerp(float3(.36, .115, .055), float3(.060, .028, .085), ss(-.25, .45, S.y)), eve * .85); c = lerp(c, lerp(float3(.110, .050, .085), float3(.014, .018, .055), ss(-.3, .4, S.y)), late);
    c += late * stars(S * 11 + 5, .22, .07) * ss(-.1, .3, S.y);
    float2 s = F - SunAt;
    c += (1 - wet * .9) * float3(1.1, .46, .12) * (.105 * exp(-dot(s, s) * 5) + .085 * exp(-length(s) * 2.4) + eve * cut(length(s) - .085, W * 2 * Near) * 1.6) * (1 - .8 * late);
    // Shafts of light between the trees.
    { float an = atan2(S.x + .9, .9 - S.y) * 9; c += float3(.34, .22, .08) * .32 * ss(.45, .9, n1(an + T * .12)) * ss(1.9, .3, length(S - float2(-.9, .6))) * (1 - wet) * (1 - eve); }
    c += Discs;
    [branch] if (after > 0) { float2 R = beyond(3); float r = length((R - float2(.25, -.60)) * float2(1, 1.15)) - .86; float3 hue = saturate(1.2 * cos(TAU * (r / .12 + float3(.42, .12, -.22))) + .15); c += after * hue * ss(.060, .032, abs(r)) * .20; }
    // Soft grass, then flowers out of focus, then sharp ones.
    [loop] for (int l = 0; l < 2; l++) {
        float cell = .052 + .020 * l, x = p.x + l * .4, n = floor(x / cell);
        [loop] for (int j = -1; j <= 1; j++) {
            float id = n + j, r = h11(id + l * 41), hi = (.17 + .20 * r) * (1 - .20 * l);
            float v = saturate((p.y + .52) / hi), bend = ((h11(id + 7) - .5) * .13 + .022 * wind * (1 + r)) * v * v;
            float d = abs(x - (id + .2 + .6 * r) * cell - bend) - .0085 * (1 - v) * (1 + l * .4);
            c = lerp(c, lerp(float3(.014, .040, .014), float3(.13, .22, .055), v * v) * (.7 + .6 * r) * (l ? 1.1 : .6), cut(d, W * (l ? 1.2 : 3)) * step(p.y + .52, hi) * (l ? .95 : .7));
        }
    }
    // To both sides the same flowers grow, the other way round.
    float2 O = p; float side = abs(p.x) > 1.24 ? sign(p.x) : 0; p.x = side ? 2.46 * side - p.x : p.x;
    flower(c, p, float2(-.80, -.55), float2(-.74 + .012 * wind, -.02), .95, 2, .010);
    flower(c, p, float2(.86, -.55), float2(.80 + .012 * wind, .03), 1.05, 1, .010);
    flower(c, p, float2(.47, -.55), float2(.50 + .012 * wind, -.16), .95, 2, .002);
    float2 daisy = Daisy;
    flower(c, p, float2(-.42, -.55), daisy, 1.12, 1, 0);
    float2 seat = Seat;
    flower(c, p, float2(.10, -.58), seat, 1.45, 0, 0);
    p = O;
    // A bee at work on the daisy until the rain comes.
    [branch] if (Bee.w > 0) bee(c, p, Bee.xy, .046, Bee.z, 1);
    // A dandelion. In the last sun the wind takes it apart.
    [branch] if (t > 98 && p.x < 1.1) {
        float2 dh = Puff; float ds = min(seg(p, float2(.63, -.55), float2(.60, -.25)).x, seg(p, float2(.60, -.25), dh).x) - .0055; c = lerp(c, float3(.16, .24, .08), cut(ds, W)); c = lerp(c, float3(.42, .30, .16), cut(length(p - dh) - .016, W));
        [loop] for (int m = 0; m < 34; m++) {
            float2 q2 = p - Seed(m).xy, dir = Seed(m).zw; [branch] if (dot(q2, q2) > .004) continue;
            float along = dot(q2, dir), side = abs(dot(q2, float2(-dir.y, dir.x))); float3 wl = lerp(.80, float3(1.25, .72, .42), eve) * (1 - .6 * late); float tuft = ss(.0045, .001, abs(along - .010 - side * .35)) * ss(.024, .016, side), stalk = ss(W * .9, 0, side) * step(-.018, along) * step(along, .010); c = lerp(c, wl, saturate(tuft * .75 + stalk * .35)); c = lerp(c, float3(.22, .12, .05), ss(.0055, .003, length(q2 + dir * .018)));
        }
    }
    // A broad leaf, for shelter and for the egg.
    c = lerp(c, float3(.050, .135, .040), cut(seg(p, float2(-1.13, -.56), float2(-1.05, .135 - .010 * wind)).x - .012, W));
    [branch] if (p.x < -.2 && p.x > -1.15) {
    float2 lq = turn(p - float2(-1.06, .13 - .010 * wind), -.16); float ld = leafEdge(lq * 1.05, 0) / 1.05; c *= 1 - .3 * ss(.05, 0, leafEdge(lq * 1.05 + float2(0, .04), 0)); float3 lc = lerp(float3(.045, .155, .035), float3(.14, .34, .075), saturate(.5 + lq.y * 3)) * (.84 + .2 * n2(lq * 26) + .12 * n2(lq * 150)); lc = lerp(lc, float3(.30, .46, .16), .6 * ss(.006, .0, min(abs(lq.y + .035 * sq(lq.x / .74)) - .0035, abs(frac((lq.x - abs(lq.y) * .9) * 11) - .5) / 11))); c = lerp(c, lc, cut(ld, W)); }
    c *= 1 - .25 * wet; c = lerp(c, c * float3(1.15, .78, .62), eve * .7); c = lerp(c, c * float3(.42, .48, .80), late * .8);

    // The blue one. Comes in circling, sits from 90 to 99, flees from the rain under the leaf, dances, lays its egg.
    float4 b = fly(p, Second.xy, .24, Second.z, .35, .1, Second.w, 2, .006); c = lerp(c, b.rgb, b.a * .92 * (1 - eve));
    b = fly(p, Third.xy, .40, Third.z, .38, MateIs.z, Third.w, 1, .0); c = lerp(c, b.rgb, b.a * (1 - eve));
    // Its partner in the dance.
    bool front = MateIs.y; float4 pb = 0; [branch] if (MateIs.x) pb = fly(p, Mate.xy, .62, Mate.z, .42, .1, Mate.w, 0, 0);
    if (!front) c = lerp(c, pb.rgb, pb.a);
    b = fly(p, Blue.xy, Blue.z, Blue.w, BlueIs.x, BlueIs.y, BlueIs.z, 0, 0); c = lerp(c, b.rgb * (1 - .3 * Under) * (1 - .55 * late), b.a);
    if (front) c = lerp(c, pb.rgb, pb.a);
    float eg = Laid; [branch] if (eg > 0) { float2 e = (p - EggAt) / (float2(.0265, .031) * .62 * max(eg, .01)); float er = length(e); float3 n = float3(e, sqrt(saturate(1 - er * er))); c *= 1 - .3 * eg * ss(1.5, .9, length(e - float2(.25, -.3))); c = lerp(c, float3(.80, .86, .68) * (.25 + .65 * saturate(dot(n, normalize(float3(-.45, .7, .5))))) * (.84 + .16 * cos(e.x * 15 / max(sqrt(saturate(1 - e.y * e.y)), .3))) * (1 - .35 * late), cut((er - 1) * .018 * eg, W) * step(.01, eg)); }

    // Rain, and drops that run along the leaf's edge and fall.
    [branch] if (wet > 0) { float2 rn = turn(S, .14) * float2(30, 2.2); rn.y += T * 5.6 + h11(floor(rn.x)) * 9; c += wet * step(.52, h21(floor(rn))) * ss(.24, .0, abs(frac(rn.x) - .5)) * ss(.5, .0, abs(frac(rn.y) - .5)) * float3(.15, .18, .21); }
    [branch] if (wet + after > 0) [loop] for (int n = 0; n < 5; n++) drop(c, p, Bead(n).xy, Bead(n).z, float3(.75, .85, .9));
    // Pollen in the light; fireflies as it gets dark.
    int2 w = those(DUST, p.x);
    [loop] for (int m2 = w.x; m2 < w.y; m2++) {
        float2 d = p - K[m2].xy; float d2 = dot(d, d); [branch] if (d2 > .0049) continue;
        c += (1 - wet) * (exp(-d2 * 11000) * lerp(float3(1.3, .85, .38), float3(1.0, 1.1, .25) * 1.6, late) + late * .10 * exp(-d2 * 500) * float3(.8, 1, .2)) * K[m2].z;
    }
    return c;
}

float4 back(float2 p) {
    Discs = 0; int2 w = those(DISCS, p.x);
    [loop] for (int i = w.x; i < w.y; i++) {
        float d = length(p - K[i].xy), z = K[i].z; uint n = (uint)K[i].w;
        float3 hue = n == 0 ? float3(.45, .70, .16) : n == 1 ? float3(1.0, .62, .22) : n == 2 ? float3(1.0, .60, .20) : n == 3 ? float3(.55, .75, .22) : float3(.95, .35, .48);
        Discs += hue * ss(z + .010, z * .78, d) * frac(K[i].w) * (n < 2 ? 1 : .6 + .6 * ss(z * .6, z, d));
    }
    return 0;
}

float4 paint(float2 p, float k) {
    t = K[0].x;
    float3 c;
    [branch] if (t < 81) c = nursery(p); else c = meadow(p);
    return float4(c * Shown, 1);
}
#include "frame.hlsli"
