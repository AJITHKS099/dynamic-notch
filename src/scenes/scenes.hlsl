// The clock's lake and the weather card's scenes. Compiled ahead of time by tools/scenes.ps1.
// The lake is a port of the "Sky Clock" page.
cbuffer C:register(b0){
 float2 R;float T,W;   // size in pixels, seconds, cloud drift
 float E,H,Kind,Force; // height of the sun -1 to 1, time of day 0 to 1, weather, its strength
 float2 S,M;           // sun and moon
};
float4 cover(uint i:SV_VertexID):SV_Position{return float4(i==2?3.:-1.,i==1?3.:-1.,0.,1.);}
float hs(float2 p){float3 a=frac(float3(p.xyx)*.1031);a+=dot(a,a.yzx+33.33);return frac((a.x+a.y)*a.z);}
float ns(float2 p){float2 i=floor(p),f=frac(p);f=f*f*(3.-2.*f);
 return lerp(lerp(hs(i),hs(i+float2(1.,0.)),f.x),lerp(hs(i+float2(0.,1.)),hs(i+float2(1.,1.)),f.x),f.y);}
float fbm(float2 p){float s=0.,a=.5;[loop]for(int i=0;i<5;i++){s+=a*ns(p);p=float2(1.6*p.x-1.2*p.y,1.2*p.x+1.6*p.y)+7.3;a*=.5;}return s;}
float dayK(){return smoothstep(.02,.5,E);}
float nightK(){return 1.-smoothstep(-.32,0.,E);}

// Sky colour
float3 sky(float x,float y){
 float t=clamp(y/.7,0.,1.);float w=exp(-1.9*abs(x-S.x));
 float3 d=lerp(float3(.66,.83,.98),float3(.09,.30,.72),pow(t,.6));
 float3 h=lerp(float3(.62,.30,.42),float3(1.25,.55,.16),w);
 float3 u=lerp(h,lerp(float3(.42,.20,.42),float3(.80,.28,.30),w),smoothstep(0.,.38,t));
 u=lerp(u,float3(.10,.11,.34),smoothstep(.25,1.,t));
 float3 n=lerp(float3(.050,.085,.19),float3(.006,.011,.045),pow(t,.55));
 return lerp(lerp(u,d,dayK()),n,nightK());
}
float ridge(float x,float s,float f){
 float a=1.-abs(2.*ns(float2(x*f+s,s))-1.);
 float b=1.-abs(2.*ns(float2(x*f*2.3+s*3.,s+4.))-1.);
 return a*.6+b*.25+.12*ns(float2(x*f*7.,s))+.05*ns(float2(x*f*19.,s));
}

// Stars and Milky Way
float3 stars(float2 q){
 float a=H*6.28318;float2 c=q-float2(0.,.30);
 c=float2(cos(a)*c.x+sin(a)*c.y,cos(a)*c.y-sin(a)*c.x);
 float bd=c.x*.8+c.y*.6-.04;float band=exp(-bd*bd*55.);
 float f=fbm(c*7.+3.);
 float3 o=band*(float3(.12,.13,.26)*f*1.5+float3(.24,.13,.17)*pow(f,3.)*1.8);
 o*=1.-.6*smoothstep(.45,.7,fbm(c*11.+20.))*band;
 [loop]for(int k=0;k<2;k++){
  float z=k==0?75.:135.;float2 g=c*z,i=floor(g);float2 r=frac(g)-.5;
  float h=hs(i+float(k)*50.);float th=(k==0?.93:.90)-band*.12;
  if(h>th){float2 of=(float2(hs(i+9.),hs(i+17.))-.5)*.5;float l=length(r-of);
   float tw=.7+.3*sin(T*2.5+h*900.);float b=hs(i+31.);
   o+=lerp(float3(.65,.78,1.),float3(1.,.86,.68),b)*exp(-l*l*55.)*tw*(.35+1.5*b*b)*(k==0?1.3:.6);}
 }
 return o;
}

// Everything above the waterline
float3 upper(float2 q){
 float x=q.x,y=q.y,dk=dayK(),nk=nightK();
 float3 col=sky(x,y);
 if(nk>.01)col+=stars(q)*nk*smoothstep(0.,.16,y);
 float id=floor(T/8.),st=frac(T/8.)*8.;
 if(nk>.5&&st<.9){float2 a=float2(hs(float2(id,2.))*.6-.4,.62-.12*hs(float2(id,5.)));float2 dr=float2(.93,-.36);
  float2 v=q-a-dr*st*.45;float al=clamp(dot(v,-dr),0.,.14);float l=length(v+dr*al);
  col+=float3(.8,.9,1.)*exp(-l*l*160000.)*(1.-al/.14)*(1.-st/.9)*1.4;}
 float3 sc=lerp(float3(1.,.42,.12),float3(1.,.90,.70),dk);
 float sv=smoothstep(-.22,.04,E);float2 dv=q-S;float ds=length(dv);
 col+=sc*sv*(.006/(ds*ds+.012)+.30*exp(-ds*4.5));
 float ry=ns(dv/(ds+.0001)*5.+T*.05)*ns(dv/(ds+.0001)*11.-T*.04);
 col+=sc*sv*ry*exp(-ds*2.8)*.38;
 col=lerp(col,sc*3.4,(1.-smoothstep(.036,.041,ds))*sv);
 float2 mv=q-M;float dm=length(mv);
 if(nk>.01||E<.05){
  float mk=1.-smoothstep(-.12,.02,E);
  col+=float3(.48,.62,.95)*mk*(.0016/(dm*dm+.006)+.13*exp(-dm*4.5));
  float mr=.046;float2 u=mv/mr;float r2=dot(u,u);
  if(r2<1.15){float z=sqrt(max(0.,1.-r2));
   float mt=smoothstep(.38,.62,fbm(u*1.7+4.));float cr=fbm(u*6.+9.);
   float li=smoothstep(-.08,.45,dot(float3(u,z),normalize(float3(-.55,.30,.72))));
   float3 mc=float3(1.5,1.45,1.3)*(1.-.42*mt)*(.75+.5*cr)*(.05+.95*li);
   col=lerp(col,mc,(1.-smoothstep(.93,1.05,r2))*mk);}
 }
 float pz=1./(y+.17);float2 cu=float2(x*pz*1.1,pz*1.25)+float2(W*.35,W*.06);
 float f=fbm(cu);float2 lp=lerp(S,M,nk);
 float f2=fbm(cu+float2((lp.x-x)*.35,-.16));
 float den=smoothstep(.47,.78,f)*smoothstep(.02,.16,y);
 float li=clamp(.5+(f-f2)*3.2,0.,1.);
 float nr=exp(-2.2*length(q-lp));
 float3 cd=lerp(float3(.60,.68,.80),float3(1.18,1.15,1.10),li);
 float3 cs=lerp(float3(.30,.16,.32),lerp(float3(.95,.38,.40),float3(1.7,.72,.25),nr),li);
 float3 cn=lerp(float3(.018,.026,.06),float3(.10,.14,.25)+float3(.45,.52,.68)*nr,li);
 float3 cc=lerp(lerp(cs,cd,dk),cn,nk);
 col=lerp(col,cc,den*lerp(.88,.72,nk));
 float3 hz=sky(x,.02);
 float3 lc=lerp(lerp(float3(1.5,.55,.25),float3(1.05,1.,.92),dk),float3(.22,.29,.46),nk);
 [loop]for(int i=0;i<4;i++){
  float k=float(i);float am=.20-.042*k;float fr=2.3+k*1.1;float sd=11.7+k*7.1;
  float h=.012+am*ridge(x,sd,fr)*(.75+.35*ns(float2(x*1.7+k*5.,k)));
  float m=1.-smoothstep(h-.0022,h+.0008,y);
  if(m>0.){
   float dp=max(h-y,0.);
   float xx=x+(ns(float2(x*30.,y*38.+k*9.))-.5)*dp*.9;
   float sl=ridge(xx+.012,sd,fr)-ridge(xx-.012,sd,fr);
   float side=clamp(.45+sl*sign(x-lp.x)*-3.2,0.,1.);
   float3 rk=lerp(float3(.10,.12,.17),float3(.055,.10,.065),k/3.);
   float sn=(i<2?1.:0.)*smoothstep(.095,.14,y+.05*(ns(float2(x*45.,y*60.))-.5));
   rk=lerp(rk,float3(.72,.77,.86),sn);
   rk+=.03*(ns(float2(x*120.,y*160.))-.5);
   float3 c=rk*(lc*side*1.05+hz*.38);
   float fog=lerp(.62,.12,k/3.)+.35*exp(-y*30.);
   c=lerp(c,hz,clamp(fog,0.,.92));
   col=lerp(col,c,m);}
 }
 float ms=exp(-y*26.)*(.35+.6*ns(float2(x*5.+W*.5,y*30.)));
 return lerp(col,hz*1.08,clamp(ms,0.,.75));
}
float pine(float2 p,float w){
 if(p.y<0.||p.y>1.)return 0.;
 float sw=frac(p.y*8.5+.12*sin(p.x*50.));
 float hw=w*(1.-p.y)*(.45+.75*(1.-sw))+.006;
 hw+=(ns(p*float2(90.,42.))-.5)*w*.38*(1.-p.y);
 if(p.y<.07)hw=.02;
 return 1.-smoothstep(hw-.012,hw+.008,abs(p.x));
}
float4 lake(float4 at:SV_Position):SV_Target{
 float2 F=float2(at.x,R.y-at.y);
 float2 p=(F-.5*R)/R.y;float A=.5*R.x/R.y;
 float2 q=float2(p.x,p.y+.16);float nk=nightK(),dk=dayK();
 float3 col;
 float2 lp=lerp(S,M,step(E,0.));
 float3 lc=lerp(lerp(float3(1.6,.62,.20),float3(1.4,1.25,1.),dk),float3(.62,.74,1.),step(E,0.));
 if(q.y>=0.)col=upper(q);
 else{
  // Lake reflection
  float d=-q.y;float z=1./(d+.025);
  float w1=ns(float2(q.x*z*1.8+T*.25,z*2.4-T*.55))-.5;
  float w2=ns(float2(q.x*z*4.5-T*.4,z*6.-T*.9))-.5;
  float rp=w1*.65+w2*.35;
  float2 mq=float2(q.x+rp*d*.13,max(d*1.25+rp*(.012+d*.34),.001));
  col=upper(mq)*lerp(.86,.58,smoothstep(0.,.3,d));
  col+=lerp(float3(.004,.010,.022),float3(.0,.035,.05),dk);
  float wd=.0008+d*.035;float cx=q.x-lp.x*(1.-d*.6);
  float gl=exp(-cx*cx/wd)*smoothstep(.52,.80,ns(float2(q.x*z*5.+T*.3,z*9.-T*1.2)));
  col+=lc*gl*smoothstep(.0,.16,lp.y)*lerp(.75,.5,nk);
  col+=sky(q.x,.02)*exp(-d*85.)*.35;
 }
 // Trees and grass
 float3 gd=lerp(lerp(float3(.050,.032,.035),float3(.055,.115,.030),dk),float3(.006,.011,.020),nk);
 float3 rim=lerp(lerp(float3(.62,.24,.08),float3(.30,.42,.10),dk),float3(.06,.09,.15),nk);
 float bk=-.365+.035*ns(float2(p.x*3.+2.,1.))+.05*p.x*p.x/(A*A);
 [loop]for(int i=0;i<9;i++){
  float k=float(i);float sd=fmod(k,2.)<.5?-1.:1.;
  float r=hs(float2(k,3.7));float px=sd*A*(1.02-.075*k+.05*r);
  float ht=.31-.024*k+.06*r;
  float2 l=float2(p.x-px-(p.y-bk)*.006*sin(T*.9+k),p.y-bk+.012)/ht;
  float m=pine(l,.20);
  float ed=smoothstep(.0,.16,abs(l.x))*step(0.,(lp.x-px)*l.x);
  float3 tc=gd*(.55+.6*ns(l*float2(60.,40.)))+rim*ed*.20;
  col=lerp(col,tc,m);}
 [loop]for(int i=0;i<3;i++){
  float k=float(i);float gx=p.x*(150.-k*28.)+k*31.;
  float wn=(ns(float2(p.x*4.-T*.6,k))-.5)*1.6;
  float b0=bk-k*.022;float up=max(p.y-b0,0.)*40.;
  gx-=wn*up*up;
  float r=hs(float2(floor(gx),k+5.));float tr=1.-abs(frac(gx)-.5)*2.;
  float top=b0+(.010+.030*r)*tr;
  float m=1.-smoothstep(top-.002,top+.001,p.y);
  float tip=smoothstep(b0-.012,b0+.024,p.y);
  float3 c=gd*(.75+.4*r)*(1.-.22*k)+rim*tip*(.35+.4*r)*exp(-1.2*abs(p.x-lp.x));
  c*=.6+.4*smoothstep(-.5,-.36,p.y);
  col=lerp(col,c,m);}
 // Fireflies
 if(nk>.05)[loop]for(int i=0;i<12;i++){
  float k=float(i);float2 c=float2((hs(float2(k,1.))-.5)*2.*A,-.35+.13*hs(float2(k,8.)));
  c+=float2(sin(T*.31+k*2.1),cos(T*.43+k*1.7))*.022;
  float l=length(p-c);float pu=pow(.5+.5*sin(T*1.1+k*2.4),3.);
  col+=float3(1.,.78,.25)*nk*pu*(exp(-l*l*90000.)*1.6+exp(-l*l*4500.)*.22);}
 col=1.-exp(-col*1.75);
 col=lerp(col,col*col*(3.-2.*col),.28);
 col*=1.-.32*min(dot(p,p),.6)*1.5;
 col+=(hs(F+frac(T)*61.)-.5)/161.;
 return float4(col,1.);
}

// ---- Weather: an open plain, and whoever is out in it. x runs -A to A, y 0 to 1 upwards. ----
// Kinds: 0 clear, 1 partly, 2 cloudy, 3 fog, 4 rain, 5 snow, 6 storm, 7 hot.
bool is(float k){return abs(Kind-k)<.5;}
float gloom(){return is(0.)||is(7.)?0.:is(1.)?.12:is(2.)?.74:is(3.)?.85:is(4.)?.80:is(5.)?.70:.95;}
float3 light(){return lerp(lerp(float3(1.15,.66,.46),float3(1.05,1.,.92),dayK()),float3(.24,.31,.54),nightK());}
float3 grey(){return lerp(lerp(float3(.44,.34,.38),float3(.42,.50,.60),dayK()),float3(.075,.095,.155),nightK())*(is(6.)?.60:1.);}

float3 heaven(float2 p){
 float g=gloom(),nk=nightK(),dk=dayK(),y=max(p.y-.34,0.);
 float3 c=lerp(sky(p.x,y),grey()*(1.10-.40*p.y),g);
 if(is(7.))c=lerp(c,float3(1.10,.80,.48)*(1.-.5*y),(1.-nk)*(.70-.45*smoothstep(0.,.6,y)));
 if(nk>.01&&g<.5)c+=stars(float2(p.x,y))*nk*(1.-g)*smoothstep(0.,.2,y);
 // Warmth low down still shows through a morning's bad weather.
 c+=float3(.55,.20,.06)*(1.-dk)*(1.-nk)*exp(-y*5.)*g*.6;
 float2 sp=float2(S.x*.8,.46+.40*max(E,0.));float d=length(p-sp),seen=saturate(1.-1.3*g);
 c+=lerp(float3(1.,.45,.15),float3(1.,.93,.75),dk)*(1.-nk)*seen*(.35*exp(-d*3.5)+1.5*exp(-d*d*(is(7.)?130.:260.)));
 float2 mp=float2(M.x*.8,.47+.40*max(-E,0.));d=length(p-mp);
 c+=float3(.55,.68,1.)*nk*seen*(.12*exp(-d*4.)+1.6*smoothstep(.034,.028,d));
 // Clouds: a veil when clear, heaps when partly, a ceiling otherwise.
 float2 u=float2(p.x*1.5+W*(is(6.)?1.6:.7),y*3.4+W*.05);
 float f=fbm(u+3.),f2=fbm(u+float2(.10,.22)+3.);
 float lo=is(0.)?.62:is(7.)?.70:is(1.)?.46:.30,den=smoothstep(lo,lo+(g<.5?.16:.4),f)*smoothstep(.0,.14,y);
 float li=saturate(.55+(f-f2)*3.);
 float3 hi=lerp(lerp(float3(1.25,.62,.42),float3(1.25,1.24,1.22),dk),float3(.12,.15,.24),nk);
 float3 sh=lerp(lerp(float3(.42,.24,.36),float3(.55,.64,.78),dk),float3(.025,.034,.07),nk);
 float3 cc=lerp(lerp(sh,hi,li),grey()*(.62+.75*li),g);
 return lerp(c,cc,den*(g<.05?.45:.92));
}

// Blades of grass that lean with the wind.
float3 grass(float2 p,float3 c,float base,float tall,float3 gd,float3 rim){
 float gust=is(6.)?2.2:1.;
 [loop]for(int i=0;i<3;i++){
  float k=float(i),gx=p.x*(105.-k*22.)+k*31.,b0=base-k*.045+.02*sin(p.x*2.3+k);
  float up=max(p.y-b0,0.)*22.;gx-=(ns(float2(p.x*2.6-T*.75*gust,k))-.35)*1.7*gust*up*up;
  float r=hs(float2(floor(gx),k+5.)),tr=1.-abs(frac(gx)-.5)*2.,top=b0+(.022+.055*r)*tall*tr;
  float m=smoothstep(top+.003,top-.003,p.y),tip=smoothstep(b0-.03,b0+.06,p.y);
  c=lerp(c,gd*(.70+.5*r)*(1.-.18*k)+rim*tip*(.3+.6*r),m);
 }
 return c;
}
float rise(float x,float k){return .475-.050*k+.022*sin(x*(1.3+.5*k)+k*2.3+.6)+.020*(ns(float2(x*(1.6+k*.5)+k*9.,k))-.5);}
static const float FEET=.315;

// The land up to where the animals stand.
float3 plain(float2 p){
 float3 c=heaven(p),l=light(),hz=heaven(float2(p.x,.36));
 bool snow=is(5.),dry=is(7.);
 [loop]for(int i=0;i<3;i++){
  float k=float(i),h=rise(p.x,k),m=smoothstep(h+.003,h-.003,p.y),dp=h-p.y;
  if(m<=0.)continue;
  float3 g=dry?lerp(float3(.86,.62,.36),float3(.88,.60,.30),k/2.):snow?float3(.82,.88,.98):lerp(float3(.24,.42,.22),float3(.25,.44,.10),k/2.);
  // Broad soft patches, then fine grain.
  float2 q=float2(p.x*2.2+dp*3.,dp*9.+k*5.);
  g*=.82+.36*ns(q)*(snow?.5:1.)+(snow?.16:0.);
  g*=.90+.20*ns(float2(p.x*(dry?16.:70.),p.y*(dry?90.:160.)+k*3.+(dry?2.*sin(p.x*3.):0.)));
  // Shadows of the clouds pass over the land.
  if(gloom()<.5&&!dry)g*=1.-(is(1.)?.40:.14)*dayK()*smoothstep(.48,.62,fbm(float2(p.x*1.3+W*.9+4.,p.y*3.+k)));
  float fog=(is(3.)?.72:.42)-.17*k;
  c=lerp(c,lerp(g*(l*1.10+.02),hz,fog),m);
 }
 return c;
}
float3 front(float2 p,float3 c){
 float3 l=light();
 if(is(5.)){
  float h=.135+.03*sin(p.x*2.1+1.)+.012*ns(float2(p.x*6.,1.));
  c=lerp(c,float3(.90,.95,1.05)*(l*.98+.03)*(.93+.10*ns(p*float2(30.,60.))),smoothstep(h+.012,h-.012,p.y));
  return grass(p,c,.045,.8,float3(.55,.58,.52)*l,float3(.5,.55,.6)*l);
 }
 if(is(7.))return grass(p,c,.075,1.,float3(.46,.33,.13)*l,float3(.62,.45,.18)*l*.6);
 float wet=is(4.)||is(6.)?.75:1.;
 return grass(p,c,.150,1.,float3(.13,.27,.05)*l*wet,float3(.55,.62,.18)*l*.55*wet);
}

// ---- Drawing animals: sizes are in their own height, feet at 0, facing +x. ----
static float AA=.01;
float seg(float2 p,float2 a,float2 b){float2 u=p-a,v=b-a;return length(u-v*saturate(dot(u,v)/dot(v,v)));}
float el(float2 p,float2 r){p+=1e-3;float k=length(p/r);return k*(k-1.)/length(p/(r*r));}
float2 rot(float2 p,float a){float s=sin(a),c=cos(a);return float2(c*p.x+s*p.y,c*p.y-s*p.x);}
float melt(float a,float b,float k){float h=max(k-abs(a-b),0.)/k;return min(a,b)-h*h*k*.25;}
void ink(inout float4 o,float d,float3 c){o=lerp(o,float4(c,1.),smoothstep(AA,-AA,d));}
float3 over(float3 c,float4 o,float fog,float3 hz){return c*(1.-o.a)+lerp(o.rgb,hz*o.a,fog);}
float3 shine(){return light()*1.05+.05+.10*nightK();}
float round_(float y){return .70+.45*smoothstep(-.1,1.,y);}
// Goes `steps` steps one way and as many back, one each time `t` grows by 1; `ease` is how much of the present step is done.
// Gives the place, which way it faces (it turns quickly, just before setting off again) and how far it has walked.
float3 trip(float t,float ease,float quick,float lo,float len,float steps){
 float n=floor(t),m=fmod(n,2.*steps),way=m<steps?1.:-1.,next=fmod(n+1.,2.*steps)<steps?1.:-1.;
 float face=way;
 if(next!=way){face=way*cos(3.14159*smoothstep(1.-quick,1.,frac(t)));face=(face<0.?-1.:1.)*max(abs(face),.12);}
 return float3(lo+len*((m<steps?m:2.*steps-m)+way*ease),face,(n+ease)*len);
}
// Walks for half of every `c` seconds, then rests. w: how much at rest.
float4 stroll(float c,float share,float off,float lo,float len,float steps){
 float t=T/c+off,k=frac(t);
 return float4(trip(t,smoothstep(0.,share,k),.45/c,lo,len,steps),smoothstep(share,share+.10,k)*smoothstep(.94,.86,k));
}
float across(float x,float wide){return (frac(x/wide+.5)-.5)*wide;}
float leg(float2 u,float2 hip,float ph,float amp,float w){
 float2 foot=float2(hip.x+amp*sin(ph),w*.6+.10*hip.y*max(cos(ph),0.));
 float2 knee=lerp(hip,foot,.5)+float2(.10*hip.y*max(cos(ph),0.),0.);
 return min(seg(u,hip,knee)-w*1.15,seg(u,knee,foot)-w*.85);
}
float3 shade(float3 c,float2 u,float w){float d=dot(u*float2(1./w,9.),u*float2(1./w,9.));return c*(1.-.38*exp(-d*1.6)*(1.-.5*gloom()));}

float4 camel(float2 u,float ph,float down){
 float3 s=shine(),fur=float3(.80,.54,.28)*s,dark=float3(.52,.33,.17)*s;float4 o=0.;
 ink(o,min(leg(u,float2(-.19,.46),ph+3.6,.085,.026),leg(u,float2(.21,.46),ph+.5,.085,.026)),dark);
 ink(o,seg(u,float2(-.30,.58),float2(-.35+.03*sin(T*2.),.36))-.014,dark);
 float2 h=lerp(float2(.52,.93),float2(.66,.10),down),m=lerp(float2(.42,.55),float2(.53,.36),down);
 float n=min(seg(u,float2(.24,.56),m)-.062,seg(u,m,h)-.042);
 float b=melt(el(u-float2(0.,.56),float2(.32,.145)),el(u-float2(-.03,.71),float2(.14,.13)),.10);
 b=melt(b,n,.07);
 float2 q=rot(u-h,lerp(-.15,-.75,down));
 float head=melt(el(q-float2(.03,.01),float2(.085,.052)),el(q-float2(.105,-.012),float2(.050,.036)),.03);
 head=min(head,seg(q,float2(-.045,.03),float2(-.075,.085))-.014);
 b=melt(b,head,.03);
 ink(o,min(leg(u,float2(-.24,.46),ph,.085,.030),leg(u,float2(.17,.46),ph+3.14,.085,.030)),fur*.90);
 ink(o,b,fur*round_(u.y-.15));
 // A woven blanket over the hump.
 float cl=max(el(u-float2(-.03,.62),float2(.20,.215)),max(abs(u.x+.03)-.125,.52-u.y));
 float3 weave=lerp(float3(.78,.13,.11),float3(.98,.74,.22),step(.62,frac(u.y*15.)));
 ink(o,max(cl,b-.006),weave*s*round_(u.y-.2));
 ink(o,length(q-float2(.045,.026))-.011,float3(.03,.02,.02));
 // Its tongue is out while it looks for a drop.
 ink(o,seg(q,float2(.135,-.030),float2(.150,-.055-.012*sin(T*9.)))-.010*down,float3(.95,.42,.45)*s);
 return o;
}
float4 rabbit(float2 u,float air,float rest){
 float3 s=shine(),fur=float3(.66,.47,.31)*s;float4 o=0.;u=rot(u-float2(0.,.30),air*.16)+float2(0.,.30);
 float tw=.05*sin(T*3.1)*rest;
 ink(o,seg(u,float2(.24,.74),float2(.06-.12*air,1.10))-.050,fur*.72);
 ink(o,el(u-float2(-.36,.36),float2(.10,.10)),float3(1.,.97,.93)*s);
 float b=melt(el(u-float2(-.02,.33),float2(.30,.22)),el(u-float2(-.15,.29),float2(.20,.22)),.08);
 b=melt(b,el(u-float2(.29,.62),float2(.175,.145)),.12);
 b=min(b,seg(u,float2(-.18,.07-.05*air),float2(.04-.26*air,.05-.10*air))-.055);
 b=min(b,seg(u,float2(.20,.22),float2(.24+.18*air,.05+.06*air))-.045);
 ink(o,b,fur*round_(u.y));
 ink(o,seg(u,float2(.30,.74),float2(.19-.16*air+tw,1.16))-.056,fur);
 ink(o,seg(u,float2(.30,.78),float2(.20-.16*air+tw,1.12))-.024,float3(.95,.66,.62)*s);
 ink(o,el(u-float2(.16,.20),float2(.14,.10)),float3(.93,.84,.74)*s);
 ink(o,length(u-float2(.345,.665))-.028,float3(.03,.02,.02));ink(o,length(u-float2(.355,.675))-.009,1.);
 ink(o,length(u-float2(.462,.60+.008*sin(T*11.)*rest))-.020,float3(.95,.50,.52)*s);
 return o;
}
float4 sheep(float2 u,float ph,float down){
 float3 s=shine(),wool=float3(1.,.97,.92)*s,dark=float3(.20,.17,.18)*s;float4 o=0.;
 ink(o,min(min(leg(u,float2(-.22,.30),ph,.07,.036),leg(u,float2(.20,.30),ph+3.14,.07,.036)),min(leg(u,float2(-.14,.30),ph+3.14,.07,.036),leg(u,float2(.28,.30),ph,.07,.036))),dark);
 float2 v=u-float2(0.,.55);float a=atan2(v.y,v.x*.8);
 float b=el(v,float2(.42,.29)*(1.+.055*sin(a*11.+.4)));
 b=min(b,length(u-float2(-.44,.58))-.07);
 float puff=ns(u*float2(11.,12.)+3.);
 ink(o,b,wool*(.62+.42*smoothstep(.2,.9,u.y)+.16*puff));
 float2 h=lerp(float2(.47,.66),float2(.52,.17),down),q=rot(u-h,-.35-.55*down);
 ink(o,el(rot(q-float2(-.075,.055),.5),float2(.085,.035)),dark*1.3);
 ink(o,el(q-float2(.03,0.),float2(.145,.095)),dark*1.15);
 ink(o,length(q-float2(-.075,.075))-.075,wool*.98);
 ink(o,length(q-float2(.055,.030))-.020,float3(1.,1.,.95)*s);ink(o,length(q-float2(.060,.030))-.010,0.);
 return o;
}
float4 cow(float2 u,float ph,float down,float seed){
 float3 s=shine(),hide=float3(.98,.95,.90)*s,dark=float3(.13,.10,.10)*s;float4 o=0.;
 ink(o,min(leg(u,float2(-.27,.36),ph+3.14,.07,.034),leg(u,float2(.27,.36),ph,.07,.034)),hide*.62);
 float w=.09*sin(T*1.7+seed);
 ink(o,min(seg(u,float2(-.41,.70),float2(-.47,.45))-.014,seg(u,float2(-.47,.45),float2(-.47+w,.28))-.020),dark);
 float2 h=lerp(float2(.56,.76),float2(.60,.17),down);
 float b=el(u-float2(0.,.56),float2(.43,.215));b=melt(b,max(abs(u.x)-.36,abs(u.y-.60)-.13)-.04,.08);
 b=melt(b,seg(u,float2(.33,.62),h)-.085,.10);
 ink(o,el(u-float2(-.10,.33),float2(.10,.065)),float3(.96,.66,.64)*s);
 ink(o,min(leg(u,float2(-.33,.38),ph,.07,.040),leg(u,float2(.31,.38),ph+3.14,.07,.040)),hide*.88);
 float patch=smoothstep(.50,.54,ns(u*float2(4.6,5.2)+seed*7.));
 ink(o,b,lerp(hide,dark,patch)*round_(u.y));
 float2 q=rot(u-h,-.30-.70*down);
 ink(o,min(seg(q,float2(-.05,.07),float2(-.03,.15)),seg(q,float2(-.01,.07),float2(.03,.14)))-.014,float3(.88,.80,.62)*s);
 ink(o,el(rot(q-float2(-.12,.045),-.3),float2(.075,.032)),dark*1.5);
 ink(o,el(q,float2(.125,.090)),lerp(hide,dark,step(q.x,-.01)));
 ink(o,el(q-float2(.115,-.018),float2(.062,.062)),float3(.97,.70,.67)*s);
 ink(o,length(q-float2(.030,.030))-.015,float3(.02,.02,.02));ink(o,length(q-float2(.140,-.005))-.010,dark);
 return o;
}
float4 deer(float2 u,float ph,float down){
 float3 s=shine(),fur=float3(.60,.38,.22)*s,dark=float3(.34,.21,.13)*s;float4 o=0.;
 ink(o,min(leg(u,float2(-.17,.40),ph+3.14,.08,.017),leg(u,float2(.17,.40),ph,.08,.017)),dark);
 float2 h=lerp(float2(.33,.86),float2(.50,.10),down);
 float b=melt(el(u-float2(0.,.50),float2(.265,.115)),seg(u,float2(.19,.55),h)-.045,.10);
 ink(o,min(leg(u,float2(-.22,.42),ph,.08,.021),leg(u,float2(.20,.42),ph+3.14,.08,.021)),fur*.85);
 ink(o,b,fur*round_(u.y-.1));
 ink(o,el(u-float2(-.27,.54),float2(.045,.055)),float3(1.,.96,.90)*s);
 float2 q=rot(u-h,-.10-.75*down);
 // Antlers branch upwards from between the ears.
 float an=min(seg(q,float2(-.03,.04),float2(-.10,.17)),seg(q,float2(-.10,.17),float2(-.05,.29)));
 an=min(an,min(seg(q,float2(-.075,.13),float2(-.01,.20)),seg(q,float2(-.09,.21),float2(-.16,.28))));
 float bn=min(seg(q,float2(.0,.04),float2(.03,.15)),seg(q,float2(.03,.15),float2(.0,.27)));
 bn=min(bn,seg(q,float2(.03,.14),float2(.09,.22)));
 ink(o,min(an,bn)-.010,float3(.62,.50,.36)*s);
 ink(o,el(rot(q-float2(-.075,.035),-.5),float2(.055,.022)),fur);
 ink(o,melt(el(q,float2(.070,.048)),el(q-float2(.075,-.016),float2(.048,.028)),.03),fur*1.12);
 ink(o,length(q-float2(.118,-.012))-.013,.02);ink(o,length(q-float2(.020,.014))-.011,.02);
 return o;
}
float4 fox(float2 u){
 // It sits and looks up at the stars; its tail sweeps and its ears turn.
 float3 s=shine()+.03,fur=float3(1.,.46,.14)*s,white=float3(1.,.95,.88)*s,dark=float3(.16,.10,.09)*s;float4 o=0.;
 float w=.5+.5*sin(T*.9);float2 a=float2(-.18,.10),b=float2(-.46,.12+.05*w),c=float2(-.60,.30+.14*w);
 float t=min(seg(u,a,b)-.085,seg(u,b,c)-.095);
 ink(o,t,lerp(fur*.92,white,smoothstep(.27+.12*w,.31+.12*w,u.y)*step(u.x,-.42)));
 float body=melt(el(u-float2(-.06,.22),float2(.23,.22)),el(rot(u-float2(.06,.42),-.35),float2(.135,.26)),.10);
 ink(o,body,fur*round_(u.y));
 ink(o,el(rot(u-float2(.145,.40),-.25),float2(.065,.17)),white);
 ink(o,min(seg(u,float2(.13,.30),float2(.17,.05)),seg(u,float2(.20,.30),float2(.24,.05)))-.036,dark);
 ink(o,seg(u,float2(-.10,.04),float2(.06,.04))-.045,fur*.85);
 float2 q=rot(u-float2(.14,.74),.30+.06*sin(T*.5));
 float e=.012*sin(T*.7);
 float ear=min(max(abs(q.x+.075+e)*2.+(q.y-.22),.05-q.y),max(abs(q.x-.045)*2.+(q.y-.21),.05-q.y))*.45;
 ink(o,ear,fur*.80);
 float head=melt(el(q,float2(.145,.115)),el(q-float2(.145,-.035),float2(.095,.042)),.06);
 ink(o,head,fur*1.05);
 ink(o,max(el(q-float2(.09,-.060),float2(.135,.055)),head),white);
 ink(o,length(q-float2(.235,-.022))-.021,dark);
 float blink=step(.965,frac(T*.23));
 ink(o,el(q-float2(.055,.022),float2(.018,.022*(1.-blink)+.004)),float3(.02,.02,.02));ink(o,length(q-float2(.060,.030))-.007*(1.-blink),1.);
 return o;
}
float4 frog(float2 u,float air,float puff,float3 skin,bool leaf){
 float3 s=shine();skin*=s;float4 o=0.;float sq=1.+.10*air;u.y/=sq;
 if(leaf){
  // Holding a big leaf like an umbrella.
  ink(o,seg(u,float2(.40,.24),float2(.10,1.28))-.024,float3(.22,.42,.12)*s);
 }
 // Folded back legs trail behind in a jump.
 float2 v=float2(abs(u.x),u.y);
 ink(o,el(rot(v-float2(.36,.20-.10*air),-.5+.9*air),float2(.20,.115)),skin*.72);
 ink(o,seg(v,float2(.40,.12-.16*air),float2(.52,.05-.26*air))-.045,skin*.80);
 ink(o,el(v-float2(0.,.32),float2(.37,.28)),skin*round_(u.y));
 ink(o,el(v-float2(0.,.24),float2(.25,.19)),lerp(skin,float3(.96,.96,.68)*s,.78));
 ink(o,seg(v,float2(.24,.24),float2(.27,.05-.08*air))-.050,skin*.90);
 ink(o,length(v-float2(.23,.76))-.135,skin*1.02);
 ink(o,el(v-float2(0.,.58),float2(.40,.225)),skin*round_(u.y+.1));
 // The throat swells as it sings.
 ink(o,el(v-float2(0.,.385),float2(.15+.10*puff,.07+.09*puff)),float3(1.,.98,.80)*s);
 ink(o,length(v-float2(.23,.78))-.095,float3(1.,.98,.88)*(s*.9+.1));
 float shut=saturate(puff*1.4-.3);
 ink(o,el(v-float2(.215,.78),float2(.050,.060*(1.-shut)+.008)),float3(.03,.04,.03));
 ink(o,length(v-float2(.200,.805))-.016*(1.-shut),1.);
 float smile=abs(length(v-float2(0.,.74))-.235)-.011;
 ink(o,max(smile,u.y-.585),skin*.30);
 ink(o,el(v-float2(.27,.575),float2(.055,.030)),float3(1.,.55,.45)*s*.9);
 if(leaf){
  float2 q=rot(u-float2(.06,1.24),.10*sin(T*1.3));
  float d=max(el(q-float2(0.,-.06),float2(.66,.26)),-.10-q.y+.05*cos(q.x*9.));
  float vein=min(abs(q.x),abs(abs(q.x)-.30-q.y*.8));
  ink(o,d,float3(.34,.70,.20)*s*(.75+1.3*saturate(q.y+.1))*(1.-.22*smoothstep(.022,.008,vein)));
 }
 return o;
}
float4 turtle(float2 u,float ph,float open_){
 float3 s=shine(),skin=float3(.52,.66,.30)*s,shell=float3(.46,.31,.15)*s;float4 o=0.;
 float t=1.-open_;
 float l=min(seg(u,float2(-.26,.22+.05*t),float2(-.30+.06*sin(ph),.05+.16*t)),seg(u,float2(.24,.22+.05*t),float2(.28-.06*sin(ph),.05+.16*t)))-.070*(1.-.35*t);
 ink(o,l,skin*.75);
 ink(o,seg(u,float2(-.38,.18),float2(-.52+.14*t,.14+.03*t))-.030,skin*.8);
 float2 h=lerp(float2(.30,.28),float2(.62,.44),open_);
 ink(o,min(seg(u,float2(.28,.24),h)-.065,el(u-h,float2(.135,.110))),skin);
 ink(o,length(u-h-float2(.050,.030))-.022,.02);
 ink(o,max(abs(length(u-h-float2(.05,.03))-.085)-.008,max(u.y-h.y+.01,h.x+.03-u.x)),skin*.4);
 float d=max(el(u-float2(0.,.20),float2(.46,.42)),.17-u.y);
 // Plates of the shell.
 float2 q=float2(u.x*5.2,(u.y-.17)*5.6);q.x+=.5*fmod(floor(q.y),2.);
 float2 f=abs(frac(q)-.5);float edge=smoothstep(.40,.48,max(f.x,f.y));
 ink(o,d,lerp(shell*(1.+.35*hs(floor(q))),shell*.5,edge)*(.70+.75*smoothstep(.1,.65,u.y)));
 ink(o,max(abs(u.y-.185)-.040,abs(u.x)-.46)-.012,float3(.80,.68,.36)*s*.85);
 return o;
}
float4 penguin(float2 u,float ph,float slide){
 float3 s=shine();float3 black=float3(.10,.12,.17)*s+.01,white=float3(1.,1.,1.)*s,orange=float3(1.,.58,.10)*s;float4 o=0.;
 u=slide>.5?rot(u-float2(0.,.22),-1.48)+float2(.02,.45):rot(u,.13*sin(ph));
 if(slide<.5){
  ink(o,el(u-float2(-.06,.03+.05*max(sin(ph),0.)),float2(.11,.035)),orange);ink(o,el(u-float2(.10,.03+.05*max(-sin(ph),0.)),float2(.11,.035)),orange);
 }else ink(o,seg(u,float2(-.06,.03),float2(-.10,-.05))-.03,orange);
 ink(o,el(u-float2(-.02,.42),float2(.245,.40)),black);
 ink(o,el(u-float2(.07,.36),float2(.170,.31)),white*(.84+.2*u.y));
 ink(o,length(u-float2(.01,.83))-.170,black);
 ink(o,el(u-float2(.085,.80),float2(.085,.10)),white);
 ink(o,max(abs(u.y-.835+.25*(u.x-.15))*2.2+(u.x-.32),.13-u.x)*.6,orange);
 ink(o,length(u-float2(.075,.86))-.024,.01);ink(o,length(u-float2(.082,.868))-.008,1.);
 // A scarf keeps the smallest warm.
 float fl=slide>.5?-1.1:.35+.25*sin(ph*2.);
 ink(o,el(rot(u-float2(-.10,.50),-fl)-float2(0.,-.10),float2(.055,.19)),black*1.7);
 return o;
}

// ---- Who is out ----
float hop(float t){return max(sin(t*3.14159),0.);}
float3 meadow(float2 p,float3 c){
 float3 hz=heaven(float2(p.x,.38));
 if(is(0.)&&nightK()>.5){
  float2 f=p-float2(.52,FEET-.01);c=shade(c,f,.18);AA=1.3/(R.y*.40);
  if(abs(f.x)<.4)c=over(c,fox(f/.40),0.,hz);
 }else if(is(0.)){
  // Three hops, then a rest and a sniff.
  [loop]for(int i=0;i<2;i++){
   float k=float(i),z=i==0?.19:.25,t=T/4.6+k*.47,n=floor(t),q=frac(t),h=min(q*5.,3.),j=frac(h),go=step(q,.6);
   float3 at=trip(t,(floor(h)+smoothstep(.08,.92,j)*go)/3.,.06,-.40+.76*k,.22,3.);float x=at.x,up=hop(saturate((j-.08)/.84))*go;
   float2 f=p-float2(x,FEET+.045-.07*k);c=shade(c,f,z*.45);
   if(abs(f.x)<z){AA=1.3/(R.y*z);c=over(c,rabbit(float2(f.x/at.y,f.y-up*.075)/z,up,1.-go),.12-.12*k,hz);}
  }
 }else if(is(1.)){
  [loop]for(int i=0;i<3;i++){
   float k=float(i),z=.17+.055*k;float4 at=stroll(9.+k*1.7,.5,k*1.37+.9,-.38+.47*k,.17,2.);float2 f=p-float2(at.x,FEET+.075-.055*k);c=shade(c,f,z*.55);
   if(abs(f.x)<z){AA=1.3/(R.y*z);c=over(c,sheep(float2(f.x/at.y,f.y)/z,at.z/(.07*z),at.w),.22-.11*k,hz);}
  }
 }else{
  [loop]for(int i=0;i<2;i++){
   float k=float(i),z=.25+.10*k;float4 at=stroll(12.+k*3.,.42,k*.45+2.*(1.-k),-.36+.44*k,.30,3.);float2 f=p-float2(at.x,FEET+.06-.065*k);c=shade(c,f,z*.6);
   if(abs(f.x)<z*.9){AA=1.3/(R.y*z);c=over(c,cow(float2(f.x/at.y,f.y)/z,at.z/(.07*z),at.w,k+1.),.24-.20*k,hz);}
  }
 }
 return c;
}
float3 flutter(float2 p,float3 c){
 // Butterflies and birds by day, fireflies by night.
 float dk=dayK(),nk=nightK();
 if(gloom()<.5&&nk<.3)[loop]for(int i=0;i<3;i++){
  float k=float(i);float2 q=p-float2(across(T*.05*(k<1.5?1.:-1.)+k*.85+.6,3.1),.42+.05*k+.05*sin(T*1.1+k*2.)+.018*sin(T*3.7+k));
  float fl=.25+.75*abs(sin(T*8.+k*2.));float2 v=float2(abs(q.x)/fl,q.y);
  float d=min(el(v-float2(.014,.008),float2(.014,.012)),el(v-float2(.010,-.009),float2(.010,.009)));
  float3 t=k<.5?float3(1.,.62,.12):k<1.5?float3(.45,.70,1.):float3(1.,.95,.55);
  c=lerp(c,t*light(),smoothstep(.003,-.002,d));c=lerp(c,.05,smoothstep(.0035,.001,seg(q,float2(0.,-.012),float2(0.,.012))));
 }
 if(dk>.2&&nk<.1&&gloom()<.8)[loop]for(int b=0;b<4;b++){
  float k=float(b);float2 q=p-float2(frac(T*.016+.35+k*.022)*3.-1.5,.80+.035*sin(T*.5+k)-.03*abs(k-1.5));
  float fl=.5+.8*sin(T*7.+k*1.7),d=abs(q.y-abs(q.x)*fl*.6)-.0022;
  c=lerp(c,float3(.05,.07,.10),smoothstep(.004,0.,d)*step(abs(q.x),.021)*.85);}
 if(nk>.05&&gloom()<.5)[loop]for(int f=0;f<10;f++){
  float k=float(f);float2 q=p-float2((hs(float2(k,1.))-.5)*2.4+.03*sin(T*.4+k*2.),.12+.34*hs(float2(k,8.))+.02*cos(T*.5+k));
  float pu=pow(.5+.5*sin(T*1.1+k*2.4),3.);c+=float3(1.,.80,.25)*nk*pu*(1.5*exp(-dot(q,q)*50000.)+.18*exp(-dot(q,q)*2500.));}
 return c;
}
float3 desert(float2 p){
 // The air wavers above hot ground.
 float hot=1.-nightK(),near=exp(-abs(p.y-.44)*14.);
 float2 q=p+float2(0.,.006*sin(p.y*150.-T*5.+3.*sin(p.x*9.))*near*hot);
 float3 c=plain(q),s=shine(),hz=heaven(float2(p.x,.38));
 // A pool shimmers far off, and is gone when looked at for long.
 float2 v=(q-float2(.80,.415))*float2(1.,9.);float there=smoothstep(-.25,.35,sin(T*.32+1.))*hot;
 float pool=smoothstep(.24,.17,length(v)+.03*sin(q.x*60.+T*4.));
 c=lerp(c,heaven(float2(q.x,.95-q.y))*1.12+.10*pow(ns(float2(q.x*40.,q.y*260.-T*3.)),3.),pool*there*.85);
 // Two cacti.
 [loop]for(int i=0;i<2;i++){
  float z=i==0?.20:.24;float2 u=(p-float2(i==0?-.46:1.10,FEET+(i==0?.075:.055)))/z;
  if(abs(u.x)>.6||u.y<-.1||u.y>1.2)continue;
  float d=seg(u,float2(0.,0.),float2(0.,.95))-.095;
  d=min(d,min(seg(u,float2(0.,.38),float2(-.27,.42)),seg(u,float2(-.27,.42),float2(-.27,.70)))-.062);
  d=min(d,min(seg(u,float2(0.,.52),float2(.25,.55)),seg(u,float2(.25,.55),float2(.25,.80)))-.058);
  float4 o=0.;AA=1.3/(R.y*z);ink(o,d,float3(.26,.46,.20)*s*(.70+.30*sin(u.x*70.))*(.8+.5*saturate(-u.x*sign(S.x)+.3)));
  c=over(shade(c,u*z,.05),o,i==0?.25:.05,hz);
 }
 float4 at=stroll(12.,.50,.15,-.20,.55,2.);float2 f=p-float2(at.x,FEET-.045);c=shade(c,f,.20);
 AA=1.3/(R.y*.46);if(abs(f.x)<.44)c=over(c,camel(float2(f.x/at.y,f.y)/.46,at.z/(.085*.46),at.w),0.,hz);
 return c;
}
float3 puddle(float2 p,float3 c,float2 at,float2 r,float seed){
 float2 u=(p-at)/r;float d=length(u)-1.+.10*sin(atan2(u.y,u.x)*3.+seed);
 if(d>.3)return c;
 float ring=0.;
 [loop]for(int i=0;i<4;i++){
  float k=float(i)+seed*5.,t=T*1.4+hs(float2(k,1.)),n=floor(t),q=frac(t);
  float2 v=u-(float2(hs(float2(n,k)),hs(float2(k,n+4.)))-.5)*1.3;
  ring+=smoothstep(.07,0.,abs(length(v)-.55*q))*(1.-q);
 }
 float3 w=heaven(float2(p.x,.95-p.y))*.80+light()*.22*ring;
 return lerp(c,w,smoothstep(.06,-.06,d)*.88);
}
float3 pond(float2 p){
 float3 c=plain(p),hz=heaven(float2(p.x,.38));
 c*=is(6.)?.72:.86;
 c=puddle(p,c,float2(.62,FEET-.015),float2(.40,.052),1.);
 c=puddle(p,c,float2(-.28,FEET+.035),float2(.24,.028),2.);
 if(is(4.)){
  [loop]for(int i=0;i<4;i++){
   // Each jumps for joy, sits, and sings.
   float k=float(i),z=k<.5?.13:k<1.5?.21:k<2.5?.17:.15,t=T/(2.6+.5*k)+k*.31,q=frac(t),n=floor(t);
   float side=(fmod(n,2.)<.5?1.:-1.)*(i==1?0.:1.),j=saturate(q/.30),up=i==1?0.:hop(j);
   float x=(k<.5?-.34:k<1.5?.36:k<2.5?.74:1.04)+.075*side*(smoothstep(0.,1.,j)-.5);
   float y=FEET+(k<.5?.045:k<1.5?-.035:k<2.5?-.005:.040);
   float puff=smoothstep(.40,.50,q)*smoothstep(1.,.90,q)*(.5+.5*sin(T*9.+k));
   float2 f=p-float2(x,y);c=shade(c,f,z*.45);
   // A crown of drops where it lands.
   float a=saturate((q-.28)/.20);
   if(i!=1&&a>0.&&a<1.)[loop]for(int d=0;d<6;d++){float g=(float(d)-2.5)*.34;float2 e=f-float2(sin(g)*.13*a,.13*cos(g)*a*(1.-a)*1.9);c+=light()*.55*smoothstep(.007,.003,length(e))*(1.-a);}
   float3 skin=k<.5?float3(.52,.74,.22):k<1.5?float3(.30,.72,.24):k<2.5?float3(.40,.80,.30):float3(.62,.76,.20);
   AA=1.3/(R.y*z);if(abs(f.x)<z*.8)c=over(c,frog((f-float2(0.,up*.13))/z,up,puff,skin,i==1),k<.5?.14:.02,hz);
  }
 }else{
  // The turtle tucks itself away at each flash and comes out again.
  float t=T/6.5,n=floor(t),q=frac(t)*6.5;
  float open_=q<2.6?1.-smoothstep(.05,.30,q):smoothstep(2.8,4.0,q);
  float3 at=trip(t+4.,smoothstep(3.9,6.1,q),.06,-.18,.13,6.);float2 f=p-float2(at.x+.004*sin(T*50.)*(q<1.2?1.:0.),FEET-.030);
  c=shade(c,f,.16);AA=1.3/(R.y*.31);if(abs(f.x)<.28)c=over(c,turtle(float2(f.x/at.y,f.y)/.31,at.z*28.,open_),0.,hz);
  // A frog waits it out under its leaf.
  f=p-float2(1.0,FEET+.03);c=shade(c,f,.08);AA=1.3/(R.y*.17);
  if(abs(f.x)<.16)c=over(c,frog(f/.17,0.,q<1.5?.9:0.,float3(.36,.74,.28),true),.06,hz);
 }
 return c;
}
float3 cold(float2 p){
 float3 c=plain(p),hz=heaven(float2(p.x,.38))*(is(3.)?1.10:1.);
 if(is(5.)){
  [loop]for(int i=0;i<4;i++){
   float k=float(i),z=k<.5?.20:k<1.5?.27:k<2.5?.20:.30;float4 at=stroll(8.,.72,k*.03,k<.5?-.16:k<1.5?.12:.36,.31,2.);
   float x=at.x,y=FEET+(k<.5?.07:-.005),sl=0.,ph=at.z*46.;
   // One of them would rather slide.
   if(i==3){float t=frac(T/11.);x=lerp(-1.9,1.9,t*1.9);y=FEET-.075;sl=1.;at.y=1.;if(t>.53)continue;}
   float2 f=p-float2(x,y);c=shade(c,f,z*(sl>.5?.5:.3));
   if(sl>.5&&f.x<0.&&f.x>-.5&&f.y>-.02){float s=ns(float2(f.x*40.+T*30.,f.y*50.));c+=light()*.5*smoothstep(.62,.80,s)*smoothstep(.09,.0,f.y)*exp(f.x*7.);}
   AA=1.3/(R.y*z);if(abs(f.x)<z*.9)c=over(c,penguin(float2(f.x/at.y,f.y)/z,ph,sl),k<.5?.20:0.,hz);
  }
 }else{
  [loop]for(int i=0;i<2;i++){
   float k=float(i),z=.31+.15*k;float4 at=stroll(14.+k*2.,.40,.3+k*.4,-.28+.70*k,.29,2.);float2 f=p-float2(at.x,FEET+.07-.075*k);c=shade(c,f,z*.35);
   AA=1.3/(R.y*z);if(abs(f.x)<z*.8)c=over(c,deer(float2(f.x/at.y,f.y)/z,at.z/(.08*z),at.w),.42-.32*k,hz);
  }
 }
 return c;
}

float3 rain(float2 p,float3 c){
 bool st=is(6.);float g=st?1.:Force,slant=st?.30:.08;
 float3 tone=lerp(float3(.62,.74,.88),float3(.42,.50,.66),nightK());
 [loop]for(int i=0;i<5;i++){
  float k=float(i);if(k>1.+4.*g)break;
  float z=30.-4.2*k,x=(p.x+p.y*slant)*z+k*13.7,j=floor(x),r=hs(float2(j,k+2.));
  float y=p.y*(1.15-.10*k)+T*(1.7+.35*k)*(.85+.3*r)*(st?1.35:1.)+r*17.;
  float n=floor(y),v=frac(y),on=step(hs(float2(j+n*7.,k)),.35+.50*g);
  float len=.10+.05*k,s=smoothstep(0.,len,v)*smoothstep(len+.012,len,v);
  float w=smoothstep(.5,.0,abs(frac(x)-.5)*(3.4-.35*k));
  c+=tone*s*w*on*(.13+.06*k);
 }
 return lerp(c,grey()*1.25,.10*g*(1.-.5*nightK()));
}
float3 snowfall(float2 p,float3 c){
 [loop]for(int i=0;i<5;i++){
  float k=float(i);if(k>2.+3.*Force)break;
  float z=15.-2.4*k;float2 q=float2(p.x+.05*sin(T*.5+k*2.+p.y*3.),p.y+T*(.075+.026*k))*z+k*11.;
  float2 n=floor(q),v=frac(q)-.5;float r=hs(n+k);
  v-=(float2(hs(n+3.),hs(n+9.))-.5)*.6;
  float s=(.07+.012*k)*(.6+.8*r);
  c=lerp(c,float3(1.15,1.2,1.3)*(light()*.75+.25),smoothstep(s,s*.45,length(v))*step(.35,r)*.9);
 }
 return c;
}

float2 place(float4 at){return float2((at.x-.5*R.x)/R.y,(R.y-at.y)/R.y);}
float4 finish(float3 c,float4 at){
 c=1.-exp(-max(c,0.)*1.65);
 c=lerp(c,c*c*(3.-2.*c),.25);
 return float4(c+(hs(at.xy+frac(T)*61.)-.5)/160.,1.);
}
float4 mild(float4 at:SV_Position):SV_Target{float2 p=place(at);return finish(front(p,flutter(p,meadow(p,plain(p)))),at);}
float4 hot(float4 at:SV_Position):SV_Target{float2 p=place(at);return finish(front(p,desert(p)),at);}
float4 wet(float4 at:SV_Position):SV_Target{
 float2 p=place(at);float3 c=front(p,pond(p));
 if(is(6.)){
  // One soft flash every few seconds, never a flicker.
  float n=floor(T/6.5),q=frac(T/6.5)*6.5;
  if(q<.6){
   float a=(1.-q/.6)*(1.-q/.6),x=.05+.75*hs(float2(n,70.));
   float bx=x+(ns(float2(p.y*7.,n))-.5)*.34+(ns(float2(p.y*27.,n))-.5)*.07;
   float up=smoothstep(.46,.50,p.y),d=abs(p.x-bx);
   c+=float3(.24,.29,.44)*a*(.35+.65*up)+float3(1.,1.05,1.3)*a*up*(.004/(d+.004)*1.6);
  }
 }
 return finish(rain(p,c),at);
}
float4 chill(float4 at:SV_Position):SV_Target{
 float2 p=place(at);float3 c=front(p,cold(p));
 if(is(5.))c=snowfall(p,c);
 else{
  // Banks of mist drift over the plain.
  float3 hz=heaven(float2(p.x,.38))*1.08;
  float f=fbm(float2(p.x*1.4+W*1.5,p.y*4.-W*.3)),f2=fbm(float2(p.x*2.2-W*1.1+9.,p.y*6.));
  c=lerp(c,hz,saturate(.55*smoothstep(.36,.78,f)*smoothstep(.95,.25,p.y)+.26*f2-.10));
 }
 return finish(c,at);
}
