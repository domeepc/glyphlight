in vec3 pos;
in vec3 normal;
in vec4 color;
out vec3 v_pos;
out vec3 v_normal;
out vec4 v_color;

void main() {
    v_pos = pos;
    v_normal = normal;
    v_color = color;
    // Upside down below the water for its reflection, still lit where they stand.
    gl_Position = to_clip(iso(u_grid.z > 1.5 ? vec3(pos.xy, 2.0 * WATER_LEVEL - pos.z) : pos));
}
