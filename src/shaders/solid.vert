in vec3 pos;
in vec3 normal;
in vec4 color;
// `mesh::Weights`, and of the instance the first texel of its joints and 1, or 2 if it is `mesh::FINE`: 0 is a plain
// solid, not to be bent.
in vec4 joints;
in vec4 weights;
in vec2 figure;
uniform sampler2D u_bones; // three texels a joint, the rows of its matrix
out vec3 v_pos;
out vec3 v_normal;
out vec4 v_color;

// `mesh::blended`, and the normal as `Rig::draw` has it.
void bend(inout vec3 at, inout vec3 n, inout float row) {
    vec4 x = vec4(0.0), y = vec4(0.0), z = vec4(0.0);
    for (int k = 0; k < 4; k++) {
        if (weights[k] <= 0.0) continue;
        int i = int(figure.x) + 3 * int(joints[k]);
        x += weights[k] * texelFetch(u_bones, ivec2(i & 2047, i >> 11), 0);
        y += weights[k] * texelFetch(u_bones, ivec2((i + 1) & 2047, (i + 1) >> 11), 0);
        z += weights[k] * texelFetch(u_bones, ivec2((i + 2) & 2047, (i + 2) >> 11), 0);
    }
    at = vec3(dot(x, vec4(at, 1.0)), dot(y, vec4(at, 1.0)), dot(z, vec4(at, 1.0)));
    vec3 a = vec3(x.x, y.x, z.x), b = vec3(x.y, y.y, z.y), c = vec3(x.z, y.z, z.z);
    // Cofactors, turned back where a figure is mirrored.
    n = (cross(b, c) * n.x + cross(c, a) * n.y + cross(a, b) * n.z) * (dot(a, cross(b, c)) < 0.0 ? -1.0 : 1.0);
    n = dot(n, n) > 0.0 ? normalize(n) : vec3(0, 0, 1);
    if (figure.y > 1.5 && row < 16.0) row += 16.0;
}

void main() {
    vec3 at = pos, n = normal;
    float row = color.a;
    if (figure.y > 0.5) bend(at, n, row);
    v_pos = at;
    v_normal = n;
    v_color = vec4(color.rgb, row);
    // Upside down below the water for its reflection, still lit where they stand.
    gl_Position = to_clip(iso(u_grid.z > 1.5 ? vec3(at.xy, 2.0 * WATER_LEVEL - at.z) : at));
    // Onto the small grid the static world sends only what is `mesh::FINE`.
    if (u_grid.w > 1.5 && row < 16.0) gl_Position = vec4(2, 2, 2, 1);
}
