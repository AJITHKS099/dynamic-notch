// The dragon's night, in two and a half minutes: it comes in across the moon, winds itself up and breathes fire; hunts the
// burning pearl through the clouds; rides a thunderstorm; skims a lake at dawn; and meets a red one of its own kind.
#define SPP 2
#define SOFT float2(.34, .12)
#define BACK
#include "common.hlsli"

static const int N = 46;
static const float LONG = 4.3, R = .200, LAKE = -.235; // its length, the radius of its coil, the height of the lake
#define t K[0].x
#define PARTS 5
#define Act PLACE // 0 the moon, 1 the pearl, 2 the storm, 3 the lake, 4 the other one
#define u0 K[0].z         // seconds since the act began
#define Flash K[0].w
#define Lamp K[1].xyz     // the light that falls on it, and what the sky adds
#define Sky K[2].xyz
#define Pearl K[3].xy
#define Dark K[3].w
// Each of the two: 60 numbers.
static int Who = 0;
#define Head K[4 + Who * 60].xyz  // where its head is, where it looks, what is up for it
#define Fire K[4 + Who * 60].w
#define Ahead K[5 + Who * 60].xyz
#define Jaw K[5 + Who * 60].w
#define Crown K[6 + Who * 60].xyz
#define Breath K[6 + Who * 60].w
#define JADE K[7 + Who * 60].xyz
#define Since K[8 + Who * 60].x
#define Until K[8 + Who * 60].y
#define Part(g) K[9 + Who * 60 + (g)]
#define Spine(i) K[17 + Who * 60 + (i)].xyz
#define Spark(n) K[124 + (n)]
#define Cut(n) K[133 + (n)].x
#define Cuts K[141].x
#define Bolt(n) K[142 + (n)]
#define Far(n) K[152 + (n)].xy
// Worked out once for a pixel: which parts of the two are near, their breath, clouds behind and in front.
static uint Close[2] = { 0, 0 };
static float4 Blow[2] = { float4(0, 0, 0, 1), float4(0, 0, 0, 1) }, Mist = 0, Cloud = 0;
static float Bands = 0, Spots = 0;

float thick(float u) { return .058 * lerp(.66, 1, ss(0, .16, u)) * (1 - .88 * pow(saturate((u - .30) / .70), 1.35)); }

static const float3 GOLD = float3(.95, .55, .12), EMBER = float3(1.0, .20, .025), MOON = float3(.95, .88, .70);

float3 lit(float3 col, float3 n, float3 at, float shine) {
    float3 m = normalize(Act == 3 ? float3(.72, .42, .45) : float3(-.35, .80, .45));
    float3 c = col * (Sky * (.7 + .6 * n.y) + Lamp * 1.05 * saturate(dot(n, m)));
    c += Lamp * shine * pow(saturate(dot(n, normalize(float3(-.20, .62, .76)))), 14);
    if (Act == 1) { float3 g = float3(Pearl, .1) - at; float q = length(g); c += (col + .04) * float3(2.6, 1.2, .35) * saturate(dot(n, g / q) * .8 + .25) / (1 + 16 * q * q); }
    // Fire light from in front of its mouth.
    float3 f = Head + Ahead * .42 - at;
    float l = length(f);
    c += (col + .05) * (Who ? float3(.35, 1.1, 3.4) : float3(3.6, 1.25, .25)) * Fire * saturate(dot(n, f / l) * .8 + .25) / (1 + 9 * l * l) * (.85 + .25 * n1(T * 21));
    return c + col * float3(.10, .20, .42) * pow(1 - saturate(n.z), 2) * 1.2;
}

// A tuft of mane or a tongue of flame: bent, pointed, from `a` along `d`.
float lock_(float2 p, float2 a, float2 d, float w, float bend) {
    float l = length(d);
    float2 x = d / l, q = p - a;
    float u = dot(q, x) / l, v = dot(q, float2(-x.y, x.x)) - bend * l * u * u;
    return max(abs(v) - w * (1 - u) * (.55 + .9 * saturate(u * 3)), max(-u, u - 1) * l);
}

// The head from the side: x forward, y up, the neck comes in at 0. Colour and cover.
float4 face(float2 q, float3 at, float px) {
    float4 o = 0;
    if (abs(q.x) > .36 || abs(q.y) > .30) return o;
    float wav = sin(T * 5.2);
    // Mane, streaming back.
    [loop] for (int i = 0; i < 7; i++) {
        float a = lerp(2.05, 4.10, i / 6.) + .07 * sin(T * 4.3 + i * 1.7);
        float d = lock_(q, float2(.005, .006), float2(cos(a), sin(a)) * (.135 + .035 * (i & 1)), .020, .30 * sin(T * 3.7 - i));
        o = lay(o, lit(lerp(EMBER, GOLD, (i & 1) * .55) * .85, normalize(float3(cos(a), sin(a), .8)), at, .1), cut(d, px));
    }
    // Horns like a stag's.
    float h = min(lock_(q, float2(.012, .040), float2(-.165, .100), .0125, -.35), lock_(q, float2(-.050, .088), float2(-.020, .075), .0090, .2));
    o = lay(o, lit(float3(.80, .62, .36), normalize(float3(-.3, .8, .5)), at, .3), cut(h, px));
    // The lower jaw swings down.
    float2 j = turn(q - float2(.020, -.020), Jaw * .62);
    float low = max(seg(j, float2(0, -.006), float2(.115, .004)).x - lerp(.024, .011, saturate(j.x / .115)), j.y - .012);
    if (Jaw > .2) {
        // The throat, glowing.
        float2 m = turn(q - float2(.020, -.014), Jaw * .31);
        float gap = max(abs(m.y) - m.x * Jaw * .33, max(-m.x, m.x - .11));
        o = lay(o, float3(.10, .005, .004) + float3(4.5, 1.5, .25) * (Fire + .8 * Breath) * ss(.12, .0, m.x), cut(gap, px));
    }
    o = lay(o, lit(lerp(JADE * 1.1, GOLD * .7, ss(.0, -.018, j.y)), normalize(float3(0, j.y * 30, .7)), at, .2), cut(low, px));
    float teeth = max(abs(frac(j.x * 42) - .5) * .024 - (.020 - j.y) * .55, max(j.y - .022, max(.010 - j.y, max(.050 - j.x, j.x - .112))));
    o = lay(o, MOON * .8, cut(teeth, px) * step(.3, Jaw));
    // Skull, brow and a long snout with a curled nose.
    float top = smin(length((q - float2(.008, .014)) / float2(1.15, 1)) - .047, seg(q, float2(.030, .010), float2(.118, .006)).x - lerp(.032, .021, saturate(q.x / .12)), .030);
    top = smin(top, length(q - float2(.128, .022)) - .0185, .014);
    top = max(top, -(q.y + .016 + .10 * max(.035 - q.x, 0) * -1));
    float3 n = normalize(float3(q.x * 4 - .2, (q.y - .004) * 26, .8));
    float3 col = lerp(JADE * 1.25, GOLD * .75, ss(.020, .034, q.y - .1 * abs(q.x - .05)) * step(.02, q.x) * .7);
    o = lay(o, lit(col, n, at, .5), cut(top, px));
    // Brow, and an eye that burns.
    o = lay(o, lit(GOLD, float3(0, .8, .6), at, .6), cut(seg(q, float2(.012, .046), float2(.064, .034)).x - .0085, px));
    float e = length((q - float2(.046, .022)) * float2(1, 1.3));
    o.rgb = lerp(o.rgb, float3(4.5, 2.1, .30) * (1 + 1.5 * (Breath + Fire)), cut(e - .0095, px));
    o.rgb += float3(1.4, .5, .06) * exp(-e * e * 1800) * o.a * .8;
    return o;
}

// A leg with three claws.
void leg(inout float4 o, inout float z, float2 p, int i, float side, float beat, float px) {
    float3 a = Spine(i), tn = normalize(Spine(i - 1) - Spine(i + 1));
    [branch] if (length(p - a.xy) > .24) return;
    float2 f = normalize(tn.xy + 1e-4), dn = float2(f.y, -f.x);
    dn *= dn.y > 0 ? -1 : 1;
    float2 knee = a.xy + dn * .078 + f * (-.030 + .030 * sin(beat)) * side, foot = knee + dn * .040 + f * (.055 + .022 * sin(beat + 1)) * 1;
    float d = min(seg(p, a.xy + dn * .02, knee).x - .0185, seg(p, knee, foot).x - .0120);
    float claw = 9;
    [loop] for (int c = -1; c <= 1; c++) claw = min(claw, seg(p, foot, foot + f * (.034 - .008 * abs(c)) + dn * (.012 + .014 * c)).x - .0048);
    float front = a.z + .03 * side;
    if (min(d, claw) < px && front > z) {
        float3 col = d < claw ? lit(JADE * (side > 0 ? 1 : .55), normalize(float3(dn * .2 + float2(-.2, .5), .7)), a, .15) : GOLD * .8;
        float k = cut(min(d, claw), px);
        o = lay(o, col, k);
        if (k > .5) z = front;
    }
}

float4 beast(float2 p) {
    float4 o = 0;
    float z = -9;
    const float px = W * 1.15;
    // The nearest piece of its body at this point.
    float best = -9, bu = 0, bh = 0;
    int bi = -1;
    float rim = 9; int ri = 0; float ru = 0;
    [loop] for (int g_ = 0; g_ < 8; g_++) [branch] if (Close[Who] & (1u << g_)) [loop] for (int i = g_ * 6; i < min(g_ * 6 + 6, N); i++) {
        float2 s = seg(p, Spine(i).xy, Spine(i + 1).xy);
        float u = (i + s.y) / N, r = thick(u), zc = lerp(Spine(i).z, Spine(i + 1).z, s.y);
        r *= 1 + .25 * zc;
        if (s.x < r + px) {
            float front = zc + sqrt(max(r * r - s.x * s.x, 0));
            if (front > best) { best = front; bi = i; bu = u; bh = s.y; }
        }
        // The crest along its back stands out beyond the body.
        float crest = .034 * (1 - .6 * u) * (.35 + .65 * frac(-u * 46));
        if (s.x < r + crest + px) {
            float3 tn = normalize(Spine(i) - Spine(i + 1));
            float2 up = float2(0, 1) - tn.xy * tn.y, q = p - lerp(Spine(i).xy, Spine(i + 1).xy, s.y);
            if (dot(q, up) > .62 * s.x * length(up) + .25 * s.x && zc > z) { rim = s.x - r - crest; z = zc; ru = u; ri = i; }
        }
    }
    if (rim < px && z > best - .03) o = lay(o, lit(lerp(EMBER, GOLD, .25 + .3 * sin(ru * 90)), normalize(float3(-.2, .8, .5)), float3(p, z), .1), cut(rim, px));
    if (bi >= 0) {
        float3 c0 = lerp(Spine(bi), Spine(bi + 1), bh), tn = normalize(Spine(bi) - Spine(bi + 1));
        float r = thick(bu) * (1 + .25 * c0.z);
        float2 e = (p - c0.xy) / r;
        float l = length(e);
        float3 n = float3(e, sqrt(saturate(1 - l * l)));
        float3 up = normalize(float3(0, 1, .25) - tn * dot(float3(0, 1, .25), tn));
        float d = dot(n, up), s = bu * LONG, side = dot(n, cross(up, tn));
        // Scales above, in rows that overlap; broad golden plates below.
        float a = atan2(side, d);
        float2 g = float2(s * 27, a * 2.6);
        g.x += .5 * fmod(abs(floor(g.y)), 2);
        float2 f = frac(g) - .5;
        float scale = ss(.56, .30, length(f * float2(.9, 1) - float2(-.14, 0)));
        float3 col = lerp(JADE * .45, lerp(JADE * 1.5, float3(.10, .42, .16), .5 * n1(s * 5)), scale);
        col = lerp(col, GOLD * .9 * (.55 + .5 * ss(.1, .35, abs(frac(s * 21) - .5))), ss(-.30, -.48, d));
        col = lerp(col, EMBER * .8, ss(.93, .98, d));
        float3 c = lit(col, n, c0, .42 * scale + .1);
        // Coils throw shadows on what lies under them.
        float shade = 1;
        c *= .55 + .45 * ss(-R * 1.1, R * .4, c0.z) * shade;
        c += float3(2.2, .55, .08) * (Breath * 1.1 + Fire * .6) * exp(-sq((bu * LONG - .16 - .55 * (1 - Breath) * (1 - Fire)) / .15)) * saturate(.2 - d) * .8;
        float k = cut((l - 1) * r, px);
        o = lay(o, c, k);
        z = best;
    } else z = -9;
    float beat = T * 2.2;
    leg(o, z, p, 8, 1, beat, px);
    leg(o, z, p, 25, 1, beat + 2, px);
    // Its tail ends in a flame.
    float3 te = Spine(N), tt = normalize(Spine(N - 3) - Spine(N));
    [branch] if (length(p - te.xy) < .20) [loop] for (int m = -1; m <= 1; m++) {
        float d = lock_(p, te.xy + tt.xy * .03, turn(-normalize(tt.xy + 1e-4), m * .42 + .15 * sin(T * 3 + m)) * (.120 - .03 * abs(m)), .020, .35 * sin(T * 3.4));
        o = lay(o, lit(lerp(EMBER, GOLD, .5 - .5 * m * m), float3(0, .6, .8), te, .1), cut(d, px) * step(z - .02, te.z + .05));
    }
    // The head, nearest of all.
    // Seen from the side; when it turns it is foreshortened, and rolls over in the middle of the turn.
    float2 e1 = normalize(Ahead.xy + 1e-4), e2 = float2(-e1.y, e1.x) * (e1.x < 0 ? -1 : 1);
    float2 q = float2(dot(p - Head.xy, e1) / max(length(Ahead.xy), .45), dot(p - Head.xy, e2) / clamp(abs(e1.x) * 2, .45, 1));
    [branch] if (length(p - Head.xy) > .62) return o;
    float4 h = face(q / 1.30, Head, px / 1.30);
    o = float4(lerp(o.rgb, h.rgb, h.a), max(o.a, h.a));
    // Whiskers.
    [loop] for (int w = 0; w < 2; w++) {
        float2 m = float2(q.x - .155, q.y + .004);
        float u = saturate((.02 - m.x) / (.24 + .05 * w));
        float y = -.030 * w + (w ? -.06 : .055) * u + .045 * sin(u * 6 - T * 4.4 + w * 2) * u;
        o = lay(o, GOLD * (.8 + 1.2 * Fire), ss(px * 1.1, 0, abs(m.y - y)) * step(.0, .02 - m.x) * step(.02 - m.x, .24 + .05 * w) * (1 - u * .6) * .9);
    }
    return o;
}

// What comes out of its mouth: red and gold, or blue and white. The light it adds, and how much it leaves of what is behind.
float4 breathe(float2 p) {
    if (Fire + Breath <= 0 || Act == 2) return float4(0, 0, 0, 1);
    float2 mouth = Head.xy + Ahead.xy * .175 - Crown.xy * .020, ax = normalize(Ahead.xy), q = p - mouth, f = float2(dot(q, ax), dot(q, float2(-ax.y, ax.x)));
    float size = Act == 4 ? 1.55 : 1, left_ = 1;
    float3 c = 0;
    f *= size;
    [branch] if (f.x > 0 && f.x < 1.7 && abs(f.y) < .75) {
        float front = saturate(Since / .55) * 1.35, back = saturate(-Until / .6) * 1.4, u = f.x, tt = T * 3.1;
        float n = fbm(float2(f.x * 3.6 - tt * 1.25, f.y * 6.5 + sin(f.x * 6 - T * 7) * .35), 4), n_ = n2(float2(f.x * 10 - tt * 3.0, f.y * 15));
        f.y += (n - .5) * .22 * saturate(u * 1.6) - .07 * u * u;
        float wide = .020 + .330 * pow(saturate(u), .74) * (1 - .30 * u), v = abs(f.y) / max(wide, .001);
        float body = saturate((1 - v) * 1.05 + (n - .48) * 2.9 * (.22 + u) - ss(.62, 1.12, u) * .9 + (n_ - .5) * .35);
        body *= ss(front, front - .18, u) * ss(back - .2, back, u + .001) * saturate(Fire * 3);
        float hot = body * (1.18 - .62 * u);
        c = Who ? float3(.95 * hot * hot * hot, 2.3 * hot * hot, 4.4 * hot) : float3(4.3 * hot, 2.05 * hot * hot, .80 * hot * hot * hot * hot);
        left_ = 1 - .88 * ss(.06, .5, body);
        // Smoke where it ends.
        float sm = .5 * ss(.45, .8, fbm(float2(f.x * 3 - T * 1.1, f.y * 4 - T * .5), 3)) * ss(.55, 1.0, u) * ss(1.6, .8, v) * Fire;
        c = lerp(c, float3(.075, .045, .045), sm); left_ *= 1 - sm;
    }
    // Light on everything near.
    float2 m = q - ax * .42 / size;
    c += Fire * (Who ? float3(.10, .36, 1.15) : float3(1.15, .36, .06)) * .20 * exp(-dot(m, m) * 7) * (.9 + .2 * n1(T * 17));
    // Air drawn in, glowing.
    [branch] if (Breath > 0) {
        float2 g = q - ax * .05;
        c += Breath * float3(2.6, .85, .14) * exp(-dot(g, g) * 260);
        [loop] for (int j = 0; j < 7; j++) {
            float life = frac(T * 1.7 + j / 7.), a2 = (h11(j + 2.2) - .5) * 1.7;
            float2 e = g - turn(ax, a2) * .30 * (1 - life);
            c += Breath * exp(-dot(e, e) * 9000) * life * float3(2.2, .9, .2);
        }
    }
    return float4(c, left_);
}

// From the middle of the moon.
float2 moon(float2 p) { return p - (Act == 4 ? float2(0, .01) : Act == 1 ? float2(.66, .30) : float2(-.10, .09)); }

float3 heaven(float2 p) {
    float3 c; float2 m; float d;
    if (Act == 2) {
        return Back.rgb;
    }
    if (Act == 3) {
        // Dawn over the lake, hills like ink, one above the other, a pagoda on the nearest.
        c = lerp(float3(.60, .245, .135), lerp(float3(.30, .115, .165), float3(.055, .060, .140), ss(.10, .50, p.y)), ss(-.16, .16, p.y));
        float2 s = p - float2(.42, -.02 + .004 * u0);
        c += float3(1.3, .50, .18) * .40 * exp(-length(s) * 3.6) + cut(length(s) - .075, W) * float3(2.6, 1.3, .55);
        [loop] for (int i = 0; i < 4; i++) {
            float x = p.x * (1.2 + .35 * i) + t * .010 * (i + 1) + i * 3.7, pk = pow(abs(sin(x * 1.9)), .6) * .55 + n1(x * 3.1) * .45;
            float top = -.19 + (.40 - .085 * i) * pk * pk + .008 * n1(x * 45);
            float3 h = lerp(float3(.34, .145, .155), float3(.045, .035, .070), i / 3.);
            h = lerp(h, float3(.66, .32, .20), .62 * ss(top - .01, top - .18, p.y) * (1 - i * .15));
            c = lerp(c, h, cut(p.y - top, W * 1.4));
        }
        float2 q = p - float2(-.52 - .0105 * (u0 - 13), -.150);
        // Three roofs, one above the other, their corners turned up; a lamp on every floor.
        [loop] for (int f = 0; f < 3; f++) {
            float y = q.y - .078 * f, w = .078 - .017 * f, ax = abs(q.x);
            float wall = max(ax - w * .60, abs(y - .020) - .024), roof = max(y - .066 + .34 * ax - 2.6 * ax * ax * step(w * .5, ax), max(.040 + 1.9 * sq(ax - w * .4) * step(w * .4, ax) - y, ax - w * 1.22));
            c = lerp(c, float3(.085, .032, .036), cut(wall, W));
            c = lerp(c, float3(1.5, .72, .22), cut(max(abs(ax - .016 + .002 * f) - .0075, abs(y - .020) - .011), W));
            c = lerp(c, float3(.026, .018, .036), cut(roof, W));
        }
        c = lerp(c, float3(.026, .018, .036), cut(max(abs(q.x) - .0038, abs(q.y - .245) - .026), W));
        return c;
    }
    // Night over a land of steep hills, the moon low and large.
    c = lerp(float3(.014, .021, .054), float3(.003, .005, .017), ss(-.2, .5, p.y));
    if (Act == 1) c = lerp(float3(.060, .030, .070), float3(.006, .007, .026), ss(-.35, .4, p.y));
    if (Act == 4) c = lerp(float3(.045, .020, .050), float3(.010, .006, .022), ss(-.3, .5, p.y));
    c += stars(p * 12 + 4, .20, .070) * float3(.9, .95, 1.1) * .9;
    m = moon(p); float big = Act == 1 ? .085 : .285;
    d = length(m);
    float3 tone = Act == 4 ? float3(.95, .36, .22) : MOON * float3(.72, .66, .55);
    float3 face_ = tone * (1 - .36 * ss(.40, .62, Spots) - .12 * ss(.1, .28, d)) * (Act == 4 ? .62 : 1);
    c = lerp(c, face_, cut(d - big, W * 1.3));
    c += tone * .13 * exp(-max(d - big, 0) * 5.5) * step(big, d);
    // Bands of cloud across it.
    c = lerp(c, lerp(float3(.030, .038, .080), tone * .46, ss(.55, .1, d)), Bands * .60);
    if (Act != 1) [loop] for (int i = 0; i < 2; i++) {
        float x = p.x * (1.5 + i * .5) + T * .004 * (i + 1) + i * 4.7;
        float peak = pow(abs(sin(x * 2.1)), .55) * .5 + n1(x * 3.3) * .5;
        float top = -.44 + (.30 - .08 * i) * peak * peak + .010 * n1(x * 50);
        float3 h = lerp(float3(.030, .042, .085), float3(.008, .012, .030), i);
        h += MOON * .06 * exp(-sq((p.y - top) / .02)) + Fire * float3(.55, .17, .035) * exp(-dot(p - Head.xy - Ahead.xy * .5, p - Head.xy - Ahead.xy * .5) * 2.2) * .5;
        h = lerp(h, float3(.055, .070, .125), .75 * ss(top - .01, -.56, p.y));
        c = lerp(c, h, cut(p.y - top, W * 1.4));
    }
    return c;
}

float4 back(float2 p) {
    Mist = Cloud = 0; Spots = Bands = 0;
    [loop] for (int w = 0; w < (Act == 4 ? 2 : 1); w++) {
        Who = w; uint near_ = 0;
        // In the lake the other side of it is seen, and trembles.
        float2 at = p; float room = W;
        if (Act == 3 && p.y < LAKE) { room += .01 + .2 * (LAKE - p.y); at.y = LAKE + (LAKE - p.y) * 1.35; }
        [loop] for (int g = 0; g < 8; g++) { float2 d = abs(at - Part(g).xy) - Part(g).zw - room; if (max(d.x, d.y) < 0) near_ |= 1u << g; }
        Close[w] = near_; Blow[w] = breathe(p);
    }
    Who = 0;
    float4 c = 0;
    if (Act == 2) {
        // Storm: clouds like mountains, lit from within; and others in front, which it dives into.
        c.rgb = lerp(float3(.020, .024, .042), float3(.005, .006, .014), ss(-.3, .5, p.y));
        float2 g = float2(p.x * 1.4 - t * .07, p.y * 2.3), f = g + .8 * n2(g * 1.3 + t * .03);
        float n = fbm(f, 4), l = saturate(.35 + (n - fbm(f + float2(-.10, .28), 3)) * 3.4);
        c.rgb = lerp(c.rgb, lerp(float3(.010, .013, .026), float3(.085, .100, .145), l), ss(.34, .70, n));
        c.rgb += Flash * float3(.60, .68, 1.0) * (.16 + 1.2 * l * exp(-sq((p.x - Bolt(0).x) * 1.8)));
        g = float2(p.x * 1.7 - t * .20, p.y * 2.9 + 3); n = fbm(g, 4);
        Cloud = float4(lerp(float3(.012, .015, .028), float3(.095, .11, .155), saturate(.35 + (n - fbm(g + float2(-.1, .3), 3)) * 3.4)) + Flash * .30 * n, ss(.50, .72, n) * .90);
    } else if (Act != 3) {
        // Spots on the moon, and bands of cloud across it.
        float2 m = moon(p), w = float2(p.x * 1.5 - T * (Act == 1 ? .30 : .020), p.y * 6.5);
        [branch] if (length(m) < .32) Spots = fbm(m * 7 + 5, 3);
        Bands = ss(.50, .78, fbm(w + .5 * n2(w * 2), 3));
    }
    // Low clouds in front, warm from the fire.
    if (Act != 3 && p.y < -.14) {
        float2 v = float2(p.x * 1.9 + T * (Act == 1 ? .42 : Act == 2 ? .16 : .045), p.y * 4.2);
        float mist = fbm(v, 4), up = fbm(v + float2(.10, -.55), 3);
        Mist = float4(lerp(float3(.040, .052, .105), Lamp * .30, saturate(.35 + (mist - up) * 3)) + (Act == 0 ? Fire : 0) * float3(1.3, .42, .08) * exp(-sq((p.x - .48) * 1.7)) * saturate(.35 + (mist - up) * 2.5), ss(.34, .70, mist + .95 * (-.30 - p.y)) * ss(-.16, -.36, p.y) * .88);
    }
    return c;
}

float4 paint(float2 p, float k) {
    // On the lake, what is above the water is seen again in it.
    bool wet = Act == 3 && p.y < LAKE;
    float2 o = p; float deep = 0;
    if (wet) { deep = LAKE - p.y; p.y = LAKE + deep * 1.35; p.x += (n2(float2(p.x * 7 + t * .3, deep * 60 - t)) - .5) * (.010 + .20 * deep); }
    float3 c = heaven(p);

    // When it has gone, another one, very far away, swims across the moon.
    if (Act == 0 && t > 29 && t < 38 && abs(p.y - .135) < .09) {
        float far = length((p - Far(0) - float2(-.012, .007)) * float2(.75, 1.2)) - .0125;
        [loop] for (int f = 0; f < 13; f++) far = min(far, seg(p, Far(f), Far(f + 1)).x - .0100 * (1 - f / 14.));
        c = lerp(c, float3(.010, .013, .032), cut(far, W));
    }
    // The burning pearl.
    if (Act == 1) {
        float2 e = p - Pearl; float l = length(e);
        float a = atan2(e.y, e.x), lick = .5 + .5 * sin(a * 7 + t * 9) * sin(a * 3 - t * 5);
        c += float3(1.5, .55, .10) * (.30 * exp(-l * 7) + .9 * exp(-max(l - .030, 0) * (34 - 14 * lick)));
        [loop] for (int n = 0; n < 9; n++) { float2 v = p - Spark(n).xy; c += exp(-dot(v, v) * 5200) * Spark(n).z * float3(2.2, .9, .2); }
        c = lerp(c, lerp(float3(3.2, 2.2, .9), float3(1.6, .6, .12), ss(.3, 1, length(e - float2(-.008, .010)) / .034)), cut(l - .034, W));
    }
    // Lightning in the open.
    [branch] if (Flash > .05) {
        float d = 9;
        [loop] for (int n = 0; n < 9; n++) { d = min(d, seg(p, Bolt(n).xy, Bolt(n + 1).xy).x); if (n == 2 || n == 5) d = min(d, seg(p, Bolt(n + 1).xy, Bolt(n + 1).zw).x + .002); }
        c += Flash * float3(.75, .82, 1.0) * (exp(-d * 250) * 5 + exp(-d * 22) * .5);
    }

    float4 s = beast(p);
    c = lerp(c, s.rgb, s.a) * Blow[0].a + Blow[0].rgb;
    if (Act == 4) {
        Who = 1; s = beast(p); Who = 0;
        c = lerp(c, s.rgb, s.a) * Blow[1].a + Blow[1].rgb;
        // Where both breaths meet, a ring of light.
        float r = during(u0, 18.2, 21.5, .5), l = length(p - float2(0, .01));
        c += r * (float3(1.3, .8, 1.3) * (exp(-l * 9) * .9 + .6 * exp(-sq((l - .10 - .03 * sin(u0 * 9)) / .018))));
    }
    if (Act == 3 && !wet) [loop] for (int n = 0; n < (int)Cuts; n++) {
        float2 e = o - float2(Cut(n), LAKE);
        float fan = exp(-sq(e.x / (.030 + .55 * max(e.y, 0)))) * ss(.15, .0, e.y);
        c = lerp(c, float3(1.0, .68, .55), fan * ss(.42, .80, n2(float2(e.x * 46, e.y * 30 - t * 5))) * .85);
    }
    if (wet) {
        c = c * float3(.62, .60, .66) + float3(.010, .010, .022) + float3(1.3, .55, .22) * .30 * exp(-sq((o.x - .42) * 5)) * ss(.45, .9, n2(float2(o.x * 16, o.y * 70 + t * 2)));
        [loop] for (int n = 0; n < (int)Cuts; n++) {
            float2 e = o - float2(Cut(n), LAKE); c += float3(1.0, .66, .52) * exp(-sq(e.y / .020)) * ss(.16, .0, abs(e.x)) * (.35 + .9 * n2(float2(o.x * 40, t * 6)));
        }
        // Where its belly nearly touches, the water opens.
        float2 w = o - float2(Head.x - .25, LAKE); c += exp(-sq(w.y / .012)) * ss(.9, .1, abs(w.x)) * ss(.5, .8, n2(float2(o.x * 30 - t * 3, 2))) * float3(.9, .55, .40) * .6 * ss(.12, .0, Head.y + .045);
    }
    c = lerp(c, Mist.rgb, Mist.a);
    if (Act == 2) {
        // It dives in and out of the clouds; rain.
        c = lerp(c, Cloud.rgb, Cloud.a);
        float2 r = turn(p, .30) * float2(30, 2.0); r.y += T * 6 + h11(floor(r.x)) * 9;
        c += step(.62, h21(floor(r))) * ss(.24, .0, abs(frac(r.x) - .5)) * ss(.5, .0, abs(frac(r.y) - .5)) * (float3(.075, .085, .115) + Flash * .3);
    }
    return float4(c * Dark, 1);
}
#include "frame.hlsli"
