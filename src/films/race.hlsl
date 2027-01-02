// A Le Mans prototype through its 24 hours: it starts into the sunset, passes a rival in the dusk, drives through night
// and rain, stops at the pits, and takes the flag in the morning. Two and a half minutes. Metres, and +x is forward.
#define SPP 3
#define SOFT float2(.36, .12)
#define BACK
#include "common.hlsli"

#define Night K[0].y
#define Rain K[0].z
#define Brake K[0].w
#define Ways K[1].xy          // how far it has come, as the shutter opens and closes
#define Pit K[1].z
#define Gap K[1].w            // how far ahead the rival is
#define Sun K[2].xyz          // where the light comes from, its colour, the sky at the horizon and above
#define SunCol K[3].xyz
#define Low K[4].xyz
#define High K[5].xyz
#define Eye K[6].xyz          // the camera: where it is, which way is back, right and up, and how wide it sees
#define Wide K[6].w
#define Dir K[7].xyz
#define Rx K[8].xyz
#define Ry K[9].xyz
#define Front(j) K[10 + (j)]  // on the picture: a head lamp and where its beam goes; a tail lamp
#define Tail(j) K[12 + (j)].xy
#define Spark(n) K[14 + (n)]
#define Glow(n) K[26 + (n)].x
#define PAPERS 40
static float Now, Dist, Roll, t;
static float3 Glare = 0; static float4 Spray = 0;
static float3 Paint;          // the colour of the car being looked at

float ell(float3 p, float3 r) { float k = length(p / r); return k * (k - 1) / max(length(p / (r * r)), 1e-4); }
float bx(float3 p, float3 b, float r) { float3 q = abs(p) - b + r; return length(max(q, 0)) + min(max(q.x, max(q.y, q.z)), 0) - r; }

// Distance to the car without its wheels.
float shell(float3 p) {
    p.z = abs(p.z);
    // A low wedge, wide at the floor.
    float top = lerp(.40, .56, ss(2.45, .9, p.x)) - .10 * ss(-1.4, -2.5, p.x);
    float d = bx(p - float3(-.05, top * .5 + .03, 0), float3(2.38, top * .5 - .03, .90 - .22 * ss(.55, 1.5, p.x) * ss(2.6, 1.9, p.x) * 0 - .12 * sq(saturate((p.x - 1.5) / .95))), .13);
    // Fenders over the wheels, with a valley between them and the cabin.
    d = smin(d, ell(p - float3(1.47, .44, .70), float3(.72, .34, .25)), .12);
    d = smin(d, ell(p - float3(-1.42, .47, .71), float3(.86, .38, .26)), .14);
    d = smax(d, -ell(p - float3(.55, .78, .50), float3(1.35, .30, .17)), .10);
    // The cabin runs out into the tail.
    d = smin(d, ell(p - float3(.12, .60, 0), float3(1.18, .43, .47)), .10);
    d = smin(d, ell(p - float3(-1.1, .55, 0), float3(1.35, .30, .26)), .10);
    // Room for the wheels.
    float2 f = p.xy - float2(1.47, .34), r = p.xy - float2(-1.42, .35);
    d = smax(d, -max(min(length(f), length(r)) - .415, .50 - p.z), .02);
    // Fin and wing.
    d = min(d, bx(p - float3(-1.55, .80, 0), float3(.85, .15 - .11 * ss(-1.3, -.7, p.x), .018), .012));
    d = min(d, bx(p - float3(-2.28, 1.00 + .25 * sq(p.x + 2.1), 0), float3(.20, .028, .84), .02));
    d = min(d, bx(p - float3(-2.26, .86, .84), float3(.24, .17, .020), .015));
    return d;
}
float wheels(float3 p) {
    p.z = abs(p.z);
    p.x = p.x > 0 ? p.x - 1.47 : p.x + 1.42;
    float2 q = float2(length(p.xy - float2(0, .345)) - .345, abs(p.z - .735) - .145);
    return length(max(q + .05, 0)) + min(max(q.x, q.y) + .05, 0) - .05;
}
float map(float3 p) { return min(shell(p), wheels(p)); }

bool hitbox(float3 o, float3 d, float3 lo, float3 hi, out float a, out float b) {
    float3 i = 1 / d, t0 = (lo - o) * i, t1 = (hi - o) * i, n = min(t0, t1), f = max(t0, t1);
    a = max(max(n.x, n.y), max(n.z, 0)); b = min(f.x, min(f.y, f.z));
    return a < b;
}
float march(float3 o, float3 d, int n) {
    float a, b;
    if (!hitbox(o, d, float3(-2.6, 0, -1), float3(2.5, 1.08, 1), a, b)) return -1;
    [loop] for (int i = 0; i < n; i++) {
        float h = map(o + d * a);
        if (h < .012) return a;
        a += max(h * .92, .012);
        if (a > b) return -1;
    }
    return a < b - .05 ? a : -1;
}

// What the paint and the wet road mirror: sky, sun, and the lamps along the track going over.
float3 around(float3 o, float3 d) {
    float3 c = lerp(Low, High, ss(-.02, .55, d.y)) + SunCol * (pow(saturate(dot(d, Sun)), 30) * 1.3 + pow(saturate(dot(d, Sun)), 5) * .16);
    if (d.y > .03) {
        float2 q = o.xz + d.xz * (5.2 - o.y) / d.y;
        float l = (frac((q.x + Dist) / 15) - .5) * 15;
        float lamp = ss(1.3, .5, abs(l)) * ss(1.1, .4, abs(abs(q.y) - 3.4));
        c += Night * lamp * float3(3.4, 3.1, 2.6);
    } else if (d.y < -.02) c = lerp(c, float3(.012, .012, .016) + Low * .12, .9);
    return c;
}

// The far side: a painted wall with a fence on it, then trees, tents full of light, and the big wheel.
float3 backdrop(float3 o, float3 d) {
    float3 c = lerp(Low, High, ss(-.01, .17, d.y));
    float sun = saturate(dot(d, Sun));
    c += SunCol * (ss(.9975, .9988, sun) * 2.2 + pow(sun, 90) * .55 + pow(sun, 9) * .22);
    float az = atan2(d.x, abs(d.z)) + (d.z > 0 ? 3 : 0);
    c += Night * (1 - Rain) * stars(float2(az, d.y) * 75 + 5, .22, .13) * .9;
    float cl = n2(float2(az * 3 + Now * .01, d.y * 34)) * .6 + .4 * n2(float2(az * 9, d.y * 80));
    c = lerp(c, Low * 1.2 + SunCol * .10, ss(.45, .8, cl) * ss(.015, .05, d.y) * ss(.17, .06, d.y) * .6 * (1 - Night * .8));
    float slide = Now * .055;
    // The wheel turns slowly in the distance and never quite leaves.
    float2 w = float2(az - .05 + .22 * sin(Now * .05), d.y - .055);
    float r = length(w);
    [branch] if (r < .05) {
        float a = atan2(w.y, w.x) / TAU * 10 + Now * .05, sp = ss(.0034, .0010, abs(frac(a) - .5) / 10 * TAU * r);
        float3 hue = .5 + .5 * cos(TAU * (float3(0, .33, .67) + Now * .05 + r * 6));
        c = lerp(c, Low * .25 + .002, step(r, .032) * .35);
        c += (.12 + .9 * Night) * (float3(1.3, .75, .28) * ss(.0042, .0016, abs(r - .031)) * 1.4 + hue * sp * step(r, .030) * .9 + float3(1.6, .3, .4) * exp(-r * r * 60000));
    }
    float tree = .016 + .026 * n1((az + slide) * 24) + .012 * n1((az + slide) * 80);
    c = lerp(c, Low * .14 + float3(.0015, .002, .003), cut(d.y - tree, .008));
    float la = (az + slide * 1.6) * 40, li = floor(la);
    c += (Night * .9 + .08) * step(.35, h11(li + 4)) * exp(-dot(float2(frac(la) - .5, (d.y - .012 - .012 * h11(li)) * 55), float2(frac(la) - .5, (d.y - .012 - .012 * h11(li)) * 55)) * 14) * lerp(float3(1.9, 1.1, .45), float3(.5, .9, 1.9), step(.75, h11(li + 9))) * 1.3;
    return c;
}
// Colours of the boards on the wall, smeared along the way.
float3 wall(float3 p) {
    float x = p.x + Dist, b = x / 5.5, i = floor(b), h = h11(i + 3);
    float3 c = h < .34 ? float3(.26, .27, .30) : h < .62 ? float3(.012, .050, .095) : h < .86 ? float3(.016, .070, .072) : float3(.30, .17, .035);
    float mark = step(.25, abs(frac(b * 3) - .5)) * ss(.16, .10, abs(p.y - .52));
    c = lerp(c, h < .34 ? .03 : .34, mark * .8 * step(.15, frac(b)) * step(frac(b), .85));
    float l = (frac(x / 15) - .5) * 15;
    float3 lit = Low * .6 + High * .7 + SunCol * .10 + Night * float3(1, .88, .70) * (.10 + .75 * exp(-sq(l / 3.2)));
    return c * lit * (.5 + .5 * p.y);
}

float3 road(float3 o, float3 d, float t, out float wet) {
    float3 p = o + d * t;
    float x = p.x + Dist, z = p.z;
    float far = exp(-max(t - 9, 0) * .028);
    float grain = n2(float2(x * .5, z * 13)) * .6 + .4 * n2(float2(x * 1.7, z * 31));
    float3 base = float3(.040, .040, .046) * (.6 + .8 * grain);
    base = lerp(base, float3(.016, .016, .019), .55 * exp(-sq((abs(z) - .74) * 4)));       // the rubbered line
    base = lerp(base, .42, .8 * ss(.10, .05, abs(z + 3.3)));
    float kerb = step(3.9, abs(z)) * step(abs(z), 4.7);
    base = lerp(base, lerp(float3(.50, .48, .46), float3(.48, .030, .022), ss(.45, .55, tri(x / 2.6))), kerb);
    base = lerp(base, float3(.020, .045, .014) * (.5 + grain), step(4.7, abs(z)));
    float3 lit = Low * .55 + High * .8 + SunCol * saturate(Sun.y * 1.8 + .10) + Night * .045;
    // The lamps' pools of light, and the car's own beams.
    float l = (frac(x / 15) - .5) * 15;
    lit += Night * float3(1.0, .88, .70) * .62 * exp(-sq(l / 4.2)) * exp(-sq((abs(z) - 2.4) / 2.6));
    float2 b = float2(p.x - 2.3, abs(z) - .62);
    lit += (Night * .9 + .12) * float3(3.2, 2.9, 2.3) * ss(0, 1.2, b.x) * exp(-max(b.x, 0) * .24) * exp(-sq(b.y / (.45 + .22 * max(b.x, 0))));
    // Red from behind, and the glow of the discs.
    lit += float3(1.9, .07, .04) * (.20 + .9 * Brake) * ss(-2.3, -2.9, p.x) * exp((p.x + 2.4) * .9) * exp(-sq(z / 1.0));
    // Its shadow.
    float2 s = float2(max(abs(p.x + .02) - 2.05, 0), max(abs(z) - .62, 0));
    lit *= 1 - .93 * exp(-dot(s, s) * 9);
    wet = Rain * (.35 + .65 * ss(.40, .62, n2(float2(x * .16, z * .9)))) * step(abs(z), 4.7);
    return lerp(lerp(Low, High, .1) * .5, base * lit, far);
}

float3 skin(float3 p, float3 d) {
    float3 c = 0;
    float2 e = float2(.022, -.022);
    float3 n = normalize(e.xyy * map(p + e.xyy) + e.yyx * map(p + e.yyx) + e.yxy * map(p + e.yxy) + e.xxx * map(p + e.xxx));
    float az = abs(p.z);
    bool wheel = wheels(p) < shell(p);
    float3 base = Paint;
    float gloss = .9, rough = 0;
    float ao = saturate(.35 + 1.1 * p.y) * saturate(.5 + .5 * n.y + .35);
    if (wheel) {
        float2 q = float2(p.x > 0 ? p.x - 1.47 : p.x + 1.42, p.y - .345);
        float r = length(q);
        float side = ss(.5, .8, abs(n.z));
        base = float3(.012, .012, .014);
        gloss = .10;
        // The mark on the tyre, and the rim, smeared by the speed; a disc that glows when it brakes.
        base = lerp(base, float3(.75, .52, .05), side * ss(.018, .010, abs(r - .292)) * .8);
        float a = atan2(q.y, q.x) + Roll, blades = .5 + .5 * sin(a * 7);
        float3 rim = float3(.20, .21, .23) * (.35 + .75 * blades) + .12 * ss(.02, .0, abs(r - .235));
        c = rim * (Low + High + Night * .12 + SunCol * .4 * saturate(Sun.z * n.z + .3));
        c += float3(4.6, 1.05, .12) * (Brake * .95) * ss(.205, .17, r) * ss(.07, .10, r) * (1 - .7 * blades);
        c *= ss(.245, .235, r);
        side *= step(r, .245);
        gloss *= 1 - side;
        base = lerp(base, 0, side);
    } else {
        // Vermilion, a white stripe over the nose and the cabin, a dark floor, a number on the door.
        base = lerp(base, .78, ss(.17, .155, az) * step(.3, n.y + .3 * step(.9, p.x)) * step(-2.0, p.x));
        base = lerp(base, float3(.012, .012, .015), ss(.185, .165, p.y));
        base = lerp(base, float3(.014, .014, .018), step(.865, p.y) * step(p.x, -2.0));
        float2 q = p.xy - float2(-.30, .36);
        float disc = ss(.160, .145, length(q)) * step(.80, az);
        base = lerp(base, .82, disc);
        float one = ss(.022, .014, abs(q.x - .048)) * step(abs(q.y), .088);
        float two = min(min(box(q - float2(-.045, .078), float2(.038, .012)), box(q - float2(-.045, -.078), float2(.038, .012))), seg(q, float2(-.075, -.07), float2(-.015, .065)).x - .012);
        base = lerp(base, .012, disc * max(one, ss(.010, .0, two)));
        // Glass: dark, round, and mirroring everything.
        float3 g = p - float3(.12, .60, 0);
        float glass = ss(.02, .045, p.y - .665 + .10 * ss(.35, 1.1, p.x)) * step(az, .46) * ss(-.62, -.55, p.x) * ss(.95, .6, ell(g, float3(1.18, .43, .47)) * 20);
        glass *= 1 - ss(.030, .018, abs(p.x + .02 - .25 * (p.y - .7))) * step(.30, az);
        base = lerp(base, float3(.006, .008, .012), glass);
        gloss = lerp(gloss, 1.6, glass);
    }
    float3 r = reflect(d, n);
    float fr = .05 + .55 * pow(saturate(1 + dot(d, n)), 4);
    float l = (frac((p.x + Dist) / 15) - .5) * 15;
    float3 amb = lerp(Low * .5 + .004, High * 1.1 + Low * .35, .5 + .5 * n.y);
    float3 key = SunCol * saturate(dot(n, Sun)) * 1.15;
    key += Night * float3(1.0, .90, .74) * .62 * (.25 + exp(-sq(l / 3.5))) * saturate(n.y * .7 + .25 * abs(n.z) + .1);
    c = (wheel ? c * ss(.5, .8, abs(n.z)) : 0) + base * (amb + key) * ao;
    c += min(around(p, r), 2.2) * fr * gloss * lerp(ao, 1, .5) * 1.25;
    // The lamps themselves.
    float3 h = p - float3(2.10, .475, 0);
    float head = ss(.16, .11, length(float2(h.x * .55, h.y * 1.5))) * ss(.50, .56, az) * ss(.90, .84, az) * step(.15, n.x + .2);
    c = lerp(c, float3(5.5, 5.2, 4.4) * (.45 + .55 * Night), head);
    float tail = step(p.x, -2.32) * ss(.030, .018, abs(p.y - .455)) * step(.25, az) * step(az, .84);
    c = lerp(c, float3(5.5, .22, .10) * (.45 + .9 * Brake), tail);
    return c;
}

float4 back(float2 p) {
    Glare = 0; Spray = 0;
    // Light in the air: the beams, halos round the lamps, spray behind the wheels.
    float3 dir = Dir;
    [loop] for (int j = 0; j < 2; j++) {
        float2 sa = Front(j).xy, pp = (p + float2(0, .015)) * Wide * .5, e = pp - sa;
        float face = saturate(.25 + dir.x * 1.3);
        Glare += (.30 + .7 * Night) * float3(1, .93, .78) * face * (exp(-dot(e, e) * 60) * .9 + exp(-length(e) * 5.2) * .20 + exp(-abs(e.y) * 42) * exp(-abs(e.x) * 2.4) * .28);
        // The beam, drawn along the line it shines.
        float2 ax = Front(j).zw;
        float l = dot(e, ax) / dot(ax, ax), h = length(e - ax * l);
        Glare += Night * (.10 + .22 * Rain) * float3(1, .92, .75) * step(0, l) * exp(-l * 2.3) * exp(-sq(h / (.05 + .42 * l)));
        e = pp - Tail(j);
        Glare += float3(1.5, .05, .025) * saturate(.35 - dir.x * 1.2) * (.35 + .9 * Brake) * (exp(-dot(e, e) * 34) + .35 * exp(-length(e) * 3.4));
    }
    [branch] if (Rain > 0) {
        float3 o = Eye, d = normalize(-dir * 15 + (Rx * p.x + Ry * (p.y + .015)) * Wide * .5);
        float3 back = o + d * (15 - .6 * dir.x);
        float2 q = float2(-back.x - 1.9, back.y);
        float n = q.x < 0 ? 0 : fbm(float2(back.x * 1.5 + Now * 14, back.y * 2.6 - Now * 1.1), 3);
        float cloud = ss(0, 1.0, q.x) * exp(-max(q.x, 0) * .33) * exp(-sq(q.y / (.35 + .34 * max(q.x, 0)))) * step(0, q.y) * ss(.28, .75, n);
        Spray = float4(Low * 2.2 + .05 * Night + float3(.9, .06, .03) * (.12 + .5 * Brake) * exp(-max(q.x, 0) * .9), cloud * Rain * .62);
    }
    return 0;
}

float4 paint(float2 p, float k) {
    // A shutter: fast things smear.
    t = K[0].x; Now = T + (k - .5) * .016; Dist = lerp(Ways.x, Ways.y, k); Roll = Dist / .345;
    float gap = Gap;
    float3 o = Eye, dir = Dir, rx = Rx, ry = Ry, d = normalize(-dir * 15 + (rx * p.x + ry * (p.y + .015)) * Wide * .5);

    float3 c = 0;
    float tg = d.y < 0 ? -o.y / d.y : 1e5, wet = 0;
    Paint = float3(.62, .040, .016);
    float th = march(o, d, 46), tr2 = -1;
    float3 off = float3(gap, 0, -2.75);
    [branch] if (t > 7 && t < 47) tr2 = march(o - off, d, 40);
    [branch] if (!(tr2 > 0 && tr2 < tg) && !(th > 0 && th < tg)) {
    // The wall along the side of the track that is behind the car.
    float side = d.z < 0 ? -6.4 : 6.4, tw = (side - o.z) / d.z;
    float3 hit = o + d * tw;
    bool board = tw > 0 && tw < 90 && hit.y > 0 && hit.y < 1.02;
    // Beside the pits there are garages instead: open doors full of light, a team name over each.
    bool box_ = Pit > .02 && tw > 0 && d.z < 0 && hit.y > 0 && hit.y < 3.6 && t > 91 && t < 109.5;
    if (box_) {
        float x = hit.x + Dist, n = floor(x / 5.2), fx = (frac(x / 5.2) - .5) * 5.2;
        float door = step(abs(fx), 2.05) * step(hit.y, 2.45);
        // A clean workshop: tubes of light, screens, a red tool chest, tyres in stacks, somebody with a headset.
        float3 in2 = lerp(float3(.150, .160, .190), float3(.060, .066, .085), ss(.9, 2.4, hit.y)) * (.86 + .14 * step(.06, frac(fx * 1.25)));
        in2 += float3(.42, .45, .52) * exp(-abs(2.24 - hit.y) * 1.7) + float3(2.6, 2.7, 3.0) * ss(.045, .020, abs(hit.y - 2.24)) * step(abs(fx), 1.75) * step(.04, abs(frac(fx * .57) - .5));
        in2 *= lerp(.55, 1, ss(.0, .25, hit.y));
        float2 b1 = float2(fx - .92, hit.y - .50);
        if (max(abs(b1.x) - .66, abs(b1.y) - .50) < 0) { in2 = float3(.62, .040, .022) * (.55 + .50 * ss(.06, .16, frac(b1.y * 5))) * (1 + .5 * ss(-.1, .5, b1.y)); in2 = lerp(in2, .55, step(abs(frac(b1.y * 5) - .62), .09) * step(abs(abs(b1.x) - .33), .14)); }
        [loop] for (int y3 = 0; y3 < 6; y3++) { float2 g = float2(fx + 1.58 - .62 * (y3 % 2u), hit.y - .31 - .58 * (y3 / 2u)); float r3 = length(g); if (r3 < .31) { in2 = float3(.020, .020, .023) * (1 + 1.4 * ss(.20, .31, r3)); in2 = lerp(in2, (y3 % 3u == 0 ? float3(.95, .07, .04) : y3 % 3u == 1 ? float3(.95, .70, .06) : float3(.75, .78, .82)), ss(.022, .010, abs(r3 - .245)) * .9); in2 = lerp(in2, float3(.22, .23, .26) * (.6 + .6 * step(.5, frac(atan2(g.y, g.x) * 1.6))), step(r3, .185)); in2 = lerp(in2, .02, step(r3, .05)); } }
        [loop] for (int m3 = 0; m3 < 3; m3++) { float2 g = float2(fx - .42 - .52 * m3, hit.y - 1.56); if (max(abs(g.x) - .225, abs(g.y) - .165) < 0) { in2 = .012; if (max(abs(g.x) - .195, abs(g.y) - .135) < 0) { float w3 = g.y - .07 * sin(g.x * (19 + 9 * m3) + t * 3 + m3) * (.5 + .5 * n1(g.x * 21 + t * 2)); in2 = float3(.02, .10, .17) + (m3 == 1 ? float3(1.5, .55, .10) : float3(.15, 1.1, 1.4)) * ss(.030, .008, abs(w3)) + .10 * step(.86, frac(g.y * 15)); } } }
        { float2 g = float2(fx + .12, hit.y); float d3 = min(seg(g, float2(0, .95), float2(0, 1.34)).x - .17, length(g - float2(.02, 1.62)) - .125); d3 = min(d3, max(abs(g.x) - .15, max(-g.y, g.y - .95))); if (d3 < 0) { in2 = g.y > 1.52 ? float3(.34, .20, .13) : g.y > .9 ? float3(.58, .58, .62) : float3(.045, .048, .065); if (g.y > 1.66) in2 = .02; if (length(g - float2(-.06, 1.62)) < .055) in2 = float3(.9, .1, .05); } }
        c = lerp(float3(.050, .052, .062) + .05 * step(2.45, hit.y), in2, door);
        float3 hue = fmod(abs(n), 3) < 1 ? float3(1.5, .16, .05) : fmod(abs(n), 3) < 2 ? float3(.10, .55, 1.5) : float3(1.2, .9, .2);
        c += hue * step(abs(hit.y - 2.95), .22) * step(abs(fx), 1.5) * (.35 + .65 * step(.35, frac(fx * 2.2))) * .9;
    } else c = board ? wall(hit) : tg < 400 && (tg < tw || tw < 0) ? road(o, d, tg, wet) : backdrop(o, d);
    if (!box_ && tw > 0 && tw < 90 && hit.y > 1.02 && hit.y < 2.3) {
        // Posts and wire, no more than a shimmer at this speed.
        float x = hit.x + Dist;
        c = lerp(c, Low * .3 + Night * .02, .25 * ss(.44, .5, abs(frac(x / 3.75) - .5)) + .08);
    }
    // The lamps stand over it.
    if (!box_ && tw > 0 && tw < 90) {
        float x = (frac((hit.x + Dist) / 15) - .5) * 15;
        float2 g = float2(x, hit.y - 4.3);
        c += Night * float3(1.5, 1.3, 1.0) * (exp(-dot(g * float2(.6, 1.2), g * float2(.6, 1.2))) * 1.5 + .28 * exp(-length(g) * .55));
        c = lerp(c, Low * .2 + .01, .7 * ss(.16, .06, abs(x)) * step(1.02, hit.y) * step(hit.y, 4.2));
    }
    }
    [branch] if (tr2 > 0 && tr2 < tg && !(th > 0 && th < tr2)) {
        Paint = float3(.030, .22, .72);
        float3 q = o + d * tr2 - off;
        c = skin(q, d);
    } else if (th > 0 && th < tg) {
        c = skin(o + d * th, d);
    } else if (wet > .02 && tg < 60) {
        // A wet road holds everything upside down.
        float3 g = o + d * tg, m = d;
        m.y = -m.y;
        m = normalize(m + float3(0, 0, .0) + (n2(float2((g.x + Dist) * 3, g.z * 9)) - .5) * float3(.05, .11, .05));
        float tr = march(g + m * .02, m, 26);
        float3 mir;
        [branch] if (tr > 0) mir = skin(g + m * (tr + .02), m);
        else mir = around(g, m) + backdrop(g, m) * .5;
        c = lerp(c, mir, wet * (.34 + .5 * pow(1 + d.y, 4)));
    }
    c += Glare;
    [branch] if (Rain > 0) {
        c = lerp(c, Spray.rgb, Spray.a);
        // Drops, slanting.
        float2 r = turn(p, .30);
        float2 g = float2(r.x * 26, r.y * 3.2 + Now * 7 + h11(floor(r.x * 26)) * 9);
        c += Rain * step(.72, h21(floor(g))) * ss(.16, .0, abs(frac(g.x) - .5)) * ss(.5, .1, abs(frac(g.y) - .5)) * (Low * 1.6 + .055);
    }
    // Sparks when the floor touches down.
    float down = frac(t / 5.3);
    [branch] if (down < .22 && Rain < .5) {
        [loop] for (int n = 0; n < 12; n++) {
            float life = Glow(n); if (life <= 0) continue;
            float2 e = seg((p + float2(0, .015)) * Wide * .5, Spark(n).xy, Spark(n).zw);
            c += exp(-e.x * e.x * 900) * life * float3(4.5, 1.9, .45) * e.y;
        }
    }
    // The stop: two guns, two who change the wheels, and the light that lets it go again.
    [branch] if (t > 94 && t < 107.5) {
        float there = ss(94.6, 95.5, t) * (1 - ss(104.6, 105.6, t)), px = Wide * .5 * W * 1.2;
        float away = ss(96.8, 98.1, t) * (1 - ss(98.2, 99.4, t)), held = ss(96.8, 97.1, t) * (1 - ss(99.2, 99.5, t)), fresh = step(98.15, t), gun = during(t, 95.5, 96.8, .1) + during(t, 99.5, 101.7, .1), done = ss(101.9, 102.3, t);
        [loop] for (int n = 0; n < 2; n++) {
            float s = n ? -1 : 1, wx = n ? -1.42 : 1.47;
            float3 q3 = float3(wx, 0, 1.18) - o; float sc = 15 / dot(q3, -dir);
            float2 e = ((p + float2(0, .015)) * Wide * .5 - float2(dot(q3, rx), dot(q3, ry)) * sc) / sc;
            if (abs(e.x) > 3.6 || e.y > 2.3) continue;
            // The bare hub, its disc still glowing.
            float2 h = e - float2(0, .345); float hr = length(h);
            if (held > 0) { c = lerp(c, .006, cut(hr - .335, px)); c = lerp(c, float3(2.0, .55, .08) * (.55 + .45 * sin(atan2(h.y, h.x) * 9)), cut(abs(hr - .16) - .055, px)); c = lerp(c, .16, cut(hr - .06, px)); }
            float2 hold = float2(-s * (.66 + 2.3 * away + 2.6 * (1 - there)) + s * .50, .62 + .02 * sin(t * 11) * step(.02, away)), ct = lerp(float2(0, .345), hold, held);
            [loop] for (int who = 0; who < 2; who++) {
                // Each in a frame of his own, looking toward the wheel.
                float X = who ? -s * (.66 + 2.3 * away + .55 * ss(99.5, 100.3, t) + 2.6 * (1 - there)) : s * (.84 + .35 * done + 2.6 * (1 - there));
                float2 q = float2((e.x - X) * (who ? s : -s), e.y); if (abs(q.x) > 1.0 || q.y > 2.0) continue;
                float walk = who ? sin(X * 4.4) * step(.02, away + (1 - there)) : sin(t * 15) * step(.02, 1 - there) * step(there, .98), buzz = .012 * sin(t * 61) * gun;
                float2 hip, neck, k0, f0, k1, f1, h0, h1;
                if (who == 0) { float st = done; hip = lerp(float2(-.05, .44), float2(0, .88), st); neck = lerp(float2(.20, .88), float2(.05, 1.40), st); k0 = lerp(float2(.32, .47), float2(.10, .46), st); f0 = float2(.28, .06); k1 = lerp(float2(-.06, .09), float2(-.06, .46), st); f1 = lerp(float2(-.46, .08), float2(-.12, .06), st); h0 = lerp(float2(.60 + buzz, .40), float2(.16, 2.0), st); h1 = lerp(float2(.52 + buzz, .47), float2(.30, 1.02), st); }
                else { float be = held; hip = float2(-.06, .80); neck = float2(.14, 1.27 - .05 * be); k0 = float2(.14 + .16 * walk, .45); f0 = float2(.06 + .30 * walk, .06); k1 = float2(.06 - .16 * walk, .45); f1 = float2(-.10 - .30 * walk, .06); float up = done * step(99, t); h0 = lerp(lerp(float2(.36, .92), float2(.42, .84), be), float2(.20, 1.92), up); h1 = lerp(float2(.30, .86), float2(.36, .48), be); }
                float2 head = neck + float2(.085, .205); float a = 1;
                float lg = min(min(seg(q, hip, k0).x - .100, seg(q, k0, f0).x - .078), min(seg(q, hip, k1).x - .100, seg(q, k1, f1).x - .078)), sh = min(length((q - f0 - float2(.05, -.015)) * float2(.62, 1)) - .070, length((q - f1 - float2(.05, -.015)) * float2(.62, 1)) - .070);
                float2 tr = seg(q, hip, neck); float bd = tr.x - lerp(.155, .185, tr.y), a0 = min(seg(q, neck - float2(.02, .06), lerp(neck, h0, .5) - float2(-.02, .10 * (1 - done))).x, seg(q, lerp(neck, h0, .5) - float2(-.02, .10 * (1 - done)), h0).x) - .066, a1 = min(seg(q, neck - float2(.02, .06), lerp(neck, h1, .5) - float2(-.02, .08)).x, seg(q, lerp(neck, h1, .5) - float2(-.02, .08), h1).x) - .062;
                float li = .40 + .75 * saturate(.35 + (q.y - .6) * .55 - q.x * .5); float3 suit = float3(.74, .050, .030) * li, dark = float3(.055, .060, .085) * li * 1.6;
                c = lerp(c, suit * .45, cut(a1, px)); c = lerp(c, dark, cut(lg, px)); c = lerp(c, .012, cut(sh, px)); c = lerp(c, suit, cut(bd, px));
                c = lerp(c, .80 * li, cut(max(abs(dot(q - hip, normalize(float2(-(neck - hip).y, (neck - hip).x))) - .085) - .024, bd + .012), px)); c = lerp(c, .02, cut(max(abs(tr.y - .10) - .05, bd), px));
                c = lerp(c, suit * 1.12, cut(a0, px)); c = lerp(c, .80 * li, cut(max(a0, abs(length(q - h0) - .20) - .028), px)); c = lerp(c, .018, cut(min(length(q - h0), length(q - h1)) - .076, px));
                float2 hm = (q - head) / float2(1.08, 1); float hd = length(hm) - .158; c = lerp(c, float3(.86, .87, .90) * (.35 + .8 * saturate(.6 + hm.y * 3)), cut(hd, px)); c = lerp(c, float3(.80, .05, .03) * li, cut(max(abs(hm.x + .035) - .026, max(hd + .004, -hm.y)), px)); c = lerp(c, .012 + float3(.35, .22, .10) * ss(.05, .0, length(hm - float2(.085, .035))), cut(max(length((hm - float2(.075, .005)) * float2(1, 1.5)) - .088, hd + .004), px));
                if (who == 0) {
                    // The gun, its hose, and sparks off the nut.
                    c = lerp(c, float3(.95, .62, .06) * li, cut(min(box(turn(q - h0 - float2(.06, -.01), .10), float2(.120, .046)), seg(q, h0, h0 + float2(-.02, -.12)).x - .035), px) * (1 - done)); c = lerp(c, .03, cut(min(seg(q, h0 + float2(-.06, .02), float2(.36, .98)).x, seg(q, float2(.36, .98), float2(.02, 2.3)).x) - .018, px) * (1 - done));
                    [loop] for (int m = 0; m < 7; m++) { float lf = frac(t * 3.1 + m / 7.), id = floor(t * 3.1 + m / 7.), an = h11(m + id * 7) * 4.2 - .6; float2 sp = float2(.80, .36) + float2(-cos(an), sin(an)) * lf * (.5 + .7 * h11(m + id * 3)) - float2(0, .9 * lf * lf), e5 = q - sp; c += saturate(gun) * (exp(-dot(e5, e5) * 900) * 2.2 + exp(-dot(e5, e5) * 90) * .25) * (1 - lf) * float3(3.0, 1.5, .42); }
                }
            }
            // The wheel that goes, the wheel that comes.
            if (held > 0) { float2 g = turn(e - ct, -ct.x * 2.0); float r = length(g); c = lerp(c, float3(.020, .020, .024) * (1 + 1.2 * ss(.22, .345, r)), cut(r - .345, px)); c = lerp(c, fresh > .5 ? float3(1.0, .07, .04) : float3(.32, .32, .34), cut(abs(r - .275) - .018, px)); float sp = abs(frac(atan2(g.y, g.x) / TAU * 10) - .5) * r; c = lerp(c, float3(.30, .31, .34) * (.5 + .9 * ss(.02, .05, sp)), cut(r - .215, px)); c = lerp(c, .02, cut(r - .055, px)); }
        }
        // Red, until the last hand is up.
        float3 q4 = float3(2.75, 1.86, .9) - o; float s4 = 15 / dot(q4, -dir); float2 g4 = ((p + float2(0, .015)) * Wide * .5 - float2(dot(q4, rx), dot(q4, ry)) * s4) / s4; bool go = t > 104.0; float vis = ss(94, 95, t) * (1 - ss(106.5, 107.4, t)); g4.y -= (1 - vis) * 1.2;
        c = lerp(c, .030, cut(min(box(g4, float2(.15, .30)) - .03, abs(g4.x) - .028 + step(g4.y, 0) * 9), px)); c = lerp(c, go ? .05 : float3(2.2, .07, .04), cut(length(g4 - float2(0, .145)) - .105, px)); c = lerp(c, go ? float3(.06, 1.9, .35) : .05, cut(length(g4 + float2(0, .145)) - .105, px)); c += vis * (go ? float3(.05, .9, .2) : float3(1.0, .05, .03)) * .30 * exp(-length(g4 - float2(0, go ? -.145 : .145)) * 4);
    }
    // The flag, and paper in the air.
    [branch] if (t > 134 && t < 149.5) {
        float in2 = ss(135, 136.4, t) * (1 - ss(143.5, 145, t));
        float2 e = p - float2(-.62, lerp(-1.1, -.10, in2));
        e = turn(e, -.22 + .16 * sin(t * 3.1));
        float pole = cut(max(abs(e.x) - .0095, abs(e.y - .10) - .34), W);
        float2 g = e - float2(.0, .42);
        float w = .030 * sin(g.x * 13 - t * 9) * saturate(g.x * 5);
        g.y -= w;
        float on = step(0, g.x) * step(g.x, .50) * step(-.32, g.y) * step(g.y, 0);
        float chk = fmod(floor(g.x / .0833) + floor(-g.y / .080), 2);
        float sh = .72 + .42 * cos(g.x * 13 - t * 9) * saturate(g.x * 5);
        c = lerp(c, .42, pole * in2);
        c = lerp(c, (chk < .5 ? float3(.86, .86, .84) : float3(.014, .014, .018)) * sh, on * in2);
        int2 w_ = those(PAPERS, p.x);
        [loop] for (int i = w_.x; i < w_.y; i++) {
            float4 S = K[i]; float2 q = p - S.xy;
            [branch] if (dot(q, q) > .0005) continue;
            q = turn(q, S.z) / float2(.014, .010 * (.25 + .75 * abs(cos(S.z * 1.3)))); uint m = (uint)S.w;
            float3 hue = m == 0 ? float3(.95, .12, .06) : m == 1 ? float3(.95, .75, .12) : m == 2 ? float3(.10, .45, .95) : .9;
            c = lerp(c, hue * .9, ss(1.3, .8, max(abs(q.x), abs(q.y))));
        }
    }
    return float4(c, 1);
}
#include "frame.hlsli"
