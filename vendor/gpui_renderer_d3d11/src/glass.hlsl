// GPUI Liquid Glass materials. See glass.rs for the GPUI background convention.
bool is_glass(Background bg) {
    return glass_enabled > 0 && bg.tag == 0u && bg.color_space == 1u && bg.solid.h == 0.59375;
}

float soft_band(float d, float width) {
    float t = d / width;
    return exp2(-t*t);
}

// Signed distance to the measured sign-in card, in logical pixels.
float card_distance(float2 uv, float2 center, float2 half_extent) {
    float2 v = abs(uv-center)*global_viewport_size/glass_scale - half_extent + 34.;
    return length(max(v,0.)) + min(max(v.x,v.y),0.) - 34.;
}

// Only the distant landscape gets a diffuse pool of light. Fade it as the
// pointer approaches the raised glass, without imprinting it in the card.
float3 welcome_color(float2 uv, bool dark, float2 lamp, Hsla card) {
    // A soft horizon and two broad panes of light give the edge of the
    // translucent login sheet a continuous color field to refract.
    float x = uv.x;
    float y = uv.y;
    float3 zenith = dark ? float3(.043,.069,.16) : float3(.66,.82,.992);
    float3 sky = lerp(zenith, dark ? float3(.22,.33,.56) : float3(.975,.976,1.),
                      smoothstep(-.15,.61,y-.10*x));
    float2 dawn = (uv-float2(.24,.52))*float2(1.22,1.88);
    sky = lerp(sky, dark ? float3(.41,.32,.59) : float3(1.,.898,.797),.85*exp2(-dot(dawn,dawn)*5.));
    float distant = y - (.485 + .098*cos(4.8*x-1.2) - .17*x);
    float3 blue = dark ? float3(.12,.32,.65) : float3(.37,.64,.987);
    float3 haze = dark ? float3(.19,.57,.83) : float3(.66,.937,.997);
    float3 water = lerp(blue,haze,smoothstep(-.04,.13,distant));
    float fade = smoothstep(-.31,.70,x);
    sky = lerp(sky,water,fade*smoothstep(-.041,.065,distant));
    float farEdge = y - (.67 + .128*cos(5.2*x - .86) - .21*x);
    float3 shade = dark ? float3(.08,.21,.53) : float3(.21,.52,.933);
    float3 crest = dark ? float3(.19,.57,.93) : float3(.60,.873,1.);
    float3 middle = lerp(crest,shade,smoothstep(-.028,.108,farEdge));
    middle = lerp(middle,haze,.61*smoothstep(.11,.36,farEdge));
    sky = lerp(sky,middle,smoothstep(-.008,.022,farEdge)*(.44+.56*x));
    float nearEdge = y - (.92 - .45*x + .084*cos(5.2*x-1.95));
    float light = soft_band(nearEdge-.016,.053);
    float3 pearl = dark ? float3(.38,.81,.97) : float3(.90,.99,1.);
    float3 depth = dark ? float3(.032,.081,.29) : float3(.17,.38,.82);
    float3 front = lerp(blue,depth,smoothstep(.018,.34,nearEdge));
    front = lerp(front,pearl,.65*light);
    front = lerp(front,haze,(1.-smoothstep(.03,.73,x))*.54);
    sky = lerp(sky,front,smoothstep(-.002,.003,nearEdge));
    // Keep the pool of light the same physical UI size even on a large
    // monitor. A crest catches it only when the pointer is near that crest.
    float2 d = (uv-lamp)*global_viewport_size/glass_scale;
    float r2 = dot(d,d);
    if (r2 > 360.*360.) return saturate(sky);
    float2 center = (float2(card.h,card.s)+float2(card.l,card.a))*.5;
    float2 ext = (float2(card.l,card.a)-float2(card.h,card.s))*global_viewport_size/(2.*glass_scale);
    float outside = smoothstep(-8.,42.,card_distance(lamp,center,ext))
                  * smoothstep(-1.,18.,card_distance(uv,center,ext));
    float beam = .82*exp2(-r2/2500.) + .18*exp2(-r2/9604.);
    float gleam = soft_band(nearEdge-.011,.017) + .68*soft_band(farEdge,.03);
    float3 glow = dark ? float3(.36,.79,1.) : float3(1.,.985,.905);
    sky = lerp(sky, glow, outside*beam*(dark ? .145 : .165));
    sky += outside*(beam*(dark ? .008 : .012) + .045*gleam*exp2(-r2/7056.));
    return saturate(sky);
}

float3 lens_tap(float2 pos) {
    return t_sprite.SampleLevel(s_sprite, pos/global_viewport_size, 0).rgb;
}

// The button and its pop-up are a single lens. The thickness mode lags the
// silhouette, so a rapid reversal unwinds the curvature before it goes flat.
float4 menu_pixel(Quad q, float2 pos, bool dark, float2 lamp) {
    float mass = q.border_color.h;
    float speed = 2.*q.border_color.s - 1.;
    float strain = 2.*q.border_color.l - 1.;
    float pressure = q.border_color.a;
    float2 half_size = max(1., q.bounds.size*.5);
    float2 p = pos-q.bounds.origin-half_size;
    float2 uv = clamp(p/half_size,-1.,1.);
    float2 delta = (lamp*global_viewport_size-pos)/glass_scale;
    float2 source = clamp((p+delta*glass_scale)/half_size,-1.,1.);
    float moving = abs(speed);
    float thickness = saturate(.78*mass+.14*moving+.08*pressure);
    // Inertial rounding at the moving corners and a pair of transverse
    // waves. Keep the deformed surface within the measured hit rectangle.
    // The edge travelling away from the contact rounds out first. During
    // recoil the bulge crosses the centre instead of reversing as a rigid box.
    float front = saturate(.5-.43*dot(source,uv)*speed);
    float radius = min(min(half_size.x,half_size.y),
                       (15.5+6.5*mass+moving*(5.+16.*front))*glass_scale);
    float2 wave = uv.yx*uv.yx;
    float2 waist = 1.-wave;
    float2 flex = max(0., float2(strain,-strain));
    float2 inset = (2.1+1.8*front)*moving*wave + (6.1*flex + 1.1*pressure)*waist*waist;
    inset *= 1. - .38*source.yx*uv.yx*speed;
    float2 v = abs(p) - half_size + radius + inset*glass_scale;
    float dist = radius-length(max(v,0.))-min(max(v.x,v.y),0.);
    float2 gradient = -float2(ddx(dist),ddy(dist));
    float len = max(.001,length(gradient));
    float coverage = saturate(.5+dist/max(.65,len));
    if (coverage <= 0.) discard;
    float2 normal = gradient/len;
    float2 tangent = float2(-normal.y,normal.x);
    float edge = max(0.,dist)/glass_scale;
    float bevel = min(radius*.88,(4.8+9.8*thickness+1.6*strain)*glass_scale);
    float slope = 1.-smoothstep(0.,max(1.,bevel),dist);

    // Air to glass. Increase both the refracting shoulder and the length
    // of the optical path as the button lifts into a heavier menu.
    float sinI = slope*(.82+.15*thickness);
    float sinT = sinI/1.46;
    float cosI = sqrt(saturate(1.-sinI*sinI));
    float bend = sinI*sqrt(1.-sinT*sinT)-sinT*cosI;
    float2 path = normal * bend * glass_scale*(7.+22.*thickness);
    path += uv*min(2.2,glass_scale)*(.4+thickness+speed);
    float2 ray = pos-clamp(path * glass_optics.x,-13.,13.);
    // At most 13 + 5.4*1.65 + one bilinear texel in either axis.
    static const float offsets[7] = {-5.4,-3.45,-1.5,0.,1.5,3.45,5.4};
    static const float weights[7] = {.052,.124,.204,.24,.204,.124,.052};
    float spread = min(1.65,glass_scale*(.36+1.38*thickness)*glass_optics.y/3.)*(1.-.72*slope);
    float3 back = 0.;
    [unroll] for (int i=0; i<7; ++i) {
        [unroll] for (int j=0; j<7; ++j) {
            back += weights[i]*weights[j]*lens_tap(ray+float2(offsets[i],offsets[j])*spread);
        }
    }
    float2 split = normal*slope*min(1.1,glass_scale*(.22+.67*thickness)*glass_optics.w);
    back.r = lerp(back.r,lens_tap(ray+split).r,slope*.49);
    back.b = lerp(back.b,lens_tap(ray-split).b,slope*.49);
    float luma = dot(back,float3(.2126,.7152,.0722));
    back += (back-luma) * (.31+.33*slope);
    float3 milk = dark ? lerp(float3(.246,.247,.262),float3(.166,.167,.181),mass)
                       : lerp(float3(.949,.949,.963),float3(.996,.996,1.),mass);
    float scatter = (.60+.26*mass-.10*pressure)*(1.-(.33+.27*mass)*slope);
    float3 c = lerp(back,milk,scatter);

    // A grazing reflection runs along the actual tangent. Secondary light
    // lands further inside the glass as its thickness grows.
    float along = dot(delta,tangent);
    float across = dot(delta,normal);
    float contact = soft_band(along,38.+17.*mass)*soft_band(across,68.);
    float roll = front*moving*soft_band(edge-2.1-2.4*thickness,1.4+1.3*thickness);
    float2 key = normalize(float2(-.47,-.88) + .32*source + float2(.15*strain,.21*speed));
    float glint = pow(abs(dot(normal,key)),6.);
    float fresnel = .035+.965*pow(1.-cosI,4.);
    float rim = 1.-smoothstep(.22,1.24,edge);
    float caustic = soft_band(edge-1.55-1.9*thickness,1.05+1.3*thickness);
    float halo = caustic*(.58*contact+.19*glint)+.68*roll;
    c += (dark ? float3(.048,.082,.12) : float3(.026,.042,.065))*halo;
    c -= soft_band(edge-1.8,1.14)*(dark ? .024 : .073)*saturate(.56+.60*normal.y);
    c += (dark ? .027 : .011)*slope*saturate(.3-normal.y);
    c += contact*(.006+.05*pressure)*(dark ? 1. : .48);
    float highlight = (.075+.27*glint+.14*contact+.36*front*moving+.07*mass)*rim
                      + .32*fresnel + (.045+.14*pressure)*slope*contact;
    c = lerp(c,float3(.965,.988,1.),saturate(highlight*glass_optics.z*(dark ? .67 : 1.22)));
    return float4(saturate(c),coverage*q.background.solid.a);
}

// A local, untinted focus transition. Sample the already painted caption
// just inside the rim. Five taps per axis stay within 10 device pixels.
float4 menu_label_pixel(Quad q, float2 pos, float softness) {
    float2 local = pos - q.bounds.origin;
    float2 inset = min(local, q.bounds.size - local);
    float feather = smoothstep(0., 3. * glass_scale, min(inset.x, inset.y));
    float scale = min(4.5, glass_scale * 1.45 * softness);
    static const float weights[5] = {.0625, .25, .375, .25, .0625};
    float3 color = 0.;
    [unroll] for (int i=0; i<5; ++i) {
        [unroll] for (int j=0; j<5; ++j) {
            color += weights[i]*weights[j]*lens_tap(pos + float2(i-2, j-2)*scale);
        }
    }
    return float4(color, feather * smoothstep(0., .25, softness));
}

#include "loupe.hlsl"
#include "effects.hlsl"

float4 glass_pixel(Quad q, float2 pos) {
    Hsla tag = q.background.solid;
    int kind = int(round(tag.s * 8.));
    bool dark = tag.l < .5;
    float2 lamp = saturate(float2(abs(tag.s-kind*.125)*20., ((dark ? .16 : .95)-tag.l)*10.));
    [branch] if (kind == 0 && tag.l == .5) {
        float edge=has_rounded_corners(q.corner_radii) ? saturate(.5-quad_sdf(pos,q.bounds,q.corner_radii)) : 1.;
        return float4(scene_color((pos-q.bounds.origin)/max(1.,q.bounds.size),int(round(tag.s*80.)),q.bounds.size),tag.a*edge);
    }
    [branch] if (kind == 1 && tag.l > .4 && tag.l < .6) return effect_pixel(q,pos);
    [branch] if (kind == 2 && tag.l > .4 && tag.l < .6) return group_pixel(q,pos);
    [branch] if (kind == 3 && tag.l > .4 && tag.l < .6) return loupe_pixel(q,pos,dark);
    [branch] if (kind == 8 && tag.l == .5) return menu_label_pixel(q, pos, lamp.x);
    [branch] if (kind == 8) return menu_pixel(q, pos, dark, lamp);
    [branch] if (kind == 0) return float4(welcome_color(pos/global_viewport_size, dark, lamp, q.border_color),tag.a);

    float2 local = pos - q.bounds.origin;
    // At 40 logical pixels the ring has a radius of 16 and a 3.6 wide
    // stroke. Fade the inner and outer edges over one *device* pixel.
    [branch] if (kind == 6 && tag.l == .5) {
        float2 v = local - q.bounds.size * .5;
        float span = min(q.bounds.size.x, q.bounds.size.y);
        float coverage = saturate(.5 + span * .045 - abs(length(v) - span * .4));
        if (coverage <= 0.) return 0.;
        float t = atan2(v.y, v.x) * .1591549431;
        float3 rgb = saturate(abs(frac(t + float3(0., 2./3., 1./3.))*6. - 3.) - 1.);
        return float4(rgb, coverage * tag.a);
    }
    // Contact follows the host, including square seams and keycap corners.
    // GPUI's inner strip has zero radii and lies wholly inside the outline.
    [branch] if (kind == 6) {
        float2 half_button = q.bounds.size*.5;
        float r = min(half_button.x, half_button.y);
        float dist = -quad_sdf(pos,q.bounds,q.corner_radii);
        float2 d = (local - lamp*q.bounds.size)/max(1.,r);
        d.x *= .82;
        float beam = exp2(-dot(d,d)*.62);
        float rim = (1.-smoothstep(.15,1.36,dist/glass_scale));
        float strength = (.16 + .35*rim)*beam + .045*rim;
        return float4(.84, .95, 1., saturate(.5+dist)*tag.a*strength);
    }
    // A feathered scroll edge keeps lines legible beneath the floating controls.
    // Zero at the seam so the edge disappears completely into the document.
    [branch] if (kind == 4) {
        float edge_coverage = has_rounded_corners(q.corner_radii)
            ? saturate(.5 - quad_sdf(pos,q.bounds,q.corner_radii)) : 1.;
        bool custom=tag.l>.4&&tag.l<.6;
        bool hard=custom&&tag.l>.5;
        int side=custom?int(round((tag.s-.5)*80.)):0;
        float2 uv=saturate(local/max(q.bounds.size,1.));
        float y=side<2?uv.y:uv.x;
        if (side==1||side==3) y=1.-y;
        if(hard) y=0.;
        // Bilinear taps cover the glyph strokes continuously, so the
        // approaching text dissolves without leaving shifted duplicates.
        static const float offsets[7] = {-5.36,-3.41,-1.46,0.,1.46,3.41,5.36};
        static const float weights[7] = {.042,.13,.25,.156,.25,.13,.042};
        float radius = min(1.38,glass_scale)*(1.-smoothstep(.13,.95,y));
        float3 frost = 0.;
        [unroll] for (int i = 0; i < 7; ++i) {
            [unroll] for (int j = 0; j < 7; ++j) {
                float2 tap = pos + float2(offsets[i], offsets[j]) * radius;
                frost += weights[i] * weights[j] * lens_tap(tap);
            }
        }
        float3 paper = dark ? float3(19.,19.,21.)/255. : float3(246.,246.,248.)/255.;
        if(custom){
            float4 tone=hsla_to_rgba(q.border_color);
            return float4(lerp(frost,tone.rgb,tone.a*(1.-.27*y)),edge_coverage*tag.a*(1.-smoothstep(.48,1.,y)));
        }
        return float4(lerp(frost,paper,.93-.44*y), edge_coverage*tag.a*(1.-smoothstep(.38,1.,y)));
    }

    float2 half_size = q.bounds.size * .5;
    float2 p = pos - q.bounds.origin - half_size;
    // An unbordered Lift quad can carry the two surface modes and tilt in
    // its unused border colour. Glass and resting controls share a centre.
    bool moving_lens = kind == 3 && q.border_color.a > 0.;
    bool card_lens = moving_lens && q.border_color.s > .5;
    float2 wave = 0.;
    float pulse = 0.;
    [branch] if (moving_lens) {
        half_size = max(1., half_size - 5.*glass_scale);
        bool vertical = q.border_color.l > .5;
        pulse = (q.border_color.l - (vertical ? .75 : .25)) / .24;
        float drift = 2.*q.border_color.h-1.;
        float tilt = (q.border_color.s - (card_lens ? .75 : .25)) / .24;
        float2 d = vertical ? p.yx : p;
        float2 u = clamp(d/(vertical ? half_size.yx : half_size),-1.,1.);
        float amplitude = min(4.1*glass_scale,min(half_size.x,half_size.y)*.23);
        // The nose fills on acceleration, the tail fills under braking.
        // A second even mode ripples out from the centre on contact and
        // release. Limit displacement to the apron around the painted quad.
        float lobe = u.x * (1.8 - 1.44*u.x*u.x);
        float flex = 1. - 2.*u.x*u.x;
        float2 delta;
        delta.x = drift*(.76 - 1.44*u.y*u.y) - .30*pulse*u.x;
        delta.y = drift*lobe*u.y + .65*tilt*flex + .65*pulse*u.y*flex;
        d -= amplitude*clamp(delta, -1., 1.);
        p = vertical ? d.yx : d;
        wave = vertical ? float2(tilt,drift) : float2(drift,tilt);
    }
    // GPUI strips the radii on the interior of a rounded fill. Derive the
    // optical surface from the complete bounds, not from an individual strip.
    float logical_radius = kind == 5 ? 34. : kind == 7 ? 28. : 23.;
    if ((kind == 1 || kind == 2 || kind == 7) && lamp.x > 0.)
        logical_radius = max(0., 129. * lamp.x - 1.);
    float radius = min(min(half_size.x,half_size.y),glass_scale*logical_radius);
    if (kind == 3) radius = card_lens ? min(17.*glass_scale,min(half_size.x,half_size.y)) : min(half_size.x, half_size.y);
    float2 v = abs(p) - half_size + radius;
    float2 outer = max(v,0.);
    float dist = radius - length(outer) - min(max(v.x,v.y),0.);
    float coverage = saturate(.5 + dist);
    // Differentiate the same deformed field that defines the silhouette.
    // Refraction, rim lights and the outline must bend in the same direction.
    float2 gradient = 0.;
    [branch] if (moving_lens) {
        gradient = -float2(ddx(dist), ddy(dist));
        coverage = saturate(.5 + dist / max(.65, length(gradient)));
    }
    if (coverage <= 0.) discard;
    float2 face = v.x > v.y ? float2(1,0) : float2(0,1);
    float2 normal = sign(p) * (max(v.x,v.y) > 0. ? outer/max(.0001,length(outer)) : face);
    if (moving_lens && dot(gradient,gradient) > .001) normal = normalize(gradient);
    float bevel = max(1., min(12.*glass_scale, radius*.82 + glass_scale));
    float slope = 1. - smoothstep(0.,bevel,max(dist,0.));
    float2 uv = p/max(half_size,1.);
    // Refract the view vector through a rounded meniscus (air -> glass).
    float sinI = .96 * slope;
    float sinT = sinI / 1.46;
    float bend = sinI * sqrt(1.-sinT*sinT) - sinT * sqrt(1.-sinI*sinI);
    float2 offset = normal * min(15., bend * bevel * 2.22) + uv * min(glass_scale,2.);
    // Clear press surface. The flat centre transmits the track directly.
    // At the shoulder rays look out towards the surrounding surface, then
    // turn back into the track in a very narrow band at the silhouette.
    [branch] if (kind == 3) {
        float edge = max(0.,dist)/glass_scale;
        float shoulder = smoothstep(.26, .82, slope);
        float fold = 1. - smoothstep(.16, 2.15, edge);
        float2 ray = pos + normal*(shoulder*min(4.,glass_scale*(2.7+.6*pulse))
                     - fold*min(18.,radius*(.67+.13*dot(wave,normal))));
        // The clear centre gently magnifies a rail passing under the
        // curved surface. Ease into the shoulder before its rays reverse.
        float crown = 1. - smoothstep(.13,.76,slope);
        ray -= clamp(p*(.14 + .04*pulse),-3.*glass_scale,3.*glass_scale)*crown;
        ray += min(1.6,glass_scale)*slope*(wave*.68+uv*pulse*.38);
        ray = pos + clamp((ray-pos)*glass_optics.x,-21.,21.);
        float3 c = lens_tap(ray);
        float2 split = normal*fold*min(1.5,.53*glass_scale*glass_optics.w);
        c.r = lerp(c.r,lens_tap(ray+split).r,.46);
        c.b = lerp(c.b,lens_tap(ray-split).b,.46);
        float2 light = normalize(float2(.76,-.65) + (lamp-.5)*float2(.7,-.48) + .21*wave);
        float facing = dot(normal,light);
        float glint = pow(abs(facing), 9.);
        float rim = 1.-smoothstep(.18,1.09,edge);
        float inside = soft_band(edge-1.27,.82);
        float2 contact = (uv-(2.*lamp-1.))*float2(.92,1.);
        float beam = exp2(-dot(contact,contact)*2.1);
        float upper = saturate(-normal.y*.56+.45);
        float luma = dot(c,float3(.2126,.7152,.0722));
        c += (c-luma)*(.17*slope+.46*fold);
        // A small contact light follows the grab, leaving the rail visible.
        c += (dark ? float3(.039,.082,.127) : float3(.006,.025,.045))*beam;
        c += saturate(dot(wave,normal)*.9 + pulse*.45)*slope*float3(.08,.102,.14);
        c += (dark ? float3(.02,.042,.093) : float3(-.062,-.023,.01))*fold;
        c -= (.010+.055*upper)*(dark ? .48 : 1.)*soft_band(edge-4.1,3.6);
        c -= (.034+.105*upper)*(dark ? .44 : 1.)*inside*(1.-.65*glint);
        c += (.012+.055*(1.-upper))*slope;
        c -= (dark ? .014 : .106)*fold*(1.-glint);
        c += (dark ? .067 : .014)*inside*glint;
        c = lerp(c,float3(.975,.995,1.),saturate((rim*(.12+.94*glint+.09*beam)
             + .18*glint*inside)*glass_optics.z)*(dark ? .74 : 1.));
        return float4(saturate(c),coverage*tag.a);
    }
    float2 ray = pos - clamp(offset * glass_optics.x,-14.,14.);
    // A compact status surface can land over very dense content.
    // Diffuse their strokes under the label, retaining color around the lip.
    [branch] if (kind == 7) {
        static const float taps[7] = {-5.4,-3.45,-1.5,0.,1.5,3.45,5.4};
        static const float weight[7] = {.052,.124,.204,.24,.204,.124,.052};
        float3 soft = 0.;
        float spread = min(1.55,1.22*glass_scale*glass_optics.y/3.)*(1.-.55*slope);
        [unroll] for (int i=0; i<7; ++i) {
            [unroll] for (int j=0; j<7; ++j) {
                soft += weight[i]*weight[j]*lens_tap(ray + spread*float2(taps[i], taps[j]));
            }
        }
        float3 milk = dark ? float3(.146,.146,.158) : float3(.995,.995,1.);
        float3 c = lerp(soft, milk, (dark ? .83 : .78)-.24*slope);
        float edge = max(0.,dist)/glass_scale;
        float shine = pow(abs(dot(normal,float2(-.48,-.877))), 5.);
        float rim = 1.-smoothstep(.32,1.35,edge);
        c -= (dark ? .016 : .045) * soft_band(edge-1.75,1.20)*saturate(.65+normal.y);
        c += (dark ? .022 : .009) * slope * saturate(.5-normal.y);
        c = lerp(c,1.,saturate(rim*(.24+.66*shine)*glass_optics.z)*(dark ? .36 : 1.));
        return float4(saturate(c), coverage*tag.a);
    }
    // Nine-tap filter and a small red/blue offset at the bevel. Combined
    // per-axis footprint stays within the copied 24px halo, even at high DPI.
    float blur = min(4., (kind == 1 ? 1.15 : 3.1) * glass_scale * glass_optics.y/3.);
    float2 x = float2(blur,0.);
    float2 y = float2(0.,blur);
    float3 refracted = .20*lens_tap(ray);
    refracted += .14*(lens_tap(ray+x) + lens_tap(ray-x) + lens_tap(ray+y) + lens_tap(ray-y));
    refracted += .06*(lens_tap(ray+x+y) + lens_tap(ray-x-y) + lens_tap(ray+x-y) + lens_tap(ray-x+y));
    [branch] if (slope > .035) {
        float2 split = normal * slope * min(1.1,.72*glass_scale*glass_optics.w);
        refracted.r = lerp(refracted.r,lens_tap(ray+split).r,.56);
        refracted.b = lerp(refracted.b,lens_tap(ray-split).b,.56);
    }

    float edge = max(0.,dist)/glass_scale;
    float2 delta = ((kind == 5 ? lamp*global_viewport_size : glass_cursor)-pos)/glass_scale;
    float glint = exp2(-dot(delta,delta)/7400.);
    float incidence = dot(normal, float2(-.49,-.872));
    float shine = pow(saturate(abs(incidence)), 4.);
    float rim = 1.-smoothstep(.35,1.32,edge);
    float fresnel = .045 + .955*pow(1.-sqrt(1.-sinI*sinI), 4.);
    float3 milk = dark ? float3(.21,.21,.225) : float3(1.,1.,1.);
    float opacity = kind == 1 ? .64 : kind == 2 ? .57 : (dark ? .65 : .71);
    if (kind == 2) milk = dark ? float3(.20,.207,.227) : float3(.952,.957,.967);
    if (kind == 5 && dark) milk = float3(.093,.114,.17);
    // Soften the center, keep transmitted color at the rounded meniscus.
    float3 c = lerp(refracted,milk,opacity*(1.-(kind == 5 ? .64 : .38)*slope));
    c += (dark ? .012 : .009) * saturate(.35-uv.y);
    c -= (dark ? .015 : .024) * soft_band(edge-1.8,1.1) * saturate(.52-incidence);
    if (kind == 5) {
        // The apparent light on a curved rim slides along its tangent.
        // Its normal controls the falloff across the edge. The face has only
        // a broad, oblique reflection that travels more slowly than the hand.
        float2 source = (lamp*global_viewport_size - q.bounds.origin - half_size)/half_size;
        float2 tangent = float2(-normal.y, normal.x);
        float along = dot(delta - .08*source*half_size/glass_scale,tangent);
        float across = dot(delta,normal);
        // The outside light converges into a narrow reflection at the lip.
        // Once the pointer is inside, the refracted lobe separates from it
        // and scatters a little of the landscape's colour into the shoulder.
        float inside = 1.-smoothstep(-65.,22.,across);
        float focus = 1.45 + 2.35*inside;
        glint = soft_band(along,43.+16.*inside)*soft_band(across,92.);
        float caustic = soft_band(edge-focus,1.16+1.23*inside);
        float diffuse = soft_band(edge-focus-3.9,4.6)*(.17+.29*inside);
        float3 tint = saturate(.64+.7*refracted);
        c += glint*(caustic+diffuse)*tint*(dark ? float3(.16,.226,.286) : float3(.11,.128,.16));
        float facet = soft_band(along + 8.*dot(source,tangent),24.) * soft_band(across,79.);
        c += facet*soft_band(edge-.93,.57)*float3(.16,.19,.21);
        float sheen = soft_band(dot(uv,float2(.87,.49)) + .36*source.x + .18*source.y,.48);
        c += sheen*(dark ? float3(.008,.012,.019) : float3(.012,.011,.009));
        c -= glint*soft_band(edge-focus-6.5,3.6)*(dark ? .013 : .049);
    } else {
        c += (dark ? .023 : .018)*glint;
    }
    float light = rim*(.085 + .43*shine + .18*max(0.,incidence) + .25*glint)
                + slope*(.008 + .018*shine + .022*glint) + .21*fresnel;
    // Edge contrast follows the transmitted color, with a narrower highlight
    // against a dark background.
    float edge_light = kind == 5 ? 1.28 + .80*glint : 1.;
    c = lerp(c, float3(.99,.995,1.), saturate(light * edge_light * glass_optics.z * (dark ? .37 : .97)));
    return float4(saturate(c), coverage*tag.a);
}
