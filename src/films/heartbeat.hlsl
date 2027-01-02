// The life of a heart in two and a half minutes. The pulse comes running along the line; when it arrives, the heart
// beats. It meets another one, burns, freezes until the line lies flat, breaks free, travels over a land drawn by its
// own line, blossoms, and turns to stars.
#define SPP 2
#define SOFT float2(.24, .10)
#define BACK
#include "common.hlsli"

static const float FAST = 1.30; // how quickly the pulse runs, in strip heights a second
static float t;
#define Lub K[0].y
#define Since K[0].z
#define Squeeze K[0].w
#define Glow K[1].x
#define Love K[1].y
#define Burns K[1].z
#define Ice K[1].w
#define Trip K[2].x       // it travels; how far it has come over the land
#define Bloom K[2].y
#define Space K[2].z
#define Way K[2].w
#define Hue K[3].xyz
#define Middle K[4].xy
#define Pulses K[4].z
#define Flash K[4].w
#define Self K[5]         // the heart: where, how large, how it is turned; what it is, what it becomes, and how far
#define Kinds K[6]
#define Other K[7]        // the other one; w says whether it is there
#define Pulse(i) K[8 + (i)].x
#define DUST 20
#define Shard(i) K[150 + (i)]
static float Mist = 0;

// One beat as the doctor sees it; `s` in strip heights from its peak.
float trace(float s) {
    return .030 * exp(-sq((s + .190) / .030)) - .050 * exp(-sq((s + .036) / .0125)) + .300 * exp(-sq(s / .0155)) - .105 * exp(-sq((s - .038) / .0145)) + .052 * exp(-sq((s - .215) / .050));
}
// What the line draws on its way: hills, a wood, a town with a church, the sea with a boat, and hills again.
float steps_(float x, float a, float b, float h) { return h * step(a, x) * step(x, b); }
float land(float x) {
    float h = .085 * sin(x * 1.9) * sin(x * .8 + 1);
    float m = ss(1.2, 1.9, x) * ss(5.6, 4.9, x);
    h += m * (.34 * max(0, 1 - abs(x - 2.6) / .52) + .25 * max(0, 1 - abs(x - 3.30) / .40) + .40 * max(0, 1 - abs(x - 4.15) / .60));
    float w = step(5.7, x) * step(x, 8.2), f = frac(x * 4.6);
    h += w * (.10 + .12 * h11(floor(x * 4.6))) * (1 - abs(f - .5) * 2) * (1 - .35 * step(.5, frac((1 - abs(f - .5) * 2) * 3)));
    [branch] if (x > 8.7 && x < 12.4) {
        h = steps_(x, 8.8, 9.05, .10) + steps_(x, 9.05, 9.3, .20) + steps_(x, 9.42, 9.60, .15) + steps_(x, 9.60, 9.82, .30) + steps_(x, 9.95, 10.15, .12) + steps_(x, 10.15, 10.4, .24);
        h += step(10.55, x) * step(x, 10.85) * (.14 + .10 * (1 - abs(x - 10.70) / .15)) + step(10.90, x) * step(x, 11.04) * (.22 + .22 * (1 - abs(x - 10.97) / .07));
        h += steps_(x, 11.2, 11.45, .13) + steps_(x, 11.45, 11.62, .34) + steps_(x, 11.75, 12.1, .18);
    }
    [branch] if (x > 12.8) h = .030 * sin(x * 9 - t * 2.2) + .018 * sin(x * 17 + t * 1.7) + .20 * max(0, 1 - abs(x - 14.6 - .03 * sin(t)) / .055) * step(14.6 + .03 * sin(t), x) + .16 * max(0, 1 - abs(x - 14.58 - .03 * sin(t)) / .09) * step(x, 14.58 + .03 * sin(t)) * step(14.45, x);
    return h;
}

float heart(float3 p, float sq_) {
    float s = 46;
    p *= s;
    p.y -= 1.2;
    p.xy *= 1 - .55 * sq_ * float2(.9, 1.1);
    p.z *= 1 - .9 * sq_;
    float x = abs(p.x);
    p.y = 3.0 + 1.16 * p.y - x * sqrt(max((20 - x) / 15, 0));
    p.z *= 1.72 - p.y / 15;
    return (length(p) - 15) / s * .62;
}
float3 lamps(float3 d) {
    float3 c = float3(.05, .012, .020) + float3(.10, .020, .040) * (.5 + .5 * d.y);
    c += float3(1.0, .93, .90) * 3.2 * ss(.34, .22, abs(d.x + .46)) * ss(.55, .40, abs(d.y - .44)) * step(d.z, 0);
    c += float3(1.0, .35, .48) * 1.6 * ss(.10, .04, abs(d.x - .80)) * ss(.8, .5, abs(d.y));
    c += float3(.55, .25, 1.0) * .9 * ss(-.55, -.95, d.y);
    return c;
}

// The heart at `o`, `z` large. What it is made of changes: 0 ruby, 1 gold, 2 fire, 3 ice, 4 a rose, 5 stars.
// `spread` is how far the new one has grown from its middle. Returns colour and cover; `aura` is the light around it.
float4 draw(float2 p, float2 o, float z, float yaw, int from, int to, float spread, float3 ecg, out float3 aura) {
    aura = 0;
    float2 f = (p - o) / z;
    [branch] if (dot(f, f) > .30) return 0;
    float4 out_ = 0;
    float3 c0 = float3(f, -.6), d = float3(0, 0, 1);
    c0.xz = turn(c0.xz, yaw); d.xz = turn(d.xz, yaw);
    float s = .2, h = 1, near_ = 1;
    [loop] for (int i = 0; i < 32; i++) {
        h = heart(c0 + d * s, Squeeze);
        near_ = min(near_, h);
        if (h < .0025 || s > 1) break;
        s += h;
    }
    float in_ = h < .0025 ? 1 : cut(near_ - .004, W / z) * .8;
    int kind = length(f * float2(1, 1.15)) + .03 * (n2(f * 20) - .5) < spread ? to : from;
    float ring = exp(-sq((length(f * float2(1, 1.15)) - spread) / .018)) * step(.01, spread) * step(spread, .48);
    float3 warm = kind == 1 ? float3(1.0, .50, .10) : kind == 2 ? float3(1.0, .30, .04) : kind == 3 ? float3(.22, .62, 1.0) : kind == 4 ? float3(1.0, .16, .34) : kind == 5 ? float3(.42, .30, 1.0) : float3(1.0, .070, .13);
    [branch] if (in_ > 0 && s < 1.05) {
        float3 q = c0 + d * min(s, .95);
        float2 e = float2(.007, -.007);
        float3 n = normalize(e.xyy * heart(q + e.xyy, Squeeze) + e.yyx * heart(q + e.yyx, Squeeze) + e.yxy * heart(q + e.yxy, Squeeze) + e.xxx * heart(q + e.xxx, Squeeze));
        float3 nv = n;
        nv.xz = turn(n.xz, -yaw);
        if (kind == 3) {
            // Ice has faces: the slopes are cut to a few directions.
            float3 g = nv * 2.3 + .35 * (float3(n2(q.xy * 9), n2(q.yz * 9 + 4), .5) - .5); g = round(g); nv = normalize(lerp(nv, g + 1e-3, .80));
        }
        float3 rv = reflect(float3(0, 0, 1), nv), bent = refract(float3(0, 0, 1), nv, .66);
        float fr = .05 + .50 * pow(saturate(1 + nv.z), 3), thick = saturate(-nv.z);
        float core = exp(-dot(f - float2(0, .03), f - float2(0, .03)) * 19);
        float swirl = fbm3(q * 9 + bent * .8 + float3(0, -T * .10, 0), 3);
        float vein = ss(.050, .008, abs(n3(q * 15 + 2) - .5)) * ss(.06, .015, abs(n3(q * 8 + 9) - .5) * .7 + .01);
        float run = exp(-sq((length(q) - Since * .55) / .09)) * exp(-Since * 1.6);
        float3 col;
        [branch] if (kind == 2) {
            // Coal, burning in its cracks.
            float cr = abs(n3(q * 11 + float3(0, 0, t * .12)) - .5) + .5 * abs(n3(q * 23 + 7) - .5);
            float heat = ss(.20, .02, cr) * (.55 + .8 * Glow) + core * .55 * Glow;
            col = float3(.030, .010, .008) * (1 + 2 * saturate(nv.y)) + float3(2.9 * heat, 1.15 * heat * heat, .28 * heat * heat * heat) * 1.3 + float3(1.0, .30, .05) * pow(1 - thick, 2) * .7;
        } else if (kind == 3) {
            float fac = saturate(dot(nv, normalize(float3(-.4, .7, -.6))));
            col = lerp(float3(.020, .095, .20), float3(.38, .68, .88), fac * fac) + lamps(rv * float3(1, 1, 1)).ggg * .45 * float3(.7, .9, 1);
            col += float3(.9, 1, 1) * 1.2 * pow(saturate(dot(nv, normalize(float3(-.48, .58, -.66)))), 30) + float3(.25, .55, .8) * pow(1 - thick, 2) * .7;
            // Deep inside a last red glimmer; then cracks run through it.
            col += float3(.9, .05, .07) * core * (.16 + .5 * Lub);
            float crack = ss(78.6, 80.9, t); float cl = min(abs(n3(q * 7 + 3) - .5), abs(n3(q * 12 + 8) - .5));
            col += crack * ss(.050 * crack, .0, cl) * float3(2.4, .55, .25);
        } else if (kind == 4) {
            // A rose: petals laid round a spiral.
            float2 g = f - float2(0, .035); float r = length(g * float2(1, 1.1)), a = atan2(g.y, g.x);
            float k = r * 10.5 + a / TAU + .28 * sin(a * 2.5 + floor(r * 10.5 + a / TAU) * 2.1), id = floor(k), fk = frac(k), pet = .5 + .5 * sin(a * (2.5 + .5 * fmod(id, 3)) + id * 2.3);
            float l = lerp(.10, 1, ss(.0, .80, fk)) * (.66 + .46 * pet);
            col = lerp(float3(.42, .010, .055), float3(1.0, .22, .36), l) * (.16 + .95 * saturate(dot(nv, normalize(float3(-.4, .7, -.55))))) * (.5 + .7 * l) + float3(1.0, .55, .62) * ss(.72, .96, fk) * .50 * pet;
            col += float3(.9, .10, .16) * core * Glow * .30 + .30 * pow(saturate(dot(nv, normalize(float3(-.48, .58, -.66)))), 20);
        } else if (kind == 5) {
            // A galaxy in the shape of a heart.
            float2 u = f * 2.2 + bent.xy * .4 + float2(t * .02, 0);
            float neb = fbm(u * 2.1 + 1.2 * n2(u * 1.7 + t * .05), 4), neb2 = fbm(u * 3.3 + 9 - neb, 3);
            col = float3(.010, .008, .045) + float3(.50, .10, .85) * sq(ss(.35, .75, neb)) + float3(.10, .42, .95) * sq(ss(.42, .80, neb2)) + float3(1.0, .35, .55) * core * Glow * .55;
            col += stars(f * 34 + bent.xy * 3, .55, .16) * float3(1, .95, 1.1) * 1.7 + stars(f * 21 + bent.xy * 5 + 4, .4, .11) * float3(1, .85, .7) * 2.2;
            col += float3(.55, .45, 1.2) * pow(1 - thick, 2.2) * .9 + lamps(rv) * fr * .4;
        } else {
            float3 base = kind == 1 ? float3(.42, .150, .006) : float3(.36, .0035, .012), deep = kind == 1 ? float3(.34, .16, .03) : float3(.30, .012, .022);
            // Light goes through it: bent at the front, deeper red the longer its way; fine veins flash after each beat.
            col = base * (.14 + .55 * (1 - thick)) + lamps(-bent * float3(1, 1, -1)) * deep * .55;
            col += (kind == 1 ? float3(1.5, .62, .10) : float3(1.5, .075, .070)) * core * Glow * (.20 + 1.15 * swirl) * .85;
            col += float3(2.6, .55, .35) * vein * (.05 + 1.6 * run);
            col += min(lamps(rv) * fr, .8) + float3(1.0, .90, .90) * 1.9 * pow(saturate(dot(nv, normalize(float3(-.48, .58, -.66)))), 42);
            col += warm * .42 * pow(1 - thick, 2.4) * (.4 + .6 * Glow) + ecg * .34;
        }
        col += ring * warm * 2.4;
        out_ = float4(col, in_);
    }
    aura = ss(.30, .17, dot(f, f)) * warm * .16 * Glow * exp(-max(near_, 0) * 15) * (kind == 3 ? .5 : 1);
    return out_;
}

float4 back(float2 p) { Mist = fbm(p * 2.6 + float2(T * .05, -T * .03), 3); return 0; }
float4 paint(float2 p, float k) {
    t = K[0].x;
    // Chapters. Travel: how far it has come over the land.
    float love = Love, fire = Burns, ice = Ice, trip = Trip, bloom = Bloom, space = Space, way = Way;
    float3 hue = Hue; float2 mid = Middle;
    float r0 = length((p - mid) * float2(.86, 1));
    float3 c = hue * float3(.085, .060, .085) * (.25 + .5 * Mist) * (exp(-r0 * 1.5) + .05) * (1.0 + 1.4 * Lub);
    c += space * stars(p * 13 + t * .01, .30, .07) * float3(.9, .95, 1.1);
    [loop] for (int j = 0; j < 2; j++) {
        float wave = (Since + (j ? Flash : 0)) * .95, ring = exp(-sq((r0 - .22 - wave) / (.030 + .05 * wave)));
        c += ring * exp(-wave * 2.9) * hue * .24 * ss(.26, .36, r0) * (1 - trip * .7);
    }
    // Dust that each beat pushes outward: specks, sparks in the fire, snow in the cold, petals in spring.
    int2 d_ = those(DUST, p.x);
    [loop] for (int i = d_.x; i < d_.y; i++) {
        float4 D = K[i]; float size = floor(D.z) * 1e-4; float2 g = p - D.xy; [branch] if (dot(g, g) > size * size) continue;
        g = turn(g, frac(D.z) * TAU); g.y *= 1 + bloom * 1.3 * abs(sin(t * 1.7 + frac(D.w) * 40));
        c += ss(size, size * .25, length(g)) * lerp(lerp(float3(1.0, .22, .26), float3(1.0, .55, .14), fire), lerp(float3(.75, .9, 1), float3(1.0, .50, .62), bloom), max(ice, bloom)) * floor(D.w) * .01;
    }

    // The line, and the pulses on it. Each reaches the heart at the moment of its beat.
    float y0 = -.035, hot = 0, near1 = 9;
    [loop] for (int m = 0; m < (int)Pulses; m++) {
        float s = p.x - Pulse(m);
        hot += exp(-sq(s / .085)) + .35 * ss(-.55, 0, s) * step(s, 0);
        if (abs(s) < abs(near1)) near1 = s;
    }
    hot = saturate(hot);
    float dist = 9;
    // Away from a pulse the line is straight.
    [branch] if (trip < .999 && (near1 < -.37 || near1 > .45)) dist = abs(p.y - y0);
    else if (trip < .999) {
        float2 from = float2(-.055, trace(near1 - .055));
        [loop] for (int q = 1; q <= 14; q++) {
            float x = -.055 + .110 * q / 14;
            float2 to = float2(x, trace(near1 + x));
            dist = min(dist, seg(float2(0, p.y - y0), from, to).x);
            from = to;
        }
    }
    [branch] if (trip > 0) {
        // The line draws the land it runs through.
        float g = lerp(y0, -.30, trip), d2 = 9;
        float2 from = float2(-.06, land(p.x + way - .06) * trip);
        [loop] for (int q = 1; q <= 16; q++) {
            float x = -.06 + .12 * q / 16;
            float2 to = float2(x, land(p.x + way + x) * trip);
            d2 = min(d2, seg(float2(0, p.y - g), from, to).x);
            from = to;
        }
        dist = lerp(dist, d2, step(.02, trip)); hot = lerp(hot, .30 + .55 * hot, trip);
        // Lit windows in the town, the moon over the sea.
        float2 w = float2(p.x + way, p.y - g);
        if (w.x > 8.8 && w.x < 12.1 && w.y > .015 && w.y < land(w.x) - .018) { float2 e = frac(w / float2(.060, .052)) - .5; c += trip * float3(1.1, .62, .22) * ss(.30, .15, max(abs(e.x), abs(e.y))) * step(.45, h21(floor(w / float2(.060, .052)))) * .8; }
        float2 mo = p - float2(.55, .25); float sea = ss(11.9, 13.2, way);
        c += trip * sea * (cut(length(mo) - .060, W) * float3(1.0, .90, .74) + .10 * exp(-length(mo) * 6) + float3(.5, .45, .40) * .30 * exp(-sq(mo.x * 7)) * step(p.y, g - .01) * ss(.5, .9, n2(float2(p.x * 20, p.y * 60 - t * 2))));
        c += trip * (1 - sea) * stars(p * 12 + float2(way * .05, 0), .24, .07) * step(land(w.x), w.y) * .8;
    }
    float calm = Half > 1.3 ? ss(Half * 1.02, Half * .8, abs(p.x)) : ss(1.05, .2, abs(p.x));
    float3 ecg = hue * (exp(-dist * 21) * .30 + exp(-sq(dist / .0125)) * 1.4) * (.16 + 1.5 * hot) + lerp(hue, 1, .7) * exp(-sq(dist / .0075)) * (.05 + 2.2 * hot * hot);
    c += ecg * calm * lerp(1, 1.1, trip);
    // In the fire the line burns like a fuse.
    c += fire * hot * exp(-max(p.y - y0, 0) * 9) * step(y0 - .01, p.y) * float3(1.6, .55, .08) * .5 * ss(.35, .75, n2(float2(p.x * 20, p.y * 9 - t * 3)));
    // Tendrils with leaves and small roses grow out of the line.
    [branch] if (bloom > 0) { float v0 = floor(p.x / .27 + 4); [loop] for (float v = v0 - 1; v <= v0 + 1; v++) {
        if (Half < 1.3 && (v < 0 || v > 7)) continue;
        float X = (v - 3.5) * .27 + .05 * sin(v * 3.), len = bloom * (.16 + .13 * h11(v + 3)), side = frac(v * .5) > .25 ? 1 : -1;
        if (abs(X) < .22) continue;
        float2 q = p - float2(X, y0); q.y *= side;
        if (q.y < -.03 || q.y > len + .06 || abs(q.x) > .16) continue;
        float u = saturate(q.y / max(len, .001)), cx = .050 * sin(u * 5 + v + .3 * sin(t * .9 + v)) * u;
        c = lerp(c, float3(.050, .28, .090), cut(abs(q.x - cx) - .0045, W) * step(0, q.y) * step(q.y, len) * bloom);
        [loop] for (int l = 0; l < 3; l++) { float lu = .25 + .25 * l; if (lu > bloom) continue; float2 a2 = float2(.050 * sin(lu * 5 + v + .3 * sin(t * .9 + v)) * lu, lu * len), e = turn(q - a2, (l % 2u ? 1 : -1) * .8 - .3); e.x *= l % 2u ? -1 : 1; c = lerp(c, float3(.070, .36, .12), cut(max(abs(e.y) - .013 * sin(saturate(e.x / .05) * PI), abs(e.x - .025) - .025), W) * bloom); }
        float2 b = q - float2(.050 * sin(5 + v + .3 * sin(t * .9 + v)), len); float rb = length(b), rr = .030 * ss(.6, 1, bloom);
        c = lerp(c, lerp(float3(.55, .03, .11), float3(1.0, .42, .55), frac(rb * 90 + atan2(b.y, b.x) / TAU)) , cut(rb - rr, W));
    } }

    // Flames behind and around it.
    [branch] if (fire > 0 && abs(p.x) < .60) {
        float2 z = float2(p.x / .44, (p.y + .30) / .84); float y = max(z.y, 0), tt = T * 1.4;
        float w = n2(float2(z.x * 2.6, z.y * 2.1 - tt * 1.35)) - .5, x = z.x + w * .6 * y;
        float ton = n2(float2(x * 7 + 3, z.y * 1.5 - tt * 1.2)) * .65 + n2(float2(x * 13, z.y * 3.6 - tt * 2.6)) * .35;
        float fl = saturate((1 - abs(x) / max(1.02 * (1 - ss(.34, 1.12, y)) * ss(-.12, .30, z.y), .01)) * .95 + (ton - .50) * (1.2 + 1.9 * y) - y * .22) * ss(.0, .10, z.y) * fire * (.75 + .5 * Lub);
        c = c * (1 - .7 * ss(.05, .5, fl)) + float3(3.4 * fl, 1.5 * fl * fl, .45 * fl * fl * fl) * .95;
    }

    // The heart, turning a little from side to side; for a while there are two.
    float3 aura;
    float4 s;
    [branch] if (Other.w > 0) { s = draw(p, Other.xy, .78, Other.z, 1, 1, 0, ecg, aura); c += aura; c = lerp(c, s.rgb, s.a * Other.w); }
    s = draw(p, Self.xy, Self.z, Self.w, (int)Kinds.x, (int)Kinds.y, Kinds.z, ecg, aura);
    c += aura; c = lerp(c, s.rgb, s.a);
    c += float3(1.0, .50, .30) * .75 * Kinds.w * exp(-length(p) * 4.4);
    // The ice bursts.
    float br = t - 81.1;
    [branch] if (br > 0 && br < 3.5) {
        c += float3(1.0, .60, .45) * 1.8 * exp(-br * 5) * exp(-length(p) * 3);
        [loop] for (int g = 0; g < 26; g++) {
            float2 e = p - Shard(g).xy; [branch] if (dot(e, e) > .006) continue; e = turn(e, Shard(g).z) / Shard(g).w;
            float d = max(abs(e.x) * .9 + e.y * .5, -e.y) - .55;
            c += ss(.15, -.1, d) * float3(.45, .72, .95) * (.35 + 1.1 * pow(abs(sin(br * 5 + g)), 6)) * ss(3.4, 1.4, br);
        }
    }
    // What it mirrors on the dark glass below.
    c += hue * .085 * Glow * exp(-sq((p.y + .455) / .030)) * exp(-sq(p.x / .30)) * (1 - trip);
    return float4(c, 1);
}
#include "frame.hlsli"
