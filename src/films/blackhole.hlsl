// A journey to a black hole, in two and a half minutes: from far away into its orbit, past a star that is torn apart and
// the jets that follow, down into it, through, and out among other stars. Every ray of light is followed as gravity bends
// it, so the far side of the disk is seen above and below.
#define SPP 3
#define SOFT float2(.22, .08)
#include "common.hlsli"

static float t;
#define Feast K[0].y       // how bright the disk burns after its meal
#define Far K[0].z         // how far away the eye is
#define Jet K[0].w
static const float INNER = 2.7, OUTER = 9.2;
#define Spot K[1].xyz      // a star torn apart: where its remains glow in the disk, and how strongly
#define CamNow K[2]
#define Eye K[3].xyz       // the eye, and what is ahead, to the right and above for it
#define Ahead K[4].xyz
#define Right K[5].xyz
#define Above K[6].xyz
#define Lean K[7].xy       // it leans over
#define Star K[7].zw
#define Torn K[8].x        // how far the star is torn, how much of it is left, and of its thread
#define Whole K[8].y
#define Thread K[8].z
#define Probe K[9]
#define Bead(n) K[10 + (n)]

// The glowing gas at a point of the disk; `v` is where the light goes.
float4 gas(float3 p, float3 v) {
    float r = length(p.xz);
    [branch] if (r < INNER || r > OUTER) return 0;
    float a = atan2(p.z, p.x), speed = 2.6 / pow(r, 1.5);
    // Two layers of streaks, one fading while the other starts over, so that they never wind up endlessly.
    float n = 0;
    [loop] for (int i = 0; i < 2; i++) {
        float life = frac(T / 46 + i * .5), b = a + speed * (life - .5) * 46;
        float2 u = float2(cos(b), sin(b)) * (2.1 + r * .32);
        n += (.55 * n2(float2(r * 4.6 + i * 13, b * 0) + u * 1.4) + .45 * n2(float2(r * 10.5, 7 * i) + u * 3.1)) * (1 - abs(life * 2 - 1));
    }
    float heat = pow(INNER / r, 1.15);
    float thick = ss(INNER, INNER + .55, r) * ss(OUTER, OUTER - 4.2, r);
    float glow = (.20 + 1.35 * n * n) * heat;
    // A hot spot on its way round.
    float da = a + Spot.x; da -= TAU * round(da / TAU);
    glow += Spot.z * exp(-sq(da * r / 1.7) * (da < 0 ? .16 : 1) - sq((r - Spot.y) / .5)) * 1.5;
    // Gas that comes toward the eye shines brighter and bluer.
    float3 way = normalize(float3(-p.z, 0, p.x));
    float beta = .62 / sqrt(r - 1.1), dop = 1 / (1 + dot(way, v) * beta);
    float s = glow * dop * dop * dop * 2.3 * (1 + 1.1 * Feast);
    float warm = saturate(heat * dop * (.95 + .5 * Feast));
    float3 c = lerp(float3(1.0, .22, .035), float3(1.0, .56, .22), ss(.25, .60, warm));
    c = lerp(c, float3(1.0, .88, .78), ss(.55, 1.05, warm));
    return float4(c * s * thick, thick * saturate(.25 + n * .9) * .80);
}

float3 sky(float3 d) {
    // Each side of a cube around us has its own stars, so that there is no seam.
    float3 a = abs(d);
    float2 u = a.x > a.y && a.x > a.z ? d.yz / a.x + 3 * sign(d.x) : a.y > a.z ? d.xz / a.y + 9 * sign(d.y) : d.xy / a.z + 15 * sign(d.z);
    float3 c = stars(u * 14, .17, .080) * float3(.9, .95, 1.15) * 1.4 + stars(u * 23, .18, .11) * float3(1, .85, .7) * .45;
    float neb = fbm3(d * 2.1 + 5, 4), band = exp(-sq((d.y + .35 * d.x) * 2.2));
    return c + neb * neb * (band * float3(.070, .045, .125) + float3(.030, .008, .030)) * .55;
}

// Inside: what is left of the light runs past on all sides.
float3 inside(float2 p) {
    float u = (t - 117.5) / 20.5;
    p = turn(p, .5 * sin(u * 5)) - .10 * float2(sin(t * .9), cos(t * .7));
    float r = length(p) + .012, a = atan2(p.y, p.x);
    float z = .30 / r + t * (1.3 + 1.6 * u), tw = a + .55 * sin(z * .35) + .25 / r * .3;
    float2 ring = float2(cos(tw), sin(tw));
    float n = n3(float3(ring * 2.6, z * .9)) * .6 + .4 * n3(float3(ring * 7, z * 2.1)), fil = n3(float3(ring * 15, z * .55));
    float w0 = .5 + .5 * sin(z * .16 + u * 4); float3 hue = lerp(lerp(float3(.10, .16, .95), float3(.62, .08, .80), w0), float3(1.0, .42, .10), ss(.25, .6, u) * ss(1, .7, u) * (1 - w0 * .6));
    float3 c = hue * (pow(n, 4) * 1.9 + 2.2 * pow(fil, 10)) * ss(.0, .45, r) * 1.1;
    c += float3(.8, .9, 1.2) * .7 * ss(.10, .0, abs(frac(z * .25) - .5)) * ss(.55, .8, n);
    // The way out: a point, a window, a dawn.
    float g = .012 + .8 * pow(saturate((u - .30) / .70), 7);
    c += float3(1.1, 1.05, 1.0) * (1.2 * exp(-sq(r / g)) + .30 * exp(-r / (g + .05)));
    return c * ss(0, .08, u);
}
// On the other side: a young galaxy, and room to breathe.
float3 elsewhere(float2 p) {
    float u = (t - 138) / 12, z = lerp(.52, 1.0, ss(0, 1, u));
    float3 c = stars(p * 13 + 50, .26, .075) * float3(.9, .95, 1.1) * 1.2;
    float2 q = turn(p * z - float2(.05, .0), .38); q.y /= .42;
    float r = length(q), a = atan2(q.y, q.x) + t * .12;
    float arm = .5 + .5 * cos(2 * (a + log(r + .03) * 2.7)), n = fbm(q * 5 + 3, 4);
    float d = exp(-r * 2.7) * (.20 + 1.5 * pow(arm, 2.2) * (.4 + n));
    c += d * lerp(float3(1.3, .85, .50), float3(.38, .55, 1.5), ss(.05, .55, r)) * 1.5;
    c *= 1 - .55 * ss(.35, .7, pow(.5 + .5 * cos(2 * (a + log(r + .03) * 2.7) + 1.1), 5) * ss(.05, .2, r) * ss(.95, .5, r) * (.5 + n));
    c += pow(arm, 4) * exp(-r * 2.2) * (stars(q * 17 + 5, .5, .15) * float3(.6, .8, 1.5) + ss(.70, .85, n2(q * 11 + 7)) * float3(1.2, .22, .55) * .5) * ss(.1, .3, r);
    c += float3(1.4, 1.05, .70) * (1.5 * exp(-r * r * 90) + .5 * exp(-r * 9));
    return lerp(1.15, c, ss(0, .10, u)) * (1 - ss(.90, 1, u));
}

float4 paint(float2 p, float k) {
    t = K[0].x; HELD(CamNow, p)
    [branch] if (t > 117.5 && t < 138) return float4(inside(p), 1);
    [branch] if (t >= 138) return float4(elsewhere(p), 1);
    float2 flat_ = p; float far = Far;
    p = float2(Lean.x * p.x - Lean.y * p.y, Lean.y * p.x + Lean.x * p.y);
    float3 o = Eye, v = normalize(Ahead + Right * p.x + Above * p.y);

    // Straight to where space starts to bend.
    float b = dot(o, v), d2 = dot(o, o) - b * b, reach = 11.5;
    float4 c = 0;
    float3 x = o, hv = cross(o, v);
    float h2 = dot(hv, hv);
    bool gone = false;
    float close = 99;
    [branch] if (d2 < reach * reach) {
        x = o + v * max(-b - sqrt(reach * reach - d2), 0);
        [loop] for (int i = 0; i < 74; i++) {
            float r2 = dot(x, x), r = sqrt(r2);
            if (r < 1.02) { gone = true; break; }
            if (r > reach + .5 && dot(x, v) > 0) break;
            close = min(close, r);
            float dt = clamp(.13 * (r - .85), .05, .85);
            // Near the plane of the disk no step jumps over it.
            float3 a = -1.5 * h2 * x / (r2 * r2 * r);
            float3 nv = v + a * dt, nx = x + nv * dt;
            [branch] if (nx.y * x.y < 0) {
                float s = x.y / (x.y - nx.y);
                float4 g = gas(lerp(x, nx, s), normalize(nv));
                c.rgb += g.rgb * (1 - c.a);
                c.a += g.a * (1 - c.a);
                if (c.a > .97) break;
            }
            x = nx; v = nv;
        }
    }
    // The thin ring of light that went round it.
    c.rgb += float3(1.0, .70, .42) * .16 * exp(-sq((close - 1.58) / .15)) * (1 - c.a) * !gone;
    [branch] if (!gone) c.rgb += sky(normalize(v)) * (1 - c.a);
    // The star: blue and whole, then drawn out into a thread that winds itself round the hole.
    [branch] if (t > 58 && t < 80) {
        float2 e = p - Star; float l = length(e), torn = Torn;
        [branch] if (Whole > 0) c.rgb += Whole * (float3(.60, .80, 1.5) * (2.2 * ss(.052 * (1 - .6 * torn), .020, l) + .55 * exp(-l * (11 + 10 * torn))) + .8 * exp(-abs(e.y) * 90) * exp(-abs(e.x) * 7));
        [branch] if (Thread > 0 && abs(p.y) < .48) [loop] for (int n = 0; n < 26; n++) {
            float2 g = p - Bead(n).xy; float d = dot(g, g); [branch] if (d > .012) continue;
            c.rgb += Bead(n).w * exp(-d * Bead(n).z) * lerp(float3(.55, .70, 1.3), float3(1.5, .70, .28), n / 26.) * .55;
        }
    }
    // Then it throws part of its meal out along its axis.
    float jet = Jet;
    [branch] if (jet > 0) {
        float h = abs(p.y), w = .010 + .060 * h, k2 = n2(float2(h * 13 - t * 3.2, sign(p.y) * 3)) * .7 + .5 * n2(float2(p.x / w * 1.5, h * 30 - t * 7));
        c.rgb += jet * step(.14 * 17.5 / far, h) * exp(-sq(p.x / w)) * exp(-h * 1.7) * ss(.0, .25, (t - 76) * .17 - h) * (.35 + 1.0 * k2) * float3(.50, .62, 1.5) * 1.5;
        c.rgb += jet * step(.14 * 17.5 / far, h) * exp(-sq(p.x / (w * 3.2))) * exp(-h * 2.4) * float3(.22, .18, .60) * .7;
    }
    // A probe on its way, small against all that.
    [branch] if (t > 86 && t < 103) {
        float u = (t - 86) / 17; float2 q = flat_ - Probe.xy; q = turn(q, .35) / lerp(1, .22, ss(.35, 1, u));
        float d = min(box(q, float2(.016, .011)), min(box(float2(abs(q.x) - .052, q.y), float2(.026, .0085)), max(length((q - float2(0, .018)) * float2(1, 1.8)) - .020, -(q.y - .012))));
        c.rgb = lerp(c.rgb, float3(.42, .34, .30) + float3(.9, .45, .15) * ss(-.02, .03, -q.x), cut(d, W / lerp(1, .22, ss(.35, 1, u))) * ss(0, .05, u));
        c.rgb += float3(1.6, .15, .08) * exp(-dot(q - float2(0, .030), q - float2(0, .030)) * 9000) * step(.6, frac(t * 1.1)) * (1 - ss(.9, 1, u));
    }
    c.rgb *= 1 - ss(115.8, 117.5, t);
    // A breath of glow in the camera.
    if (!gone) c.rgb += float3(1.0, .38, .10) * .045 * exp(-abs(p.y) * 7) * exp(-p.x * p.x * 2.2);
    return float4(c.rgb, 1);
}
#include "frame.hlsli"
