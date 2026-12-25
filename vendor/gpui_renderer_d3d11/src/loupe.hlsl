// GPUI Liquid Glass. Analytic backgrounds, sampled only inside the app.
// The same fragment program renders the small swatches and the large stage.
float3 scene_color(float2 uv, int scene, float2 dims) {
    float x=uv.x, y=uv.y;
    if (scene==2) {
        return welcome_color(uv,false,float2(-5.,-5.),(Hsla)0);
    }
    if (scene==3) {
        float2 p = (uv-.5)*dims/glass_scale;
        float2 g=abs(frac(p/26.+.5)-.5)*26.;
        float2 h=abs(frac(p/130.+.5)-.5)*130.;
        float3 ink=lerp(float3(.055,.094,.20),float3(.078,.26,.52),saturate(.43+.48*x-.25*y));
        ink+=float3(.065,.103,.13)*(1.-smoothstep(0.,.88,min(g.x,g.y)));
        ink+=float3(.17,.24,.31)*(1.-smoothstep(0.,1.25,min(h.x,h.y)));
        ink+=float3(.44,.66,.75)*(1.-smoothstep(1.,2.,length(h)));
        return ink;
    }
    // Wide, folded bands run diagonally through the lens. The gradient is
    // continuous across the stage, and doesn't depend on wall clock time.
    bool warm=scene==1;
    float3 top=warm ? float3(.99,.62,.35) : float3(.39,.73,1.);
    float3 dusk=warm ? float3(.81,.12,.33) : float3(.075,.24,.91);
    float3 deep=warm ? float3(.24,.035,.36) : float3(.038,.041,.39);
    float3 pearl=warm ? float3(1.,.93,.65) : float3(.50,1.,1.);
    float3 orchid=warm ? float3(.97,.30,.36) : float3(.74,.34,1.);
    float3 sky=lerp(top,dusk,saturate(.36*y+.82*x));
    sky=lerp(sky,pearl,.60*soft_band(x+.55*y-.1,.42));
    float axis = y + .64*x - .08*sin(5.1*x+1.1*y);
    float far = axis - .64 + .095*cos(5.4*(x-.27*y));
    float3 silk=lerp(orchid,dusk,smoothstep(0.,.27,far));
    sky=lerp(sky,silk,smoothstep(-.12,.055,far));
    sky=lerp(sky,float3(1.,.78,.89),.6*soft_band(far+.027,.084)*smoothstep(.09,.7,x));
    float fold=y-.95+.84*x+.132*sin(4.35*x+1.6*y-1.25);
    float3 face=lerp(pearl,top,smoothstep(-.045,.12,fold));
    face=lerp(face,dusk,smoothstep(.01,.28,fold));
    face=lerp(face,deep,smoothstep(.1,.37,fold));
    sky=lerp(sky,face,smoothstep(-.01,.055,fold));
    sky=lerp(sky,pearl,.65*soft_band(fold-.039,.026));
    float band=y-.89+.30*x-.12*cos(4.7*x+.6*y);
    float3 lower=lerp(orchid,deep,smoothstep(.01,.26,band));
    lower=lerp(lower,top,.8*smoothstep(.38,.96,x));
    sky=lerp(sky,lower,smoothstep(-.004,.022,band));
    sky=lerp(sky,pearl,.84*soft_band(band-.011,.027));
    sky=lerp(sky,orchid,.72*soft_band(band-.17,.092)*x);
    // Sub-code-value dither keeps long gradients smooth on BGRA8 targets.
    float grain=frac(52.982*frac(dot(floor(uv*dims),float2(.06711056,.00583715))))-.5;
    return saturate(sky+.004*grain);
}

// Loupe tag uses border_color for (rounding, frost, pointer x, pointer y).
// The surface is an SDF, so corners, silhouette and refracted rays agree.
float4 loupe_pixel(Quad q,float2 pos,bool dark) {
    // The entire shadow is outside the silhouette. Drawing a standard
    // box shadow before sampling would also darken the transmitted light.
    float pad=max(0.,abs(q.background.solid.l-.5)-.05)*1200.*glass_scale;
    float2 half_size=max(1.,q.bounds.size*.5-pad);
    float2 p=pos-q.bounds.origin-q.bounds.size*.5;
    float2 uv=p/half_size;
    float radius=max(1.,min(half_size.x,half_size.y)*saturate(q.border_color.h));
    float2 v=abs(p)-half_size+radius;
    float2 corner=max(v,0.);
    float distance_in=radius-length(corner)-min(max(v.x,v.y),0.);
    float coverage=saturate(.5+distance_in);
    [branch] if (coverage<=0.) {
        if (pad<.01) discard;
        float down=saturate(.5+.5*uv.y);
        float d=-distance_in/pad;
        float ambient=exp2(-d*(7.8-4.8*down))*(.065+.20*down);
        float contact=exp2(distance_in*0.42/glass_scale)*.18;
        float a=(ambient+contact)*(1.-smoothstep(.65,1.,d));
        return float4(.013,.028,.134,a*q.background.solid.a);
    }
    float2 axis=v.x>v.y?float2(1.,0.):float2(0.,1.);
    float2 normal=sign(p)*(max(v.x,v.y)>0.?corner/max(.001,length(corner)):axis);
    float edge=max(0.,distance_in)/glass_scale;
    float shoulder=min(32.,.67*radius/glass_scale+4.);
    float slope=1.-smoothstep(0.,max(3.,shoulder),edge);
    float sinI=.99*slope;
    float sinT=sinI/1.46;
    float cosI=sqrt(saturate(1.-sinI*sinI));
    float bend=sinI*sqrt(saturate(1.-sinT*sinT))-cosI*sinT;
    float fold=1.-smoothstep(.22,5.0,edge);
    float2 offset=normal*(bend*shoulder*1.68-fold*shoulder*1.32)*glass_scale;
    offset+=p*.105*(1.-slope);
    float2 ray=pos-clamp(offset*glass_optics.x,-32.,32.);
    float blur=min(10.,glass_optics.y*glass_scale)*(1.-.91*slope);
    float3 transmitted=lens_tap(ray);
    [branch] if (blur>.06) {
        // Fourfold radial symmetry keeps the image centred as blur changes.
        float3 sum=transmitted*4.;
        [unroll] for(int i=0;i<4;i++) {
            float a=i*2.399963;
            float2 r=float2(cos(a),sin(a))*sqrt((i+.5)*.25)*blur;
            float2 t=float2(-r.y,r.x);
            sum+=lens_tap(ray+r)+lens_tap(ray-r)+lens_tap(ray+t)+lens_tap(ray-t);
        }
        transmitted=sum*.05;
    }
    float2 split=normal*min(3.,slope*1.52*glass_scale*glass_optics.w);
    transmitted.r=lerp(transmitted.r,lens_tap(ray+split).r,.72*slope);
    transmitted.b=lerp(transmitted.b,lens_tap(ray-split).b,.72*slope);
    float milk=saturate(q.border_color.s)*(1.-.72*slope);
    float3 color=lerp(transmitted,dark?float3(.08,.10,.19):float3(.98,.985,1.),milk);
    float2 pointer=float2(q.border_color.l,q.border_color.a)*2.-1.;
    float2 light=normalize(float2(-.64,-.83)+.48*pointer);
    float incidence=dot(normal,light);
    float fresnel=.04+.96*pow(1.-cosI,4.);
    float glint=pow(abs(incidence),7.);
    float rim=1.-smoothstep(.30,1.72,edge);
    float contact=exp2(-dot(uv-pointer,uv-pointer)*3.2);
    float caustic=soft_band(edge-3.2,2.7)*(.12+.22*glint+.29*contact);
    float highlight=rim*(.25+.71*glint+.2*contact)+.41*fresnel+caustic;
    highlight+=.090*soft_band(dot(uv,float2(.68,.73))+.33-.33*pointer.x,.57);
    color*=1.-.22*soft_band(edge-6.,5.1)*saturate(.65-.33*incidence);
    color=lerp(color,1.,saturate(highlight*glass_optics.z));
    return float4(saturate(color),coverage*q.background.solid.a);
}
