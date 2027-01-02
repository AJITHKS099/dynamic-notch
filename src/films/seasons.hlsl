// One old tree with a swing, through a whole year in two and a half minutes: blossom and a kite, a shower and a rainbow,
// a child on the swing, fireflies, geese, a dog in the leaves, a snowman, and lights in the branches.
#define SPP 2
#define SOFT float2(.46, .15)
#include "common.hlsli"
#include "visitors.hlsli"

static const float YEAR = 150;
static float t;
#define Shower K[0].y
#define Leaves K[0].z
#define Fall K[0].w
#define Spring K[1].x
#define Summer K[1].y
#define Autumn K[1].z
#define Winter K[1].w
#define Sun K[2].xyz
#define Dusk K[2].w
#define Air K[3].xyz
#define Wind K[3].w
#define CamNow K[4]
#define Low K[5].xyz          // the sky, and the child on the swing
#define Child K[5].w
#define High K[6].xyz
#define Hang K[7]             // where the swing hangs, and which way
#define Clump(i) K[8 + (i)]   // the crown of the tree: soft clumps. Where, how large, and whether in front
#define Branch(i) K[19 + (i)]
#define Bulb(n) K[32 + (n)]   // fairy lights
#define FALLS 62
#define Glow(n) K[140 + (n)]  // fireflies
#define Glows K[6].w

// Blossoms with five petals, or pointed leaves, one to a cell: how much is covered, and the chance that belongs to it.
float2 foliage(float2 g, float pink, float px) {
    float2 id = floor(g), f = g - id - .5; float h = h21(id);
    f = turn(f - (h22(id) - .5) * .24, h * 6.3 + .10 * sin(T * 2 + h * 9));
    float a = atan2(f.y, f.x), r = length(f), petal = r - (.36 + .10 * h) * (.72 + .28 * abs(cos(a * 2.5))), leaf = max(abs(f.y) - .30 * (1 - sq(f.x / .50)), abs(f.x) - .50);
    float d = lerp(leaf, petal, pink);
    float mark = lerp(.72 + .28 * ss(.0, .05, abs(f.y)), lerp(1.25, .88, ss(.05, .30, r)) * (.86 + .14 * abs(cos(a * 2.5))), pink);
    return float2(cut(d, px), h * 0 + mark);
}

float4 crown(float2 p, float front) {
    float4 o = 0;
    [branch] if (abs(p.x) > .68 || p.y < -.12) return o;
    [loop] for (int i = 0; i < 11; i++) {
        if ((i % 3 == 0) != (front > .5)) continue;
        float4 b = Clump(i); float2 d = (p - b.xy) / b.z;
        float r = length(d);
        [branch] if (r > 1.35) continue;
        // Single leaves at the edge, and gaps that grow as they fall.
        float2 g = p * 37 + i * 11.3 + .22 * Wind;
        float2 id = floor(g), f = g - id - .5;
        float h = h21(id), leaf = ss(.62, .32, length(f - (h22(id) - .5) * .45));
        float dense = 1.10 - r + .42 * (n2(p * 17 + i * 3) - .5) + .34 * (h - .5);
        float mark = 1, near_ = ss(1.15, 1.7, Near), in_ = ss(.06, .26, dense) * lerp(1, leaf, saturate(1.25 - dense * 1.1)) * step(h, Leaves * 1.15 - .08);
        [branch] if (near_ > 0) {
            // Two layers, the lower one darker, so that one looks into the tree.
            float pk = saturate(Spring + Winter), px = W * 37 * 1.2; float2 wr = 1.5 * float2(n2(p * 12 + i * 3), n2(p * 12 + 40 - i)), g1 = turn(p * 37, i * .83) + wr, g2 = turn(p * 31, 2.1 + i * 1.3) - wr + 4.37; g1.x += .5 * (uint)abs(floor(g1.y) % 2); g2.x += .5 * (uint)abs(floor(g2.y) % 2);
            float2 a = foliage(g1, pk, px), b2 = foliage(g2, pk, px * .84); float ha = h21(floor(g1)), hb = h21(floor(g2));
            a.x *= step(ha, Leaves * 1.15 - .08) * ss(.02, .22, dense); b2.x *= step(hb, Leaves * 1.15 - .08) * ss(.10, .30, dense);
            float k2 = max(a.x, b2.x * 1.0), m2 = lerp(.62 * b2.y, a.y, a.x); in_ = lerp(in_, k2, near_); mark = lerp(1, m2, near_);
        }
        if (in_ <= 0) continue;
        float3 n = normalize(float3(d, .75));
        float lit = saturate(dot(n, normalize(float3(-.48, .72, .42))) * .85 + .12) * (.60 + .75 * h);
        float h2 = frac(h * 7.7);
        float3 sp = lerp(float3(.90, .36, .50), float3(1.0, .72, .78), h2), su = lerp(float3(.075, .26, .045), float3(.27, .46, .075), h2), au = lerp(float3(.82, .15, .022), float3(1.0, .48, .045), h2 + .2 * (n2(p * 6) - .5));
        float3 col = (sp * (Spring + Winter) + su * Summer + au * Autumn) / max(Spring + Winter + Summer + Autumn, .01);
        float3 c = col * mark * (Air * (.85 + .5 * n.y) + Sun * lit) + Sun * .10 * ss(.75, 1, h) * lit;
        o = lay(o, c, in_);
    }
    return o;
}

// Trunk and branches: a few bent lines, each thinner than the last.
float tree(float2 p, out float u, out float2 ax) {
    static const float2 R[13] = { float2(.040, .026), float2(.026, .018), float2(.018, .012), float2(.012, .005), float2(.010, .004), float2(.014, .008), float2(.012, .007), float2(.018, .012), float2(.012, .0045), float2(.010, .004), float2(.008, .003), float2(.007, .003), float2(.007, .003) };
    float d = 9; u = 0; ax = float2(0, 1);
    [branch] if (abs(p.x) > .44 || p.y > .36) return d;
    [loop] for (int i = 0; i < 13; i++) {
        float2 a = Branch(i).xy, b = Branch(i).zw;
        float2 q = p - a, e = b - a;
        float h = saturate(dot(q, e) / dot(e, e));
        float2 nn = normalize(float2(-e.y, e.x));
        float bend = .018 * sin(h * PI) * ((i & 1) ? 1 : -1) * length(e) * 4;
        float w = lerp(R[i].x, R[i].y, h) + (i == 0 ? .030 * exp(-h * 9) : 0);
        float2 o = q - e * h - nn * bend;
        float s = length(o) - w;
        if (s < d) { d = s; u = dot(o, nn.x < 0 ? -nn : nn) / max(w, .001) * -1; ax = e; }
    }
    return d;
}

// The same tree stands smaller to both sides of a whole notch: where it is for this point, and how large.
float2 mine(float2 p, inout float z) { if (abs(p.x) > 1.02) { z = .58; p.x -= 1.80 * sign(p.x); p.x *= p.x * 0 - 1; p.y = (p.y + .318) / z - .318; p.x /= z; } return p; }

float4 paint(float2 p, float k) {
    t = K[0].x; HELD(CamNow, p)
    float2 B = beyond(5), H = beyond(1.9);
    // Sky, sun, far hills.
    float h = B.y + .25;
    float3 low = Low, high = High;
    float3 c = lerp(low, high, ss(-.05, .70, h)) * .80;
    float2 s0 = B - float2(-.62, lerp(.27, -.10, Dusk));
    c += Sun * (.34 * exp(-length(s0) * 4.2) + cut(length(s0) - .055, W * 2 * Near) * 1.1) * (1 - .5 * Winter);
    c += Dusk * stars(B * 11, .15, .07) * ss(.0, .4, B.y) * .7;
    float cl = fbm(float2(B.x * 1.7 + T * .030, B.y * 5), 3);
    c = lerp(c, low * 1.05 + Sun * .12, ss(.48, .78, cl) * ss(.0, .25, B.y) * (.45 + .3 * Winter));
    c *= 1 - .30 * Shower;
    // After the shower a rainbow; geese in autumn.
    float bow = during(t, 29.5, 37.5, 2); [branch] if (bow > 0) { float r = length((B - float2(.30, -.55)) * float2(1, 1.12)) - .80; float3 hue = saturate(1.2 * cos(TAU * (r / .11 + float3(.42, .12, -.22))) + .15); c += bow * hue * ss(.056, .030, abs(r)) * .26 * ss(-.30, .1, B.y); }
    [branch] if (t > 76 && t < 92) [loop] for (int g1 = 0; g1 < 9; g1++) { float k2 = g1 - 4; float2 o = float2(1.35 - (t - 76) * .18 + .060 * abs(k2), .36 - .015 * k2 + .02 * sin(t * .5)), q = B - o; q.x = abs(q.x); c = lerp(c, float3(.045, .028, .032), cut(abs(q.y - .015 * sin(t * 6 + g1) * sin(saturate(q.x / .028) * 2.4)) - .0032, W) * step(q.x, .027)); }
    [loop] for (int i = 0; i < 2; i++) {
        float top = -.17 - .06 * i + .065 * sin(H.x * (2.1 + i) + 1 + i * 2) + .020 * n1(H.x * 11 + i * 9);
        float3 hill = Spring * float3(.17, .25, .16) + Summer * float3(.085, .21, .085) + Autumn * float3(.30, .165, .065) + Winter * float3(.46, .54, .68);
        hill = hill * .55 * (Air * 1.5 + Sun * (.34 + .15 * n2(H * float2(40, 60)))) ;
        c = lerp(c, lerp(hill, low * .60, .50 - .25 * i), cut(H.y - top, W * 1.5 * Near));
    }

    // The swing hangs from the right branch.
    float child = Child; float2 hang = Hang.xy, ax = Hang.zw, seat = hang + ax * .262, sx = float2(-ax.y, ax.x);
    float z0 = 1; float2 pt = mine(p, z0); float W0 = W; W /= z0;

    float4 back = crown(pt, 0);
    c = lerp(c, back.rgb * .72 / max(back.a, .001) * back.a + c * 0, back.a);
    float u; float2 dir;
    float d = tree(pt, u, dir);
    float in_ = cut(d, W * 1.2);
    float3 bark = float3(.115, .062, .038) * (.55 + .8 * n2(float2(pt.x * 75 + pt.y * 9, pt.y * 15))) * (Air * 2.0 + Sun * saturate(.45 + .55 * u) * 1.1);
    // Snow lies on the branches.
    float2 t0 = normalize(dir);
    float flat_ = saturate(abs(t0.x) * 1.5 + .15);
    bark = lerp(bark, (Air * 1.5 + Sun * .75) * 1.05, Winter * flat_ * ss(-.010, -.002, d + .0) * ss(-.3, .5, (t0.x > 0 ? -1 : 1) * 0 + .6) * ss(.35, .7, n2(p * 30) + .4));
    c = lerp(c, bark, in_); W = W0;
    [branch] if (abs(p.x - .25) < .36) {
    float rope = min(seg(p, hang + sx * .016, seat + sx * .040).x, seg(p, hang - sx * .016, seat - sx * .040).x) - .0022;
    c = lerp(c, float3(.16, .11, .07) * (Air + Sun * .6) * 2, cut(rope, W) * .8);
    c = lerp(c, lerp(float3(.50, .16, .06), .95, Winter * .6) * (Air + Sun * .8), cut(seg(p, seat - sx * .046, seat + sx * .046).x - .0085, W));
    }
    // A child on the swing: leans back going forward, tucks the legs in going back.
    [branch] if (child > .01 && abs(p.x - .25) < .42) {
        float v = cos(t * 2.1) * ss(43.5, 50, t); float2 up = -ax, fw = sx; float2 hip = seat + up * .016, neck = hip + up * .072 - fw * .020 * v, head = neck + up * .030 - fw * .004, kn = hip + fw * .034 + up * .004, ft = kn + lerp(-up * .036 - fw * .012, fw * .034 - up * .008, .5 + .5 * v), hd = lerp(hang, seat, .45);
        float2 sb = seg(p, hip - fw * .004, neck); float bd = min(sb.x - lerp(.0190, .0105, sb.y), seg(p, neck - up * .008, hd).x - .0060), lg = min(seg(p, hip, kn).x - .0095, seg(p, kn, ft).x - .0080);
        float3 lt = Air * 1.2 + Sun * .9; c = lerp(c, float3(.10, .16, .38) * lt, cut(lg, W) * child); c = lerp(c, float3(.92, .74, .12) * lt, cut(bd, W) * child); c = lerp(c, float3(.72, .42, .28) * lt, cut(length(p - head) - .0170, W) * child);
        c = lerp(c, float3(.16, .070, .030) * lt, cut(max(length(p - head - up * .003 + fw * .003) - .0185, -dot(p - head, up * .8 - fw * .6)), W) * child); float2 tail = head - fw * .018 + up * .002; c = lerp(c, float3(.16, .070, .030) * lt, cut(seg(p, tail, tail - fw * (.016 + .010 * v) - up * .012).x - .0055, W) * child);
    }
    // Fairy lights and a star for the dark days.
    float lights = during(t, 129, 144.5, 1.5);
    [branch] if (lights > 0 && abs(p.x) < .75) {
        [loop] for (int n = 0; n < 30; n++) { float2 e = p - Bulb(n).xy; [branch] if (dot(e, e) > .009) continue; float on = Bulb(n).z; float3 hue = n % 4u == 0 ? float3(1.0, .22, .12) : n % 4u == 1 ? float3(1.0, .72, .22) : n % 4u == 2 ? float3(.20, .75, 1.0) : float3(.35, 1.0, .40); c += lights * hue * (exp(-dot(e, e) * 9000) * 1.9 + exp(-dot(e, e) * 700) * .22) * on; }
        float2 e = p - float2(-.02, .375); float st = length(e) * (1 + .55 * cos(atan2(e.x, e.y) * 5)); c += lights * float3(1.5, 1.05, .35) * (ss(.036, .022, st) + .22 * exp(-length(e) * 16));
    }
    W /= z0; float4 fr = crown(pt, 1); W = W0;
    c = lerp(c, fr.rgb / max(fr.a, .001), fr.a);

    // The ground: grass and flowers, fallen leaves, snow.
    float gy = -.318 + .018 * sin(p.x * 2.6 + .6) + .030 * exp(-sq(p.x * 3.4));
    float blade = (.5 + .5 * sin(p.x * 210 + 7 * n1(p.x * 30))) * .014 * (1 - Winter * .8) * (.6 + .4 * sin(T * 1.3 + p.x * 9));
    float g = cut(p.y - gy - blade, W * 1.3);
    [branch] if (g > 0) {
        float deep = gy - p.y, q = n2(float2(p.x * 26 / (deep * 4 + .7), deep * 90));
        float3 gr = Spring * float3(.17, .32, .075) + Summer * float3(.11, .29, .045) + Autumn * float3(.33, .20, .060) + Winter * float3(.60, .68, .82);
        float shade = 1 - .55 * Leaves * exp(-sq((p.x - .07) * 3.1)) * (1 - Winter);
        float3 c2 = gr * (Air * 1.5 + Sun * (.30 + .60 * q) * shade);
        float2 f = float2(p.x * 31, deep * 64 + 2), id = floor(f);
        float hh = h21(id), dot_ = ss(.40, .15, length(f - id - .5 - (h22(id) - .5) * .4));
        float3 flower = frac(hh * 9) < .5 ? float3(1.0, .88, .90) : frac(hh * 9) < .8 ? float3(1.0, .68, .10) : float3(.80, .30, .75);
        c2 = lerp(c2, flower * (Air + Sun * .8), dot_ * step(.80, hh) * (Spring + Summer * .5));
        float y = frac(T / YEAR) * 4, pile = ss(2.2, 2.85, y) * (1 - ss(2.95, 3.25, y));
        c2 = lerp(c2, lerp(float3(.75, .16, .030), float3(.95, .47, .06), frac(hh * 5)) * (Air + Sun * .85), dot_ * step(1 - pile * .85 * exp(-sq(p.x * 1.7)), hh));
        c = lerp(c, c2, g);
    }

    float3 lt2 = Air * 1.3 + Sun * .9;
    // Spring: a child runs over the hill with a kite.
    [branch] if (t > 7 && t < 26 && p.x < .2) {
        float in2 = ss(7, 10, t), out2 = ss(22.5, 26, t), X = (Half > 1.3 ? -2.9 : -1.25) + (Half > 1.3 ? 2.27 : .62) * in2 + .10 * sin(t * .7) - (Half > 1.3 ? 2.4 : .75) * out2; float2 o = float2(X, gy + .002), q = p - o; float run = t * 9, mv = .35 + .65 * (1 - in2 * (1 - out2));
        float2 hand = float2(.036, .100 + .006 * sin(t * 2)); kid(c, p, o, 1, 1, run, mv, hand - float2(.006, .090), float3(.90, .16, .10), float3(.14, .20, .42), float3(.30, .15, .05), lt2);
        float2 kt = float2(X + .10 + .13 * sin(t * .9), .305 + .05 * sin(t * 1.35)) ; float2 h0 = o + hand; float2 md = lerp(h0, kt, .5) - float2(.0, .05);
        float st = min(seg(p, h0, md).x, seg(p, md, kt).x); c = lerp(c, .75, ss(W * .8, 0, st) * .5);
        float2 e = turn(p - kt, .5 + .25 * sin(t * 1.7)); float kd = abs(e.x) / .052 + abs(e.y + .012 * step(e.y, 0) * 0) / (e.y > 0 ? .048 : .078) - 1; c = lerp(c, (e.x * e.y > 0 ? float3(.95, .30, .06) : float3(.10, .50, .78)) * lt2 * 1.1, cut(kd * .042, W));
        [loop] for (int n = 1; n < 6; n++) { float2 tl = kt + turn(float2(.012 * sin(t * 4 - n * 1.1) * n, -.070 - .024 * n), -.5 - .25 * sin(t * 1.7 - n * .2)); float2 g2 = p - tl; c = lerp(c, n % 2u ? float3(.95, .78, .15) : float3(.92, .20, .30), cut(max(abs(g2.y) - .0045 - abs(g2.x) * .6, abs(g2.x) - .0095), W)); }
    }
    // Rain.
    [branch] if (Shower > 0) { float2 r2 = turn(p, .12) * float2(30, 2.4); r2.y += t * 5.5 + h11(floor(r2.x)) * 9; c += Shower * step(.58, h21(floor(r2))) * ss(.24, .0, abs(frac(r2.x) - .5)) * ss(.5, .0, abs(frac(r2.y) - .5)) * float3(.16, .19, .24); }
    // Two birds build a nest in the fork.
    [branch] if (t > 1 && t < 70 && p.x > -.1 && p.x < 1.0) { float2 n0 = p - float2(.030, .085); c = lerp(c, float3(.16, .095, .045) * lt2, cut(max(length(n0 * float2(1, 1.5)) - .030, n0.y - .006), W)); float yg = ss(33, 36, t); [loop] for (int n = 0; n < 3; n++) { float2 e = n0 - float2(-.014 + .014 * n, .010 + .005 * abs(sin(t * 5 + n * 2))); c = lerp(c, float3(.35, .28, .16) * lt2, cut(length(e) - .0075, W) * yg); c = lerp(c, float3(1, .7, .1), cut(length(e - float2(.0, .007)) - .0030, W) * yg); }
        float cy = frac(t / 7.5), go = ss(.18, .42, cy) * (1 - ss(.66, .90, cy)); float2 o = float2(.030, .108) + go * float2(.75, .22) + float2(0, .10 * sin(go * PI)), e = p - o; float f2 = go > .01 && go < .99 ? 1 : 0; float bd = min(length(e * float2(.75, 1)) - .0125, length(e - float2(.012, .009)) - .0080); bd = min(bd, max(abs(e.y - .016 * sin(t * 26) * saturate(abs(e.x) / .02)) - .0045, abs(e.x) - .026 * f2)); c = lerp(c, lerp(float3(.10, .24, .48), float3(.70, .28, .10), step(e.y, -.001)) * lt2, cut(bd, W)); }
    // A bee among the first blossoms.
    [branch] if (t < 9) bee(c, p, float2(.12 + .11 * sin(t * .9), .17 + .05 * sin(t * 1.7)) + float2(1, .5) * ss(5.5, 9, t), .030, cos(t * .9) > 0 ? 1 : -1, lt2);
    // A summer evening on a blanket: two of them, and the dog, watch the sun go down.
    float pic = ss(60.5, 63, t) * (1 - ss(76.5, 78.5, t));
    [branch] if (pic > 0 && abs(p.x + .38) < .28 && p.y < -.18) {
        float2 o = float2(-.40, gy + .004), q = p - o; float3 rim = float3(1.3, .42, .14) * Dusk * .55;
        float bl = length(q / float2(.155, .017)) - 1; c = lerp(c, (step(.5, frac(q.x * 21)) != step(.5, frac(q.y * 70)) ? float3(.75, .10, .08) : float3(.80, .74, .66)) * lt2, cut(bl * .017, W) * pic);
        [loop] for (int n = 0; n < 2; n++) { float s = n ? 1 : -1, br = .0012 * sin(t * 1.6 + n * 2), ln = .010 * ss(66, 69, t); float2 hp = float2(.006 + s * .030, .016), nk = hp + float2(-s * ln + .004, .050 + br), hd = nk + float2(-s * ln * .55 - .002, .022), kn = hp + float2(-.046, .016), ft = kn + float2(-.030, -.020); float lg = min(seg(q, hp, kn).x, seg(q, kn, ft).x) - .0072, bd = min(seg(q, hp, nk).x - .0155, seg(q, nk, lerp(hp, kn, .75) + float2(0, .010)).x - .0052); float3 co = n ? float3(.18, .36, .62) : float3(.86, .30, .36); float r2 = ss(.004, -.010, q.x - hp.x + .004);
            c = lerp(c, float3(.12, .13, .20) * lt2, cut(lg, W) * pic); c = lerp(c, co * lt2 + rim * r2, cut(bd, W) * pic); c = lerp(c, float3(.72, .45, .32) * lt2 + rim * r2, cut(length(q - hd) - .0148, W) * pic); c = lerp(c, (n ? float3(.10, .055, .03) : float3(.50, .22, .06)) * lt2 + rim * .5 * r2, cut(min(max(length(q - hd - float2(.002, .002)) - .0165, -(q.x - hd.x) * .8 - (q.y - hd.y) * .5 - .002), n ? 9 : seg(q, hd + float2(.011, -.002), nk + float2(.014, -.010)).x - .0065), W) * pic); }
        float2 g = q - float2(.112, .0); float dg = min(seg(g, float2(-.020, .015), float2(.026, .014)).x - .0130, min(length(g - float2(-.034, .030)) - .0115, seg(g, float2(-.036, .027), float2(-.050, .025)).x - .0052)); dg = min(dg, seg(g, float2(.034, .014), float2(.056, .026 + .010 * sin(t * 9) * ss(.2, .8, sin(t * .8)))).x - .0036); c = lerp(c, float3(.55, .30, .12) * lt2 + rim * .7 * ss(.0, -.03, g.x), cut(dg, W) * pic); c = lerp(c, float3(.20, .095, .035) * lt2, cut(seg(g, float2(-.029, .036), float2(-.026, .023)).x - .0045, W) * pic);
    }
    // A squirrel has found a nut; it is up the tree before the dog arrives.
    [branch] if (t > 78 && t < 97 && p.x > -.15) {
        float in2 = ss(78.5, 81.5, t), fl = ss(94.3, 95.3, t), up = ss(95.2, 96.6, t); float hop = abs(sin(t * 7)) * (1 - step(1, in2) * (1 - step(.001, fl)));
        float2 o = float2(lerp(Half > 1.3 ? 2.9 : 1.25, .44, in2), gy + .004); o = lerp(o, float2(.052, gy + .02), fl); o.y += up * .42 + .030 * hop * (1 - up); o.x -= up * .030; bool sit = in2 >= 1 && fl <= 0; float2 q = p - o; q = up > 0 ? float2(q.y, q.x) : sit ? float2(-q.x, q.y) : turn(float2(-q.x, q.y), .30 * cos(t * 14)); q /= 1.25;
        float ny = sit ? .0022 * sin(t * 24) * ss(.0, .3, sin(t * 1.3)) : 0; float2 h0 = sit ? float2(.011, .046 + ny) : float2(.034, .024), by = sit ? float2(.002, .030) : float2(.018, .017); float bd = seg(q, float2(-.006, .014), by).x - .0125, hd = length(q - h0) - .0110, er = seg(q, h0 + float2(-.004, .008), h0 + float2(-.006, .017)).x - .0030, ps = seg(q, by, h0 + float2(.013, -.008)).x - .0036;
        float2 t1 = float2(-.016, .010), t2 = sit ? float2(-.033, .032) : float2(-.046, .018), t3 = sit ? float2(-.024, .060 + .003 * sin(t * 3)) : float2(-.078, .026 + .006 * sin(t * 14)), t4 = sit ? float2(-.040, .068) : float2(-.095, .022); float tl = min(min(seg(q, t1, t2).x, seg(q, t2, t3).x) - .0110, seg(q, t3, t4).x - .0075);
        float3 fur = float3(.66, .24, .070) * lt2; c = lerp(c, fur * (.75 + .5 * n2(q * 190)), cut(tl, W)); c = lerp(c, fur, cut(min(min(bd, hd), min(er, ps)), W)); c = lerp(c, float3(.85, .72, .55) * lt2, cut(length((q - float2(.008, .022)) / float2(.6, 1)) - .010, W) * sit); c = lerp(c, .01, cut(length(q - h0 - float2(.004, .002)) - .0023, W)); if (sit) c = lerp(c, float3(.42, .20, .05) * lt2, cut(length(q - h0 - float2(.016, -.007)) - .0062, W));
    }
    // Autumn: a dog races in and dives into the leaves.
    [branch] if (t > 94 && t < 111) {
        float u = t - 94, X = lerp(Half > 1.3 ? -2.9 : -1.35, -.34, ss(0, 3.4, u)), dv = saturate((u - 3.3) / .9), hid = ss(4.0, 4.3, u) * (1 - ss(6.6, 6.9, u)), out2 = max(u - 9.5, 0); X += .40 * dv + out2 * out2 * .16 + .5 * out2 * step(.01, out2); float run = t * 13, mv = (1 - ss(3.2, 4, u)) + step(.01, out2);
        float2 o = float2(X, gy + .002 + .13 * 4 * dv * (1 - dv) + .012 * abs(sin(run)) * mv), q = (p - o) / 1.15; float wag = sin(t * 15) * .010;
        float sit2 = ss(6.8, 7.4, u) * (1 - ss(9.3, 9.6, u)); float bd = seg(q, float2(-.040, .046 - .022 * sit2), float2(.030, .050 + .010 * sit2)).x - .0165; [loop] for (int n = 0; n < 4; n++) { float lx = n < 2 ? .028 : -.038, sw = sin(run + n * 1.5) * .024 * mv; bd = min(bd, seg(q, float2(lx, .042), float2(lx + sw, .004)).x - .0055); }
        float hd = min(length(q - float2(.052, .074 + .010 * sit2)) - .0175, seg(q, float2(.058, .070 + .010 * sit2), float2(.082, .066 + .010 * sit2)).x - .0085), er = seg(q, float2(.044, .084 + .010 * sit2), float2(.034, .066 + .010 * sit2)).x - .0062, tl = seg(q, float2(-.052, .054 - .02 * sit2), float2(-.078 , .086 + wag)).x - .0048;
        c = lerp(c, float3(.55, .30, .12) * lt2, cut(min(min(bd, hd), tl), W) * (1 - hid)); c = lerp(c, float3(.20, .095, .035) * lt2, cut(er, W) * (1 - hid)); c = lerp(c, .01, cut(min(length(q - float2(.083, .068 + .010 * sit2)) - .0045, length(q - float2(.058, .080 + .010 * sit2)) - .0032), W) * (1 - hid));
        // The heap bursts.
        [loop] for (int m = 0; m < 26; m++) { float2 h2 = h22(float2(m, 3.9)); float s2 = u - 4.0 - .9 * step(13, m) * 2.9; if (s2 < 0 || s2 > 2.6) continue; float2 w = float2(.06 + (h2.x - .5) * .9 * s2 * .55, gy + (.35 + .45 * h2.y) * s2 - .36 * s2 * s2); float2 e = turn(p - w, s2 * 7 + m); if (w.y < gy) continue; c = lerp(c, lerp(float3(.90, .17, .020), float3(1.0, .56, .06), h2.x) * lt2, cut(max(abs(e.y) - .0075, abs(e.x) - .012), W)); }
        float hp = length((p - float2(.06, gy + .002)) * float2(1, 2.1)) - .105 * ss(93, 96, t) * (1 - .35 * ss(4, 4.4, u)); c = lerp(c, lerp(float3(.62, .15, .025), float3(.98, .52, .07), h21(floor(p * float2(70, 80)))) * lt2, cut(hp, W) * (1 - ss(108, 111, t)));
    }
    // First snow. An owl on the branch looks about, blinks, and goes.
    [branch] if (t > 108 && t < 121 && p.y > -.1) {
        float in2 = ss(108.5, 110.5, t), off = max(t - 117.2, 0), fly2 = max(1 - in2, step(.001, off)); float2 o = float2(.285 + .010 * Wind, .098) + (1 - in2) * float2(1.0, .25) + float2(-.20 * off - .10 * off * off, .10 * off + .03 * off * off), q = (p - o) / 1.25; float look2 = fly2 > .5 ? 0 : .0075 * ss(-.35, .35, sin(t * 1.15)) * 2 - .0075, tip = .25 * ss(.6, .9, sin(t * .8 + 1)) * (1 - fly2), bk = 1 - ss(.93, .97, sin(t * 2.3));
        float3 fe = lerp(float3(.44, .36, .30), float3(.70, .66, .62), .5) * lt2; float bd = length((q - float2(0, .002)) / float2(.0205, .031)) - 1; float2 hd = turn(q - float2(0, .034), tip);
        if (fly2 > .5) { float fl = sin(t * 11); float2 w2 = float2(abs(q.x), q.y - .008); float wg = max(abs(w2.y - .030 * fl * sin(saturate(w2.x / .085) * 2.2)) - .017 * (1 - .6 * w2.x / .085), w2.x - .085); c = lerp(c, fe * .8 * (.7 + .5 * step(.5, frac(w2.x * 70))), cut(wg, W)); }
        c = lerp(c, fe * (.60 + .55 * step(.42, n2(q * float2(210, 130)))) * (.8 + .5 * saturate(.5 - q.x * 20)), cut(bd * .022, W)); c = lerp(c, fe, cut(min(length(hd / float2(1.08, 1)) - .0185, min(seg(hd, float2(-.012, .012), float2(-.017, .024)).x, seg(hd, float2(.012, .012), float2(.017, .024)).x) - .0040), W));
        [loop] for (int n = 0; n < 2; n++) { float2 ey = hd - float2((n ? .0076 : -.0076) + look2, .0015); c = lerp(c, .90 * lt2, cut(length(ey) - .0082, W)); c = lerp(c, lerp(fe * .8, float3(1.25, .70, .06), bk), cut(length(ey) - .0060, W)); c = lerp(c, .006, cut(length(ey - float2(look2 * .3, 0)) - .0031, W) * bk); } c = lerp(c, float3(.30, .22, .12), cut(max(abs(hd.x - look2) - .0026 * (1 + hd.y / .010) , max(hd.y + .001, -.012 - hd.y)), W));
    }
    // A child rolls the balls, one, two, three, and steps back to look.
    [branch] if (t > 115.5 && t < 131) {
        float a1 = ss(117, 118.4, t), a2 = ss(119, 120.4, t), a3 = ss(121, 122.2, t), a5 = ss(123.2, 124.6, t), go = ss(128, 131, t); float wk = (1 - a1) + 0; float X = -.56 - (Half > 1.3 ? 2.2 : .5) * (1 - a1) - .115; X = lerp(X, -.56 + .150, ss(118.6, 119.6, t)); X += .05 * during(t, 119.8, 121, .3) * 0; X = lerp(X, -.285, a5) + go * .55 * 0 - go * 1.1 * 0; X = lerp(X, Half > 1.3 ? 3 : 1.3, go * go); float mv = (1 - a1) + during(t, 118.6, 119.6, .2) + during(t, 123.2, 124.6, .2) + step(.001, go); float hi = max(during(t, 119.8, 120.8, .3), max(during(t, 121.6, 122.8, .3), during(t, 122.8, 123.3, .2))), wv = during(t, 125.5, 128, .3);
        float f = t < 118.6 ? 1 : t < 123.2 ? -1 : go > 0 ? 1 : t < 124.4 ? 1 : -1; float2 arm = lerp(float2(.030, -.012), float2(.026, .030), hi); arm = lerp(arm, float2(.020 + .010 * sin(t * 12), .040), wv); kid(c, p, float2(X, gy + .002 + .012 * abs(sin(t * 6)) * wv), 1.12, f, t * 10, saturate(mv), arm, float3(.85, .12, .10), float3(.10, .14, .30), float3(.95, .72, .12), lt2);
    }
    // Winter: ball upon ball a snowman, then eyes, a carrot, a scarf and a hat.
    [branch] if (t > 116 && t < 149 && abs(p.x + .60) < .56 && p.y < .15) {
        float melt = ss(144.5, 149, t); float2 o = float2(-.56, gy - .012 - .10 * melt); float a1 = ss(117, 118.4, t), a2 = ss(119, 120.4, t), a3 = ss(121, 122.2, t), a4 = ss(123, 123.6, t), a5 = ss(124.4, 125, t);
        float2 b1 = o + float2(-.5 * (1 - a1), .060), b2 = o + float2(0, .150 + .2 * (1 - a2)), b3 = o + float2(0, .222 + .2 * (1 - a3)); float2 L2 = normalize(float2(-.6, .8));
        [loop] for (int n = 0; n < 3; n++) { float2 e = p - (n == 0 ? b1 : n == 1 ? b2 : b3); float r = n == 0 ? .072 : n == 1 ? .054 : .040, on = n == 0 ? step(.001, a1) : n == 1 ? step(.001, a2) : step(.001, a3); float l = saturate(.5 + dot(e / r, L2) * .5); c = lerp(c, (Air * 1.5 + Sun * .85 * l) * (1 - .0), cut(length(e) - r, W) * on); }
        c = lerp(c, .012, (cut(length(p - b3 - float2(-.006, .010)) - .0048, W) + cut(length(p - b3 - float2(.018, .010)) - .0048, W) + cut(length(p - b2 - float2(.012, .014)) - .0045, W) + cut(length(p - b2 - float2(.014, -.012)) - .0045, W)) * a4); { float2 e = p - b3 - float2(.010, -.002); c = lerp(c, float3(.95, .36, .04), cut(max(abs(e.y) - .0065 * (1 - e.x / .040), max(-e.x, e.x - .040)), W) * a4); }
        c = lerp(c, float3(.72, .045, .040) * lt2 * 1.3, cut(min(box(p - o - float2(0, .190), float2(.032, .0085)) - .003, seg(p, o + float2(.022, .186), o + float2(.034 + .008 * sin(t * 2), .140)).x - .0085), W) * a5); c = lerp(c, float3(.020, .018, .024), cut(min(box(p - b3 - float2(0, .036), float2(.040, .0040)), box(p - b3 - float2(0, .058), float2(.025, .021))), W) * a5);
        c = lerp(c, float3(.075, .040, .022), (cut(seg(p, b2 + float2(-.045, .010), b2 + float2(-.105, .050)).x - .0035, W) + cut(seg(p, b2 + float2(.045, .010), b2 + float2(.100, .040 + .020 * sin(t * 3) * during(t, 126, 129, .3))).x - .0035, W)) * a4);
    }

    // What falls: petals, leaves, snow. And fireflies on a summer evening.
    int2 w = those(FALLS, p.x);
    [loop] for (int n = w.x; n < w.y; n++) {
        float4 L = K[n]; float2 e = p - L.xy; [branch] if (dot(e, e) > .0006) continue;
        e = turn(e, L.z) / float2(.0135, .0135 * (.35 + .65 * abs(cos(L.z * 1.7))));
        float3 col = Autumn > .5 ? lerp(float3(.90, .17, .020), float3(1.0, .52, .05), frac(L.w * .01)) : float3(1.0, .66, .74);
        c = lerp(c, col * (Air + Sun * .95), ss(1.1, .6, length(e)) * floor(L.w * .01) * .01);
    }
    [branch] if (Winter > .02) [loop] for (int l = 0; l < 3; l++) {
        float2 f = float2(p.x + .05 * sin(T * .6 + p.y * 4 + l) + T * (.03 + .01 * l), p.y + T * (.075 + .03 * l)) * (12 - 3 * l) + l * 5.3, id = floor(f), e = f - id - .2 - .6 * h22(id);
        c = lerp(c, 1.0 * (Air + Sun * .7) * 1.2, Winter * ss(.16, .05, length(e)) * step(.52, h21(id)) * .85);
    }
    [branch] if (Dusk > .02) [loop] for (int f = 0; f < (int)Glows; f++) {
        float2 e = p - Glow(f).xy; float e2 = dot(e, e); [branch] if (e2 > .008) continue;
        c += Dusk * Glow(f).z * (exp(-e2 * 9000) * 2.2 + exp(-e2 * 900) * .25) * float3(.85, 1.0, .25);
    }
    return float4(c * .94, 1);
}
#include "frame.hlsli"
