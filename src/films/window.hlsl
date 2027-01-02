// A night on the window sill, two and a half minutes: rain and thunder, a cat that follows the drops with its paw, a moth
// at the lamp, the moon after the rain, a bird outside, a visitor, sleep, snow in the morning.
#define SPP 2
#define SOFT float2(.32, .11)
#include "common.hlsli"

static const float SILL = -.300;
static float t;
#define Wet K[0].y        // rain until the sky clears; then snow, and a grey-rose morning
#define Snow K[0].z
#define Dawn K[0].w
#define Clear K[1].x
#define RainNow K[1].y
#define Flash K[1].z
#define Asleep K[1].w
#define CamNow K[2]       // where it looks, and how near
#define Look K[3].x       // the cat: where it looks, its ear, its paw at the glass
#define Ear K[3].y
#define Reach K[3].z
#define Pat K[3].w
#define TailEnd K[4]      // the root and the tip of the last part of its tail
#define Candle K[5].x
#define Gut K[5].y
#define Moth K[5].z
#define Steam K[5].w
#define MothAt K[6].xy
#define MothWide K[6].z
#define Bird K[7]         // where, which way it looks, how far its wings are out
#define BirdOn K[8].x
#define BirdWing K[8].y
#define Guest K[9]        // the other cat: x, lying down, legs, mirrored
#define GuestOn K[8].z
#define GuestFeet K[10]
#define GuestTail K[11].xy
#define Car(j) K[12 + (j)]
#define Dream(j) K[20 + (j)]

// The city out of focus: every light a soft disc. `sharp` 1 is what a drop shows: smaller and clearer.
float3 city(float2 p, float sharp, float flash) {
    float3 c = lerp(float3(.020, .018, .046), float3(.006, .008, .026), ss(-.3, .5, p.y)) + flash * float3(.30, .34, .48) * ss(-.3, .5, p.y);
    c = lerp(c, lerp(float3(.42, .235, .215), float3(.10, .14, .26), ss(-.25, .4, p.y)), Dawn);
    c += Clear * stars(p * 12, .25, .07) * ss(.0, .25, p.y) * .9;
    float2 mo = p - float2(.02 + .0035 * (t - 75), .28); c += Clear * (ss(.060, .052, length(mo)) * float3(1.0, .95, .80) + float3(.22, .25, .34) * .45 * exp(-length(mo) * 6));
    // Towers, darker than the sky, with lit floors.
    float x = p.x * 3.1, i = floor(x), top = .02 + .36 * h11(i + 7);
    float blur = lerp(.040, .012, sharp);
    c = lerp(c, lerp(float3(.008, .009, .022), float3(.105, .085, .115), Dawn) + flash * .03, ss(blur, -blur, p.y - top) * ss(0, .14, min(frac(x), 1 - frac(x)) + .07));
    [loop] for (int l = 0; l < 3; l++) {
        float cell = .185 + .075 * l;
        float2 g = p / cell + float2(l * 3.7, l * 1.9), n = floor(g);
        // A light keeps to the middle of its cell, so that only the four nearest cells reach here.
        float2 side = step(.5, g - n) * 2 - 1;
        [loop] for (int q_ = 0; q_ < 4; q_++) {
            float2 id = n + side * float2(q_ & 1, q_ >> 1), r = h22(id + l * 17.3);
            float on = step(.56 + .34 * Dawn + .10 * ss(70, 100, t), h21(id + l * 5.1)) * ss(.46, .00, (id.y + .5 - l * 1.9) * cell - .10) * step(-.44, (id.y + .5 - l * 1.9) * cell);
            if (on <= 0) continue;
            float2 d = (g - id - .25 - .5 * r) * cell;
            float size = lerp(.030 + .036 * r.x * r.x + .008 * l, .013, sharp), h = h21(id + 9.4);
            float3 hue = h < .46 ? float3(1.0, .52, .16) : h < .66 ? float3(1.0, .82, .58) : h < .78 ? float3(.95, .12, .16) : h < .90 ? float3(.16, .55, 1.0) : float3(.10, .85, .62);
            float q = length(d), disc = ss(size, size * .82, q) * (.55 + .45 * ss(size * .5, size, q));
            c += hue * disc * on * (.16 + .34 * r.y * r.y) * (h > .9 ? .6 + .4 * sin(T * 2 + r.x * 9) : 1) * (1 + sharp * 1.6);
        }
    }
    // Cars on the wet street: white ones coming, red ones going.
    [branch] if (p.y < -.27) [loop] for (int j = 0; j < 8; j++) {
        float2 d = p - Car(j).xy; d.x -= 2.6 * round(d.x / 2.6);
        [branch] if (abs(d.x - .024) > .30) continue;
        float size = lerp(.026, .012, sharp), q = min(length(d), length(d - float2(.048, 0)));
        float3 hue = (j & 1) ? float3(1.0, .07, .05) : float3(1.0, .90, .70);
        c += hue * (ss(size, size * .8, q) * .62 + .34 * exp(-abs(d.x - .024) * 17) * exp(-max(-d.y, 0) * 7) * step(d.y, 0) * ss(.0, -.03, d.y));
    }
    return c;
}

// Drops: where the glass bends the view (xy) and how much water is there (z). Some sit still, some run down and leave a trail.
float3 drops(float2 p, float rain) {
    float3 o = 0;
    [loop] for (int l = 0; l < 2; l++) {
        float2 size = float2(.145, .42) * (l ? .66 : 1);
        float2 g = p / size + l * 7.3;
        float col = floor(g.x);
        g.y += T * (.085 + .05 * l) + h11(col + l * 9) * 7;
        float2 id = floor(g), f = frac(g) - .5;
        float r = h21(id + l * 31);
        if (r > (.35 + .55 * rain) * Wet) continue;
        // It sticks, then slips.
        float t = frac(T * (.13 + .10 * r) + r * 7), y = -sin(t * TAU + sin(t * TAU + .5 * sin(t * TAU))) * .43;
        float x = (r - .5) * .62 + .09 * sin(p.y * 26 + r * 40) * (.5 - abs((r - .5) * .6));
        float2 d = (f - float2(x, y)) * size;
        float rad = (.0215 + .0145 * r) * (l ? .8 : 1.2);
        d.y *= d.y > 0 ? .72 : 1;
        float q = length(d) / rad;
        if (q < 1) o = float3(d / rad * (.6 + .9 * q), 1 - q * q * .3);
        // Little beads in its trail.
        float behind = f.y - y;
        if (behind > .03 && q >= 1) {
            float2 b = float2((f.x - x) * size.x, (frac(p.y / .030 + r * 9) - .5) * .030);
            float br = .0125 * ss(.70, .05, behind) * (.5 + .7 * h21(float2(floor(p.y / .030 + r * 9), r * 50)));
            float bq = length(b) / max(br, .0001);
            if (bq < 1) o = float3(b / br, .9);
        }
    }
    // Fine drops that come and go.
    float2 g = p * 23; float2 id = floor(g), f = g - id - .5;
    float2 r = h22(id + 3);
    float life = frac(T * .07 + r.x * 5), q = length(f - (r - .5) * .55) / (.06 + .17 * r.y * ss(0, .1, life) * ss(1, .5, life));
    if (o.z <= 0 && q < 1 && r.x < (.30 + .5 * rain) * (.15 + .85 * Wet)) o = float3((f - (r - .5) * .55) * 4, .8);
    return o;
}

// The cat, sitting with its back to the room. `look` turns its head, `ear` flicks one.
float cat(float2 q, float look, float ear, float breath, out float head) {
    float d = length((q - float2(0, .068)) / float2(1, 1.02 + breath)) - .078;
    d = smin(d, length((q - float2(.004, .130)) / float2(1, 1.25)) - .050, .045);
    d = min(d, max(box(q - float2(.0, .010), float2(.070, .012)) - .012, -9));
    float2 h = q - float2(.006 + .016 * look, .212);
    head = length(h / float2(1.10, 1)) - .047;
    // Cheek and nose come out to the side it looks to.
    head = smin(head, length(h - float2(.030 * look, -.010)) - .026, .020);
    [loop] for (int i = -1; i <= 1; i += 2) {
        float2 e = h - float2(i * .030 - .010 * look, .034);
        e = turn(e, i * .30 + (i > 0 ? ear * .55 : 0));
        float t = max(abs(e.x) * 1.0 + e.y * .46 - .0215, -e.y - .012);
        head = min(head, t);
    }
    return min(d, head);
}

// A cat curled up, asleep: a round loaf, the head on the paws, the tail round it all.
float curl(float2 q, float breath, out float head) {
    float d = length((q - float2(0, .052)) / float2(1.52, 1 + breath)) - .060;
    head = length((q - float2(.072, .040)) / float2(1.12, 1)) - .041;
    [loop] for (int i = -1; i <= 1; i += 2) { float2 e = turn(q - float2(.070 + i * .026, .070), i * .42 - .1); head = min(head, max(abs(e.x) + e.y * .46 - .0175, -e.y - .010)); }
    d = smin(d, seg(q, float2(-.085, .016), float2(.050, .008)).x - .0150, .02);
    return min(d, head);
}

float4 paint(float2 p, float k) {
    t = K[0].x; HELD(CamNow, p)
    float2 B = beyond(3.5);
    float rain = RainNow, flash = Flash, night = 1 - Dawn;
    float3 w = drops(p, rain);
    float3 c;
    if (w.z > 0) {
        // A drop is a lens: it turns the picture upside down.
        c = city(B - w.xy * .34, 1, flash) * 1.05 + .022;
        c += float3(.75, .80, .95) * .55 * ss(.35, .0, length(w.xy - float2(-.38, .48))) + float3(1.0, .6, .3) * .10 * ss(.2, .9, dot(w.xy, normalize(float2(.5, -.8))));
        c *= .55 + .6 * ss(1.15, .3, length(w.xy));
    } else {
        c = city(B, .35 * Clear, flash) * .92;
        // Mist on the glass, thinner where water ran.
        c = lerp(c, lerp(float3(.055, .060, .095), float3(.22, .18, .20), Dawn) + flash * .10, (.16 + .10 * n2(p * 5)) * (Wet + Snow * .5));
    }
    float2 rn = turn(B, .16) * float2(34, 2.6); rn.y += T * 5.2 + h11(floor(rn.x)) * 9;
    c += rain * step(.62, h21(floor(rn))) * ss(.22, .0, abs(frac(rn.x) - .5)) * ss(.5, .0, abs(frac(rn.y) - .5)) * float3(.085, .090, .125);
    // Snow comes down, and lies on the ledge outside.
    [branch] if (Snow > 0) {
        [loop] for (int l = 0; l < 3; l++) { float2 g = float2(p.x + .06 * sin(t * .6 + p.y * 4 + l) + t * .02, p.y + t * (.085 + .03 * l)) * (12 - 2.5 * l) + l * 6.1, i = floor(g), e = g - i - .2 - .6 * h22(i); c = lerp(c, lerp(float3(.45, .48, .58), float3(.78, .72, .74), Dawn), Snow * ss(.19, .05, length(e)) * step(.66, h21(i)) * .85); }
        float ly = SILL + .010 + .046 * ss(116, 142, t) * (.7 + .3 * n1(p.x * 5)) ; c = lerp(c, lerp(float3(.26, .29, .38), float3(.72, .62, .64), Dawn), cut(p.y - ly, W * 1.4) * Snow);
    }
    // A bird on the ledge outside, shaking its feathers.
    [branch] if (BirdOn && length(p - Bird.xy) < .17) {
        float2 o = Bird.xy, q = (p - o) / 1.35; q.x *= Bird.z;
        float fly = Bird.w; float d = length((q - float2(0, 0)) / float2(1.25, 1)) - .030; d = smin(d, length(q - float2(.026, .030)) - .0205, .012); d = min(d, max(abs(q.y + .008 + .25 * (q.x + .05)) - .007, max(q.x + .020, -.082 - q.x)));
        if (fly > .05) { float2 e = q; d = min(d, max(abs(e.y - .05 * BirdWing * saturate(abs(e.x + .005) / .05)) - .010, abs(e.x + .005) - .066 * fly)); }
        float beak = max(abs(q.y - .029) - .0055 * (1 - (q.x - .044) / .016), max(.044 - q.x, q.x - .060));
        c = lerp(c, lerp(float3(.16, .085, .060), float3(.62, .17, .055), ss(-.01, .02, q.x) * ss(.035, .0, q.y)) * (.45 + Clear * .35) + float3(.12, .14, .20) * ss(.0, .03, q.y), cut(d, W / 1.35)); c = lerp(c, float3(.8, .5, .1), cut(beak, W)); c = lerp(c, 0, cut(length(q - float2(.032, .034)) - .0042, W));
    }
    // The room is mirrored in it, just so: a lamp behind us.
    float2 lm = p - float2(.70, .17);
    c += float3(1.0, .55, .20) * (.060 * exp(-dot(lm, lm) * 30) + .035 * exp(-length(lm) * 4)) * (.35 + .65 * night);

    // The frame: one post, and the sill with the lamp's light on it.
    float px = p.x - 1.45 * round((p.x - .305) / 1.45), post = abs(px - .305) - .0165;
    float3 wood = float3(.090, .046, .026) * (.55 + .5 * n2(float2(p.x * 60, p.y * 5))) * (1 + 1.2 * Dawn);
    c *= 1 - .4 * ss(.03, 0, post);
    c = lerp(c, wood * (1 + 1.6 * ss(-.012, .016, px - .305)) + float3(.22, .10, .035) * ss(.008, .016, px - .305) * .5, cut(post, W));
    float s = cut(p.y - SILL, W);
    float3 board = float3(.155, .074, .036) * (.55 + .45 * n2(float2(p.x * 4, p.y * 70))) * (.35 + 1.5 * exp(-sq((p.x - .62) * 1.5)) + .9 * Dawn);
    board += float3(.30, .15, .06) * exp(-sq((p.y - SILL + .006) / .008)) * (.3 + exp(-sq((p.x - .62) * 1.6)));
    [branch] if (s > 0) board += city(float2(p.x, 2 * SILL - p.y), 0, flash) * .10;
    c = lerp(c, board, s);

    // A cup of something hot; later it is cold, and a candle burns beside it.
    [branch] if (abs(p.x - .58) < 1.05) {
    float2 u = p - float2(.66, SILL + .004);
    float cup = max(abs(u.x) - .058 + .010 * ss(.04, .0, u.y), max(-u.y, u.y - .092));
    float ring = abs(length((u - float2(.066, .048)) / float2(1, 1.1)) - .024) - .0075;
    c *= 1 - .5 * s * exp(-dot((u - float2(-.02, -.012)) * float2(9, 50), (u - float2(-.02, -.012)) * float2(9, 50)));
    float3 glaze = lerp(float3(.10, .25, .28), float3(.72, .62, .48), ss(.050, .056, u.y)) * (.16 + 1.25 * saturate(.35 + u.x * 8)) + .25 * exp(-sq((u.x - .030) / .007)) * ss(.0, .03, u.y);
    c = lerp(c, glaze, cut(min(cup, ring), W));
    float2 v = u - float2(0, .10);
    float wis = exp(-sq((v.x - .035 * sin(v.y * 15 - T * 1.3) * saturate(v.y * 5) - .02 * sin(T * .5)) / (.012 + .10 * v.y))) * ss(0, .03, v.y) * ss(.34, .06, v.y);
    c += float3(.42, .36, .33) * wis * (.35 + .55 * n2(float2(v.x * 22, v.y * 11 - T * .9))) * .55 * Steam;
    float can = Candle; float2 cd = p - float2(.455, SILL + .004);
    c = lerp(c, float3(.62, .52, .40) * (.35 + .9 * can * ss(.0, .075, cd.y)), cut(max(abs(cd.x) - .0165, max(-cd.y, cd.y - .078)), W));
    float2 fl = cd - float2(.004 * sin(t * 5), .086); float fm = exp(-sq(fl.x / (.0085 * saturate(1 - fl.y / .050) + .001))) * step(-.004, fl.y) * ss(.052, .010, fl.y); float gut = Gut;
    c += can * (float3(3.4, 1.8, .5) * fm * gut + float3(1.0, .48, .13) * gut * (.16 * exp(-length(fl) * 6) + .22 * exp(-length(fl) * 22)));
    // A moth goes round the flame.
    [branch] if (Moth > .01) { float2 q = p - MothAt; q.x = abs(q.x); float wg = length((q - float2(.011, .003)) / float2(MothWide, 1)) - .0115; c = lerp(c, float3(.62, .50, .36) * (.5 + .5 * exp(-length(fl) * 5)), cut(min(wg, seg(q, float2(0, -.010), float2(0, .010)).x - .0035), W)); }
    }
    // Farther along the sill: books, a plant.
    [branch] if (abs(p.x + 1.62) < .28 && p.y > SILL - .01) {
        float x = (p.x + 1.84) / .058, n = floor(x), lean = n == 5 ? .22 : 0, high = .19 + .065 * h11(n + 3), y = p.y - SILL;
        if (n >= 0 && n < 6) {
            float d = max(abs(frac(x) - .5 - lean * y * 3) * .058 - .026, y - high);
            float3 hue = n == 0 ? float3(.34, .045, .035) : n == 1 ? float3(.045, .11, .19) : n == 2 ? float3(.42, .27, .09) : n == 3 ? float3(.05, .15, .09) : n == 4 ? float3(.27, .25, .22) : float3(.20, .05, .12);
            hue = lerp(hue, float3(.55, .40, .16), ss(.006, .003, abs(abs(y - high * .5) - high * .32)));
            c = lerp(c, hue * (.16 + .30 * ss(-.2, 1, frac(x)) + .6 * Dawn), cut(d, W));
        }
    }
    [branch] if (abs(p.x - 1.36) < .34 && p.y > SILL - .01) {
        float2 q = p - float2(1.36, SILL); float3 green = float3(.030, .125, .050) * (.5 + .6 * Dawn + .9 * ss(.25, -.2, q.x));
        [loop] for (int n = 0; n < 9; n++) {
            float a = PI * (.10 + .80 * n / 8.) + .05 * sin(T * .6 + n * 2), l = .20 + .07 * h11(n + 1); float2 e = turn(q - float2(0, .10), -a), m = float2(e.x / l, (e.y + .10 * sq(e.x / l) * (n < 4 ? -1 : 1) * .6) / .030);
            float leaf = abs(m.y) - sqrt(saturate(m.x * (1 - m.x) * 4)) * step(0, m.x) * step(m.x, 1);
            c = lerp(c, green * (.65 + .5 * h11(n + 5)) + .03 * ss(.25, .0, abs(m.y)), cut(leaf * .03, W) * step(0, m.x) * step(m.x, 1));
        }
        float pot = max(abs(q.x) - .062 - .18 * q.y, max(-q.y, q.y - .105)); c = lerp(c, float3(.42, .17, .085) * (.16 + .5 * ss(.1, -.1, q.x) + .5 * Dawn) * (q.y > .082 ? 1.25 : 1), cut(pot, W));
    }

    // The visitor: a white one with a ginger patch, comes along the sill, rubs its head, and curls up too.
    [branch] if (GuestOn && abs(p.x - Guest.x) < .30 && p.y < .06) {
        float2 g = (p - float2(Guest.x, SILL)) / 1.30; g.x *= Guest.w;
        float hx = .105, b2 = seg(g, float2(-.060, .078), float2(.050, .080)).x - .033, hh = length(g - float2(hx, .118 + .006 * sin(t * 3))) - .038;
        [loop] for (int i = 0; i < 4; i++) { float lx = (i < 2 ? .048 : -.060) + .010 * (i % 2u), an = GuestFeet[i]; b2 = min(b2, seg(g, float2(lx, .070), float2(lx + an, .008)).x - .0105); }
        [loop] for (int j = -1; j <= 1; j += 2) { float2 e3 = turn(g - float2(hx + j * .021, .146), j * .3); hh = min(hh, max(abs(e3.x) + e3.y * .46 - .0155, -e3.y - .010)); }
        float tl = smin(seg(g, float2(-.088, .088), float2(-.130, .145)).x, seg(g, float2(-.130, .145), GuestTail).x, .03) - .0095; float d3 = min(min(b2, hh), tl);
        float h3, d4 = curl(g, .025 * sin(t * 1.1 + 2), h3); d3 = lerp(d3, d4, Guest.y);
        float in3 = cut(d3, W / 1.30 * 1.2), patch = ss(.50, .56, n2(g * 15 + 3)); float3 fur2 = lerp(float3(.30, .29, .30), float3(.42, .17, .055), patch) * (.30 + .45 * ss(-.05, .12, g.y) + .55 * Dawn + .25 * Candle * ss(-.1, .15, g.x));
        fur2 += (float3(.24, .32, .52) * ss(.03, -.06, g.x) + float3(.50, .27, .10) * ss(-.03, .09, g.x)) * exp(-sq(d3 / .0085)) * .9; c = lerp(c, fur2, in3);
    }
    // The cat. Sits and looks; strikes at a drop; watches the moth, then the bird; lies down when the other one comes.
    float asleep = Asleep, look = Look, ear = Ear, reach = Reach, pat = Pat, can = Candle;
    float2 q = (p - float2(-.28 + .05 * reach, SILL)) / 1.42;
    [branch] if (abs(q.x) < .32 && q.y < .36) {
    float head, d = cat(q / float2(1, 1 + .16 * reach), look, ear, .012 * sin(T * 1.5), head);
    float pw = min(seg(q, float2(.050, .125 + .02 * reach), float2(.115 + .012 * pat, .225 + .030 * pat)).x, seg(q, float2(.045, .12), float2(.100 - .010 * pat, .175 - .030 * pat)).x) - .0135; d = lerp(d, min(d, pw), step(.3, reach));
    // Its tail hangs over the edge, and the tip has a life of its own.
    float2 a = float2(.060, .018), b = float2(.135, .004), e = TailEnd.xy, f = TailEnd.zw;
    float tail = smin(smin(seg(q, a, b).x, seg(q, b, e).x, .03), seg(q, e, f).x, .03) - .0120;
    d = min(d, tail);
    float hd2, d2 = curl(q, .025 * sin(t * 1.1), hd2);
    d = lerp(d, d2, asleep);
    c *= 1 - .55 * s * exp(-dot((q - float2(.01, -.008)) * float2(7, 46), (q - float2(.01, -.008)) * float2(7, 46)));
    float in_ = cut(d, W / 1.42 * 1.3);
    if (in_ > 0) {
        // Black fur: the city rims it blue and amber, the lamp warms the near side.
        float rim = exp(-sq(d / .0085)), fur = n2(float2(q.x * 120, q.y * 70));
        float3 coat = float3(.010, .009, .012) * (1 + 2.5 * Dawn) + float3(.075, .038, .018) * ss(-.05, .09, q.x) * (.5 + .7 * fur) * ss(.0, .05, q.y + .05);
        coat += (lerp(float3(.20, .30, .55), float3(.55, .38, .40), Dawn) * ss(.05, -.06, q.x) + float3(.72, .36, .12) * ss(-.02, .07, q.x)) * rim * (.55 + .5 * fur) * (q.y > -.02 ? 1 : .55);
        coat += flash * float3(.25, .28, .40) * rim;
        // When it looks aside, one eye shines.
        float2 eye = q - float2(.006 + .016 * look + .030 * look, .214 * (1 + .16 * reach));
        float lid = ss(.93, .97, frac(T * .31)) ;
        coat += float3(1.3, 1.1, .22) * (1 - asleep) * ss(.85, 1, abs(look)) * exp(-dot(eye * float2(1, 1 + 4 * lid), eye * float2(1, 1 + 4 * lid)) * 26000) * (1 - lid);
        if (asleep > .5) coat = lerp(coat, .05, ss(.0035, .0015, abs(length(q - float2(.084, .047)) - .010)) * step(q.y, .045));
        c = lerp(c, coat, in_);
    }
    }
    // Dreams.
    [branch] if (asleep > 0) [loop] for (int z0 = 0; z0 < 3; z0++) { float2 g = (p - Dream(z0).xy) / Dream(z0).z; float z3 = min(min(seg(g, float2(-.011, .013), float2(.011, .013)).x, seg(g, float2(-.011, -.013), float2(.011, -.013)).x), seg(g, float2(.011, .013), float2(-.011, -.013)).x) - .0026; c += asleep * Dream(z0).w * cut(z3, W) * float3(.55, .58, .75) * .8; }
    return float4(c, 1);
}
#include "frame.hlsli"
