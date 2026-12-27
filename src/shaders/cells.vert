in vec2 corner;

void main() {
    gl_Position = vec4(corner.x * 4.0, corner.y * 4.0 - 1.0, 0.0, 1.0);
}
