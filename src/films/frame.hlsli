// The picture around a scene. `paint(p, k)` gives colour and cover of one point; k tells its samples apart, 0 to 1.
// With BACK defined, `back(p)` is asked before it: what it gives lies in `Back`.
#ifndef SPP
#define SPP 4
#endif
#ifndef SOFT
#define SOFT float2(.20, .12) // how far it melts into the notch at the sides, and above and below
#endif
#ifdef PAINT
// What is painted and not lit: `paint(p)` gives its colours as they are seen, already weighed with their cover. Behind them
// is the notch itself.
float4 main(float4 pos : SV_Position) : SV_Target {
    pos.xy -= At;
    float4 c = paint(float2(pos.x - Mid.x, Mid.y - pos.y) / Size.y);
    if (Mode > .5 && Mode < 1.5) {
        // On a white notch it is a dark card with rounded corners.
        float d = box(abs(pos.xy - .5 * Size) / Size.y, .5 * Size / Size.y - .24) - .22;
        return (c + float4(.055, .070, .100, 1) * (1 - c.a)) * saturate(.5 - d * Size.y) * Fade;
    }
    c = c * Fade + Ground * (1 - c.a * Fade);
    [branch] if (Mode > 2.5) { float4 o = Over.Load(int3(pos.xy, 0)); c = o + c * Shape.Load(int3(pos.xy, 0)).a * (1 - o.a); }
    return c;
}
#else
float4 main(float4 pos : SV_Position) : SV_Target {
    pos.xy -= At;
    float grain = frac(52.9829189 * frac(dot(pos.xy, float2(.06711056, .00583715))));
    float2 half_ = .5 * Size / Size.y;
    float4 sum = 0;
    [loop] for (int i = 0; i < SPP; i++) {
        float2 o = pos.xy - .5 + frac(.5 + (i + 1) * float2(.75487767, .56984029));
        float2 at = float2(o.x - Mid.x, Mid.y - o.y) / Size.y;
#ifdef BACK
        Back = back(at);
#endif
        float4 c = paint(at, (i + grain) / SPP);
        // The light fades before it is turned into colour, so that fire ends in red and not in grey.
        float2 e = smoothstep(0, SOFT, half_ - abs(o - .5 * Size) / Size.y);
        float k = Mode > .5 ? 1 : e.x * e.y;
        sum += float4(film(c.rgb * k * k), saturate(c.a) * k);
    }
    sum /= SPP;
    [branch] if (Mode > 1.5) {
        // Toward both ends, as far as words and signs reach, bright things are held back a little. The words bring a
        // soft shade of their own.
        float2 reach = float2(-9999, 9999);
        [loop] for (int j = 0; j < 4; j++) { float4 z = Quiet[j]; if (z.z > 0) { if (z.x + z.z < 2 * Mid.x) reach.x = max(reach.x, z.z); else reach.y = min(reach.y, z.x); } }
        float q = max(1 - smoothstep(reach.x - .30 * Size.y, reach.x + 1.15 * Size.y, pos.x), smoothstep(reach.y - 1.15 * Size.y, reach.y + .30 * Size.y, pos.x));
        sum.rgb /= 1 + q * (.06 + 1.3 * dot(sum.rgb, float3(.25, .60, .15)));
        // A little shade along the edge, as if it lay behind glass.
        float2 e = .5 * Size - abs(pos.xy - .5 * Size);
        sum.rgb *= lerp(.35, 1, smoothstep(-.02, .11, min(e.x, e.y) / Size.y));
    }
    float4 c = float4(saturate(pow(max(sum.rgb, 0), 1 / 2.2) + (grain - .5) / 255), sum.a);
    [branch] if (Mode > 1.5) {
        c.rgb *= c.a;
        [branch] if (Mode > 2.5) {
            int3 at = int3(pos.xy, 0);
            float4 o = Over.Load(at);
            c = o + lerp(Ground, c, Fade) * Shape.Load(at).a * (1 - o.a);
        }
        return c;
    }
    if (Mode > .5) {
        // Rounded corners, and nothing shines through.
        float d = box(abs(pos.xy - .5 * Size) / Size.y, half_ - .24) - .22, a = saturate(.5 - d * Size.y);
        c = float4(c.rgb * a, a);
    }
    c *= Fade;
    return c + Ground * (1 - c.a);
}
#endif
