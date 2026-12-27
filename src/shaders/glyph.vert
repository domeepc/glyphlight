// Free-standing characters: grass, needles, leaves, motes and all UI text.
in vec2 corner;
in vec3 pos;
in vec3 color;
in vec4 style; // character, size, angle, sway
out vec2 v_uv;
out vec3 v_color;
#ifdef FLOATING
out float v_glow;
#endif
uniform sampler2D tex0; // glyph atlas

void main() {
    // Half a texel in from the cell's edge, or the character below bleeds in.
    vec2 cell = clamp(vec2(corner.x + 0.5, 1.0 - corner.y), 0.5 / GLYPH_PX, 1.0 - 0.5 / GLYPH_PX);
    v_uv = (vec2(mod(style.x, 16.0), floor(style.x / 16.0) - 2.0) + cell) / vec2(textureSize(tex0, 0)) * GLYPH_PX;
    vec2 shape = vec2(corner.x * GLYPH_PX.x / GLYPH_PX.y, corner.y) * style.y;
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
    float moon = max(disc, spark) * color.z;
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

    // What is left is the dark sky, brighter on the faces seen at a slant.
    float slant = 1.0 - max(dot(normal, view), 0.0);
    vec3 sky = vec3(0.13, 0.25, 0.41) * (0.4 + 0.6 * u_mood.y) * (0.25 + 2.6 * slant * slant)
             * (1.0 - 0.85 * tree) * min(color.z * 2.0, 1.0) * (run > 0.0 ? 1.35 : 1.0) * u_sky.rgb;
    vec3 glint = vec3(0.50, 0.62, 0.78) * u_sky.rgb * moon
               + vec3(1.0, 0.62, 0.27) * u_lamp.rgb * min(lamp, 1.0) * (1.0 - 0.8 * disc);
    v_color = sky * (1.0 - min(moon + lamp, 1.0)) + glint;
    v_color += probes(p + vec3(0, 0, 0.3)).rgb * 0.15;
    v_color = grade(mist(v_color, p) , iso(p).z, 0.82);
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
    at.z -= 0.007;
    gl_Position = to_clip(at);
#elif defined(UI)
    v_color = color;
    float s = sin(style.z), c = cos(style.z);
    gl_Position = vec4((pos.xy + mat2(c, s, -s, c) * shape) / u_view.zw * 2.0 - 1.0, pos.z, 1.0);
#else
    float t = u_mood.x;
    float wind = sin(t * 1.4 + pos.x * 0.6 + pos.y * 0.4) * 0.6
               + sin(t * 3.1 + pos.x * 1.9 - pos.y) * 0.25
               + sin(t * 0.31 + pos.y * 0.13) * 0.7;
    float angle = style.z + max(style.w, 0.0) * wind;

    // Undergrowth parts around the player's legs.
    vec2 off = pos.xy - u_player.xy;
    // The same, as it lies to the usual view.
    vec2 lies = unturned(off);
    float near = max(1.0 - length(off) / 0.75, 0.0);
    if (pos.z < 0.8 && style.w > 0.0) angle -= clamp((lies.x - lies.y) * 6.0, -1.0, 1.0) * near * 1.1;

    v_color = style.w < 0.0 ? color : lit(pos, vec3(0, 0, 1), color) * 1.5;

    // Cut a window through branches that hang between the camera and the player.
    vec2 from_player = (iso(pos).xy - iso(u_player.xyz + vec3(0, 0, 0.9)).xy) / u_player.w;
    float hole = 1.0 - smoothstep(2.0, 3.6, length(from_player * vec2(0.85, 1.0)) / max(u_fx.y, 1.0));
    hole *= u_fx.y > 0.5 && style.w > -2.0 && pos.z > 0.9 ? 1.0 - smoothstep(0.3, 0.7, lies.x + lies.y) : 0.0;
    // Glyphs shrink away, into the hole or into the dark, rather than popping.
    float peak = max(v_color.r, max(v_color.g, v_color.b));
    float size = smoothstep(0.012, 0.03, peak) * smoothstep(hole * 1.25 - 0.25, hole * 1.25, hash(pos.xy * 91.0 + pos.z));
    size *= 1.0 - u_turn.z;
    if (size <= 0.0) {
        gl_Position = vec4(2, 2, 2, 1);
        return;
    }
    shape *= size;
    // `Look::stroke`: what bends in the wind is drawn narrower, so its strokes are finer.
    if (u_cell.x > 0.0 && style.w > 0.0) shape.x *= u_cell.x;
    // Grass right in front of him is trodden low.
    if (u_fx.y > 0.5 && style.w > 0.0 && pos.z < 0.9) {
        shape *= 1.0 - 0.6 * (1.0 - smoothstep(0.6, 1.6, length(off) / max(u_fx.y, 1.0))) * smoothstep(0.0, 0.3, -(lies.x + lies.y));
    }
    float s = sin(angle), c = cos(angle);
    vec3 at = iso(pos);
    if (style.w >= 0.0) v_color = lamplit(mist(v_color, pos), pos);
    if (u_grid.z > 1.5) v_color *= vec3(0.36, 0.42, 0.55);
    v_color = grade(v_color, at.z, 0.82);
    at.xy += mat2(c, s, -s, c) * shape * u_player.w;
    if (u_grid.z > 1.5) {
        // Upside down in the water, from where it comes out of it.
        float line = iso(vec3(pos.xy, WATER_LEVEL)).y;
        at.y = min(2.0 * line - at.y, line);
        vec2 slope = unturned(waves(pos.xy, u_mood.x));
        at.x += (slope.x - slope.y) * 0.55 * u_player.w * min((line - at.y) / u_player.w * 2.0, 1.0);
        // Just over the sheet, and under the mirrored figures.
        at.z = iso(afloat(at.xy - u_view.xy)).z - 0.003;
    }
    gl_Position = to_clip(at);
#endif
}
