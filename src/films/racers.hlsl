// Senna against Prost, two and a half minutes: the lights go out, along the harbour and through the tunnel, past everybody in
// the rain, a look out of the cockpit, the chicane where neither gives way, the pits, the last lap, and one step for two.
#define SPP 3
#define SOFT float2(.34, .11)
#include "common.hlsli"
#include "figures.hlsli"

static float t;
#define PARTS 9
#define Place PLACE // 0 the grid, 1 the harbour, 2 the tunnel, 3 rain, 4 the cockpit, 5 the chicane, 6 the pits, 7 dusk, 8 the podium
#define U K[0].z
#define Dark K[0].w
#define CamNow K[1]
#define Speed K[1].w
#define White K[2]
#define Red K[3]
#define Way K[4].x
#define Spin K[4].y
#define Locked K[4].z
#define Wet K[4].w
#define Other(i) K[5 + (i)]
#define Lights K[8].x
#define MATE 36
#define CREW(i) (47 + (i) * 11)
#define BITS 70
static const float G = -.33;

// One car from the side, one length long, nose to the right. `who`: 9 Senna, 8 Prost, else the colours of somebody else.
void car(inout float3 c, float2 p, float4 o, int who, float lamp) {
    float z = o.z * 2.15; float2 q = p - o.xy; [branch] if (abs(q.x) > .62 * z || q.y > .34 * z || q.y < -.08 * z) return;
    c *= 1 - .62 * exp(-sq(q.x / (.40 * z))) * exp(-sq((q.y - .004) / (.022 * z))) * step(q.y, .03 * z); q = turn(q, o.w) / z; float px = W / z, x = q.x;
    float3 a = who == 9 ? float3(.92, .92, .92) : who == 8 ? float3(.78, .018, .014) : who == 0 ? float3(.035, .12, .62) : who == 1 ? float3(.03, .42, .17) : float3(.95, .72, .04), b = who == 9 ? float3(1.05, .11, .035) : who == 8 ? float3(.78, .018, .014) : a * .85;
    // Wings first, then the body, and the wheels beside it.
    float wing = min(box(q - float2(-.455, .186), float2(.055, .0075)), min(box(q - float2(-.455, .158), float2(.050, .005)), box(q - float2(-.470, .135), float2(.050, .055)) + .0)), fw = min(box(q - float2(.465, .036), float2(.060, .005)), box(q - float2(.470, .046), float2(.046, .019)));
    c = lerp(c, Line, cut(min(wing, fw) - .006, px)); c = lerp(c, lit(x < 0 ? b : a, normalize(float3(-.2, .5, .8))), cut(min(wing, fw), px));
    float top = x > .055 ? lerp(.128, .058, ss(.05, .47, x)) : x > -.050 ? .128 - .020 * ss(.055, .0, x) : lerp(.100, .212, ss(-.42, -.075, x)) * (x < -.075 ? 1 : 1), low = .030 + .012 * ss(.30, .48, x);
    float d = max(max(q.y - top, low - q.y), max(x - .485, -x - .415)); d = min(d, max(box(q - float2(-.14, .066), float2(.20, .036)) - .006, -9)); float cut_ = length((q - float2(.018, .140)) * float2(1, 1.25)) - .040; 
    c = lerp(c, Line, cut(max(d, -cut_) - .006, px)); float v = saturate((q.y - low) / max(top - low, .01)); float3 n = normalize(float3(.25 * (x - .1), v * 1.5 - .55, .75)), paint_ = who == 9 ? (q.y < .058 + .11 * ss(.33, -.30, x) ? b : a) : a; if (who != 9) paint_ = lerp(paint_, who == 8 ? float3(.02, .02, .024) : .85, step(abs(q.y - .052 - .02 * x), .006)); paint_ = lerp(paint_, .015, step(abs(x + .065), .010) * step(.15, q.y));
    c = lerp(c, lit(paint_, n) + (Key + Rim) * .22 * ss(.72, .92, v) * ss(1.02, .95, v), cut(max(d, -cut_), px));
    [loop] for (int i = 0; i < 2; i++) {
        float2 w = q - float2(i ? .300 : -.300, i ? .070 : .083); float R = i ? .070 : .083, r = length(w); [branch] if (r > R + .02) continue; float an = atan2(w.y, w.x) + (Locked > .5 ? 0 : Spin), fast = ss(1, 3.5, Speed) * (1 - Locked);
        float3 tyre = float3(.020, .020, .024) + .050 * exp(-sq((atan2(w.y, w.x) - 2.0) * 1.7)) + .30 * ss(.006, .0, abs(r - R * .80)) * lerp(step(.55, frac(an / TAU * 4)), .3, fast); float3 rim = float3(.48, .48, .50) * lerp(.45 + .75 * step(.35, frac(an / TAU * 6)), .75, fast) * (.5 + .7 * ss(-.04, .05, w.y)); rim = lerp(rim, .03, ss(R * .16, R * .10, r));
        c = lerp(c, Line, cut(r - R - .005, px)); c = lerp(c, lerp(tyre * (Fill + Key) * 1.3, rim * (Fill + Key * .8), cut(r - R * .58, px)), cut(r - R, px));
    }
    // A number, and the one who drives.
    float2 g = (q - float2(.235, .078)) / .016; if (abs(g.x) < 2 && abs(g.y) < 2) { float2 s = abs(g); float nb = who == 9 ? min(seg(g, float2(0, -1), float2(0, 1)).x, seg(g, float2(-.5, .6), float2(0, 1)).x) : min(abs(length(g - float2(0, .45)) - .45), abs(length(g + float2(0, .5)) - .5)); c = lerp(c, who == 9 ? float3(.9, .05, .03) : .9, cut(nb - .17, px / .016) * (who >= 8)); }
    float2 h = (q - float2(.016, .162)) / .037; float r = length(h * float2(.95, 1)); float3 hel = who == 9 ? (abs(h.y + .06) < .13 ? float3(.02, .30, .10) : abs(h.y + .34) < .13 ? float3(.02, .10, .45) : float3(1.05, .78, .03)) : who == 8 ? (h.y > .45 ? float3(.82, .82, .84) : h.y > .05 ? float3(.03, .09, .42) : h.y > -.25 ? float3(.80, .04, .04) : float3(.82, .82, .84)) : 1 - a * .6; c = lerp(c, Line, cut(r - 1.15, px / .037)); c = lerp(c, lit(hel, bulge(h * .95)), cut(r - 1, px / .037)); c = lerp(c, float3(.03, .035, .05) + .35 * Key * ss(.12, .0, abs(h.x - .55 - h.y * .5)), cut(max(abs(h.y - .13) - .20, max(.20 - h.x, r - .99)), px / .037));
    c += lamp * float3(2.0, .08, .04) * (exp(-dot(q - float2(-.49, .09), q - float2(-.49, .09)) * 9000) + .28 * exp(-length(q - float2(-.49, .09)) * 20));
}
// Water thrown up behind a wheel.
void spray(inout float3 c, float2 p, float2 o, float z, float much) { float2 q = (p - o) / z; [branch] if (much <= 0 || q.x > .15 || q.x < -3.2 || q.y > 1.6) return; float u = -q.x, n = fbm(float2(q.x * 2.3 + T * 7, q.y * 3.4 - T * .7), 4), h = .12 + .42 * pow(max(u + .1, .001), .6); c = lerp(c, float3(.50, .55, .62) * (.75 + .5 * n), ss(h, h * .15, q.y + .25 * (n - .5)) * ss(-.15, .25, u) * ss(3.2, .6, u) * saturate(n * 1.9 - .15) * much * .9); }

// The road, and what runs along its two edges.
float3 tarmac(float2 p, float top, float3 sun, float3 air_) {
    float d = top - p.y, far = .30 / (d + .17); float2 g = float2((p.x + Way) * 1.0 + 0, d); float n = n2(float2(g.x * 9 * far * .8 + Way * 0, d * 90)) * .5 + .5 * n1(d * 130);
    float fast = ss(1, 4, Speed), streak = lerp(n2(float2(g.x * 26, d * 120)), n2(float2(g.x * 1.7, d * 120)), fast); float3 c = float3(.090, .092, .10) * (.60 + .55 * streak) * (air_ * 1.1 + sun * .75);
    c = lerp(c, .58 * (air_ + sun * .7), ss(.008, .005, abs(d - .035)) * .8 + ss(.006, .004, abs(d - .115)) * step(.45, frac(g.x * .8)) * .8); float kerb = step(.5, frac(g.x * 2.3)); c = lerp(c, lerp(lerp(float3(.75, .04, .03), .82, kerb), float3(.78, .40, .38), fast * .55) * (air_ * .8 + sun * .7), cut(.155 - d, W * 1.5) * cut(d - .176, W * 1.5)); return c;
}
// People, one by one while it stands, drawn out into lines by the speed.
float3 crowd(float2 b, float lamp) {
    float2 g = float2(b.x * 38, b.y * 40); g.x += .5 * fmod(floor(g.y), 2); float2 id = floor(g), e = g - id - .5; float h = h21(id + 3), fast = ss(1, 3.5, Speed); e.y += .14 * sin(T * 8 + h * 20);
    float3 one = folk(float2(b.x * 32, b.y * 30), 5, .25, float3(.60, .085, .060), float3(.62, .58, .46), .55) * 1.1; float s = n2(float2(b.x * 1.6, id.y * 7.7)); float3 many = (.21 + .07 * cos(TAU * (float3(0, .33, .67) + s * 2))) * (.45 + .8 * s);
    return lamp * lerp(one, many, fast * .88) * .8;
}
float3 place(float2 p) {
    float3 c, sun = float3(1.0, .92, .78), air_ = float3(.26, .31, .38); float2 b = beyond(4); b.x += Way * .035; float top = G + .125;
    if (Place == 2) {
        // The tunnel: lamps that run over everything, and the sea flickering between the pillars.
        float fl = frac(p.x * .55 + Way * .55), on = exp(-sq((fl - .5) * 5)); c = float3(.055, .046, .038) * (.7 + .5 * n2(float2((p.x + Way) * 1.2, p.y * 24))); c += float3(1.0, .55, .20) * on * (.10 + .30 * ss(.10, .42, p.y)); float2 l = float2(fl - .5, p.y - .40); c += float3(1.8, 1.15, .50) * 1.4 * ss(.02, .0, max(abs(l.x) - .13, abs(l.y) - .014));
        float w = frac((p.x + Way) * .42), open = max(abs(w - .5) - .36, abs(p.y + .035) - .105); float3 sea = lerp(float3(.06, .25, .42), float3(.46, .58, .68), ss(-.10, .05, p.y)) + 1.2 * step(.80, n2(float2(b.x * 60, p.y * 90 + T))) * step(p.y, -.05); c = lerp(c, sea, cut(open * .8, W * 2)); c = lerp(c, .5 * float3(.9, .5, .2), cut(abs(p.y + .165) - .012, W)); sun = float3(.95, .52, .20) * (.25 + 1.1 * on); air_ = float3(.11, .10, .10);
        return lerp(c, tarmac(p, top, sun, air_), cut(p.y - top, W * 1.5));
    }
    if (Place == 1) {
        // The harbour, houses up the hill, yachts that sway.
        c = lerp(float3(.50, .66, .78), float3(.065, .23, .54), ss(-.1, .5, b.y)); float2 v = beyond(3); v.x += Way * .05; float hill = .09 + .15 * n1(v.x * 1.3 + 2) + .05 * n1(v.x * 4); float3 rock = lerp(float3(.20, .30, .17), float3(.42, .38, .32), n2(v * 9)); c = lerp(c, rock * (air_ + sun * .6), cut(v.y - hill - .05, W * 2));
        [loop] for (int i = 0; i < 2; i++) { float x = v.x * (6 - 1.3 * i) + i * 4.4, n = floor(x), u = frac(x), h = (i ? .02 : .11) + .15 * h11(n * 1.9 + i * 7); float2 w = float2(frac(u * 4), frac(v.y * 27)); float3 wall = lerp(lerp(float3(.92, .70, .50), float3(.94, .88, .76), h11(n + 3)), float3(.86, .52, .42), step(.78, h11(n + 8))); wall *= (air_ * .9 + sun * (.35 + .45 * ss(.1, .9, u))) * (1 - .55 * step(abs(w.x - .5), .22) * step(abs(w.y - .5), .26)); wall = lerp(wall, float3(.62, .26, .15) * (air_ + sun * .6), step(h - .016, v.y)); c = lerp(c, wall, cut(v.y - h, W * 1.5)); }
        float2 s = beyond(2.2); s.x += Way * .09; float3 sea = lerp(float3(.020, .22, .40), float3(.10, .42, .55), ss(-.18, -.05, s.y)) + .9 * ss(.80, .97, n2(float2(s.x * 42, s.y * 150 + T * 1.6))); c = lerp(c, sea, cut(s.y + .035, W * 2));
        float x2 = s.x * 1.5, n2_ = floor(x2); float2 y = float2((frac(x2) - .5) / 1.5, s.y + .055 - .004 * sin(T * 1.2 + n2_ * 2)); float yacht = min(max(abs(y.y) - .024, abs(y.x) - .20 - .5 * y.y), min(max(abs(y.y - .040) - .018, abs(y.x + .02) - .12), min(max(abs(y.y - .068) - .012, abs(y.x + .03) - .07), box(y - float2(-.03, .11), float2(.0035, .05))))); float3 hull = lerp(float3(.94, .95, .97), .06, step(abs(y.y - .038), .006) * step(.25, frac(y.x * 42))) * (air_ + sun * .7); c = lerp(c, hull, cut(yacht, W * 1.5));
        // Palms, and the rail right beside them.
        float2 m = p; m.x += Way * .55; float k = floor(m.x / .95); float2 q = float2(m.x - (k + .5) * .95, m.y - top); float tr = max(abs(q.x - .02 * sin(q.y * 7)) - .0095, max(-q.y, q.y - .36)); [loop] for (int f = 0; f < 6; f++) { float a = .35 + f * .50; float2 e = q - float2(.01, .36), di = float2(cos(a), sin(a)); float l = dot(e, di); tr = min(tr, max(abs(dot(e, float2(-di.y, di.x)) + 1.9 * l * l * (di.x > 0 ? 1 : -1)) - .017 * (1 - l / .17), max(-l, l - .17))); } c = lerp(c, float3(.045, .11, .035) * (air_ + sun), cut(tr, W));
        float r = p.y - top; c = lerp(c, lerp(float3(.72, .74, .76), float3(.74, .05, .04), step(.5, frac(m.x * 2))) * (air_ + sun * .6) * (.75 + .35 * sin(r * 260)), cut(abs(r - .034) - .030, W));
    } else if (Place == 3) {
        sun = float3(.24, .26, .30); air_ = float3(.20, .22, .26); c = lerp(float3(.30, .33, .38), float3(.10, .115, .145), ss(-.1, .5, b.y)) * (.8 + .5 * fbm(float2(b.x * 1.6 + T * .05, b.y * 4), 3));
        [loop] for (int i = 0; i < 3; i++) { float2 v = beyond(3.4 - .8 * i); v.x += Way * (.05 + .05 * i); float h = -.02 - .035 * i + .15 * n1(v.x * 3 + i * 7) + .05 * n1(v.x * 13); c = lerp(c, lerp(float3(.040, .070, .060), float3(.25, .28, .32), .72 - .22 * i), cut(v.y - h, W * 3)); }
        c = lerp(c, lerp(float3(.035, .09, .30), .55, step(.5, frac((p.x + Way * .55) * .8))) * .55, cut(abs(p.y - top - .030) - .026, W));
    } else if (Place == 8) {
        c = lerp(float3(.50, .62, .72), float3(.075, .24, .52), ss(-.2, .5, b.y)); float2 v = p; float w = max(abs(v.x) - .78, abs(v.y - .12) - .33); float2 g = floor(float2(v.x * 5.5, v.y * 9)), e = frac(float2(v.x * 5.5, v.y * 9)) - .5; float3 wall = float3(.022, .045, .19) * (.8 + .5 * ss(.5, -.3, length(v - float2(0, .15)))); wall = lerp(wall, lerp(float3(.72, .75, .82), float3(.75, .10, .06), step(.6, h21(g + 7))), step(abs(e.y), .13) * step(abs(e.x), .34) * step(.5, frac((g.x + g.y) * .5)) * .75); c = lerp(c, wall * .62 * (air_ + sun * .7), cut(w, W));
        c = lerp(c, crowd(p, 1.1), cut(p.y - .06 - .03 * n1(p.x * 30), W) * step(.80, abs(p.x))); c = lerp(c, lerp(float3(.72, .74, .76), float3(.75, .06, .05), step(.5, frac(p.x * 2.2))) * (air_ + sun * .6), cut(abs(p.y + .285) - .030, W) * step(.80, abs(p.x))); float3 f = float3(.84, .85, .87); [loop] for (int i = 0; i < 3; i++) { float2 o = i == 0 ? float2(-.02, .22) : i == 1 ? float2(-.35, .12) : float2(.34, .07); float wd = i == 0 ? .165 : .165; float s = max(abs(p.x - o.x) - wd, p.y - G - o.y); float3 col = (i == 0 ? float3(.95, .70, .14) : f) * (air_ + sun * .72) * (.85 + .2 * ss(-.1, .0, p.y - G - o.y)); float2 n = (p - float2(o.x, G + o.y - .065)) / .030; float nb = i == 0 ? min(seg(n, float2(0, -1), float2(0, 1)).x, seg(n, float2(-.45, .6), float2(0, 1)).x) : i == 1 ? min(abs(length(n - float2(0, .45)) - .5) + 9 * step(n.y, .3) * step(n.x, 0), min(seg(n, float2(.45, .25), float2(-.5, -1)).x, seg(n, float2(-.5, -1), float2(.5, -1)).x)) : min(abs(length(n - float2(0, .48)) - .46) + 9 * step(n.x, -.1), abs(length(n + float2(0, .5)) - .5) + 9 * step(n.x, -.1)); col = lerp(col, .04, cut(nb - .16, W / .030)); c = lerp(c, col, cut(s, W)); }
        return c;
    } else if (Place == 6) {
        // The garages: light, tools, stacks of tyres, people with a board.
        float2 v = p; v.x += Way * .55; float n = floor(v.x / 1.1), u = v.x - (n + .5) * 1.1; c = float3(.62, .64, .66) * .45; float in_ = max(abs(u) - .46, abs(p.y + .03) - .20); float3 box_ = lerp(float3(.50, .53, .56), float3(.20, .22, .25), ss(.10, .46, abs(u))) * (.7 + .25 * ss(-.2, .15, p.y)); box_ = lerp(box_, float3(1.05, .11, .035) * .7, step(abs(p.y - .05), .018)); box_ += .9 * step(abs(frac(u * 4) - .5), .32) * step(abs(p.y - .155), .008); float2 ty = float2(abs(u) - .33, p.y - top); float st = max(abs(ty.x) - .070, max(-ty.y, ty.y - .17)); box_ = lerp(box_, float3(.030, .030, .034) * (.6 + 1.2 * step(.3, frac(ty.y * 23))), cut(st, W)); c = lerp(c, box_, cut(in_, W * 1.5));
        c = lerp(c, lerp(float3(.90, .90, .92), float3(1.0, .11, .035), step(.5, frac((v.x + p.y) * 3))) * .62, cut(abs(p.y - .225) - .038, W)); c = lerp(c, crowd(p + float2(Way * .5, 0), .8), cut(.28 - p.y, W)); sun = float3(.75, .74, .72); air_ = float3(.27, .28, .30);
    } else {
        // Trees, a stand full of people, and far off a great wheel.
        bool dusk = Place == 7; if (dusk) { sun = float3(1.15, .56, .25); air_ = float3(.21, .16, .22); } c = dusk ? lerp(lerp(float3(1.15, .46, .13), float3(.46, .16, .22), ss(-.05, .22, b.y)), float3(.060, .060, .18), ss(.15, .55, b.y)) : lerp(float3(.58, .70, .78), float3(.090, .28, .58), ss(-.1, .5, b.y));
        if (dusk) { float2 s = beyond(5) - float2(.30, .05); c += float3(1.5, .75, .28) * (.40 * exp(-length(s) * 3.5) + 2 * cut(length(s) - .085, W * 2)); } float cl = fbm(float2(b.x * 1.3 + 2, b.y * 5), 3); c = lerp(c, dusk ? float3(.75, .28, .18) : .88, ss(.52, .80, cl) * .55);
        float2 w = beyond(3.6) - float2(.42 - Way * .02 + (Place == 5 ? .3 : 0), .13); float r = length(w), a = atan2(w.y, w.x) + T * .10; float wh = min(abs(r - .215) - .0055, min(abs(r - .185) - .003, max(abs(frac(a / TAU * 12) - .5) / 12 * TAU * r - .0025, r - .215))); float cab = length(float2(r - .232, (frac(a / TAU * 12 + .5) - .5) / 12 * TAU * r)) - .014; wh = min(wh, max(abs(w.x) - .012 - .25 * max(-w.y, 0), max(w.y, -w.y - .4))); if (Place != 7 || true) { c = lerp(c, lerp(float3(.80, .82, .85), float3(.85, .2, .12), step(.5, frac(a / TAU * 6))) * (air_ + sun * .6), cut(min(wh, cab), W * 1.3)); }
        [loop] for (int i = 0; i < 2; i++) { float2 v = beyond(2.8 - .9 * i); v.x += Way * (.06 + .08 * i); float h = -.03 - .05 * i + .11 * n1(v.x * 4 + i * 7) + .04 * n1(v.x * 19); c = lerp(c, lerp(float3(.050, .14, .045), float3(.090, .20, .055), n2(v * 40)) * (air_ + sun * .7), cut(v.y - h, W * 2)); }
        float2 v = p; v.x += Way * .42; float n = floor(v.x / 2.6), u = v.x - (n + .5) * 2.6; float st = max(abs(u) - 1.0, max(top + .05 - p.y, p.y - .165)); if (Place != 5) { float3 s = crowd(v, dusk ? .75 : 1.15); s = lerp(s, float3(.30, .32, .36) * (air_ + sun * .5), step(.92, frac(u * 2.2))); c = lerp(c, s, cut(st, W)); c = lerp(c, lerp(.85, float3(.75, .05, .04), step(.5, frac(u * 3))) * (air_ + sun * .7), cut(max(abs(u) - 1.06, abs(p.y - .180 - .012 * u) - .016), W)); }
        else { float2 q = float2(p.x + Way * .55, p.y - top); float ty = length(float2(frac(q.x * 9) - .5, (q.y - .05) * 9 * .8)) ; c = lerp(c, lerp(float3(.030, .030, .034), lerp(float3(.75, .05, .04), .8, step(.5, frac(q.x * 2.2))), step(.055, q.y)) * (air_ + sun * .7) * (.7 + .4 * step(.28, abs(frac(q.x * 9) - .5))), cut(abs(q.y - .045) - .042, W)); }
        c = lerp(c, lerp(float3(.03, .08, .34), .80, step(.5, frac((p.x + Way * .55) * .7))) * (air_ + sun * .6), cut(abs(p.y - top - .026) - .022, W) * (Place != 5));
    }
    c = lerp(c, tarmac(p, top, sun, air_), cut(p.y - top, W * 1.5));
    if (Place == 5) { float s = ss(.10, .5, p.x - .30 + .8 * (top - p.y)) * ss(G + .135, G + .11, p.y) * ss(4.4, 6.0, U); c = lerp(c, lerp(float3(.62, .54, .40), float3(.80, .72, .56), n2(p * 90)) * (air_ + sun * .55), s * .9); }
    if (Place == 3) { float d = top - p.y; c = lerp(c, c * .55 + float3(.30, .34, .40) * ss(.35, .75, n2(float2((p.x + Way) * 2.0, d * 46))) * .55, step(0, d)); }
    // The lights over the grid.
    if (Place == 0 && t < 12.5) { float2 q = p - float2(-.0 - Way * .55, .30); c = lerp(c, float3(.035, .038, .045), cut(min(box(q, float2(.36, .050)), min(box(q - float2(-.42, -.24), float2(.010, .30)), min(box(q - float2(.42, -.24), float2(.010, .30)), box(q, float2(.43, .010))))), W)); [loop] for (int i = 0; i < 5; i++) { float l = length(q - float2(-.26 + .13 * i, 0)), on = step(i + .5, Lights); c = lerp(c, lerp(float3(.07, .012, .012), float3(2.6, .14, .08), on), cut(l - .034, W)); c += on * float3(1.5, .07, .04) * .34 * exp(-max(l - .03, 0) * 16); } }
    // The flag at the end of it all.
    if (Place == 7 && U > 13.5) { float u = ss(13.5, 14.6, U); float2 q = p - float2(lerp(1.3, .46, u) + .03 * sin(T * 5), .02 + .05 * sin(T * 2.3)); q = turn(q, .28 * sin(T * 4.6)); q.y += .022 * sin(q.x * 13 - T * 11) * ss(0, .3, abs(q.x)); float f = box(q - float2(-.17, .13), float2(.17, .115)); float2 g = floor(q * float2(17.6, 17.6)); c = lerp(c, lerp(.030, .92, frac((g.x + g.y) * .5) * 2) * (air_ + sun * .7) * (.8 + .35 * cos(q.x * 13 - T * 11)), cut(f, W)); c = lerp(c, .5 * (air_ + sun), cut(seg(q, float2(.005, .25), float2(.02, -.20)).x - .006, W)); }
    return c;
}
// Out of the cockpit: the road comes toward us, hands turn the wheel, drops run over the visor, the mirrors show who follows.
float3 cockpit(float2 p) {
    float bend = .9 * sin(U * .62) + .35 * sin(U * 1.43 + 1), roll = -.10 * bend; float2 q = turn(p - float2(0, .07), roll), b = q; float way_ = U * 9.5; float d = -b.y; float3 c = lerp(float3(.36, .39, .44), float3(.13, .15, .19), ss(.0, .42, b.y));
    float hill = .05 + .07 * n1((b.x + bend * 1.2 + U * .05) * 3) + .03 * n1((b.x + bend * 1.2) * 15); c = lerp(c, lerp(float3(.05, .085, .07), float3(.28, .31, .35), .55), cut(b.y - hill, W * 3));
    [branch] if (d > 0) { float z = .16 / (d + .012), x = b.x / (d + .012) * .16 * 1.0 - bend * z * z * .050; float a = abs(x); float st = frac(z * 1.6 + way_ * .5); float3 gr = float3(.085, .15, .070) * (.6 + .6 * n2(float2(x * 9, z * 3 + way_))) + .03, rd = float3(.115, .12, .135) * (.6 + .6 * n2(float2(x * 30, z * 1.2 + way_ * .8))) + float3(.28, .31, .36) * .55 * ss(.4, .8, n2(float2(x * 5, z * .7 + way_ * .3))); float3 k = lerp(float3(.70, .05, .04), .80, step(.5, st)); c = lerp(gr, rd, cut(a - .30, W * z * 6)); c = lerp(c, k, cut(abs(a - .315) - .020, W * z * 6)); c = lerp(c, .55, cut(abs(x) - .006, W * z * 6) * step(.55, st) * .8); c = lerp(c, float3(.33, .36, .41), ss(.4, 2.6, z)); }
    // Somebody ahead, in a cloud of his own.
    float near_ = lerp(.05, .17, ss(0, 10, U)); float2 o = float2(bend * .16, -.012 - near_ * .42), e = (b - o) / near_; float body = min(box(e - float2(0, .10), float2(.42, .16)) - .06, min(box(e - float2(0, .46), float2(.56, .07)), box(float2(abs(e.x) - .72, e.y + .02), float2(.17, .22)) - .05)); float n = fbm(float2(e.x * 1.7, e.y * 1.7 - T * 3), 3); c = lerp(c, float3(.55, .59, .65), ss(2.6, .2, length(e * float2(.7, 1) - float2(0, .8))) * saturate(n * 1.8 - .1) * .8); c = lerp(c, e.y > .35 || abs(e.x) < .5 ? float3(.42, .030, .030) : .035, cut(body, W / near_)); c += float3(2.2, .10, .05) * step(.5, frac(T * 2.2)) * (1.2 * ss(.10, .05, length(e - float2(0, .14))) + .5 * exp(-length(e - float2(0, .14)) * 3));
    // Drops, driven upward by the wind.
    [loop] for (int l = 0; l < 2; l++) { float2 g = float2(p.x * (9 + 5 * l) + .25 * sin(p.y * 9 + l), p.y * (3.1 + l) - T * (1.9 + 1.1 * l) * (.6 + .8 * h11(floor(p.x * (9 + 5 * l)) + l * 7))), id = floor(g), v = g - id - .2 - .6 * h22(id + l * 9); float r = length(v * float2(1, .42)); c = lerp(c, c * 1.35 + .10, ss(.16, .10, r) * step(.45, h21(id + l))); c += .35 * ss(.06, .0, length(v * float2(1, .5) - float2(-.04, .03))) * step(.45, h21(id + l)); }
    // Nose, mirrors, wheel and gloves.
    float2 m = float2(abs(p.x) - .60, p.y + .13); float mi = box(m, float2(.105, .042)) - .018; float3 refl = lerp(float3(.11, .12, .14), float3(.33, .36, .41), ss(-.03, .02, m.y)); float2 f = (m - float2(-.01 + .03 * sin(U * .9), -.004)) / .030; refl = lerp(refl, float3(.70, .03, .03), cut(min(box(f, float2(.55, .25)), box(f - float2(0, .55), float2(.75, .12))), .2) * step(0, p.x)); c = lerp(c, float3(.85, .85, .86) * .5, cut(mi - .012, W)); c = lerp(c, refl, cut(mi, W));
    float cw = p.y + .335 - .10 * exp(-sq(p.x * 3.4)) + .22 * p.x * p.x; c = lerp(c, lerp(float3(.72, .74, .77), float3(.85, .09, .035), step(.10, abs(p.x))) * .55 * (.7 + .5 * ss(-.14, .0, cw)), cut(cw, W));
    float2 s = turn(p - float2(0, -.47), bend * .75); float r = length(s * float2(.92, 1)), wh = min(abs(r - .205) - .021, max(abs(s.y - .02) - .030, abs(s.x) - .19)); wh = min(wh, r - .062); c = lerp(c, Line, cut(wh - .008, W)); c = lerp(c, lit(float3(.040, .040, .048), normalize(float3(s * 1.5, .7))), cut(wh, W)); c = lerp(c, lit(float3(1.0, .78, .05), float3(0, .2, .98)), cut(r - .030, W)); [loop] for (int h = 0; h < 2; h++) { float2 g = s - float2(h ? .195 : -.195, .050); float gl = length(g * float2(1, .72)) - .052; [loop] for (int i = 0; i < 3; i++) gl = min(gl, seg(g, float2(0, .03 - .032 * i), float2(h ? -.045 : .045, .035 - .032 * i)).x - .016); c = lerp(c, Line, cut(gl - .008, W)); c = lerp(c, lit(float3(.78, .10, .05), normalize(float3(g * 9, .6))), cut(gl, W)); }
    return c * (1 - .5 * ss(.30, .55, length(p * float2(.42, 1)) * ss(0, .1, p.y))); // the edge of the visor
}
void driver(inout float3 c, float2 p, int f, int who) {
    [branch] if (!near_by(p, f)) return;
    Wear w; float3 suit = who == 9 || who == 3 ? float3(1.0, .10, .035) : who == 8 ? float3(.80, .025, .020) : float3(.05, .12, .55); w.chest = suit; w.belt = .85; w.sleeve = suit; w.arm = who == 9 ? .88 : suit; w.hand = who == 3 ? float3(.07, .07, .08) : float3(.90, .60, .44); w.glove = .86; w.thigh = suit; w.shin = suit; w.foot = float3(.04, .04, .05); w.boot = .82; w.stout = 1; float3 tone = who == 9 ? float3(.050, .030, .020) : who == 8 ? float3(.12, .065, .035) : float3(.30, .18, .07);
    arm(c, p, f, w, true); leg(c, p, f, w, true); leg(c, p, f, w, false); torso(c, p, f, w); float2 q = heading(p, f); float px = headpx(f), k = Seen(f);
    if (who == 3) { float r = length(q) - 1.12; c = lerp(c, Line, cut(r - .09, px) * k); c = lerp(c, lit(.85, bulge(float2(q.x * Face(f), q.y) * .85)), cut(r, px) * k); c = lerp(c, .03, cut(max(abs(q.y - .05) - .25, .1 - q.x + max(r, 0) * 9), px) * k * step(r, 0)); }
    else { skull(c, p, f, w.hand, tone, -.03, .9); float h = max(length((q - float2(-.08, .10)) * float2(.95, .90)) - 1.10, max(-(length((q - float2(.62, -.36)) * float2(1, .92)) - .98), -q.y - .55)); h += .05 * sin(atan2(q.y, q.x) * (who == 8 ? 23 : 9)); c = lerp(c, Line, cut(h - Pen / .112, px) * k * step(-.5, q.y)); c = lerp(c, lit(tone, normalize(float3(q.x * .6 * Face(f), q.y * .7, .6))) + tone * .6, cut(h, px) * k); if (who == 9) { float cp = max(length((q - float2(-.02, .30)) * float2(.92, 1.0)) - 1.04, .46 - q.y); cp = min(cp, box(q - float2(1.10, .52), float2(.42, .06)) - .03); c = lerp(c, lit(float3(.03, .10, .42), normalize(float3(q.x * .5 * Face(f), .6, .6))), cut(cp, px) * k); } }
    arm(c, p, f, w, false);
}

float4 paint(float2 p, float k) {
    t = K[0].x; HELD(CamNow, p)
    float3 c; KeyFrom = float3(-.35, .70, .62); RimFrom = float2(.7, .7); Key = float3(.92, .86, .74); Fill = float3(.20, .23, .28); Rim = float3(.5, .6, .8) * .5; Pen = .011;
    if (Place == 4) { c = cockpit(Screen); c *= 1 - Dark; return float4(c, 1); }
    c = place(p);
    if (Place == 2) { float on = exp(-sq((frac(p.x * .55 + Way * .55) - .5) * 5)); Key = float3(1.0, .58, .25) * (.25 + 1.2 * on); Fill = float3(.090, .080, .085); } else if (Place == 3) { Key = float3(.38, .41, .47); Fill = float3(.19, .21, .25); } else if (Place == 7) { Key = float3(1.0, .52, .27); Fill = float3(.17, .14, .20); KeyFrom = float3(.55, .45, .70); Rim = float3(1.3, .6, .2) * .8; }
    if (Place < 8) {
        float w3 = Place == 3; [loop] for (int i = 2; i >= 0; i--) { spray(c, p, Other(i).xy - float2(.25, 0), .36, w3); car(c, p, Other(i), i, w3 * step(.5, frac(T * 2 + i * .3))); }
        spray(c, p, Red.xy - float2(.25, 0), .36, w3); car(c, p, Red, 8, w3 * step(.5, frac(T * 2.1)));
        if (Place == 6) [loop] for (int j = 0; j < 2; j++) driver(c, p, CREW(j), 3);
        spray(c, p, White.xy - float2(.27, 0), .40, w3 * .9); car(c, p, White, 9, w3 * step(.5, frac(T * 1.9)));
        if (Place == 5) [loop] for (int j = 0; j < 2; j++) driver(c, p, CREW(j), 3);
        // Smoke of locked wheels; seconds over the pit crew.
        if (Place == 5 && U > 4.6 && U < 11) [loop] for (int i = 0; i < 6; i++) { float u = U - 5.0 - .28 * i; if (u < 0 || u > 2.6) continue; float2 o = float2((i & 1 ? Red.x : White.x) - .10 - .30 * u - .1 * h11(i), G + .05 + .07 * u); float2 e = (p - o) / (.05 + .09 * u); float d = dot(e, e), n = fbm(e * 1.4 + i * 3, 3); c = lerp(c, .62, ss(1.1, .1, d * (1.7 - 1.5 * n)) * ss(2.6, .6, u) * .65); }
        if (Place == 6 && U > 3 && U < 9.6) { float s = min(U - 3.2, 5.2); float2 q = (p - float2(0, .31)) / .036; float bd = box(q, float2(4.6, 1.75)) - .2; c = lerp(c, .015, cut(bd, W / .036) * .9); static const int ON[10] = { 119, 36, 93, 109, 46, 107, 123, 37, 127, 111 }; float d = 9; [loop] for (int i = 0; i < 2; i++) { int on = ON[(int)(i ? frac(s) * 10 : s) % 10]; float2 e = q - float2(i ? 1.5 : -1.3, 0); if (on & 1) d = min(d, seg(e, float2(-.5, 1), float2(.5, 1)).x); if (on & 2) d = min(d, seg(e, float2(-.6, .9), float2(-.6, .1)).x); if (on & 4) d = min(d, seg(e, float2(.6, .9), float2(.6, .1)).x); if (on & 8) d = min(d, seg(e, float2(-.5, 0), float2(.5, 0)).x); if (on & 16) d = min(d, seg(e, float2(-.6, -.1), float2(-.6, -.9)).x); if (on & 32) d = min(d, seg(e, float2(.6, -.1), float2(.6, -.9)).x); if (on & 64) d = min(d, seg(e, float2(-.5, -1), float2(.5, -1)).x); } d = min(d, length(q - float2(.1, -1)) - .05); c += float3(1.8, .85, .12) * (ss(.24, .10, d) + .12 * exp(-max(d, 0) * 4)); }
    } else { driver(c, p, MATE, 0); driver(c, p, 25, 8); driver(c, p, 14, 9); }
    int2 w = those(BITS, p.x);
    [loop] for (int n = w.x; n < w.y; n++) { float2 e = p - K[n].xy; float r = K[n].z, h = K[n].w; if (h < 1) c = lerp(c, float3(.55, .46, .34) * (.5 + h), cut(length(e) - r, W)); else if (h < 2) { e.x *= .35; c += float3(3.0, 1.5, .45) * exp(-dot(e, e) / max(r * r, 1e-7)) * step(.0004, r); } else if (h < 3) c = lerp(c, .95, cut(length(e) - r, W) * .8 * step(.001, r)); else { float s0 = T * 4 + h * 37; e = turn(e, s0 * .6); e.y /= .2 + .8 * abs(cos(s0)); c = lerp(c, (h11(h * 91) < .34 ? float3(.95, .75, .05) : h11(h * 91) < .67 ? float3(.05, .45, .15) : float3(.05, .15, .60)) * (.5 + .6 * abs(cos(s0))), cut(box(e, float2(r, r * .62)), W)); } }
    if (Place == 3) c += rain(p, -.55) * float3(.20, .22, .26);
    c *= 1 - Dark; return float4(c, 1);
}
#include "frame.hlsli"
