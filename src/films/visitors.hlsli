// Small visitors, each drawn at `o`, `z` large and looking the way `f` says; `lt` is the light they stand in.
void drop(inout float3 c, float2 p, float2 o, float r, float3 lt) {
    float2 e = (p - o) / r; float l = length(e); if (l > 1.4) return;
    c *= 1 - .30 * ss(1.35, .9, length(e - float2(.12, -.22)));
    float3 g = c * (.60 + .95 * ss(.5, -.9, e.y)) + lt * .16 * ss(.1, -1, e.y) + lt * (1.25 * ss(.36, .12, length(e - float2(-.36, .42))) + .30 * pow(l, 5));
    c = lerp(c, g, cut((l - 1) * r, W));
}
void ant(inout float3 c, float2 p, float2 o, float z, float a, float pace, float3 lt) {
    float2 q = turn(p - o, -a) / z; if (dot(q, q) > 5) return; float w = W / z, d = length((q - float2(-.85, .42)) / float2(.58, .40)) * .45 - .45;
    d = min(d, length((q - float2(0, .36)) / float2(.34, .22)) * .25 - .25); d = min(d, length(q - float2(.58, .48)) - .27);
    [loop] for (int i = 0; i < 3; i++) { float s = sin(pace + i * 2.1) * .28; float2 k = float2(-.35 + .35 * i + s * .5, .62), b = float2(-.55 + .55 * i + s, 0); d = min(d, min(seg(q, float2(-.1 + .1 * i, .36), k).x, seg(q, k, b).x) - .045); }
    d = min(d, min(seg(q, float2(.7, .6), float2(.98, .92)).x, seg(q, float2(.98, .92), float2(1.35, .72 + .12 * sin(pace * 1.3))).x) - .035);
    c = lerp(c, lerp(float3(.055, .018, .010), float3(.45, .16, .07), ss(.45, .85, q.y)) * lt * 1.3, cut(d, w));
}
void ladybird(inout float3 c, float2 p, float2 o, float z, float a, float open, float pace, float3 lt) {
    float2 q = turn(p - o, -a) / z; if (dot(q, q) > 7) return; float w = W / z;
    [loop] for (int i = 0; i < 3; i++) { float s = sin(pace + i * 2.1) * .16; c = lerp(c, .012, cut(seg(q, float2(-.45 + .45 * i, .1), float2(-.55 + .55 * i + s, -.26)).x - .07, w)); }
    if (open > 0) { float2 g = turn(q - float2(-.1, .45), -.35 + .5 * sin(T * 70)); c = lerp(c, float3(.62, .58, .48) * lt, .55 * open * cut(length((g - float2(-1.0, .15)) / float2(1.15, .42)) * .5 - .5, w)); }
    float2 hd = q - float2(.92, .24); c = lerp(c, .014, cut(length(hd) - .36, w)); c = lerp(c, .85 * lt, cut(length(hd - float2(.08, .16)) - .11, w));
    float2 b = turn(q - float2(-.1, 0), open * .55); float d = max(length(b / float2(1.0, .86)) * .9 - .9, -b.y); float li = .35 + .9 * saturate(dot(normalize(float3(b, .7)), normalize(float3(-.4, .8, .4))));
    float3 s2 = float3(.95, .060, .020) * li; s2 = lerp(s2, .012, max(ss(.20, .15, length(b - float2(-.05, .52))), max(ss(.17, .12, length(b - float2(-.56, .30))), ss(.17, .12, length(b - float2(.45, .32)))))); s2 += .9 * ss(.14, .03, length(b - float2(-.25, .66)));
    c = lerp(c, s2 * lt, cut(d, w));
}
void bee(inout float3 c, float2 p, float2 o, float z, float f, float3 lt) {
    float2 q = (p - o) / z; q.x *= f; if (dot(q, q) > 6) return; q = turn(q, .20 + .07 * sin(T * 3.1)); float w = W / z;
    c = lerp(c, float3(.72, .74, .78) * lt, .42 * cut(length((turn(q - float2(.10, .30), -.5 + .1 * sin(T * 50)) - float2(-.25, .55)) / float2(.34, .66)) * .45 - .45, w * 2));
    float ab = length((q - float2(-.58, -.10)) / float2(.74, .46)) * .55 - .55; float st = ss(-.25, .25, sin((q.x + .25 * q.y * q.y) * 12.5)); float sh = .38 + .85 * saturate(.5 + q.y * 1.1);
    c = lerp(c, lerp(float3(.020, .012, .010), float3(1.0, .56, .045), st) * sh * lt, cut(ab, w)); c = lerp(c, float3(.80, .50, .13) * (.6 + .6 * n2(q * 9)) * sh * lt, cut(length(q - float2(.24, .06)) - .44, w)); c = lerp(c, .025 * lt + .5 * ss(.10, .02, length(q - float2(.78, .12))), cut(length((q - float2(.76, -.02)) / float2(.9, 1)) - .27, w));
    c = lerp(c, .02, cut(min(seg(q, float2(.85, .2), float2(1.18, .48)).x, min(seg(q, float2(.1, -.3), float2(-.05, -.72)).x, seg(q, float2(.3, -.3), float2(.34, -.66)).x)) - .04, w));
}
void snail(inout float3 c, float2 p, float2 o, float z, float a, float3 lt) {
    float2 q = turn(p - o, -a) / z; if (dot(q, q) > 7) return; float w = W / z, u = saturate((q.x + 1.5) / 3.1), d = max(q.y - .32 * sin(u * 2.9) - .05, max(-q.y, max(-1.5 - q.x, q.x - 1.55)));
    d = min(d, seg(q, float2(1.15, .22), float2(1.50, .62)).x - .20); d = min(d, min(seg(q, float2(1.5, .65), float2(1.62, 1.15 + .05 * sin(T * 2))).x, seg(q, float2(1.55, .62), float2(1.92, 1.02 + .05 * sin(T * 1.7 + 1))).x) - .05); d = min(d, min(length(q - float2(1.62, 1.17)), length(q - float2(1.94, 1.05))) - .095);
    c = lerp(c, float3(.62, .46, .28) * lt * (.55 + .6 * saturate(q.y)), cut(d, w));
    float2 s = q - float2(-.10, .82); float r = length(s), an = atan2(s.y, s.x) / TAU, sp = frac(log2(max(r, .02)) * .9 - an); float li = .35 + .9 * saturate(dot(normalize(float3(s, .6)), normalize(float3(-.4, .75, .5)))); c = lerp(c, lerp(float3(.16, .055, .022), float3(.86, .48, .20), ss(.08, .45, sp) * ss(1, .75, sp)) * li * lt * 1.15, cut(r - .86, w));
}
// A child: the feet at `o`, `run` the step it is in and `mv` how wide the steps are, `arm` from the neck to the hand.
void kid(inout float3 c, float2 p, float2 o, float z, float f, float run, float mv, float2 arm, float3 coat, float3 legs, float3 hair, float3 lt) {
    float2 q = (p - o) / z; q.x *= f; if (abs(q.x) > .12 || q.y > .17 || q.y < -.02) return; float w = W / z;
    float2 hip = float2(0, .050 + .005 * abs(sin(run)) * mv), neck = hip + float2(.006, .040), head = neck + float2(.003, .024);
    float lg = min(seg(q, hip, float2(.024 * sin(run) * mv + .005, .006 * max(cos(run), 0) * mv)).x, seg(q, hip, float2(-.024 * sin(run) * mv - .005, .006 * max(-cos(run), 0) * mv)).x) - .0066;
    float bd = smin(seg(q, hip, neck).x - .0150, seg(q, neck - float2(0, .004), neck + arm).x - .0056, .006), sh = .75 + .5 * saturate(.5 - q.x * 22);
    c = lerp(c, legs * lt, cut(lg, w)); c = lerp(c, coat * lt * sh, cut(bd, w)); c = lerp(c, float3(.78, .50, .36) * lt, cut(length(q - neck - arm) - .0062, w));
    c = lerp(c, float3(.78, .50, .36) * lt * sh, cut(length(q - head) - .0150, w)); c = lerp(c, hair * lt, cut(max(length(q - head - float2(-.001, .003)) - .0166, -(q.y - head.y) + .10 * (q.x - .0) * 6 - .001), w));
}
