// A world of paper, for two and a half minutes. A sheet folds itself into a crane and flies over hills cut from paper;
// another becomes a boat and crosses a paper sea in a storm; a third a fox in a wood that turns from autumn to winter;
// and at night a golden one leads the whole flock round the moon.
#define SPP 3
#define SOFT float2(.34, .12)
#define BACK
#include "common.hlsli"

#define Act ((int)K[0].x)  // 0 the crane, 1 the boat, 2 the fox, 3 the flock
#define u0 K[0].y          // seconds into this part
#define Fly K[0].z
#define Dark K[0].w
#define Storm K[1].x
#define Flash K[1].y
#define Way K[1].z
#define Cold K[1].w
#define Under K[2]         // the shadow of the fox
#define CamNow K[3]
#define Room(n) K[4 + (n)] // the middle and half size of each folded sheet
#define Things K[7].x
#define FALLS 8
#define Bird(g) K[8 + (g)]
#define Lit(g) K[23 + (g)].x
#define Lamp(l) K[38 + (l)]
#define Face(n, i) K[60 + (n) * 63 + (i)]
static float Shade = 0;

// The folded sheets: which face is nearest here, its colour, and its creases that catch the light.
void folded(inout float3 c, float2 p) {
    float best = -99;
    [loop] for (int n = (int)Things - 1; n >= 0; n--) {
        float2 off = abs(p - Room(n).xy) - Room(n).zw;
        [branch] if (max(off.x, off.y) < 0) {
            if (n == 0) best = -99;
            [loop] for (int i = 0; i < 63; i += 3) {
                float4 a = Face(n, i), b = Face(n, i + 1);
                float2 aq = p - a.xy; float3 ab = float3(a.w, b.xy); float2 ad = b.zw;
                float det = ab.x * ad.y - ab.y * ad.x, u = (aq.x * ad.y - aq.y * ad.x) / det, v = (ab.x * aq.y - ab.y * aq.x) / det, e = min(min(u, v), 1 - u - v);
                [branch] if (e < -.012) continue;
                float4 col = Face(n, i + 2); float depth = a.z + u * ab.z + v * col.w;
                if (depth < best) continue;
                best = depth;
                c = col.rgb * (1 - .45 * Storm + Flash) + .10 * ss(W * 1.4, 0, e * sqrt(abs(det)));
            }
        }
    }
}

// One sheet of the landscape: its edge, and the shadow it throws on the one behind.
void sheet(inout float3 c, float2 p, float top, float3 col, float lift) {
    c *= 1 - .42 * ss(.050 * lift, -.02, p.y - top - .018 * lift);
    float in_ = cut(p.y - top, W * 1.2);
    float3 s = col * (.90 + .20 * n2(p * float2(90, 140))) * (1 + .35 * exp(-max(top - p.y, 0) * 70));
    c = lerp(c, s, in_);
}
float cloud(float2 q) {
    float d = length(q * float2(1, 1.15)) - .085;
    d = min(d, length((q - float2(.095, -.018)) * float2(1, 1.1)) - .065);
    d = min(d, length((q - float2(-.100, -.022)) * float2(1, 1.1)) - .058);
    d = min(d, length((q - float2(.170, -.040)) * float2(1, 1.2)) - .038);
    return max(d, -(q.y + .055));
}

// A little crane of four faces, for the flock.
void mini(inout float3 c, float2 p, float2 o, float z, float dir, float flap, float3 col) {
    float2 q = (p - o) / z; q.x *= dir; [branch] if (dot(q, q) > .55) return;
    float px = W / z, s = sin(flap);
    float2 tip = float2(-.10, .10 + .46 * s), tip2 = float2(.02, .10 + .40 * s);
    float far_ = max(seg(q, float2(0, .02), tip2).x - .10 * (1 - saturate(dot(q, normalize(tip2)) / max(length(tip2), .05))), -9);
    float neck = seg(q, float2(.12, -.02), float2(.40, .24)).x - lerp(.035, .010, saturate((q.x - .12) / .28)), head = seg(q, float2(.40, .24), float2(.52, .17)).x - .014, tl = seg(q, float2(-.12, -.02), float2(-.46, .20)).x - lerp(.035, .006, saturate((-q.x - .12) / .34));
    float body = max(abs(q.y + .01) - .060 * (1 - abs(q.x) / .20), abs(q.x) - .20), near_ = seg(q, float2(-.02, .0), tip).x - .115 * (1 - saturate(dot(q, normalize(tip + 1e-3)) / max(length(tip), .05)));
    c = lerp(c, col * .55, cut(far_, px)); c = lerp(c, col * .78, cut(min(neck, min(head, min(tl, body))), px)); c = lerp(c, col * (.85 + .35 * s), cut(near_, px));
}

// Behind the boat: a night sky of paper, a moon, and sheets of water that swing against each other.
float3 sea(float2 p, float fly, float storm, float fl) {
    float3 c = lerp(float3(.030, .060, .130), float3(.010, .018, .050), storm);
    float2 m = p - float2(-.42, .17); float r = length(m);
    [loop] for (int i = 4; i >= 1; i--) { float rr = .11 + .13 * i; c *= 1 - .22 * ss(.05, 0, abs(r - rr)) * step(rr, r); c = lerp(c, lerp(float3(.19, .25, .36), float3(.035, .065, .145), i / 4.) * lerp(1, .45, storm), cut(r - rr, W * 1.2)); }
    c = lerp(c, float3(.92, .86, .68) * lerp(1, .5, storm), cut(r - .110, W * 1.2) * (1 - cut(length(m - float2(.045, .028)) - .092, W * 1.2)));
    // Stars on threads; clouds that darken; lightning folded from yellow paper.
    float n0 = round((p.x + 1) / .29); [branch] if (Half > 1.3 || (n0 >= 0 && n0 < 8)) { float n = n0; float2 q = p - float2(-1.0 + .29 * n + .012 * sin(T * .7 + n), .20 + .20 * h11(n + 3)); float a = atan2(q.y, q.x) + .3 * sin(T * .5 + n); float st = length(q) - .016 * (.65 + .35 * cos(a * 5)); c = lerp(c, float3(.42, .42, .48), ss(W * .8, 0, abs(q.x)) * step(0, q.y) * .22); c = lerp(c, float3(1.0, .80, .38) * (1 - .7 * storm), cut(st, W)); }
    [loop] for (int h = 0; h < 3; h++) {
        float x = p.x + fly * (.25 + .2 * h) + h * 1.3, cell = .92, n = floor(x / cell); float2 q = float2(x - (n + .5) * cell, p.y - .33 + .05 * h);
        float d = cloud(q / 1.55) * 1.55; c *= 1 - .36 * storm * ss(.030, -.02, cloud((q - float2(-.016, -.024)) / 1.55) * 1.55);
        c = lerp(c, lerp(float3(.20, .25, .36), float3(.085, .090, .125), storm) * (1 + 1.3 * q.y) + fl * .25, cut(d, W * 1.2) * ss(.0, .3, storm));
    }
    [branch] if (fl > .02) { float2 q = p - float2(.34, .30); float z2 = abs(q.x + .045 * (abs(frac(q.y * 4.1) - .5) * 4 - 1) * step(q.y, 0)) - .020 * saturate(1 + q.y * 1.6); c = lerp(c, float3(1.6, 1.25, .35), cut(max(z2, max(q.y, -q.y - .48)), W) * step(.2, fl)); c += fl * float3(.20, .20, .28); }
    return c;
}
float waveTop(float x, int i, float storm) { float u = x * (4.6 - .5 * i) + i * 2.1, s = 1 - abs(sin(u * .5 + .3 * sin(u * .5))); return -.16 - .085 * i + (.035 + .045 * storm) * (s * 2 - 1) + .010 * sin(x * 13 + i); }
// Trunks, one row behind the other, leaves and then snow cut from paper.
float3 wood(float2 p, float way, float cold) {
    float3 c = lerp(float3(.30, .120, .050), float3(.085, .110, .175), cold);
    float2 s = p - float2(.40, .22); [loop] for (int i = 3; i >= 1; i--) { float rr = .07 + .15 * i; c = lerp(c, lerp(lerp(float3(.86, .46, .14), float3(.36, .150, .060), i / 3.), lerp(float3(.52, .58, .70), float3(.12, .15, .23), i / 3.), cold), cut(length(s) - rr, W * 1.3)); }
    [loop] for (int l = 0; l < 3; l++) {
        float cell = .31 - .03 * l, x = p.x + way * (.30 + .32 * l) + l * 2.7, n = floor(x / cell), g = h11(n + l * 31), fx = x - (n + .5 + (g - .5) * .5) * cell, w = (.020 + .016 * l) * (.7 + .6 * g) * (1 + .25 * p.y);
        float d = abs(fx + .010 * sin(p.y * 5 + g * 9)) - w;
        float br = min(abs(p.y - .10 - .22 * g - fx * (g > .5 ? 1.1 : -1.1)) - .007, 9); br = max(br, abs(fx) - cell * .36); br = max(br, (g > .5 ? -1 : 1) * fx - .01);
        d = min(d, br);
        float3 tr = lerp(lerp(float3(.21, .075, .045), float3(.070, .028, .030), l / 2.), lerp(float3(.13, .15, .21), float3(.045, .050, .075), l / 2.), cold);
        c *= 1 - .36 * ss(.030, -.01, d - .008 + .0 * fx); c = lerp(c, tr * (.92 + .16 * n2(p * float2(120, 40))), cut(d, W * 1.2));
        // Round crowns at the top: red and gold, later white.
        float2 q = float2(fx, p.y - .44 + .05 * g); float cr = length(q * float2(.75, 1)) - .135 * (.8 + .4 * g) - .010 * sin(atan2(q.y, q.x) * 9 + g * 20);
        float3 cc = lerp(g < .33 ? float3(.86, .165, .045) : g < .66 ? float3(.95, .46, .07) : float3(.72, .085, .050), float3(.60, .66, .76), cold) * lerp(.55, 1, l / 2.);
        c *= 1 - .32 * ss(.030, -.02, cr - .012); c = lerp(c, cc * (1 + .8 * q.y) * (.92 + .16 * n2(p * 130)), cut(cr, W * 1.2));
    }
    float gy = -.300 + .016 * sin((p.x + way * 1.05) * 4) + .007 * sin((p.x + way * 1.05) * 11);
    sheet(c, p, gy, lerp(float3(.50, .175, .050), float3(.62, .68, .78), cold), 1.0);
    return c;
}

float4 back(float2 p) {
    // The shadow of the nearest one on what lies behind it.
    Shade = 0;
    if (Act == 3) p = CamNow.xy + p / CamNow.z;
    float2 q = p + float2(.035, .055), off = abs(q - Room(0).xy) - Room(0).zw - .03;
    [branch] if (max(off.x, off.y) < 0) [loop] for (int i = 0; i < 63; i += 3) {
        float4 a = Face(0, i), b = Face(0, i + 1);
        float2 aq = q - a.xy, ab = float2(a.w, b.x), ad = b.zw;
        float det = ab.x * ad.y - ab.y * ad.x, u = (aq.x * ad.y - aq.y * ad.x) / det, v = (ab.x * aq.y - ab.y * aq.x) / det;
        Shade = max(Shade, ss(-.022, .010, min(min(u, v), 1 - u - v) * (sqrt(abs(det)) + 1e-5)));
    }
    return 0;
}

float4 paint(float2 p, float k) {
    float t = u0, fly = Fly, storm = Storm, fl = Flash, cold = Cold, way = Way;
    float3 c = 0;
    [branch] if (Act == 0) {
        // Evening: the sun is a disc of glowing paper behind rings of ever darker sheets.
        float2 s0 = p - float2(.34, .035);
        float r = length(s0);
        c = float3(.040, .022, .070);
        [loop] for (int i = 5; i >= 1; i--) {
            float rr = .155 + .135 * i + .010 * sin(T * .25 + i);
            float3 ring = lerp(float3(.72, .17, .085), float3(.060, .028, .088), pow(i / 5.5, .62));
            c *= 1 - .22 * ss(.05, 0, abs(r - rr)) * step(rr, r);
            c = lerp(c, ring, cut(r - rr, W * 1.2));
        }
        c *= 1 - .25 * ss(.06, .0, r - .150) * step(.150, r);
        c = lerp(c, lerp(float3(1.9, .85, .24), float3(1.5, .42, .14), ss(.14, -.14, s0.y)), cut(r - .150, W * 1.2));

        // Hills, each sheet passing faster than the one behind; paper clouds hang between them on threads.
        [loop] for (int h = 0; h < 4; h++) {
            float x = p.x + fly * (.35 + .55 * h) + h * 3.1;
            float top = -.06 - .105 * h + .085 * sin(x * (1.7 + .5 * h)) * (1 - .12 * h) + .040 * sin(x * (4.1 + h) + 1) + (h == 1 ? .05 * tri(x * .55) : 0);
            float3 col = lerp(float3(.30, .085, .125), float3(.012, .030, .060), pow(h / 3., .70));
            sheet(c, p, top, col, .6 + .3 * h);
            if (h < 3) {
                float cell = 1.25 + .25 * h, xx = p.x + fly * (.50 + .55 * h) + h * 1.9, n = floor(xx / cell);
                float2 q = float2(xx - (n + .5) * cell - (h21(float2(n, h)) - .5) * .5, p.y - .27 + .15 * h - .10 * h21(float2(n, h + 5)) - .010 * sin(T * .7 + n * 2 + h));
                float z = 1.05 + .22 * h;
                float d = cloud(q / z) * z;
                c *= 1 - .36 * ss(.030, -.02, cloud((q - float2(-.016, -.024)) / z) * z);
                float3 cc = lerp(float3(.66, .30, .27), float3(.38, .36, .50), h / 2.) * (1.05 + 1.6 * q.y);
                c = lerp(c, cc * (.92 + .16 * n2(p * 130)), cut(d, W * 1.2));
                c = lerp(c, cc * .55, ss(W * .9, 0, abs(q.x)) * step(.05 * z, q.y) * .35);
            }
        }
        // Pines on the last hill, cut with scissors.
        { float x = p.x + fly * 2.0 + 9.3, cell = .33, n = floor(x / cell), g = h11(n + 3);
          float top = -.375 + .0544 * sin(x * 3.2) + .040 * sin(x * 7.1 + 1);
          float2 q = float2(x - (n + .5) * cell - (g - .5) * .12, p.y + .40);
          float hi = .16 + .10 * g, tier = frac(q.y / hi * 3);
          float d = abs(q.x) - (1 - q.y / hi) * .055 * (1.2 - .5 * tier) * step(0, q.y) * step(q.y, hi);
          if (g > .35) c = lerp(c, float3(.010, .026, .048), cut(d, W * 1.2) * step(0, q.y) * step(q.y, hi)); }

    } else if (Act == 1) {
        // The boat.
        c = sea(p, way, storm, fl);
        sheet(c, p, waveTop(p.x + way * .7, 0, storm), lerp(float3(.060, .155, .250), float3(.030, .070, .110), storm), .8);
    } else if (Act == 2) {
        // The fox.
        c = wood(p, way, cold);
        c *= 1 - ss(.9, .2, length((p - float2(Under.x, -.318)) * float2(3.2, 26))) * Under.y;
    } else {
        // Night, and the golden one before all the others.
        HELD(CamNow, p)
        c = float3(.010, .013, .040); float2 m = p - float2(.0, .02); float r = length(m);
        [loop] for (int i = 5; i >= 1; i--) { float rr = .20 + .125 * i; c *= 1 - .24 * ss(.05, 0, abs(r - rr)) * step(rr, r); c = lerp(c, lerp(float3(.125, .135, .240), float3(.016, .019, .055), pow(i / 5.5, .6)), cut(r - rr, W * 1.2)); }
        c *= 1 - .3 * ss(.06, .0, r - .215) * step(.215, r); c = lerp(c, float3(.93, .89, .74) * (1 - .16 * ss(.50, .56, n2(m * 11 + 4)) - .12 * ss(.60, .64, n2(m * 21))), cut(r - .215, W * 1.2));
        [loop] for (int m0 = 0; m0 < 2; m0++) { float n = round((p.x + 1.05 - (m0 ? sign(p.x) * .30 : 0)) / .21); if (Half < 1.3 && (n < 0 || n > 10)) continue; float X = -1.05 + .21 * n; if ((abs(X) < .30) != (m0 == 1)) continue; if (m0) X += sign(X + .01) * .30; float2 q = p - float2(X + .010 * sin(T * .6 + n), .10 + .34 * h11(n + 6)); float a = atan2(q.y, q.x) + .4 * sin(T * .4 + n * 2), sr = .021 * (.7 + .6 * h11(n)); c = lerp(c, .20, ss(W * .8, 0, abs(q.x)) * step(0, q.y) * .30); c = lerp(c, float3(1.0, .80, .36) * (.65 + .35 * sin(T * 1.3 + n * 2)), cut(length(q) - sr * (.62 + .38 * cos(a * 5)), W)); }
        [loop] for (int h = 0; h < 3; h++) { float x = p.x + fly * (.3 + .4 * h) + h * 2.3; sheet(c, p, -.245 - .075 * h + .060 * sin(x * (2.1 + .6 * h)) + .028 * sin(x * 5.3 + h), lerp(float3(.050, .062, .135), float3(.010, .014, .036), h / 2.), .8); }
        // Lanterns of paper rise from behind the hills, a light in each; a comet on a wire goes by.
        [loop] for (int l0 = 0; l0 < 18; l0++) { float2 q = p - Lamp(l0).xy; float z0 = Lamp(l0).z; [branch] if (dot(q, q) > .09) continue; q.y /= 1.25; float d0 = max(abs(q.x) - z0 * (1 - .28 * sq(q.y / z0)), abs(q.y) - z0); c += float3(1.0, .42, .10) * .16 * exp(-length(q) / z0 * .9); c = lerp(c, lerp(float3(1.35, .62, .17), float3(.85, .20, .05), saturate(.5 + q.y / z0 * .6)) * (.85 + .15 * sin(t * 5 + l0)) * (.82 + .18 * step(.5, frac(q.x / z0 * 1.6))), cut(d0, W)); c = lerp(c, float3(.30, .07, .03), cut(abs(abs(q.y) - z0 * .96) - z0 * .09, W) * step(abs(q.x), z0 * .75)); }
        [branch] if (t > 25.5 && t < 33.5) { float u1 = (t - 25.5) / 8; float2 h0 = float2(lerp(-1.25, 1.35, u1), .30 + .10 * sin(u1 * PI)), q = turn(p - h0, -.16 + .30 * u1); [loop] for (int r0 = 0; r0 < 5; r0++) { float y0 = (r0 - 2) * .0115, wv = y0 * (1 - q.x * 3.2) + .010 * sin(q.x * 22 + t * 6 + r0) * saturate(-q.x * 6); c = lerp(c, r0 % 2u ? float3(.95, .72, .25) : float3(.90, .88, .80), cut(max(abs(q.y - wv) - .0042, max(q.x, -q.x - .30 - .05 * sin(r0 * 3.)) ), W)); } float st0 = length(q) * (1 + .40 * cos(atan2(q.y, q.x) * 5)); c = lerp(c, float3(1.1, .82, .30), cut(st0 - .030, W)); }
        // The flock comes from everywhere, joins the ring, and goes out with it.
        [loop] for (int g = 0; g < 15; g++) {
            float3 col = g % 4u == 0 ? float3(.95, .20, .10) : g % 4u == 1 ? float3(.95, .93, .90) : g % 4u == 2 ? float3(.20, .52, .85) : float3(.95, .45, .62);
            mini(c, p, Bird(g).xy, abs(Bird(g).z), sign(Bird(g).z), Bird(g).w, col * Lit(g));
        }
    }
    c *= 1 - .30 * Shade;
    folded(c, p);
    if (Act == 1) {
        // The nearer water, foam on its edges, paper fish that leap; rain of thin strips.
        [loop] for (int i = 1; i < 4; i++) {
            float top = waveTop(p.x + way * (.7 + .45 * i), i, storm);
            sheet(c, p, top, lerp(lerp(float3(.075, .215, .330), float3(.020, .060, .125), (i - 1) / 2.), float3(.025, .050, .080), storm * .6) + fl * .10, .9);
            c = lerp(c, float3(.78, .82, .84) * (1 - .4 * storm), cut(abs(p.y - top + .012) - .0055, W) * .85);
            if (i == 2) { float a = (t - 10.5) / 1.5, a2 = (t - 28.0) / 1.5; if (a > 1) a = a2; if (a > 0 && a < 1) { float2 q = p - float2(.52 - .42 * a, -.34 + .36 * 4 * a * (1 - a)); q = turn(q, (a - .5) * 2.4); q.x = -q.x; float fi = max(abs(q.y) - .034 * (1 - sq((q.x - .01) / .075)), abs(q.x - .01) - .075); fi = min(fi, max(abs(q.y) + (q.x + .060) * .9, -q.x - .105)); c = lerp(c, float3(1.0, .42, .10) * (.75 + 6 * q.y), cut(fi, W)); } }
        }
        float2 rn = turn(p, .34) * float2(26, 2.4); rn.y += T * 5 + h11(floor(rn.x)) * 9;
        c = lerp(c, float3(.30, .36, .46), storm * step(.62, h21(floor(rn))) * ss(.20, .08, abs(frac(rn.x) - .5)) * step(abs(frac(rn.y) - .5), .30) * .55);
    }
    [branch] if (Act == 2) {
        int2 w = those(FALLS, p.x);
        [loop] for (int g = w.x; g < w.y; g++) {
            // Leaves, then snow.
            float4 L = K[g]; float2 q = p - L.xy; [branch] if (dot(q, q) > .0009) continue;
            if (L.w > 1.5) { c = lerp(c, float3(.90, .93, .98), cut(length(q) - .0085 - .004 * frac(L.z * 7), W)); continue; }
            float2 e = turn(q, L.z); e.y /= .35 + .65 * abs(cos(L.z * 1.3));
            c = lerp(c, L.w > .5 ? float3(.95, .22, .05) : float3(1.0, .62, .10), cut(max(abs(e.y) - .013 * (1 - sq(e.x / .026)), abs(e.x) - .026), W));
        }
    }
    return float4(c * Dark, 1);
}
#include "frame.hlsli"
