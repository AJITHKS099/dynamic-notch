// A flight past everything that circles the Sun, and the Sun itself: Mercury, Venus, Earth, Mars, a comet among the rocks,
// Jupiter, Saturn, Uranus, Neptune, Pluto with its heart. Eleven stops, two and three quarter minutes.
#define SPP 3
#define SOFT float2(.22, .09)
#include "common.hlsli"

// On a wide picture one comes while the other goes: what lies right of `Border` belongs to the second of two sets.
static int Set;
#define Border K[6].x
#define Shift K[6].y       // how far the stars have passed
#define Haze K[6].z
#define Kind ((int)K[Set].x)  // which one it is, how far along its time, how large
#define Along K[Set].y
#define Size0 K[Set].z
#define Here K[Set + 1].xy
#define Moons K[Set + 1].w
#define Tilt K[Set + 2].xy    // how its axis stands; how far Saturn's rings lean toward us
#define Lean K[Set + 2].zw
#define Spin K[Set + 3].xy
#define Body(m) K[Set + 20 + (m) * 2]  // moons: where, how large, whether behind
#define Tint(m) K[Set + 21 + (m) * 2]
#define Comet K[7].xy
#define Rocks K[7].z
#define Rock(n) K[80 + (n) * 2]
#define Tumble(n) K[81 + (n) * 2]
static const float3 L0 = float3(-.62, .34, .71);

float bumps(float3 n, float f, int o) { return fbm3(n * f + 7, o); }

// What a planet looks like at a point of its surface: `n` its own, turned direction, `v` toward us, `l` how the sun stands.
float3 ground(int k, float3 n, float3 v, float l, inout float3 air) {
    float day = ss(-.10, .22, l), lit = saturate(l);
    float lat = asin(clamp(n.y, -1, 1));
    [branch] if (k == 0) {
        float h = bumps(n, 1.7, 5), land = ss(.505, .530, h), ice = ss(1.12, 1.22, abs(lat) + .22 * (h - .5));
        float3 sea = lerp(float3(.004, .030, .125), float3(.010, .105, .22), ss(.43, .505, h));
        float3 soil = lerp(float3(.030, .115, .026), float3(.34, .245, .10), ss(.56, .64, bumps(n + 5, 2.6, 3)) * ss(1.0, .4, abs(lat)));
        float3 c = lerp(lerp(sea, soil, land), .85, ice);
        float3 w = n * float3(2.3, 4.2, 2.3) + float3(T * .012, 0, 0);
        float cloud = ss(.44, .68, fbm3(w + .9 * n3(w * .9 + 3), 4));
        float glint = pow(saturate(dot(reflect(-normalize(L0), v), float3(0, 0, 1))), 26) * (1 - land) * (1 - cloud);
        c = lerp(c, .92, cloud * .88) * (lit * 1.35 + .004) + glint * float3(1.0, .85, .6) * .8 * day;
        // Cities on the night side.
        float city = ss(.60, .78, n3(n * 24)) * ss(.5, .66, n3(n * 7 + 4)) * land * (1 - ice);
        c += (1 - day) * city * (1 - cloud * .7) * float3(1.3, .72, .22);
        air = float3(.16, .46, 1.15) * (.10 + day);
        return c;
    }
    [branch] if (k == 1) {
        float h = bumps(n, 2.1, 5), d = bumps(n + 3, 4.6, 4);
        float3 c = lerp(float3(.20, .050, .018), float3(.62, .25, .090), ss(.34, .62, h + .25 * (d - .5)));
        c = lerp(c, float3(.085, .035, .024), ss(.56, .68, d) * .75);
        // A long canyon, old craters, white poles.
        float can = exp(-sq((n.y + .12 + .05 * sin(atan2(n.x, n.z) * 5) + .07 * (d - .5)) / .026)) * ss(.9, .5, abs(atan2(n.x, n.z) - .2));
        c *= 1 - .65 * can;
        c = lerp(c, float3(.88, .84, .80), ss(1.20, 1.30, abs(lat) + .25 * (h - .5)));
        air = float3(.85, .42, .22) * .32 * day;
        return c * (lit * 1.35 + .005);
    }
    [branch] if (k == 2) {
        float u = atan2(n.x, n.z), wav = .050 * (fbm(float2(u * 3.2 + T * .05 * sign(sin(lat * 21)), lat * 9), 4) - .5);
        float y = lat + wav;
        float band = .5 + .5 * sin(y * 19 + 1.3 * sin(y * 7));
        float3 c = lerp(float3(.50, .245, .120), float3(.88, .77, .60), ss(.25, .72, band));
        c = lerp(c, float3(.66, .40, .22), .45 * ss(.55, .9, .5 + .5 * sin(y * 43 + 2)));
        c = lerp(c, float3(.42, .33, .30), ss(.80, 1.30, abs(lat)) * .75);
        // The great red spot, turning in itself.
        float2 s = float2(u - .25, (lat + .36) * 1.75);
        float r = length(s), sw = atan2(s.y, s.x) + r * 16 - T * .6;
        c = lerp(c, lerp(float3(.78, .20, .085), float3(.92, .46, .25), .5 + .5 * sin(sw * 2)), ss(.235, .17, r));
        c = lerp(c, float3(.95, .86, .74), ss(.05, .0, abs(r - .25)) * .55);
        air = float3(.75, .55, .36) * .18 * day;
        return c * (lit * .98 + .004);
    }
    [branch] if (k == 3) {
        float y = lat + .012 * (n2(float2(atan2(n.x, n.z) * 4 + T * .04, lat * 16)) - .5);
        float band = .5 + .5 * sin(y * 24 + 1.1 * sin(y * 9));
        float3 c = lerp(float3(.62, .44, .22), float3(.92, .79, .52), band);
        c = lerp(c, float3(.50, .44, .34), ss(.9, 1.35, abs(lat)) * .8);
        air = float3(.85, .66, .36) * .16 * day;
        return c * (lit * 1.25 + .004);
    }
    float y2 = lat + .03 * (n2(float2(atan2(n.x, n.z) * 2 + T * .05, lat * 7)) - .5);
    [branch] if (k == 6) {
        // Mercury: grey, pocked all over.
        float h = bumps(n, 3.1, 4), cr = 0;
        [loop] for (int i = 0; i < 3; i++) { float3 g = n * (3.2 + 2.9 * i) + i * 5, c0 = floor(g), e = g - c0 - .5 - .5 * (float3(h31(c0), h31(c0 + 7), h31(c0 + 3)) - .5); float r = length(e); cr += (ss(.42, .34, r) - 1.5 * ss(.34, .10, r)) * step(.35, h31(c0 + 1)) * dot(normalize(e), normalize(float3(-.6, .4, 0))) ; }
        float3 c = lerp(float3(.15, .135, .125), float3(.40, .365, .33), h) * (1 + cr * .55);
        air = 0;
        return c * (lit * 1.5 + .003);
    }
    [branch] if (k == 7) {
        // Venus: a thick yellow veil, streaming.
        float u = atan2(n.x, n.z) + .5 * abs(lat), f = fbm(float2(u * 2.2 + T * .09 + .9 * n2(float2(u * 2, lat * 3)), lat * 5.5 + .5 * sin(u * 2)), 4);
        air = float3(1.0, .80, .42) * .55 * day;
        return lerp(float3(.62, .36, .12), float3(1.0, .86, .58), ss(.28, .70, f)) * (lit * 1.05 + .010);
    }
    [branch] if (k == 8) {
        // Uranus: pale, almost without a mark.
        float y = lat + .02 * n2(float2(atan2(n.x, n.z) * 3, lat * 9));
        air = float3(.35, .85, .95) * .45 * day;
        return lerp(float3(.30, .66, .72), float3(.56, .88, .90), .5 + .5 * sin(y * 7 + 1)) * (lit * 1.0 + .006) + .25 * ss(.96, .99, n3(n * 5 + T * .05)) * day;
    }
    [branch] if (k == 9) {
        // Pluto and its pale heart.
        float h = bumps(n, 2.3, 5); float2 q = float2(atan2(n.x, n.z) + .15, lat + .22) * 1.25; q.x = abs(q.x); q.y -= .55 * sqrt(q.x + .001) - .12;
        float3 c = lerp(float3(.26, .135, .080), float3(.64, .47, .34), ss(.35, .65, h));
        c = lerp(c, float3(.20, .075, .045), ss(.5, .62, n3(n * 2.1 + 8)) * ss(.0, -.4, lat - .1) * .8);
        c = lerp(c, float3(.92, .84, .74), ss(.50, .44, length(q) + .05 * (h - .5)));
        air = float3(.35, .5, .9) * .35 * day;
        return c * (lit * 1.25 + .004);
    }
    float3 c2 = lerp(float3(.020, .105, .46), float3(.060, .30, .78), .5 + .5 * sin(y2 * 9 + 2));
    float2 sp = float2(atan2(n.x, n.z) + .2, (lat + .30) * 2);
    c2 = lerp(c2, float3(.008, .030, .20), ss(.24, .12, length(sp)));
    float wisp = .6 * ss(.66, .86, fbm(float2(atan2(n.x, n.z) * 2.6 + T * .06, lat * 22), 3));
    c2 = lerp(c2, .9, wisp * .75);
    air = float3(.16, .46, 1.1) * .50 * day;
    return c2 * (lit * 1.3 + .005);
}

// The disk of Saturn's rings: how dense at distance r from its middle.
float ringed(float r) {
    float d = ss(1.24, 1.30, r) * ss(2.30, 2.26, r);
    return d * (.35 + .65 * n1(r * 31)) * (1 - .93 * ss(.045, .02, abs(r - 1.96))) * lerp(.35, 1, ss(1.44, 1.56, r)) * (1 - .8 * ss(.018, .006, abs(r - 2.17)));
}

float3 sun(float2 q, inout float4 o) {
    float r = length(q), a = atan2(q.y, q.x);
    float3 c = 0;
    // A corona in rays, and arcs of fire along its edge.
    float2 e0 = q / max(r, .01);
    float ray = n3(float3(e0 * 2.1, T * .10)) * n3(float3(e0 * 6.3 + 4, T * .16));
    c += float3(1.4, .42, .07) * (.50 * exp(-max(r - 1, 0) * 4.2) + .9 * ray * exp(-max(r - 1, 0) * 2.3)) * ss(.97, 1.03, r);
    [loop] for (int i = 0; i < 4; i++) {
        float b = i * 1.7 + .6 + .1 * sin(T * .1 + i), h = .16 + .12 * sin(T * .23 + i * 2);
        float2 e = q - float2(cos(b), sin(b)) * .98;
        float g = abs(length(e) - h) - .018 * (1 + n2(e0 * 9 + T * .8));
        c += float3(1.9, .50, .08) * ss(.05, -.01, g) * ss(.97, 1.01, r) * 1.1;
    }
    [branch] if (r < 1) {
        float3 n = float3(q, sqrt(1 - r * r));
        float3 m = n; m.xz = turn(m.xz, T * .05);
        float cell = fbm3(m * 5.5 + float3(0, T * .06, T * .05), 4), fine = n3(m * 17 + T * .2);
        float heat = .42 + .95 * cell + .25 * (fine - .5) - .30 * ss(.52, .68, fbm3(m * 2.2 + 9, 3));
        float limb = .45 + .55 * n.z;
        o = float4(float3(2.3, .80, .12) * heat * heat * limb * 1.35 + float3(1.5, .9, .35) * ss(.85, 1.2, heat), cut((r - 1) * .38, W));
    }
    return c;
}

float4 paint(float2 p, float k) {
    Set = p.x > Border ? 40 : 0;
    float f = Along; int kind = Kind;
    float2 star = float2(p.x + Shift, p.y);
    float3 c = stars(star * 12, .22, .070) * float3(.9, .95, 1.1) * 1.1 + stars(star * 19 + 7, .24, .09) * float3(1, .88, .75) * .34;
    float neb = fbm(star * float2(.9, 1.7) + 3, 4);
    c += neb * neb * lerp(float3(.018, .020, .055), float3(.045, .012, .040), n1(star.x * .6)) * Haze;

    float size = Size0;
    float2 q = (p - Here) / size;
    float3 L = normalize(L0), air = 0;
    [branch] if (kind == 5) {
        float4 o = 0;
        c += sun(q, o);
        c = lerp(c, o.rgb, o.a);
    } else if (kind != 10) {
    // Saturn's rings are a flat disk, leaning toward us.
    float2 g = float2(Tilt.x * q.x + Tilt.y * q.y, Tilt.x * q.y - Tilt.y * q.x);
    float rr = length(float2(g.x, g.y / Lean.y));
    float ring = kind == 3 && rr > 1.2 && rr < 2.35 ? ringed(rr) : kind == 8 ? .45 * (ss(.020, .006, abs(rr - 1.62)) + .6 * ss(.014, .004, abs(rr - 1.46))) : 0;
    float3 rc = lerp(float3(.62, .50, .36), float3(.95, .84, .66), n1(rr * 17 + 3)) * 1.05;
    // The planet's shadow falls across them.
    float2 rp = float2(g.x, g.y / Lean.y);
    float sh = ss(.94, 1.06, length(rp - float2(dot(rp, normalize(float2(.75, -.60))) * .75, dot(rp, normalize(float2(.75, -.60))) * -.60))) ;
    float behind = dot(rp, float2(.75, -.60)) > 0 ? sh : 1;
    rc *= .05 + .95 * behind;
    if (g.y > 0) c = lerp(c, rc, ring * .92);

    float r = length(q);
    // Its other moons, far out on both sides.
    [loop] for (int m0 = 0; m0 < (int)Moons; m0++) {
        float2 e = (p - Body(m0).xy) / Body(m0).z; float er = dot(e, e); [branch] if (er > 1.4 || (Body(m0).w > 0 && r < 1)) continue;
        float3 n = float3(e, sqrt(saturate(1 - er)));
        float3 mc = Tint(m0).xyz * (.45 + .95 * fbm3(n * 2.6 + Tint(m0).w, 4)) * (.008 + 1.5 * saturate(dot(n, L)));
        c = lerp(c, mc, cut((sqrt(er) - 1) * Body(m0).z, W));
    }
    [branch] if (r < 1.02) {
        float3 n = float3(q, sqrt(saturate(1 - r * r)));
        float l = dot(n, L);
        float3 m = n;
        m.xy = float2(Tilt.x * m.x + Tilt.y * m.y, Tilt.x * m.y - Tilt.y * m.x);
        if (kind == 3) m.yz = float2(Lean.x * m.y + Lean.y * m.z, Lean.x * m.z - Lean.y * m.y);
        m.xz = float2(Spin.x * m.x - Spin.y * m.z, Spin.y * m.x + Spin.x * m.z);
        float3 s3 = ground(kind, m, n, l, air);
        // Rings throw thin shadows on it; a moon's shadow crosses Jupiter.
        if (kind == 3) { float w = (n.y * Tilt.x - n.x * Tilt.y) ; s3 *= 1 - .55 * ss(.05, .02, abs(w - .16 + .05 * n.z)) ; }
        float2 io = float2(1.5 - f * 3.0, -.16);
        if (kind == 2) s3 *= 1 - .93 * ss(.075, .050, length(q - io - float2(.16, -.05)));
        float rim = pow(1 - n.z, 2.6);
        s3 += air * rim;
        c = lerp(c, s3, cut((r - 1) * size, W * 1.3));
        if (kind == 2) { float2 e = (q - io) / .060; float er = length(e); if (er < 1.2) c = lerp(c, float3(.88, .74, .36) * (.06 + 1.2 * saturate(dot(float3(e, sqrt(saturate(1 - er * er))), L))), cut((er - 1) * .060 * size, W)); }
    }
    // The air round it, glowing toward the sun.
    float glow = exp(-max(r - 1, 0) * (kind == 0 ? 17 : 24)) * ss(.985, 1.01, r) * saturate(.35 + .9 * dot(normalize(q), normalize(L.xy)));
    c += (kind == 0 ? float3(.14, .44, 1.15) : kind == 4 ? float3(.10, .34, .9) * .6 : kind == 1 ? float3(.6, .26, .12) * .5 : kind == 6 ? 0 : kind == 8 ? float3(.25, .7, .8) * .5 : float3(.6, .46, .28) * .35) * glow * .9;
    if (g.y <= 0) c = lerp(c, rc, ring * .92);
    // The Moon goes round the Earth.
    [branch] if (kind == 0) {
        float a = f * 5.2 + .6; float2 e = (q - float2(cos(a) * 1.72, sin(a) * .34 + .10)) / .155;
        float er = length(e);
        [branch] if (er < 1.3 && !(sin(a) > 0 && r < 1)) {
            float3 n = float3(e, sqrt(saturate(1 - er * er)));
            float3 mc = (.34 - .17 * ss(.45, .62, fbm3(n * 2.3 + 2, 3)) + .12 * n3(n * 9)) * (.008 + 1.5 * saturate(dot(n, L)));
            c = lerp(c, mc, cut((er - 1) * .155 * size, W));
        }
    }
    }
    // Between Mars and Jupiter: rocks great and small, and a comet that comes close.
    [branch] if (Rocks > 0) {
        float2 h = Comet, ax = float2(.94677, .32190);
        float2 e = p - h; float l = dot(e, ax), s2 = dot(e, float2(-ax.y, ax.x));
        float tail = step(0, l) * exp(-sq(s2 / (.014 + .16 * l))) * exp(-l * 1.5), dust = step(0, l) * exp(-sq((s2 - .22 * l * l) / (.012 + .12 * l))) * exp(-l * 1.9);
        c += float3(.35, .70, 1.25) * tail * (.55 + .7 * n2(float2(l * 9 - T * 3, s2 * 60))) + float3(1.1, .80, .45) * dust * .50;
        c += float3(.7, 1.0, 1.15) * (.55 * exp(-length(e) * 13) + 1.6 * exp(-dot(e, e) * 2600));
        [loop] for (int n = 0; n < (int)Rocks; n++) {
            float z = Rock(n).z; e = (p - Rock(n).xy) / z; float r = dot(e, e); [branch] if (r > 1.8225) continue; r = sqrt(r);
            float2 tx = float2(Tumble(n).x * e.x - Tumble(n).y * e.y, Tumble(n).y * e.x + Tumble(n).x * e.y); float rad = .74 + .36 * n2(tx * 1.5 / max(r, .3) + n * 7);
            float3 nn = normalize(float3(e, sqrt(saturate(rad * rad - r * r)) + .04)); float b = n2(tx * 3 + n * 3) - n2(tx * 3 + n * 3 + float2(.22, -.22));
            c = lerp(c, lerp(float3(.20, .165, .14), float3(.33, .26, .20), h11(n + 2)) * (.02 + 1.8 * saturate(dot(nn, L) + b)) * (.7 + .5 * n2(tx * 8)), cut((r - rad) * z, W * 1.2));
        }
    }
    return float4(c, 1);
}
#include "frame.hlsli"
