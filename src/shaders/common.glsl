// Shared by every shader. Mirrors `renderer::Uniforms`.
uniform vec4 u_view;   // world-pixel origin xy, target size zw (scale and window height while letters are laid down)
uniform vec4 u_light;  // lantern position xyz, radius w (0 = out)
uniform vec4 u_player; // position xyz, pixels per world unit w
uniform vec4 u_mood;   // time, moonlight, dread, camera depth
uniform vec4 u_cell;   // cell size xy, sub-cell scroll zw
// First cell xy (texel while filling it), z = 1 off the world grid, 2 mirrored figures, 3 mirrored scenery, 4 only the depth of these; w = 1 close up.
uniform vec4 u_grid;
uniform vec4 u_fx;     // memory, cut-away, probes' centre zw
uniform vec4 u_lamp;   // lantern's tint rgb, mist's strength w
uniform vec4 u_sky;    // night's tint rgb, glow's strength w
uniform vec4 u_turn;   // cosine and sine of the camera's turn, how far this square has faded out z
uniform vec4 u_toward; // the way to the great light as `u_moon` was traced xyz, clouds' shadows w
uniform vec4 u_direct; // tint of what comes straight from it rgb, how much of its face the water shows w
uniform vec4 u_open;   // tint of what comes from all round rgb, wet w
uniform vec4 u_wind;   // wind xy, how far it has carried things zw
uniform vec4 u_snow;   // how far snow lies x, `Look::figures.shade` y, whether there is glass z, how many rings w
uniform vec4 u_window; // the world texel `u_moon` starts at xy, and where in it that texel lies zw
uniform vec4 u_tall;   // span of `u_moon`'s heights, depth range's stretch and one over it, deep probes w
uniform vec4 u_hole;   // `Look::open`: centre xy, radius, height
uniform vec4 u_air;    // `Look::open`'s amount, shafts, the row of `u_lantern` its blocks start at, far haze w
// The lamps' grids, over the ground and over the feet of the view's rays: first tile xy, ground units to a tile, tiles
// along a side, 0 for none.
uniform vec4 u_tiles[2];
uniform vec4 u_rings[RINGS]; // steps in water: where xy, seconds since z, strength w, below 0 if not in open water
uniform vec4 u_plants; // the wind as plants follow it xy, `Look::plants` z, how many treads w
uniform vec4 u_treads[TREADS]; // where plants are trodden xyz, how far down w
uniform vec4 u_shade;  // `Look::shadows` x, height of the lowest layer of air y, of the probes z, of the coarse ones w
// The lowest height `u_moon` holds, the height it lies at, what fixed steps in depth are scaled by, and the height that
// mist is measured from.
uniform vec4 u_span;
uniform vec4 u_puddles; // `Look::puddles`: how much of the ground can hold one x, how full they are y, whether it is set at all z

// Traced by `engine/trace.rs`.
uniform sampler2D u_lantern; // RG: how far the first blocker is, BA: the first paper; what `shade.rs` makes, the lamps' lists, then a block for each light, see `block`
uniform sampler2D u_moon;    // RG: how low the great light reaches, B: the water here mirrors a tree; under it, the panes
uniform sampler2D u_probes;  // RGB: root of the bounced light, A: open sky; layers side by side
uniform sampler2D u_fog;     // root of the lantern's light on the mist, kept at four heights

// Bounce back off what is hit, in units of the light that comes straight.
const float BOUNCE = 1.8;
// Rings on water: units a second, the length of their train of waves, and waves per unit times tau.
const float RING_SPEED = 1.5, RING_TRAIN = 1.6, RING_WAVES = 7.6;
// Half the width of the moon in the lake, in world units across the screen.
const float MOON_ROUND = 1.25;

float hash(vec2 p) {
    p = fract(p * vec2(0.1031, 0.1030));
    p += dot(p, p.yx + 33.33);
    return fract((p.x + p.y) * p.x * 7.13);
}

// Ordered 4x4 threshold.
float bayer(vec2 at) {
    ivec2 p = ivec2(mod(at, 4.0));
    int i = p.x + p.y * 4;
    int[16] order = int[16](0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5);
    return (float(order[i]) + 0.5) / 16.0;
}

float noise(vec2 p) {
    vec2 i = floor(p), f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2(1, 0)), f.x),
               mix(hash(i + vec2(0, 1)), hash(i + vec2(1, 1)), f.x), f.y);
}

// A direction of the usual view's ground, as the camera's turn has it in the world.
vec2 turned(vec2 v) {
    return vec2(v.x * u_turn.x - v.y * u_turn.y, v.x * u_turn.y + v.y * u_turn.x);
}

// And a world direction as the usual view would have it, so that screen sums can stay as written.
vec2 unturned(vec2 v) {
    return vec2(v.x * u_turn.x + v.y * u_turn.y, v.y * u_turn.x - v.x * u_turn.y);
}

// Where on the great light's maps `p` is seen from the light: `trace::Plane::at`.
vec2 slanted(vec3 p) {
    return p.xy - u_toward.xy / u_toward.z * (p.z - u_span.y);
}

// GPU twin of `camera::Camera::world_pixels`.
vec3 iso(vec3 p) {
    vec2 q = unturned(p.xy);
    float right = (q.x - q.y) * 0.70710678;
    float away = (q.x + q.y) * 0.70710678;
    float depth = (away * 0.866 - p.z * 0.5 - u_mood.w) / 40.0 * u_tall.z;
    return vec3(vec2(right, away * 0.5 + p.z * 0.866) * u_player.w, depth);
}

// The point of the water seen at a window pixel.
vec3 afloat(vec2 px) {
    px = (px + u_view.xy) / u_player.w;
    float away = 2.0 * (px.y - WATER_LEVEL * 0.866);
    return vec3(turned(vec2(away + px.x, away - px.x) * 0.70710678), WATER_LEVEL);
}

vec4 to_clip(vec3 iso_px) {
    return vec4((iso_px.xy - u_view.xy) / u_view.zw * 2.0 - 1.0, iso_px.z, 1.0);
}

// Where in the picture's depth something mirrored goes: just over the water, whose depth here is `sheet`, and under the
// characters floating on it, in a thin slice where what is mirrored keeps its own order. `depth` is that of the thing
// upside down below the water. All as 0..1.
float in_mirror(float sheet, float depth) {
    return sheet - (0.0015 + 0.001 * (1.0 - clamp(depth, 0.0, 1.0))) * u_span.z;
}

// Two bytes, high first, as 0..1.
float sixteen(vec2 rg) {
    return (rg.r * 65280.0 + rg.g * 255.0) / 65535.0;
}

// Texels of a map of the lantern's kind.
vec2 map_size() {
    return LANTERN_SIZE * (u_shade.x > 0.5 ? FINER : 1.0);
}

// A light has a block of `u_lantern`: its map, under it that of the panes, under that its veil. See `renderer::Sheet`.
const ivec2 ROOM = ivec2(LANTERN_SIZE) * int(FINER);

// Where the block of `map` begins: 0 is the lantern's, then a lamp's slot and one.
ivec2 block(int map) {
    int across = textureSize(u_lantern, 0).x / ROOM.x;
    return ivec2(map % across * ROOM.x, int(u_air.z) + map / across * (2 * ROOM.y + VEIL.y));
}

// A texel of a map, or with `panes` 1 of its panes'.
vec4 map_at(vec2 at, int map, int panes) {
    vec2 size = map_size();
    ivec2 p = ivec2(mod(at.x, size.x), clamp(at.y, 0.0, size.y - 1.0));
    return texelFetch(u_lantern, block(map) + p + ivec2(0, panes * ROOM.y), 0);
}

// A word of the lamps' table, see `lamps::table`.
uint word(int i) {
    uvec4 b = uvec4(texelFetch(u_lantern, ivec2(i % ROOM.x, LIST_AT + i / ROOM.x), 0) * 255.0 + 0.5);
    return b.r | b.g << 8 | b.b << 16 | b.a << 24;
}

// The words that list the lamps which may reach `p` by grid `g`: the first and past the last.
ivec2 listed(int g, vec2 p) {
    vec4 t = u_tiles[g];
    int across = int(t.w);
    if (across == 0) return ivec2(0);
    vec2 at = floor(p / t.z) - t.xy;
    if (any(lessThan(at, vec2(0))) || any(greaterThanEqual(at, vec2(across)))) return ivec2(0);
    int i = g * STARTS + int(at.y) * across + int(at.x);
    return ivec2(int(word(i)), int(word(i + 1)));
}

// The lamp that word `k` of a list names: its slot, then `at`, where and how far, and `colour`, with the distance 1.0
// stands for in its map.
int lamp_of(int k, out vec4 at, out vec4 colour) {
    int slot = int(word(k)), from = 2 * STARTS + 8 * slot;
    at = uintBitsToFloat(uvec4(word(from), word(from + 1), word(from + 2), word(from + 3)));
    colour = uintBitsToFloat(uvec4(word(from + 4), word(from + 5), word(from + 6), word(from + 7)));
    return slot;
}

// Distances to the first blocker and the first paper that a map holds at a texel. `far` is what 1.0 stands for in it.
vec2 held_at(vec2 at, int map, float far) {
    vec4 t = map_at(at, map, 0);
    return vec2(sixteen(t.rg), sixteen(t.ba)) * far;
}

// Whether what is `d` from the light is seen past one blocker: a soft edge, so that a shadow slides
// over the ground instead of flipping cells.
float past(vec2 at, float d, int map, float far) {
    float b = held_at(at, map, far).x;
    return 1.0 - smoothstep(b + 0.05, b + 0.3, d);
}

// Where in a map the direction `dir` lies.
vec2 toward_at(vec3 dir) {
    return vec2(atan(dir.y, dir.x) / 6.2831853, 0.5 + 0.5 * sign(dir.z) * sqrt(abs(dir.z))) * map_size() - 0.5;
}

// 0..1: how much of a light reaches `d` away in the direction `dir`, by its map.
float map_seen(vec3 dir, float d, int map, float far) {
    vec2 at = toward_at(dir);
    vec2 mid = floor(at + 0.5);
    vec2 here = held_at(mid, map, far);
    float through = here.y < far * 0.999 && d > here.y + 0.05 ? PAPER_LETS : 1.0;
    float b = min(here.x, min(min(held_at(mid + vec2(3, 0), map, far).x, held_at(mid - vec2(3, 0), map, far).x),
                              min(held_at(mid + vec2(0, 3), map, far).x, held_at(mid - vec2(0, 3), map, far).x)));
    if (d <= b + 0.05) return through;
    // The farther behind its blocker, the softer the edge of a shadow.
    float spread = clamp((d - b) / max(b, 0.1) * 2.0, 0.75, 4.0);
    float seen = 0.0;
    for (int y = -1; y <= 1; y++) {
        for (int x = -1; x <= 1; x++) {
            vec2 p = at + vec2(x, y) * spread, i = floor(p), f = p - i;
            seen += mix(mix(past(i, d, map, far), past(i + vec2(1, 0), d, map, far), f.x),
                        mix(past(i + vec2(0, 1), d, map, far), past(i + vec2(1, 1), d, map, far), f.x), f.y);
        }
    }
    return seen / 9.0 * through;
}

// What a pane lets through, from the two bytes `trace::dye` made of it.
vec3 dye(vec2 ba) {
    int n = int(ba.x * 255.0 + 0.5) * 256 + int(ba.y * 255.0 + 0.5);
    return vec3(float(n >> 11) / 31.0, float((n >> 5) & 63) / 63.0, float(n & 31) / 31.0);
}

// The colour in which what a light sends along `dir` is `d` away from it: white, or that of the pane it has come through.
vec3 stained(vec3 dir, float d, int map, float far) {
    if (u_snow.z < 0.5) return vec3(1.0);
    vec4 t = map_at(floor(toward_at(dir) + 0.5), map, 1);
    float pane = sixteen(t.rg);
    return pane < 0.999 && d > pane * far + 0.05 ? dye(t.ba) : vec3(1.0);
}

// `map_seen` for the lantern.
float lamp_seen(vec3 dir, float d) {
    return map_seen(dir, d, 0, LANTERN_FAR);
}

float lamp_soft(vec3 dir, float d, vec3 n, int map, float far);

// Set by `glyph.vert`: a loose character is lit as one point, for which the soft edges are not worth what they cost.
bool loose = false;

// What the lamps give a surface at `p` that faces `n`.
vec3 lamps(vec3 p, vec3 n) {
    vec3 sum = vec3(0.0);
    ivec2 some = listed(0, p.xy);
    for (int k = some.x; k < some.y; k++) {
        vec4 at, colour;
        int i = lamp_of(k, at, colour);
        vec3 to = at.xyz - p;
        float d = length(to);
        if (d >= at.w) continue;
        vec3 toward = to / max(d, 0.001);
        float square = max(dot(n, toward), 0.0);
        float seen = u_shade.x > 0.5 && !loose ? lamp_soft(-toward, d, n, i + 1, colour.w)
                                     : map_seen(-toward, d - 0.2 * (1.0 - square), i + 1, colour.w);
        sum += colour.rgb * pow(1.0 - d / at.w, 1.7) * seen * (0.34 + 0.66 * square) * stained(-toward, d, i + 1, colour.w);
    }
    return sum;
}

// The lamps mirrored in something wet at `p` whose face is `n`, as seen along `view`: the sharper, the smaller.
vec3 glints(vec3 p, vec3 n, vec3 view, float sharp) {
    vec3 sum = vec3(0.0);
    ivec2 some = listed(0, p.xy);
    for (int k = some.x; k < some.y; k++) {
        vec4 at, colour;
        int i = lamp_of(k, at, colour);
        vec3 to = at.xyz - p;
        float d = length(to);
        if (d >= at.w) continue;
        vec3 toward = to / max(d, 0.001);
        float shine = pow(max(dot(reflect(-view, n), toward), 0.0), sharp) * (1.0 - d / at.w);
        if (shine > 0.002) sum += colour.rgb * shine * past(toward_at(-toward), d, i + 1, colour.w);
    }
    return sum;
}

// Texels of the great light's map, without the panes' rows.
ivec2 moon_size() {
    return textureSize(u_moon, 0) / ivec2(1, u_snow.z > 0.5 ? 2 : 1);
}

// Where in `u_moon` the texel `from` its first one lies: a window of a streamed world wraps round.
ivec2 held(ivec2 from) {
    return (from + ivec2(u_window.zw)) % moon_size();
}

// Whether the moon reaches `p` past what one texel of its map holds.
float under_moon(ivec2 at, float z) {
    float low = sixteen(texelFetch(u_moon, held(at), 0).rg) * u_tall.x + u_span.x;
    return smoothstep(-0.3, -0.06, z - low);
}

// 0..1: how much of the moon `p` sees past the world. The map lies on the ground, slanted along the light.
float world_seen(vec3 p) {
    vec2 at = slanted(p) / MOON_TEXEL - 0.5;
    ivec2 i = ivec2(floor(at)) - ivec2(u_window.xy);
    if (any(lessThan(i, ivec2(0))) || any(greaterThanEqual(i + 1, moon_size()))) return 1.0;
    vec2 f = at - floor(at);
    return mix(mix(under_moon(i, p.z), under_moon(i + ivec2(1, 0), p.z), f.x),
               mix(under_moon(i + ivec2(0, 1), p.z), under_moon(i + ivec2(1, 1), p.z), f.x), f.y);
}

// A texel of the figures' own map of the great light, which `u_lantern` starts with; the air lies under it.
vec4 cast_at(ivec2 at) {
    // The figures' map is kept round where the middle of the view lies on it, see `Light::cast_centre`.
    vec2 middle = slanted(vec3(u_fx.zw, u_span.w));
    if (any(greaterThan(abs(vec2(at) - middle / CAST_TEXEL), vec2(CAST_SIDE / 2 - 2)))) return vec4(0.0);
    return texelFetch(u_lantern, ivec2(mod(vec2(at), float(CAST_SIDE))), 0);
}

// What smoke, by one texel of that map, leaves of the great light at the height `z`.
float past_smoke(vec4 texel, float z) {
    float high = texel.a * u_tall.x + u_span.x;
    return 1.0 - texel.b * smoothstep(0.3, -0.3, z - high);
}

// The same past figures and smoke too, for what needs no soft edge.
float moon_seen(vec3 p) {
    float seen = world_seen(p);
    if (u_shade.x < 0.5 || seen <= 0.0) return seen;
    vec4 t = cast_at(ivec2(floor(slanted(p) / CAST_TEXEL)));
    return seen * smoothstep(-0.2, -0.05, p.z - sixteen(t.rg) * u_tall.x - u_span.x) * past_smoke(t, p.z);
}

// The colour in which one texel lets the great light down to `z`, and in w whether that is below its pane.
vec4 past_pane(ivec2 at, float z) {
    vec4 t = texelFetch(u_moon, held(at) + ivec2(0, moon_size().y), 0);
    float pane = sixteen(t.rg) * u_tall.x + u_span.x;
    float below = 1.0 - smoothstep(-0.3, -0.06, z - pane);
    return vec4(mix(vec3(1.0), dye(t.ba), below), below);
}

// The colour in which the great light comes to `p`: white, or that of the pane it has come through, and then w is 1.
vec4 moon_stained(vec3 p) {
    if (u_snow.z < 0.5) return vec4(1.0, 1.0, 1.0, 0.0);
    vec2 at = slanted(p) / MOON_TEXEL - 0.5;
    ivec2 i = ivec2(floor(at)) - ivec2(u_window.xy);
    if (any(lessThan(i, ivec2(0))) || any(greaterThanEqual(i + 1, moon_size()))) return vec4(1.0, 1.0, 1.0, 0.0);
    vec2 f = at - floor(at);
    return mix(mix(past_pane(i, p.z), past_pane(i + ivec2(1, 0), p.z), f.x),
               mix(past_pane(i + ivec2(0, 1), p.z), past_pane(i + ivec2(1, 1), p.z), f.x), f.y);
}

float tree_at(ivec2 p) {
    return texelFetch(u_moon, held(clamp(p - ivec2(u_window.xy), ivec2(0), moon_size() - 1)), 0).b;
}

// 0..1: how much of the water round `q` mirrors a tree.
float mirrored(vec2 q) {
    vec2 at = q / MOON_TEXEL - 0.5;
    ivec2 i = ivec2(floor(at));
    vec2 f = at - floor(at);
    return mix(mix(tree_at(i), tree_at(i + ivec2(1, 0)), f.x),
               mix(tree_at(i + ivec2(0, 1)), tree_at(i + ivec2(1, 1)), f.x), f.y);
}

// The slope of the water (rise per unit along x and y): a slow swell and four crossing waves.
vec2 waves(vec2 p, float t) {
    // Way it travels, waves per unit times tau, radians a second, steepness.
    vec4 wave[5] = vec4[5](vec4(0.94, 0.34, 0.9, 0.7), vec4(0.26, 0.97, 2.3, 1.3), vec4(-0.77, 0.64, 3.4, 1.6),
                           vec4(0.64, -0.77, 4.6, 2.1), vec4(-0.17, -0.98, 6.1, 2.4));
    float steep[5] = float[5](0.050, 0.065, 0.055, 0.045, 0.030);
    vec2 slope = vec2(0.0);
    for (int i = 0; i < 5; i++) {
        vec4 w = wave[i];
        // Bent a little, or the crests stand in straight rows.
        float bend = 1.6 * noise(p * 0.45 + float(i) * 7.3);
        slope += w.xy * steep[i] * cos(dot(w.xy, p) * w.z - w.w * t + bend + float(i) * 1.9);
    }
    return slope;
}

float damp(vec2 p) {
    ivec2 at = ivec2(floor(p / MOON_TEXEL)) - ivec2(u_window.xy);
    if (any(lessThan(at, ivec2(0))) || any(greaterThanEqual(at, moon_size()))) return 0.0;
    return texelFetch(u_moon, held(at), 0).a;
}

// 0..1: how much of a puddle lies at `p` on ground this wet: broad hollows with ragged edges, broken by what stands out
// of the water. `weather::puddle` is its twin.
float puddles(vec2 p, float wet) {
    float hollow = noise(p * 0.8 + 11.0) * 0.6 + noise(p * 2.3 + 5.0) * 0.25 + noise(p * 6.5) * 0.15;
    if (u_puddles.z < 0.5) return smoothstep(0.50, 0.72, hollow) * smoothstep(0.4, 1.0, wet);
    // Each fills from its deepest place outward, to a rim that lies lower the more of them there are.
    float rim = mix(0.74, 0.34, u_puddles.x), edge = mix(0.84, rim, u_puddles.y);
    return smoothstep(edge, edge + 0.1, hollow) * smoothstep(0.0, 0.1, min(u_puddles.x, u_puddles.y));
}

// Whether a step at `p` that is not in open water is in a puddle.
bool splashes(vec2 p) {
    return (u_open.w > 0.4 || u_puddles.z > 0.5) && puddles(p, u_open.w) > 0.2;
}

// What steps have made of the water at `p`: its slope, to be added to that of `waves()`, and its height, about -1..1.
// shortcut: rings pass under what lies between two waters; test the way there if a puddle is seen to stir its neighbour.
vec3 rings(vec2 p) {
    vec3 sum = vec3(0.0);
    for (int i = 0; i < int(u_snow.w); i++) {
        vec4 r = u_rings[i];
        vec2 off = p - r.xy;
        // How far behind the outermost wave.
        float d = length(off), behind = r.z * RING_SPEED - d;
        if (behind < 0.0 || behind > RING_TRAIN || (r.w < 0.0 && !splashes(r.xy))) continue;
        float left = 1.0 - r.z / RING_LIFE;
        float tall = abs(r.w) * left * sqrt(left) * smoothstep(0.0, 0.25, behind) * (1.0 - behind / RING_TRAIN) / (0.7 + 0.3 * d);
        float turn = behind * RING_WAVES;
        sum += tall * vec3(-cos(turn) * 0.45 * off / max(d, 0.1), sin(turn));
    }
    return sum;
}

// The moon's face on the lake, `q` from its middle on screen: a round with the seas a shade darker.
float moon_face(vec2 q) {
    float seas = smoothstep(0.45, 0.60, noise(q * 1.25 + vec2(5.3, 1.9)));
    return smoothstep(MOON_ROUND + 0.05, MOON_ROUND - 0.08, length(q)) * (1.0 - 0.62 * seas);
}

vec4 probe(ivec3 at) {
    ivec2 xy = ivec2(mod(vec2(at.xy), float(PROBE_SIDE)));
    vec4 t = texelFetch(u_probes, ivec2(xy.x + PROBE_SIDE * clamp(at.z, 0, PROBE_LAYERS - 1), xy.y), 0);
    return vec4(t.rgb * t.rgb, t.a);
}

// The fine block's light at `p`.
vec4 fine_probes(vec3 p) {
    vec3 at = (p - vec3(0.0, 0.0, u_shade.z)) / vec3(PROBE_STEP, PROBE_STEP, PROBE_RISE) - 0.5;
    ivec3 i = ivec3(floor(at));
    vec3 f = at - floor(at);
    vec4 low = mix(mix(probe(i), probe(i + ivec3(1, 0, 0)), f.x),
                   mix(probe(i + ivec3(0, 1, 0)), probe(i + ivec3(1, 1, 0)), f.x), f.y);
    vec4 high = mix(mix(probe(i + ivec3(0, 0, 1)), probe(i + ivec3(1, 0, 1)), f.x),
                    mix(probe(i + ivec3(0, 1, 1)), probe(i + ivec3(1, 1, 1)), f.x), f.y);
    return mix(low, high, f.z);
}

vec4 deep_probe(ivec3 at) {
    ivec2 xy = ivec2(mod(vec2(at.xy), float(DEEP_SIDE)));
    int k = clamp(at.z, 0, DEEP_LAYERS - 1);
    ivec2 layer = ivec2(k % DEEP_ACROSS, k / DEEP_ACROSS) * DEEP_SIDE;
    vec4 t = texelFetch(u_probes, ivec2(0, PROBE_SIDE) + layer + xy, 0);
    return vec4(t.rgb * t.rgb, t.a);
}

vec4 deep_probes(vec3 p) {
    vec3 at = (p - vec3(0.0, 0.0, u_shade.w)) / vec3(DEEP_STEP, DEEP_STEP, DEEP_RISE) - 0.5;
    ivec3 i = ivec3(floor(at));
    vec3 f = at - floor(at);
    vec4 low = mix(mix(deep_probe(i), deep_probe(i + ivec3(1, 0, 0)), f.x),
                   mix(deep_probe(i + ivec3(0, 1, 0)), deep_probe(i + ivec3(1, 1, 0)), f.x), f.y);
    vec4 high = mix(mix(deep_probe(i + ivec3(0, 0, 1)), deep_probe(i + ivec3(1, 0, 1)), f.x),
                    mix(deep_probe(i + ivec3(0, 1, 1)), deep_probe(i + ivec3(1, 1, 1)), f.x), f.y);
    return mix(low, high, f.z);
}

// Bounced light and open sky at `p`, off a surface that faces `n`, fading to none and all at the edge of the probes.
vec4 probes(vec3 p, vec3 n) {
    float inside = 1.0 - smoothstep(10.0, 11.5, length(p.xy - u_fx.zw));
    vec4 none = vec4(0, 0, 0, 1);
    if (u_tall.w < 0.5) return inside <= 0.0 ? none : mix(none, fine_probes(p), inside);
    // With the coarse block, the fine one gives way to it above its own height too.
    inside *= 1.0 - smoothstep(2.5, 3.3, p.z - u_shade.z);
    vec2 off = abs(p.xy - u_fx.zw);
    float edge = 1.0 - smoothstep(26.0, 30.0, max(off.x, off.y));
    // Farther off the surface, or the probes beyond a wall would have their say.
    vec4 far = inside < 1.0 && edge > 0.0 ? mix(none, deep_probes(p + n * 0.7), edge) : none;
    return inside > 0.0 ? mix(far, fine_probes(p), inside) : far;
}

// 0..1: how much of the great light a cloud takes at this spot of ground.
float cloud(vec2 p) {
    vec2 q = p - vec2(0.35, 0.2) * u_mood.x - u_wind.zw * 0.6;
    return smoothstep(0.42, 0.66, noise(q * 0.075) * 0.75 + noise(q * 0.19 + 17.0) * 0.25);
}

// What follows is for `Look::shadows`. A shadow is as wide at its edge as what throws it is far from where it falls:
// first that distance is looked for, then as wide a round of the map is asked whether it is lit.
const int LOOKS = 12, TAPS = 8;
// A character of a figure is made of many samples, so each may ask for less.
int asked(int of) {
    return u_grid.z > 0.5 ? of / 2 : of;
}

// How wide the great light is at a unit's distance, and the widest edge; how wide a lamp is, and its widest in radians.
const float SUN_WIDE = 0.06, SUN_MOST = 1.1, LAMP_WIDE = 0.15, LAMP_MOST = 0.3;

// Points of a round of radius 1, always the same ones, or shadows would crawl.
vec2 point_in(int i, float far) {
    float turn = float(i) * 2.399963;
    return vec2(cos(turn), sin(turn)) * far;
}

// How low the great light reaches at a world texel of the world's map or the figures'.
float low_at(ivec2 at, bool figures) {
    if (figures) return sixteen(cast_at(at).rg) * u_tall.x + u_span.x;
    ivec2 i = at - ivec2(u_window.xy);
    if (any(lessThan(i, ivec2(0))) || any(greaterThanEqual(i, moon_size()))) return u_span.x;
    return sixteen(texelFetch(u_moon, held(i), 0).rg) * u_tall.x + u_span.x;
}

// How far over a surface through `z` what one texel holds is, `tilt` being how the surface climbs over the map.
float over(ivec2 at, vec2 g, float z, vec2 tilt, bool figures) {
    vec2 off = (vec2(at) + 0.5) * (figures ? CAST_TEXEL : MOON_TEXEL) - g;
    return low_at(at, figures) - z - clamp(dot(tilt, off), -1.0, 1.0);
}

float sun_part(vec2 g, float z, vec2 tilt, bool figures) {
    float texel = figures ? CAST_TEXEL : MOON_TEXEL, sum = 0.0, count = 0.0;
    int looks = asked(LOOKS), taps = asked(TAPS);
    for (int i = 0; i < looks; i++) {
        vec2 at = g + point_in(i, SUN_MOST * (float(i) + 0.5) / float(looks));
        float gap = over(ivec2(floor(at / texel)), g, z, tilt, figures);
        if (gap > 0.08) {
            sum += gap;
            count += 1.0;
        }
    }
    if (count == 0.0) return 1.0;
    float wide = clamp(sum / count / u_toward.z * SUN_WIDE, texel, SUN_MOST), seen = 0.0;
    for (int i = 0; i < taps; i++) {
        vec2 at = (g + point_in(i, wide * sqrt((float(i) + 0.5) / float(taps)))) / texel - 0.5, f = fract(at);
        ivec2 p = ivec2(floor(at));
        vec4 gaps = vec4(over(p, g, z, tilt, figures), over(p + ivec2(1, 0), g, z, tilt, figures),
                         over(p + ivec2(0, 1), g, z, tilt, figures), over(p + ivec2(1, 1), g, z, tilt, figures));
        vec4 clear = 1.0 - smoothstep(0.04, 0.10, gaps);
        seen += mix(mix(clear.x, clear.y, f.x), mix(clear.z, clear.w, f.x), f.y);
    }
    return seen / float(taps);
}

// 0..1: how much of the great light a surface at `p` that faces `n` sees.
float sun_seen(vec3 p, vec3 n) {
    // Off the surface a little, or it would lie in its own shadow.
    p += n * 0.04;
    vec2 slant = u_toward.xy / u_toward.z, g = slanted(p);
    vec2 tilt = -n.xy / max(dot(n, vec3(slant, 1.0)), 0.15);
    float seen = min(sun_part(g, p.z, tilt, false), sun_part(g, p.z, tilt, true));
    return seen * past_smoke(cast_at(ivec2(floor(g / CAST_TEXEL))), p.z);
}

// The way a texel of a map looks: `trace::lantern_ray_of`.
vec3 way_of(vec2 at) {
    vec2 s = (at + 0.5) / map_size();
    float y = s.y * 2.0 - 1.0, z = y * abs(y), turn = s.x * 6.2831853;
    return vec3(vec2(cos(turn), sin(turn)) * sqrt(max(1.0 - z * z, 0.0)), z);
}

// How far behind what a texel holds the surface is there that faces `n` and lies `d` away along `dir`.
float behind(vec2 at, vec3 dir, float d, vec3 n, int map, float far) {
    float faces = dot(n, dir), there = dot(n, way_of(at));
    float to = faces < -0.03 && there < -0.01 ? clamp(d * faces / there, d * 0.6, d * 1.7) : d;
    return to - held_at(at, map, far).x;
}

// `map_seen` with edges as wide as they would be, for a surface that faces `n`.
float lamp_soft(vec3 dir, float d, vec3 n, int map, float far) {
    vec2 here = held_at(floor(toward_at(dir) + 0.5), map, far);
    float through = here.y < far * 0.999 && d > here.y + 0.05 ? PAPER_LETS : 1.0;
    // What smoke takes on the way.
    vec2 at = (toward_at(dir) + 0.5) / map_size() * vec2(VEIL) - 0.5, f = fract(at);
    for (int i = 0; i < 4; i++) {
        vec2 c = vec2(float(i & 1), float(i >> 1)), p = floor(at) + c, w = mix(1.0 - f, f, c);
        ivec2 q = ivec2(mod(p.x, float(VEIL.x)), clamp(p.y, 0.0, float(VEIL.y - 1)));
        vec2 smoke = texelFetch(u_lantern, block(map) + q + ivec2(0, 2 * ROOM.y), 0).rg;
        through -= through * w.x * w.y * smoke.r * smoothstep(-0.3, 0.3, d - smoke.g * far);
    }
    vec3 u = normalize(abs(dir.z) < 0.9 ? cross(dir, vec3(0, 0, 1)) : cross(dir, vec3(1, 0, 0))), v = cross(dir, u);
    float sum = 0.0, count = 0.0;
    int looks = asked(LOOKS), taps = asked(TAPS);
    for (int i = 0; i < looks; i++) {
        vec2 off = point_in(i, LAMP_MOST * float(i) / float(looks));
        vec2 at = floor(toward_at(normalize(dir + u * off.x + v * off.y)) + 0.5);
        float gap = behind(at, dir, d, n, map, far);
        if (gap > 0.06) {
            sum += d - gap;
            count += 1.0;
        }
    }
    if (count == 0.0) return through;
    float b = max(sum / count, 0.2);
    float wide = clamp(LAMP_WIDE * (1.0 / b - 1.0 / d), 6.2831853 / map_size().x, LAMP_MOST), seen = 0.0;
    for (int i = 0; i < taps; i++) {
        vec2 off = point_in(i, wide * sqrt((float(i) + 0.5) / float(taps)));
        vec2 at = toward_at(normalize(dir + u * off.x + v * off.y)), p = floor(at), f = at - p;
        vec4 gaps = vec4(behind(p, dir, d, n, map, far), behind(p + vec2(1, 0), dir, d, n, map, far),
                         behind(p + vec2(0, 1), dir, d, n, map, far), behind(p + vec2(1, 1), dir, d, n, map, far));
        vec4 clear = 1.0 - smoothstep(0.02, 0.10, gaps);
        seen += mix(mix(clear.x, clear.y, f.x), mix(clear.z, clear.w, f.x), f.y);
    }
    return seen / float(taps) * through;
}

// How open one cell of the block of air is.
float air_at(ivec3 cell) {
    ivec2 xy = ivec2(mod(vec2(cell.xy), float(AIR_SIDE)));
    int k = int(mod(float(cell.z), float(AIR_LAYERS)));
    ivec2 tile = ivec2((k / 4) % AIR_ACROSS, k / 4 / AIR_ACROSS) * AIR_SIDE;
    return texelFetch(u_lantern, tile + xy + ivec2(0, CAST_SIDE), 0)[k & 3];
}

// 0..1: how much of the light from all round reaches a surface at `p` that faces `n`, past what is near by.
float unshut(vec3 p, vec3 n) {
    float low = u_shade.y, top = low + float(AIR_LAYERS) * AIR_STEP;
    float inside = (1.0 - smoothstep(10.0, 11.5, length(p.xy - u_fx.zw))) * (1.0 - smoothstep(top - 1.5, top - 0.5, p.z));
    if (inside <= 0.0) return 1.0;
    vec3 at = (p + n * AIR_STEP) / AIR_STEP - 0.5;
    at.z = clamp(at.z, low / AIR_STEP, top / AIR_STEP - 1.001);
    ivec3 i = ivec3(floor(at));
    vec3 f = at - floor(at);
    float open = 0.0;
    for (int c = 0; c < 8; c++) {
        ivec3 corner = ivec3(c & 1, c >> 1 & 1, c >> 2);
        vec3 w = mix(1.0 - f, f, vec3(corner));
        open += w.x * w.y * w.z * air_at(i + corner);
    }
    return mix(1.0, min(open / AIR_FLAT, 1.0), inside);
}

// 0..1: how far `Look::open` has taken what is at `p`.
float opened(vec3 p) {
    float within = 1.0 - smoothstep(u_hole.z - min(2.5, u_hole.z * 0.4), u_hole.z, length(p.xy - u_hole.xy));
    return u_air.x * within * smoothstep(u_hole.w, u_hole.w + 1.0, p.z);
}

// 0..1: how much of the sky's rain and snow reaches `p`.
// shortcut: beyond the probes all is taken to be under the open sky; widen them if roofs at the edge turn white.
float open_sky(vec3 p, vec3 n) {
    return smoothstep(0.3, 0.7, probes(p + n * 0.3, n).a);
}

vec3 lit(vec3 p, vec3 n, vec3 albedo) {
    // Off the surface, or a probe inside it would have its say.
    vec4 around = probes(p + n * 0.3, n);
    if (u_shade.x > 0.5) around *= unshut(p, n);
    // Sky from all round, and the moon itself where nothing stands in its way.
    float facing = max(dot(n, u_toward.xyz), 0.0);
    float direct = facing > 0.0 ? (u_shade.x > 0.5 && !loose ? sun_seen(p, n) : moon_seen(p)) * facing : 0.0;
    if (u_toward.w > 0.0) direct *= 1.0 - u_toward.w * cloud(p.xy);
    vec3 moon = vec3(0.30, 0.42, 0.72) * u_mood.y
              * (0.4 * around.a * u_open.rgb + 0.6 * direct * u_direct.rgb * moon_stained(p).rgb) * u_sky.rgb;

    vec3 to = u_light.xyz - p;
    float d = length(to);
    float reach = max(1.0 - d / max(u_light.w, 0.001), 0.0);
    vec3 lamp = vec3(0.0);
    if (reach > 0.0) {
        vec3 toward = to / max(d, 0.001);
        float square = max(dot(n, toward), 0.0);
        // A surface seen edge on by the light would otherwise shadow itself in stripes.
        float seen = u_shade.x > 0.5 && !loose ? lamp_soft(-toward, d, n, 0, LANTERN_FAR) : lamp_seen(-toward, d - 0.2 * (1.0 - square));
        lamp = LAMP * u_lamp.rgb * pow(reach, 1.7) * (0.12 * around.a + 0.88 * seen) * (0.34 + 0.66 * square)
             * stained(-toward, d, 0, LANTERN_FAR);
    }

    vec3 dread = vec3(0.16, 0.0, 0.0) * u_mood.z;
    return albedo * (moon + lamp + lamps(p, n) + dread + around.rgb * BOUNCE);
}

float bank(vec2 p) {
    float t = u_mood.x;
    p -= u_wind.zw * 0.4;
    return smoothstep(0.46, 0.80, noise(p * 0.30 + t * vec2(0.16, 0.05)) * 0.7
                                + noise(p * 0.95 - t * vec2(0.05, 0.11)) * 0.3);
}

// The lantern's mist between the viewer and `p`, read where the view through `p` meets the ground.
vec3 lamplit(vec3 c, vec3 p) {
    if (u_light.w <= 0.0) return c;
    vec2 slant = turned(vec2(SLANT));
    float up = p.z - u_span.w;
    vec2 g = p.xy + slant * up;
    vec2 off = abs(g - u_light.xy - slant * FOG_TOP * 0.5);
    if (max(off.x, off.y) > FOG_SIDE * 0.5 - 0.5 || up >= FOG_TOP) return c;
    vec4 at = textureLod(u_fog, g / FOG_SIDE, 0.0);
    float h = max(up, 0.0) / FOG_TOP * 4.0;
    int i = int(h);
    float s = mix(at[i], i < 3 ? at[i + 1] : 0.0, h - float(i));
    // shortcut: all the mist before `p` takes the colour that the light has at `p`; sum it by colour if edges show.
    vec3 from = p - u_light.xyz;
    float d = max(length(from), 0.001);
    return c + vec3(1.0, 0.70, 0.42) * s * s * 1.1 * (0.6 + 0.8 * bank(g)) * u_lamp.rgb * u_lamp.w
             * stained(from / d, d, 0, LANTERN_FAR);
}

// Two banks of ground mist drifting at different speeds; the low one passes in front of trunks' feet.
vec3 mist(vec3 c, vec3 p) {
    float t = u_mood.x;
    float up = p.z - u_span.w;
    float low = bank(p.xy) * (1.0 - smoothstep(0.15, 1.1, up));
    float high = smoothstep(0.50, 0.90, noise((p.xy - u_wind.zw * 0.4 + up * 0.7) * 0.11 - t * vec2(0.045, 0.02) + 31.0))
               * (1.0 - smoothstep(1.0, 3.5, up));
    // Indoors there is no moonlit mist.
    float under = u_tall.w > 0.5 ? probes(p + vec3(0, 0, 0.3), vec3(0, 0, 1)).a : 1.0;
    return c + vec3(0.055, 0.085, 0.125) * u_mood.y * (low + high * 0.55) * (1.0 + 1.6 * damp(p.xy)) * u_sky.rgb * u_lamp.w * under;
}

// Distance and memory. `depth` is `iso().z`: 0 at the camera's target, positive farther off.
vec3 grade(vec3 c, float depth, float fade) {
    float far = smoothstep(0.03, 0.26, depth);
    float near = smoothstep(0.0, -0.18, depth);
    float grey = dot(c, vec3(0.30, 0.55, 0.15));
    c = mix(c, (vec3(0.030, 0.058, 0.100) * u_mood.y * u_air.w + grey * vec3(0.30, 0.42, 0.62)) * u_sky.rgb, far * 0.65);
    c = max(mix(vec3(grey), c, 1.0 + near * 0.3), 0.0) * (1.0 - near * 0.12);
    vec3 past = vec3(0.085, 0.085, 0.078) + dot(c, vec3(0.30, 0.55, 0.15)) * vec3(0.98, 0.95, 0.84);
    // How far a memory greys: less for people, so that they stand out from the wood and who is who survives.
    return mix(c, past, u_fx.x * fade);
}
