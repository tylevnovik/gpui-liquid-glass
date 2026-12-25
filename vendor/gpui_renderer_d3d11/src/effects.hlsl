// Local background treatment. Radius is measured in logical pixels and the
// outermost tap never exceeds 20 device pixels. Chroma adjustments leave
// neutral text neutral, then the supplied tint is composited over the sample.
float4 effect_pixel(Quad q, float2 pos) {
    Hsla tag=q.background.solid;
    float radius=min(20.,400.*saturate(tag.s-.125)*glass_scale);
    float chroma=2.*saturate((tag.l-.425)/.15);
    float3 c=lens_tap(pos);
    [branch] if (radius>.1) {
        // A symmetric weighted disk. Pairing opposite taps prevents a
        // directional shift when the radius changes while content scrolls.
        float3 sum=c*1.35;
        float weights=1.35;
        [unroll] for(int i=0;i<8;++i) {
            float t=(i+.5)/8.;
            float a=i*2.39996323;
            float2 u=radius*sqrt(t)*float2(cos(a),sin(a));
            float2 v=float2(-u.y,u.x);
            float weight=1.-.78*t;
            sum+=weight*(lens_tap(pos+u)+lens_tap(pos-u)+lens_tap(pos+v)+lens_tap(pos-v));
            weights+=4.*weight;
        }
        c=sum/weights;
    }
    float luma=dot(c,float3(.2126,.7152,.0722));
    c=lerp(luma.xxx,c,chroma);
    float4 tint=hsla_to_rgba(q.border_color);
    float coverage=has_rounded_corners(q.corner_radii)?saturate(.5-quad_sdf(pos,q.bounds,q.corner_radii)):1.;
    return float4(lerp(saturate(c),tint.rgb,tint.a),tag.a*coverage);
}

// Adjacent, equally sized circular controls are a single optical surface.
// Derive the gradient from the union itself. Independent rims would draw
// a bright seam through the neck as soon as the circles start merging.
float group_distance(float2 p,float count,float stride,float radius,float k) {
    float i=clamp(floor(p.x/max(1.,stride)),0.,max(0.,count-2.));
    float a=length(p-float2(i*stride,0.))-radius;
    if (count<1.5) return a;
    float b=length(p-float2((i+1.)*stride,0.))-radius;
    float h=saturate(1.-abs(a-b)/max(k,.001));
    return min(a,b)-.25*h*h*k;
}

float4 group_pixel(Quad q,float2 pos) {
    Hsla tag=q.background.solid;
    bool dark=tag.l<.5;
    float count=1.+round(q.border_color.h*31.);
    float pressure=saturate(q.border_color.s);
    float2 lamp=float2(q.border_color.l,q.border_color.a)*global_viewport_size;
    float stride=(q.bounds.size.x-q.bounds.size.y)/max(1.,count-1.);
    float half_height=q.bounds.size.y*.5;
    float2 local=pos-q.bounds.origin-half_height;
    float r=max(1.,half_height-(12.-1.5*pressure)*glass_scale);
    // At the midpoint the smooth minimum subtracts k/4. Therefore the
    // bridge first appears at a gap of k/2, up to the cap set by the radius.
    float k=min(1.92*r,2.*glass_scale*saturate((tag.s-.25)*20.)*40.);
    float dist=group_distance(local,count,stride,r,k);
    float2 grad=float2(ddx(dist),ddy(dist));
    float len=max(.01,length(grad));
    float2 normal=grad/len;
    float coverage=saturate(.5-dist/max(.7,len));
    float shadow=.23*soft_band(max(0.,dist/glass_scale-1.7*normal.y),5.4);
    if (coverage<=0.) return float4(.035,.052,.09,tag.a*shadow);
    float edge=-dist/glass_scale;
    float slope=1.-smoothstep(.0,min(13.,.8*r/glass_scale),edge);
    float sinI=.935*slope;
    float sinT=sinI/1.46;
    float bend=sinI*sqrt(saturate(1.-sinT*sinT))-sinT*sqrt(saturate(1.-sinI*sinI));
    float2 ray=pos-clamp(normal*bend*(20.+6.*pressure)*glass_scale*glass_optics.x,-15.,15.);
    float2 u=float2(1.,0.)*min(4.,glass_optics.y*glass_scale*.85)*(1.-.76*slope);
    float2 v=u.yx;
    float3 c=.28*lens_tap(ray)+.18*(lens_tap(ray+u)+lens_tap(ray-u)+lens_tap(ray+v)+lens_tap(ray-v));
    float2 split=normal*min(1.5,.8*glass_scale*glass_optics.w)*slope;
    c.r=lerp(c.r,lens_tap(ray+split).r,.62*slope);
    c.b=lerp(c.b,lens_tap(ray-split).b,.62*slope);
    float3 milk=dark?float3(.11,.12,.15):float3(.99,.99,1.);
    c=lerp(c,milk,(dark?.71:.77)*(1.-.58*slope)*(1.-.35*pressure));
    float2 delta=(lamp-pos)/glass_scale;
    float contact=exp2(-dot(delta,delta)/2200.);
    float shine=pow(saturate(abs(dot(normal,float2(-.48,-.877)))),5.);
    float rim=1.-smoothstep(.2,1.5,edge);
    float halo=soft_band(edge-3.,2.4)*(.16*contact+.13*shine);
    c=lerp(c,1.,saturate((rim*(.38+.46*shine+.31*contact)+halo)*glass_optics.z)*(dark?.76:1.));
    return float4(saturate(c),tag.a*coverage);
}
