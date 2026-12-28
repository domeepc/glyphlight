// Turns each pixel of the world's solid pass into a character.
out vec4 frag;
uniform sampler2D tex0; // glyph atlas
uniform sampler2D tex1; // solid colour
uniform sampler2D tex2; // solid depth

const float LEVELS = 16.0;
// Rows of `mesh::Material`.
const float WATER = 2.0, GLOW = 6.0, BONE = 7.0, GLASS = 9.0;

void main() {
    vec2 at = (gl_FragCoord.xy + u_cell.zw) / u_cell.xy;
    ivec2 cell = ivec2(floor(at));
    vec4 c = texelFetch(tex1, cell, 0);
    if (c.a < 0.01) discard;
    gl_FragDepth = texelFetch(tex2, cell, 0).r;

    vec2 id = u_grid.xy + vec2(cell);
    float peak = max(max(c.r, c.g), max(c.b, 0.0001));
    float bright = pow(min(peak, 1.0), 0.6);
    // Neighbouring characters cross-fade near the step, so a small change of light does not swap them.
    float x = bright * LEVELS + (hash(id) - 0.5) * 3.0;
    // Bone is written with Glow's row, and what comes after it takes its place: the atlas has no row to spare, and
    // a taller one would move every letter by a hair. So glass is written with Paper's.
    float material = floor(c.a * 16.0 + 0.5) - 1.0;
    float row = TEXT_ROWS + material - float(material >= BONE) - float(material == GLASS);

    vec2 in_cell = fract(at);
    vec2 glyph = vec2(in_cell.x, 1.0 - in_cell.y);
    // With a wash behind them the letters may differ: smaller in the dark, and each a little off its row.
    float inside = 1.0;
    if (u_turn.w > 0.0) {
        float size = 1.0 - u_turn.w * 0.4 * (1.0 - bright);
        glyph = (glyph - 0.5) / size + 0.5 + vec2(0.0, (hash(id + 7.0) - 0.5) * 0.16 * u_turn.w);
        inside = float(all(greaterThanEqual(glyph, vec2(0.0))) && all(lessThanEqual(glyph, vec2(1.0))));
    }
    vec2 to_uv = GLYPH_PX / vec2(textureSize(tex0, 0));
    float lod = log2(max(GLYPH_PX.x / u_cell.x, GLYPH_PX.y / u_cell.y));
    vec2 levels = clamp(floor(x) + vec2(0.0, 1.0), 0.0, LEVELS - 1.0);
    float ink = mix(textureLod(tex0, (vec2(levels.x, row) + glyph) * to_uv, lod).r,
                    textureLod(tex0, (vec2(levels.y, row) + glyph) * to_uv, lod).r,
                    smoothstep(0.75, 1.0, fract(x)));
    ink *= inside;
    // The water's own letters are faint: the ones floating on it are what is read.
    if (material == WATER) ink *= 0.45;
    vec3 color = min(c.rgb, 1.0) * 0.22 + c.rgb / peak * bright * ink;
    float wash = u_turn.w;
    if (wash > 0.0) {
        // The surface itself, the letter a faint mark on it; shadows stay a deep blue, never a hole.
        color = min(c.rgb, 1.0) * mix(0.22, 0.7, wash) + c.rgb / peak * bright * ink * (1.0 - 0.65 * wash)
                + vec3(0.010, 0.016, 0.028) * wash * u_sky.rgb;
    }
    // Alpha marks what glows, for `bloom.frag`.
    float glows = material == GLOW ? 1.0 : 0.0;
    frag = vec4(grade(color, (gl_FragDepth * 2.0 - 1.0) * u_tall.y, 0.82), glows);
}
