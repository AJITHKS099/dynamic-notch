// Sukuna against Gojo on a snowy night, two and a half minutes: blue and red, two worlds unfolded against each other, black
// lightning, a giant that learns, everything and nothing at once, and a cut that goes through the picture itself.
#define SPP 3
#define SOFT float2(.34, .11)
#include "common.hlsli"
#include "figures.hlsli"

static float t;
#define PARTS 4
#define Place PLACE // 0 the city, 1 the endless space, 2 the shrine, 3 both
#define Ruin K[0].z
#define Dawn K[0].w
#define CamNow K[1]
#define Dark K[1].w
#define Blue K[2]
#define Red K[3]
#define Purple K[4]
#define Cut_ K[5]
#define Giant K[6]
#define Push K[7].x
#define Crack K[7].y
#define Slash K[7].z
#define Blow(i) K[8 + (i)]
#define GOJO 14
#define SUKUNA 25
#define BITS 50
static const float G = -.37;

// Towers, cell by cell: how high the one at x is. The war breaks them off.
float tower(float x, float wide, float seed, out float n, out float u) {
    n = floor(x / wide); u = x - (n + .5) * wide; float r = h11(n * 1.7 + seed), hi = .12 + .42 * r * r;
    hi *= 1 - Ruin * (.35 + .5 * h11(n * 3.1 + seed)); return hi - Ruin * .05 * n1(x * 50 + seed) * step(.1, Ruin);
}
float3 city(float2 p) {
    float2 b = beyond(6); float h = b.y + .25;
    float3 c = lerp(lerp(float3(.090, .045, .110), float3(.008, .010, .032), ss(0, .55, h)), lerp(float3(1.10, .46, .17), lerp(float3(.50, .22, .28), float3(.060, .11, .26), ss(.15, .62, h)), ss(.0, .22, h)), Dawn);
    float2 s = b - float2(.05, lerp(-.40, .02, Dawn)); c += Dawn * float3(1.5, .80, .35) * (.40 * exp(-length(s) * 3.0) + 2.0 * cut(length(s) - .070, W * 2));
    c = lerp(c, lerp(float3(.055, .040, .085), float3(.55, .30, .28), Dawn), ss(.46, .78, fbm(float2(b.x * 1.2 + T * .01, b.y * 4), 3)) * .55);
    float3 glow = lerp(float3(.16, .060, .15), float3(.85, .42, .25), Dawn), sun = lerp(float3(.020, .022, .050), float3(.55, .27, .15), Dawn);
    [loop] for (int i = 0; i < 3; i++) {
        float far = 4.2 - 1.45 * i, wide = (.155 + .05 * i), n, u; float2 v = beyond(far); float x = v.x + i * 3.7, foot = -.30 - .03 * i, hi = tower(x, wide, i * 9.3, n, u) * (.80 + .25 * i);
        // The twin towers of the city hall stand out in the far row.
        if (i == 0) { float e = abs(v.x + .18); hi = e < .17 ? (abs(e - .085) < .050 ? .60 : .40) * (1 - .55 * Ruin) : hi; u = e < .17 ? e - .085 : u; }
        float d = max(v.y - foot - hi, abs(u) - wide * .5 + .004);
        [branch] if (d > W * 2) continue;
        float y = foot + hi - v.y; float2 w = float2(u * (44 - 9 * i), v.y * (34 - 7 * i)), id = floor(w); w = abs(w - id - .5);
        float on = step(.66 + .28 * Ruin, h21(id + n * 7.3 + i)) * (1 - Dawn * .85) * (.55 + .45 * h21(id + 8.1)), pane = ss(.42, .24, w.x) * ss(.38, .18, w.y);
        float3 hue = h21(id + 3.3) < .7 ? float3(1.0, .66, .30) : float3(.45, .75, 1.0);
        float3 wall = lerp(float3(.014, .014, .030), float3(.050, .040, .062), .5 * i) + sun * (.5 + .5 * ss(-.05, .05, -u)) * .45 + .10 * sun * step(.5, frac(id.y * .5));
        wall += hue * on * pane * (.26 + .22 * i);
        // Signs in neon, until nobody is left to read them.
        float sg = step(.72, h11(n * 5.1 + i)) * cut(box(float2(u - wide * .26, v.y - foot - hi * .45), float2(.014, hi * .22)), W * 1.5) * (1 - ss(.0, .3, Ruin));
        wall = lerp(wall, lerp(float3(1.6, .10, .55), float3(.10, .95, 1.5), step(.5, h11(n * 9.7 + i))) * (.75 + .25 * step(.3, frac(v.y * 34))), sg * (i > 0));
        wall += Ruin * (1 - Dawn * .7) * float3(1.5, .42, .08) * step(.55, h11(n * 2.9 + i)) * n2(float2(u * 30, v.y * 22 - T * 2.4)) * exp(-max(y, 0) * 26) * .9;
        c = lerp(c, lerp(wall, glow * .55, .55 - .24 * i), cut(d, W * 1.4));
    }
    // The street: wet, so that it holds the lights, and later broken.
    float y = G + .020 + Ruin * (.020 * n1(p.x * 9) + .035 * n1(p.x * 3.1 + 4) * ss(.15, .6, abs(p.x))), dep = y - p.y;
    float2 g = float2(p.x / (dep + .14), .14 / (dep + .14)); float k = n2(g * float2(2, 11)), neon = n1(g.x * 2.3 + 3);
    float3 road = float3(.012, .013, .022) * (.6 + .8 * k) + (1 - Ruin) * lerp(float3(.50, .035, .20), float3(.030, .30, .48), ss(.35, .65, neon)) * sq(neon) * (.10 + .30 * n2(float2(g.x * 9, dep * 60))) + Dawn * float3(.42, .20, .12) * (.35 + .8 * k);
    road += float3(.25, .28, .38) * .30 * ss(.45, .75, n2(g * float2(3, 9) + 5)) * (1 - .5 * Dawn); // snow that stays
    road *= 1 - .6 * ss(.05, .0, abs(p.y - G)) * (exp(-sq((p.x - Hip(GOJO).x) / .11)) * ss(.5, .2, Hip(GOJO).y - G) + exp(-sq((p.x - Hip(SUKUNA).x) / .11)) * ss(.5, .2, Hip(SUKUNA).y - G));
    return lerp(c, road, cut(-dep, W * 1.5));
}

// Endless space: everything streams out of one point, behind a black ball with a white rim.
float3 space(float2 p) {
    float2 q = p - float2(0, .06); float r = length(q), a = atan2(q.y, q.x);
    float2 e = q / max(r, .001); float lr = log(r + .02); // round the middle without a seam
    float flow = n3(float3(e * 4.5, lr * 3.0 - T * .9)) * .6 + .4 * n3(float3(e * 11 + 5, lr * 5 - T * 1.7)), neb = fbm3(float3(e * 1.1, lr * .8 - T * .07), 4);
    float3 c = lerp(float3(.003, .005, .026), lerp(float3(.030, .060, .42), float3(.27, .045, .42), ss(.35, .65, neb)), ss(.38, .85, neb) * .8);
    c += float3(.55, .72, 1.3) * pow(flow, 7) * 1.7 * ss(.16, .8, r);
    c += stars(q * 13 / (1 + .05 * sin(T)) + 7, .30, .07) * float3(.9, .95, 1.2) * 1.3;
    float ring = length(float2(q.x, q.y * 2.9 + .10 * q.x)); c += float3(1.0, .84, .70) * (.85 * exp(-sq((ring - .46) / .05)) + .20 * exp(-sq((ring - .62) / .12))) * (.45 + .8 * n2(float2(a * 11 + T * .8, ring * 26)));
    c = lerp(c, 0, cut(r - .205, W * 2)); c += float3(1.0, 1.05, 1.25) * (1.5 * exp(-sq((r - .215) / .010)) + .26 * exp(-max(r - .21, 0) * 11) * step(.205, r));
    // The ground is a mirror full of stars.
    float d = G - .01 - p.y; c = lerp(c, c * .25 + float3(.03, .05, .12) + stars(float2(p.x / (d + .15), .12 / (d + .15)) * 11, .30, .09), cut(-d, W * 2) * .8);
    return c;
}
// The shrine: roofs like horns over a mouth full of teeth, in a lake that is not water.
float3 shrine(float2 p) {
    float d = G + .012 - p.y; bool wet = d > 0; float2 q = p; if (wet) { q.y = G + .012 + d * 1.25; q.x += (n2(float2(p.x * 9 + T * .4, d * 70 - T)) - .5) * (.01 + .2 * d); }
    float h = q.y + .3, cl = fbm(float2(q.x * 1.3 - T * .03, q.y * 3.2 + 4), 4);
    float3 c = lerp(float3(.30, .016, .010), float3(.020, .002, .006), ss(.0, .75, h)) * (.25 + 1.5 * sq(cl)) + float3(1.0, .17, .045) * .20 * exp(-length(q - float2(.10, -.16)) * 2.9);
    float2 o = q - float2(.10, -.36); float x = abs(o.x), e = 9;
    [loop] for (int i = 0; i < 3; i++) {
        // Each roof sweeps up toward its ends.
        float wd = .47 - .115 * i, y = .235 + .150 * i, up = .30 * sq(x / wd) * .30 + .05 * pow(saturate(x / wd), 6), th = .024 * (1 - .55 * x / wd);
        e = min(e, max(abs(o.y - y - up) - th, x - wd)); e = min(e, max(x - wd * .62, abs(o.y - y + .075) - .075));
    }
    e = min(e, max(x - .035, abs(o.y - .64) - .07));
    float3 wood = float3(.012, .004, .006) + float3(.85, .20, .05) * ss(-.013, .0, e) * .55 + float3(.060, .010, .008) * step(.5, frac(o.x * 26)) * step(o.y, .24);
    // The mouth between the posts.
    float2 m = o - float2(0, .115); float mouth = max(abs(m.y) - .085 * sqrt(saturate(1 - sq(m.x / .27))), x - .27), tooth = abs(frac(m.x * 16) - .5) * 2;
    wood = lerp(wood, float3(.28, .010, .012) * (.35 + n2(m * 16 + T * .3)), cut(mouth, W * 1.5)); wood = lerp(wood, float3(.80, .72, .58) * (.45 + .55 * ss(.03, .09, abs(m.y))), cut(mouth, W) * cut(.085 * sqrt(saturate(1 - sq(m.x / .27))) - .050 * (1 - tooth) - abs(m.y), W));
    c = lerp(c, wood, cut(e, W * 1.3));
    // Skulls lie at its foot.
    float2 g = float2(q.x * 11, 0); float n = floor(g.x), r = .030 + .014 * h11(n + 2); float2 v = float2((g.x - n - .5) / 11 + .02 * (h11(n) - .5), q.y - G - .020 - .016 * h11(n + 5)); float sk = length(v * float2(1, .95)) - r;
    float3 bone = float3(.72, .58, .44) * (.20 + .85 * saturate(.5 + v.y / r * .5)) * (1 - .9 * cut(min(length(v - float2(.011, .0)), length(v + float2(.011, .0))) - .0078, W)); c = lerp(c, bone, cut(sk, W) * step(.25, h11(n + 11)));
    if (wet) c = c * float3(.72, .22, .20) + float3(.050, .002, .003) + float3(.9, .25, .15) * .20 * ss(.75, .95, n2(float2(p.x * 14, d * 90 - T * 2)));
    return c;
}

void gojo(inout float3 c, float2 p, int f) {
    [branch] if (!near_by(p, f)) return;
    Wear w; w.chest = float3(.030, .034, .058); w.belt = w.chest; w.sleeve = w.chest; w.arm = w.chest; w.hand = float3(.94, .68, .54); w.glove = .84; w.thigh = float3(.024, .027, .046); w.shin = w.thigh; w.foot = float3(.016, .016, .022); w.boot = .80; w.stout = .92;
    arm(c, p, f, w, true); leg(c, p, f, w, true); leg(c, p, f, w, false); torso(c, p, f, w);
    float z = Tall(f), k = Seen(f), px = headpx(f), open = More(f); float2 nk = Neck(f) - normalize(Neck(f) - Hip(f)) * .012 * z;
    c = lerp(c, lit(w.chest * 1.3, float3(0, .3, .95)), cut(length((p - nk) / float2(1, .9)) - .044 * z, W) * k);
    float2 q = heading(p, f); float up = lerp(1, .30, open), d = spikes(q / float2(1, .92), up); float3 tone = float3(.80, .86, .98);
    c = lerp(c, Line, cut(d - Pen / .112, px) * k);
    skull(c, p, f, w.hand, tone, -.02, .95);
    // His eyes, when they are open; before that the blindfold, which slips down to his neck.
    [loop] for (int i = 0; i < 2; i++) { float2 e = q - float2(i ? .80 : .33, -.03); e.x /= i ? .62 : 1; float r = length(e); c += k * open * float3(.10, .75, 1.9) * (1.2 * ss(.15, .05, r) + .28 * exp(-r * 3.5) * (Place != 1 ? 1 : 1.5)) + k * open * 1.5 * ss(.05, .01, length(e - float2(-.04, .05))); }
    float by = lerp(.0, -1.05, ss(.1, 1, open)), band = max(abs(q.y - by - .05 * q.x) - .25, length(q * float2(1, .9)) - 1.05); c = lerp(c, lit(float3(.014, .014, .020), bulge(float2(q.x, 0) * .9 * Face(f))), cut(band, px) * k * (1 - ss(.9, 1, open)));
    float face_ = length((q - float2(.52, -.36)) * float2(1, .92)) - lerp(.92, .80, open), hair = max(d, -face_);
    c = lerp(c, tone * (Fill * 1.5 + Key * .62) * (.62 + .45 * ss(.1, 1.9, q.y) + .25 * ss(.10, .0, abs(d + .16))) + Rim * .5 * ss(-.2, -.02, hair), cut(hair, px) * k);
    arm(c, p, f, w, false);
}
void sukuna(inout float3 c, float2 p, int f) {
    [branch] if (!near_by(p, f)) return;
    float3 skin = float3(.90, .58, .42); Wear w; w.chest = float3(.82, .78, .72); w.belt = float3(.030, .026, .034); w.sleeve = w.chest; w.arm = w.chest * .97; w.hand = skin; w.glove = .72; w.thigh = w.chest * .94; w.shin = w.thigh; w.foot = float3(.060, .030, .030); w.boot = .90; w.stout = 1.18;
    arm(c, p, f, w, true); leg(c, p, f, w, true); leg(c, p, f, w, false); torso(c, p, f, w);
    float z = Tall(f), k = Seen(f), px = headpx(f);
    // The dark scarf round his shoulders, and the seam of the robe.
    float2 a = Hip(f), b = Neck(f), s = seg(p, b + float2(-.060, -.030) * z, b + float2(.060, -.030) * z); c = lerp(c, lit(float3(.040, .034, .046), bulge((p - lerp(b + float2(-.06, -.03) * z, b + float2(.06, -.03) * z, s.y)) / (.042 * z))), cut(s.x - .040 * z, W) * k);
    c = lerp(c, w.belt, ss(W * 1.3, 0, seg(p, a + float2(Face(f) * .03 * z, 0), b + float2(Face(f) * .05 * z, -.05 * z)).x) * k * .8);
    float2 q = heading(p, f); float d = spikes(q / .90, .78); float3 tone = float3(.92, .26, .30);
    c = lerp(c, Line, cut(d - Pen / .112, px) * k);
    skull(c, p, f, skin, float3(.10, .02, .02), .36, .70);
    // Red eyes, and the marks on his face.
    [loop] for (int i = 0; i < 2; i++) { float2 e = q - float2(i ? .80 : .33, -.03); e.x /= i ? .62 : 1; c += k * float3(1.5, .06, .03) * 1.1 * ss(.12, .05, length(e)); }
    float mk = min(min(seg(q, float2(.06, -.30), float2(.42, -.24)).x, seg(q, float2(.66, -.24), float2(.95, -.30)).x), min(seg(q, float2(.52, .62), float2(.50, .34)).x, min(seg(q, float2(.50, -.88), float2(.66, -.80)).x, seg(q, float2(-.06, -.52), float2(.20, -.66)).x)));
    c = lerp(c, .012, cut(mk - .045, px) * k);
    float face_ = length((q - float2(.52, -.34)) * float2(1, .92)) - .84, hair = max(d, -face_);
    c = lerp(c, tone * (Fill * 1.2 + Key * .60) * (.60 + .55 * ss(.1, 1.7, q.y) + .25 * ss(.10, .0, abs(d + .14))) + Rim * .4 * ss(-.2, -.02, hair), cut(hair, px) * k);
    arm(c, p, f, w, false);
}
// The giant with the wheel over its head, which turns each time it has learned something.
void general(inout float3 c, float2 p, float2 o, float a, float turns, float struck) {
    float2 q = p - o; [branch] if (abs(q.x) > .62) return;
    float3 f = Fill, k = Key, pale = float3(.58, .56, .58); Key *= .85; float lift = .012 * sin(T * 1.1);
    float2 sh = float2(-.16, .155 + lift), sh2 = float2(.15, .16 + lift), wd = float2(-.34 - .16 * struck, .02 + .10 * struck), wd2 = float2(.30, -.02);
    limb(c, q, sh2, wd2, wd2 + float2(-.02, -.20), float3(.085, .066, .050), pale * .75, pale * .72, pale * .7, 2, .008, a);
    limb(c, q, float2(0, -.30), float2(0, -.10), float2(0, .10 + lift), float3(.15, .135, .175), float3(.060, .058, .075), pale, pale, 2, .008, a);
    limb(c, q, float2(-.12, .13 + lift), float2(0, .17 + lift), float2(.12, .13 + lift), float3(.085, .070, .085), pale, pale, pale, 2, .0, a);
    knob(c, q, float2(-.035, .285 + lift), .070, pale * 1.05, .008, a);
    // Wings where its eyes should be.
    [loop] for (int i = 0; i < 3; i++) { float2 e = q - float2(-.050, .295 + lift - .018 * i); c = lerp(c, lit(float3(.86, .84, .82), normalize(float3(-.3, .6, .7))), cut(seg(e, 0, float2(.085 - .02 * i, .050 - .022 * i)).x - .0085 * (1 - .4 * i * .5), W) * a); }
    limb(c, q, sh, wd, wd + float2(-.13 - .12 * struck, -.09 + .14 * struck), float3(.088, .070, .052), pale, pale * .96, pale, 2, .008, a);
    knob(c, q, wd + float2(-.15 - .12 * struck, -.10 + .15 * struck), .062, pale, .008, a);
    // The wheel.
    float2 v = q - float2(-.03, .455 + lift); v.y *= 1.35; float r = length(v), an = atan2(v.y, v.x) + turns, sp = abs(frac(an / TAU * 8) - .5) / 8 * TAU * r;
    float wh = min(abs(r - .105) - .011, max(sp - .0062, abs(r - .085) - .070)); wh = min(wh, r - .024); wh = min(wh, length(float2(r - .158, sp)) - .0125);
    c = lerp(c, Line, cut(wh - .006, W) * a); c = lerp(c, lit(float3(.80, .50, .16), normalize(float3(v / max(r, .01) * .5, .8))) + float3(.8, .5, .1) * .3, cut(wh, W) * a);
    Key = k; Fill = f;
}
// A blow that bends space: black lightning with a red edge.
void black(inout float3 c, float2 p, float2 o, float u) {
    [branch] if (u > .75) return;
    float2 e = p - o; float r = length(e), a = atan2(e.y, e.x), m = exp(-u * 4.2); c += float3(1.5, .06, .05) * m * (.9 * exp(-r * 7) + 1.2 * exp(-r * r * 260));
    [loop] for (int i = 0; i < 9; i++) {
        float b = i * .698 + 1.1 * h11(i + floor(T * 16)), l = (.18 + .42 * h11(i * 3.1 + floor(T * 16))) * (.6 + u); float2 d = float2(cos(b), sin(b)), q = float2(dot(e, d), dot(e, float2(-d.y, d.x)));
        float y = ((n1(q.x * 24 + i * 9 + floor(T * 16) * 3) - .5) * .10) * ss(0, .1, q.x), w = .012 * (1 - q.x / l); [branch] if (q.x < 0 || q.x > l) continue;
        float s = abs(q.y - y); c += m * float3(1.8, .10, .08) * exp(-max(s - w, 0) * 90); c = lerp(c, .002, ss(w + W, w, s) * min(m * 2, 1));
    }
}
float4 paint(float2 p, float k) {
    t = K[0].x;
    // The cut: what lies above it slips along it.
    float2 cd = normalize(float2(1, -.20)); float line_ = dot(p - float2(.0, .015), float2(-cd.y, cd.x)); float2 raw = p;
    [branch] if (Cut_.y > 0) p += cd * (line_ > 0 ? -.060 : .035) * Cut_.y;
    HELD(CamNow, p)
    float3 c; KeyFrom = float3(-.10, .66, .74);
    if (Place == 0) { c = city(p); Key = lerp(float3(.50, .52, .74), float3(1.05, .62, .36), Dawn); Fill = lerp(float3(.115, .095, .18), float3(.20, .16, .20), Dawn); Rim = lerp(float3(.9, .22, .55), float3(1.4, .70, .30), Dawn) * .62; }
    else if (Place == 1) { c = space(p); Key = float3(.70, .78, 1.05); Fill = float3(.12, .14, .32); Rim = float3(.9, 1.0, 1.3); }
    else if (Place == 2) { c = shrine(p); Key = float3(.78, .44, .32); Fill = float3(.14, .050, .055); Rim = float3(1.5, .25, .07) * .8; }
    else {
        // Two worlds against each other, and the seam between them bursts.
        float e = p.x - Push - .05 * (n1(p.y * 9 + T * 2) - .5) - .022 * (n1(p.y * 31 - T * 5) - .5); bool left = e < 0;
        float2 g = p * 4.2, i0 = floor(g); float d1 = 9, d2 = 9; [loop] for (int y = -1; y <= 1; y++) [loop] for (int x = -1; x <= 1; x++) { float2 o = i0 + float2(x, y) + h22(i0 + float2(x, y) + 3) - g; float d = dot(o, o); if (d < d1) { d2 = d1; d1 = d; } else d2 = min(d2, d); }
        float cr = ss(.10, .0, sqrt(d2) - sqrt(d1)) * ss(0, .1, Crack - abs(e) * .55);
        c = left ? space(p) : shrine(p); c += (left ? float3(.35, .65, 1.6) : float3(1.7, .30, .12)) * (1.0 * exp(-abs(e) * 48) + .22 * exp(-abs(e) * 9)) + 1.4 * exp(-abs(e) / W * .7);
        c += cr * float3(1.3, 1.2, 1.5) * 1.4; c *= 1 + 2 * sq(ss(.75, 1, Crack));
        Key = left ? float3(.70, .78, 1.05) : float3(.78, .44, .32); Fill = left ? float3(.12, .14, .32) : float3(.14, .050, .055); Rim = left ? float3(.9, 1.0, 1.3) : float3(1.5, .28, .08) * .8;
    }
    [branch] if (Giant.y > 0) general(c, p, float2(Giant.x + .5 * (1 - Giant.y), G + .18), Giant.y, Giant.z, Giant.w);
    // At the end he sits on a heap of what is left.
    [branch] if (t > 126) { bool his = p.x > 0; float2 q = p - float2(his ? .38 : -.36, G); float n = n2(q * 21 + 3), e = q.y - (his ? .145 : .060) * ss(.20, .10, abs(q.x)) - .05 * n * (his ? 1 : .6); c = lerp(c, lit(float3(.19, .15, .16) * (.6 + .8 * n), normalize(float3(-(n2(q * 21 + float2(3.3, 3)) - n) * 3, .5, .7))), cut(e, W * 1.4) * step(abs(q.x), .24) * ss(126, 127.6, t)); }
    sukuna(c, p, SUKUNA); gojo(c, p, GOJO);
    [branch] if (Blue.w > 0) c += orb(p, Blue, float3(.05, .30, 1.6), 1);
    [branch] if (Red.w > 0) c += orb(p, Red, float3(1.7, .10, .05), -1);
    [branch] if (Purple.w > 0) {
        // Everything and nothing: it leaves a trench of light behind it.
        float2 o = Purple.xy; float r = length(p - o) / Purple.z, n = fbm(float2(atan2(p.y - o.y, p.x - o.x) * 2, r * 2.5 - T * 2.4), 3), tr = step(p.x, o.x) * step(Hand(GOJO).x, p.x);
        c = lerp(c, float3(.42, .060, .95) * (.5 + 1.1 * n), Purple.w * tr * ss(1.05, .75, abs(p.y - o.y) / Purple.z * (1 + .2 * n)) * .55 * ss(103, 102.3, t - 1.2));
        c = lerp(c, float3(.55, .10, 1.35) * (.35 + 1.5 * n) + 1.7 * ss(.55, .05, r + .25 * (n - .5)), ss(1.02, .94, r) * Purple.w); c += Purple.w * float3(.70, .18, 1.5) * (.75 * exp(-max(r - 1, 0) * 3.4) + .8 * ss(.10, .0, abs(r - 1.12 - .1 * n)));
        [loop] for (int i = 0; i < 3; i++) { float a = TAU * h11(i + floor(T * 11) * 1.7); c += Purple.w * .7 * spark(p, o + float2(cos(a), sin(a)) * Purple.z * .7, o + float2(cos(a + .5), sin(a + .5)) * Purple.z * 1.9, i + floor(T * 11), float3(.9, .45, 1.5)); }
    }
    // The shrine cuts whatever is in it: dozens of thin lines.
    [branch] if (Slash > 0) [loop] for (int i = 0; i < 7; i++) {
        float id = i + floor(t * 7 + i * .37) * 11, u = frac(t * 7 + i * .37); float2 o = float2((h11(id) * 2 - 1) * max(Half * .7, 1), -.25 + .6 * h11(id + 3)), d = normalize(float2(1, (h11(id + 7) - .5) * 2.4)), q = p - o; float x = dot(q, d), y = abs(dot(q, float2(-d.y, d.x)));
        float l = .36 + .3 * h11(id + 5), on = Slash * ss(0, .12, u) * ss(1, .35, u) * ss(l, l * .5, abs(x)); c = lerp(c, .004, on * ss(W * 1.5, W * .3, abs(y - W * 1.2))); c += on * float3(1.7, 1.35, 1.25) * ss(W * 1.1, 0, y);
    }
    int2 w = those(BITS, p.x);
    [loop] for (int n = w.x; n < w.y; n++) { float2 e = turn(p - K[n].xy, K[n].w * 3 + T * 3), b = abs(e) - K[n].z * float2(.9, .6); float d = max(b.x, b.y); c = lerp(c, lit(float3(.16, .15, .19), normalize(float3(e / K[n].z * .8, .7))), cut(d, W)); }
    [loop] for (int i = 0; i < 4; i++) { c += Blow(i).w < .5 ? blow(p, Blow(i).xy, Blow(i).z, .30, float3(.9, .8, 1.3)) : 0; if (Blow(i).w > .5) black(c, p, Blow(i).xy, Blow(i).z); }
    // Snow, all through the night.
    if (Place == 0 && Dawn < .9) [loop] for (int l = 0; l < 3; l++) {
        float2 g = float2(p.x + .05 * sin(T * .6 + p.y * 3 + l) + T * .03 * (l - 1), p.y + T * (.07 + .035 * l)) * (12 - 2.6 * l) + l * 6.3, i = floor(g), e = g - i - .2 - .6 * h22(i);
        // Blue draws the flakes in as well.
        c = lerp(c, lerp(float3(.42, .46, .62), float3(.9, .7, .6), Dawn), ss(.13, .03, length(e)) * step(.52, h21(i)) * (.45 + .2 * l) * (1 - Dawn));
    }
    [branch] if (Cut_.z > 0) c += Cut_.z * (float3(1.2, 1.1, 1.3) * 2.2 * exp(-abs(line_) / (.0025 + .02 * Cut_.y * (1 - Cut_.x))) * ss(0, .05, Cut_.x + Cut_.y) + float3(.55, .50, .75) * .35 * exp(-abs(line_) * 11));
    c *= 1 - Dark;
    return float4(c, 1);
}
#include "frame.hlsli"
