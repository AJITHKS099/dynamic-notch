// Figures: eleven numbers each, from `Body::put`. Every part is round, takes the light from one side, and has a line round it.
static float3 KeyFrom = float3(-.56, .58, .59), Key = float3(1.1, 1.0, .9), Fill = float3(.22, .24, .30), Rim = 0; // the light on them
static float2 RimFrom = float2(.8, .6);
static float3 Line = float3(.010, .008, .014);  // the colour of that line
static float Pen = .011;                        // and its width, in body heights

#define At_(f, i) K[(f) + (i)]
#define Hip(f) K[(f) + 1].xy
#define Neck(f) K[(f) + 1].zw
#define Head(f) K[(f) + 2].xy
#define Face(f) K[(f) + 2].z
#define Tall(f) K[(f) + 2].w
#define Seen(f) K[(f) + 3].z
#define More(f) K[(f) + 3].w
#define Hand(f) K[(f) + 5].xy
#define Hand2(f) K[(f) + 6].zw

// What someone wears: on the chest, the upper arm, the lower arm, the hand, the thigh, the shin and the foot; where on the
// lower arm the glove begins and on the shin the boot; and how stout they are.
struct Wear { float3 chest, belt, sleeve, arm, hand, thigh, shin, foot; float glove, boot, stout; };

// Light on something round that looks toward `n`: three tones, as in a drawn film, and an edge of light from behind.
float3 lit(float3 c, float3 n) {
    float d = dot(n, KeyFrom);
    return c * (Fill * (1.1 + .5 * n.y) + Key * (.62 * ss(-.10, .22, d) + .42 * ss(.45, .80, d))) + Rim * ss(.25, .95, 1 - n.z) * ss(.1, .7, dot(n.xy, RimFrom));
}
float3 bulge(float2 e) { return float3(e, sqrt(saturate(1 - dot(e, e)))); }

// Two limbs that meet in a joint, and what is at the end of the second. `r`: how thick at the three joints.
void limb(inout float3 c, float2 p, float2 a, float2 b, float2 e, float3 r, float3 one, float3 two, float3 end, float from, float pen, float k) {
    float2 s = seg(p, a, b), v = seg(p, b, e);
    float r1 = lerp(r.x, r.y, s.y), r2 = lerp(r.y, r.z, v.y), d1 = s.x - r1, d2 = v.x - r2, d = min(d1, d2);
    [branch] if (d > pen + W) return;
    bool first = d1 < d2;
    float2 n = first ? (p - lerp(a, b, s.y)) / r1 : (p - lerp(b, e, v.y)) / r2;
    c = lerp(c, Line, cut(d - pen, W) * k);
    c = lerp(c, lit(first ? one : v.y > from ? end : two, bulge(n)), cut(d, W) * k);
}
void knob(inout float3 c, float2 p, float2 a, float r, float3 col, float pen, float k) {
    float2 e = (p - a) / r; float d = (length(e) - 1) * r;
    [branch] if (d > pen + W) return;
    c = lerp(c, Line, cut(d - pen, W) * k);
    c = lerp(c, lit(col, bulge(e)), cut(d, W) * k);
}
void shoe(inout float3 c, float2 p, float2 a, float2 b, float r, float3 col, float pen, float k) {
    float2 s = seg(p, a, b); float d = s.x - r * (1 - .25 * s.y);
    [branch] if (d > pen + W) return;
    c = lerp(c, Line, cut(d - pen, W) * k);
    c = lerp(c, lit(col, bulge((p - lerp(a, b, s.y)) / r)), cut(d, W) * k);
}
bool near_by(float2 p, int f) { return Seen(f) > 0 && all(p > K[f].xy) && all(p < K[f].zw); }

// The parts from the back to the front. A film draws head, hair and cape in between.
void arm(inout float3 c, float2 p, int f, Wear w, bool far) {
    float z = Tall(f), k = Seen(f), g = far ? .74 : 1, pen = Pen * z; float2 a = far ? K[f + 5].zw : K[f + 4].xy, b = far ? K[f + 6].xy : K[f + 4].zw, e = far ? K[f + 6].zw : K[f + 5].xy;
    limb(c, p, a, b, e, float3(.046, .037, .029) * z * w.stout, w.sleeve * g, w.arm * g, w.hand * g, w.glove, pen, k);
    knob(c, p, e + normalize(e - b + 1e-6) * .014 * z, .038 * z * lerp(1, w.stout, .5), w.hand * g, pen, k);
}
void leg(inout float3 c, float2 p, int f, Wear w, bool far) {
    float z = Tall(f), k = Seen(f), g = far ? .74 : 1, pen = Pen * z; int i = f + (far ? 9 : 7);
    shoe(c, p, K[i + 1].xy, K[i + 1].zw, .036 * z, w.foot * g, pen, k);
    limb(c, p, K[i].xy, K[i].zw, K[i + 1].xy, float3(.066, .050, .036) * z * w.stout, w.thigh * g, w.shin * g, w.foot * g, w.boot, pen, k);
}
void torso(inout float3 c, float2 p, int f, Wear w) {
    float z = Tall(f), k = Seen(f), pen = Pen * z; float2 a = Hip(f), b = Neck(f), up = normalize(b - a + 1e-6), s = seg(p, a + up * .012 * z, b - up * .055 * z);
    float r = lerp(.070, .092, ss(.15, .95, s.y)) * z * w.stout, d = s.x - r;
    [branch] if (d > pen + W) return;
    c = lerp(c, Line, cut(d - pen, W) * k);
    c = lerp(c, lit(s.y < .10 ? w.belt : w.chest, bulge((p - lerp(a + up * .012 * z, b - up * .055 * z, s.y)) / r)), cut(d, W) * k);
}
// A point as the head sees it: 1 is the head's radius, x is forward.
float2 heading(float2 p, int f) {
    float2 q = p - Head(f); q = float2(K[f + 3].x * q.x - K[f + 3].y * q.y, K[f + 3].y * q.x + K[f + 3].x * q.y) / (.112 * Tall(f)); q.x *= Face(f); return q;
}
float headpx(int f) { return W / (.112 * Tall(f)); }
// A bare head with a face that looks a little toward us: eyes and brows. `mood` tilts the brows, `open` the eyes.
void skull(inout float3 c, float2 p, int f, float3 skin, float3 brow, float mood, float open) {
    float2 q = heading(p, f); float px = headpx(f), k = Seen(f), pen = Pen / .112;
    float d = length(float2(q.x, q.y * (q.y < 0 ? .93 : 1))) - 1; d = min(d, length((q - float2(.42, -.62)) / float2(.62, .50)) * .5 - .5);
    [branch] if (d > pen + px) return;
    c = lerp(c, Line, cut(d - pen, px) * k);
    float2 flat_ = float2(q.x * Face(f), q.y); flat_ = float2(K[f + 3].x * flat_.x + K[f + 3].y * flat_.y, K[f + 3].x * flat_.y - K[f + 3].y * flat_.x);
    float3 s = lit(skin, bulge(flat_ * .96));
    [loop] for (int i = 0; i < 2; i++) {
        float2 e = q - float2(i ? .80 : .30, -.02); e.x /= i ? .62 : 1;
        s = lerp(s, .92 * (Fill * 2 + Key * .6), cut(max(length(e / float2(.20, .25 * open + .02)) - 1, e.y - .20 - mood * (e.x * (i ? -1 : 1))) * .2, px));
        s = lerp(s, .01, cut((length((e - float2(.03, -.01)) / float2(.105, .19 * open + .03)) - 1) * .12, px));
        float2 b = e - float2(0, .30); b.y += mood * b.x * (i ? 1 : -1); s = lerp(s, brow * (Fill + Key * .4), cut(box(b, float2(.20, .035)) - .02, px));
    }
    s = lerp(s, skin * .35, cut(box(q - float2(.62, -.58), float2(.14, .012)) - .012, px));
    c = lerp(c, s, cut(d, px) * k);
}

// Spikes of hair, as a distance in head radii: at 0 they fall to every side, at 1 they stand up.
float spikes(float2 q, float up) {
    static const float4 A[9] = { float4(38, 1.45, 50, 1.50), float4(62, 1.55, 66, 1.95), float4(86, 1.50, 82, 2.25), float4(112, 1.80, 97, 2.35), float4(138, 1.95, 112, 2.20), float4(163, 1.80, 128, 1.95), float4(188, 1.62, 148, 1.72), float4(212, 1.42, 172, 1.50), float4(20, 1.18, 34, 1.25) };
    float d = max(length(q) - 1.02, -q.y + .18 - .55 * max(-q.x, 0));
    [loop] for (int i = 0; i < 9; i++) {
        float2 k = lerp(A[i].xy, A[i].zw, up); float a = k.x * PI / 180; float2 w = float2(cos(a), sin(a)), b = w * k.y + float2(-.10, .05) * (1 - up);
        float2 s = seg(q, w * .55, b); d = min(d, s.x - .36 * (1 - s.y));
    }
    return d;
}
// A blow that lands: a star, a ring, and a flash that is gone at once. `u` is seconds since.
float3 blow(float2 p, float2 o, float u, float z, float3 col) {
    [branch] if (u < 0 || u > .55) return 0;
    // A jagged star that is there for a few pictures, and a soft ring of air that runs out of it.
    float2 e = (p - o) / z; float r = length(e), a = atan2(e.y, e.x) / TAU * 11 + o.x * 31, i = floor(a), f = abs(frac(a) - .5) * 2;
    float tip = (.22 + .62 * sq(h11(fmod(i + 110, 11) + floor(o.y * 53 + 90)))) * (.55 + 2.2 * min(u, .12) / .12 * .45), edge_ = lerp(tip, .11, pow(f, .55));
    float star = ss(edge_, edge_ * .55, r) * ss(.20, .10, u), ring = exp(-sq((r - 1.15 * (1 - exp(-u * 6))) / (.05 + .22 * u))) * exp(-u * 9);
    return col * (1.6 * star + .9 * exp(-r * r * 9 - u * 13) + .55 * ring) + 1.9 * star * ss(edge_ * .75, edge_ * .2, r);
}
// Flames of strength that rise round a figure.
float3 aura(float2 p, int f, float3 col, float much, float reach) {
    float z = Tall(f); float2 a = lerp(Hip(f), (K[f + 8].xy + K[f + 10].xy) * .5, .7), s = seg(p, a, Head(f) + float2(0, .1 * z));
    float d = s.x / z; [branch] if (much <= 0 || d > reach * 2.4) return 0;
    float2 q = (p - a) / z; float n = n2(float2(q.x * 10 + 3, q.y * 3.4 - T * 5.5)) * .60 + n2(float2(q.x * 23, q.y * 7 - T * 9)) * .40; n = ss(.22, .80, n);
    float e = d - reach * (.30 + 1.35 * n * n) * (.70 + .85 * ss(-.1, 1.0, q.y));
    return much * col * (ss(.03, -.10, e) * (.30 + .9 * ss(.0, -.16, e) * n) + .35 * exp(-max(e, 0) * 9) + .9 * ss(.035, .0, abs(e)) * n);
}
// A beam of light from a to b.
float3 beam(float2 p, float2 a, float2 b, float w, float3 col) {
    float2 s = seg(p, a, b); float n = n2(float2(s.y * 30 - T * 26, s.x / w * 2)), d = s.x / (w * (.85 + .3 * n));
    return col * (1.7 * exp(-d * d * 1.3) + .5 * exp(-d * .8)) + 2.4 * exp(-d * d * 5);
}
// Lightning from a to b that never lies still.
float3 spark(float2 p, float2 a, float2 b, float seed, float3 col) {
    float2 d = b - a; float l = length(d); d /= max(l, 1e-4); float2 q = float2(dot(p - a, d), dot(p - a, float2(-d.y, d.x)));
    [branch] if (q.x < 0 || q.x > l || abs(q.y) > l * .4) return 0;
    float t = floor(T * 22), x = q.x / l, e = sin(x * PI);
    float y = ((n1(x * 9 + seed * 31 + t * 7) - .5) * .30 + (n1(x * 27 + seed * 17 + t * 3) - .5) * .12) * l * e;
    return col * (2.2 * exp(-abs(q.y - y) / W * .9) + .35 * exp(-abs(q.y - y) * 30));
}
// A ball of strength that turns in itself: where, how large, how bright.
float3 orb(float2 p, float4 o, float3 col, float way) {
    float2 e = (p - o.xy) / o.z; float r = length(e), a = atan2(e.y, e.x) + way * (3.2 / (r + .5) - T * 7), s = .5 + .5 * sin(a * 3 + n2(e * 2 + T) * 4);
    return o.w * (col * (1.3 * ss(1.05, .75, r) * (.35 + .8 * s * ss(.1, .8, r)) + .55 * exp(-max(r - 1, 0) * 2.2) + .7 * exp(-sq((r - 1.5 - .3 * sin(T * 9)) * 5)) * s) + 2.2 * exp(-r * r * 9));
}
// A cloud of smoke that pops up and is gone.
void smoke(inout float3 c, float2 p, float2 o, float u, float z, float3 col) {
    [branch] if (u < 0 || u > .9) return;
    float2 e = (p - o) / (z * (.45 + .75 * (1 - exp(-u * 7)))); float d = dot(e, e); [branch] if (d > 2) return;
    float n = fbm(e * 1.7 + o * 9 + u, 3); c = lerp(c, lit(col, normalize(float3(e * .8 + (n - .5), .7))), ss(1.0, .35, d * (1.7 - 1.4 * n)) * ss(.9, .25, u));
}
// Rain, driven by the wind.
float rain(float2 p, float lean) { float2 r = turn(p, lean) * float2(32, 2.2); r.y += T * 5.6 + h11(floor(r.x)) * 9; return step(.5, h21(floor(r))) * ss(.24, .0, abs(frac(r.x) - .5)) * ss(.5, .0, abs(frac(r.y) - .5)); }
// Figures of light: 1 where segment n of a digit is lit.
float digit(float2 q, int n) {
    static const int ON[10] = { 119, 36, 93, 109, 46, 107, 123, 37, 127, 111 }; int on = ON[clamp(n, 0, 9)]; float d = 9;
    if (on & 1) d = min(d, seg(q, float2(-.3, 1), float2(.3, 1)).x); if (on & 2) d = min(d, seg(q, float2(-.4, .9), float2(-.4, .1)).x); if (on & 4) d = min(d, seg(q, float2(.4, .9), float2(.4, .1)).x);
    if (on & 8) d = min(d, seg(q, float2(-.3, 0), float2(.3, 0)).x); if (on & 16) d = min(d, seg(q, float2(-.4, -.1), float2(-.4, -.9)).x); if (on & 32) d = min(d, seg(q, float2(.4, -.1), float2(.4, -.9)).x); if (on & 64) d = min(d, seg(q, float2(-.3, -1), float2(.3, -1)).x);
    return d;
}
// People in rows, one of them a cell of `g`: shirts from `tint`, a face each, and now and then the flash of a camera.
float3 folk(float2 g, float seed, float noise, float3 one, float3 two, float half_) {
    g.x += .5 * fmod(abs(floor(g.y)), 2); float h = h21(floor(g) + seed); g.y += noise * .5 * abs(sin(T * 9 + h * 31)); float2 id = floor(g), e = g - id - .5; h = h21(id + seed);
    float3 c = lerp(h < .24 ? .42 : lerp(one, two, step(half_, h21(id + seed + 7))), .03, .25 * h) * (.22 + .78 * ss(.72, .10, length(e * float2(1, .8) + float2(0, .25)))) * (.70 + .40 * h) + float3(.46, .31, .24) * ss(.27, .10, length(e - float2(0, .27)));
    return c * (.55 + .9 * n2(g * .11 + seed)) + float3(1.5, 1.6, 2.0) * 1.6 * step(.9982 - .012 * noise, h21(id + floor(T * 6 + h * 9) * 1.7)) * ss(.5, .0, length(e));
}
// Somebody in everyday or festive clothes. `style`: 0 short hair, 1 long hair, 2 a bun, 3 a hat with a brim. `skirt` is how
// wide it swings, 0 for trousers.
void someone(inout float3 c, float2 p, int f, Wear w, float3 skin, float3 hair, int style, float3 hat, float skirt) {
    [branch] if (!near_by(p, f)) return; float z = Tall(f), k = Seen(f), px = headpx(f); arm(c, p, f, w, true); leg(c, p, f, w, true); leg(c, p, f, w, false);
    if (skirt > 0) { float2 a = Hip(f) + float2(0, .05 * z), q = (p - a) / z; q.x -= dot(float2(1, 1), float2(K[f + 8].x + K[f + 10].x, 0)) * .5 / z * saturate(-q.y * 3) - a.x / z * saturate(-q.y * 3); float d = max(abs(q.x) - .075 - skirt * saturate(-q.y / .30), max(q.y, -q.y - .30 - .012 * sin(q.x * 60))) * z; c = lerp(c, Line, cut(d - Pen * z, W) * k); c = lerp(c, lit(w.thigh * (.82 + .25 * step(.5, frac(q.x * 11 + .5))), normalize(float3(q.x * 5, .2, .8))), cut(d, W) * k); }
    float2 q = heading(p, f); if (style == 1) { float d = seg(q, float2(-.45, .25), float2(-.80, -1.35)).x - .50; c = lerp(c, Line, cut(d - .10, px) * k); c = lerp(c, lit(hair, float3(-.2, .3, .9)), cut(d, px) * k); }
    torso(c, p, f, w); skull(c, p, f, skin, hair, 0, 1); float h = max(length(q) - 1.10, .24 - q.y + .85 * max(q.x - .1, -.65)); if (style == 2) h = min(h, length(q - float2(-.80, .78)) - .42); if (style == 3) { float b = min(box(q - float2(.05, .56), float2(1.45, .07)) - .05, box(q - float2(0, 1.0), float2(.66, .40)) - .12); c = lerp(c, lit(hair, float3(-.3, .5, .8)), cut(h, px) * k); c = lerp(c, Line, cut(b - .10, px) * k); c = lerp(c, lit(hat, normalize(float3(q.x * .5, .4, .8))), cut(b, px) * k); } else { c = lerp(c, Line, cut(h - .09, px) * step(.1, q.y - .3 * q.x) * k); c = lerp(c, lit(hair, normalize(float3(q.x * .5 - .1, q.y * .6, .7))), cut(h, px) * k); }
    arm(c, p, f, w, false);
}
