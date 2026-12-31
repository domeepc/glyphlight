// Turns a target with several samples per character into letters whose shape follows what is inside
// each cell, so that an eyelid or a sleeve is drawn by the letters themselves. Figures, things that
// lie still, close-ups (`u_grid.w`) and figures mirrored in water (`u_grid.z` = 2) all go through it.
out vec4 frag;
uniform sampler2D tex0; // glyph atlas
uniform sampler2D tex1; // solid colour, TEXELS to a cell
uniform sampler2D tex2; // letters by shape, see `renderer::shapes`
uniform sampler2D tex3; // solid depth
uniform sampler2D tex4; // the world's colour, one texel to a character

// Mean of the 2x2 texels round a point given in texels from the corner of the grid.
vec4 tap(vec2 at) {
    return texture(tex1, at / vec2(textureSize(tex1, 0)));
}

float peak(vec3 c) {
    return max(c.r, max(c.g, c.b));
}

// A texel of a figure: something is there, and it is not a pure black contact shadow.
bool solid_at(ivec2 p) {
    vec4 c = texelFetch(tex1, p, 0);
    return c.a > 0.0 && peak(c.rgb) > 0.0;
}

// The mark `solid.frag` left in a cell's alpha, or 0.
float marked(ivec2 first) {
    for (int i = 0; i < int(TEXELS.x * TEXELS.y); i++) {
        ivec2 p = first + ivec2(i % int(TEXELS.x), i / int(TEXELS.x));
        if (!solid_at(p)) continue;
        float a = floor(texelFetch(tex1, p, 0).a * 255.0 + 0.5), row = floor(a / 15.9375 + 0.5);
        return a - floor(row * 15.9375 + 0.5);
    }
    return 0.0;
}

// The nearest depth of the figure in a cell (of its shadow, if nothing else is there), and in `cover`
// the share of the cell the figure fills.
float nearest(vec2 cell, out float cover) {
    ivec2 first = ivec2(cell * TEXELS);
    float depth = 1.0, shadow = 1.0;
    cover = 0.0;
    for (int y = 0; y < int(TEXELS.y); y++) {
        for (int x = 0; x < int(TEXELS.x); x++) {
            float d = texelFetch(tex3, first + ivec2(x, y), 0).r;
            if (solid_at(first + ivec2(x, y))) {
                depth = min(depth, d);
                cover += 1.0 / (TEXELS.x * TEXELS.y);
            } else {
                shadow = min(shadow, d);
            }
        }
    }
    return cover > 0.0 ? depth : shadow;
}

// Depth units in one world unit along the view, see `iso()`.
const float UNIT = 0.0108;

// How far a neighbouring cell stands from this one, in world units (positive: farther), or a
// long way if the figure is not there.
float beyond(vec2 cell, vec2 step_, float depth) {
    ivec2 p = ivec2((cell + step_ + 0.5) * TEXELS);
    return solid_at(p) ? (texelFetch(tex3, p, 0).r - depth) / (UNIT * u_tall.z) : 9.0;
}

// The form of a figure, read from depth: x is how much this cell lies in the shadow of something
// nearer, y how much it is a lit edge, z how far it stands before (or behind) its surroundings.
vec3 relief(vec2 cell, float depth) {
    // Pairs of opposite neighbours, so that an evenly sloping surface cancels out.
    vec2 pairs[6] = vec2[6](vec2(1, 0), vec2(0, 1), vec2(1, 1), vec2(-1, 1), vec2(2, 0), vec2(0, 2));
    float shade = 0.0, edge = 0.0, sum = 0.0, count = 0.0;
    for (int i = 0; i < 6; i++) {
        float a = beyond(cell, pairs[i], depth), b = beyond(cell, -pairs[i], depth);
        float reach = i < 4 ? 1.0 : 0.6;
        for (int side = 0; side < 2; side++) {
            float here = side == 0 ? a : b, there = side == 0 ? b : a;
            vec2 to = side == 0 ? pairs[i] : -pairs[i];
            float slope = there < 8.0 ? clamp(-there, -0.12, 0.12) : 0.0;
            // Light comes from up and to the left.
            float facing = dot(normalize(to), vec2(-0.6, 0.8));
            if (here < 8.0) {
                shade = max(shade, reach * smoothstep(0.025, 0.14, -here + slope));
                sum += clamp(here, -0.5, 0.5);
                count += 1.0;
            } else if (i < 2) {
                // A side turned from the light falls into shade, which also holds against a lit wall.
                shade = max(shade, -facing);
            }
            // Only the outermost cell is lit, or a narrow figure would be all edge.
            if (i < 4) edge = max(edge, clamp(1.2 * facing - 0.05, 0.0, 1.0) * smoothstep(0.05, 0.22, here - slope));
        }
    }
    return vec3(shade, edge * (1.0 - shade), clamp(sum / max(count, 1.0) * 5.0, -1.0, 1.0));
}

// A close-up lies on the window; everything else keeps its place among the scenery.
void put(vec3 c, float depth, float glows) {
    gl_FragDepth = u_grid.w > 0.5 ? 0.0 : depth;
    // A close-up is paint and never glows.
    float far = (gl_FragDepth * 2.0 - 1.0) * u_tall.y;
    frag = vec4(grade(c, far, u_grid.w > 0.5 ? 0.41 : 0.55), u_grid.w > 0.5 ? 0.0 : glows);
}

// Whether the world's character at this pixel is water.
bool on_water() {
    // shortcut: the GPU may round a half the other way than `Renderer::grid`, as at 900 high; hand the cell over instead.
    vec2 size = round(WORLD_CELL * u_view.w / 720.0) * u_view.z;
    ivec2 at = ivec2((gl_FragCoord.xy + mod(u_view.xy, size)) / size);
    return floor(texelFetch(tex4, at, 0).a * 16.0 + 0.5) - 1.0 == WATER;
}

void main() {
    vec2 at = (gl_FragCoord.xy + u_cell.zw) / u_cell.xy;
    vec2 cell = floor(at), from = cell;
    // First only the depths of all that is mirrored are laid down, so that nothing shows through what stands before it.
    bool mirror = u_grid.z > 1.5, first = u_grid.z > 3.5;
    float sheet = 0.0, facing = 1.0;
    if (mirror) {
        if (!on_water()) discard;
        // Where on the water this cell lies, and how the ripple there moves what is mirrored.
        vec2 at = afloat((cell + 0.5) * u_cell.xy - u_cell.zw).xy;
        vec2 slope = unturned(waves(at, u_mood.x) + rings(at).xy);
        vec2 swerve = vec2(slope.x - slope.y, slope.x + slope.y);
        from += swerve * vec2(0.55, 0.35) * u_player.w / u_cell.xy;
        facing = smoothstep(-0.16, 0.02, swerve.y);
        sheet = iso(afloat(gl_FragCoord.xy)).z * 0.5 + 0.5;
    }
    vec4 sum = vec4(0.0);
    vec4 best = vec4(0.0);
    float v[6];
    float top = 0.0, low = 1.0, mean = 0.0;
    // Two across and three down.
    for (int i = 0; i < 6; i++) {
        vec4 c = tap(from * TEXELS + vec2(float(i % 2), float(2 - i / 2)) * 2.0 + 1.0);
        sum += c / 6.0;
        v[i] = pow(min(peak(c.rgb), 1.0), 0.6);
        if (v[i] > top) {
            best = c;
        }
        top = max(top, v[i]);
        low = min(low, v[i]);
        mean += v[i] / 6.0;
    }
    if (sum.a == 0.0 && !first) discard;
    // Pure black is a contact shadow: the ground shows between its texels.
    float cover;
    float depth = nearest(from, cover);
    if (cover == 0.0) {
        // Ground is not mirrored, but hides what lies behind it.
        if (first && depth < 1.0) {
            gl_FragDepth = in_mirror(sheet, depth);
            frag = vec4(0.0);
            return;
        }
        if (mirror || texelFetch(tex1, ivec2(at * TEXELS), 0).a == 0.0) discard;
        // The dark at his feet needs something to lie on.
        if (on_water()) discard;
        put(vec3(0.0), depth, 0.0);
        return;
    }
    // Only the shape inside the cell picks the letter, not how bright it is, so lantern flicker
    // leaves it alone. An even fill takes a lighter letter than a contour, to stay a letter.
    bool drawing = u_grid.w > 0.5;
    bool even = low > 0.8 * top;
    float steps = even ? 2.0 : 3.0;
    // The light of a drawing never changes, so there dark paint can also mean thin letters.
    if (drawing && even) steps = top < 0.5 ? 1.0 : top < 0.8 ? 2.0 : 3.0;
    // Seen from far off a body is only a few cells deep, and shading each of them would break it into specks.
    float close_by = smoothstep(8.0, 11.0, u_player.w / u_cell.y);
    vec3 form = drawing ? vec3(0.0) : relief(from, depth) * close_by;
    // Farther parts of a figure are written with thinner letters.
    steps *= 1.0 + 0.25 * min(form.z, 0.0) - 0.2 * form.x;
    ivec2 key = ivec2(0);
    for (int i = 0; i < 6; i++) {
        int level = int(steps * pow(v[i] / top, 1.6) + 0.5);
        key[i / 3] += level << (2 * (i % 3));
    }
    // One of the letters that fit, the same one every frame.
    int pick = int(hash(cell + u_grid.xy) * 4.0) & 3;
    float mark = mirror ? 0.0 : marked(ivec2(from * TEXELS));
    if (mark != 0.0) {
        // On a figure with characters of its own (`renderer::Pins`) the same one wherever it goes.
        vec2 id = cell + u_grid.xy;
        int at = int(mod(id.x + 3.0 * id.y - (mark < 0.0 ? mark + 3.0 : mark + 2.0), 7.0));
        pick = int[7](0, 2, 1, 3, 0, 3, 1)[at];
    }
    float letter = floor(texelFetch(tex2, key, 0)[pick] * 255.0 + 0.5);

    vec2 in_cell = fract(at);
    vec2 slot = vec2(mod(letter, 16.0), floor(letter / 16.0));
    vec2 px = (slot + vec2(in_cell.x, 0.0)) * GLYPH_PX + vec2(0.0, INK_TOP + (1.0 - in_cell.y) * INK_ROWS);
    float lod = log2(max(GLYPH_PX.x / u_cell.x, INK_ROWS / u_cell.y)) - 0.8;
    float ink = textureLod(tex0, px / vec2(textureSize(tex0, 0)), lod).r;

    float lit = top < 0.05 ? 0.0 : 0.25 + 0.95 * top;
    // In a drawing, a cell with a dark stroke through it is written fainter, so that contours read as
    // lines.
    if (drawing) {
        lit = 0.08 + 1.1 * top * top;
        lit *= mix(0.3, 1.0, smoothstep(0.5, 0.95, mean / max(top, 0.001)));
    }
    // Small figures need a fuller backing to be found at a glance.
    float backing = drawing ? 0.22 : 0.3;
    float wash = drawing ? 0.0 : u_turn.w;
    vec3 own = sum.rgb / max(cover, 0.5);
    if (wash > 0.0) {
        // With the surface behind the letters, its outline is the solid's own, texel by texel.
        vec4 texel = texelFetch(tex1, ivec2(from * TEXELS), 0);
        bool there = texel.a > 0.0 && peak(texel.rgb) > 0.0;
        if (!there && ink < 0.35) {
            if (mirror || texel.a == 0.0 || on_water()) discard;
            put(vec3(0.0), depth, 0.0);
            return;
        }
        own = there ? mix(sum.rgb / cover, texel.rgb, 0.7) : sum.rgb / cover;
        backing = mix(backing, 1.0, wash);
        lit *= 1.0 - 0.7 * wash;
    } else if (cover < 0.5 * close_by && ink < 0.35) {
        // A cell the figure barely enters is only its letter, over whatever lies behind.
        discard;
    }
    vec3 c = own * backing + best.rgb / max(peak(best.rgb), 0.004) * lit * ink;
    // Occluded parts sink into a deeper shade of their own colour, edges catch the light.
    c = mix(c, c * c / max(peak(c), 0.004) * 0.35 + c * 0.12, form.x * 0.95);
    c *= 1.0 + 0.2 * form.z + 0.3 * form.y;
    c += vec3(0.02, 0.032, 0.06) * u_sky.rgb * form.y * (0.4 + ink);
    if (mirror) {
        gl_FragDepth = in_mirror(sheet, depth);
        c = min(c, 0.8) * vec3(0.66, 0.76, 1.0);
        frag = vec4(grade(c, (sheet * 2.0 - 1.0) * u_tall.y, 0.55), first ? 0.0 : best.a * mix(0.45, 1.0, facing));
        return;
    }
    // The material row in alpha is `Glow`'s: 7 of 16, between cloth or flesh and bone.
    put(c, drawing ? 0.0 : depth, float(best.a > 0.42 && best.a < 0.47));
}
