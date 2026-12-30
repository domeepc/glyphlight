// The light the GPU traces, a define to each pass, see `gpu.rs`: the twins of `trace::cast`, `fog::fill` and the
// relighting in `probes.rs`, which must agree with them. `u_rings` carries what each pass is told.

out vec4 frag;

// Two bytes, high first, of 0..1, rounded down as `trace::sixteen` does.
vec2 bytes(float x) {
    int v = int(clamp(x, 0.0, 1.0) * 65535.0);
    return vec2(v >> 8, v & 255) / 255.0;
}

#if defined(MAPS) || defined(HEIGHTS) || defined(SHINE)
// [0] the tree over the parts' trees, in `u_moving`: its nodes' first texel, first leaf, triangles' first texel and
// count. [1] the figures' tree, the same.
uniform sampler2D u_world;  // the parts' trees, see `Bvh::texels`
uniform sampler2D u_moving; // the tree over them, and the figures'

const float NONE = 1e30;

vec4 texel(sampler2D s, int i) {
    return texelFetch(s, ivec2(i & 2047, i >> 11), 0);
}

// Where the ray enters the box of the node at `node`, or NONE if it misses it.
float enter(sampler2D s, int node, vec3 from, vec3 inv, float near, float far) {
    vec3 lo = texel(s, node).xyz, hi = texel(s, node + 1).xyz;
    bvec3 back = lessThan(inv, vec3(0.0));
    vec3 a = (mix(lo, hi, back) - from) * inv, b = (mix(hi, lo, back) - from) * inv;
    float t0 = max(max(a.x, a.y), max(a.z, near)), t1 = min(min(b.x, b.y), min(b.z, far));
    return t0 <= t1 ? t0 : NONE;
}

// No stack: the heap's order gives parent and sibling, and a bit for each level says whether the sibling still waits.
bool back(inout int at, inout uint left) {
    if (left == 0u) return false;
    while ((left & 1u) == 0u) {
        at = (at - 1) / 2;
        left >>= 1;
    }
    left ^= 1u;
    at = ((at - 1) ^ 1) + 1;
    return true;
}

// Down to the nearer child that the ray enters; false if it enters neither.
bool down(sampler2D s, int nodes, inout int at, inout uint left, vec3 from, vec3 inv, float near, float far) {
    int l = 2 * at + 1;
    float tl = enter(s, nodes + 2 * l, from, inv, near, far), tr = enter(s, nodes + 2 * l + 2, from, inv, near, far);
    bool a = tl < NONE, b = tr < NONE;
    if (!a && !b) return false;
    at = l + int(b && (!a || tr < tl));
    left = (left << 1) | uint(a && b);
    return true;
}

// `Bvh::hit_of`: pulls `far` in to the first triangle met, and gives its colour. With `dull` a figure's that glows is
// passed by, see `Tri::glows`.
void tree(sampler2D s, int nodes, int leaf, int tris, int count, vec3 from, vec3 dir, vec3 inv, float near, bool dull,
          inout float far, inout bool met, inout vec3 colour) {
    int at = 0;
    uint left = 0u;
    for (int n = 0; n < 4096; n++) {
        if (at >= leaf) {
            int first = (at - leaf) * 4;
            for (int k = first; k < min(first + 4, count); k++) {
                vec4 a = texel(s, tris + 3 * k), ab = texel(s, tris + 3 * k + 1), ac = texel(s, tris + 3 * k + 2);
                vec3 p = cross(dir, ac.xyz);
                float over = 1.0 / dot(ab.xyz, p);
                vec3 o = from - a.xyz;
                float u = dot(o, p) * over;
                vec3 q = cross(o, ab.xyz);
                float v = dot(dir, q) * over;
                float d = dot(ac.xyz, q) * over;
                if (u >= 0.0 && v >= 0.0 && u + v <= 1.0 && d > near && d < far && !(dull && a.w < 0.0)) {
                    far = d;
                    met = true;
                    colour = vec3(a.w, ab.w, ac.w);
                }
            }
        } else if (down(s, nodes, at, left, from, inv, near, far)) {
            continue;
        }
        if (!back(at, left)) return;
    }
}

// All the parts' trees of the kinds in `mask`.
void world(int mask, vec3 from, vec3 dir, vec3 inv, float near, inout float far, inout bool met, inout vec3 colour) {
    ivec4 top = ivec4(u_rings[0]);
    if (top.w == 0 || enter(u_moving, top.x, from, inv, near, far) == NONE) return;
    int at = 0;
    uint left = 0u;
    for (int n = 0; n < 4096; n++) {
        if (at >= top.y) {
            int first = (at - top.y) * 4;
            for (int k = first; k < min(first + 4, top.w); k++) {
                int i = top.z + 3 * k;
                vec4 a = texel(u_moving, i);
                if ((int(a.w) & mask) == 0) continue;
                int base = int(texel(u_moving, i + 1).w) * 2048;
                vec4 c = texel(u_moving, i + 2);
                int nodes = base + int(c.x);
                if (enter(u_world, nodes, from, inv, near, far) < NONE) {
                    tree(u_world, nodes, int(c.y), base + int(c.z), int(c.w), from, dir, inv, near, false, far, met,
                         colour);
                }
            }
        } else if (down(u_moving, top.x, at, left, from, inv, near, far)) {
            continue;
        }
        if (!back(at, left)) return;
    }
}

// `trace::dye`.
vec2 dyed(vec3 colour) {
    ivec3 c = ivec3(clamp(colour, 0.0, 1.0) * vec3(31.0, 63.0, 31.0) + 0.5);
    int n = c.r << 11 | c.g << 5 | c.b;
    return vec2(n >> 8, n & 255) / 255.0;
}
#endif

#if defined(HEIGHTS) || defined(MIST) || defined(RELIT) || defined(RELIT_OUT) || defined(SHINE)
// What is left of `a` in 0..n, also for `a` below 0, which `%` does not promise.
ivec2 wrapped(ivec2 a, ivec2 n) {
    ivec2 m = abs(a) % n;
    return ivec2(a.x < 0 && m.x > 0 ? n.x - m.x : m.x, a.y < 0 && m.y > 0 ? n.y - m.y : m.y);
}
#endif

#ifdef MAPS
// [2] the light: where and how far. [3] the distance 1.0 stands for, how near a solid may be hit, and 1 for the panes'
// rows.
const float CARRIED = 0.7, THIN = 0.05;

void main() {
    ivec2 at = ivec2(gl_FragCoord.xy - u_view.xy);
    vec2 size = u_cell.xy;
    // `trace::lantern_ray_of`.
    float s = (float(at.y) + 0.5) / size.y * 2.0 - 1.0;
    float z = s * abs(s);
    float turn = (float(at.x) + 0.5) / size.x * 6.2831853;
    vec3 dir = vec3(vec2(cos(turn), sin(turn)) * sqrt(1.0 - z * z), z);
    vec3 inv = 1.0 / mix(dir, vec3(1e-9), lessThan(abs(dir), vec3(1e-9)));
    vec3 from = u_rings[2].xyz;
    float scale = u_rings[3].x;
    // Nothing lies under the ground, where that is the plane at height 0: with a range it is among the trees.
    float far = z < 0.0 && u_rings[3].w < 0.5 ? min(u_rings[2].w, (from.z + 0.3) / -z) : u_rings[2].w;
    bool met = false;
    vec3 colour = vec3(0.0);
    if (u_rings[3].z > 0.5) {
        world(GLASS, from, dir, inv, THIN, far, met, colour);
        frag = met ? vec4(bytes(far / scale), dyed(colour)) : vec4(1.0);
        return;
    }
    float paper = far;
    world(SOLID, from, dir, inv, u_rings[3].y, far, met, colour);
    ivec4 figures = ivec4(u_rings[1]);
    if (figures.w > 0 && enter(u_moving, figures.x, from, inv, CARRIED, far) < NONE) {
        tree(u_moving, figures.x, figures.y, figures.z, figures.w, from, dir, inv, CARRIED, false, far, met, colour);
    }
    bool thin = false;
    world(PAPER, from, dir, inv, THIN, paper, thin, colour);
    frag = vec4(met ? bytes(far / scale) : vec2(1.0), thin ? bytes(paper / scale) : vec2(1.0));
}
#endif

#ifdef HEIGHTS
// [2] where the map lies in the target, and the world texel it starts at. [3] its size, ground units to a texel, how
// high the rays start. [4] what the heights run over, the kinds of the world that cast, 1 if the figures do, 1 for the
// panes' rows.
void main() {
    ivec2 first = ivec2(u_rings[2].zw);
    ivec2 at = first + wrapped(ivec2(gl_FragCoord.xy) - ivec2(u_rings[2].xy) - first, ivec2(u_rings[3].xy));
    // `trace::met_at`.
    vec3 to = normalize(u_toward.xyz);
    float top = u_rings[3].w;
    vec3 from = vec3((vec2(at) + 0.5) * u_rings[3].z, u_span.y) + to / to.z * (top - u_span.y), dir = -to;
    vec3 inv = 1.0 / mix(dir, vec3(1e-9), lessThan(abs(dir), vec3(1e-9)));
    float far = (top - u_span.x) / to.z;
    bool met = false;
    vec3 colour = vec3(0.0);
    int mask = int(u_rings[4].y);
    if (mask != 0) world(mask, from, dir, inv, 0.0, far, met, colour);
    ivec4 figures = ivec4(u_rings[1]);
    if (u_rings[4].z > 0.5 && enter(u_moving, figures.x, from, inv, 0.0, far) < NONE) {
        tree(u_moving, figures.x, figures.y, figures.z, figures.w, from, dir, inv, 0.0, false, far, met, colour);
    }
    vec2 low = bytes((top - far * to.z - u_span.x) / u_rings[4].x);
    if (u_rings[4].w > 0.5) {
        frag = met ? vec4(low, dyed(colour)) : vec4(0.0);
    } else {
        frag = vec4(low, 0.0, 0.0);
    }
}
#endif

#ifdef TURNED
uniform sampler2D u_previous; // the map for the light that has come

void main() {
    frag = texelFetch(u_previous, ivec2(gl_FragCoord.xy), 0);
}
#endif

#if defined(MIST) || defined(RELIT)
// `trace::map_seen`: one tap, unlike `map_seen` of the pictures.
float seen_once(vec3 dir, float d, int map, float far) {
    vec4 t = map_at(floor(toward_at(dir) + 0.5), map, 0);
    float blocker = sixteen(t.rg) * far, paper = sixteen(t.ba);
    float through = paper < 1.0 && d > paper * far + 0.05 ? PAPER_LETS : 1.0;
    return (1.0 - clamp((d - blocker - 0.05) / 0.25, 0.0, 1.0)) * through;
}

// Where `p` lies in the great light's map from its first texel, and whether it lies in it.
bool mapped(vec2 p, out ivec2 from) {
    from = ivec2(floor(p / MOON_TEXEL)) - ivec2(u_window.xy);
    return all(greaterThanEqual(from, ivec2(0))) && all(lessThan(from, moon_size()));
}
#endif

#ifdef MIST
// [2] the lantern: where and how far. [3] the grid's first cell and the view's slant over the ground. [4] how far the
// light eases.
uniform sampler2D u_previous; // the sums as they were

// `Light::damp`.
float damp_at(vec2 p) {
    ivec2 from;
    return mapped(p, from) ? texelFetch(u_moon, held(from), 0).a : 0.0;
}

void main() {
    ivec2 slot = ivec2(gl_FragCoord.xy), first = ivec2(u_rings[3].xy);
    ivec2 cell = first + wrapped(slot - first, ivec2(MIST_SIDE));
    vec2 ground = (vec2(cell) + 0.5) * MIST_STEP, slant = u_rings[3].zw;
    vec3 from = u_rings[2].xyz;
    float radius = u_rings[2].w;
    float rise = FOG_TOP / float(4 * MIST_FINE);
    float sum = 0.0;
    vec4 kept = vec4(0.0);
    for (int k = 4 * MIST_FINE - 1; k >= 0; k--) {
        float z = (float(k) + 0.5) * rise;
        vec2 p = ground - slant * z;
        vec2 off = p - from.xy;
        if (dot(off, off) < radius * radius) {
            vec3 to = vec3(p, z + u_span.w) - from;
            float d = max(length(to), 0.01);
            float lit = pow(max(1.0 - d / radius, 0.0), 1.7) * seen_once(to / d, d, 0, LANTERN_FAR);
            sum += lit * (1.0 - z / FOG_TOP) * (1.0 + MIST_WET * damp_at(p)) * rise * 2.0;
        }
        if (k % MIST_FINE == 0) kept[k / MIST_FINE] = sum;
    }
    // With nothing to keep, what was there is not even read.
    float ease = u_rings[4].x;
    frag = ease < 1.0 ? mix(texelFetch(u_previous, slot, 0), kept, ease) : kept;
}
#endif

#ifdef MIST_OUT
uniform sampler2D u_previous; // the sums

void main() {
    frag = sqrt(min(texelFetch(u_previous, ivec2(gl_FragCoord.xy), 0) * MIST_THICK, 1.0));
}
#endif

#if defined(RELIT) || defined(RELIT_OUT) || defined(SHINE)
// [4] the block's first cell, how far the light eases, the number of this update. [5] probes along a side, layers,
// layers across the image, ground units between probes. [6] how far past the lantern's light a column is still lit by
// it, then 1 for the coarse block.
uniform sampler2D u_hits; // what each probe's rays hit, see `Probes::unsent`

// The probe a texel of the image stands for: its column's slot and its layer.
ivec3 standing(out ivec2 origin) {
    ivec2 at = ivec2(gl_FragCoord.xy - u_view.xy);
    int side = int(u_rings[5].x);
    ivec2 block = at / side;
    origin = ivec2(u_view.xy) + block * side;
    return ivec3(at - block * side, block.x + block.y * int(u_rings[5].z));
}

// The first of the texels a ray of a probe has.
ivec2 ray_at(ivec2 slot, int k, int i) {
    int base = u_rings[6].y > 0.5 ? DEEP_ROW * int(PROBE_LAYERS) : 0;
    return ivec2((slot.x * RAYS + i) * HIT, base + slot.y * int(u_rings[5].y) + k);
}
#endif

#ifdef RELIT
// [2] the lantern: where and how far. [3] its colour. [7] the colour of what comes straight from the great light, and
// 1 if it is to be bounced.
uniform sampler2D u_previous; // the light as it was

// What a light reaching `radius` gives a hit, without its colour: `probes::bounce` and `from_lamps`.
vec3 given(vec3 p, vec3 n, vec3 at, float radius, int map, float far) {
    vec3 to = at - p;
    float square = dot(n, to), d2 = dot(to, to);
    if (square <= 0.0 || d2 >= radius * radius) return vec3(0.0);
    float d = sqrt(d2);
    vec3 dir = -to / d;
    return stained(dir, d, map, far) * (seen_once(dir, d, map, far) * pow(1.0 - d / radius, 1.7) * square / max(d, 0.001));
}

// `Light::sunlit` and `Light::stained`.
vec3 sunned(vec3 p) {
    ivec2 from;
    if (!mapped(slanted(p), from)) return vec3(1.0);
    ivec2 at = held(from);
    float low = sixteen(texelFetch(u_moon, at, 0).rg) * u_tall.x + u_span.x;
    vec3 sun = vec3(clamp((p.z - low + 0.3) / 0.24, 0.0, 1.0));
    if (u_snow.z > 0.5) {
        vec4 t = texelFetch(u_moon, at + ivec2(0, moon_size().y), 0);
        if (p.z < sixteen(t.rg) * u_tall.x + u_span.x - 0.18) sun *= dye(t.ba);
    }
    return sun;
}

void main() {
    ivec2 origin;
    ivec3 probe = standing(origin);
    int side = int(u_rings[5].x);
    ivec2 first = ivec2(u_rings[4].xy);
    vec2 column = (vec2(first + wrapped(probe.xy - first, ivec2(side))) + 0.5) * u_rings[5].w;
    vec3 from = u_rings[2].xyz;
    float radius = u_rings[2].w;
    bool near = radius > 0.0 && distance(column, from.xy) < radius + u_rings[6].x;
    vec3 back_light = vec3(0.0), other = vec3(0.0);
    for (int i = 0; i < RAYS; i++) {
        ivec2 q = ray_at(probe.xy, probe.z, i);
        vec4 hit = texelFetch(u_hits, q, 0);
        if (hit.w < 0.0) continue;
        vec3 n = texelFetch(u_hits, q + ivec2(1, 0), 0).xyz, albedo = texelFetch(u_hits, q + ivec2(2, 0), 0).xyz;
        if (near) back_light += albedo * given(hit.xyz, n, from, radius, 0, LANTERN_FAR);
        vec3 got = vec3(0.0);
        ivec2 some = listed(0, hit.xy);
        for (int k = some.x; k < some.y; k++) {
            vec4 at, colour;
            int l = lamp_of(k, at, colour);
            got += colour.rgb * given(hit.xyz, n, at.xyz, at.w, l + 1, colour.w);
        }
        float facing = max(dot(n, normalize(u_toward.xyz)), 0.0);
        if (u_rings[7].w > 0.5 && facing > 0.0) got += u_rings[7].rgb * facing * sunned(hit.xyz);
        other += albedo * got;
    }
    float open = texelFetch(u_hits, ray_at(probe.xy, probe.z, 0) + ivec2(1, 0), 0).w;
    vec4 now = vec4((back_light * u_rings[3].rgb + other) / float(RAYS), open);
    float stamp = texelFetch(u_hits, ray_at(probe.xy, probe.z, 2) + ivec2(1, 0), 0).w;
    float ease = u_rings[4].z;
    // A column new to the block keeps nothing of the light that was in its place.
    frag = ease < 1.0 && stamp != u_rings[4].w ? mix(texelFetch(u_previous, ivec2(gl_FragCoord.xy), 0), now, ease) : now;
}
#endif

#ifdef SHINE
// [1] where the block's table of tiles begins in `u_moving`, the world tile it starts at, and tiles along a side. [2]
// columns a side of a tile, the height between layers, every how many traces a column takes its turn at the restless,
// and how far it then eases. A tile is its emitters' first texel, their count and whether
// it is restless; an emitter is two texels, where and `q`, then its colour and reach. [3] the figures' tree that shades
// what glows, as [1] of MAPS; a count of 0 is none.
uniform sampler2D u_previous; // what glows gave, as it was

void main() {
    ivec2 origin;
    ivec3 probe = standing(origin);
    int side = int(u_rings[5].x);
    ivec2 cell = ivec2(u_rings[4].xy) + wrapped(probe.xy - ivec2(u_rings[4].xy), ivec2(side));
    ivec2 tile = ivec2(floor(vec2(cell) / u_rings[2].x)) - ivec2(u_rings[1].yz);
    int across = int(u_rings[1].w);
    float ease = u_rings[2].w;
    bool born = texelFetch(u_hits, ray_at(probe.xy, probe.z, 2) + ivec2(1, 0), 0).w == u_rings[4].w || ease >= 1.0;
    frag = texelFetch(u_previous, ivec2(gl_FragCoord.xy), 0);
    if (any(lessThan(tile, ivec2(0))) || any(greaterThanEqual(tile, ivec2(across)))) return;
    ivec4 list = ivec4(texel(u_moving, int(u_rings[1].x) + tile.y * across + tile.x));
    if (!born && (list.z == 0 || (probe.x + probe.y + int(u_rings[4].w)) % int(u_rings[2].z) != 0)) {
        // Off its turn it waits; at rest it is as it was.
        return;
    }
    float floor_ = u_rings[6].y > 0.5 ? u_shade.w : u_shade.z;
    vec3 p = vec3((vec2(cell) + 0.5) * u_rings[5].w, floor_ + (float(probe.z) + 0.5) * u_rings[2].y);
    vec3 sum = vec3(0.0), colour = vec3(0.0);
    // `glow::Emitter::given`.
    for (int i = 0; i < min(list.y, MOST); i++) {
        vec4 a = texel(u_moving, list.x + 2 * i), b = texel(u_moving, list.x + 2 * i + 1);
        vec3 to = a.xyz - p;
        float d2 = dot(to, to), reach2 = b.w * b.w;
        if (d2 >= reach2) continue;
        float d = sqrt(d2);
        if (d > SHORT) {
            vec3 dir = to / d, inv = 1.0 / mix(dir, vec3(1e-9), lessThan(abs(dir), vec3(1e-9)));
            float far = d - SHORT;
            bool met = false;
            world(DARK, p, dir, inv, 0.0, far, met, colour);
            ivec4 figures = ivec4(u_rings[3]);
            if (!met && figures.w > 0 && enter(u_moving, figures.x, p, inv, BODY, far) < NONE) {
                tree(u_moving, figures.x, figures.y, figures.z, figures.w, p, dir, inv, BODY, true, far, met,
                     colour);
            }
            if (met) continue;
        }
        float fade = 1.0 - (d2 / reach2) * (d2 / reach2);
        sum += b.rgb * (a.w / (d2 + a.w) * fade * fade);
    }
    frag = vec4(born ? sum : mix(frag.rgb, sum, ease), 0.0);
}
#endif

#ifdef RELIT_OUT
uniform sampler2D u_previous; // the light
uniform sampler2D u_shine;    // what glows gives, if `u_rings[6].z`

vec4 lit(ivec2 at) {
    vec4 light = texelFetch(u_previous, at, 0);
    if (u_rings[6].z > 0.5) light.rgb += texelFetch(u_shine, at, 0).rgb;
    return light;
}

bool buried(ivec2 slot, int k) {
    return texelFetch(u_hits, ray_at(slot, k, 1) + ivec2(1, 0), 0).w > 0.5;
}

void main() {
    ivec2 origin;
    ivec3 probe = standing(origin);
    int side = int(u_rings[5].x);
    vec4 light = lit(ivec2(gl_FragCoord.xy));
    // Shut in a trunk or a wall, it takes its neighbours' light instead.
    if (buried(probe.xy, probe.z)) {
        vec4 sum = vec4(0.0);
        float clear = 0.0;
        for (int i = 0; i < 4; i++) {
            ivec2 step = i < 2 ? ivec2(i * 2 - 1, 0) : ivec2(0, i * 2 - 5);
            ivec2 by = wrapped(probe.xy + step, ivec2(side));
            if (buried(by, probe.z)) continue;
            sum += lit(origin + by);
            clear += 1.0;
        }
        if (clear > 0.0) light = sum / clear;
    }
    frag = vec4(sqrt(min(light.rgb, 1.0)), light.a);
}
#endif
