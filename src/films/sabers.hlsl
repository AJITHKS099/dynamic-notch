// Luke against Vader, two and a half minutes: a fighter over a city in the clouds, blades in steam, a window that gives way,
// a hand held out over the abyss, the fall, the throne room with a battle outside, and a fire in the woods.
#define SPP 3
#define SOFT float2(.34, .11)
#include "common.hlsli"
#include "figures.hlsli"

static float t;
#define PARTS 7
#define Place PLACE
#define CamNow K[1]
#define Dark K[1].w
#define Ours K[2]      // his blade, from and to; and the other's
#define Theirs K[3]
#define Lit1 K[4].x
#define Lit2 K[4].y
#define Later K[4].z   // the second time his is green, and he wears black
#define Touch K[5]
#define Cape K[6].xy
#define A K[7]         // what each place has of its own
#define B K[8]
#define LUKE 14
#define VADER 25
#define BITS 40
static const float G = -.36;

float3 stars_(float2 p) { return stars(p * 12 + 5, .28, .066) * float3(.9, .95, 1.1) * 1.2 + stars(p * 21 + 9, .2, .08) * .3; }
// Clouds at sunset, as a floor and as walls.
float3 dusk(float2 p, float drift) {
    float3 c = lerp(lerp(float3(.82, .32, .095), float3(.36, .105, .135), ss(-.15, .14, p.y)), float3(.050, .045, .17), ss(.04, .56, p.y));
    c += float3(1.5, .72, .25) * .42 * exp(-length((p - float2(-.30, -.04)) * float2(.8, 1.6)) * 3.2);
    [loop] for (int i = 0; i < 3; i++) { float2 g = float2(p.x * (1.0 + .4 * i) + drift * (.5 + .5 * i) + i * 5, p.y * 3.1); float n = fbm(g, 4), up = fbm(g + float2(-.12, .32), 3), top = -.06 - .115 * i + .22 * (n - .45) + .10 * n1(p.x * 1.3 + i * 3 + drift), l = saturate(.42 + (n - up) * 3.6); c = lerp(c, lerp(float3(.115, .045, .115), float3(.95, .42, .21), l) * lerp(1, .62, ss(top, -.6, p.y)), ss(top + .02, top - .04, p.y) * .97); }
    return c;
}
// The city: a dish on a stem, with its lights coming on.
void city(inout float3 c, float2 q) {
    float x = abs(q.x), d = max(x - .30 + 1.5 * abs(q.y - .004) * step(0, q.y) , max(q.y - .040, -q.y - .020 + .05 * x)); d = min(d, max(x - .12 + .9 * max(q.y - .03, 0), max(.03 - q.y, q.y - .115 * (1 - x * 4)))); d = min(d, max(x - .050 - .28 * max(-q.y - .16, -.16) * step(q.y, 0) - .0, max(q.y, -q.y - .17))); d = min(d, max(x - .010, max(q.y, -q.y - .30)));
    float3 w = float3(.16, .070, .105) + float3(1.1, .48, .18) * ss(.02, -.28, q.x) * .45; w += float3(1.5, 1.0, .5) * step(.72, h21(floor(q * float2(120, 110)))) * ss(-.03, .05, q.y) * .5; c = lerp(c, w, cut(d, W * 1.3) * .94);
}
// Four wings crossed, seen from behind; and the hunters with their flat sails.
void fighter(inout float3 c, float2 p, float2 o, float z, float roll) {
    float2 q = turn(p - o, roll) / z; [branch] if (dot(q, q) > 2.2) return; float px = W / z; float2 w = abs(q); float wing = max(abs(w.y - .30 * w.x) - .030, w.x - .92), body = min(length(q) - .14, max(abs(w.y) - .10, w.x - .20)), gun = length(w - float2(.92, .276)) - .050, eng = length(w - float2(.27, .081)) - .115;
    c = lerp(c, lit(float3(.52, .50, .50), float3(-.4, .6, .7)), cut(min(wing, body), px)); c = lerp(c, lit(float3(.58, .11, .06), float3(-.3, .6, .7)), cut(max(wing, abs(w.x - .58) - .07), px)); c = lerp(c, .09, cut(min(gun, eng), px)); c += float3(1.7, .55, .45) * (1.3 * ss(.085, .02, length(w - float2(.27, .081))) + .28 * exp(-length(w - float2(.27, .081)) * 7));
}
void hunter(inout float3 c, float2 p, float2 o, float z, float roll) {
    float2 q = turn(p - o, roll) / z; [branch] if (dot(q, q) > 2.5) return; float px = W / z; float2 w = abs(q); float sail = max(abs(w.x - .62) - .05, max(w.y - .78, w.y * .5 + w.x * .0 - .5)), d = min(min(length(q) - .25, max(w.y - .07, w.x - .6)), sail); c = lerp(c, lit(float3(.17, .18, .22), normalize(float3(q.x, .6, .6))) , cut(d, px)); c = lerp(c, .01, cut(length(q) - .15, px)); c += float3(.3, .4, .6) * .25 * ss(.02, .0, abs(length(q) - .15));
}
float3 freezing(float2 p) {
    float2 b = beyond(2.2); float3 c = lerp(float3(.13, .040, .012), float3(.008, .018, .050), ss(-.30, .12, b.y));
    // Pipes and ribs in the dark, blue light between them.
    float x = b.x * 5.2, n = floor(x), u = frac(x) - .5, r = .16 + .20 * h11(n + 3); float3 nn = bulge(float2(clamp(u / r, -1, 1), 0)); float pipe = ss(r + .03, r, abs(u));
    c = lerp(c, float3(.045, .060, .095) * (.35 + .9 * saturate(nn.x * -.5 + nn.z * .5)) + float3(.55, .17, .035) * ss(.0, -.40, b.y) * .5 + .05 * step(.86, frac(b.y * 9 + n * .37)), pipe * .9);
    c += float3(.10, .38, 1.0) * ss(.05, .0, abs(u - .48)) * step(.4, h11(n + 8)) * (.6 + .3 * sin(T * 1.3 + n)) * ss(.5, .1, abs(b.y - .05)); float lamp = length((b - float2(.40, .27)) * float2(1, 1.6)) ; c += float3(.35, .60, 1.2) * .24 * exp(-lamp * 4);
    // The round platform, steps up to it, and the glow of the pit below.
    float y = G + .010 + .060 * ss(.335, .36, p.x), d = y - p.y; float2 g = float2(p.x, d * 4.4); float ring = length(g - float2(0, .40));
    float3 floor_ = float3(.030, .034, .050) + float3(1.3, .42, .07) * (.75 * ss(.022, .0, abs(ring - .40)) + .50 * ss(.016, .0, abs(ring - .24)) + .35 * ss(.10, .0, abs(frac(atan2(g.y - .4, g.x) / TAU * 16) - .5)) * step(ring, .40) * step(.24, ring)) + float3(.9, .30, .05) * .22 * exp(-ring * 2.5);
    floor_ = lerp(floor_, float3(.05, .07, .11) + float3(.25, .5, 1.1) * .35 * step(.72, frac(d * 62)), step(.345, p.x) * step(.0, d)); c = lerp(c, floor_, cut(-d, W * 1.5));
    // Steam, and when a pipe bursts, a wall of it.
    float2 v = float2(p.x * 2.4 + T * .06, p.y * 3 - T * .28); float st = fbm(v, 4); c = lerp(c, lerp(float3(.62, .26, .10), float3(.16, .30, .55), ss(-.35, .25, p.y)), ss(.42, .85, st + .35 * ss(-.05, -.45, p.y)) * .62);
    float jet = ss(.05 + .30 * max(p.y + .36, 0), .0, abs(p.x - .36 - .05 * sin(T * 3 + p.y * 9))) * ss(.45, -.3, p.y); c = lerp(c, float3(.55, .62, .72), jet * A.z * (.35 + .8 * n2(float2(p.x * 16, p.y * 9 - T * 7)))); return c;
}
float3 corridor(float2 p) {
    float2 b = beyond(1.25); float3 c = float3(.020, .024, .034) * (1 + .7 * step(.5, frac(b.x * 3.2)) + .5 * step(.93, frac(b.y * 7))); c += float3(.9, .12, .05) * step(.955, frac(b.x * 3.2 + .5)) * step(abs(b.y - .22), .11) * .8; c += float3(.25, .55, 1.1) * .55 * step(.90, h21(floor(b * float2(40, 34)))) * step(abs(b.y + .05), .09) * step(.36, abs(b.x + .3));
    float2 q = b - float2(-.30, .05); float r = length(q), a = atan2(q.y, q.x); float spoke = abs(frac(a / TAU * 8) - .5) / 8 * TAU * r, frame_ = min(abs(r - .345) - .020, max(min(abs(r - .18) - .007, spoke - .0065), r - .345));
    [branch] if (r < .36) { float3 sky = dusk(float2(b.x * .8 + .2, b.y * .9 - .02), T * .05); c = lerp(c, sky, cut(r - .345, W)); [branch] if (A.x > 0) frame_ = lerp(frame_, max(frame_, .018 + .03 * n1(a * 5) - abs(r - .345)), A.x); }
    c += float3(1.0, .42, .18) * .16 * exp(-max(r - .33, 0) * 5) * step(.33, r); c = lerp(c, float3(.055, .050, .065) + float3(.9, .36, .15) * .30 * ss(.0, -.012, frame_), cut(frame_, W));
    float d = G + .008 - p.y; c = lerp(c, float3(.016, .018, .026) + float3(1.0, .42, .18) * .30 * exp(-sq((p.x + .30) * 2.2)) * exp(-d * 9) * (.5 + .5 * step(.5, frac(p.x * 7 + d * 3))), cut(-d, W * 1.5));
    // The storm outside pulls everything out.
    c += A.y * (1 - .6 * A.y) * float3(.7, .45, .35) * ss(.62, .95, n2(float2(p.x * 3 + T * 14, p.y * 40))) * .5; return c;
}
float3 shaft(float2 p) {
    float2 b = beyond(5); float3 c = lerp(float3(.020, .045, .105), float3(.006, .010, .030), ss(.5, -.4, b.y));
    // Rows of lights, tier over tier, around an endless hole.
    [loop] for (int i = 0; i < 2; i++) { float2 v = beyond(6 - 2.6 * i) * (1 + .5 * i); float curve = .16 * sq(v.x) * (.6 + .6 * i); float2 g = float2(v.x * (16 - 4 * i), (v.y + curve) * (13 - 3 * i)), id = floor(g), e = g - id - .5; c += lerp(float3(.45, .75, 1.3), float3(1.2, .8, .5), step(.85, h21(id))) * step(.70, h21(id + 4)) * ss(.34, .05, max(abs(e.x) * .8, abs(e.y) * 2.2)) * (.14 + .22 * i); c *= 1 - .35 * ss(.10, .0, abs(frac(v.x * (2.2 - .6 * i) + .5) - .5)); }
    c += float3(.20, .42, .85) * .20 * exp(-abs(b.x) * 1.4) * (.6 + .6 * fbm(float2(b.x * 3, b.y * 2 - T * .25), 3));
    // The bridge, and the vane at its end.
    float2 q = p - float2(0, G); float br = max(abs(q.y + .020) - .020, -q.x - .58), rail = min(box(float2(frac(q.x * 4.5) - .5, 0), float2(.02, 9)), abs(q.y - .115) * 9 - .05); float3 st = float3(.075, .085, .11) + float3(.25, .5, 1.0) * .35 * ss(-.006, .0, q.y + .0);
    c = lerp(c, st * (.7 + .5 * step(.5, frac(q.x * 11))), cut(br, W)); float pod = min(length((q - float2(-.66, -.01)) * float2(1, 1.5)) - .085, max(abs(q.x + .66) - .010, abs(q.y - .10) - .14)); pod = min(pod, abs(length((q - float2(-.66, .11)) * float2(1, 1.1)) - .060) - .007); c = lerp(c, lit(float3(.15, .165, .20), normalize(float3((q.x + .66) * 6, .5, .7))), cut(pod, W)); c += float3(1.5, .25, .1) * 1.2 * exp(-dot(q - float2(-.66, .245), q - float2(-.66, .245)) * 5000) * step(.5, frac(T * .9)); return c;
}
float3 falling(float2 p) {
    float u = A.x, out_ = ss(1.9, 2.8, u); float3 c = lerp(shaft(float2(p.x, p.y - u * u * .5)) * (1 - .8 * ss(0, .6, u)), 0, 0);
    { float2 g = float2(p.x * 9, p.y * 2.2 - u * 6), id = floor(g); c = lerp(c, float3(.01, .02, .05) + float3(.40, .70, 1.3) * step(.55, h21(id)) * ss(.30, .05, abs(frac(g.x) - .5)) * ss(.5, .1, abs(frac(g.y) - .5)) * (1 - .5 * exp(-abs(p.x) * 3)), ss(.25, .8, u)); }
    [branch] if (out_ > 0) {
        float3 s = dusk(float2(p.x * .9, p.y + .16), T * .03) * float3(.72, .62, .95); float2 q = p - float2(0, .46 - .0 * u); float under = q.y + .10 + (Half > 1.3 ? .045 : .55) * q.x * q.x; s = lerp(s, float3(.060, .045, .085) + float3(.95, .45, .22) * .22 * ss(.05, .0, abs(under)) + float3(1.2, .8, .4) * step(.86, h21(floor(p * float2(36, 44)))) * ss(.0, .10, under) * .35, cut(-under, W * 2));
        // The vane he holds on to.
        float2 v = p - float2(0, .12); float va = min(max(abs(v.x) - .0075, abs(v.y - .04) - .21), min(max(abs(v.y + .155) - .0060, abs(v.x) - .11), max(abs(v.y + .06) - .005, abs(v.x) - .065))); s = lerp(s, float3(.11, .085, .12) + float3(.9, .4, .2) * .25 * step(v.x, 0), cut(va, W)); c = lerp(c, s, out_);
    }
    // And a ship that turns round for him.
    [branch] if (A.y > 0) { float2 q = (p - A.zw) / .30; float r = length(q * float2(1, 2.5)), d = (r - 1) * .35; d = min(d, max(abs(abs(q.x + .0) - .20) - .15, max(-q.y - .05, q.y - .10)) + 9); d = min(d, box(q - float2(-1.02, .0), float2(.26, .10))); d = max(d, -box(q - float2(-1.14, .0), float2(.16, .022))); d = min(d, length((q - float2(.20, .40)) * float2(1, 1.2)) - .13); float2 g = floor(q * float2(9, 22)); c = lerp(c, lit(lerp(float3(.36, .35, .36), float3(.50, .49, .48), h21(g)), normalize(float3(q.x * .5, q.y * 2.2 + .25, .7))) * .95, cut(d, W / .30) * ss(.0, .3, A.y)); c += float3(.45, .75, 1.6) * (1.6 * ss(.05, .0, abs(q.y)) * ss(.70, .80, q.x) * step(r, 1.02) + .45 * exp(-length((q - float2(1.0, 0)) * float2(.8, 2)) * 3.2)); c += float3(1.4, 1.2, .8) * exp(-dot(q - float2(.20, .42), q - float2(.20, .42)) * 90); }
    return c;
}
float3 throne(float2 p) {
    float2 b = beyond(1.5); float3 c = float3(.016, .017, .027) * (1 + .6 * step(.5, frac(b.x * 1.7 + .2)));
    // A window like a wheel, and behind it ships that burn.
    float2 q = b - float2(.50, .06); float r = length(q), a = atan2(q.y, q.x); float sp = abs(frac(a / TAU * 8 + .5) - .5) / 8 * TAU * r, fr = min(abs(r - .47) - .022, max(min(sp - .0085, min(abs(r - .30) - .008, abs(r - .14) - .010)), r - .47));
    [branch] if (r < .48) {
        float2 v = b * 1.3; float3 s = stars_(v) + float3(.05, .16, .10) * ss(.5, -.1, length(b - float2(.75, -.30))) * 1.2; float2 m = b - float2(.77, -.34); float mr = length(m); s = lerp(s, float3(.05, .22, .11) * (.4 + 1.3 * saturate(.5 + m.y * 2 - m.x)) * (.6 + .7 * fbm(m * 9 + 3, 3)), cut(mr - .30, W * 2));
        [loop] for (int i = 0; i < 4; i++) {
            float2 o = float2(.22 + .22 * i + .05 * sin(T * .07 + i), .25 - .11 * (i % 2u) - .05 * i), e = b - o; float z = .085 - .012 * i; e /= z; float hull = max(abs(e.y) - .16 * (1 - e.x) * .55, abs(e.x) - 1); s = lerp(s, float3(.13, .14, .17) * (.7 + .6 * step(0, e.y)), cut(hull, W * 1.5 / z)); 
            float u = frac(T * (.9 + .13 * i) + i * .37), id = floor(T * (.9 + .13 * i) + i * .37); float2 f = o + float2(-.07, 0), to = float2(.2 + .6 * h11(id + i * 7), .32 * h11(id + 3 + i) - .05), h = lerp(f, to, u), dd = normalize(to - f) * .030; s += (i % 2u ? float3(1.6, .25, .12) : float3(.25, 1.5, .35)) * 1.6 * ss(W * 1.4, 0, seg(b, h, h + dd).x) * step(u, .95);
            float k = max(u - .55, 0), fl = step(.55, u) * step(.55, h11(id + i * 3.1)); s += fl * float3(1.7, .8, .3) * exp(-k * 7) * (1.6 * exp(-dot(b - to, b - to) * 2600 / (1 + k * 8)) + .5 * exp(-length(b - to) * 26));
        }
        c = lerp(c, s, cut(r - .47, W));
    }
    c = lerp(c, float3(.040, .044, .060) + float3(.16, .24, .40) * .35 * ss(.0, -.014, fr), cut(fr, W)); c += float3(.10, .17, .30) * .22 * exp(-max(r - .45, 0) * 4) * step(.45, r);
    // His guards, in red from head to foot.
    [branch] if (Half > 1.3) { float2 v = float2(abs(p.x - .55) - 1.75, p.y - G); v.x = abs(v.x) < .6 ? abs(v.x) - .19 : v.x; float gd = max(abs(v.x) - .050 - .05 * saturate(.34 - v.y), max(-v.y, v.y - .34)); gd = min(gd, length((v - float2(0, .385)) * float2(1, .78)) - .050); c = lerp(c, lit(float3(.50, .020, .022), normalize(float3(v.x * 9, .2, .8))) * (.7 + .5 * n1(v.x * 90)), cut(gd, W)); c = lerp(c, .01, cut(box(v - float2(0, .385), float2(.022, .006)), W)); }
    // Steps, the floor with its long reflections, and the seat.
    float d = G + .008 + .035 * step(.56, p.x) + .035 * step(.66, p.x) - p.y; c = lerp(c, float3(.020, .022, .032) + float3(.15, .24, .42) * .30 * exp(-sq((p.x - .4) * 1.3)) * exp(-d * 7) * (.5 + .5 * ss(.3, .7, n1(p.x * 30))), cut(-d, W * 1.5));
    float2 h = p - float2(.79, G + .10); c = lerp(c, float3(.026, .028, .040) + float3(.15, .22, .35) * .25 * ss(-.01, 0, max(abs(h.x) - .075, abs(h.y - .14) - .26)), cut(max(abs(h.x) - .075 - .03 * h.y, abs(h.y - .14) - .26), W)); return c;
}
// The one in the hood: pale face, pale hands, and what comes out of them.
void emperor(inout float3 c, float2 p) {
    [branch] if (A.w <= 0) return; float2 o = A.xy, q = (p - o) / .46; [branch] if (abs(q.x) > .5 || q.y > 1 || q.y < -.5) return; float px = W / .46;
    float robe = max(abs(q.x) - .155 - .22 * max(.45 - q.y, 0) * .55, max(-q.y - .02, q.y - .60)); robe = smin(robe, length((q - float2(-.015, .66)) * float2(1, .84)) - .125, .05); float3 n = normalize(float3(q.x * 3.2, .35, .8)); c = lerp(c, Line, cut(robe - .018, px)); c = lerp(c, lit(float3(.045, .042, .055), n) * (.7 + .6 * ss(.3, .8, n1(q.x * 26 + q.y * 4))), cut(robe, px));
    float fa = length((q - float2(-.060, .645)) * float2(1.15, .9)) - .070; c = lerp(c, lit(float3(.72, .66, .60), float3(-.4, .3, .86)) * .9, cut(fa, px)); c += float3(1.5, .9, .15) * ss(.020, .008, min(length(q - float2(-.088, .655)), length(q - float2(-.042, .655)))); c = lerp(c, .04, cut(box(q - float2(-.070, .600), float2(.026, .005)), px));
    [loop] for (int i = 0; i < 2; i++) { float2 s = float2(-.10, .50 - .03 * i), e = float2(-.30 - .03 * i, .47 + .07 * i); limb(c, q, s, lerp(s, e, .55) + float2(0, -.03), e, float3(.055, .060, .035), float3(.045, .042, .055), float3(.045, .042, .055), float3(.72, .66, .60), .80, .012, 1); }
}
float3 wood(float2 p) {
    float2 b = beyond(4); float3 c = lerp(float3(.022, .040, .062), float3(.006, .012, .034), ss(-.1, .5, b.y)) + stars_(b) * ss(-.05, .2, b.y); float fl = .85 + .3 * n1(T * 7) * .6;
    // Fireworks over the trees: it is over.
    [loop] for (int i = 0; i < (Half > 1.3 ? 7 : 4); i++) { float per = 2.3 + .37 * i, v = T / per + i * .31, id = floor(v), u = frac(v) * per; float2 o = float2(Half > 1.3 ? lerp(-1.8, 2.8, h11(id * 3.3 + i)) : lerp(-.75, .75, h11(id * 3.3 + i)), .20 + .20 * h11(id + i * 5)), e = b - o + float2(0, .05 * u * u); float r = length(e), a = atan2(e.y, e.x) / TAU * 16 + i, R = .20 * (1 - exp(-u * 2.6)) * (.8 + .4 * h11(floor(a) + id)); float3 hue = .5 + .5 * cos(TAU * (float3(0, .33, .67) + h11(id + i * 2.7))); c += A.x * (hue + .15) * (ss(.5, .0, abs(frac(a) - .5) * r * 9) * ss(.030, .0, abs(r - R)) * 2.2 + .12 * exp(-r * 8)) * ss(1.9, .2, u); }
    [loop] for (int k = 0; k < 2; k++) { float2 v = beyond(2.6 - .9 * k); float x = v.x * (2.3 - .5 * k) + k * 3.3, n = floor(x), u = frac(x) - .5 - .24 * (h11(n + k * 9) - .5), wd = .085 + .060 * h11(n * 1.9 + k); float tr = abs(u) - wd * (1 + .30 * exp(-(v.y + .36) * 7)); float bark = n2(float2(u * 30, v.y * 4 + n)) ; float3 w = float3(.038, .027, .022) * (.4 + bark) + float3(1.3, .42, .09) * fl * exp(-abs(v.x) * 2.3) * (.05 + .22 * bark * ss(.0, -wd, v.x > 0 ? u : -u)) * exp(-max(v.y + .2, 0) * 2.2);
        // Huts and bridges between the trunks, with a light in each.
        float2 hut = float2(u, v.y - .12 - .12 * h11(n + 5)); float hd = max(abs(hut.x) - .24 + .5 * max(hut.y, 0), max(-hut.y - .055, hut.y - .12)); if (k == 0) { c = lerp(c, lerp(float3(.060, .040, .028), float3(1.5, .72, .20), cut(box(hut + float2(.05, .01), float2(.045, .026)), W * 2)), cut(hd, W * 2)); c = lerp(c, .02, cut(abs(v.y - .060 - .05 * sq(frac(x) - .5) * 4 + .02) - .004, W)); }
        c = lerp(c, w, cut(tr / (2.3 - .5 * k), W * 1.5)); }
    float d = G + .012 + .015 * n1(p.x * 7) - p.y; c = lerp(c, (float3(.016, .026, .016) + float3(1.1, .38, .08) * fl * .30 * exp(-abs(p.x) * 3.2)) * (.5 + .9 * n2(float2(p.x * 40, p.y * 26))), cut(-d, W * 2));
    // The pyre.
    float2 q = p - float2(0, G + .02); float logs = 9; [loop] for (int l = 0; l < 4; l++) logs = min(logs, abs(q.y - .018 - .030 * l) * 1 + max(abs(q.x + .01 * sin(l * 9.)) - .15 + .012 * l, 0) - .013); c = lerp(c, float3(.14, .060, .025) * (.5 + fl), cut(logs, W));
    float n = n2(float2(q.x * 15, q.y * 6 - T * 2.6)) * .6 + n2(float2(q.x * 34, q.y * 13 - T * 5)) * .4, h = q.y - .10, f = abs(q.x + (n - .5) * .07) - .125 * (1 - saturate(h / (.27 + .10 * n1(T * 3)))) * ss(-.07, .02, h); float in_ = ss(.02, -.06, f) * step(-.05, h); c = lerp(c, lerp(float3(1.5, .30, .02), float3(2.4, 1.5, .45), ss(.15, .9, in_ * (1.2 - 2.4 * h) + .4 * n - .2)), in_ * ss(.0, .25, in_ + n * .3)); c += float3(1.3, .44, .08) * fl * .42 * exp(-length(q - float2(0, .14)) * 4.2); return c;
}

void hair_(inout float3 c, float2 q, int f, float3 tone, float px) { float d = max(length((q - float2(-.10, .12)) * float2(.96, .92)) - 1.06, -(length((q - float2(.60, -.42)) * float2(1, .90)) - .98)); d = max(d, -q.y - .55); d += .05 * sin(atan2(q.y, q.x) * 17); c = lerp(c, Line, cut(max(d - Pen / .112, -q.y - .6), px) * Seen(f)); c = lerp(c, lit(tone, normalize(float3(q.x * .6 * Face(f), q.y * .7, .6))) * (.75 + .5 * ss(.3, .7, n1(atan2(q.y, q.x) * 9))), cut(d, px) * Seen(f)); }
void luke(inout float3 c, float2 p, int f) {
    [branch] if (!near_by(p, f)) return;
    float3 skin = float3(.95, .64, .46); Wear w; w.chest = Later > .5 || Place == 6 ? float3(.042, .044, .056) : float3(.50, .41, .27); w.belt = float3(.14, .085, .045); w.sleeve = w.chest; w.arm = w.chest * .95; w.hand = skin; w.glove = .86; w.thigh = Later > .5 || Place == 6 ? float3(.034, .035, .045) : float3(.40, .32, .20); w.shin = w.thigh; w.foot = float3(.060, .045, .034); w.boot = .30; w.stout = .98;
    arm(c, p, f, w, true); leg(c, p, f, w, true); leg(c, p, f, w, false); torso(c, p, f, w);
    float px = headpx(f); float2 q = heading(p, f); skull(c, p, f, skin, float3(.30, .17, .07), .06, .9); hair_(c, q, f, float3(.62, .36, .12), px); arm(c, p, f, w, false);
}
void vader(inout float3 c, float2 p, int f) {
    float z = Tall(f), k = Seen(f); float3 black_ = float3(.022, .023, .030);
    [branch] if (k > 0 && length(p - lerp(Neck(f), Cape, .5)) < .52 * z) { float2 a = Neck(f) - float2(0, .02 * z), d = Cape - a; float l = max(length(d), .01); d /= l; float2 q = float2(dot(p - a, d), dot(p - a, float2(-d.y, d.x))); float u = q.x / l, h = (.100 + .11 * u) * z, e = max(abs(q.y - .012 * z * sin(u * 6 - T * 2.2) * u) - h, max(-q.x - .03 * z, q.x - l)); c = lerp(c, Line, cut(e - Pen * z, W) * k); c = lerp(c, lit(black_ * .8, normalize(float3(sin(q.y / z * 40 + sin(T) + u * 2) * .7, .1, .8))) + Rim * .10 * ss(-.02, .0, e), cut(e, W) * k); }
    [branch] if (!near_by(p, f)) return;
    Wear w; w.chest = black_; w.belt = black_ * .6; w.sleeve = black_; w.arm = black_; w.hand = black_ * .7; w.glove = .45; w.thigh = black_; w.shin = black_; w.foot = black_ * .7; w.boot = .25; w.stout = 1.22;
    arm(c, p, f, w, true); leg(c, p, f, w, true); leg(c, p, f, w, false); torso(c, p, f, w);
    // The box on his chest, with its lights.
    float2 up = normalize(Neck(f) - Hip(f)), o = p - lerp(Hip(f), Neck(f), .60) - float2(Face(f) * .035 * z, 0); float2 g = float2(dot(o, float2(up.y, -up.x)), dot(o, up)) / z; float bx = box(g, float2(.046, .034)) - .004; c = lerp(c, lit(float3(.075, .078, .090), float3(0, .3, .95)), cut(bx, W / z) * k); float2 id = floor(g * float2(36, 50)); c += k * cut(bx + .008, W / z) * step(.45, h21(id + floor(T * 1.5) * 3)) * (h21(id + 2) < .4 ? float3(1.5, .12, .08) : h21(id + 2) < .7 ? float3(.15, 1.2, .3) : float3(.3, .5, 1.5)) * .9;
    c = lerp(c, lit(float3(.20, .20, .22), float3(0, .2, .98)), cut(box(p - Hip(f) - up * .012 * z, float2(.030, .012) * z), W) * k);
    // The mask and the helmet that spreads over the shoulders.
    float2 q = heading(p, f); float px = headpx(f); float dome = length(q * float2(.90, .88) - float2(-.04, .06)) - 1.06, flare = max(abs(q.x + .10) - 1.12 - .42 * saturate(-q.y + .1), max(q.y - .15, -q.y - .98)), d = min(max(dome, -q.y - .1), flare); float mask = max(length((q - float2(.42, -.30)) * float2(.96, .86)) - .74, -q.y - 1.02); float al = min(d, mask);
    c = lerp(c, Line, cut(al - Pen / .112, px) * k); float3 n = normalize(float3(q.x * .62 * Face(f), q.y * .6 + .2, .62)); c = lerp(c, lit(black_ * 1.5, n) + Rim * .35 * ss(-.20, .0, d) * ss(-.2, .8, q.y) + .55 * (Key + Fill) * exp(-dot(q - float2(.22, .66), q - float2(.22, .66)) * 13), cut(d, px) * k);
    c = lerp(c, lit(float3(.040, .042, .052), normalize(float3((q.x - .4) * Face(f), q.y + .3, .7))), cut(mask, px) * k); [loop] for (int i = 0; i < 2; i++) { float2 e = q - float2(i ? .82 : .28, -.10); e.x /= i ? .65 : 1; float r = length(e * float2(1, 1.25)); c = lerp(c, .004, cut(r - .19, px) * k); c += k * (Key + Rim) * .35 * exp(-dot(e - float2(-.05, .07), e - float2(-.05, .07)) * 130); }
    float gr = max(abs(q.x - .56) - .02 - .32 * saturate(-q.y - .30), max(q.y + .34, -q.y - .80)); c = lerp(c, lerp(float3(.010, .010, .014), float3(.16, .165, .18) * (Key + Fill), step(.5, frac(q.x * 7))), cut(gr, px) * k); arm(c, p, f, w, false);
}
void saber(inout float3 c, float2 p, float4 b, float on, float3 col) {
    [branch] if (on <= 0) return; float2 s = seg(p, b.xy, b.zw); float hum = .92 + .08 * sin(T * 53); c += col * hum * (1.5 * exp(-sq(s.x / .016)) + .42 * exp(-s.x * 17)); c = lerp(c, 2.6, cut(s.x - .0068, W * 1.3)); float2 d = normalize(b.zw - b.xy + 1e-5); c = lerp(c, lit(float3(.30, .31, .34), float3(-.2, .5, .8)), cut(seg(p, b.xy - d * .060, b.xy - d * .004).x - .0085, W));
}

float4 paint(float2 p, float k) {
    t = K[0].x; HELD(CamNow, p)
    float3 c, blue = Later > .5 ? float3(.16, 1.25, .22) : float3(.12, .38, 1.6), red = float3(1.6, .070, .040); KeyFrom = float3(-.45, .55, .70);
    if (Place == 0) { c = dusk(p, t * .10); city(c, (beyond(1.1) - float2(.46, .05)) / (.55 + .65 * ss(0, 9.6, t))); Key = float3(1.1, .62, .36); Fill = float3(.24, .15, .22);
        fighter(c, p, A.xy, A.z, A.w); [loop] for (int i = 0; i < 2; i++) { float2 o = B.xy + float2(-.20, .09) * i; hunter(c, p, o, B.z * (1 - .15 * i), .3 * sin(t * 1.3 + i * 2)); float u = frac(B.w + .5 * i); float2 h = lerp(o, A.xy + float2(.1, .03 * sin(t * 9)), u), d = normalize(A.xy - o) * .05; c += float3(.25, 1.6, .35) * 1.9 * ss(W * 1.6, 0, seg(p, h, h + d).x); } }
    else if (Place == 1) { c = freezing(p); Key = float3(.48, .60, .92); Fill = float3(.17, .085, .050); Rim = float3(1.3, .46, .10) * .75; }
    else if (Place == 2) { c = corridor(p); Key = float3(.95, .50, .30); Fill = float3(.085, .085, .13); Rim = float3(.35, .5, 1.0) * .5; }
    else if (Place == 3) { c = shaft(p); Key = float3(.55, .72, 1.05); Fill = float3(.075, .090, .15); Rim = float3(.5, .8, 1.5) * .8; }
    else if (Place == 4) { c = falling(p); Key = float3(.90, .55, .42); Fill = float3(.17, .13, .22); }
    else if (Place == 5) { c = throne(p); Key = float3(.42, .52, .80); Fill = float3(.060, .066, .105); Rim = float3(.45, .6, 1.1) * .6; emperor(c, p); }
    else { c = wood(p); Key = float3(1.15, .55, .22); Fill = float3(.060, .075, .11); KeyFrom = float3(Hip(LUKE).x < p.x ? .55 : .55, .30, .78); }
    // Their blades light whatever is near them.
    Rim += (blue * Lit1 * .30 + red * Lit2 * .30);
    if (Place == 6) {
        // Those who are no longer there, in a light of their own, look on.
        [branch] if (A.y > 0) [loop] for (int i = 0; i < 3; i++) { float2 o = p + float2(-.02 + .165 * (i - 1) - (Half > 1.3 ? .15 : 0), .02 * (i == 1)); float2 a = Hip(VADER), h = Head(VADER) - float2(0, .05), q = o; float d = seg(q, float2(a.x, G + .03), h - float2(0, .14)).x - .062 - .05 * ss(h.y - .1, G, q.y); d = min(d, length((q - h) * float2(1, .9)) - (i == 1 ? .050 : .056)); if (i == 1) d = min(d, length((q - h + float2(0, .12)) * float2(1, .8)) - .070); c += A.y * float3(.22, .50, 1.1) * (.62 * ss(.004, -.05, d) * (.6 + .5 * n2(o * 24 + T * .4)) + .9 * ss(.012, .0, abs(d)) + .30 * exp(-max(d, 0) * 15)); }
        luke(c, p, LUKE);
    } else { vader(c, p, VADER); if (Place == 1 || Place == 5) luke(c, p, LUKE); else luke(c, p, LUKE); saber(c, p, Theirs, Lit2, red); saber(c, p, Ours, Lit1, blue); }
    // The old man's lightning, first on the son, then on the father.
    if (Place == 5 && A.z > 0) { float2 a = A.xy + float2(-.14, .23), to = B.x > .5 ? Head(VADER) : Hip(LUKE) + float2(.02, .05); [loop] for (int i = 0; i < 4; i++) c += A.z * .9 * spark(p, a + float2(0, .03 * (i % 2u)), to + .06 * float2(sin(i * 2.1 + floor(T * 13)), cos(i * 3.7 + floor(T * 11))), i * 3 + floor(T * 19), float3(.38, .50, 1.6)); c += A.z * float3(.30, .42, 1.3) * (.55 * exp(-length(p - to) * 7) + .30 * exp(-length(p - a) * 8)) * (.7 + .5 * h11(floor(T * 23))); }
    if (Place == 5 && B.y > 0) { float2 e = p - float2(.95, G - .05); c += B.y * float3(.35, .55, 1.6) * (1.3 * exp(-abs(e.x) * 5) * (.5 + .7 * n1(p.x * 20 + T * 9)) + .7 * exp(-length(e) * 2)); }
    if (Place == 3 && A.y > 0) c += A.y * float3(.5, .12, .10) * .10 * exp(-length(p - Hand(VADER)) * 9); // a hand held out
    int2 w = those(BITS, p.x);
    [loop] for (int n = w.x; n < w.y; n++) { float2 e = p - K[n].xy; float r = K[n].z; if (K[n].w > 50) { c += float3(2.6, .9, .18) * exp(-dot(e, e) / max(r * r, 1e-7)) * step(.0005, r); continue; } float2 q = turn(e, K[n].w * 2.3 + T * 4); float g = K[n].w < 29 ? box(q, float2(r, r * .7)) : max(abs(q.x) + abs(q.y) * .6 - r, -1); c = lerp(c, K[n].w < 29 ? lit(float3(.19, .20, .24), normalize(float3(q / r * .6, .8))) : float3(.8, .5, .4) * (.5 + .6 * h11(K[n].w)), cut(g, W) * (K[n].w < 29 ? 1 : .6)); }
    c += blow(p, Touch.xy, Touch.z, Touch.w, lerp(float3(1.3, 1.1, .9), blue + red, .25));
    c *= 1 - Dark; return float4(c, 1);
}
#include "frame.hlsli"
