// A rocket: from its pad at dusk to a space station, through asteroids to the Moon, and back home past the lights of
// the night. Two and a half minutes, without a cut.
#define SPP 3
#define SOFT float2(.38, .13)
#include "common.hlsli"
#include "visitors.hlsli"

static float t;
// How far along the way: 0 on the pad, 44 on the Moon. `Home` while it flies back, `Stay` the seconds on the Moon.
#define S K[0].y
#define Home K[0].z
#define Thrust K[0].w
#define Tilt K[1].x
#define Stay K[1].y
#define CamNow K[2]
#define Air K[2].w
#define Ship K[3]         // where the rocket is, how large, and where its feet are
#define Glow K[4].x       // the light of its fire; the floodlights; how round the Moon's ground is
#define Flood K[4].y
#define Round K[4].z
#define Earth K[5]        // where, how large, and how far it has turned to its night side
#define EarthSun K[6].xyz
#define Moon K[7]         // where, how large, how near
#define Lamp K[8].xyz     // the light on the rocket: from where, its colour, and what comes from all sides
#define LampSun K[9].xyz
#define LampAll K[10].xyz
#define Heat K[10].w
#define Lean K[11].xy
#define Port K[11].zw     // how far the station is from its nose
#define Since K[12].x     // seconds of fire on the pad, how much smoke there is, and vapour
#define Fumes K[12].y
#define Calm K[12].z
#define Rocks K[12].w
#define Comet K[13]
#define Burst(n) K[14 + (n)]
#define Bursts K[6].w
#define Puff(i) K[32 + (i)]
#define Rock(n) K[52 + (n) * 2]
#define Spin(n) K[53 + (n) * 2]
static const float DUR = 150, BACK = 134, LIFT = 99;

float hump_(float x) { return 4 * saturate(x) * (1 - saturate(x)); }
// The ball of a world: cover, and its normal.
float ball(float2 p, float2 c, float r, out float3 n) {
    float2 d = (p - c) / r;
    float k = dot(d, d);
    n = float3(d, sqrt(saturate(1 - k)));
    return cut((sqrt(k) - 1) * r, W * 1.4);
}

// Its outline: radius at v, 0 at the tail and 1 at the tip.
float prof(float v) {
    float nose = pow(saturate(1 - pow(max(v - .40, 0) / .60, 2.1)), .78);
    return .142 * nose * (1 - .36 * sq(saturate((.40 - v) / .40)));
}

// The rocket itself in its own space, one length long. Returns colour and cover.
float4 hull(float2 q, float3 L, float3 sun, float3 amb, float px) {
    float4 o = 0;
    float u = abs(q.x), v = q.y;
    // The fins at both sides, feet at their ends.
    float fu = saturate((u - .09) / .185);
    float up = .36 - .375 * pow(fu, .72), lo = .05 - .125 * fu;
    float fin = cut(max(v - up, lo - v), px) * cut(u - .275, px) * step(.06, u);
    float face = saturate(.30 + .75 * (q.x > 0 ? L.x : -L.x) + .3 * L.z);
    float3 red = float3(.70, .035, .020);
    o = lay(o, red * (amb * .9 + sun * face * (.55 + .5 * fu)) + sun * .25 * exp(-sq((v - up) / .02)) * face, fin);
    // The engine's bell.
    float bell = cut(max(u - (.052 - .30 * (v + .01)), max(-v - .055, v - .03)), px);
    o = lay(o, float3(.10, .10, .115) * (amb + sun * (.4 + .5 * saturate(1 - sq(q.x / .05 - L.x)))) + Thrust * float3(1.6, .55, .12) * ss(.02, -.055, v), bell);
    // The body, round like a cigar.
    float r = prof(v);
    float body = cut(max(u - r, max(-v, v - 1)), px);
    if (body > 0) {
        float nx = clamp(q.x / max(r, .002), -1, 1);
        float3 n = float3(nx, 0, sqrt(1 - nx * nx));
        float3 base = float3(.60, .61, .65);
                base = lerp(base, red, max(ss(.765, .772, v), ss(.255, .262, v) * ss(.300, .293, v)));
        base = lerp(base, float3(.030, .034, .045), ss(.088, .080, v) + .8 * ss(.40, .405, v) * ss(.425, .42, v));
        base *= 1 - .22 * (exp(-sq((v - .42) / .006)) + exp(-sq((v - .70) / .006)));
        float lit = saturate(dot(n, L) * 1.02 + .02);
        float shine = pow(saturate(1 - abs(nx - L.x * .55)), 9);
        float rim = pow(saturate(abs(nx)), 7);
        float3 c = base * (amb * (.65 + .35 * n.z) + sun * lit) + sun * shine * .42 + amb * rim * .9;
        c += Thrust * float3(1, .36, .08) * .55 * exp(-v * 9) * (.5 + .5 * abs(nx));
        // Its window, with a light on.
        float2 w = float2(q.x, v - .575) / .050;
        float wr = length(w);
        c = lerp(c, float3(.40, .27, .10) * (amb + sun * saturate(.5 + .7 * dot(w / max(wr, .01), L.xy)) * 1.6), cut(wr - 1.35, px * 20));
        c = lerp(c, float3(1.0, .62, .22) * (.75 + .4 * w.y) + .7 * ss(.45, .1, length(w - float2(-.3, .35))), cut(wr - .92, px * 20));
        o = lay(o, c, body);
    }
    // The third fin, seen from its edge.
    float mid = cut(max(u - .0125 - .006 * saturate(.1 - v), max(v - .27, -.072 - v)), px);
    o = lay(o, red * (amb + sun * (.30 + .5 * L.z)) * 1.25, mid);
    return o;
}

// The fire under it. `air` is 1 near the ground, where it is long and dense, and 0 in space, where it spreads thin.
float3 plume(float2 q, float air, out float solid) {
    float w = -q.y - .045, n = n2(float2(q.x * 16, w * 7 + T * 13)), m = n2(float2(q.x * 34 + 5, w * 15 + T * 27));
    float len = lerp(.62, .80, air) * (.93 + .14 * n1(T * 19));
    float y = saturate(w / len);
    float wide = lerp(.050 + .34 * y, .047 + .060 * sin(y * 2.6), air) * (1 - .35 * air * y);
    float x = q.x + (n - .5) * .075 * y * air;
    float d = abs(x) / wide;
    float fall = pow(1 - y, lerp(2.4, 1.15, air)) * step(0, w) * Thrust;
    float core = exp(-d * d * lerp(5, 2.6, air)) * fall;
    core *= .72 + .55 * lerp(.5, n * .6 + m * .4, .8 * air);
    // Shock diamonds.
    float beads = exp(-sq(q.x / .026)) * pow(.5 + .5 * cos(w * 52), 5) * exp(-w * 6) * step(0, w) * Thrust;
    solid = saturate(core * 1.3) * air;
    float3 hot = float3(5.4 * core, 2.5 * core * core + .35 * core * air, .80 * core * core * core);
    float3 cold = float3(.55, .85, 1.9) * core * 1.1;
    return lerp(cold, hot, .25 + .75 * air) + beads * float3(2.2, 1.9, 1.7);
}

// The Moon's ground falls away to both sides.
float down(float x) { return Round - sqrt(Round * Round - x * x); }
float4 paint(float2 p, float k) {
    t = K[0].x; HELD(CamNow, p)
    float e = .14 * S * S, m = .006 * (44 - S) * (44 - S); // heights over the Earth and over the Moon
    float air = Air, z = Ship.z, foot = Ship.w; float2 at = Ship.xy;

    float3 c = 0;
    float3 Lsun = normalize(float3(.72, .42, .50));
    float fire = Glow;

    // The sky over Earth: dusk at the ground, then ever darker blue, then black.
    float h = p.y * .55 + e * .050;
    c = float3(.0015, .002, .006);
    [branch] if (S < 30) {
        c = lerp(float3(.62, .20, .045), float3(.20, .050, .060), ss(-.20, -.10, h));
        c = lerp(c, float3(.040, .022, .075), ss(-.13, .02, h));
        c = lerp(c, float3(.007, .013, .050), ss(-.02, .26, h));
        c = lerp(c, float3(.0015, .002, .007), ss(.25, 1.0, h));
    }
    float dark = S > 22 ? 1 : ss(-.06, .5, h);
    // Stars, passing slowly while it travels.
    float2 drift = float2(S * .035, e * .012 * step(S, 22));
    [branch] if (dark > 0) c += dark * (stars((p + drift) * 11 + 2, .17, .070) * float3(.9, .95, 1.1) * 1.3 + stars((p + drift * .5) * 17 + 9, .20, .085) * float3(1, .88, .75) * .30);

    [branch] if (S > 15 && S < 44.5) {
        // Earth, falling behind: first its edge below, then a blue ball.
        float2 o = Earth.xy; float r = Earth.z;
        float3 n;
        float in_ = ball(p, o, r, n);
        float3 le = EarthSun;
        [branch] if (in_ > 0) {
        float3 w = n;
        w.xz = turn(w.xz, .25 + T * .01);
        float land = ss(.50, .56, fbm3(w * 2.4 + 3, 4)), cloud = ss(.46, .74, fbm3(w * float3(3, 5, 3) + float3(T * .01, 9, 0), 4));
        float dark2 = Earth.w;
        float day = ss(-.12, .35, dot(n, le));
        float3 g3 = lerp(float3(.006, .050, .19), float3(.050, .110, .035), land);
        g3 = lerp(g3, float3(.78, .82, .88), cloud * .85) * (day * 1.5 + .012);
        g3 += (1 - day) * land * ss(.58, .76, n3(w * 22)) * (1 - cloud * .6) * float3(1.2, .66, .20) * (.5 + 1.1 * dark2);
        // The northern lights from above, a green crown.
        float crown = exp(-sq((w.y - .80 - .07 * sin(atan2(w.x, w.z) * 3 + T * .2)) / .050)) * (.35 + 1.1 * n2(float2(atan2(w.x, w.z) * 9, T * .5)));
        g3 += dark2 * (1 - day) * crown * float3(.10, 1.2, .50) * .9;
        g3 += pow(1 - n.z, 3) * float3(.10, .34, .95) * (.15 + day * 1.3);
        c = lerp(c, g3, in_);
        }
        float edge = length(p - o) - r, thin = lerp(.028, .010, ss(1.5, .2, r));
        c += (1 - in_) * exp(-max(edge, 0) / thin) * float3(.10, .36, 1.05) * (.20 + 1.1 * ss(-.5, .7, dot(normalize(p - o), normalize(le.xy))));
    }
    [branch] if (S > 18) {
        // The Moon: a bright dot, a ball, and then the ground.
        float s = Moon.w, r = Moon.z; float2 o = Moon.xy;
        float3 n;
        float in_ = ball(p, o, r, n);
        [branch] if (in_ > 0) {
            float zoom = ss(.55, 1, s);
            float2 map = lerp(n.xy * 2.1, float2(p.x - o.x, (p.y - o.y - r) * 3.2), zoom) * lerp(1, 1.5, zoom);
            float h0 = fbm(map * 3.1 + 4, 4);
            float grey = .24 + .22 * h0 - .14 * ss(.42, .62, fbm(map * .9 + 1.7, 3));
            // Craters: a bright far wall, a dark near one.
            float bump = 0;
            [loop] for (int i = 0; i < 3; i++) {
                float f = 1.7 * pow(2.1, i);
                float2 g = map * f + i * 3.7, c0 = floor(g), d = g - c0 - .5 - .28 * (h22(c0) - .5);
                float rr = .18 + .2 * h21(c0 + 3), l = length(d);
                float wall = ss(rr, rr * .72, l) - ss(rr * .72, rr * .3, l) * .8;
                bump += wall * dot(d / max(l, .001), normalize(float2(-.72, -.42))) * step(.35, h21(c0 + 8)) * (i == 0 ? 1. : .7);
                grey += .05 * ss(rr * 1.35, rr, l) * ss(rr * .8, rr, l);
            }
            float3 Lsun = float3(.7402, .4318, .5140);
            float lit = saturate(dot(lerp(n, float3(.25, .55, .6), zoom), Lsun) + .05);
            float3 g3 = grey * float3(1, .97, .92) * (lit * 1.25 + .01) * (1 + bump * .9);
            // The fire lights the dust below it.
            float2 under = (p - float2(at.x, foot)) * float2(1, 3);
            g3 += fire * grey * float3(1.9, 1.35, 1.0) * exp(-dot(under, under) * 10) * ss(.35, 0, m);
            // The shadow of the rocket on the ground.
            float2 sh = p - float2(at.x - .05 - m * .9, foot - .008 - m * .5);
            g3 *= 1 - .75 * exp(-sq(sh.y / .016)) * ss(.02, -.05, sh.x) * ss(-.42, -.2, sh.x) * ss(.4, .0, m);
            c = lerp(c, g3, in_);
        }
        // Dust, thrown flat and far because nothing holds it back.
        float2 d = p - float2(at.x, foot);
        float blow = fire * ss(.16, .0, m), x = abs(d.x);
        [branch] if (blow > 0 && d.y < .45 * (x + .02) && d.y > -.15 * (x + .1)) {
            float ray = atan2(d.y + .01, x + .02), streak = n2(float2(ray * 26 + (d.x > 0 ? 40 : 0), x * 5 - T * 8));
            float sheet = ss(.42, .0, ray) * ss(-.12, .02, ray) * ss(.03, .16, x) * exp(-x * 2.5);
            c += blow * sheet * (.10 + 1.1 * streak * streak) * float3(.66, .62, .56);
        }
    }

    // The ground at home: a coast in the dusk, the tower with its lights, and smoke.
    [branch] if (S < 17) {
        float gy = foot - e;
        // Clouds it flies through.
        [loop] for (int i = 0; i < 3; i++) {
            float pace = .55 + .45 * i, hi = (i + 1) * 1.55 + 1.1;
            float2 q = float2(p.x * (1.5 - .2 * i) + i * 7.3 + T * .01, (p.y + e * pace * .42 - hi * .9) * 1.9);
            float band = exp(-sq(q.y / (1.15 + .35 * i))) * step(.3, e);
            [branch] if (band < .012) continue;
            float n = fbm(q * 1.25 + 2, 4);
            float d = ss(.60 - .32 * band, .86 - .22 * band, n + .12 * band) * band;
            float up = n2(q * 2.1 + float2(0, .35)) - n2(q * 2.1);
            float3 lit = lerp(float3(.030, .030, .070), float3(.34, .20, .26), saturate(.45 - up * 1.5 + .2 * p.x)) * lerp(1, .6, ss(2, 12, e));
            lit += fire * float3(2.1, .78, .20) * exp(-dot(p - at + float2(0, .28), p - at + float2(0, .28)) * 8);
            c = lerp(c, lit, d * (.55 + .12 * i) * ss(.3, 2, e));
        }
        [branch] if (gy > -.75) {
            // Sea and shore.
            float land = cut(p.y - gy, W * 1.5);
            float3 g3 = lerp(float3(.006, .007, .018), float3(.20, .060, .028), ss(-.09, 0, p.y - gy) * (.30 + .70 * n2(float2(p.x * 9, p.y * 190 + T))));
            g3 = lerp(g3, float3(.012, .010, .016), ss(.56, .50, abs(p.x - at.x)));
            g3 += fire * float3(1.5, .55, .13) * exp(-sq((p.x - at.x) * 2.6) + (p.y - gy) * 7) * exp(-e * 1.2);
            c = lerp(c, g3, land);
            // To both sides the coast goes on: a hall with its door lit, a dish that follows the rocket, lamps along the water.
            [branch] if (Half > 1.3) {
                float2 v = p - float2(at.x + 1.72, gy); float3 dusk = float3(.030, .022, .034) + fire * float3(.9, .33, .08) * exp(-e * .9) * .25;
                float hall = max(box(v - float2(0, .11), float2(.30, .11)), v.y - .215 + .25 * v.x * v.x);
                c = lerp(c, dusk * (1 + .5 * step(.5, frac(v.x * 22))), cut(hall, W));
                c = lerp(c, float3(1.5, .95, .42) * (.45 + .55 * ss(.13, 0, v.y)) * (.9 + .1 * step(.1, frac(v.x * 26))), cut(box(v - float2(-.07, .062), float2(.12, .062)), W));
                c += float3(.9, .5, .2) * exp(-sq(v.x + .07) * 30 - sq(v.y) * 300) * .5 * step(v.y, 0);
                v = p - float2(at.x - 1.50, gy); float2 up_ = normalize(at - float2(at.x - 1.50, gy + .17)), q_ = v - float2(0, .17); q_ = float2(dot(q_, up_), dot(q_, float2(-up_.y, up_.x)));
                float dish = min(max(abs(q_.x - .04 - 3.2 * q_.y * q_.y + .02) - .007, abs(q_.y) - .115), min(seg(q_, 0, float2(.10, 0)).x - .004, length(q_ - float2(.10, 0)) - .009));
                c = lerp(c, dusk * 1.3, cut(min(max(abs(v.x) - .016 - .10 * (.17 - v.y), max(-v.y, v.y - .17)), box(v - float2(.11, .03), float2(.07, .03))), W));
                c = lerp(c, dusk * 2 + float3(.12, .075, .085) * (.6 + 4 * q_.y), cut(dish, W));
                c += float3(1.3, .9, .5) * exp(-dot(v - float2(.13, .034), v - float2(.13, .034)) * 9000);
                float lx = p.x - at.x, li = round(lx / .34); [branch] if (abs(lx) > .72) { float2 b = float2(lx - li * .34, p.y - gy - .035); c = lerp(c, dusk * .6, cut(max(abs(b.x) - .0035, max(b.y, -b.y - .035)), W)); c += float3(1.2, .85, .5) * (exp(-dot(b, b) * 7000) + .10 * exp(-dot(b, b) * 420)); }
            }
            // The tower.
            float2 q = p - float2(at.x - .285, gy);
            float shaft = cut(abs(q.x) - .038, W) * step(0, q.y) * cut(q.y - .66, W);
            float2 cell = float2(q.x / .038, frac(q.y / .076) * 2 - 1);
            float bars = max(ss(.72, .95, abs(cell.x)), max(ss(.76, 1, abs(cell.y)), ss(.30, .08, abs(abs(cell.x) - abs(cell.y)))));
            float arm = cut(abs(frac((q.y - .06) / .19) - .5) * .19 - .0075, W) * step(.1, q.y) * step(q.y, .60) * cut(q.x - lerp(.185, .085, ss(3.2, 4.6, t) * (1 - ss(BACK + 2, BACK + 4, t))), W) * step(0, q.x);
            float3 steel = float3(.035, .026, .034) + float3(.30, .20, .16) * (.25 + .4 * ss(.03, -.03, q.x)) * .45 + fire * float3(1.5, .55, .14) * exp(-e * .9) * (.2 + .9 * ss(.5, 0, q.y)) * .6;
            c = lerp(c, steel, max(shaft * (.35 + .65 * bars), arm));
            c += float3(2.6, .12, .06) * exp(-dot(q - float2(0, .675), q - float2(0, .675)) * 3800) * (.25 + .75 * ss(.1, .5, sin(T * 3.4)));
            c += float3(1.1, .85, .55) * .9 * (exp(-dot(q - float2(.0, .19), q - float2(.0, .19)) * 5200) + exp(-dot(q - float2(0, .42), q - float2(0, .42)) * 5200));
            // Floodlights from both sides while it stands.
            float flood = Flood;
            [branch] if (flood > 0) [loop] for (int j = 0; j < 2; j++) {
                float2 o = float2(at.x + (j ? .56 : -.56), gy + .012), a = normalize(float2(at.x, .05) - o), d = p - o;
                float l = dot(d, a), s = dot(d, float2(-a.y, a.x));
                c += flood * step(0, l) * exp(-sq(s / (.012 + .15 * l))) * exp(-l * 2.3) * float3(.50, .47, .46) * .55;
                c += flood * exp(-dot(d, d) * 3600) * float3(2.4, 2.2, 1.9);
            }
        }
    }

    // Home again: fireworks over the tower.
    [branch] if (Bursts > 0) {
        [loop] for (int n = 0; n < (int)Bursts; n++) {
            float2 o = Burst(n).xy; float u = Burst(n).z;
            [branch] if (abs(p.x - o.x) > .34) continue;
            float3 hue = (uint)n % 3 == 0 ? float3(1.0, .55, .18) : (uint)n % 3 == 1 ? float3(.30, .75, 1.0) : float3(1.0, .28, .55);
            float up = saturate(u / .7);
            if (up < 1) { float2 e = p - float2(o.x, lerp(foot, o.y, 1 - (1 - up) * (1 - up))); c += exp(-dot(e * float2(1, .35), e * float2(1, .35)) * 9000) * float3(1.6, 1.1, .6); continue; }
            u -= .7;
            float2 d = p - o + float2(0, .09 * u * u);
            float r = length(d); [branch] if (r > .34) continue; float a = atan2(d.y, d.x) / TAU * 18 + n, reach = .24 * (1 - exp(-u * 2.6)) * (.8 + .4 * h11(floor(a) + n * 31));
            float ray = ss(.5, .0, abs(frac(a) - .5) * r * 9) * ss(.040, .0, abs(r - reach)) ;
            c += hue * (ray * 2.6 + .10 * exp(-r * 7)) * ss(2.4, .3, u) * (.75 + .25 * sin(u * 40 + a * 9));
        }
    }
    // What the fire does to the light on the rocket.
    float3 L = Lamp, sun = LampSun, amb = LampAll;
    float2 q = p - at; q = float2(Lean.x * q.x - Lean.y * q.y, Lean.y * q.x + Lean.x * q.y) / z;
    q.y += .5;
    // Coming home it pushes a shell of glowing air before it.
    float heat = Heat;
    [branch] if (heat > 0) {
        float2 d = q - float2(0, .02);
        float shell = length(d * float2(1, d.y < 0 ? 2.2 : .62)) ;
        float glow = exp(-sq((shell - .30) * 7)) * ss(.55, -.15, d.y) * (.7 + .5 * n2(float2(d.x * 9, d.y * 5 - T * 9)));
        float trail = exp(-sq(d.x / (.20 + .10 * d.y))) * ss(-.1, .5, d.y) * ss(1.7, .7, d.y) * (.3 + .9 * n2(float2(d.x * 11, d.y * 3.5 - T * 8)));
        c += heat * (glow * float3(2.6, .85, .30) + trail * float3(.95, .26, .12) * .75);
        amb += heat * float3(.5, .16, .06);
    }
    [branch] if (Thrust > 0 && q.y < 0) {
        float solid;
        float3 fl = plume(q, air, solid);
        c = c * (1 - .7 * solid) + fl;
    }
    [branch] if (fire > 0) c += fire * lerp(float3(.25, .38, .8) * .35, float3(1.3, .46, .11), air) * exp(-dot(q + float2(0, .17), q + float2(0, .17)) * 13) * .62;
    [branch] if (t > 27 && t < 47) {
        // The station. They meet nose to port, rest a while, and part.
        float2 b = q - Port;
        float px = W / z * 1.2;
        float3 key = float3(1.45, 1.38, 1.25);
        [branch] if (abs(b.x) < .95 && b.y > -.12 && b.y < .85) {
        float tr = box(b - float2(0, .46), float2(.80, .016));
        c = lerp(c, float3(.42, .43, .46) * (.15 + .9 * step(0, L.x * .5 + .3)), cut(tr, px) * (.45 + .55 * step(.5, frac(b.x * 15))));
        float2 w = float2(abs(abs(b.x) - .52), b.y - .46);
        float pan = box(float2(w.x, abs(w.y) - .155), float2(.205, .105));
        float3 cell = lerp(float3(.012, .030, .130), float3(.10, .16, .42), step(.12, frac(w.x * 15)) * step(.12, frac(w.y * 15)));
        float shine = exp(-sq((b.x + b.y * .7 - .9 * sin(t * .45)) / .10));
        c = lerp(c, cell * 1.1 + float3(1.5, 1.1, .6) * shine * .8, cut(pan, px));
        c = lerp(c, float3(.55, .36, .12), ss(px * 1.1, 0, abs(pan)) * .6);
        float mod_ = min(box(b - float2(0, .36), float2(.064, .35)) - .010, min(box(b - float2(0, .25), float2(.20, .052)) - .012, box(b - float2(0, .030), float2(.040, .034))));
        float3 mc = float3(.62, .62, .64) * (.07 + 1.1 * saturate(.55 + (abs(b.x) < .07 ? b.x / .064 : (b.y - .25) / .052) * .6)) * (.85 + .15 * step(.1, frac(b.y * 9)));
        c = lerp(c, mc * key * .8, cut(mod_, px));
        c = lerp(c, float3(1.6, 1.0, .4), cut(length(float2(b.x, frac(b.y * 7) - .5 + 0) * float2(1, 1. / 7)) - .0135, px) * step(.14, b.y) * step(b.y, .66));
        c += float3(2.2, .1, .06) * exp(-dot(b - float2(.80, .46), b - float2(.80, .46)) * 2600) * step(.5, frac(t * .8)) + float3(.1, 2.0, .3) * exp(-dot(b - float2(-.80, .46), b - float2(-.80, .46)) * 2600) * step(.5, frac(t * .8));
        }
    }
    [branch] if (t > 45 && t < 65) {
        // A comet far behind, and rocks that tumble past on both sides.
        [branch] if (Comet.w > 0) {
            float2 h = Comet.xy, ax2 = float2(.98058, .19612), e = p - h;
            float l = dot(e, ax2), s = dot(e, float2(-ax2.y, ax2.x));
            c += float3(.45, .80, 1.25) * (step(0, l) * exp(-sq(s / (.006 + .085 * l))) * exp(-l * 2.1) * (.35 + .5 * n2(float2(l * 7 - t * 2, s * 40))) + 1.9 * exp(-dot(e, e) * 5200) + .28 * exp(-length(e) * 16));
        }
        float3 Lsun = float3(.7402, .4318, .5140);
        [loop] for (int n = 0; n < (int)Rocks; n++) {
            float size = Rock(n).z; float2 e = (p - Rock(n).xy) / size;
            float rr = dot(e, e); [branch] if (rr > 1.69) continue; rr = sqrt(rr);
            float2 tx = float2(Spin(n).x * e.x - Spin(n).y * e.y, Spin(n).y * e.x + Spin(n).x * e.y);
            float rad = .78 + .30 * n2(tx / max(rr, .001) * 1.4 + Rock(n).w * 9);
            float3 nn = normalize(float3(e, sqrt(saturate(rad * rad - rr * rr)) + .05));
            float bump = n2(tx * 3.1 + Rock(n).w * 5) - n2(tx * 3.1 + Rock(n).w * 5 + float2(.25, -.2));
            c = lerp(c, float3(.22, .185, .16) * (.03 + 1.7 * saturate(dot(nn, Lsun) + bump * .9)) * (.7 + .5 * n2(tx * 7)), cut((rr - rad) * size, W * 1.2));
        }
    }
    [branch] if (abs(q.x) < .32 && q.y > -.12 && q.y < 1.04) { float4 r = hull(q, L, sun, amb, W / z * 1.3); c = lerp(c, r.rgb / max(r.a, .001), r.a); }

    // Cold vapour rolling off it before the start, then the smoke of the start itself.
    [branch] if (S < 7) {
        float gy = foot - e;
        float2 d = p - float2(at.x, gy);
        [branch] if (Calm > 0 && abs(d.x) < .42 && d.y < .17 && d.y > -.04) {
        float mist = fbm(float2(d.x * 7 - T * .3, d.y * 9 - T * .22), 3) * exp(-sq(d.x / .17)) * ss(.16, -.02, d.y) * ss(-.03, .0, d.y);
        c += Calm * mist * float3(.30, .29, .33);
        }
        float fade = Fumes, flood2 = Flood * .55;
        [branch] if (fade > 0) {
            [loop] for (int i = 0; i < 18; i++) {
                float age = Puff(i).w; [branch] if (age <= 0) continue;
                float side = (i & 1) ? 1 : -1, size = Puff(i).z;
                float2 o = Puff(i).xy, d = (p - o) / size;
                float k2 = dot(d, d);
                [branch] if (k2 < 2.2) {
                    float n = fbm(d * 1.25 + i * 3.1 + float2(-side * age * .5, -age * .25), 3);
                    k2 *= 1.55 - 1.25 * n + .15;
                    float in_ = ss(1.0, .62, k2) * fade * saturate(age * 3);
                    float3 nn = float3(d * (.75 + .6 * n), sqrt(saturate(1 - k2)));
                    float2 to = float2(at.x, gy + .07) - o;
                    float glow = fire * exp(-length(to) * 2.1) * (.35 + .85 * saturate(dot(nn.xy, normalize(to)))) * exp(-e * .45);
                    float3 smoke = float3(.060, .058, .085) * (.55 + .6 * nn.y + .25 * nn.z) + float3(.13, .075, .070) * saturate(nn.x * .6 + .3) + float3(1.7, .60, .13) * glow;
                    smoke += flood2 * float3(.20, .19, .18) * (.4 + .6 * nn.z);
                    c = lerp(c, smoke, in_ * .94);
                }
            }
            c += fire * exp(-e * .6) * float3(1.9, .70, .16) * exp(-dot((p - float2(at.x, gy + .03)) * float2(2.2, 7), (p - float2(at.x, gy + .03)) * float2(2.2, 7))) * .8;
        }
    }

    // Home: the one who flew it steps out, and somebody small has waited long enough.
    [branch] if (t > 136.5 && S < 1 && abs(p.x - at.x - .5) < (t < 143.6 ? 1.7 : 1.2)) {
        float out3 = ss(137, 140, t), met = ss(143.4, 143.9, t), wv = during(t, 139.5, 143.3, .4); float3 lt0 = float3(1.05, .86, .74); float2 a = p - float2(at.x + .115 + .125 * out3, foot + .010 * abs(sin(out3 * 12)) * step(out3, .99)); float sg0 = sin(out3 * 24) * .010 * step(out3, .99);
        float d = min(seg(a, float2(0, .035), float2(0, .060)).x - .021, min(seg(a, float2(-.006, .03), float2(-.009 + sg0, .006)).x, seg(a, float2(.006, .03), float2(.009 - sg0, .006)).x) - .0085); d = min(d, min(seg(a, float2(.010, .064), lerp(lerp(float2(.030, .040), float2(.030 + .008 * sin(t * 11), .108), wv), float2(.046, .050), met)).x, seg(a, float2(-.010, .064), lerp(float2(-.026, .040), float2(.040, .038), met)).x) - .0072);
        float sh = ss(136.8, 137.4, t); c = lerp(c, float3(.92, .90, .88) * (.55 + .5 * saturate(.5 - a.x * 20)), cut(d, W * 1.2) * sh); c = lerp(c, float3(.78, .50, .36), cut(length(a - float2(.003, .092)) - .0175, W) * sh); c = lerp(c, float3(.22, .11, .05), cut(max(length(a - float2(.001, .096)) - .0190, .088 - a.y + a.x * .5), W) * sh); c = lerp(c, .02, cut(length(a - float2(.011, .094)) - .0026, W) * sh);
        c = lerp(c, float3(.90, .90, .92) * .8, cut(length((a - float2(-.030, .034 - .03 * met)) * float2(1, 1.1)) - .0165, W) * sh * step(.01, out3)); c = lerp(c, float3(.55, .30, .06), cut(length((a - float2(-.027, .035 - .03 * met)) * float2(1, 1.2)) - .0095, W) * sh * step(.01, out3));
        float ru = ss(139.4, 143.5, t); kid(c, p, float2(lerp(Half > 1.3 ? 2.0 : 1.35, at.x + .302, ru), foot + .014 * abs(sin(t * 7)) * met), .74, -1, t * 15, 1 - met, lerp(float2(.030, .012), float2(.034, .004), met), float3(.95, .66, .10), float3(.15, .24, .55), float3(.42, .17, .05), lt0);
        float2 bl = float2(lerp(Half > 1.3 ? 2.0 : 1.35, at.x + .302, ru) + .030 + .012 * sin(t * 1.7), foot + .185 + .006 * sin(t * 2.3) + .24 * sq(max(t - 143.6, 0)) * .12); float stg = seg(p, bl - float2(0, .030), met > 0 ? bl - float2(.004, .075) : float2(lerp(Half > 1.3 ? 2.0 : 1.35, at.x + .302, ru) - .024, foot + .078)).x; c = lerp(c, .8, ss(W, 0, stg) * .5); float bd0 = length((p - bl) * float2(1.12, 1)) - .030; c = lerp(c, float3(1.0, .12, .14) * (.6 + .6 * saturate(.5 - (p.x - bl.x) * 15 + (p.y - bl.y) * 15)), cut(bd0, W));
        [loop] for (int c0 = 0; c0 < 22; c0++) { float2 h0 = h22(float2(c0, 41)); float s0 = t - 143.5 - h0.x * 1.2; if (s0 < 0 || s0 > 4.5) continue; float2 w0 = float2(at.x + .26 + (h0.x - .5) * 1.3 * s0 * .5 * (.5 + h0.y), foot + .10 + (.34 + .25 * h0.y) * s0 - .15 * s0 * s0); float2 e0 = turn(p - w0, s0 * 6 + c0); if (w0.y < foot) continue; c = lerp(c, c0 % 3u == 0 ? float3(1.0, .75, .15) : c0 % 3u == 1 ? float3(.95, .25, .35) : float3(.25, .70, .95), cut(box(e0, float2(.0085, .0050 * abs(cos(s0 * 7 + c0)) + .001)), W)); }
    }
    // The one who flew it plants a flag.
    [branch] if (Stay > 1.2 && Stay < 12) {
        float go = ss(2, 5.2, Stay) * (1 - ss(8.4, 11.2, Stay));
        float hop = abs(sin(go * 13)) * .022 * step(.02, go) * step(go, .98);
        float flag = ss(5.4, 6.1, Stay);
        float2 f = p - float2(at.x + .47, foot - down(at.x + .47) - .004);
        float pole = cut(abs(f.x) - .0045, W) * step(0, f.y) * cut(f.y - .165 * flag, W);
        float2 w = f - float2(.004, .165 * flag - .032);
        float cloth = cut(abs(w.y - .006 * sin(w.x * 50 + 1)) - .030 * (1 - w.x / .095), W) * step(0, w.x) * step(w.x, .095) * step(.5, flag);
        c = lerp(c, float3(1.0, .96, .9) * .9, pole * step(.01, flag));
        c = lerp(c, float3(1.25, .34, .03), cloth);
        float2 a = p - float2(at.x + .13 + .285 * go, foot + hop - down(at.x + .13 + .285 * go));
        float show = ss(1.3, 1.9, Stay) * (1 - ss(11.3, 11.9, Stay));
        float d = min(seg(a, float2(0, .035), float2(0, .060)).x - .021, length(a - float2(.003, .092)) - .0225);
        float leg = sin(go * 26) * .010;
        d = min(d, min(seg(a, float2(-.006, .03), float2(-.009 + leg, .006)).x, seg(a, float2(.006, .03), float2(.009 - leg, .006)).x) - .0085);
        d = min(d, seg(a, float2(.008, .062), float2(.034, .060 + .012 * flag)).x - .0075);
        float3 suit = float3(.80, .80, .82) * (.14 + 1.15 * ss(-.022, .018, a.x + a.y * .2 - .01));
        c = lerp(c, suit, cut(d, W * 1.2) * show);
        c = lerp(c, float3(.55, .30, .06), cut(length((a - float2(.010, .093)) * float2(1, 1.15)) - .0125, W) * show);
    }
    // The rover: rolls out from behind the rocket, hops over the ground, brings back something that shines.
    [branch] if (Stay > 11.5 && Stay < 25.2) {
        float u = Stay - 12, out2 = ss(0, 5.2, u), ret = ss(7.4, 12.6, u), x = -.06 - .66 * (out2 - ret), way = ret > 0 ? 1 : -1;
        float hop = .030 * hump_(frac(x * 2.3)) * step(.02, abs(out2 - ret)) * step(abs(out2 - ret), .98);
        float2 a = p - float2(at.x + x, foot + .006 + hop - down(at.x + x));
        a = turn(a, (at.x + x) / 3); a = turn(a, .10 * way * cos(x * 14) * step(.01, hop)); a.x *= -way;
        float show = ss(-.14, -.20, x + .0);
        float body = cut(box(a - float2(0, .024), float2(.046, .0065)) - .002, W);
        float3 gold = float3(.75, .48, .12) * (.25 + 1.1 * ss(-.01, .02, a.y - .020));
        float whl = 9;
        [loop] for (int n = 0; n < 2; n++) whl = min(whl, abs(length(a - float2(n ? .033 : -.033, .010)) - .0125) - .0045);
        float seat = min(seg(a, float2(.012, .030), float2(.018, .056)).x - .0155, length(a - float2(.014, .084)) - .0185);
        float mast = seg(a, float2(-.030, .028), float2(-.030, .092)).x - .0026, dish = max(length((a - float2(-.032, .098)) * float2(1, 1.7)) - .020, -(a.x + .040) * .5);
        float3 suit = float3(.80, .80, .82) * (.14 + 1.15 * ss(-.016, .016, (a.x - .012) * -way * 1 + a.y * .2 - .012));
        c = lerp(c, .55, cut(min(mast, dish), W) * show);
        c = lerp(c, suit, cut(seat, W) * show);
        c = lerp(c, float3(.55, .30, .06), cut(length(a - float2(.006, .085)) - .0095, W) * show);
        c = lerp(c, gold, body * show);
        c = lerp(c, .30, cut(whl, W) * show);
        // Dust thrown in high slow arcs.
        [loop] for (int m = 0; m < 9; m++) {
            float lf = frac(T * .8 + m / 9.);
            float2 e = a - float2(.05 + .10 * lf, .004 + .11 * hump_(lf * .9) * h11(m + floor(T * .8 + m / 9.) * 9));
            c += show * step(.03, abs(out2 - ret)) * step(abs(out2 - ret), .97) * exp(-dot(e, e) * 9000) * (1 - lf) * .55;
        }
        // The crystal at the turning point, then on the rover's deck.
        float2 cr = ret > 0 ? a - float2(-.006, .038) : p - float2(at.x - .78, foot + .006 - down(at.x - .78));
        c += float3(.25, .95, 1.3) * (1.6 * exp(-dot(cr, cr) * 7000) + .5 * exp(-length(cr) * 26)) * (.8 + .2 * sin(T * 4)) * (ret > 0 ? show : 1);
    }
    return float4(c, 1);
}
#include "frame.hlsli"
