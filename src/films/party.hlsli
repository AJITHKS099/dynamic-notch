// What many festive films need.
float3 hue(float h) { return .5 + .5 * cos(TAU * (h + float3(0, .33, .67))); }
// A firework: where it bursts, its age (below 0 it still rises), and its number, which says what kind it is.
float3 rocket(float2 p, float4 b, float3 col) {
    float u = b.z; [branch] if (u > 2.9) return 0;
    [branch] if (u < 0) { float v = 1 + u / .9; float2 o = float2(b.x + .02 * sin(u * 9 + b.w), lerp(-.55, b.y, 1 - sq(1 - v))), e = p - o; return v < 0 ? 0 : float3(1.6, 1.0, .5) * (exp(-dot(e * float2(1, .30), e * float2(1, .30)) * 9000 * (e.y > 0 ? 9 : 1)) * 1.3); }
    float kind = fmod(b.w, 7), seed = b.w * 3.7, R = .27 * (1 - exp(-u * 2.7)) * (.85 + .3 * h11(seed)), fade = ss(2.8, 1.0, u); float2 e = p - b.xy + float2(0, .055 * u * u * (kind == 2 ? 2.1 : 1)); float r = length(e); [branch] if (r > R + .16 + (kind == 2 ? .2 : 0)) return 0;
    float n = kind == 1 ? 26 : kind == 4 ? 9 : 19, a = atan2(e.y, e.x) / TAU * n + seed, i = floor(a), f = abs(frac(a) - .5) * r / n * TAU, far = R * (kind == 3 ? 1 : .74 + .34 * h11(fmod(i + 99 * n, n) + seed)); float3 c = 0;
    float head = exp(-sq(f / .0085)) * exp(-sq((r - far) / .014)), tail = exp(-sq(f / .0055)) * ss(far, far * (kind == 2 ? .25 : .55), r) * 0 + exp(-sq(f / .0060)) * step(r, far) * ss(far * (kind == 2 ? .10 : .50), far, r);
    if (kind == 3) { float2 h = e / max(R, .001); h.y -= .12; h.x = abs(h.x) * 1.05; float d = h.x + h.y > 1 ? length(h - float2(.28, .72)) - .36 : min(length(h - float2(0, .95)), length(h - .5 * max(h.x + h.y, 0))); c = float3(1.5, .16, .30) * exp(-sq(d / .085)) * (.6 + .8 * step(.35, frac(atan2(h.y - .3, h.x) * 7))) * 1.2; }
    else if (kind == 5) { float q = length(e * float2(1, 1 + 1.6 * sq(sin(seed)))); c = col * (1.5 * exp(-sq((q - R) / .010)) * ss(.5, .2, abs(frac(a * 2) - .5)) + head * 1.3); }
    else { c = col * (1.7 * head + .62 * tail) + .9 * head; if (kind == 6) c += (.5 + .5 * sin(T * 40 + i * 9)) * ss(.9, 1.5, u) * 1.6 * exp(-dot(frac(e * 46) - .5, frac(e * 46) - .5) * 30) * step(.66, h21(floor(e * 46) + floor(T * 9))) * ss(R * 1.1, R * .7, r); if (kind == 2) c *= float3(1.3, .9, .45); if (kind == 4) c += float3(1.1, .7, .3) * tail * .9; }
    return fade * c + col * .30 * exp(-r * 8) * exp(-u * 1.6) + 1.6 * exp(-r * r * 260 - u * 9);
}
// A flame that stands still and yet never does: light round it, and its body. `z` is how high it is.
float3 flame(float2 p, float2 o, float z, float seed) { float2 q = (p - o) / z; [branch] if (dot(q, q) > 30) return 0; float w = .07 * sin(T * 5.3 + seed * 7) + .05 * sin(T * 11.7 + seed * 3); q.x -= w * q.y * q.y; float d = length(float2(q.x * 2.1 / (1 - .55 * saturate(q.y)), q.y - .42)) - .44, l = .88 + .12 * sin(T * 9.1 + seed * 5) * sin(T * 6.3 + seed); return l * (float3(1.5, .66, .16) * (.16 * exp(-length(q - float2(0, .45)) * .85) + .30 * exp(-length(q - float2(0, .45)) * 2.4)) + float3(2.2, 1.15, .28) * ss(.06, -.10, d) + float3(1.2, 1.1, .8) * ss(-.12, -.34, d) - float3(.3, .25, -.25) * ss(.22, .0, length(q - float2(0, .06))) * ss(.06, -.1, d)); }
// A piece of paper that turns in the air.
void paper(inout float3 c, float2 p, float2 o, float r, float n, float3 col) { float s = T * (2.5 + 2 * h11(n)) + n * 7; float2 e = turn(p - o, s * .6); e.y /= .2 + .8 * abs(cos(s)); c = lerp(c, col * (.55 + .6 * abs(cos(s))), cut(box(e, float2(r, r * .62)), W)); }
void petal(inout float3 c, float2 p, float2 o, float r, float n, float3 col) { float s = T * (1.3 + h11(n)) + n * 7; float2 e = turn(p - o, s * .7); e.y /= .25 + .75 * abs(cos(s)); float u = e.x / r, d = max(abs(e.y) - r * .55 * (1 - u * u) * (1 - .25 * u), abs(e.x) - r); c = lerp(c, col * (.72 + .35 * abs(cos(s))), cut(d, W)); }
// Five-pointed stars and such: how far to the edge, `k` how deep the notches are.
float star(float2 q, float n, float k) { float a = atan2(q.x, q.y), s = TAU / n; a = abs(a - s * round(a / s)); float2 e = length(q) * float2(cos(a), sin(a)); float2 t1 = float2(1, 0), t2 = k * float2(cos(s * .5), sin(s * .5)), d = t2 - t1; return (e.x - t1.x) * d.y - (e.y - t1.y) * d.x > 0 ? seg(e, t1, t2).x : -seg(e, t1, t2).x; }
// Snow in three depths.
float3 snowfall(float3 c, float2 p, float much, float3 col) { [loop] for (int l = 0; l < 3; l++) { float2 g = float2(p.x + .05 * sin(T * .6 + p.y * 3 + l) + T * .02 * (l - 1), p.y + T * (.07 + .035 * l)) * (12 - 2.6 * l) + l * 6.3, i = floor(g), e = g - i - .2 - .6 * h22(i); c = lerp(c, col, ss(.13, .03, length(e)) * step(1 - .55 * much, h21(i)) * (.45 + .22 * l)); } return c; }
