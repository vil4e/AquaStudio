struct Uniforms {
    eye: vec4f, forward: vec4f, right: vec4f, up: vec4f,
    water: vec4f, screen: vec4f
}
@group(0) @binding(0) var<uniform> u: Uniforms;
struct VertexOut {
    @builtin(position) clip: vec4f,
    @location(0) world: vec3f,
    @location(1) normal: vec3f,
    @location(2) @interpolate(flat) color: vec4f,
    @location(3) local: vec3f,
}
fn spin(p:vec3f,rot:vec4f)->vec3f{
    let a=p.x*rot.w-p.y*rot.z;
    return vec3f(a*rot.y+p.z*rot.x,p.y*rot.w+p.x*rot.z,p.z*rot.y-a*rot.x);
}
@vertex fn vertex(@location(0) p:vec3f,@location(1) n:vec3f,@location(2) origin:vec4f,
    @location(3) size:vec4f,@location(4) color:vec4f,@location(5) rot:vec4f)->VertexOut {
    var o:VertexOut;
    o.color=color;
    o.local=p;
    var world=origin.xyz+spin(p*size.xyz,rot);
    o.normal=spin(n/size.xyz,rot);
    if(color.a==10.){world=origin.xyz+vec3f(p.x,p.z,p.y)*size.xyz;o.normal=n.xzy;o.color.a=4.;}
    if(color.a==5.0){world=origin.xyz+vec3f(p.x*size.x,0.0,p.y*size.z);}
    if(color.a==7.0){world.x+=p.y*0.035*sin(u.eye.w*2.2+origin.x+origin.z);}
    let d=world-u.eye.xyz;
    let z=dot(d,u.forward.xyz);
    o.clip=vec4f(dot(d,u.right.xyz)/u.right.w,dot(d,u.up.xyz), (z-0.06)*u.forward.w,z*u.forward.w);
    o.world=world;
    if(color.a==9.0){
        o.clip=vec4f(p.xy,1.0,1.0);
        o.world=u.forward.xyz+(p.x*u.right.w*u.right.xyz+p.y*u.up.xyz)*u.forward.w;
    }
    return o;
}
fn hash(q:vec2f)->f32{
    var a=fract(q.xyx*vec3f(0.1031,0.11369,0.13787));
    a+=dot(a,a.yzx+19.19);
    return fract((a.x+a.y)*a.z);
}
fn noise(p:vec2f)->f32{
    let i=floor(p);
    let f=fract(p);
    let a=f*f*(3.0-2.0*f);
    return mix(mix(hash(i),hash(i+vec2f(1,0)),a.x),mix(hash(i+vec2f(0,1)),hash(i+1.0),a.x),a.y);
}
fn fbm(p:vec2f)->f32{
    return noise(p)*0.5+noise(p*2.13)*0.26+noise(p*4.3)*0.14+noise(p*9.1)*0.07+noise(p*20.0)*0.03;
}
const sun=vec3f(-0.504,0.812,0.296);
fn horizon(d:vec3f)->vec3f{
    return mix(vec3f(0.85,0.98,1.0),vec3f(0.005,0.32,0.94),smoothstep(-0.11,0.36,d.y));
}
fn sky(d:vec3f)->vec3f{
    let h=horizon(d);
    let p=d.xz*2.3/(max(0.0,d.y)+0.21)+vec2f(2.1+u.eye.w*0.017,1.22);
    let a=fbm(p)+u.up.w*0.52-0.28;
    let cloud=smoothstep(0.49,0.62,a)*smoothstep(-0.03,0.12,d.y);
    let tint=mix(vec3f(0.71,0.86,1.),vec3f(1.09),smoothstep(0.46,0.68,a+d.y*0.32));
    let glow=pow(max(dot(d,sun),0.0),20.);
    return mix(h,tint,cloud)+glow*0.5;
}
fn sea(d:vec3f)->vec3f{
    let t=(-1.48-u.eye.y)/min(-0.0001,d.y);
    let p=u.eye.xz+t*d.xz;
    let time=u.eye.w;
    let pattern=noise(p*vec2f(1.7,5.0)+vec2f(time*0.43,time*0.32));
    let b=noise(p*vec2f(0.8,3.3)-vec2f(time*0.45,0.0));
    let shine=smoothstep(1.37,1.65,pattern+b);
    let col=mix(u.water.xyz*vec3f(0.55,0.7,0.92),u.water.xyz+vec3f(0.25,0.32,0.1),0.48+0.33*pattern+0.15*sin(p.y*0.8+b*3.0));
    return mix(col+shine*0.83,horizon(d),smoothstep(26.,180.,t));
}
@fragment fn pixel(i:VertexOut)->@location(0) vec4f{
    let mat=i.color.a;
    if(mat==9.0){
        let ray=normalize(i.world);
        if(ray.y<0.0 && u.eye.y> -1.48){return vec4f(sea(ray),1.);}
        return vec4f(sky(ray),1.);
    }
    if(i.world.y < -1.48 && u.eye.y> -1.48){discard;}
    let n=normalize(i.normal);
    let v=normalize(u.eye.xyz-i.world);
    let dist=distance(i.world,u.eye.xyz);
    let col=i.color.rgb;
    let diff=dot(n,sun);
    let nv=clamp(dot(n,v),0.,1.);
    let rim=pow(1.0-nv,2.9);
    let refl=reflect(-v,n);
    let spec=max(dot(refl,sun),0.);
    if(mat==5.){
        let r=length(i.local.xy);
        if(r>=1.){discard;}
        return vec4f(col,(1.-smoothstep(0.15,1.,r))*0.45);
    }
    var rgb=col*(0.71+0.32*diff+0.11*n.y)+vec3f(0.026,0.064,0.13)*(1.-diff)+rim*0.16;
    if(mat==1. || mat==6.){
        if(nv<=0.0 && mat==6.){discard;}
        let band=smoothstep(0.31,0.35,refl.y)*(1.-smoothstep(0.52,1.08,refl.y));
        let base=col*(0.76+0.25*diff)+vec3f(0.,0.025,0.075);
        let light=pow(spec,90.)*1.1+pow(spec,9.)*0.27;
        let bottom=pow(max(0.,dot(n,normalize(vec3f(0.,-0.85,0.)+v*0.85))),8.);
        let edge=vec3f(0.58,0.96,1.)*(0.5+0.5*rim);
        rgb=base+light+0.31*band+edge*rim+0.48*bottom*vec3f(0.41,0.95,1.);
        rgb+=vec3f(0.36,0.58,0.88)*smoothstep(0.88,1.,dot(refl,normalize(vec3f(0.92,0.25,-0.25))));
        if(mat==6.){
            let iridescent=vec3f(0.78)+0.25*cos(vec3f(0.,2.,4.)+nv*11.+n.y*6.);
            return vec4f(mix(col,iridescent,0.72)+light+band*0.37+rim*0.24,
                clamp(0.11+rim*1.32+light+band*0.28+bottom*0.24,0.,1.));
        }
    }
    if(mat==2.){
        let p=i.world.xz;
        let grass=noise(p*3.5)*0.095+noise(p*34.)*0.075+noise(p*0.82)*0.18;
        let tile=abs(fract(floor(p.x*0.76)*0.5+floor(p.y*0.76)*0.5))*0.09;
        rgb=col*(0.74+grass+tile)+vec3f(0.012,0.,0.)*(grass*4.);
        if(n.y<0.5){rgb=col*(0.66+0.21*diff);}
    }
    if(mat==3.){
        let bands=select(0.0,0.12,fract((i.world.y+noise(i.world.xz*0.5)*0.25)*1.9)>0.55);
        rgb=col*(0.81+diff*0.26+bands);
    }
    if(mat==4.){
        rgb=col*(0.97+0.27*diff)+vec3f(0.14,0.06,0.0)+pow(spec,10.)*0.9+rim*0.35;
    }
    if(mat==7.){rgb=col*(0.86+i.local.y*0.38);}
    if(mat==8.){rgb=col;}
    let fog=smoothstep(14.,74.,dist)*0.94;
    return vec4f(mix(rgb,vec3f(0.73,0.945,1.),fog),1.);
}
