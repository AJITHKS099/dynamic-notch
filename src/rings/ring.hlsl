// One picture of the ring: lit, with round corners whose edges are smoothed here.
struct V { float4 p:SV_Position; float2 uv:UV; float4 k:LOOK; float l:LIGHT; };
V vs(float4 p:POS, float2 uv:UV, float4 k:LOOK, float l:LIGHT) { V o; o.p=p; o.uv=uv; o.k=k; o.l=l; return o; }
Texture2D t:register(t0); SamplerState s:register(s0);
float4 ps(V i):SV_Target {
  float3 c = t.Sample(s, i.uv).rgb * i.l;
  float2 q = abs(i.uv-0.5)*i.k.zw - (i.k.zw*0.5-i.k.y);
  float d = length(max(q,0)) + min(max(q.x,q.y),0) - i.k.y;
  float a = i.k.y > 0 ? saturate(0.5 - d/max(fwidth(d),1e-4)) : 1;
  a *= i.k.x;
  return float4(c*a, a);
}
