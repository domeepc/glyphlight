in vec3 pos;
in vec3 normal;
in vec4 color;
// `mesh::Weights`, and of the instance the first texel of its joints and 1, or 2 if it is `mesh::FINE`: 0 is a plain
// solid, not to be bent. 3 is a strand of a `hair::Coat` and 4 a scale: then x is the first of `Grown::texels`, `pos` is
// from `hair::template`, and the rest a `hair::Strand`: normal is its aside and shade, color its astray and long, joints
// its corners and lock, weights its at and comb.
in vec4 joints;
in vec4 weights;
// y also counts its mark in eights, and zw is its nudge: `renderer::Pins`. Plain solids have both in `u_cell`.
in vec4 figure;
uniform sampler2D u_bones; // three texels a joint, the rows of its matrix, and `Grown::texels`
out vec3 v_pos;
out vec3 v_normal;
out vec4 v_color;
flat out float v_mark;

vec4 texel(int i) {
    return texelFetch(u_bones, ivec2(i & 2047, i >> 11), 0);
}

vec3 unit(vec3 v, vec3 other) {
    float d = dot(v, v);
    return d > 0.0 ? v * inversesqrt(d) : other;
}

// As `any_orthonormal_vector` in glam.
vec3 square_to(vec3 v) {
    float s = v.z < 0.0 ? -1.0 : 1.0, a = -1.0 / (s + v.z);
    return vec3(v.x * v.y * a, s + v.y * v.y * a, -v.y);
}

// Between a triangle's corners, where the strand stands.
vec3 rooted(mat3 of) {
    return of[0] + (of[1] - of[0]) * weights.x + (of[2] - of[0]) * weights.y;
}

// `Coat::comb` or `Coat::lay`, and `Batch::blade`.
void grow(out vec3 at, out vec3 n, out vec4 paint) {
    int first = int(figure.x);
    vec4 shape = texel(first), dark = texel(first + 1), light = texel(first + 2);
    mat3 corners, normals, colors;
    for (int k = 0; k < 3; k++) {
        int i = first + 3 + int(light.w) + 3 * int(joints[k]);
        vec4 corner = texel(i);
        corners[k] = corner.xyz;
        normals[k] = texel(i + 1).xyz;
        colors[k] = texel(i + 2).xyz;
        if (k == 0) paint.a = corner.w;
    }
    // `Root::seat`.
    vec3 root = rooted(corners), up = unit(rooted(normals), vec3(0, 0, 1));
    vec3 comb = (corners[1] - corners[0]) * weights.z + (corners[2] - corners[0]) * weights.w;
    comb -= up * dot(comb, up);
    vec3 along = unit(comb, square_to(up)), across = cross(up, along);
    vec3 tint = rooted(colors) * normal.z;
    float len = shape.x, thick = shape.y;

    vec3 path[4], round_up = up;
    float wide;
    vec2 form; // `flat` and `round` of `Batch::blade`
    int joint = int(pos.x), last = 2;
    if (mod(figure.y, 8.0) < 3.5) {
        float lean = length(comb), clump = shape.w;
        vec2 aside = normal.xy;
        vec3 astray = (along * color.x + across * color.y + up * abs(color.z)) * shape.z;
        vec3 low = unit(up + along * lean * 0.5 + astray * 0.5, up), high = unit(up * 0.4 + along * lean + astray, up);
        vec3 gather = -(across * aside.y / 1.6 + along * aside.x * 0.4) * dark.w * clump;
        vec3 drift = texel(first + 3 + int(joints.w)).xyz;
        len *= color.w;
        path[0] = root;
        path[1] = root + low * len * 0.45 + gather * 0.4 + drift * 0.3;
        path[2] = path[1] + high * len * 0.55 + gather * 0.6 + drift * 0.7;
        path[3] = path[2];
        wide = thick * 0.5 * (joint == 0 ? 1.0 : joint == 1 ? 0.8 : 0.0);
        form = vec2(1.0, 0.45);
        float rim = min(length(aside), 1.2), deep = 1.0 - 0.6 * clump * rim * rim;
        round_up = unit(up + (across * aside.y + along * aside.x * 0.6) * 0.9 * clump, up);
        paint.rgb = tint * mix(dark.rgb * deep, light.rgb * (0.5 + 0.5 * deep), float(joint) / 2.0);
    } else {
        last = 3;
        vec3 way = unit(along + up * 0.22, up);
        root += up * thick * 0.04;
        path[0] = root;
        path[1] = root + way * len * 0.55;
        path[2] = root + way * len * 0.85;
        path[3] = root + way * len;
        wide = thick * 0.62 * (joint == 0 ? 0.8 : joint == 1 ? 1.0 : joint == 2 ? 0.6 : 0.0);
        form = vec2(0.3, 0.7);
        paint.rgb = tint * (joint < 2 ? dark.rgb : light.rgb * (joint == 2 ? 1.0 : 0.6));
    }
    vec3 way = unit(path[min(joint + 1, last)] - path[max(joint - 1, 0)], vec3(0, 0, 1));
    vec3 u = unit(cross(way, round_up), square_to(way)), v = cross(u, way);
    at = path[joint] + (u * pos.y + v * pos.z * form.x) * wide;
    n = unit(round_up + (u * pos.y + v * pos.z) * form.y, round_up);
    // Never pure black, which is a painted shadow.
    paint.rgb = max(paint.rgb, vec3(0.004));
}

// `mesh::blended`, and the normal as `Rig::draw` has it.
void bend(inout vec3 at, inout vec3 n, inout float row) {
    vec4 x = vec4(0.0), y = vec4(0.0), z = vec4(0.0);
    for (int k = 0; k < 4; k++) {
        if (weights[k] <= 0.0) continue;
        int i = int(figure.x) + 3 * int(joints[k]);
        x += weights[k] * texel(i);
        y += weights[k] * texel(i + 1);
        z += weights[k] * texel(i + 2);
    }
    at = vec3(dot(x, vec4(at, 1.0)), dot(y, vec4(at, 1.0)), dot(z, vec4(at, 1.0)));
    vec3 a = vec3(x.x, y.x, z.x), b = vec3(x.y, y.y, z.y), c = vec3(x.z, y.z, z.z);
    // Cofactors, turned back where a figure is mirrored.
    n = (cross(b, c) * n.x + cross(c, a) * n.y + cross(a, b) * n.z) * (dot(a, cross(b, c)) < 0.0 ? -1.0 : 1.0);
    n = unit(n, vec3(0, 0, 1));
    if (mod(figure.y, 8.0) > 1.5 && row < 16.0) row += 16.0;
}

void main() {
    vec3 at = pos, n = normal;
    vec4 paint = color;
    float kind = mod(figure.y, 8.0), mark = floor(figure.y / 8.0);
    v_mark = (mark > 4.0 ? mark - 8.0 : mark) + u_cell.w;
    if (kind > 2.5) grow(at, n, paint);
    else if (kind > 0.5) bend(at, n, paint.a);
    v_pos = at;
    v_normal = n;
    v_color = paint;
    // Upside down below the water for its reflection, still lit where they stand.
    gl_Position = to_clip(iso(u_grid.z > 1.5 ? vec3(at.xy, 2.0 * WATER_LEVEL - at.z) : at));
    // To where its characters fall on it just as they did before it moved. What is mirrored keeps its height, which
    // answers to the water's.
    vec2 nudge = (figure.zw + u_cell.yz) * vec2(1.0, u_grid.z > 1.5 ? 0.0 : 1.0);
    gl_Position.xy += nudge / u_view.zw * 2.0;
    // Onto the small grid the static world sends only what is `mesh::FINE`.
    if (u_grid.w > 1.5 && paint.a < 16.0) gl_Position = vec4(2, 2, 2, 1);
}
