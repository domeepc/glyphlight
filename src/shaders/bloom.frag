// The glow round what gives off its own light, which the frame marks in its alpha: picked out of the
// finished picture onto a small target, blurred across and down, and laid back over it.
out vec4 frag;
uniform sampler2D tex0; // the picture; for BLUR, what is being blurred

#if defined(BRIGHT)
// Small sources would fade to nothing in the blur without it.
const float GAIN = 30.0;

void main() {
    // Four taps each way over this texel's share of the picture, so that nothing slips between them.
    vec3 sum = vec3(0.0);
    for (int y = 0; y < 4; y++) {
        for (int x = 0; x < 4; x++) {
            vec4 t = texture(tex0, (floor(gl_FragCoord.xy) + (vec2(x, y) + 0.5) / 4.0) / u_view.zw);
            sum += t.rgb * t.a;
        }
    }
    frag = vec4(sum / 16.0 * GAIN, 1.0);
}
#elif defined(BLUR)
void main() {
    vec3 sum = vec3(0.0);
    float weights = 0.0;
    for (int i = -10; i <= 10; i++) {
        float w = exp(-float(i * i) / 32.0);
        sum += texture(tex0, gl_FragCoord.xy / u_view.zw + u_cell.xy * float(i)).rgb * w;
        weights += w;
    }
    frag = vec4(sum / weights, 1.0);
}
#else
uniform sampler2D tex1; // the glow

void main() {
    // `renderer::Slice`: each side of the line shows what lies a little way back along it. u_cell.xy is the shift,
    // u_grid the line.
    vec2 at = gl_FragCoord.xy;
    if (u_cell.xy != vec2(0.0)) at -= dot(at, u_grid.xy) > u_grid.z ? u_cell.xy : -u_cell.xy;
    vec2 uv = at / u_view.zw;
    vec3 c = texture(tex0, uv).rgb;
    vec3 glow = texture(tex1, uv).rgb;
    // Held down where much glows at once, or a window or the moon on water would wash out; and laid
    // over only what is left to brighten.
    glow *= 0.6 / (1.0 + 1.5 * max(glow.r, max(glow.g, glow.b))) * (1.0 - 0.7 * c) * u_sky.w;
    // Dithered, or the faint skirt of a halo shows as rings.
    vec3 grain = glow == vec3(0.0) ? vec3(0.0) : vec3((bayer(gl_FragCoord.xy) - 0.5) / 255.0);
    vec3 lit = c + glow;
    // `renderer::Shade`: u_fx is how far it reaches in from each edge, u_cell.z how dark.
    if (u_cell.z > 0.0) {
        vec2 p = gl_FragCoord.xy / u_view.zw;
        vec4 from = vec4(p, 1.0 - p);
        vec4 k = 1.0 - smoothstep(u_fx * 0.5, max(u_fx, vec4(1e-4)), from);
        k *= step(1e-4, u_fx);
        lit *= 1.0 - u_cell.z * max(max(k.x, k.y), max(k.z, k.w));
        // Dithered too: a wide fall of dark shows its steps.
        grain = vec3((bayer(gl_FragCoord.xy) - 0.5) / 255.0);
    }
    frag = vec4(lit + grain, 1.0);
}
#endif
