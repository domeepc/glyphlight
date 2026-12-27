// One fragment here becomes one character on screen. Alpha carries the material row.
in vec3 v_pos;
in vec3 v_normal;
in vec4 v_color;
out vec4 frag;

const float WATER = 2.0, GROUND = 3.0, GLOW = 6.0, BONE = 7.0;
// `mesh::FINE`, added to the row of what is written with small letters.
const float FINE = 16.0;

// The dark under the floating characters: depth, the wood upside down and a faint glow where the moon
// lies. Water vertices carry their offset from the middle of the moon instead of a colour.
vec3 water(vec2 local) {
    float t = u_mood.x;
    vec2 slope = waves(v_pos.xy, t);
    vec2 lies = unturned(local), ripple = unturned(slope);
    vec2 view = vec2(lies.x - lies.y, (lies.x + lies.y) * 0.5) * 0.7071;
    float moon = 1.8 * moon_face(view + ripple.x * vec2(0.3, -0.3) + ripple.y * vec2(-0.2, 0.4));
    float tree = mirrored(v_pos.xy + slope * 2.0);
    vec3 sky = vec3(0.045, 0.085, 0.150) * (0.4 + 0.6 * u_mood.y) * (1.0 + 2.0 * dot(ripple, vec2(0.7))) * u_sky.rgb;
    vec3 glow = vec3(0.13, 0.18, 0.26) * moon * (0.4 + u_mood.y) * (1.0 - tree) * u_sky.rgb;
    return mix(sky, vec3(0.008, 0.016, 0.024), tree) + glow + lit(v_pos, vec3(0, 0, 1), vec3(0.5)) * 0.07;
}

void main() {
    float material = floor(v_color.a + 0.5);
    bool mirror = u_grid.z > 1.5, actor = u_grid.z > 0.5 && u_grid.z < 2.5;
    float high = v_pos.z - WATER_LEVEL;
    // Fine solids of the static world are left to the small grid, which marks itself in `u_grid.w`.
    bool fine = material >= FINE, placed = u_grid.w > 1.5;
    if (fine) material -= FINE;
    if (fine && u_grid.z < 0.5 && u_grid.w < 0.5) discard;
    // What stands under water is not mirrored, nor what lies flat.
    if (mirror && (high < 0.0 || material == GROUND || material == WATER)) discard;
    // Water lies under the dry ground too, and would show past the edge of the map.
    if (material == WATER && damp(v_pos.xy) < 0.5) discard;
    // A square of the world that is faded out dissolves.
    if (u_turn.z > 0.0 && bayer(gl_FragCoord.xy + u_grid.xy) < u_turn.z) discard;
    // Open whatever stands between the camera and the player.
    if ((!actor || placed) && !mirror && u_fx.y > 0.5 && material != GROUND && material != WATER && v_pos.z > 0.25) {
        vec3 here = iso(v_pos), him = iso(u_player.xyz + vec3(0, 0, 0.8));
        vec2 off = (here.xy - him.xy) / u_player.w;
        float hole = 1.0 - smoothstep(1.2, 2.3, length(off * vec2(0.85, 0.8)) / u_fx.y);
        if (here.z < him.z - 0.012 && bayer(gl_FragCoord.xy + u_grid.xy) < hole * 1.6) discard;
    }
    vec3 c;
    if (material == GLOW || material == BONE) {
        c = v_color.rgb;
    } else if (material == WATER) {
        c = water(v_color.rg);
    } else if (placed) {
        // Lit as the rest of the world, without its grain, so that it is no brighter than what it stands on.
        c = lit(v_pos, normalize(v_normal), v_color.rgb * 1.7);
    } else if (actor) {
        // People look drawn: their own colour in soft steps of light, a fill from the viewer. The
        // steps blend into one another, so that round forms turn and lantern flicker does not pop.
        vec3 n = normalize(v_normal);
        vec3 view = vec3(turned(vec2(-0.61, -0.61)), 0.5);
        // The normal as the usual view would have it: the fill and the rim are lights of the picture.
        vec3 seen = vec3(unturned(n.xy), n.z);
        vec3 light = lit(v_pos, n, vec3(1.3))
                   + vec3(0.75, 0.85, 1.0) * (0.14 + 0.24 * max(dot(n, view), 0.0));
        float e = max(light.r, max(light.g, light.b));
        float level = 0.34 + 0.17 * (smoothstep(0.25, 0.45, e) + smoothstep(0.45, 0.70, e)
                                   + smoothstep(0.70, 1.05, e) + smoothstep(1.05, 1.60, e));
        // Sides turned from the upper left fall away even where the lantern floods them.
        level *= 0.58 + 0.56 * smoothstep(-0.3, 0.95, dot(seen, vec3(-0.72, 0.12, 0.68)));
        c = v_color.rgb * light / e * level;
        // Cold light catches the edge that faces the moon, up and to the left, lantern or no lantern.
        float rim = smoothstep(0.55, 0.25, dot(n, view)) * smoothstep(0.2, 0.5, dot(seen, vec3(-0.6, 0.6, 0.5)));
        c += vec3(0.08, 0.13, 0.22) * rim * u_sky.rgb;
        // Never pure black, which marks a contact shadow.
        c += 0.006;
    } else {
        float grain = material == GROUND
            ? 0.35 + 1.5 * noise(v_pos.xy * 2.3) * noise(v_pos.xy * 7.0 + 9.0)
            : 1.1 + 1.0 * noise(v_pos.xy * 6.0 + vec2(v_pos.z * 1.7, v_pos.z * 5.0));
        c = lit(v_pos, normalize(v_normal), v_color.rgb * grain);
    }
    if (!actor || placed) c = mist(c, v_pos);
    if ((!actor || placed) && material != GLOW) c = lamplit(c, v_pos);
    // Contact shadows are pure black and thinned, so the ground shows through them.
    bool shadow = actor && max(c.r, max(c.g, c.b)) == 0.0;
    if (shadow && bayer(gl_FragCoord.xy + u_grid.xy) > 0.6) discard;
    if (mirror) {
        // The shadow at his feet is not mirrored either, and what is high up fades.
        if (shadow) discard;
        frag = vec4(c, actor ? mix(1.0, 0.6, smoothstep(0.3, 2.4, high)) : mix(0.8, 0.3, smoothstep(0.3, 5.0, high)));
        return;
    }
    frag = vec4(c, (material + 1.0) / 16.0);
}
