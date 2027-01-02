// A night by the campfire, from dusk to morning: someone lights it, plays the guitar, a deer comes by, the moon rises,
// stars fall, the fire burns down. Two and a half minutes.
#define SPP 2
#define SOFT float2(.30, .12)
#include "common.hlsli"

static const float2 HEARTH = float2(-.12, -.335);
static float t;
#define Dusk K[0].y
#define Dawn K[0].z
#define Fire K[0].w
#define Fl K[1].x         // the light of the fire, and how it flares up when the logs settle
#define Flare K[1].y
#define MoonUp K[1].z
#define Embers K[1].w
#define Day K[2].xyz      // the light of the sky on what stands below it
#define Crack K[2].w
#define CamNow K[3]
#define Streak(n) K[4 + (n)]
#define StreakOn(n) K[9 + (n)].x
#define Moon K[14].xy
#define Owl K[14].zw
#define Deer K[15]        // where, how far down its head is, how it runs
#define DeerOn K[16].x
#define DeerWay K[16].y
#define Bird(b) K[17 + (b)].xy
#define Spark(n) K[21 + (n)]
#define Cracked(n) K[32 + (n)]
#define Fly(n) K[48 + (n)]
#define Flies K[16].z
#define TREES 76

// Someone, standing or sitting. Fills in where the joints are.
struct One { float2 hip, neck, head, knee0, foot0, knee1, foot1, elbow, hand, hand1; };
float2 mid(float2 a, float2 b, float side) { float2 d = b - a; return (a + b) * .5 + float2(-d.y, d.x) * side; }
float shape(float2 u, One o, out float head) {
    float d = seg(u, o.hip, o.neck).x - .0235;
    d = smin(d, seg(u, o.neck, o.neck + float2(.003, .008)).x - .018, .012);
    d = min(d, min(seg(u, o.hip, o.knee0).x, seg(u, o.knee0, o.foot0).x) - .0130);
    d = min(d, min(seg(u, o.hip, o.knee1).x, seg(u, o.knee1, o.foot1).x) - .0125);
    d = min(d, min(seg(u, o.neck - float2(0, .012), o.elbow).x - .0105, seg(u, o.elbow, o.hand).x - .0085));
    d = min(d, seg(u, o.neck - float2(0, .012), o.hand1).x - .0085);
    head = length(u - o.head) - .0225;
    return d;
}

float deer(float2 q, float down, float run) {
    float g = sin(run * 9);
    float d = seg(q, float2(-.050, .088), float2(.040, .092)).x - .0215;
    d = min(d, seg(q, float2(.038, .085), float2(.040 + .030 * g, .0)).x - .0055);
    d = min(d, seg(q, float2(.026, .085), float2(.024 - .030 * g, .0)).x - .0050);
    d = min(d, seg(q, float2(-.050, .085), float2(-.058 - .034 * g, .0)).x - .0060);
    d = min(d, seg(q, float2(-.040, .085), float2(-.038 + .034 * g, .0)).x - .0055);
    float2 h = lerp(float2(.078, .152), float2(.100, .048), down), n = float2(.044, .096), x = normalize(h - n);
    d = smin(d, seg(q, n, h).x - .0115, .012);
    d = smin(d, seg(q, h, h + lerp(float2(.030, -.008), float2(.018, -.026), down)).x - .0080, .008);
    // Antlers.
    float2 a = h + float2(-.004, .010), up = float2(-x.x * .1 - .3, .95);
    float ant = min(seg(q, a, a + float2(-.018, .040)).x, seg(q, a + float2(-.018, .040), a + float2(-.004, .062)).x);
    ant = min(ant, min(seg(q, a + float2(-.010, .022), a + float2(.010, .040)).x, seg(q, a + float2(-.018, .040), a + float2(-.034, .058)).x));
    ant = lerp(ant, 1, down);
    return min(min(d, ant - .0028), seg(q, float2(-.070, .096), float2(-.080, .086)).x - .006);
}

float4 paint(float2 p, float k) {
    t = K[0].x; HELD(CamNow, p)
    float2 B = beyond(6), H = beyond(3), V = beyond(1.5);
    float crack = Crack, fl = Fl, moonUp = MoonUp; float3 day = Day;
    float2 f = p - HEARTH;
    float away = length(f * float2(1, 1.25) - float2(0, .10));
    float warm = fl * (.35 + .65 * Fire) / (1 + 26 * away * away);
    float3 c = 0;
    float gy = -.285 + .012 * sin(p.x * 6 + 2) + .014 * (n2(float2(p.x * 46, 1)) - .5);
    [branch] if (p.y > gy - W) {
        c = lerp(float3(.012, .020, .046), float3(.002, .004, .016), ss(-.25, .45, B.y));
        float3 ev = lerp(float3(.46, .135, .050), lerp(float3(.14, .050, .105), float3(.020, .024, .075), ss(.05, .42, B.y)), ss(-.20, .12, B.y));
        float3 mo = lerp(float3(.56, .25, .105), lerp(float3(.25, .15, .18), float3(.055, .085, .170), ss(.05, .45, B.y)), ss(-.22, .14, B.y));
        c = lerp(lerp(c, ev, Dusk), mo, Dawn);
        float night = (1 - Dusk) * (1 - Dawn);
        // The Milky Way turns with the night.
        float2 m = turn(B - float2(.25, .18), .52 - t * .0042);
        float milky = 0; [branch] if (night > 0 && abs(m.y) < .36) milky = exp(-m.y * m.y * 46) * fbm(m * float2(3.2, 7.5) + 3, 3) * 1.25;
        milky *= (.45 + .75 * ss(.25, .62, n2(m * float2(5, 15) + 11))) * ss(24, 42, t) * (1 - .55 * moonUp);
        c += night * milky * float3(.060, .052, .100);
        float2 st = turn(B - float2(.1, .8), -t * .0030) + 3;
        c += night * (stars(st * 13, .20, .085) * float3(.8, .88, 1) * 1.1 + stars(st * 21 + 17, .12 + .35 * milky, .12) * float3(1, .9, .8) * .28);
        // Falling stars: single ones, and a whole shower after eighty-two seconds.
        [loop] for (int s0 = 0; s0 < 5; s0++) {
            [branch] if (StreakOn(s0) <= 0) continue;
            float2 s = seg(B, Streak(s0).xy, Streak(s0).zw);
            c += exp(-s.x * s.x * 16000) * s.y * s.y * StreakOn(s0) * float3(1, 1, 1.15) * 1.6;
        }
        // The moon comes up behind the wood; an owl crosses it.
        float2 mn = B - Moon;
        float md = length(mn);
        [branch] if (moonUp > 0) c += moonUp * (1 - Dawn) * (cut(md - .068, W * 1.2 * Near) * float3(1.0, .95, .80) * (md < .08 ? 1 - .42 * ss(.42, .62, fbm(mn * 22 + 3, 2)) : 1) + float3(.24, .27, .34) * .42 * exp(-md * 6));
        [branch] if (Owl.x < 9) {
            float2 q = B - Owl; q.x = abs(q.x); float fp = K[17].z;
            float wing = abs(q.y - fp * ss(0, .055, q.x) - .004) - .0125 * (1 - q.x / .070);
            c = lerp(c, float3(.004, .005, .010), max(cut(max(wing, q.x - .070), W), cut(length(q * float2(1, .8)) - .0155, W)));
        }
        // Morning: the sun's glow where it will rise, a few birds.
        c += Dawn * float3(1.3, .55, .16) * .42 * exp(-length(Screen - float2(.72, -.20)) * 2.9);
        [branch] if (t > 128) [loop] for (int b = 0; b < 4; b++) {
            float2 q = B - Bird(b); q.x = abs(q.x);
            c = lerp(c, .02, cut(abs(q.y - .010 * sin(t * 8 + b) * sin(saturate(q.x / .022) * 2.2)) - .0030, W) * step(q.x, .021));
        }
        // Hills far off, then the wood.
        float hill = -.135 + .05 * sin(H.x * 3.1 + 1) + .03 * sin(H.x * 7.3) + .012 * n2(H * 40);
        c = lerp(c, float3(.005, .010, .020) + day * float3(.55, .45, .62), cut(H.y - hill, W * 1.5));
        int2 w_ = those(TREES, V.x);
        [loop] for (int n_ = w_.x; n_ < w_.y; n_++) {
            float x = K[n_].x, h = K[n_].y, far = K[n_].z, i = K[n_].w;
            float2 q = (V - float2(x, -.30 + .05 * far)) / h;
            [branch] if (abs(q.x) < .28 && q.y < 1.05) {
                q.x += .018 * sin(T * .8 + i * 2.1) * q.y * q.y;
                float tier = frac(q.y * 6.5 + .15);
                float w = (1 - q.y) * .24 * (.60 + .55 * (1 - tier)) * (.9 + .25 * n2(float2(q.y * 30, i)));
                float in_ = max(cut(abs(q.x) - w, W / h) * step(.06, q.y), step(abs(q.x), .018) * step(q.y, .12));
                // The side toward the fire catches its light.
                float side = saturate(.30 + 3.4 * (x > HEARTH.x ? -q.x : q.x));
                float3 col = float3(.004, .013, .015) * (1 + far) + float3(.62, .25, .055) * side * warm * (1.15 - .75 * q.y) * (.5 + 1. * n2(q * 26 + i));
                col += day * float3(.20, .34, .20) * (.5 + .9 * n2(q * 26 + i)) * (.6 + far * .7);
                c = lerp(c, col, in_);
            }
        }
        // Mist between the trees when the morning comes.
        [branch] if (Dawn > 0) c = lerp(c, float3(.50, .31, .23), Dawn * .55 * ss(.05, -.26, p.y) * (.3 + .9 * n2(float2(p.x * 2.5 + T * .05, p.y * 9))));
    }
    // A deer steps out between the trees, grazes, and bolts when the logs crack.
    [branch] if (DeerOn > 0 && abs(p.x - Deer.x) < .22) {
        float2 q = (p - Deer.xy) / 1.15; float way = DeerWay; q.x *= way;
        float d = deer(q, Deer.z, Deer.w);
        float3 col = float3(.012, .010, .010) + float3(.62, .27, .075) * warm * (.55 + ss(-.02, .07, q.x * -way)) * 1.5;
        col *= (.55 + .75 * n2(q * 120)) * lerp(.70, 1.35, ss(.112, .070, q.y) * ss(.045, .065, q.y)) * lerp(.55, 1, ss(.0, .075, q.y));
        c = lerp(c, col, cut(d, W * 1.1) * DeerOn);
    }
    // First light: a hare comes out of the mist, sits up, listens, washes an ear, and is off.
    [branch] if (t > 131 && t < 146 && p.y < -.12) {
        float come = ss(131.5, 134.5, t), off = max(t - 143, 0), hop = frac(t * 2.1); bool go = come < 1 || off > 0; float2 at = float2(lerp(Half > 1.3 ? 2.2 : .75, .15, come) - .30 * off - .25 * off * off, -.305 + (go ? .034 * 4 * hop * (1 - hop) : 0)), q = (p - at) / 1.15;
        float up = during(t, 135.5, 139.5, .6), listen = .25 * sin(t * 2.3) * up, wash = during(t, 139.8, 142.6, .4), st = go ? hop : 0;
        float2 rump = float2(.026, .020), chest = lerp(float2(-.016 - .020 * sin(st * PI), .024), float2(.006, .050), up), head = chest + lerp(float2(-.020, .020), float2(-.010, .024), up) + float2(0, -.008 * wash * (.5 + .5 * sin(t * 9)));
        float d = smin(length((q - rump) * float2(.9, 1.05)) - .0225, seg(q, rump, chest).x - lerp(.0165, .0150, up), .012); d = min(d, length((q - head) * float2(.85, 1)) - .0118); float ea = -.35 + listen - .9 * st - .5 * wash; float2 e1 = head + float2(.004, .008), ed = float2(sin(ea) * -1, cos(ea)); d = min(d, seg(q, e1, e1 + ed * .034).x - .0044); d = min(d, seg(q, e1 + float2(.004, 0), e1 + float2(.006, 0) + turn(ed, -.25 - listen) * .032).x - .0044);
        d = min(d, min(seg(q, chest, chest + lerp(float2(-.012 - .030 * sin(st * PI), -.022), float2(-.012, -.014 + .020 * wash * sin(t * 9)), max(up, wash))).x, seg(q, rump, rump + float2(.010 + .034 * sin(st * PI), -.018)).x) - .0056);
        float lit2 = saturate(.55 + q.x * 9 + q.y * 5); float3 col = (float3(.30, .20, .12) * (.55 + .6 * n2(q * 170)) * (day * 2.2 + .03) + day * lit2 * .20); c = lerp(c, col, cut(d, W)); c = lerp(c, .75 * (day * 2 + .05), cut(length(q - rump - float2(.022, .004)) - .0085, W)); c = lerp(c, .01, cut(length(q - head - float2(-.004, .003)) - .0020, W));
    }
    // The ground, lit by the fire.
    float depth = .05 / (.06 + saturate(gy - p.y));
    float grass = n2(float2(p.x * 24 * depth, p.y * 150)) * .6 + .4 * n2(float2(p.x * 60, p.y * 90));
    float2 flat_ = f * float2(1, 2.6);
    float3 ground = float3(.005, .010, .009) + day * float3(.30, .42, .22) * (.35 + .9 * grass) + float3(.50, .225, .070) * (.22 + .95 * grass) * fl * (.3 + .7 * Fire) / (1 + 32 * dot(flat_, flat_));
    c = lerp(c, ground, cut(p.y - gy, W * 1.5));

    // The tent, with a lantern inside until they go to sleep.
    float lit = 1 - ss(113, 114, t) * (1 - ss(148, 150, t));
    float2 q = p - float2(.52, -.315);
    [branch] if (abs(q.x) < .26 && abs(q.y - .1) < .17) {
        float slope = .235 - abs(q.x + .012 * sin(q.y * 9)) * 1.18;
        float lamp = exp(-dot(q - float2(-.03, .06), q - float2(-.03, .06)) * 42) * (.9 + .1 * n1(T * 5)) * lit;
        float3 cloth = float3(.50, .125, .022) * (.10 * lit + .012 + 1.5 * lamp) + float3(.34, .13, .035) * warm * (q.x < 0 ? 1.7 : .25) + float3(.60, .17, .045) * day * (q.x > 0 ? 1.5 : .8);
        cloth *= .84 + .16 * cos(q.x * 62);
        float door = cut(abs(q.x + .035) - (.17 - q.y) * .28, W) * step(q.y, .17);
        cloth = lerp(cloth, float3(1.35, .60, .15) * (.16 * lit + .01 + 1.6 * lamp) + float3(.30, .14, .06) * day, door);
        // Their shadow on the cloth, lying down.
        float in2 = ss(106.5, 108, t) * lit * step(t, 114), lie = ss(109, 111, t);
        float2 a = float2(-.045, .035), b = a + lerp(float2(.0, .075), float2(.090, -.010), lie);
        float sh = min(seg(q, a, b).x - .026, length(q - b - lerp(float2(0, .030), float2(.030, .004), lie)) - .024);
        cloth *= 1 - .72 * in2 * ss(.010, -.008, sh);
        cloth += exp(-sq((q.y - slope) * 70)) * float3(.24, .11, .04) * (.15 + .85 * lit + 2 * Dawn);
        c = lerp(c, cloth, cut(q.y - slope, W * 1.5) * ss(-W, W, q.y) * step(abs(q.x), .22));
    }

    // The bed of embers.
    float glow = Embers;
    float bed = exp(-dot((f + float2(0, .004)) * float2(8, 34), (f + float2(0, .004)) * float2(8, 34)));
    [branch] if (bed > .0005) c += bed * float3(1.5, .30, .03) * (.25 + 1.0 * n2(float2(p.x * 60, p.y * 90) + T * .5)) * glow;

    // The flames: broad at the foot, tongues that part higher up, lean and come off.
    [branch] if (abs(f.x) < .34 && f.y > -.05 && Fire > .01) {
        float big = .22 + .78 * Fire;
        float2 z = f / float2(.37 * (.35 + .65 * big), .56 * big);
        float tt = T * 1.5, y = max(z.y, 0);
        float war = n2(float2(z.x * 2.6, z.y * 2.1 - tt * 1.35)) - .5, war2 = n2(float2(z.x * 5.5 + 9, z.y * 4.2 - tt * 2.3)) - .5;
        float x = z.x + (war * .62 + war2 * .26) * ss(.02, .9, y) + (n1(T * .6) - .5) * .22 * y * y;
        float wide = (.40 + .06 * Flare) * (1 - ss(.10, 1.12 + .25 * Flare, y)) * ss(-.16, .14, z.y);
        float tongues = n2(float2(x * 7.5 + 3, z.y * 1.5 - tt * 1.15)) * .65 + n2(float2(x * 13, z.y * 3.6 - tt * 2.6)) * .35;
        float body = 1 - abs(x) / max(wide, .004);
        float fire = saturate(body * .95 + (tongues - .52) * (1.0 + 1.9 * y) - y * .30 + .10) * ss(-.10, .06, z.y) * ss(0, .12, Fire);
        float hot = fire * (1.12 - .55 * y);
        float3 flame = float3(3.9 * hot, 2.25 * hot * hot, .95 * hot * hot * hot * hot) * (.85 + .3 * min(fl, 1));
        flame += float3(.03, .07, .30) * ss(.14, 0, y) * saturate(body) * ss(-.05, .03, z.y) * ss(0, .3, Fire);
        c = c * (1 - .9 * ss(.05, .5, fire)) + flame;
    }

    // Logs leaning together, glowing where they burn.
    [branch] if (abs(f.x) < .24 && f.y < .12) [loop] for (int l = 0; l < 4; l++) {
        float2 a = HEARTH + (l == 0 ? float2(-.155, -.040) : l == 1 ? float2(.158, -.038) : l == 2 ? float2(-.080, -.058) : float2(.088, -.060));
        float2 b = HEARTH + (l == 0 ? float2(.015, .048) : l == 1 ? float2(-.02, .052) : l == 2 ? float2(.035, .012) : float2(-.03, .018));
        // They sink as they burn through.
        b.y -= .030 * ss(99, 116, t) * (1 - ss(146, 150, t)) * (l < 2);
        float2 d = seg(p, a, b);
        float thick = .024 * (1 - .25 * ss(99, 120, t) * (1 - ss(146, 150, t)));
        [branch] if (d.x < thick + W) {
            float2 ax = normalize(b - a), nn = float2(-ax.y, ax.x);
            nn *= sign(nn.y);
            float v = dot(p - a, nn) / thick;
            float ember = ss(.45, 1, d.y + .25 * n2(float2(d.y * 9, v * 2.1 + l * 5))) * (.35 + .65 * n1(T * 2.3 + d.y * 7 + l)) * min(glow * 1.2, 1);
            float3 bark = float3(.050, .022, .011) * (.5 + .9 * n2(float2(d.y * 11, v * 4 + l * 9))) * (.6 + .4 * v);
            bark += float3(.85, .29, .06) * fl * (ss(.15, 1, v) * (.25 + .75 * d.y)) + day * float3(.55, .34, .24) * (.5 + .5 * v);
            c = lerp(c, bark + ember * float3(1.5, .26, .025), cut(d.x - thick, W * 1.3));
            float2 e = (p - a) / float2(.016, .024);
            c = lerp(c, float3(.34, .16, .065) * (.6 + .4 * cos(length(e) * 9)) * (.10 + .8 * fl + 2 * (day.r + day.g)), cut(length(e) - 1, .35));
        }
    }
    // Stones round the hearth, lit from within the ring.
    [branch] if (abs(f.x) < .25 && f.y < .02) [loop] for (int j = 0; j < 7; j++) {
        float a = PI * (1.02 + j * .96 / 6.);
        float2 o = HEARTH + float2(cos(a) * .195, sin(a) * .036 - .048);
        float2 d = (p - o) / (float2(.031, .024) * (.85 + .35 * h11(j + 4)));
        float r = dot(d, d);
        if (r < 1.1) {
            float2 to = normalize(HEARTH + float2(0, .09) - o);
            float3 stone = float3(.022, .022, .028) * (.6 + d.y * .5) + float3(.95, .36, .085) * saturate(dot(d, to) * .85 + .05) * max(fl, glow * .25) * .6 + day * .55 * (.6 + .5 * d.y);
            c = lerp(c, stone, cut(sqrt(r) - 1, .3));
        }
    }

    // Who made the fire: brings wood, kneels, sits down, plays, and goes to bed.
    float walk = t < 6.2 ? t / 6.2 : t > 99 ? 1 - ss(99.5, 106.5, t) : 1;
    bool up = t < 6.2 || t > 99;
    [branch] if (t < 107 || t > 149) {
        float2 o = float2(lerp(Half > 1.3 && t < 50 ? 2.6 : .44, -.51, t > 149 ? 0 : walk), -.345 + .045 * sin(walk * PI) * up);
        float2 u = (p - o) / 1.35;
        [branch] if (abs(u.x - .03) < .20 && abs(u.y - .10) < .19) {
            One h;
            float guitar = ss(35, 36.5, t) * (1 - ss(59.5, 61, t)), kneel = ss(6.2, 7.2, t) * (1 - ss(10.2, 11.2, t)), rise_ = ss(98, 99.3, t);
            if (up) {
                float step_ = walk * 21, g = sin(step_) * .034, face = t > 50 ? 1 : -1;
                h.hip = float2(0, .092 + .004 * abs(cos(step_))); h.neck = h.hip + float2(.008 * face, .088); h.head = h.neck + float2(.006 * face, .036);
                h.foot0 = float2(g, .0 + .012 * max(0, cos(step_))); h.foot1 = float2(-g, .012 * max(0, -cos(step_)));
                h.knee0 = mid(h.hip, h.foot0, .10 * face); h.knee1 = mid(h.hip, h.foot1, .10 * face);
                // An armful of wood on the way in.
                float load = step(t, 50);
                h.hand = h.neck + lerp(float2(.030 * sin(step_), -.075), float2(.046 * face, -.045), load); h.elbow = mid(h.neck, h.hand, -.2 * face); h.hand1 = h.neck + lerp(float2(-.030 * sin(step_), -.075), float2(.042 * face, -.050), load);
                float wood = min(seg(u, h.hand + float2(-.030, .006), h.hand + float2(.030, .006)).x, seg(u, h.hand + float2(-.026, .020), h.hand + float2(.032, .018)).x) - .0085;
                c = lerp(c, float3(.060, .030, .016) + day * .7 + float3(.5, .2, .05) * warm, cut(wood, W) * load);
            } else {
                float lean = .5 + .5 * sin(T * .37) * ss(-.4, .4, sin(T * .37));
                lean = lerp(lean, 1.7, kneel); lean = lerp(lean, .25, guitar);
                h.hip = float2(0, .030 + .060 * rise_); h.neck = h.hip + float2(.012 + .022 * lean, .088 - .014 * kneel); h.head = h.neck + float2(.016 + .004 * lean, .034 + .002 * sin(T * 1.9));
                h.knee0 = float2(.060, .046); h.foot0 = float2(.064, -.016); h.knee1 = float2(.052, .050); h.foot1 = float2(.050, -.014);
                h.hand = float2(.105 + .012 * lean, .083 + .008 * sin(T * 1.3)); h.elbow = float2(.056, .062 + .014 * lean);
                // Striking a light; strumming.
                h.hand = lerp(h.hand, float2(.150 + .006 * sin(T * 21), .046), kneel);
                float strum = sin(T * 7.4) * .012;
                h.hand = lerp(h.hand, float2(.046, .052 + strum), guitar); h.elbow = lerp(h.elbow, float2(.000, .066), guitar);
                h.hand1 = lerp(h.hand - float2(.008, .012), float2(.112, .094 + .004 * sin(T * 1.1)), guitar);
                h.head.y -= guitar * .003 * abs(sin(T * 3.7));
                float seat = box(u - float2(-.012, .006), float2(.055, .014)) - .006;
                c = lerp(c, float3(.030, .014, .008) + float3(.50, .19, .045) * warm * ss(-.01, .022, u.y) + day * .4, cut(seat, W * 1.3));
            }
            float hd, d = shape(u, h, hd);
            float cap = max(length(u - h.head - float2(-.002, .006)) - .0250, -(u.y - h.head.y - .004));
            float to = ss(-.030, .030, u.x - (u.y > .06 ? h.neck.x : .03)) * 1.1;
            if (o.x > HEARTH.x) to = ss(.030, -.030, u.x - h.neck.x) * 1.1;
            // A checked shirt, jeans, bare hands, a beard.
            float lg = min(min(seg(u, h.hip, h.knee0).x, seg(u, h.knee0, h.foot0).x) - .0130, min(seg(u, h.hip, h.knee1).x, seg(u, h.knee1, h.foot1).x) - .0125);
            float3 shirt = float3(.80, .11, .07) * (.45 + .38 * step(.5, frac(u.x * 44 + u.y * 9)) + .38 * step(.5, frac(u.y * 48 - u.x * 9))), wear = lerp(shirt, float3(.13, .23, .50) * (.8 + .4 * n2(u * 130)), ss(.003, -.001, lg - d)), fire1 = float3(2.3, 1.05, .40) * warm * to * 1.5;
            c = lerp(c, wear * (float3(.06, .08, .13) + fire1 + day * 1.5), cut(d, W * 1.2));
            c = lerp(c, float3(.80, .52, .38) * (.04 + fire1 * .62 + day * 1.4), cut(min(length(u - h.hand), length(u - h.hand1)) - .0098, W * 1.2));
            c = lerp(c, float3(.050, .025, .018) + float3(1.25, .60, .26) * warm * to * 1.6 + day * float3(.9, .6, .45), cut(hd, W * 1.2));
            { float fc = o.x > HEARTH.x ? -1 : 1; c = lerp(c, float3(.20, .095, .040) * (.05 + fire1 * .7 + day * 1.3), cut(length((u - h.head - float2(.004 * fc, -.0125)) / float2(1, .85)) - .0150, W * 1.2)); c = lerp(c, .01, cut(length(u - h.head - float2(.0115 * fc, .0005)) - .0026, W)); }
            c = lerp(c, float3(.055, .010, .010) + float3(1.1, .16, .07) * warm * to * 1.5 + day * float3(.8, .16, .14), cut(cap, W * 1.2));
            if (guitar > .01) {
                float2 g = turn(u - float2(.040, .046), -.50);
                float bd = min(length(g / float2(1, .9)) - .030, length(g - float2(.032, 0)) - .023);
                float3 wd = float3(.10, .045, .015) + float3(1.0, .42, .10) * warm * 1.5;
                c = lerp(c, wd * .8, cut(box(g - float2(.088, 0), float2(.050, .0050)), W) * guitar);
                c = lerp(c, wd, cut(bd, W) * guitar);
                c = lerp(c, .006, cut(length(g - float2(.014, 0)) - .0085, W) * guitar);
                // Notes rise with the smoke.
                [loop] for (int n = 0; n < 4; n++) {
                    float lf = frac(t * .26 + n * .25), id = floor(t * .26 + n * .25) + n * 7;
                    float2 e = u - float2(.06 + .05 * sin(lf * 7 + n * 2) + .05 * lf, .10 + .22 * lf);
                    float no = min(length(e * float2(1, 1.25)) - .0085, seg(e, float2(.007, .002), float2(.007, .032)).x - .0022);
                    c += guitar * cut(no, W) * sin(lf * PI) * float3(1.0, .62, .25) * .75;
                }
            }
        }
    }
    // The first spark.
    float str = ss(7.2, 7.4, t) * (1 - ss(9.0, 9.4, t));
    c += str * float3(2.6, 1.4, .5) * exp(-dot(f - float2(-.05, .01), f - float2(-.05, .01)) * 5200) * step(.45, frac(t * 2.1)) * (.6 + .4 * sin(t * 71));

    // Sparks, carried up and winking out; fireflies under the trees.
    [branch] if (abs(f.x) < .6) [loop] for (int n = 0; n < 11; n++) { float2 d = p - Spark(n).xy; c += exp(-dot(d, d) * 9500) * Spark(n).z * float3(3.0, 1.1, .2); }
    [branch] if (Flies > 0) [loop] for (int n2_ = 0; n2_ < (int)Flies; n2_++) { float2 d = p - Fly(n2_).xy; float d2 = dot(d, d); [branch] if (d2 < .008) c += Fly(n2_).z * (exp(-d2 * 9000) * 1.5 + exp(-d2 * 900) * .16) * float3(.75, 1.0, .25); }
    [branch] if (crack < 2.2) [loop] for (int m = 0; m < 16; m++) { float2 d = p - Cracked(m).xy; c += exp(-dot(d, d) * 9500) * Cracked(m).z * float3(3.6, 1.5, .35); }
    // A thread of smoke from the ashes, then warm air.
    float sm = ss(104, 116, t) * (1 - ss(138, 146, t)) + .7 * during(t, 9, 16, 2);
    float2 s = f - float2(0, .03);
    [branch] if (sm > 0 && abs(s.x) < .5) c += sm * (float3(.05, .05, .065) + day * .6) * exp(-sq((s.x - .05 * sin(s.y * 9 - T * .9) * saturate(s.y * 4) - .06 * s.y) / (.010 + .09 * max(s.y, 0)))) * ss(0, .04, s.y) * ss(.75, .1, s.y) * (.4 + .9 * n2(float2(s.x * 20, s.y * 9 - T * .8)));
    c += float3(.58, .195, .038) * fl * (.25 + .75 * Fire) * (exp(-away * away * 17) * .26 + exp(-away * 4.2) * .09);
    return float4(c, 1);
}
#include "frame.hlsli"
