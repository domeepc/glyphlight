// A quad over the rectangle of the target that a pass of the light writes: `u_view.xy` its first texel, `u_view.zw`
// the target's size, `u_cell.xy` the rectangle's.
in vec2 corner;

void main() {
    vec2 at = u_view.xy + vec2(corner.x + 0.5, corner.y) * u_cell.xy;
    gl_Position = vec4(at / u_view.zw * 2.0 - 1.0, 0.0, 1.0);
}
