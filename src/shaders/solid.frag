// One fragment here becomes one character on screen. Alpha carries the material row.
in vec3 v_pos;
in vec3 v_normal;
in vec4 v_color;
flat in float v_mark;
out vec4 frag;

// How much more of light that has come through a pane is seen in the dust.
const float STAINED = 6.0;

// The dark under the floating characters: depth, the wood upside down and a faint glow where the moon
// lies. Water vertices carry their offset from the middle of the moon instead of a colour.
vec3 water(vec2 local) {
    float t = u_mood.x;
    vec3 ring = rings(v_pos.xy);
    vec2 slope = waves(v_pos.xy, t) + ring.xy;
    vec2 lies = unturned(local), ripple = unturned(slope);
    vec2 view = vec2(lies.x - lies.y, (lies.x + lies.y) * 0.5) * 0.7071;
    float moon = 1.8 * moon_face(view + ripple.x * vec2(0.3, -0.3) + ripple.y * vec2(-0.2, 0.4)) * u_direct.w;
    float tree = mirrored(v_pos.xy + slope * 2.0);
    vec3 sky = vec3(0.045, 0.085, 0.150) * (0.4 + 0.6 * u_mood.y) * (1.0 + 2.0 * dot(ripple, vec2(0.7))) * u_sky.rgb;
    // A pool under rock mirrors no sky.
    if (u_tall.w > 0.5) sky *= 0.08 + 0.92 * open_sky(v_pos, vec3(0, 0, 1));
    vec3 glow = vec3(0.13, 0.18, 0.26) * moon * (0.4 + u_mood.y) * (1.0 - tree) * u_sky.rgb;
    vec3 face = normalize(vec3(-slope, 1.0));
    vec3 shone = glints(v_pos, face, vec3(turned(vec2(-0.612, -0.612)), 0.5), 50.0) * 0.12;
    vec3 light = lit(v_pos, vec3(0, 0, 1), vec3(0.5));
    // A ring's crest catches what light there is.
    return mix(sky, vec3(0.008, 0.016, 0.024), tree) + glow + shone + light * 0.07 + (sky * 9.0 + light * 1.2) * max(ring.z, 0.0);
}

// A surface of the world under the weather: snow lying on what looks up, and rain darkening it and making it
// shine back the lantern and the sky.
vec3 weathered(vec3 p, vec3 n, vec3 albedo, float material) {
    float white = u_snow.x, wet = u_open.w;
    // Puddles stay when the ground round them has dried.
    float held = material == GROUND && u_puddles.z > 0.5 ? puddles(p.xy, 1.0) : 0.0;
    wet = max(wet, held);
    if (white <= 0.0 && wet <= 0.0) return lit(p, n, albedo);
    float open = open_sky(p, n), up = smoothstep(0.35, 0.8, n.z);
    // Patches that grow until they meet.
    float patchy = noise(p.xy * 1.3) * 0.7 + noise(p.xy * 4.1 + 3.0) * 0.3;
    float snow = open * up * smoothstep(0.0, 0.2, white * 1.2 - patchy);
    wet *= open * (1.0 - snow) * float(material == STONE || material == GROUND || material == WOOD);
    albedo = mix(albedo * mix(1.0, 0.55, wet * up), vec3(0.62, 0.68, 0.78) * (0.92 + 0.16 * noise(p.xy * 5.0)), snow);
    vec3 c = lit(p, n, albedo);
    // Snow by the lantern keeps its grain instead of burning out.
    float peak = max(c.r, max(c.g, c.b)), over = max(peak - 0.45, 0.0);
    c *= mix(1.0, (peak - over + over / (1.0 + 1.6 * over)) / max(peak, 0.001), snow);
    if (wet * up <= 0.0) return c;
    float puddle = material == GROUND ? puddles(p.xy, wet) : 0.0;
    vec3 ring = puddle > 0.0 ? rings(p.xy) * puddle : vec3(0.0);
    vec3 view = normalize(vec3(turned(vec2(-0.612, -0.612)), 0.5));
    // Roughness stirs the glint; a puddle lies flat.
    vec3 rough = vec3(noise(p.xy * 6.0), noise(p.xy * 6.0 + 40.0), 0.5) - 0.5;
    vec3 face = normalize(n + rough * 0.5 * (1.0 - puddle) - vec3(ring.xy, 0.0));
    float shine = 0.03 + 0.09 * puddle * noise(p.xy * 2.0 + u_mood.x * vec2(0.3, 0.2)) * (0.4 + 1.2 * noise(p.xy * 9.0));
    // Those of `Look::puddles` are as open water: the sky lies in them.
    if (u_puddles.z > 0.5) shine += 0.8 * puddle * (0.6 + 0.8 * noise(p.xy * vec2(1.7, 1.1) + u_mood.x * 0.2));
    vec3 sheen = vec3(0.55, 0.75, 1.1) * shine * u_mood.y * u_sky.rgb * u_open.rgb * wet * up;
    // Held down, or a bright noon makes white blots of them.
    float bright = max(sheen.r, max(sheen.g, sheen.b));
    c += sheen / (1.0 + bright * 7.0);
    // A ring's crest catches what light there is.
    c += (c * 4.0 + vec3(0.28, 0.38, 0.56) * u_mood.y * u_sky.rgb * u_open.rgb) * max(ring.z, 0.0);
    c += glints(p, face, view, mix(12.0, 60.0, puddle)) * (0.1 + 0.25 * puddle) * wet * up;
    vec3 to = u_light.xyz - p;
    float d = length(to);
    float reach = max(1.0 - d / max(u_light.w, 0.001), 0.0);
    if (reach > 0.0) {
        float back = max(dot(reflect(-view, face), to / d), 0.0);
        float glint = pow(back, mix(12.0, 60.0, puddle)) * (0.35 + 0.65 * puddle) * reach;
        c += LAMP * u_lamp.rgb * glint * lamp_seen(-to / d, d) * wet * up * stained(-to / d, d, 0, LANTERN_FAR);
    }
    return c;
}

// What `Material::Metal` and `Ice` mirror: the lamps, the lantern and a little of the sky.
vec3 polished(vec3 p, vec3 n, vec3 albedo, float material) {
    vec3 view = normalize(vec3(turned(vec2(-0.612, -0.612)), 0.5));
    bool ice = material == ICE;
    float sharp = ice ? 50.0 : 14.0;
    vec3 sum = glints(p, n, view, sharp);
    vec3 to = u_light.xyz - p;
    float d = length(to), reach = max(1.0 - d / max(u_light.w, 0.001), 0.0);
    if (reach > 0.0) sum += LAMP * u_lamp.rgb * pow(max(dot(reflect(-view, n), to / d), 0.0), sharp) * reach * lamp_seen(-to / d, d) * stained(-to / d, d, 0, LANTERN_FAR);
    float slant = 1.0 - max(dot(n, view), 0.0);
    vec3 sky = vec3(0.13, 0.25, 0.41) * u_mood.y * u_sky.rgb * u_open.rgb * open_sky(p, n) * slant * slant;
    return ice ? sum * 0.6 + sky * 0.8 : (sum * 1.4 + sky * 0.6) * (0.25 + albedo);
}

// The light in the air between the viewer and `p`: shafts of the great light where it comes through, and a glow
// round each lamp.
vec3 dust(vec3 p) {
    vec3 view = normalize(vec3(turned(vec2(-0.612, -0.612)), 0.5));
    // Still: the same threshold for a cell from frame to frame.
    float shift = bayer(gl_FragCoord.xy + u_grid.xy);
    // Shafts through panes are narrow, and their colours must not break up: shorter steps.
    int steps = u_snow.z > 0.5 ? 48 : 12;
    float far = 28.8 / float(steps);
    vec3 lit_air = vec3(0.0);
    for (int i = 0; i < steps; i++) {
        vec3 q = p + view * (float(i) + shift) * far;
        float thin = 1.0 - smoothstep(20.0, 32.0, q.z - u_span.w);
        if (thin <= 0.0) break;
        vec4 pane = moon_stained(q);
        // What has come through a pane is seen wherever it is, and more strongly, for all that the pane has taken.
        float under = u_tall.w > 0.5 && pane.w < 1.0 ? 1.0 - smoothstep(0.05, 0.5, probes(q, vec3(0.0)).a) : 1.0;
        under = mix(under, STAINED, pane.w);
        if (under > 0.0) lit_air += moon_seen(q) * under * thin * (0.55 + 0.9 * noise(q.xy * 0.45 + q.z * vec2(0.3, -0.2))) * pane.rgb;
    }
    if (u_snow.z > 0.5) lit_air *= 12.0 / float(steps);
    vec3 c = vec3(0.30, 0.42, 0.72) * u_mood.y * u_direct.rgb * u_sky.rgb * lit_air * 0.035;
    ivec2 some = listed(1, p.xy - view.xy / view.z * p.z);
    for (int k = some.x; k < some.y; k++) {
        vec4 at, colour;
        int i = lamp_of(k, at, colour);
        // The point of the view nearest the lamp.
        vec3 off = p + view * max(dot(at.xyz - p, view), 0.0) - at.xyz;
        float d = length(off), glow = max(1.0 - d / (at.w * 0.45), 0.0);
        if (glow <= 0.0) continue;
        float seen = d < 0.3 ? 1.0 : past(toward_at(off / d), d, i + 1, colour.w);
        c += colour.rgb * glow * glow * glow * (0.2 + 0.8 * seen) * 0.09 * u_lamp.w * stained(off / max(d, 0.001), d, i + 1, colour.w);
    }
    c *= u_air.y;
    // Ink, not neon: it never climbs far.
    return c / (1.0 + max(c.r, max(c.g, c.b)) * 2.0);
}

void main() {
    float material = floor(v_color.a + 0.5);
    bool mirror = u_grid.z > 1.5, actor = u_grid.z > 0.5 && u_grid.z < 2.5;
    float high = v_pos.z - WATER_LEVEL;
    // Fine solids of the static world are left to the small grid, which marks itself in `u_grid.w`.
    bool fine = material >= FINE, placed = u_grid.w > 1.5;
    if (fine) material -= FINE;
    if (fine && u_grid.z < 0.5 && u_grid.w < 0.5) discard;
    // What stands under water is not mirrored, nor the ground, which only hides what is behind it.
    if (mirror && (high < 0.0 || material == WATER)) discard;
    if (mirror && material == GROUND) {
        frag = vec4(0.0);
        return;
    }
    // Water lies under the dry ground too, and would show past the edge of the map.
    if (material == WATER && damp(v_pos.xy) < 0.5) discard;
    // A square of the world that is faded out dissolves.
    if (u_turn.z > 0.0 && bayer(gl_FragCoord.xy + u_grid.xy) < u_turn.z) discard;
    // Open whatever stands between the camera and the player.
    if ((!actor || placed) && !mirror && u_fx.y > 0.5 && material != GROUND && material != WATER && v_pos.z - u_span.w > 0.25) {
        vec3 here = iso(v_pos), him = iso(u_player.xyz + vec3(0, 0, 0.8));
        vec2 off = (here.xy - him.xy) / u_player.w;
        float hole = 1.0 - smoothstep(1.2, 2.3, length(off * vec2(0.85, 0.8)) / u_fx.y);
        if (here.z < him.z - 0.012 * u_tall.z && bayer(gl_FragCoord.xy + u_grid.xy) < hole * 1.6) discard;
    }
    // `Look::open`.
    if (u_air.x > 0.0 && (!actor || placed) && material != WATER
        && bayer(gl_FragCoord.xy + u_grid.xy) < opened(v_pos)) discard;
    // Of a pane only some characters are written, always the same ones, and the rest is seen through.
    if (material == GLASS && bayer(gl_FragCoord.xy + u_grid.xy) > 0.4) discard;
    vec3 c;
    if (material == GLOW || material == BONE) {
        c = v_color.rgb;
    } else if (material == WATER) {
        c = water(v_color.rg);
    } else if (placed) {
        // Lit as the rest of the world, without its grain, so that it is no brighter than what it stands on.
        c = weathered(v_pos, normalize(v_normal), v_color.rgb * 1.7, material);
    } else if (actor) {
        // People look drawn: their own colour in soft steps of light, a fill from the viewer. The
        // steps blend into one another, so that round forms turn and lantern flicker does not pop.
        vec3 n = normalize(v_normal);
        vec3 view = vec3(turned(vec2(-0.61, -0.61)), 0.5);
        // The normal as the usual view would have it: the fill and the rim are lights of the picture.
        vec3 seen = vec3(unturned(n.xy), n.z);
        // `Look::figures.shade`: the deep one starts near black and leaves the light to pick out what faces it.
        float deep = u_snow.y;
        vec3 light = lit(v_pos, n, vec3(1.3))
                   + vec3(0.75, 0.85, 1.0) * mix(0.14 + 0.24 * max(dot(n, view), 0.0),
                                                 0.05 + 0.10 * max(dot(n, view), 0.0), deep);
        float e = max(light.r, max(light.g, light.b));
        vec4 steps = vec4(smoothstep(0.25, 0.45, e), smoothstep(0.45, 0.70, e),
                          smoothstep(0.70, 1.05, e), smoothstep(1.05, 1.60, e));
        float level = mix(0.34 + 0.17 * dot(steps, vec4(1.0)), 0.10 + dot(steps, vec4(0.16, 0.22, 0.26, 0.30)), deep);
        // Sides turned from the upper left fall away even where the lantern floods them.
        float facing = dot(seen, vec3(-0.72, 0.12, 0.68));
        level *= mix(0.58 + 0.56 * smoothstep(-0.3, 0.95, facing), 0.16 + 1.2 * smoothstep(0.0, 0.95, facing), deep);
        c = v_color.rgb * light / e * level;
        // Cold light catches the edge that faces the moon, up and to the left, lantern or no lantern.
        float rim = smoothstep(0.55, 0.25, dot(n, view)) * smoothstep(0.2, 0.5, dot(seen, vec3(-0.6, 0.6, 0.5)));
        c += vec3(0.08, 0.13, 0.22) * rim * u_sky.rgb * (1.0 + 1.6 * deep);
        if (material >= METAL) c += polished(v_pos, n, v_color.rgb, material);
        // Never pure black, which marks a contact shadow.
        c += 0.006;
    } else {
        float grain = material == GROUND
            ? 0.35 + 1.5 * noise(v_pos.xy * 2.3) * noise(v_pos.xy * 7.0 + 9.0)
            : 1.1 + 1.0 * noise(v_pos.xy * 6.0 + vec2(v_pos.z * 1.7, v_pos.z * 5.0));
        vec3 n = normalize(v_normal);
        if (material == PAPER || material == GLASS) {
            // What lights its back shows through: a lamp, the day, and the shadow of what stands between.
            if (dot(n, vec3(turned(vec2(-0.61, -0.61)), 0.5)) < 0.0) n = -n;
            vec3 rib = v_color.rgb * (0.85 + 0.3 * noise(v_pos.xy * 3.0 + v_pos.z * 3.0));
            c = lit(v_pos, n, rib * 0.25) + lit(v_pos - n * 0.3, -n, rib * 0.6);
            // A soft glow that never burns out, or nothing could be seen on it.
            c /= 1.0 + max(c.r, max(c.g, c.b)) * 0.9;
        } else {
            c = weathered(v_pos, n, v_color.rgb * grain, material);
            if (material >= METAL) c += polished(v_pos, n, v_color.rgb, material);
            // Written as water is, which is `Ice`'s row; what is marked as water itself mirrors at the water's level.
            if (material == GROUND && u_puddles.z > 0.5 && open_sky(v_pos, n) > 0.5
                && puddles(v_pos.xy, 1.0) > 0.4 && u_snow.x < 0.5) material = ICE;
        }
    }
    if (!actor || placed) c = mist(c, v_pos);
    if ((!actor || placed) && material != GLOW) c = lamplit(c, v_pos);
    // Only on the grid of the world's characters: the finer ones have too many samples for a march each.
    if (u_air.y > 0.0 && u_grid.z < 0.5 && u_grid.w < 0.5) c += dust(v_pos);
    // Contact shadows are pure black and thinned, so the ground shows through them.
    bool shadow = actor && max(c.r, max(c.g, c.b)) == 0.0;
    // With `Look::shadows` the light itself makes them.
    if (shadow && (u_shade.x > 0.5 || bayer(gl_FragCoord.xy + u_grid.xy) > 0.6)) discard;
    if (mirror) {
        // The shadow at his feet is not mirrored either, and what is high up fades.
        if (shadow) discard;
        frag = vec4(c, actor ? mix(1.0, 0.6, smoothstep(0.3, 2.4, high)) : mix(0.8, 0.3, smoothstep(0.3, 5.0, high)));
        return;
    }
    // The mark of a figure goes in the bits that the row leaves free; `letters.frag` takes it out.
    // Whole steps of 255, so that no card rounds `Bone`'s half of one down, which would read as a mark.
    frag = vec4(c, (floor((material + 1.0) * 15.9375 + 0.5) + v_mark) / 255.0);
}
