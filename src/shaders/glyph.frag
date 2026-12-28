in vec2 v_uv;
in vec3 v_color;
out vec4 frag;
uniform sampler2D tex0; // glyph atlas
#ifdef FLOATING
in float v_glow;
#else
in float v_shown;
#endif

void main() {
    float ink = texture(tex0, v_uv).r;
#ifdef FLOATING
    // Light laid on the water; the frame's alpha takes only its glow.
    frag = vec4(v_color * ink, v_glow * ink);
#else
    if (u_grid.w > 4.5) {
        frag = vec4(v_color, 1.0) * ink * v_shown;
        return;
    }
    if (ink < 0.25) discard;
    // Rain and snow are seen through.
    // Of what is mirrored, first only the depth.
    frag = vec4(v_color, u_grid.z > 3.5 ? 0.0 : u_grid.w > 2.5 ? ink * 0.6 : ink);
#endif
}
