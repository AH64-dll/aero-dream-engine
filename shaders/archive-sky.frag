#version 330 core
// Original analytical sky and water. An environment reflection, not a screen-space object reflection.
uniform vec3 eye, ahead, right_axis, up_axis;
uniform float tan_half, aspect, seconds;
uniform int zone;
in vec2 uv;
out vec4 frag;
float hash(vec2 v){return fract(sin(dot(v,vec2(57.31,213.57)))*8525.7);}
float noise(vec2 v){vec2 i=floor(v), f=fract(v);f=f*f*(3.-2.*f);return mix(mix(hash(i),hash(i+vec2(1,0)),f.x),mix(hash(i+vec2(0,1)),hash(i+1.),f.x),f.y);}
vec3 sky(vec3 d) {
    vec3 zen[6]=vec3[6](vec3(.08,.46,.75),vec3(.14,.12,.39),vec3(.34,.37,.63),vec3(.055,.058,.19),vec3(.07,.13,.26),vec3(.08,.19,.37));
    vec3 low[6]=vec3[6](vec3(.72,.94,.87),vec3(.92,.69,.78),vec3(.99,.76,.53),vec3(.62,.43,.66),vec3(.58,.75,.80),vec3(.95,.67,.57));
    float h=max(0.,d.y);vec3 col=mix(low[zone],zen[zone],sqrt(h));
    vec3 sun=normalize(vec3(-.52,.38,-.7));float cosA=dot(d,sun);
    col+=vec3(.32,.23,.11)*pow(max(0.,cosA),16.);
    col=mix(col,vec3(1.,.96,.83),smoothstep(.996,.999,cosA)*.96);
    if(d.y>.025) {
       vec2 p=d.xz/(d.y+.14)*1.18+vec2(seconds*.017,0.);
       float cloud=.58*noise(p)+.28*noise(p*2.05)+.14*noise(p*4.1);
       float w=smoothstep(.56,.80,cloud)*smoothstep(.01,.17,d.y);
       col=mix(col,mix(low[zone],vec3(.99,.985,.94),.86),w*(zone==3?.38:.70));
    }
    if(zone==3||zone==4||zone==5){
       vec2 cell=d.xz/(.3+max(0.,d.y))*155.;
       float star=clamp((hash(floor(cell))-.984)*110.,0.,1.)*(1.-smoothstep(.035,.13,length(fract(cell)-.5)));
       col+=vec3(.65,.81,.91)*star*smoothstep(.03,.26,d.y);
    }
    return col;
}
void main(){
    vec2 p=uv*2.-1.;vec3 d=normalize(ahead+p.x*aspect*tan_half*right_axis+p.y*tan_half*up_axis);
    vec3 color=sky(d);float plane=-.22;bool liquid=zone==0;float ray=1.e9;
    if(liquid && eye.y>=plane && d.y<-.0001){
      float t=(plane-eye.y)/d.y;vec3 hit=eye+t*d;vec2 q=hit.xz;
      float sx=.065*cos(2.4*q.x+.7*q.y+seconds*.9)+.022*cos(6.2*q.y-seconds*1.6);
      float sz=.057*cos(2.5*q.y+seconds*1.23)+.018*cos(6.6*q.x+seconds);
      vec3 n=normalize(vec3(sx,1.,sz));vec3 refl=reflect(d,n);
      float fres=.12+.78*pow(1.-clamp(dot(-d,n),0.,1.),3.);
      float ribbon=pow(max(0.,sin(q.y*4.+sin(q.x*2.+seconds)*1.8+seconds)),18.);
      color=mix(vec3(.05,.58,.56)+ribbon*.08,sky(refl),fres);
      color+=vec3(1.,.91,.64)*pow(max(0.,dot(refl,normalize(vec3(-.52,.38,-.7)))),95.)*.72;
      color=mix(color,sky(d),smoothstep(30.,95.,t));ray=dot(d,ahead)*t;
    }else if(liquid && eye.y<plane){
      float caustic=pow(.5+.5*sin(d.x*19.+seconds)*sin(d.z*17.-seconds*.62),8.);
      float caustic2=pow(.5+.5*cos(d.x*13.-seconds*.7)*sin((d.z+d.x)*15.+seconds*.45),10.);
      float depth=clamp(1.-(eye.y-(-2.4))*0.28,0.2,1.);
      color=mix(vec3(.014,.14,.22),vec3(.09,.62,.62),clamp(d.y+.42,0.,1.))*depth+(caustic*.08+caustic2*.04);
      if(d.y>.08){
        float snell=smoothstep(.08,.55,d.y);
        color=mix(color,vec3(.42,.88,.84),snell*.32);
      }
    }else if(zone==5 && d.y<0.){
      float mist=exp(-max(0.,-d.y)*11.);
      float band=0.5+0.5*sin(d.x*6.+seconds*.15);
      color=mix(vec3(.06,.10,.19),mix(sky(vec3(d.x,0.,d.z)),vec3(.88,.66,.58),.22+band*.08),mist);
    }else if(d.y<0.){
      color=mix(sky(vec3(d.x,0.,d.z)),vec3(.045,.105,.15),smoothstep(.01,.40,-d.y));
    }
    float near=.04,far=120.;gl_FragDepth=ray<=near?0.:min(1.,far/(far-near)-far*near/((far-near)*ray));
    frag=vec4(clamp(color,0.,1.),1.);
}
