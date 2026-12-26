//! โปรแกรม GLSL ES 3.00 ทั้งหมด

pub const HEAD: &str = "#version 300 es\nprecision highp float;\nprecision highp int;\n";

pub const NOISE: &str = r"
float hash(vec3 p){ p = fract(p*vec3(.1031,.1030,.0973)); p += dot(p, p.yxz+33.33); return fract((p.x+p.y)*p.z); }
float noise(vec3 p){
  vec3 i = floor(p), f = fract(p); f = f*f*(3.-2.*f);
  return mix(mix(mix(hash(i),hash(i+vec3(1,0,0)),f.x),mix(hash(i+vec3(0,1,0)),hash(i+vec3(1,1,0)),f.x),f.y),
             mix(mix(hash(i+vec3(0,0,1)),hash(i+vec3(1,0,1)),f.x),mix(hash(i+vec3(0,1,1)),hash(i+vec3(1,1,1)),f.x),f.y),f.z);
}
float fbm(vec3 p, int n){ float s=0.,a=.5; for(int i=0;i<n;i++){ s+=a*noise(p); p=p*2.03+17.1; a*=.5; } return s; }
";

/// ท้องฟ้า: แผนที่ทางช้างเผือกจริงกับดาวจางเกินแคตตาล็อก ใช้ร่วมกับฉากหลุมดำ
pub const STARFIELD: &str = r"
uniform sampler2D uSky; uniform mat3 uEqu;
// uPixel: มุมต่อหนึ่งพิกเซล (เรเดียน)  uExpose: ค่ารับแสง เพิ่มขึ้นเมื่อซูมเข้า
uniform float uPixel,uExpose,uDeep;
vec3 starLayer(vec3 d, float s, float dens, float seed){
  vec3 p = d*s, c = floor(p);
  float h = hash(c+seed);
  if(h > dens) return vec3(0);
  vec3 at = normalize(c+.25+.5*vec3(hash(c+seed+11.), hash(c+seed+23.), hash(c+seed+37.)));
  float r = length(d-at)/uPixel, m = hash(c+seed+51.);
  return exp(-r*r*1.1)*(.12+.88*m*m*m)*mix(vec3(1.,.8,.6), vec3(.75,.86,1.), hash(c+seed+5.));
}
// นอกทางช้างเผือก: กาแล็กซีไกลๆ เป็นรอยจางรูปไข่
vec3 smudges(vec3 d, float s, float dens, float seed){
  vec3 c = floor(d*s); float h = hash(c+seed);
  if(h > dens) return vec3(0);
  vec3 at = normalize(c+.3+.4*vec3(hash(c+seed+11.), hash(c+seed+23.), hash(c+seed+37.)));
  vec3 n = normalize(vec3(hash(c+seed+41.), hash(c+seed+43.), hash(c+seed+47.))-.5);
  vec3 v = (d-at)*s; v += n*dot(v,n)*(1.+3.*hash(c+seed+53.));
  float r = length(v), m = hash(c+seed+59.);
  float f = (exp(-r*r*60.)*.7+exp(-r*13.)*.45)*smoothstep(.34,.2,length((d-at)*s));
  return f*(.1+.9*m*m*m)*mix(vec3(1.,.76,.5), vec3(.62,.76,1.), hash(c+seed+61.));
}
vec3 sky(vec3 d){
  vec3 q = uEqu*d;
  if(uDeep>.5) return (smudges(q,16.,.3,1.)*.5+smudges(q,37.,.36,7.)*.42+smudges(q,80.,.42,13.)*.32+starLayer(q,230.,.2,5.)*.16)*min(uExpose,1.4);
  vec2 uv = vec2(.5-atan(q.y,q.x)/6.2831853, .5-asin(clamp(q.z,-1.,1.))/3.14159265);
  // ภาพเก็บเป็นรากที่สองของความสว่างจริง
  vec3 c = textureLod(uSky, uv, 0.).rgb; c *= c;
  float glow = dot(c, vec3(.3,.5,.2));
  c = max(c-.012,0.)*vec3(1.06,1.,1.02);
  c *= .9+.25*fbm(q*46.,3);
  // ดาวที่จางกว่าโชติมาตร 9 หนาแน่นตามแถบทางช้างเผือก
  float dens = .05+min(glow*2.2,.75);
  vec3 dust = starLayer(q, 210., dens, 3.)*.5 + starLayer(q, 390., dens, 71.)*.32;
  return c*.8 + dust*uExpose*.8;
}
";

pub const FULL_VS: &str = r"
out vec2 vP;
void main(){ vP = vec2(gl_VertexID==1?3.:-1., gl_VertexID==2?3.:-1.); gl_Position = vec4(vP, .9999, 1.); }
";

pub const SKY_FS: &str = r"
in vec2 vP; out vec4 o;
uniform vec3 uRight,uUp,uFwd; uniform vec2 uTan,uShift; uniform float uBright; uniform vec4 uSun; uniform vec3 uSunC;
void main(){
  vec2 p = (vP-uShift)*uTan;
  vec3 d = normalize(uFwd+uRight*p.x+uUp*p.y), c = sky(d)*uBright;
  if(uSun.w>0.){
    // ดวงอาทิตย์ไกลๆ: ขนาดเชิงมุมจริงกับแสงฟุ้งของเลนส์
    float a = acos(clamp(dot(d,uSun.xyz),-1.,1.)), r = uSun.w, k = clamp(r/.00465,.12,1.);
    c += mix(uSunC,vec3(1),.6)*(4.*smoothstep(r+uPixel,r-uPixel*.5,a) + 1.5*exp(-a/(r*.8+.004)));
    c += uSunC*(.42*exp(-a/.05)+.12*exp(-a/.22))*(.35+.65*k);
  }
  // จุดรบกวนเล็กน้อยกันสีเป็นขั้นในที่มืด
  c += (hash(vec3(gl_FragCoord.xy,1.))-.5)/255.;
  o = vec4(c, 1.);
}
";

/// ดาวจริงจากแคตตาล็อก ขนาดบนจอคงที่ไม่ขึ้นกับระยะกล้อง
pub const STAR_VS: &str = r"
layout(location=0) in vec4 iDir; layout(location=1) in vec3 iColor;
uniform vec3 uRight,uUp,uFwd; uniform vec2 uTan,uShift; uniform float uPx,uLimit,uBright;
out vec3 vC; out float vCore; out float vSize; out float vHalo;
void main(){
  float z = dot(iDir.xyz,uFwd);
  gl_Position = vec4(2.,2.,2.,1.); gl_PointSize = 1.; vC = vec3(0); vCore = 1.; vSize = 1.; vHalo = 0.;
  float f = exp2((uLimit-iDir.w)*1.3288);
  if(z<.05||f<.02) return;
  // ดาวสว่างโตขึ้นเหมือนแสงฟุ้งในกล้อง ดาวจางเหลือแค่จุดหรี่
  float want = (.62+.34*log2(1.+f*.6))*uPx, core = max(want,.62);
  float peak = (1.-exp(-1.25*pow(f,.72)))*min(1.,want*want/(core*core)+.15);
  vHalo = smoothstep(12.,160.,f);
  vC = iColor*peak*uBright; vCore = core; vSize = ceil(core*(5.+16.*vHalo)+2.);
  gl_PointSize = vSize;
  gl_Position = vec4(vec2(dot(iDir.xyz,uRight),dot(iDir.xyz,uUp))/(z*uTan)+uShift, .9999, 1.);
}
";

pub const STAR_FS: &str = r"
in vec3 vC; in float vCore; in float vSize; in float vHalo; out vec4 o;
void main(){
  vec2 q = (gl_PointCoord-.5)*vSize; float r = length(q)/vCore;
  float edge = smoothstep(1.,.6,length(gl_PointCoord-.5)*2.);
  float core = exp(-r*r*.9);
  vec3 c = mix(vC, vec3(dot(vC,vec3(.34))), core*.55)*core*1.35;
  c += vC*(.16*exp(-r*.75)+.10*vHalo*exp(-r*.28))*edge;
  o = vec4(c,1.);
}
";

/// ตามรอยแสงรอบหลุมดำแบบชวาร์ซชิลด์ (หน่วยของรัศมีชวาร์ซชิลด์)
/// ความเร่งที่ใช้ -1.5 h² r / r⁵ ให้เส้นทางเดียวกับจีโอเดสิกของแสง
pub const HOLE_FS: &str = r"
in vec2 vP; out vec4 o;
uniform vec3 uEye,uRight,uUp,uFwd,uSource; uniform vec2 uTan,uShift;
uniform float uTime,uDisk,uBeam,uHasSource,uMass; uniform int uSteps;
vec3 heat(float t){ return t<.5 ? mix(vec3(.75,.12,.02), vec3(1.,.55,.2), t*2.) : mix(vec3(1.,.55,.2), vec3(1.,.93,.85), min(1.,(t-.5)*2.)); }
float swirl(vec3 p, float r, float t){
  float w = 1.35*pow(r,-1.5)*t; float c=cos(w), s=sin(w);
  vec3 q = vec3(c*p.x-s*p.z, 0., s*p.x+c*p.z);
  float a = atan(q.z,q.x);
  return fbm(vec3(r*2.6, cos(a)*2.2, sin(a)*2.2),4)*.65 + noise(vec3(r*9., cos(a)*3., sin(a)*3.))*.35;
}
vec4 disk(vec3 p, vec3 dir){
  float r = length(p);
  if(r<3.||r>12.) return vec4(0);
  float T=26., f=fract(uTime/T), g=fract(uTime/T+.5);
  float n = mix(swirl(p,r,f*T+40.), swirl(p,r,g*T+90.), abs(2.*f-1.));
  float edge = smoothstep(3.,3.5,r)*smoothstep(12.,7.5,r);
  float temp = pow(3./r,.75);
  vec3 v = normalize(vec3(p.z,0.,-p.x))*sqrt(.5/(r-1.));
  float dop = sqrt(1.-1.5/r)/(1.+dot(v,dir));
  dop = mix(1., dop, uBeam);
  float b = edge*(.25+1.5*n*n)*pow(temp,1.4)*pow(dop,3.)*uDisk*2.;
  return vec4(heat(clamp(temp*dop*.78,0.,1.))*b, clamp(edge*(.35+n),0.,.95)*min(uDisk*2.,1.));
}
vec3 source(vec3 d){
  if(uHasSource<.5) return vec3(0);
  vec3 u = normalize(cross(uSource, vec3(0,1,0))), w = cross(u,uSource);
  if(dot(d,uSource)<0.) return vec3(0);
  vec2 q = vec2(dot(d,u), dot(d,w)*1.5)/.06;
  float r = length(q), a = atan(q.y,q.x);
  float arm = .5+.5*cos(2.*a-5.*log(r+.12));
  return (vec3(1.,.82,.5)*exp(-r*r*5.)*1.8 + vec3(.45,.68,1.)*exp(-r*1.5)*(.25+arm))*1.5*smoothstep(3.2,2.,r);
}
void main(){
  vec2 q = (vP-uShift)*uTan;
  vec3 dir = normalize(uFwd+uRight*q.x+uUp*q.y), p = uEye/uMass;
  vec3 col = vec3(0); float keep = 1.;
  vec3 hv = cross(p,dir); float h2 = dot(hv,hv);
  bool lost = false;
  for(int i=0;i<uSteps;i++){
    float r = length(p);
    if(r<1.){ lost=true; break; }
    if(r>14. && dot(p,dir)>0.) break;
    float dt = r>16. ? (r-15.)*.7+.5 : clamp(.11*(r-.8),.025,1.1);
    vec3 acc = -1.5*h2*p/pow(r,5.);
    vec3 nd = dir+acc*dt, np = p+(dir+.5*acc*dt)*dt;
    if(uDisk>.01 && p.y*np.y<0.){
      vec3 hit = mix(p,np,p.y/(p.y-np.y));
      vec4 d = disk(hit, normalize(dir));
      col += keep*d.rgb; keep *= 1.-d.a;
      if(keep<.03) break;
    }
    p = np; dir = nd;
  }
  if(!lost){ vec3 d = normalize(dir); col += keep*(sky(d)*(uHasSource>.5?.75:1.)+source(d)); }
  o = vec4(1.-exp(-col*1.25),1.);
}
";

/// จำนวนรอบของวงวนบางวงส่งมาเป็น uniform คอมไพเลอร์ของ Windows จะได้ไม่คลี่ออกเป็นโค้ดยาวซึ่งทำให้เปิดเกมครั้งแรกช้าหลายวินาที
pub const SPHERE_VS: &str = r"
layout(location=0) in vec3 aPos; uniform int uThree;
uniform mat4 uVP; uniform vec3 uPos,uScale; uniform mat3 uRot; uniform float uLumpy,uSeed,uGrow;
centroid out vec3 vObj,vWorld,vN;
float bumpy(vec3 p){
  float n = fbm(p*1.25+uSeed*3.1,3)-.44;
  float dent = 0.;
  for(int i=0;i<4;i++){
    vec3 c = normalize(vec3(hash(vec3(float(i),uSeed,1.)),hash(vec3(float(i),uSeed,2.)),hash(vec3(float(i),uSeed,3.)))-.5);
    float d = distance(p,c); dent -= .22*smoothstep(.55,.1,d);
  }
  return 1.+uLumpy*(n*2.6+dent+ .25*(fbm(p*5.+uSeed,2)-.4));
}
void main(){
  vec3 p = aPos; vec3 n = p/uScale;
  if(uLumpy>0.){
    vec3 t = normalize(abs(p.y)<.9 ? cross(p,vec3(0,1,0)) : cross(p,vec3(1,0,0))), b = cross(p,t);
    float e=.02; vec3 p1=normalize(p+t*e), p2=normalize(p+b*e);
    mat3 at = mat3(p,p1,p2);
    for(int i=0;i<uThree;i++) at[i] *= bumpy(at[i])*uScale;
    vec3 a0=at[0], a1=at[1], a2=at[2];
    n = cross(a1-a0,a2-a0); if(dot(n,p)<0.) n=-n;
    p = a0;
  } else p *= uScale;
  vObj = aPos; vN = uRot*normalize(n); vWorld = uPos+uRot*(p*uGrow);
  gl_Position = uVP*vec4(vWorld,1.);
}
";

/// ผิวดาวแยกเป็นสามชุดตามค่า SET เพื่อให้แต่ละชุดคอมไพล์เร็ว: 0 แผนที่และสีพื้น 1 หินและน้ำแข็ง 2 ลายที่คำนวณขึ้น
pub const SPHERE_SETS: [&str; 3] = ["#define SET 0\n", "#define SET 1\n", "#define SET 2\n"];
pub const SPHERE_FS: &str = r"
centroid in vec3 vObj,vWorld,vN; out vec4 o;
uniform int uThree,uCells; uniform int uGrain; uniform int uKind; uniform vec3 uEye,uLight,uC1,uC2,uPos,uScale; uniform mat3 uRot;
uniform float uAmbient,uTime,uAlpha,uLon0,uSeed,uHasTex,uCut; uniform sampler2D uTex,uTex2;
uniform vec4 uShade; uniform vec2 uRing,uUmbra; uniform vec3 uDusk; uniform float uHasRing; uniform vec4 uAir;
uniform int uRich; uniform sampler2D uTex3; uniform vec2 uVeil;
vec2 mapUv(vec3 p){ return vec2((atan(-p.z,p.x)-uLon0)/6.2831853, .5-asin(clamp(p.y,-1.,1.))/3.14159265); }
vec3 pick(sampler2D s, vec2 uv){
  vec2 dx=dFdx(uv), dy=dFdy(uv);
  dx.x -= round(dx.x); dy.x -= round(dy.x);
  return textureGrad(s, uv, dx, dy).rgb;
}
#if SET==1
float crater(vec3 p, float s){
  vec3 q=p*s, c=floor(q); float v=0.;
  for(int i=0;i<uCells;i++){
    vec3 k=c+vec3(i%3-1,(i/3)%3-1,i/9-1); float h=hash(k+uSeed);
    if(h<.45) continue;
    vec3 m=k+vec3(hash(k+1.),hash(k+2.),hash(k+3.)); float r=.15+.45*hash(k+4.); float d=distance(q,m)/r;
    // ขอบหลุมมนและค่อยๆ ลาดออก
    v += mix((d*d-1.)*.5, .2*exp(-(d-1.)*4.), smoothstep(.8,1.15,d));
  }
  return v;
}
float relief(vec3 p){
  vec3 size=vec3(2.6,6.,13.), deep=vec3(.5,.28,.14); float v=fbm(p*9.+uSeed,4)*.55;
  for(int i=0;i<uThree;i++) v+=crater(p,size[i])*deep[i];
  if(uRich>0) v+=(fbm(p*46.+uSeed,4)-.47)*.13;
  if(uRich>1) v+=crater(p,31.)*.07;
  return v;
}
#endif
#if SET==0
// ความนูนจากความสว่างของแผนที่ เห็นชัดเมื่อแสงเฉียง (จำลอง ไม่ใช่ข้อมูลความสูงจริง)
vec3 emboss(sampler2D s, vec3 p, vec2 uv, vec3 N, float deep){
  vec2 texel=1./vec2(textureSize(s,0)); vec2 dx=dFdx(uv), dy=dFdy(uv); dx.x-=round(dx.x); dy.x-=round(dy.x);
  vec2 e=max(texel*.8,vec2(max(abs(dx.x),abs(dy.x)),max(abs(dx.y),abs(dy.y)))*.7);
  float c=max(length(p.xz),.05), lod=max(0.,log2(max(e.x/texel.x,e.y/texel.y)));
  const vec3 k=vec3(.3,.5,.2);
  float u=dot(textureLod(s,uv+vec2(e.x,0.),lod).rgb-textureLod(s,uv-vec2(e.x,0.),lod).rgb,k)/(12.566*e.x*c);
  float v=dot(textureLod(s,uv-vec2(0.,e.y),lod).rgb-textureLod(s,uv+vec2(0.,e.y),lod).rgb,k)/(6.283*e.y);
  vec3 east=normalize(vec3(p.z,0.,-p.x)+1e-5), north=normalize(vec3(0.,1.,0.)-p*p.y+1e-5);
  vec2 g=vec2(u,v)*deep; g/=1.+length(g)*.8;
  return normalize(N-uRot*(east*g.x+north*g.y));
}
// รายละเอียดเล็กกว่าพิกเซลของแผนที่ ปรากฏเมื่อซูมใกล้ (จำลอง ไม่ใช่ข้อมูลจริง)
void grain(vec3 p, vec2 uv, inout vec3 col, inout vec3 N){
  if(uGrain==0) return;
  vec3 fw=fwidth(p); float px=max(length(fw),1e-6);
  float k=smoothstep(.7,3.5,6.2831853/float(textureSize(uTex,0).x)/px);
  if(k<=0.) return;
  // เน้นลายจริงในแผนที่ก่อน: ส่วนต่างจากภาพเบลอของตัวมันเอง
  vec3 soft=textureLod(uTex,uv,3.).rgb, fine=pick(uTex,uv).rgb;
  col*=clamp(1.+k*1.1*(fine-soft)/(soft+.12),.45,1.7);
  float e=max(px,.0006);
  if(uGrain==2){
    vec3 q=vec3(p.x*26.,p.y*150.,p.z*26.);
    col*=1.+k*.2*(fbm(q+2.*fbm(p*18.,2),4)-.47); return;
  }
  col*=1.+k*(.42*(fbm(p*120.,4)-.47)+.22*(noise(p*900.)-.5)*smoothstep(.0016,.0005,px));
  vec3 t=normalize(cross(p,vec3(.13,1.,.21))), b=cross(p,t);
  mat3 at=mat3(p,p+t*e,p+b*e); vec3 h;
  for(int i=0;i<uThree;i++) h[i]=fbm(at[i]*70.,6)*.02;
  vec3 g=uRot*(t*(h[1]-h[0])+b*(h[2]-h[0]))/e; N=normalize(N-g*k*.35);
}
#endif
float shadeOf(vec3 L){
  if(uShade.w<=0.) return 1.;
  vec3 to = uShade.xyz-vWorld; float along = dot(to,L);
  if(along<=0.) return 1.;
  float d = length(to-L*along);
  if(uUmbra.y>0.) return smoothstep(uUmbra.x, uUmbra.y, d);
  return smoothstep(uShade.w*.25, uShade.w*2.1, d);
}
void main(){
  if(uCut>.5 && vObj.x>0. && vObj.z>0.) discard;
  vec3 V=normalize(uEye-vWorld), N=normalize(vN), L=normalize(uLight-vWorld);
  if(!gl_FrontFacing) N=-N;
  float ndv=max(dot(N,V),0.);
  vec3 p=vObj; vec3 col; 
#if SET==2
  if(uKind==5){
    float t=uTime*.05;
    float g=fbm(p*7.+vec3(0,t,0),5), big=fbm(p*2.4-vec3(t*.6),4), cells=noise(p*34.+vec3(0,t*7.,0));
    float v=.55+.75*(g-.35)+.5*(big-.42)+.16*(cells-.5);
    if(uRich>0){ float f=1.-abs(2.*fbm(p*15.+vec3(t,g*2.,0.),5)-.94); v+=.20*(f-.72)+.13*(noise(p*92.+vec3(0.,t*11.,0.))-.5); }
    vec3 hot=mix(uC1,vec3(1.,.97,.86),.62), dark=uC1*uC1*vec3(.8,.55,.5);
    col=mix(dark,uC1,smoothstep(.25,.6,v)); col=mix(col,hot,smoothstep(.58,1.05,v));
    float band=smoothstep(.62,.2,abs(p.y))*smoothstep(.02,.1,abs(p.y));
    float s=smoothstep(.715-.09*uC2.x,.75-.09*uC2.x,fbm(p*9.+9.,3))*band*step(.01,uC2.x);
    col=mix(col,dark*.35,s*.85);
    col*=.62+.55*pow(ndv,.55);
    o=vec4(col*1.12,1.); return;
  }
  if(uKind==11){
    float n=fbm(p*5.,5)*.6+fbm(p*16.+7.,4)*.4; n=clamp((n-.3)*3.2,0.,1.);
    col=n<.33?mix(vec3(.03,.07,.38),vec3(.12,.5,.9),n*3.):n<.66?mix(vec3(.12,.5,.9),vec3(.98,.84,.4),(n-.33)*3.):mix(vec3(.98,.84,.4),vec3(.72,.1,.05),(n-.66)*3.);
    o=vec4(col*(.62+.5*ndv),1.); return;
  }
#endif
  if(uKind==10){ o=vec4(uC1,1.); return; }
  if(uKind==6){ float r=pow(1.-ndv,2.4); o=vec4(uC1*(r*.95+.05)*uAlpha, 1.); return; }
  float ndl=dot(N,L); float lit=1.; float spec=0.; vec3 glow=vec3(0); float alpha=1.;
#if SET==0
  if(uKind==1){
    vec2 uv=mapUv(p);
    // เมฆของดาวก๊าซไหลวนช้าๆ เมื่อเข้าใกล้
    if(uRich>0&&uGrain==2){ float t=uTime*.012; vec3 q=vec3(p.x*7.,p.y*24.,p.z*7.); vec2 w=vec2(fbm(q+vec3(t,0.,3.),4),fbm(q+vec3(7.,t,1.),4))-.47; uv+=w*vec2(.0065,.0032)*(1.-smoothstep(.8,1.,abs(p.y))); }
    col=mix(uC2, pick(uTex,uv)*uC1, uHasTex);
    if(uHasTex>.5){ if(uRich>0&&uGrain==1) N=emboss(uTex,p,uv,N,.0075); else if(uRich>0&&uGrain==2) N=emboss(uTex,p,uv,N,.0016); grain(p,uv,col,N); ndl=dot(N,L); }
  }
  else if(uKind==7){
    vec2 uv=mapUv(p); col=mix(vec3(.1,.22,.42), pick(uTex,uv)*1.12, uHasTex);
    float sea=smoothstep(.03,.16,col.b-col.r);
    spec=sea*pow(max(dot(reflect(-L,N),V),0.),42.)*.55;
    if(uHasTex>.5&&sea<.5){ if(uRich>0) N=emboss(uTex,p,uv,N,.0032*(1.-sea)); grain(p,uv,col,N); ndl=dot(N,L); }
    if(uRich>0&&uHasTex>.5){
      // ทะเลสะท้อนฟ้าที่มุมเฉียง มีคลื่นรบกวนประกายแดด และเมฆทอดเงาลงพื้น
      float wave=.7+.6*noise(p*420.)*noise(p*150.);
      spec=sea*(pow(max(dot(reflect(-L,N),V),0.),90.)*.62+pow(max(dot(reflect(-L,N),V),0.),14.)*.12)*wave;
      col+=sea*vec3(.10,.19,.30)*pow(1.-ndv,3.)*max(ndl,0.);
      col*=mix(vec3(1.),vec3(.72,.86,1.02),sea*.35);
      if(uVeil.y>.5){
        vec3 l=transpose(uRot)*L; vec3 q=normalize(p+l*.011/max(ndl,.18)); float c=cos(uVeil.x), s=sin(uVeil.x); q=vec3(c*q.x-s*q.z,q.y,s*q.x+c*q.z);
        float k=smoothstep(.12,.95,textureLod(uTex3,mapUv(q),1.).r); col*=1.-.62*k*smoothstep(0.,.25,ndl); spec*=1.-k;
      }
    }
    glow=pick(uTex2,uv)*smoothstep(.12,-.18,ndl)*1.5*uHasTex; glow*=smoothstep(.12,.4,glow.r+glow.g)*vec3(1.2,1.,.75);
  }
  else if(uKind==8){ vec3 c=pick(uTex,mapUv(p)); if(uC2.x>.5){col=c;alpha=uHasTex;} else {col=vec3(1);alpha=smoothstep(.12,.95,c.r)*.92*uHasTex;
    if(uRich>0&&uHasTex>.5){ N=emboss(uTex,p,mapUv(p),N,.0085); ndl=dot(N,L); float f=fbm(p*70.,4); alpha*=clamp(.62+.8*f+c.r*.35,0.,1.); col*=.93+.14*f; } } }
  else col=uC1;
#elif SET==1
  {
    float e=.012; vec3 t=normalize(cross(p,vec3(.13,1.,.21))), b=cross(p,t);
    mat3 at=mat3(p,normalize(p+t*e),normalize(p+b*e)); vec3 h;
    for(int i=0;i<uThree;i++) h[i]=relief(at[i]);
    float h0=h[0], h1=h[1], h2=h[2];
    float k=uKind==3?.028:.045;
    vec3 g=uRot*(t*(h1-h0)+b*(h2-h0))/e*k; N=normalize(N-g); ndl=dot(N,L);
    float m=fbm(p*3.+uSeed*2.,5);
    col=mix(uC2,uC1,smoothstep(.3,.62,m+h0*.12));
    if(uKind==3){ float c=abs(fbm(p*4.5+uSeed,4)-.47); col=mix(uC2*.8,col,smoothstep(0.,.035,c)*.5+.5); }
    col*=.82+.36*fbm(p*22.,3);
    if(uRich>0){ float b=noise(p*64.+uSeed); col*=mix(1.,.62+.62*b,.35); col*=.80+.40*smoothstep(-.3,.35,h0); }
  }
#else
  if(uKind==4){
    float w=fbm(vec3(p.x*2.,p.y*5.,p.z*2.)+uSeed,4); float b=sin(p.y*17.+w*5.)*.5+.5;
    col=mix(uC2,uC1,b*.75+.25*fbm(vec3(p.x*3.,p.y*22.,p.z*3.),3));
  }
  else if(uKind==9){
    float c=abs(fbm(p*3.4+vec3(0,uTime*.02,0),5)-.46); float hot=smoothstep(.085,.0,c);
    col=uC1*.42; glow=mix(uC1*.42,vec3(1.,.9,.6),hot)*(.45+.75*hot);
  }
  else col=uC1;
#endif
  float day=smoothstep(-.06,1.,ndl); day=mix(max(ndl,0.),day,.35);
  float sh=shadeOf(L);
  if(uHasRing>.5){
    vec3 lo=transpose(uRot)*L, po=transpose(uRot)*(vWorld-uPos); float s=-po.y/lo.y;
    if(s>0.){ float r=length(po.xz+lo.xz*s); if(r>uRing.x&&r<uRing.y){ float u=(r-uRing.x)/(uRing.y-uRing.x); day*=1.-.72*smoothstep(.0,.1,u)*smoothstep(1.,.93,u)*(1.-.8*smoothstep(.035,.0,abs(u-.72))); } }
  }
  vec3 c=col*(day*1.18*mix(uDusk,vec3(1),sh)+uAmbient)+glow+spec*sh*vec3(1.,.95,.85);
  if(uRich>0&&(uKind==7||(uKind==8&&uC2.x<.5))){
    // แสงเช้าและเย็นผ่านอากาศหนา จึงเหลือสีส้มแดงตรงรอยต่อกลางวันกลางคืน
    float low=dot(normalize(vN),L); c*=mix(vec3(1.),vec3(1.28,.74,.48),smoothstep(-.08,.02,low)*smoothstep(.26,.04,low)*.85);
  }
  if(uAir.a>0.) c+=uAir.rgb*pow(1.-ndv,3.)*.5*smoothstep(-.25,.5,dot(normalize(vN),L))*sh;
  o=vec4(c*alpha,alpha);
}
";

/// เปลือกบรรยากาศ: คิดจากระยะที่เส้นสายตาเฉียดผิวดาว
pub const AIR_FS: &str = r"
centroid in vec3 vObj,vWorld,vN; out vec4 o;
uniform vec3 uEye,uLight,uPos,uScale; uniform mat3 uRot; uniform vec4 uAir; uniform vec4 uShade; uniform int uRich;
void main(){
  mat3 inv=transpose(uRot);
  vec3 e=(inv*(uEye-uPos))/uScale, d=normalize((inv*(vWorld-uEye))/uScale);
  float s=-dot(e,d); vec3 near=e+d*s; float r=length(near);
  // เหลื่อมเข้าใต้ขอบดาวเล็กน้อย ไม่ให้เห็นรอยต่อเป็นจุด
  float g=exp(-max(r-1.,0.)/(uAir.a*.5))*.5*smoothstep(.975,1.,r);
  vec3 L=normalize(inv*(uLight-uPos));
  float day=dot(normalize(near),L);
  g*=smoothstep(-.35,.55,day);
  vec3 tint=uAir.rgb;
  if(uRich>0&&uAir.b>uAir.r) tint=mix(tint,vec3(1.,.46,.2),smoothstep(.22,-.2,day)*.75)*(1.+.25*smoothstep(.2,.9,day));
  o=vec4(tint*g,1.);
}
";

pub const DOT_VS: &str = r"
layout(location=0) in vec4 iPos; layout(location=1) in vec4 iColor; layout(location=2) in float iSpin;
uniform mat4 uVP,uModel; uniform vec3 uRight,uUp,uEye; uniform float uScaleK,uAlpha,uTime,uPx;
out vec2 vQ; out vec4 vC;
void main(){
  vec2 q=vec2((gl_VertexID&1)*2-1, (gl_VertexID>>1)*2-1);
  float w=iSpin*uTime, c=cos(w), s=sin(w); vec3 p=iPos.xyz;
  p=vec3(c*p.x+s*p.z, p.y, -s*p.x+c*p.z);
  vec3 wp=(uModel*vec4(p,1.)).xyz;
  float depth=max(length(wp-uEye),1e-3), size=iPos.w*uScaleK*.5;
  // ไม่ให้เล็กกว่าหนึ่งพิกเซล แต่หรี่ลงแทน
  float least=uPx*depth*1.1, big=max(size,least); float dim=min(1.,(size*size)/(least*least)+.12);
  wp+=(uRight*q.x+uUp*q.y)*big;
  vQ=q; vC=vec4(iColor.rgb,iColor.a*uAlpha*(size<least?dim:1.));
  gl_Position=uVP*vec4(wp,1.);
}
";

pub const DOT_FS: &str = r"
in vec2 vQ; in vec4 vC; out vec4 o;
void main(){ float r=dot(vQ,vQ); if(r>1.) discard; float f=exp(-r*5.)-.0067; f+=.55*exp(-r*38.); o=vec4(vC.rgb*vC.a*f,1.); }
";

pub const LINE_VS: &str = r"
layout(location=0) in vec3 iA; layout(location=1) in vec3 iB; layout(location=2) in vec4 iCa; layout(location=3) in vec4 iCb; layout(location=4) in float iW;
uniform mat4 uVP; uniform vec2 uView;
out vec4 vC; out float vS; out float vW;
void main(){
  float e=float(gl_VertexID>>1), s=float((gl_VertexID&1)*2-1);
  vec4 a=uVP*vec4(iA,1.), b=uVP*vec4(iB,1.);
  const float n=.001;
  if(a.w<n&&b.w<n){ gl_Position=vec4(2,2,2,1); return; }
  if(a.w<n) a=mix(a,b,(n-a.w)/(b.w-a.w)); if(b.w<n) b=mix(b,a,(n-b.w)/(a.w-b.w));
  vec2 d=(b.xy/b.w-a.xy/a.w)*uView; float l=length(d); vec2 dir=l>1e-4?d/l:vec2(1,0);
  vec4 p=mix(a,b,e); float w=iW*.5+.8;
  p.xy+=vec2(-dir.y,dir.x)*s*w/uView*2.*p.w;
  vC=mix(iCa,iCb,e); vS=s*w; vW=iW*.5; gl_Position=p;
}
";

pub const LINE_FS: &str = r"
in vec4 vC; in float vS; in float vW; out vec4 o;
void main(){ float k=clamp(vW+.5-abs(vS),0.,1.)*vC.a; o=vec4(vC.rgb*k,k); }
";

pub const TRI_VS: &str = r"
layout(location=0) in vec3 aPos; layout(location=1) in vec3 aN; layout(location=2) in vec4 aC;
uniform mat4 uVP; out vec3 vW,vN; out vec4 vC;
void main(){ vW=aPos; vN=aN; vC=aC; gl_Position=uVP*vec4(aPos,1.); }
";

pub const TRI_FS: &str = r"
in vec3 vW,vN; in vec4 vC; out vec4 o; uniform vec3 uLight,uEye; uniform float uAmbient; uniform int uRich;
void main(){
  float k=1.; vec3 add=vec3(0);
  if(dot(vN,vN)>.01){ vec3 N=normalize(vN), V=normalize(uEye-vW); if(dot(N,V)<0.) N=-N; vec3 L=normalize(uLight-vW);
    k=max(dot(N,L),0.)*.75+uAmbient+.12+pow(max(dot(reflect(-L,N),V),0.),24.)*.35;
    if(uRich>0){ vec3 R=reflect(-V,N); float f=pow(1.-max(dot(N,V),0.),4.); add=vec3(.55,.66,.85)*(f*.16+.035*smoothstep(-.2,.9,R.y))*(.35+uAmbient*4.)+vec3(1.,.95,.86)*pow(max(dot(R,L),0.),120.)*.9; } }
  o=vec4((vC.rgb*k+add*(.3+.7*vC.rgb))*vC.a,vC.a);
}
";

pub const RING_VS: &str = r"
uniform mat4 uVP; uniform vec3 uPos; uniform mat3 uRot; uniform float uOuter; out vec2 vP; out vec3 vW;
void main(){ vP=vec2((gl_VertexID&1)*2-1,(gl_VertexID>>1)*2-1)*uOuter; vW=uPos+uRot*vec3(vP.x,0.,vP.y); gl_Position=uVP*vec4(vW,1.); }
";

pub const RING_FS: &str = r"
in vec2 vP; in vec3 vW; out vec4 o;
uniform int uKind; uniform float uInner,uOuter,uAlpha,uTime,uPlanet,uHasTex; uniform vec3 uC1,uLight,uPos,uEye; uniform mat3 uRot; uniform sampler2D uTex; uniform int uRich;
void main(){
  float r=length(vP); if(r<uInner||r>uOuter) discard;
  float u=(r-uInner)/(uOuter-uInner), a=atan(vP.y,vP.x); vec3 c=uC1; float k=1.;
  float aa=fwidth(r)/(uOuter-uInner)+1e-4;
  vec3 L=normalize(uLight-vW);
  if(uKind==0){
    vec4 t=texture(uTex,vec2(u,.5)); c=t.rgb*1.25; k=t.a*uHasTex;
    vec3 n=uRot*vec3(0,1,0); float same=dot(n,L)*dot(n,normalize(uEye-vW));
    c*=same>0.?1.:.45;
    if(uRich>0){
      // ริ้วย่อยนับพันวงและเม็ดน้ำแข็งเมื่อมองใกล้
      float w=fwidth(r), f=0.; f+=(noise(vec3(r*230.,1.,2.))-.5)*smoothstep(.006,.0015,w); f+=(noise(vec3(r*760.,4.,1.))-.5)*smoothstep(.0018,.0005,w);
      float ice=noise(vec3(vP*1500.,1.)); f+=(ice-.5)*smoothstep(.0009,.0002,w);
      k*=clamp(1.+.75*f,.2,1.5); c*=1.+.22*f;
    }
  } else if(uKind==1){
    float b=0.; b+=smoothstep(.02+aa,.0,abs(u-.98)); for(int i=0;i<7;i++){ float q=hash(vec3(float(i),2.,5.))*.95; b=max(b,smoothstep(.008+aa,.0,abs(u-q))*.55); }
    k=b*.8+.05;
  } else if(uKind==2){
    float w=a-uTime*1.1*pow(max(r,.1),-1.5); float n=fbm(vec3(cos(w)*2.5,sin(w)*2.5,r*4.),4), m=noise(vec3(r*22.,1.,3.));
    float e=smoothstep(0.,.06,u)*smoothstep(1.,.55,u);
    c=mix(vec3(1.,.95,.85),uC1,smoothstep(0.,.35,u))*(.5+n)*(1.2-.75*u); k=e*(.45+.55*n)*(.75+.35*m);
  } else if(uKind==3){
    float n=fbm(vec3(cos(a)*7.,sin(a)*7.,r*7.),5); k=smoothstep(0.,.18,u)*smoothstep(1.,.86,u)*smoothstep(.18,.5,n);
  } else { float e=smoothstep(.02+aa,0.,min(u,1.-u)); k=(uInner<=0.?.55:.5)+.5*e; }
  if(uPlanet>0.){ vec3 d=uPos-vW; float s=dot(d,L); if(s>0.){ float q=length(d-L*s); c*=mix(.06,1.,smoothstep(uPlanet*.96,uPlanet*1.02,q)); } }
  k*=uAlpha; o=vec4(c*k,k);
}
";

/// ก๊าซเรืองแสง: เดินตามแนวสายตาผ่านทรงกลมรัศมีหนึ่ง แล้วสะสมแสงกับฝุ่นที่บัง
pub const FOG_VS: &str = r"
layout(location=0) in vec3 aPos;
uniform mat4 uVP; uniform vec3 uPos; uniform float uR; uniform mat3 uRot;
out vec3 vW;
void main(){ vW = uPos+uRot*(aPos*uR*1.02); gl_Position = uVP*vec4(vW,1.); }
";

pub const FOG_FS: &str = r"
precision highp sampler3D;
in vec3 vW; out vec4 o;
uniform sampler3D uNoise; uniform vec3 uEye,uPos; uniform mat3 uRot; uniform float uR,uPower,uHeat,uTime; uniform int uKind,uSteps;
vec4 N(vec3 p){ return textureLod(uNoise,p,0.); }
vec3 em; float ab;
void medium(vec3 p){
  float l=length(p); vec3 u=p/max(l,1e-3); em=vec3(0); ab=0.;
  if(uKind==0){
    float r=length(p*vec3(1.,.8,1.));
    vec4 n=N(p*.8), k=N(u*.55+vec3(.3)), q=N(u*1.7+vec3(0.,r*.25,0.));
    float R=r+(n.r-.5)*.3;
    float a=exp(-pow((R-.36)/.12,2.)), b=exp(-pow((R-.6)/.1,2.)), h=exp(-pow((r-.86)/.08,2.));
    float side=1.-.93*smoothstep(.3,.85,abs(u.y));
    float knot=smoothstep(.42,.72,q.g);
    a*=(.35+1.1*n.g)*side; b*=(.25+1.5*knot*k.r*1.6)*side;
    em=vec3(.12,.55,.62)*a*2.2+mix(vec3(1.,.42,.16),vec3(.95,.2,.2),n.b)*b*2.5+vec3(.6,.2,.2)*h*.5*n.g*side+vec3(.18,.42,.66)*.8*exp(-r*r*9.);
    ab=b*1.6*knot;
  } else if(uKind==1){
    vec3 w=(N(p*.33+.1).rgb-.5);
    vec3 q=p+w*.75;
    float n=N(q*.55).r, m=N(q*1.4+.4).g, fine=N(q*3.1).a;
    float cave=length(p-vec3(.06,.05,.1));
    float d=smoothstep(.36,.78,n*.72+m*.3+fine*.12+.2-l*.42)*smoothstep(1.,.62,l);
    d*=smoothstep(.04,.42,cave+(m-.5)*.4);
    float lit=1./(1.+cave*cave*9.);
    vec3 c=mix(vec3(.9,.16,.2),vec3(1.,.48,.5),lit); c=mix(c,vec3(.45,.8,.85),smoothstep(.45,.95,lit)*.65); c=mix(c,vec3(.32,.36,.85),smoothstep(.55,.95,l)*.5);
    float dust=smoothstep(.52,.74,N(q*.8+.7).b)*smoothstep(.12,.4,cave);
    em=c*d*(.35+3.6*lit)*(.6+.9*fine)*(1.-.85*dust)*2.8; ab=dust*6.*smoothstep(1.,.7,l)+d*1.2;
  } else if(uKind==2){
    vec4 n=N(p*.75+.2), q=N(p*2.3);
    float R=l+(n.r-.5)*.34;
    float shell=exp(-pow((R-.8)/.085,2.)), body=exp(-pow((R-.5)/.26,2.));
    float web=pow(1.-abs(q.a*2.-1.),3.);
    vec3 hot=vec3(1.,.7,.42), warm=vec3(1.,.36,.13), cool=vec3(.22,.6,.72);
    vec3 cs=mix(mix(warm,cool,smoothstep(.45,.62,n.g)),hot,uHeat), cb=mix(vec3(.75,.16,.2),hot,uHeat*uHeat);
    em=cs*shell*(.12+2.4*web)*(1.5+.6*uHeat)+cb*body*(.06+1.2*q.g*n.g)*(.7+.9*uHeat); ab=shell*web*1.4;
  } else if(uKind==3){
    float r=length(p.xz)*1.15, z=p.y/(.018+.05*r);
    float n=N(vec3(p.x,p.y*3.,p.z)*1.5).r;
    float d=exp(-z*z)*smoothstep(1.05,.8,r)*smoothstep(.0,.05,r);
    em=mix(vec3(1.,.62,.32),vec3(.7,.26,.13),r)*d*(.4+n)*1.7/(.35+r*2.); ab=d*3.;
  } else {
    vec4 n=N(p*.9);
    float R=l+(n.r-.5)*.4, pole=abs(u.y);
    float d=exp(-pow((R-.6)/.24,2.))*(.45+n.g);
    vec3 blue=vec3(.42,.62,1.), red=vec3(1.,.28,.12);
    em=mix(red,blue,clamp(uHeat*1.3-.25+pole*.45,0.,1.))*d*(1.2+2.6*uHeat); ab=d*.8;
  }
}
void main(){
  vec3 e=transpose(uRot)*(uEye-uPos)/uR, d=normalize(transpose(uRot)*(vW-uEye));
  float b=dot(e,d), c=dot(e,e)-1., h=b*b-c;
  if(h<=0.) discard;
  h=sqrt(h); float t0=max(-b-h,0.), t1=-b+h; if(t1<=t0) discard;
  float dt=(t1-t0)/float(uSteps), t=t0+dt*hash(vec3(gl_FragCoord.xy,fract(uTime)*61.));
  vec3 col=vec3(0); float T=1.;
  for(int i=0;i<uSteps;i++){
    vec3 q=e+d*t; medium(q);
    float rim=smoothstep(1.,.86,length(q)); em*=rim; ab*=rim;
    col+=T*em*dt; T*=exp(-ab*dt); t+=dt;
    if(T<.02) break;
  }
  col*=uPower; col=1.-exp(-col*1.25);
  o=vec4(col, clamp(1.-T,0.,1.));
}
";

/// วางภาพก๊าซที่วาดไว้ครึ่งความละเอียดลงบนจอ เฉลี่ยจุดข้างๆ ให้เม็ดเรียบ
pub const PASTE_FS: &str = r"
in vec2 vP; out vec4 o; uniform sampler2D uTex; uniform vec2 uCell;
void main(){
  vec2 p=vP*.5+.5;
  o=(textureLod(uTex,p+uCell*vec2(.5,.5),0.)+textureLod(uTex,p+uCell*vec2(-.5,.5),0.)
    +textureLod(uTex,p+uCell*vec2(.5,-.5),0.)+textureLod(uTex,p+uCell*vec2(-.5,-.5),0.))*.25;
}
";

pub const TUNNEL_FS: &str = r"
in vec2 vP; out vec4 o; uniform float uK,uTime,uAspect;
void main(){
  vec2 p=vP*vec2(uAspect,1.); float r=length(p)+1e-3, a=atan(p.y,p.x);
  float z=.45/r+uTime*2.6; vec3 col=vec3(0);
  for(int i=0;i<3;i++){
    float f=float(i), n=60.+f*46., id=floor((a/6.2831853+.5)*n);
    float s=hash(vec3(id,f,3.)), u=fract(z*(.35+.5*s)+s*17.);
    float w=abs(fract((a/6.2831853+.5)*n)-.5);
    col+=mix(vec3(.5,.66,1.),vec3(1.,.86,.66),hash(vec3(id,f,9.)))*smoothstep(.5,.06,w)*smoothstep(.0,.12,u)*smoothstep(.75,.12,u)*step(.45,s)*smoothstep(.02,.5,r);
  }
  float q=noise(vec3(cos(a)*2.,sin(a)*2.,z*.8))*.6+noise(vec3(cos(a)*5.,sin(a)*5.,z*1.7))*.4;
  col+=vec3(.10,.15,.42)*q*smoothstep(.0,.9,r)*1.3+vec3(.75,.85,1.)*exp(-r*7.)*1.5;
  o=vec4(col*uK,uK);
}
";

/// แผนที่เงาของยานจากทิศดวงอาทิตย์
pub const SHADE_VS: &str = r"
layout(location=0) in vec3 aPos; uniform mat4 uVP;
void main(){ gl_Position=uVP*vec4(aPos,1.); }
";
pub const SHADE_FS: &str = "void main(){}";

pub const HULL_VS: &str = r"
layout(location=0) in vec3 aPos; layout(location=1) in vec3 aN; layout(location=2) in vec2 aK;
uniform mat4 uVP; out vec3 vW,vN; out float vTone; flat out int vM;
void main(){ vW=aPos; vN=aN; vTone=aK.x; vM=int(aK.y+.5); gl_Position=uVP*vec4(aPos,1.); }
";

/// ผิวยาน: สี ลาย แผ่นเกราะ แสงตรง เงาตัวเอง และเงาสะท้อนของดาวกับทางช้างเผือก
/// ชนิดผิว uKind และลาย uPattern เรียงตาม `te_scenes::ship`
pub const HULL_FS: &str = r"
precision highp sampler2DShadow;
in vec3 vW,vN; in float vTone; flat in int vM; out vec4 o;
uniform sampler2DShadow uShadow; uniform mat4 uSunVP; uniform sampler2D uSky; uniform mat3 uEqu;
uniform vec3 uEye,uL,uPaint,uDark,uAccent,uAlt,uGlow,uEngine,uPlanetC; uniform vec4 uPlanet;
uniform float uAmbient,uTime,uPower,uMetal; uniform int uPattern,uRich,uTaps;

float rivets=0.;
// คืน (ความใกล้ขอบแผ่น, เลขสุ่มของแผ่น) และหมุดย้ำตามขอบใน rivets
vec2 panel(vec3 p, vec3 n, float px, float wide){
  vec3 a=abs(n); p.x=abs(p.x);
  vec2 q=a.y>=max(a.x,a.z)?p.xz:(a.x>a.z?p.yz:p.xy);
  vec2 g=min(fwidth(q),vec2(px)); q/=vec2(1.15,2.3); float row=floor(q.y); q.x+=hash(vec3(row,3.,1.));
  vec2 c=floor(q), f=q-c; float h=hash(vec3(c,7.));
  vec2 size=vec2(1.15,2.3);
  if(h>.55){ float k=step(.5,f.y); f.y=fract(f.y*2.); size.y*=.5; h=fract(h*7.3+k*.37); }
  else if(h>.35){ float k=step(.5,f.x); f.x=fract(f.x*2.); size.x*=.5; h=fract(h*5.1+k*.61); }
  vec2 in_=min(f,1.-f)*size; float far=min(in_.x,in_.y), run=in_.x<in_.y?f.y*size.y:f.x*size.x;
  rivets=smoothstep(.026+px,.014,length(vec2(far-.075,(fract(run/.19)-.5)*.19)))*smoothstep(.07,.02,px);
  vec2 e=(1.-smoothstep(vec2(wide),wide+g,min(f,1.-f)*size))*min(vec2(1.),wide*2./g+.25);
  return vec2(max(e.x,e.y)*smoothstep(.4,.08,px),h);
}
vec3 around(vec3 d, float rough){
  vec3 q=uEqu*d; vec2 uv=vec2(.5-atan(q.y,q.x)/6.2831853,.5-asin(clamp(q.z,-1.,1.))/3.14159265);
  vec3 c=textureLod(uSky,uv,2.5+rough*4.).rgb; c*=c*1.4;
  c+=mix(vec3(.05,.06,.085),vec3(.34,.4,.52),smoothstep(-.5,1.,d.y))*uAmbient;
  if(uPlanet.w>0.){
    float b=dot(d,uPlanet.xyz), s=uPlanet.w, h=b*b-1.+s*s, soft=.02+rough*.25;
    float t=b-sqrt(max(h,0.)); vec3 n=(d*t-uPlanet.xyz)/s;
    if(b>0.) c=mix(c,uPlanetC*max(dot(n,uL),.0),smoothstep(-soft*s,soft*s,h));
  }
  return c;
}
void main(){
  vec3 V=normalize(uEye-vW), N=normalize(vN), G=normalize(cross(dFdx(vW),dFdy(vW)));
  if(dot(G,V)<0.) G=-G; if(dot(N,G)<0.) N=-N;
  float px=length(fwidth(vW)), ndv=max(dot(N,V),.001);
  if(vM==5){ o=vec4(sqrt(1.-exp(-uGlow*uGlow*2.6*vTone))+.12,1.); return; }
  if(vM==6){
    float k=(.05+2.6*uPower)*vTone; vec3 e=uEngine*uEngine;
    o=vec4(sqrt(1.-exp(-(e*1.6+vec3(.55)*uPower*vTone*vTone)*k)),1.); return;
  }
  vec2 pan=panel(vW,vN,px,.022);
  vec3 base=uPaint, glow=vec3(0); float metal=uMetal, rough=.36+.14*(pan.y-.5), tone=vTone*(.93+.14*pan.y);
  if(vM==0){
    vec3 p=vW;
    if(uPattern==1){
      float w=fbm(p*vec3(.35,.35,.16)+3.,4), s=noise(vec3(p.z*.62+w*3.4,1.,5.)), t=noise(vec3(p.z*1.9+w*5.,8.,2.));
      base=mix(uPaint,uAlt,smoothstep(.42,.62,s)); base=mix(base,uAccent,smoothstep(.62,.8,s)*.55); base*=.86+.28*t;
    } else if(uPattern==2){
      float r=length(p.xz-vec2(0,-30.)), s=noise(vec3(r*1.1,2.,4.))*.65+noise(vec3(r*4.2,7.,1.))*.35;
      base=mix(uPaint,uAlt,smoothstep(.45,.68,s)*.85); base=mix(base,uAccent,smoothstep(.34,.24,s)*.6);
    } else if(uPattern==3){
      float w=fbm(p*.22+9.,4), s=fbm(p*.3+w*2.6,5); base=mix(uPaint,uAlt,smoothstep(.4,.62,s)); base*=.75+.6*w;
    } else if(uPattern==4){
      vec2 seam=panel(vW,vN,px,.045); float w=.5+.5*sin(p.z*.42-uTime*1.7+pan.y*1.5);
      glow=uAlt*uAlt*seam.x*(.12+1.5*w*w*w)*(.35+.65*step(.3,pan.y));
    } else if(uPattern==5){
      float band=fbm(p*vec3(.3,.3,.18)+4.,4), k=smoothstep(3.4,0.,abs(abs(p.x)-3.-p.z*.32+band*5.-2.5));
      base=mix(uPaint,uPaint*2.2+uAccent*.12,k*band); glow=(uAccent*.05+uAlt*.10)*k*band*band;
      vec3 c=floor(p*3.4); float h=hash(c); vec3 q=fract(p*3.4)-.5-.5*(vec3(hash(c+3.),hash(c+5.),hash(c+9.))-.5);
      if(h>.72) glow+=mix(vec3(1.,.85,.7),vec3(.75,.85,1.),hash(c+2.))*smoothstep(.13+px,.0,length(q))*(h-.68)*(3.+k*2.)*(.75+.25*sin(uTime*2.+h*90.));
    } else if(uPattern==6){
      vec3 f=.55+.45*cos(6.2831853*(ndv*1.15+p.z*.022+p.x*.012+vec3(0,.33,.67))); base=mix(uPaint,f,.72);
    } else if(uPattern==7){
      float s=p.z+abs(p.x)*-.35+fbm(p*vec3(.9,.9,.35),4)*13.; float k=smoothstep(-2.,-15.,s);
      base=mix(uPaint,uAlt,k); glow=uAccent*uAccent*smoothstep(.0,.5,k)*smoothstep(1.,.5,k)*.28*(.7+.3*sin(uTime*1.3+p.z));
    }
  } else if(vM==1){ base=uDark; metal=.5; rough=.5; }
  else if(vM==2){ base=uAccent; rough=.34; }
  else if(vM==3){ base=vec3(.62,.62,.65); metal=1.; rough=.34+.12*pan.y; }
  else { base=vec3(.03,.045,.06); metal=0.; rough=.06; tone=1.; pan.x=0.; }
  if(uRich>0&&vM<4){
    // คราบเขม่าไหลไปท้ายยาน รอยขีดข่วน หมุดย้ำ และเหล็กที่สีเปลี่ยนเพราะความร้อน
    float soot=fbm(vec3(vW.xy*2.3,vW.z*.32)+pan.y*9.,4), nick=noise(vec3(vW.x*9.,vW.y*9.,vW.z*1.1+pan.y*30.));
    float back=smoothstep(4.,16.5,vW.z);
    base*=1.-(.10+.16*back)*smoothstep(.40,.68,soot); rough+=.16*(soot-.45);
    float bare=smoothstep(.80,.86,nick)*smoothstep(.05,.015,px)*step(float(vM),2.5); base=mix(base,vec3(.6),bare*.45); metal=mix(metal,1.,bare*.5);
    if(vM==3) base=mix(base,base*mix(vec3(1.05,.74,.5),vec3(.55,.62,1.08),smoothstep(15.4,17.2,vW.z)),smoothstep(13.6,15.6,vW.z)*.75);
    base*=1.+.35*rivets; tone*=1.-.10*smoothstep(.0,1.,pan.x);
    // ร่องแผ่นและหมุดนูนรับแสงจริง
    float hh=rivets*.02-pan.x*.03; vec3 sx=dFdx(vW), sy=dFdy(vW), r1=cross(sy,N), r2=cross(N,sx); float det=dot(sx,r1);
    vec3 b=abs(det)*N-sign(det)*(dFdx(hh)*r1+dFdy(hh)*r2)*smoothstep(.09,.02,px); if(dot(b,b)>0.) N=normalize(b);
    // ป้ายเตือนลายเฉียงตรงปลายปีกกับแถบลำดับข้างลำตัว
    if(vM==2&&abs(vW.x)>17.) base=mix(base,vec3(.05),step(.5,fract((vW.z+vW.y)*1.6))*.85);
    if(vM==0&&abs(vW.x)<3.6&&vW.z>-12.4&&vW.z<-9.8&&abs(N.x)>.45&&vW.y>.35&&vW.y<.85) base=mix(base,uDark,step(.45,hash(vec3(floor(vW.z*9.),2.,5.))));
    rough=clamp(rough,.12,1.); ndv=max(dot(N,V),.001);
  }
  base*=base*tone; base*=1.-.55*pan.x*step(float(vM),3.5);
  if(vM<3&&pan.y>.94) base*=.55;

  vec3 S=(uSunVP*vec4(vW+N*.1,1.)).xyz*.5+.5; float sh=0.; for(int i=0;i<uTaps*uTaps;i++) sh+=texture(uShadow,vec3(S.xy+(vec2(i%uTaps,i/uTaps)-float(uTaps-1)*.5)/(uTaps>3?2300.:1100.),S.z)); sh/=float(uTaps*uTaps);
  float ndl=max(dot(N,uL),0.); vec3 H=normalize(uL+V); float nh=max(dot(N,H),0.), vh=max(dot(V,H),0.);
  float a=rough*rough, a2=a*a, d=nh*nh*(a2-1.)+1., gk=(rough+1.)*(rough+1.)/8.;
  vec3 f0=mix(vec3(vM==4?.08:.045),base,metal), F=f0+(1.-f0)*pow(1.-vh,5.);
  float spec=min(a2/(3.14159*d*d)/(4.*(ndl*(1.-gk)+gk)*(ndv*(1.-gk)+gk)),30.);
  vec3 sun=vec3(1.,.95,.88)*3.1*ndl*sh, c=(base*(1.-metal)*.9+F*spec)*sun;
  vec3 amb=mix(vec3(.45,.5,.62),vec3(1.05,1.1,1.25),N.y*.5+.5)*uAmbient;
  amb+=uPlanetC*uPlanet.w*uPlanet.w*(dot(N,uPlanet.xyz)*.5+.5)*max(.08,.5-.5*dot(uPlanet.xyz,uL))*.8;
  c+=base*(1.-metal*.8)*amb;
  vec3 Fr=f0+(max(vec3(1.-rough),f0)-f0)*pow(1.-ndv,5.);
  c+=around(reflect(-V,N),rough)*Fr*(vM==4?1.6:1.15+.7*metal);
  // แสงจากเครื่องยนต์ย้อมส่วนท้าย
  c+=base*uEngine*uPower*smoothstep(11.,18.,vW.z)*(.6+.4*N.z)*.8;
  if(vM==4) c+=uGlow*uGlow*.035*(1.-ndv);
  o=vec4(sqrt(1.-exp(-(c+glow)*1.25)),1.);
}
";

/// แสงฟุ้งรอบของสว่าง: คัดส่วนที่สว่าง เบลอสามขนาด แล้วบวกกลับลงจอ
pub const BRIGHT_FS: &str = r"
in vec2 vP; out vec4 o; uniform sampler2D uTex; uniform vec2 uCell;
void main(){
  vec2 p=vP*.5+.5; vec3 c=vec3(0);
  for(int i=0;i<4;i++){ vec3 q=textureLod(uTex,p+uCell*(vec2(i%2,i/2)*2.-1.),0.).rgb; float l=max(q.r,max(q.g,q.b)); c+=q*smoothstep(.80,1.,l); }
  o=vec4(c*.25,1.);
}
";
pub const BLUR_FS: &str = r"
in vec2 vP; out vec4 o; uniform sampler2D uTex; uniform vec2 uCell;
void main(){
  vec2 p=vP*.5+.5; vec3 c=textureLod(uTex,p,0.).rgb*.196;
  c+=(textureLod(uTex,p+uCell*1.41,0.).rgb+textureLod(uTex,p-uCell*1.41,0.).rgb)*.297;
  c+=(textureLod(uTex,p+uCell*3.29,0.).rgb+textureLod(uTex,p-uCell*3.29,0.).rgb)*.094;
  c+=(textureLod(uTex,p+uCell*5.18,0.).rgb+textureLod(uTex,p-uCell*5.18,0.).rgb)*.011;
  o=vec4(c,1.);
}
";
pub const GLOW_FS: &str = r"
in vec2 vP; out vec4 o; uniform sampler2D uTex,uTex2,uTex3; uniform float uK;
void main(){ vec2 p=vP*.5+.5; o=vec4((textureLod(uTex,p,0.).rgb*.45+textureLod(uTex2,p,0.).rgb*.6+textureLod(uTex3,p,0.).rgb*.75)*uK,1.); }
";
