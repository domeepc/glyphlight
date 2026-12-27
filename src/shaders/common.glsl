// Shared by every shader. Mirrors `renderer::Uniforms`.
uniform vec4 u_view;   // world-pixel origin xy, target size zw (scale and window height while letters are laid down)
uniform vec4 u_light;  // lantern position xyz, radius w (0 = out)
uniform vec4 u_player; // position xyz, pixels per world unit w
uniform vec4 u_mood;   // time, moonlight, dread, camera depth
uniform vec4 u_cell;   // cell size xy, sub-cell scroll zw
// First cell xy (texel while filling it), z = 1 off the world grid, 2 mirrored figures, 3 mirrored scenery; w = 1 close up.
uniform vec4 u_grid;
uniform vec4 u_fx;     // memory, cut-away, probes' centre zw
uniform vec4 u_lamp;   // lantern's tint rgb, mist's strength w
uniform vec4 u_sky;    // night's tint rgb, glow's strength w
uniform vec4 u_turn;   // cosine and sine of the camera's turn, how far this square has faded out z

// Traced by `engine/trace.rs`.
uniform sampler2D u_lantern; // RG: how far the first blocker is, each way from the lantern
uniform sampler2D u_moon;    // RG: how low the moonlight reaches, B: the water here mirrors a tree
uniform sampler2D u_probes;  // RGB: root of the bounced light, A: open sky; layers side by side
uniform sampler2D u_fog;     // root of the lantern's light on the mist, kept at four heights

// Bounce back off what is hit, in units of the light that comes straight.
const float BOUNCE = 1.8;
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

// GPU twin of `camera::Camera::world_pixels`.
vec3 iso(vec3 p) {
    vec2 q = unturned(p.xy);
    float right = (q.x - q.y) * 0.70710678;
    float away = (q.x + q.y) * 0.70710678;
    float depth = (away * 0.866 - p.z * 0.5 - u_mood.w) / 40.0;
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

// Two bytes, high first, as 0..1.
float sixteen(vec2 rg) {
    return (rg.r * 65280.0 + rg.g * 255.0) / 65535.0;
}

// Distance to the first blocker the lantern's map holds at a texel.
float blocker(vec2 at) {
    ivec2 p = ivec2(mod(at.x, LANTERN_SIZE.x), clamp(at.y, 0.0, LANTERN_SIZE.y - 1.0));
    return sixteen(texelFetch(u_lantern, p, 0).rg) * LANTERN_FAR;
}

// Whether what is `d` from the lantern is seen past one blocker: a soft edge, so that a shadow slides
// over the ground instead of flipping cells.
float past(vec2 at, float d) {
    float b = blocker(at);
    return 1.0 - smoothstep(b + 0.05, b + 0.3, d);
}

// 0..1: how much of the lantern reaches `d` away in the direction `dir`.
float lamp_seen(vec3 dir, float d) {
    vec2 at = vec2(atan(dir.y, dir.x) / 6.2831853, 0.5 + 0.5 * sign(dir.z) * sqrt(abs(dir.z)))
            * LANTERN_SIZE - 0.5;
    vec2 mid = floor(at + 0.5);
    float b = min(blocker(mid), min(min(blocker(mid + vec2(3, 0)), blocker(mid - vec2(3, 0))),
                                    min(blocker(mid + vec2(0, 3)), blocker(mid - vec2(0, 3)))));
    if (d <= b + 0.05) return 1.0;
    // The farther behind its blocker, the softer the edge of a shadow.
    float spread = clamp((d - b) / max(b, 0.1) * 2.0, 0.75, 4.0);
    float seen = 0.0;
    for (int y = -1; y <= 1; y++) {
        for (int x = -1; x <= 1; x++) {
            vec2 p = at + vec2(x, y) * spread, i = floor(p), f = p - i;
            seen += mix(mix(past(i, d), past(i + vec2(1, 0), d), f.x),
                        mix(past(i + vec2(0, 1), d), past(i + vec2(1, 1), d), f.x), f.y);
        }
    }
    return seen / 9.0;
}

// Whether the moon reaches `p` past what one texel of its map holds.
float under_moon(ivec2 at, float z) {
    float low = sixteen(texelFetch(u_moon, at, 0).rg) * MOON_SPAN + MOON_LOW;
    return smoothstep(-0.3, -0.06, z - low);
}

// 0..1: how much of the moon `p` sees. The map lies on the ground, slanted along the light.
float moon_seen(vec3 p) {
    vec2 at = (p.xy - MOON_DIR.xy / MOON_DIR.z * p.z) / MOON_TEXEL - 0.5;
    ivec2 i = ivec2(floor(at));
    if (any(lessThan(i, ivec2(0))) || any(greaterThanEqual(i + 1, textureSize(u_moon, 0)))) return 1.0;
    vec2 f = at - floor(at);
    return mix(mix(under_moon(i, p.z), under_moon(i + ivec2(1, 0), p.z), f.x),
               mix(under_moon(i + ivec2(0, 1), p.z), under_moon(i + ivec2(1, 1), p.z), f.x), f.y);
}

float tree_at(ivec2 p) {
    return texelFetch(u_moon, clamp(p, ivec2(0), textureSize(u_moon, 0) - 1), 0).b;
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

// Bounced light and open sky at `p`, fading to none and all at the edge of the probes.
vec4 probes(vec3 p) {
    float inside = 1.0 - smoothstep(10.0, 11.5, length(p.xy - u_fx.zw));
    if (inside <= 0.0) return vec4(0, 0, 0, 1);
    vec3 at = p / vec3(PROBE_STEP, PROBE_STEP, PROBE_RISE) - 0.5;
    ivec3 i = ivec3(floor(at));
    vec3 f = at - floor(at);
    vec4 low = mix(mix(probe(i), probe(i + ivec3(1, 0, 0)), f.x),
                   mix(probe(i + ivec3(0, 1, 0)), probe(i + ivec3(1, 1, 0)), f.x), f.y);
    vec4 high = mix(mix(probe(i + ivec3(0, 0, 1)), probe(i + ivec3(1, 0, 1)), f.x),
                    mix(probe(i + ivec3(0, 1, 1)), probe(i + ivec3(1, 1, 1)), f.x), f.y);
    return mix(vec4(0, 0, 0, 1), mix(low, high, f.z), inside);
}

vec3 lit(vec3 p, vec3 n, vec3 albedo) {
    // Off the surface, or a probe inside it would have its say.
    vec4 around = probes(p + n * 0.3);
    // Sky from all round, and the moon itself where nothing stands in its way.
    float facing = max(dot(n, MOON_DIR), 0.0);
    float direct = facing > 0.0 ? moon_seen(p) * facing : 0.0;
    vec3 moon = vec3(0.30, 0.42, 0.72) * u_mood.y * (0.4 * around.a + 0.6 * direct) * u_sky.rgb;

    vec3 to = u_light.xyz - p;
    float d = length(to);
    float reach = max(1.0 - d / max(u_light.w, 0.001), 0.0);
    vec3 lamp = vec3(0.0);
    if (reach > 0.0) {
        vec3 toward = to / max(d, 0.001);
        float square = max(dot(n, toward), 0.0);
        // A surface seen edge on by the light would otherwise shadow itself in stripes.
        float seen = lamp_seen(-toward, d - 0.2 * (1.0 - square));
        lamp = LAMP * u_lamp.rgb * pow(reach, 1.7) * (0.12 * around.a + 0.88 * seen) * (0.34 + 0.66 * square);
    }

    vec3 dread = vec3(0.16, 0.0, 0.0) * u_mood.z;
    return albedo * (moon + lamp + dread + around.rgb * BOUNCE);
}

float bank(vec2 p) {
    float t = u_mood.x;
    return smoothstep(0.46, 0.80, noise(p * 0.30 + t * vec2(0.16, 0.05)) * 0.7
                                + noise(p * 0.95 - t * vec2(0.05, 0.11)) * 0.3);
}

float damp(vec2 p) {
    ivec2 at = ivec2(floor(p / MOON_TEXEL));
    if (any(lessThan(at, ivec2(0))) || any(greaterThanEqual(at, textureSize(u_moon, 0)))) return 0.0;
    return texelFetch(u_moon, at, 0).a;
}

// The lantern's mist between the viewer and `p`, read where the view through `p` meets the ground.
vec3 lamplit(vec3 c, vec3 p) {
    if (u_light.w <= 0.0) return c;
    vec2 slant = turned(vec2(SLANT));
    vec2 g = p.xy + slant * p.z;
    vec2 off = abs(g - u_light.xy - slant * FOG_TOP * 0.5);
    if (max(off.x, off.y) > FOG_SIDE * 0.5 - 0.5 || p.z >= FOG_TOP) return c;
    vec4 at = textureLod(u_fog, g / FOG_SIDE, 0.0);
    float h = max(p.z, 0.0) / FOG_TOP * 4.0;
    int i = int(h);
    float s = mix(at[i], i < 3 ? at[i + 1] : 0.0, h - float(i));
    return c + vec3(1.0, 0.70, 0.42) * s * s * 1.1 * (0.6 + 0.8 * bank(g)) * u_lamp.rgb * u_lamp.w;
}

// Two banks of ground mist drifting at different speeds; the low one passes in front of trunks' feet.
vec3 mist(vec3 c, vec3 p) {
    float t = u_mood.x;
    float low = bank(p.xy) * (1.0 - smoothstep(0.15, 1.1, p.z));
    float high = smoothstep(0.50, 0.90, noise((p.xy + p.z * 0.7) * 0.11 - t * vec2(0.045, 0.02) + 31.0))
               * (1.0 - smoothstep(1.0, 3.5, p.z));
    return c + vec3(0.055, 0.085, 0.125) * u_mood.y * (low + high * 0.55) * (1.0 + 1.6 * damp(p.xy)) * u_sky.rgb * u_lamp.w;
}

// Distance and memory. `depth` is `iso().z`: 0 at the camera's target, positive farther off.
vec3 grade(vec3 c, float depth, float fade) {
    float far = smoothstep(0.03, 0.26, depth);
    float near = smoothstep(0.0, -0.18, depth);
    float grey = dot(c, vec3(0.30, 0.55, 0.15));
    c = mix(c, (vec3(0.030, 0.058, 0.100) * u_mood.y + grey * vec3(0.30, 0.42, 0.62)) * u_sky.rgb, far * 0.65);
    c = max(mix(vec3(grey), c, 1.0 + near * 0.3), 0.0) * (1.0 - near * 0.12);
    vec3 past = vec3(0.085, 0.085, 0.078) + dot(c, vec3(0.30, 0.55, 0.15)) * vec3(0.98, 0.95, 0.84);
    // How far a memory greys: less for people, so that they stand out from the wood and who is who survives.
    return mix(c, past, u_fx.x * fade);
}
