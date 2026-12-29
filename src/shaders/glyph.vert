// Free-standing characters: grass, needles, leaves, motes and all UI text.
in vec2 corner;
in vec3 pos;
in vec3 color;
in vec4 style; // character, size, angle, sway
out vec2 v_uv;
out vec3 v_color;
#ifdef FLOATING
out float v_glow;
#else
out float v_shown; // how much of what is behind it hides
#endif
uniform sampler2D tex0; // glyph atlas

// 0..1: how hard a gust blows at `q` of the air that the wind carries along.
float gust(vec2 q) {
    return smoothstep(0.42, 0.80, noise(q * 0.22) * 0.8 + noise(q * 0.61 + 7.0) * 0.2);
}

// How far what is rooted near `at` leans over the ground, as a slope, `up` over its root; in z how hard the wind pushes.
vec3 leaning(vec2 at, float sway, float up) {
    float t = u_mood.x, blows = length(u_plants.xy);
    // A plant follows the wind late and swings past it, the taller the slower. What pushed it a while ago is what
    // stands a little upwind now.
    vec2 q = at - u_wind.zw * GUSTS, back = u_plants.xy * GUSTS * DRIFT * (0.22 + 0.1 * min(up, 5.0));
    float push = max(1.45 * gust(q + back) - 0.45 * gust(q + back * 3.0), -0.4);
    vec2 lean = u_plants.xy * sway * (0.5 + 3.2 * push);
    // It breathes even in still air.
    lean += vec2(sin(t * 1.4 + at.x * 0.6 + at.y * 0.4), sin(t * 1.1 + at.y * 0.5 - at.x * 0.3)) * sway * (0.3 + 0.25 * blows);
    return vec3(lean / (1.0 + 0.4 * length(lean)), push * min(blows, 1.0));
}

// The same for feet that tread it down, from `root`.
vec2 trodden(vec3 root) {
    vec2 sum = vec2(0.0);
    for (int i = 0; i < int(u_plants.w); i++) {
        vec2 off = root.xy - u_treads[i].xy;
        float far = length(off), near = max(1.0 - far / 0.8, 0.0) * u_treads[i].w;
        if (near > 0.0 && abs(root.z - u_treads[i].z) < 0.7) sum += off / max(far, 0.05) * near * 2.2;
    }
    return sum / (1.0 + 0.3 * length(sum));
}

void main() {
    // Half a texel in from the cell's edge, or the character below bleeds in.
    vec2 cell = clamp(vec2(corner.x + 0.5, 1.0 - corner.y), 0.5 / GLYPH_PX, 1.0 - 0.5 / GLYPH_PX);
    // `mesh::Batch::sprig` packs more over the character.
    float ch = mod(style.x, SPRIG);
    v_uv = (vec2(mod(ch, 16.0), floor(ch / 16.0) - 2.0) + cell) / vec2(textureSize(tex0, 0)) * GLYPH_PX;
    vec2 shape = vec2(corner.x * GLYPH_PX.x / GLYPH_PX.y, corner.y) * style.y;
#ifndef FLOATING
    v_shown = 1.0;
#endif
#if defined(FLOATING)
    // A character lying on water, packed as `mesh::Batch::water_tile` says.
    float t = u_mood.x;
    float run = -2.0 - style.w;
    float own = hash(pos.xy * 37.0);
    vec3 p = pos;
    float size = style.y;
    vec2 way = vec2(cos(style.z), sin(style.z));
    if (run > 0.0) {
        // Drifts a short way and starts again, shrunk to nothing at both ends so nothing pops.
        float s = fract(t * run / 1.3 + own);
        p.xy += way * (s - 0.5) * 1.3;
        size *= smoothstep(0.0, 0.25, s) * smoothstep(1.0, 0.75, s);
    }
    // Running water is shorter, quicker and more broken.
    vec2 slope = run > 0.0 ? waves((p.xy - way * t * run) * 1.9, t * 1.3) * 1.25 : waves(p.xy, t);
    vec3 ring = rings(p.xy);
    slope += ring.xy;
    vec3 normal = normalize(vec3(-slope, 1.0));
    vec3 view = vec3(turned(vec2(-0.612, -0.612)), 0.5);
    vec3 ray = reflect(-view, normal);
    vec3 still = vec3(turned(vec2(0.612, 0.612)), 0.5);
    // How the ripple moves what is mirrored: across the screen, and up it.
    vec2 moved = unturned((ray - still).xy);
    vec2 swerve = vec2(dot(moved, vec2(0.7071, -0.7071)), dot(moved, vec2(0.7071, 0.7071)));

    // The moon stands in the lake as a round image, its edge only just stirred by the ripples.
    vec2 off_moon = unturned(color.xy);
    vec2 from_moon = vec2(off_moon.x - off_moon.y, (off_moon.x + off_moon.y) * 0.5) * 0.7071;
    float disc = moon_face(from_moon + swerve * vec2(0.25, 0.4));
    // Below it a short trail of light, broken where a ripple turns away.
    float below = -from_moon.y - MOON_ROUND;
    float spark = smoothstep(1.0, 0.5, abs(from_moon.x + swerve.x * 1.5) / max(1.0 - 0.25 * below, 0.2))
                * smoothstep(0.0, 0.2, below) * smoothstep(2.4, 0.8, below) * smoothstep(-0.12, 0.04, swerve.y);
    float tree = mirrored(p.xy + swerve * 0.7);
    float moon = max(disc, spark) * color.z * u_direct.w;
    if (moon > 0.0) moon *= moon_seen(p) * (1.0 - tree) * min(0.4 + u_mood.y, 1.0);

    // The lantern is mirrored where it truly would be.
    float lamp = 0.0;
    vec3 to = u_light.xyz - p;
    float far = length(to);
    float reach = max(1.0 - far / max(u_light.w, 0.001), 0.0);
    if (reach > 0.0) {
        vec3 toward = to / far;
        float toward_it = max(dot(reflect(-view, normalize(vec3(-slope * 1.6, 1.0))), toward), 0.0);
        lamp = (pow(toward_it, 90.0) + 0.22 * pow(toward_it, 8.0) + 0.7 * reach * reach) * min(reach * 2.0, 1.0)
               * lamp_seen(-toward, far) * min(color.z * 2.0, 1.0);
    }
    vec3 others = glints(p, normalize(vec3(-slope * 1.6, 1.0)), view, 60.0) * min(color.z * 2.0, 1.0);

    // What is left is the dark sky, brighter on the faces seen at a slant.
    float slant = 1.0 - max(dot(normal, view), 0.0);
    vec3 sky = vec3(0.13, 0.25, 0.41) * (0.4 + 0.6 * u_mood.y) * (0.25 + 2.6 * slant * slant)
             * (1.0 - 0.85 * tree) * min(color.z * 2.0, 1.0) * (run > 0.0 ? 1.35 : 1.0) * u_sky.rgb;
    // A pool under rock mirrors no sky.
    if (u_tall.w > 0.5) sky *= 0.08 + 0.92 * open_sky(p, vec3(0, 0, 1));
    vec3 glint = vec3(0.50, 0.62, 0.78) * u_sky.rgb * moon
               + vec3(1.0, 0.62, 0.27) * u_lamp.rgb * min(lamp, 1.0) * (1.0 - 0.8 * disc);
    v_color = sky * (1.0 - min(moon + lamp, 1.0)) + glint;
    v_color += probes(p + vec3(0, 0, 0.3), vec3(0, 0, 1)).rgb * 0.15 + others * 0.4;
    v_color *= 1.0 + 3.0 * max(ring.z, -0.25);
    v_color = grade(mist(v_color, p) , iso(p).z * u_tall.y, 0.82);
    v_glow = smoothstep(0.3, 0.9, max(moon * 0.6, lamp)) * 0.14;
    // Catching light swells a character a little.
    size *= 0.82 + 0.34 * min(moon + lamp, 1.0);

    // The tile's own two edges in the world, leaning far more than the water does so it is seen to turn,
    // and spinning slowly about its own middle.
    vec3 lean = normalize(vec3(-slope * 4.5, 1.0));
    float spin = -0.7854 + 0.8 * sin(t * (0.25 + 0.5 * own) + own * 40.0);
    vec3 side = vec3(turned(vec2(cos(spin), sin(spin))), 0.0);
    vec3 u = normalize(side - lean * dot(side, lean));
    vec3 v = cross(lean, u);
    vec2 us = unturned(u.xy), vs = unturned(v.xy);
    vec2 across = vec2(dot(us, vec2(0.7071, -0.7071)), dot(us, vec2(0.7071)) * 0.5 + u.z * 0.866);
    vec2 up = vec2(dot(vs, vec2(0.7071, -0.7071)), dot(vs, vec2(0.7071)) * 0.5 + v.z * 0.866);
    // Seen edge on it is a thin line, never nothing and never turned over.
    up.y = sqrt(up.y * up.y + 0.05);
    size *= 1.0 - u_turn.z;
    vec3 at = iso(p);
    at.xy += (across * shape.x + up * (shape.y - size * 0.5) * (size / style.y)) * u_player.w * (size / style.y);
    // Just clear of the sheet it floats on.
    at.z -= 0.007 * u_span.z;
    gl_Position = to_clip(at);
#elif defined(UI)
    v_color = color;
    float s = sin(style.z), c = cos(style.z);
    gl_Position = vec4((pos.xy + mat2(c, s, -s, c) * shape) / u_view.zw * 2.0 - 1.0, pos.z, 1.0);
#else
    // Smoke or fire, packed as `mesh::Batch::puff` says, that turns about its middle.
    bool puff = u_grid.w > 4.5;
    if (puff) {
        v_shown = mod(floor(style.x / SPRIG), PARTS + 1.0) / PARTS;
        shape.y -= style.y * 0.5;
    }
    float t = u_mood.x;
    float wind = sin(t * 1.4 + pos.x * 0.6 + pos.y * 0.4) * 0.6
               + sin(t * 3.1 + pos.x * 1.9 - pos.y) * 0.25
               + sin(t * 0.31 + pos.y * 0.13) * 0.7;
    float angle = style.z, tall = 1.0;
    vec3 stands = pos;
    bool plant = u_plants.z > 0.5 && style.w > 0.0;
    if (!plant) angle += max(style.w, 0.0) * wind;
    // A wind leans all that bends, and gusts run over the land with it.
    if (!plant && u_wind.xy != vec2(0.0) && style.w > 0.0) {
        float gust = noise((pos.xy - u_wind.zw * 1.6) * 0.22);
        vec2 blows = unturned(u_wind.xy);
        float across = (blows.x - blows.y) * 0.7071 + 0.25 * (blows.x + blows.y) * 0.7071;
        angle += style.w * (wind * length(blows) - across * (0.6 + 4.0 * gust * gust));
    }

    // Undergrowth parts around the player's legs.
    vec2 off = pos.xy - u_player.xy;
    // The same, as it lies to the usual view.
    vec2 lies = unturned(off);
    float near = max(1.0 - length(off) / 0.75, 0.0);
    // How high over the ground, which is taken to lie where `u_span.w` says.
    float over = pos.z - u_span.w;
    if (!plant && over < 0.8 && style.w > 0.0) angle -= clamp((lies.x - lies.y) * 6.0, -1.0, 1.0) * near * 1.1;

    float push = 0.0;
    if (plant) {
        // How high over its root, and whether it flutters: see `mesh::Batch::sprig`.
        float above = floor(style.x / SPRIG), up = floor(above * 0.5) / 16.0;
        bool leaf = mod(above, 2.0) > 0.5;
        vec3 lean = leaning(pos.xy, style.w, up);
        // What is stiff, as a tree, is not trodden down.
        lean.xy += trodden(vec3(pos.xy, pos.z - up)) * smoothstep(0.03, 0.1, style.w);
        push = lean.z;
        // All of a plant turns about its root, a little more toward the top.
        stands += (normalize(vec3(lean.xy * (1.0 + 0.1 * up), 1.0)) - vec3(0, 0, 1)) * up;
        vec3 stem = normalize(vec3(lean.xy * (1.0 + 0.2 * up), 1.0));
        vec2 level = unturned(stem.xy);
        vec2 shown = vec2((level.x - level.y) * 0.7071, (level.x + level.y) * 0.35355 + stem.z * 0.866);
        angle += atan(-shown.x, shown.y);
        if (leaf) {
            float own = hash(pos.xy * 53.0 + pos.z);
            float shake = min(length(u_plants.xy), 1.5) * (0.25 + max(push, 0.0));
            angle += sin(t * (5.0 + 4.0 * own) + own * 40.0) * 0.35 * shake;
            stands.z += sin(t * (5.0 + 4.0 * own) + own * 70.0) * 0.03 * shake;
        } else {
            // Leaning to the viewer or from him it is seen shorter or longer.
            tall = clamp(length(shown) / 0.866, 0.2, 1.25);
        }
    }

    // Snow on the world's own loose characters, the upper ones and their tips first.
    float white = u_grid.w < 0.5 && u_grid.z < 0.5 && u_snow.x > 0.0 && style.w >= 0.0
                ? u_snow.x * open_sky(pos, vec3(0, 0, 1)) : 0.0;
    float snow = white * mix(0.25, 1.0, max(corner.y, smoothstep(0.2, 1.5, over)))
               * smoothstep(-0.2, 0.3, u_snow.x * 1.3 - hash(pos.xy * 53.0));
    // A gust turns up the pale side of what it bends.
    vec3 own = mix(plant ? color * (1.0 + 0.45 * push) : color, vec3(0.62, 0.68, 0.78), clamp(snow, 0.0, 1.0));
    loose = true;
    v_color = style.w < 0.0 ? color : lit(pos, vec3(0, 0, 1), own) * 1.5;

    // Cut a window through branches that hang between the camera and the player.
    vec2 from_player = (iso(pos).xy - iso(u_player.xyz + vec3(0, 0, 0.9)).xy) / u_player.w;
    float hole = 1.0 - smoothstep(2.0, 3.6, length(from_player * vec2(0.85, 1.0)) / max(u_fx.y, 1.0));
    hole *= u_fx.y > 0.5 && style.w > -2.0 && u_grid.w < 2.5 && over > 0.9 ? 1.0 - smoothstep(0.3, 0.7, lies.x + lies.y) : 0.0;
    // Glyphs shrink away, into the hole or into the dark, rather than popping.
    float peak = max(v_color.r, max(v_color.g, v_color.b));
    float size = smoothstep(0.012, 0.03, peak) * smoothstep(hole * 1.25 - 0.25, hole * 1.25, hash(pos.xy * 91.0 + pos.z));
    size *= 1.0 - u_turn.z;
    // `Look::open` takes the world's own glyphs too.
    if (u_air.x > 0.0 && u_grid.w < 0.5) size *= smoothstep(-0.05, 0.05, hash(pos.xy * 57.0 + pos.z) - opened(pos));
    // Drops jump only from water.
    if (u_grid.w > 3.5 && !puff) size *= float((pos.z < 0.6 && damp(pos.xy) > 0.98) || splashes(pos.xy));
    if (size <= 0.0) {
        gl_Position = vec4(2, 2, 2, 1);
        return;
    }
    shape *= size;
    shape.y *= tall;
    // A falling streak of rain is a finer stroke than the letter it is.
    if (u_grid.w > 2.5 && style.x == 124.0) shape.x *= 0.55;
    // `Look::stroke`: what bends in the wind is drawn narrower, so its strokes are finer.
    if (u_cell.x > 0.0 && style.w > 0.0) shape.x *= u_cell.x;
    // Snow weighs the grass down.
    if (style.w > 0.0 && over < 0.9) shape.y *= 1.0 - 0.35 * white;
    // Grass right in front of him is trodden low.
    if (u_fx.y > 0.5 && style.w > 0.0 && over < 0.9) {
        shape *= 1.0 - 0.6 * (1.0 - smoothstep(0.6, 1.6, length(off) / max(u_fx.y, 1.0))) * smoothstep(0.0, 0.3, -(lies.x + lies.y));
    }
    float s = sin(angle), c = cos(angle);
    // As deep as it grows, however it sways: leaves that changed places would flicker.
    vec3 at = iso(pos);
    if (plant) at.xy = iso(stands).xy;
    if (style.w >= 0.0) v_color = lamplit(mist(v_color, pos), pos);
    if (u_grid.z > 1.5) v_color *= vec3(0.36, 0.42, 0.55);
    v_color = grade(v_color, at.z * u_tall.y, 0.82);
    at.xy += mat2(c, s, -s, c) * shape * u_player.w;
    if (u_grid.z > 1.5) {
        // Upside down in the water, from where it comes out of it.
        float line = iso(vec3(pos.xy, WATER_LEVEL)).y;
        at.y = min(2.0 * line - at.y, line);
        vec2 slope = unturned(waves(pos.xy, u_mood.x) + rings(pos.xy).xy);
        at.x += (slope.x - slope.y) * 0.55 * u_player.w * min((line - at.y) / u_player.w * 2.0, 1.0);
        float sheet = iso(afloat(at.xy - u_view.xy)).z * 0.5 + 0.5;
        at.z = in_mirror(sheet, iso(vec3(pos.xy, 2.0 * WATER_LEVEL - pos.z)).z * 0.5 + 0.5) * 2.0 - 1.0;
    }
    gl_Position = to_clip(at);
#endif
}
