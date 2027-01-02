// A day and a night on a coral reef: clownfish at their anemone, a school that turns as one, a turtle, a manta, a shark
// that empties the water, a diver, an octopus, and after dark everything that glows. Two and a half minutes.
#define SPP 2
#define SOFT float2(.36, .13)
#include "common.hlsli"

static float t;
#define Night K[0].y      // after dark; how far everyone has fled from the shark; evening
#define Scare K[0].z
#define Eve K[0].w
#define CamNow K[1]
#define Clown(f) K[2 + (f)]   // where, which way, and how steeply; then how its tail beats
#define ClownIs(f) K[4 + (f)]
#define Guest(g) K[6 + (g)]   // a blue tang and a butterfly fish
#define Bubble(n) K[8 + (n)]
#define Lantern(y) K[16 + (y)]
#define Lanterns K[1].w
#define Turtle K[36]
#define Manta K[37]
#define Shark K[38]
#define Octopus K[39].xy
#define PEARLS 40
#define SCHOOL 160
static const float3 DEEP = float3(.0015, .016, .046), MID = float3(.006, .088, .165), TOP = float3(.10, .42, .52);

// Light broken by the waves, as it lies on everything below.
float caustic(float2 p) {
    float2 q = p * 5;
    float t = T * .55, s = 0;
    [loop] for (int i = 0; i < 3; i++) {
        q += float2(sin(q.y * 1.7 + t + i), cos(q.x * 1.5 - t * 1.2 + i * 2)) * .55;
        s += pow(1 - abs(sin(q.x + q.y * .6)), 5);
        q = float2(q.x * .8 - q.y * .6, q.x * .6 + q.y * .8) * 1.35;
    }
    return s;
}
float3 water(float2 p) {
    float3 c = lerp(DEEP, MID, ss(-.55, .12, p.y));
    c = lerp(c, TOP, ss(.05, .62, p.y + .10 * (1 - abs(p.x - .22))) * .62);
    // Evening turns it golden, then violet, then black.
    float eve = Eve;
    c = lerp(c, lerp(float3(.020, .018, .052), float3(.52, .22, .11), ss(-.3, .6, p.y)), eve * .75);
    c = lerp(c, lerp(float3(.0015, .004, .016), float3(.005, .020, .050), ss(-.4, .5, p.y)), Night);
    // Shafts of sun, leaning, coming and going.
    float2 d = p - float2(.34, 1.15);
    float a = d.x / -d.y, r = n1(a * 11 + T * .16 + 3) * n1(a * 23 - T * .23);
    return c + lerp(float3(.16, .44, .46), float3(.55, .30, .14), eve) * ss(.16, .75, r) * ss(-.62, .45, p.y) * .62 * (1 - Night * .93);
}

// A fish from the side: nose at x = .5, tail fin to -.62, one length long. `w` beats its tail, `c` is how much of its side we see.
// Kind 0 clownfish, 1 blue tang, 2 butterfly fish.
float4 swim(float2 q, int kind, float beat, float c, float px, float light) {
    q.x /= max(abs(c), .30) * (c < 0 ? -1 : 1);
    [branch] if (abs(q.x) > .75 || abs(q.y) > .62) return 0;
    float u = .5 - q.x;                                         // 0 at the nose, 1 where the tail fin begins
    q.y -= sin(beat - u * 3.4) * .055 * u * u;
    float tall = kind == 0 ? .215 : kind == 1 ? .275 : .345;
    float h = tall * pow(saturate(u / .42), .58) * (u < .42 ? 1 : pow(saturate(1 - (u - .42) / .62), .80)) + .030 * ss(.3, 1, u);
    if (u < .42) h = tall * pow(saturate(1 - sq(1 - u / .42)), .62);
    h *= step(0, u) * step(u, 1.0);
    float3 main_ = kind == 0 ? float3(1.0, .235, .015) : kind == 1 ? float3(.012, .070, .62) : float3(1.0, .62, .03);
    float3 fin_ = kind == 0 ? float3(1.0, .28, .02) : kind == 1 ? float3(1.0, .62, .02) : float3(1.0, .72, .08);
    float4 o = 0;
    // Fins first: tail, back, belly. Thin, with rays, and edged in black on the clownfish.
    float tu = (u - .94) / .26, wave = sin(beat - 3.9) * .05;
    float ty = q.y + wave * saturate(tu);
    float fork = kind == 1 ? .10 : .02;
    float tail = max(max(-tu, tu - 1 + fork * 4 * (1 - abs(ty) / .2) * .5) * .26, abs(ty) - lerp(.045, kind == 1 ? .215 : .165, pow(saturate(tu), .7)));
    float rays = .80 + .20 * sin(atan2(ty, tu + .25) * 46);
    float back = max(q.y - h - lerp(.09, .02, saturate((u - .2) / .7)) * (kind == 2 ? 1.5 : 1) * (.85 + .15 * sin(u * 55)) * step(.20, u), max(max(.20 - u, u - .88), -q.y));
    float belly = max(-q.y - h - (kind == 2 ? .11 : .075) * ss(.40, .60, u) * ss(.92, .72, u), max(max(.42 - u, u - .92), q.y));
    float fin = min(tail, min(back, belly));
    float3 fc = fin_ * rays * (.32 + .55 * light);
    if (kind == 0) fc = lerp(fc, .006, ss(-.030, -.012, fin));
    o = lay(o, fc, cut(fin, px) * .93);
    float body = abs(q.y) - h, in_ = cut(body, px) * step(0, u) * step(u, 1.02);
    [branch] if (in_ > 0) {
        float v = clamp(q.y / max(h, .01), -1, 1), nz = sqrt(1 - v * v);
        float3 col = main_ * lerp(1, .62, ss(.2, -.9, v));
        if (kind == 0) {
            // Three white bands with black edges, following the body round.
            float b = u + .050 * (1 - v * v) * .8;
            float d0 = abs(b - .285) - .050, d1 = abs(b - .58 - .035 * (1 - abs(v))) - .060, d2 = abs(b - .90) - .030;
            float d = min(d0, min(d1, d2));
            col = lerp(col, .010, ss(.030, .016, d));
            col = lerp(col, float3(.92, .94, .96), ss(.008, -.004, d));
        } else if (kind == 1) {
            float2 k = float2(u - .56, v - .15);
            col = lerp(col, float3(.004, .006, .022), ss(.33, .28, length(k * float2(1, .62))) * ss(.085, .12, length((k - float2(-.02, -.05)) * float2(1, .55))));
            col = lerp(col, fin_, ss(.90, .95, u));
        } else {
            col = lerp(col, float3(.95, .95, .92), ss(.25, -.6, v) * .7);
            col = lerp(col, .006, ss(.045, .030, abs(u - .17)));
            col = lerp(col, .008, ss(.040, .022, length(float2(u - .80, q.y - .10))));
        }
        // Sun from above, a blue glow from below, scales that catch the light.
        float3 s = col * (.16 + 1.15 * light * saturate(.30 + .75 * v)) + col * float3(.05, .22, .32) * (1 - v) * .55;
        s += (.20 + .22 * light) * float3(.75, 1, 1) * exp(-sq((v - .52) / .20)) * ss(.95, .5, u) * (.72 + .28 * sin(u * 90) * sin(v * 24));
        o = lay(o, s, in_);
        // Gill, mouth, eye.
        o.rgb *= 1 - .45 * ss(.016, .004, abs(length(float2(u - .05, q.y)) - .20)) * step(.16, u) * in_;
        float2 e = float2(u - .125, q.y - .040);
        float r = length(e);
        o.rgb = lerp(o.rgb, kind == 0 ? float3(.85, .36, .05) : float3(.75, .78, .72), cut(r - .048, px));
        o.rgb = lerp(o.rgb, .004, cut(r - .031, px));
        o.rgb += 1.2 * exp(-dot(e - float2(-.010, .014), e - float2(-.010, .014)) * 9000);
    }
    // The fin at its side paddles.
    float2 f = turn(q - float2(.17, -.035), .75 + .55 * sin(beat * .7));
    float side = max(length(float2(f.x + .075, f.y * 1.5)) - .085, 0 - 1);
    o = lay(o, fc * 1.25, cut(side, px) * .85 * saturate(abs(c) * 1.3));
    return o;
}

float4 paint(float2 p, float k) {
    t = K[0].x; HELD(CamNow, p)
    float3 c = water(Screen);
    float ca = caustic(p * float2(1, 1.6) + float2(0, .2)) * (1 - Night * .9);
    float day = 1 - .86 * Night;

    // A turtle glides through the blue, high up, against the light.
    float tt = t - 8;
    [branch] if (tt > 0 && tt < 24) {
        float2 q = (p - Turtle.xy) / .56;
        q = turn(q, .10 * cos(tt * .35) + .05); q.x = -q.x;
        [branch] if (dot(q, q) < .6) {
            float f = sin(tt * 1.5), g = sin(tt * 1.5 - .9);
            float2 h = float2(.30, -.01 + .010 * f);
            float shell = length(q / float2(.235, .115 + .035 * step(q.y, 0) * -1)) - 1;
            float d = shell * .11;
            float head = length((q - h) / float2(.070, .050)) - 1;
            d = min(d, head * .05);
            d = min(d, seg(q, float2(.2, -.01), h).x - .030);
            // Long front flippers that beat like wings, small ones to steer.
            float2 a = float2(.13, -.03), b = a + float2(.05 - .10 * abs(f), -.20 * f - .03), e = b + float2(-.17, -.15 * g + .01);
            float2 s1 = seg(q, a, b), s2 = seg(q, b, e);
            float wing = min(s1.x - .034, s2.x - lerp(.034, .007, s2.y));
            float2 s3 = seg(q, float2(-.17, -.03), float2(-.31, -.06 - .05 * g));
            d = min(d, min(wing, s3.x - lerp(.030, .010, s3.y)));
            float up = saturate(.5 + q.y * 5);
            float plate = ss(.03, .07, abs(frac(q.x * 6.2) - .5)) * ss(.02, .06, abs(q.y - .030));
            float3 t3 = lerp(float3(.030, .060, .040), float3(.085, .110, .045) * (.55 + .45 * plate), step(shell, 0));
            t3 = t3 * (.35 + 2.4 * up) + float3(.14, .34, .34) * ss(-.030, -.002, d) * up;
            c = lerp(c, lerp(t3, c, .20), cut(d, W / .56 * 1.2));
        }
    }

    // The school: silver, and every one flashes as it turns.
    int2 w_ = those(SCHOOL, p.x);
    [loop] for (int n_ = w_.x; n_ < w_.y; n_++) {
        float way = K[n_].z, i = floor(K[n_].w), z = frac(K[n_].w);
        float2 q = (p - K[n_].xy) / z;
        [branch] if (dot(q, q) > 1.1) continue;
        q.x /= (abs(way) * .75 + .25) * (way < 0 ? -1 : 1);
        float u = .5 - q.x;
        q.y += .05 * sin(T * 13 + i * 2 - u * 3) * u;
        float h = .17 * pow(saturate(u * 2.2), .6) * pow(saturate(1 - u), .7) * 1.35;
        float d = min(abs(q.y) - h + step(u, 0) * 9, max(abs(q.y) - (u - .82) * .55, max(.82 - u, u - 1.14)));
        float flash = exp(-sq((abs(way) - .30) / .16));
        float v = q.y / max(h, .02);
        float3 s3 = lerp(float3(.07, .20, .27), float3(.52, .62, .60), saturate(.45 - v * .8)) * .85 + float3(.95, 1.1, 1.0) * flash * .9 + float3(.9, .62, .05) * ss(.35, .1, abs(v - .35)) * .5;
        c = lerp(c, lerp(s3, c, .15), cut(d, W / z));
    }

    // Rock in the distance, blue with depth, then the near reef.
    float far = -.33 + .16 * n1(p.x * 2.6 + 7) + .05 * n1(p.x * 9);
    c = lerp(c, lerp(float3(.008, .035, .055), MID, .42) + float3(.02, .09, .10) * ca * .18, cut(p.y - far, W * 2));

    // To both sides of a whole notch the reef goes on, the other way round and in other colours.
    float2 P = p; float side = abs(p.x) > 1.26 ? 1 : 0; if (side) p.x = 2.50 * sign(p.x) - p.x;
    // Sea fans sway behind.
    [loop] for (int j = 0; j < 2; j++) {
        float2 q = p - float2(j ? .70 : .22, -.43);
        float z = j ? .36 : .30;
        q.x -= (.05 * sin(T * .7 + j * 2 + q.y * 3)) * q.y * 3;
        q /= z;
        float r = length(q), a = atan2(q.x, q.y);
        float edge_ = (.80 + .16 * n1(a * 7 + j * 9) + .05 * sin(a * 23)) * (1 - .10 * abs(a));
        float in_ = ss(edge_, edge_ - .06, r) * ss(1.28, 1.15, abs(a));
        [branch] if (in_ > 0) {
            float twig = min(abs(frac(a * (r > .5 ? 7 : 3.5) + .3 * n2(q * 9)) - .5) * r / (r > .5 ? 7 : 3.5) * 2, 1);
            float net = max(ss(.030, .008, twig), .55 * ss(.35, .1, abs(frac(r * 13) - .5)));
            float3 f3 = (j ? lerp(float3(.62, .045, .26), float3(.70, .30, .05), side) : lerp(float3(.50, .09, .55), float3(.10, .30, .55), side)) * (.16 + .75 * r) * (.55 + .5 * ca);
            c = lerp(c, lerp(f3, MID, .18), in_ * (.30 + .65 * net));
        }
    }

    p = P;
    // The reef itself: knobs, and brain coral with its winding furrows.
    float line_ = -.405 + .055 * sin(p.x * 4.1 + 1.2) + .045 * n1(p.x * 11 + 2);
    float bump = 0; [branch] if (p.y < line_ + .03) bump = fbm(p * 21 + 4, 3);
    float3 rock = lerp(float3(.055, .030, .060), float3(.16, .060, .11), ss(.4, .7, n2(p * 9 + 3))) * (.35 + 1.1 * bump) * (.55 + .85 * ca * ss(-.56, -.30, p.y));
    c = lerp(c, rock + DEEP * .6, cut(p.y - line_ - .018 * bump, W * 1.4));
    if (side) p.x = 2.50 * sign(p.x) - p.x;
    [loop] for (int m = 0; m < 4; m++) {
        float2 o = m == 0 ? float2(.44, -.43) : m == 1 ? float2(-.80, -.42) : m == 2 ? float2(.02, -.47) : float2(.90, -.46);
        float r = m == 0 ? .135 : m == 1 ? .150 : m == 2 ? .095 : .12;
        float2 d = (p - o) / r;
        float k2 = dot(d, d);
        [branch] if (k2 < 1.1) {
            float3 n = float3(d, sqrt(saturate(1 - k2)));
            float2 uv = d / (1 + n.z) * 7;
            float maze = sin(uv.x * 2.1 + 2.6 * n2(uv * .55 + m * 7)) * sin(uv.y * 1.9 + 3.1 * n2(uv * .6 + 9 + m));
            float3 tone = m == 0 ? float3(.52, .36, .07) : m == 1 ? float3(.16, .42, .22) : m == 2 ? float3(.60, .16, .20) : float3(.26, .20, .50); if (side) tone = tone.gbr * 1.1;
            float3 b = tone * (.50 + .55 * ss(-.35, .35, maze)) * (.10 + .95 * saturate(n.y * .75 + n.z * .35)) * (.60 + .75 * ca);
            c = lerp(c, b + tone * float3(.02, .08, .12), cut((sqrt(k2) - 1) * r, W * 1.3));
        }
    }
    // Branching coral: one fork folded upon itself.
    [loop] for (int b = 0; b < 2; b++) {
        float2 q = (p - float2(b ? .62 : -.62, -.45)) / (b ? .30 : .34);
        float z = 1, d = 9, tip = 0;
        q.x += .05 * b;
        [branch] if (abs(q.x) < .8 && q.y > -.1 && q.y < 1.1) {
            [loop] for (int n = 0; n < 6; n++) {
                float2 s = seg(q, 0, float2(0, .36));
                float e = (s.x - .062 * (1 - .25 * s.y)) * z;
                if (e < d) { d = e; tip = n + s.y; }
                q.y -= .30; q.x = abs(q.x) - .012;
                q = turn(q, .46 + .10 * b) * 1.28;
                z /= 1.28;
            }
            float3 tone = b ? float3(.95, .32, .14) : float3(.36, .30, .95); if (side) tone = b ? float3(.95, .62, .16) : float3(.90, .30, .55);
            float3 b3 = lerp(tone * .22, tone * .8 + .18, saturate(tip / 6)) * (.35 + .55 * ca + .25 * saturate(tip / 5));
            c = lerp(c, b3, cut(d * .32, W * 1.2));
        }
    }

    p = P;
    // After dark the corals glow by themselves, in waves.
    [branch] if (Night > 0) {
        float3 g0 = c;
        float lum = dot(g0, float3(.3, .5, .2));
        float below = ss(-.13, -.20, p.y);
        float w = .45 + .55 * sin(p.x * 5 - t * .9 + n2(p * 6) * 3);
        float3 hue = lerp(float3(.05, .85, .65), float3(.75, .15, 1.0), ss(.3, .7, n2(p * 3.1 + 5)));
        c = lerp(c, c * .10 + hue * lum * 1.15 * w * below, Night);
    }
    // The clownfish, one behind the anemone's arms and one in front.
    float4 near_ = 0;
    [loop] for (int f = 0; f < 2; f++) {
        float way = Clown(f).z, z = f ? .235 : .30, beat = ClownIs(f).z;
        float2 q = p - Clown(f).xy; q = float2(ClownIs(f).x * q.x - ClownIs(f).y * q.y, ClownIs(f).y * q.x + ClownIs(f).x * q.y) / z;
        float4 s = swim(q, 0, beat, way, W / z, .55 + .50 * ca); s.rgb *= day;
        if (f) near_ = s; else c = lerp(c, s.rgb / max(s.a, .001), s.a);
    }
    // The anemone: a crowd of soft arms, each with a pale tip.
    [branch] if (abs(p.x + .36) < .30 && p.y < -.08) [loop] for (int a = 0; a < 19; a++) {
        float u = (a + .5) / 19 * 2 - 1, r = h11(a + 3.3), high = (.20 + .07 * r) * (1 - .35 * u * u);
        float2 q = p - float2(-.36 + u * .135, -.415 - .012 * r);
        if (q.y < -.02 || q.y > high + .03 || abs(q.x - u * .2) > .2) continue;
        float y = saturate(q.y / high);
        float x = u * .135 * y * 1.3 + (.040 * sin(T * 1.15 + a * .9 - y * 2.2) + .022 * sin(T * .7 + u * 3)) * y * y;
        float w = .0175 * (1 - .35 * y) + .0055 * ss(.86, .97, y);
        float d = length(float2(q.x - x, max(q.y - high, 0))) - w;
        float side = saturate(.5 - (q.x - x) / w * .5);
        float3 tone = lerp(float3(.20, .055, .17), float3(.62, .30, .42), y) * (.45 + .6 * side) * (.55 + .7 * ca * y + .25 * r);
        tone = lerp(tone, float3(.62, .78, .40) * (.45 + .6 * ca), ss(.84, .97, y));
        tone = lerp(tone, tone * .10 + float3(.15, 1.0, .55) * ss(.70, .97, y) * (.5 + .5 * sin(t * 1.2 + a)) * .9, Night);
        c = lerp(c, tone, cut(d, W * 1.2) * step(0, q.y));
    }
    c = lerp(c, near_.rgb / max(near_.a, .001), near_.a);

    // Others on their way: a blue tang, and a butterfly fish.
    [loop] for (int g = 0; g < 2; g++) {
        float2 at = Guest(g).xy; float dir = Guest(g).z;
        float z = g ? .20 : .26;
        float4 s4 = swim((p - at) / z, 1 + g, -T * 8.5 - g, dir, W / z, .55 + .5 * ca);
        c = lerp(c, s4.rgb / max(s4.a, .001), s4.a);
    }

    // A manta ray sails over, wings beating slowly.
    [branch] if (t > 36 && t < 58) {
        float u = (t - 36) / 22;
        float2 q = (p - Manta.xy) / .52;
        q = turn(q, .12 * cos(u * 7));
        [branch] if (abs(q.x) < 1.15 && abs(q.y) < .8) {
            float fl = sin(t * 1.5);
            // Seen from a little below: the near wing and the far one.
            float d = length(q / float2(.27, .105)) - 1; d *= .1;
            [loop] for (int i = -1; i <= 1; i += 2) {
                float2 a = float2(.06, .0), e = float2(-.16, (i > 0 ? .50 : -.46) * (.55 + .45 * abs(fl)) + .16 * fl * 1);
                float2 x = normalize(e - a); float l = length(e - a), al = dot(q - a, x), ac = dot(q - a, float2(-x.y, x.x)) * i;
                float s = saturate(al / l);
                float wing = max(max(ac - .20 * (1 - s) * (1 - s * .3) , -ac - .13 * (1 - s)), al - l);
                d = min(d, max(wing, -al - .05));
            }
            float2 tl = seg(q, float2(-.24, 0), float2(-.72, .05 * sin(t * 1.5 - 1)));
            d = min(d, tl.x - .012 * (1 - tl.y));
            d = min(d, seg(q, float2(.24, .045), float2(.335, .055)).x - .018); d = min(d, seg(q, float2(.24, -.045), float2(.335, -.035)).x - .018);
            float up = saturate(.55 + q.y * 1.9 + .25 * fl * sign(q.y));
            float3 m = lerp(float3(.010, .030, .050), float3(.055, .115, .150), up) + float3(.10, .26, .28) * ca * .30 * up;
            m = lerp(m, float3(.50, .62, .66), ss(.62, .80, n2(q * 9 + 3)) * ss(.16, .05, abs(q.y)) * .5);
            c = lerp(c, lerp(m, c, .14), cut(d, W / .52 * 1.3));
        }
    }
    // The shark: a shadow first, then it passes close, and the reef holds its breath.
    [branch] if (t > 61 && t < 75) {
        float u = (t - 61) / 14;
        float z = lerp(.60, 1.15, ss(.1, .6, u));
        float2 q = (p - Shark.xy) / z;
        q.x = -q.x;
        float s0 = .5 - q.x;
        q.y -= sin(t * 3.2 - s0 * 4) * .035 * s0 * s0;
        [branch] if (abs(q.x) < .72 && abs(q.y) < .36) {
            float s = saturate(s0), h = .118 * pow(saturate(s / .36), .62) * (s < .36 ? 1 : pow(saturate(1 - (s - .36) / .66), .72)) + .006;
            float d = max(abs(q.y) - h * (q.y > 0 ? 1 : .86), max(-s0, s0 - 1));
            // Back fin, tail like a sickle, side fin, a small one below.
            float2 f = float2(s0 - .40, q.y - .09); d = min(d, max(max(f.y - .140 - .1 * f.x, -f.y), max(-(f.x - f.y * .62), f.x - .145 + .30 * f.y)));
            float2 g = float2(s0 - .95, q.y); float ty = abs(g.y) / (g.y > 0 ? .23 : .14);
            d = min(d, max(max(-(g.x - .17 * ty), g.x - .060 - .15 * ty * ty - .03), (ty - 1) * .1));
            float2 b = turn(float2(s0 - .36, q.y + .075), .62); d = min(d, max(abs(b.y) - .034 * (1 - b.x / .21), max(-b.x, b.x - .21)));
            float v = q.y / max(h, .01);
            float3 k3 = lerp(float3(.42, .50, .52), float3(.050, .095, .125), ss(-.42, -.18, v + .10 * sin(s * 9)));
            k3 *= .40 + .75 * saturate(.55 + v * .55); k3 += float3(.12, .30, .32) * ca * .28 * ss(0, 1, v) + float3(.10, .25, .30) * ss(.55, 1, v) * .6;
            k3 *= 1 - .6 * ss(.0045, .0015, abs(frac((s - .245) * 46) - .5) / 46) * step(.245, s) * step(s, .33) * step(abs(v), .62);
            k3 = lerp(k3, .006, ss(.010, .004, abs(q.y + .050 + .18 * (s - .11))) * step(.05, s) * step(s, .165));
            float e = length(float2(s - .105, q.y - .018));
            k3 = lerp(k3, .004, ss(.0125, .009, e)); k3 += .7 * ss(.005, .002, length(float2(s - .101, q.y - .022)));
            c = lerp(c, lerp(k3, water(p), .55 * (1 - ss(.05, .5, u))), cut(d, W / z * 1.2));
        }
    }
    // A diver comes down through the evening light, lamp in hand, and looks around.
    [branch] if (t > 79 && t < 104) {
        float u = ss(79, 88, t), off = ss(97, 104, t);
        float2 o = float2(lerp(.95, .30, u) - .30 * ss(88, 97, t) - 1.2 * off, lerp(.62, .13, u) + .04 * sin(t * .7) + .45 * off);
        float2 q = (p - o) / .46;
        q = turn(q, .16 * sin(t * .5) + .10 + .5 * off); q.x = -q.x;
        [branch] if (abs(q.x) < .85 && abs(q.y) < .55) {
            float k1 = sin(t * 3.4);
            float d = seg(q, float2(-.16, 0), float2(.13, .03)).x - .060;
            float2 kn = float2(-.34, .05 * k1), kn2 = float2(-.34, -.05 * k1);
            d = min(d, min(seg(q, float2(-.16, .01), kn).x - .038, seg(q, kn, kn + float2(-.16, -.05 * k1)).x - .026));
            d = min(d, min(seg(q, float2(-.16, -.01), kn2).x - .038, seg(q, kn2, kn2 + float2(-.16, .05 * k1)).x - .026));
            float fins = min(seg(q, kn + float2(-.16, -.05 * k1), kn + float2(-.33, -.11 * k1)).x, seg(q, kn2 + float2(-.16, .05 * k1), kn2 + float2(-.33, .11 * k1)).x) - .020;
            float arm = min(seg(q, float2(.10, .01), float2(.22, -.05)).x, seg(q, float2(.22, -.05), float2(.36, -.03)).x) - .024;
            float head = length(q - float2(.215, .050)) - .056, tank = seg(q, float2(-.11, .088), float2(.08, .112)).x - .040;
            float l = saturate(.55 + q.y * 5), px = W / .46 * 1.2;
            c = lerp(c, float3(.72, .46, .05) * (.25 + .7 * l), cut(tank, px));
            c = lerp(c, float3(.014, .018, .026) + float3(.10, .16, .18) * l * .6, cut(min(d, arm), px));
            c = lerp(c, float3(.75, .30, .05) * (.3 + .6 * l), cut(fins, px));
            c = lerp(c, float3(.020, .024, .034), cut(head, px)); c = lerp(c, float3(.20, .62, .72), cut(length((q - float2(.252, .058)) * float2(1, 1.1)) - .026, px));
            // The beam.
            float2 b = q - float2(.37, -.03); b = turn(b, .30 + .22 * sin(t * .8));
            c += float3(1.0, .95, .75) * step(0, b.x) * exp(-sq(b.y / (.012 + .20 * b.x))) * exp(-b.x * 1.6) * .55 * ss(83, 86, t);
            c += float3(1.3, 1.2, .9) * exp(-dot(q - float2(.37, -.03), q - float2(.37, -.03)) * 900);
            [loop] for (int n = 0; n < 6; n++) {
                float lf = frac(t * .45 + n * .07 + floor(n / 3.) * .5); float2 e = q - float2(.24 + .04 * sin(t * 3 + n * 2) * lf - .18 * lf, .10 + .75 * lf);
                float r = .010 + .012 * h11(n + 3) * (1 + lf); c += ss(px, 0, abs(length(e) - r)) * .35 * (1 - lf) * float3(.7, 1, 1);
            }
        }
    }
    // After dark: an octopus glides over the corals and changes its colours as it goes.
    [branch] if (t > 106 && t < 124) {
        float u = (t - 106) / 18;
        float2 q = (p - Octopus) / .34;
        [branch] if (abs(q.x) < 1.4 && abs(q.y) < .75) {
            float jet = .5 + .5 * sin(t * 2.3), d = length((q - float2(.10, .12)) / float2(.24 - .03 * jet, .19 + .04 * jet)) - 1; d *= .2;
            d = smin(d, length(q - float2(-.06, .01)) - .115, .06);
            float px = W / .34 * 1.2, sk = 9;
            [loop] for (int n = 0; n < 7; n++) {
                float r = n / 6. - .5; float2 a = float2(-.10, -.02 + .05 * r);
                [loop] for (int m = 0; m < 5; m++) { float2 b = a + float2(-.17, .030 * r * 4 * (1 - jet * .6) + .070 * sin(t * 2.3 - m * 1.1 + n * .8)) * (1 - m * .08); sk = min(sk, seg(q, a, b).x - .030 * (1 - m * .18)); a = b; }
            }
            d = smin(d, sk, .03);
            float w = n2(q * 9 + t * .7) + .25 * sin(q.x * 9 + t * 3);
            float3 hue = lerp(float3(.95, .10, .30), lerp(float3(.10, .80, .90), float3(.90, .65, .10), ss(.3, .7, w)), .5 + .5 * sin(t * .8 + q.x * 2));
            float3 oc = hue * (.12 + .55 * ss(.35, .75, w) + .55 * ss(-.030, .0, d));
            oc = lerp(oc, float3(1.1, .95, .5), cut(length(q - float2(-.065, .055)) - .030, px)); oc = lerp(oc, .0, cut(box(q - float2(-.065, .055), float2(.022, .006)), px));
            c = lerp(c, oc, cut(d, px) * .95); c += hue * .10 * exp(-max(d, 0) * 9) * step(0, d);
        }
    }
    // And lanternfish, a few lights each, blinking to one another.
    [branch] if (Night > .02) [loop] for (int y0 = 0; y0 < (int)Lanterns; y0++) {
        float2 q = (p - Lantern(y0).xy) * 13; [branch] if (dot(q, q) > 2) continue;
        q.x *= Lantern(y0).z; float on = Lantern(y0).w * Night;
        float body = length(q * float2(.62, 1.5)) - .5;
        c = lerp(c, float3(.004, .012, .024), cut(body / 13, W) * Night * .8);
        [loop] for (int n = 0; n < 4; n++) { float2 e = q - float2(-.50 + .30 * n, -.14 + .05 * sin(n * 2)); c += on * exp(-dot(e, e) * 90) * float3(.30, .95, 1.3) * 1.5; }
        c += on * exp(-dot(q - float2(.66, .18), q - float2(.66, .18)) * 60) * float3(1.2, .9, .35) * 1.3;
    }
    // One night a year the corals spawn: small glowing pearls rise from them all at once.
    [branch] if (t > 122 && t < 143) {
        int2 w1 = those(PEARLS, p.x);
        [loop] for (int m0 = w1.x; m0 < w1.y; m0++) {
            float2 e = p - K[m0].xy; float d2 = dot(e, e); [branch] if (d2 > .004) continue;
            c += Night * K[m0].z * lerp(float3(1.5, .42, .55), float3(1.6, .80, .32), K[m0].w) * (1.5 * ss(.0088, .0050, sqrt(d2)) * (.55 + .45 * ss(-.006, .006, e.y - e.x)) + .22 * exp(-d2 * 1500));
        }
    }
    // The sea itself sparkles where it is stirred.
    [branch] if (Night > 0) c += Night * exp(-dot(frac(p * 15 + float2(t * .1, 0)) - .5, frac(p * 15 + float2(t * .1, 0)) - .5) * 200) * step(.86, h21(floor(p * 15 + float2(t * .1, 0)))) * (.5 + .5 * sin(t * 2 + 30 * h21(floor(p * 15 + float2(t * .1, 0))))) * float3(.15, .85, 1.0);

    // Bubbles from under the reef, wobbling upward, and specks adrift.
    [loop] for (int n = 0; n < 8; n++) {
        float2 d = p - Bubble(n).xy; [branch] if (dot(d, d) > .002) continue; float r = Bubble(n).z, life = Bubble(n).w;
        float l = length(d);
        c += (ss(W * 1.4, 0, abs(l - r)) * .20 + exp(-dot(d - r * float2(.35, .4), d - r * float2(.35, .4)) * 30000) * .9) * float3(.65, 1, 1) * ss(1, .85, life);
    }
    float2 sp = p * 13 + float2(T * .12, T * .05);
    float2 si = floor(sp);
    sp = sp - si - .2 - .6 * h22(si);
    c += exp(-dot(sp, sp) * 260) * step(.55, h21(si)) * float3(.10, .22, .24) * (.5 + .5 * sin(T + h21(si) * 40));
    return float4(c, 1);
}
#include "frame.hlsli"
