// A paper plane that loops through the clouds. It is painted, not lit: these are the colours as they are seen, and the sky
// is the notch itself.
#define PAINT
#include "common.hlsli"

#define Unit K[0].x        // the sizes below are in 66ths of the notch's height
#define Clouds K[0].y
#define Nose K[1].xy       // the corners of the folded sheet
#define Tail K[1].zw
#define Fold K[2].xy
#define Flap K[2].zw
#define Keel K[3].xy
#define Cloud(i) K[8 + (i)]
#define Dash(i) K[32 + (i)]

// One colour over what is there already.
void put(inout float4 o, float3 c, float a) { o = float4(c * a, a) + o * (1 - a); }
// How much of a pixel lies within three corners, whichever way round they go.
float corner(float2 p, float2 a, float2 b, float2 c) {
    float way = (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x) < 0 ? 1 : -1;
    float2 u = normalize(b - a), v = normalize(c - b), w = normalize(a - c);
    return cut(dot(p - a, float2(-u.y, u.x)) * way, W) * cut(dot(p - b, float2(-v.y, v.x)) * way, W) * cut(dot(p - c, float2(-w.y, w.x)) * way, W);
}

float4 paint(float2 p) {
    float4 o = 0;
    [loop] for (int i = 0; i < (int)Clouds; i++) {
        float2 d = p - Cloud(i).xy;
        [branch] if (abs(d.x) > 13 * Unit || abs(d.y) > 7 * Unit) continue;
        [loop] for (int k = 0; k < 3; k++) {
            float3 c = k == 0 ? float3(-6.5, -1.2, 3.6) : k == 1 ? float3(0, 1.0, 5.0) : float3(6.0, -1.4, 3.4);
            put(o, float3(.74902, .83137, .91765), .17 * Cloud(i).z * cut(length(d - c.xy * Unit) - c.z * Unit, W));
        }
    }
    [loop] for (int n = 0; n < 20; n++) put(o, float3(.94902, .94118, .92549), .45 * (1 - (n + n / 2) / 29.) * cut(seg(p, Dash(n).xy, Dash(n).zw).x - .55 * Unit, W));
    [branch] if (dot(p - Nose, p - Nose) < 900 * Unit * Unit) {
        put(o, 1, corner(p, Nose, Tail, Fold));
        put(o, float3(.72549, .77647, .85490), corner(p, Nose, Fold, Flap));
        put(o, float3(.56078, .62745, .73725), corner(p, Nose, Fold, Keel));
    }
    return o;
}
#include "frame.hlsli"
