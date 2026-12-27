/* The C interface of glyphlight. Generated from src/ffi.rs: do not edit. See docs/C_API.md. */

#ifndef GLYPHLIGHT_H
#define GLYPHLIGHT_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#define GLY_NO_BODY UINT64_MAX
#define GLY_SAMPLE_RATE 44100

// Picks the row of characters a surface is drawn with. Rows live in `renderer::RAMPS`.
enum GlyMaterial
#if defined(__cplusplus) || __STDC_VERSION__ >= 202311L
  : uint32_t
#endif // defined(__cplusplus) || __STDC_VERSION__ >= 202311L
 {
  GLY_MATERIAL_STONE,
  GLY_MATERIAL_WOOD,
  GLY_MATERIAL_WATER,
  GLY_MATERIAL_GROUND,
  GLY_MATERIAL_CLOTH,
  GLY_MATERIAL_FLESH,
  // Ignores all lighting, and has a halo round it.
  GLY_MATERIAL_GLOW,
  // Pale of itself as `Glow` is, with no halo.
  GLY_MATERIAL_BONE,
};
#ifndef __cplusplus
#if __STDC_VERSION__ >= 202311L
typedef enum GlyMaterial GlyMaterial;
#else
typedef uint32_t GlyMaterial;
#endif // __STDC_VERSION__ >= 202311L
#endif // __cplusplus

// Order is the order of the faces in the atlas.
enum GlyFace
#if defined(__cplusplus) || __STDC_VERSION__ >= 202311L
  : uint32_t
#endif // defined(__cplusplus) || __STDC_VERSION__ >= 202311L
 {
  GLY_FACE_MONO,
  GLY_FACE_TITLE,
  GLY_FACE_TYPED,
  GLY_FACE_HAND,
};
#ifndef __cplusplus
#if __STDC_VERSION__ >= 202311L
typedef enum GlyFace GlyFace;
#else
typedef uint32_t GlyFace;
#endif // __STDC_VERSION__ >= 202311L
#endif // __cplusplus

// These keycode values are based off of X11's `keysymdef.h`.
// Missing keycodes from that list are given the prefix 0x01.
enum GlyKey
#if defined(__cplusplus) || __STDC_VERSION__ >= 202311L
  : uint16_t
#endif // defined(__cplusplus) || __STDC_VERSION__ >= 202311L
 {
  GLY_KEY_SPACE = 32,
  GLY_KEY_APOSTROPHE = 39,
  GLY_KEY_COMMA = 44,
  GLY_KEY_MINUS = 45,
  GLY_KEY_PERIOD = 46,
  GLY_KEY_SLASH = 47,
  GLY_KEY_KEY0 = 48,
  GLY_KEY_KEY1 = 49,
  GLY_KEY_KEY2 = 50,
  GLY_KEY_KEY3 = 51,
  GLY_KEY_KEY4 = 52,
  GLY_KEY_KEY5 = 53,
  GLY_KEY_KEY6 = 54,
  GLY_KEY_KEY7 = 55,
  GLY_KEY_KEY8 = 56,
  GLY_KEY_KEY9 = 57,
  GLY_KEY_SEMICOLON = 59,
  GLY_KEY_EQUAL = 61,
  GLY_KEY_A = 65,
  GLY_KEY_B = 66,
  GLY_KEY_C = 67,
  GLY_KEY_D = 68,
  GLY_KEY_E = 69,
  GLY_KEY_F = 70,
  GLY_KEY_G = 71,
  GLY_KEY_H = 72,
  GLY_KEY_I = 73,
  GLY_KEY_J = 74,
  GLY_KEY_K = 75,
  GLY_KEY_L = 76,
  GLY_KEY_M = 77,
  GLY_KEY_N = 78,
  GLY_KEY_O = 79,
  GLY_KEY_P = 80,
  GLY_KEY_Q = 81,
  GLY_KEY_R = 82,
  GLY_KEY_S = 83,
  GLY_KEY_T = 84,
  GLY_KEY_U = 85,
  GLY_KEY_V = 86,
  GLY_KEY_W = 87,
  GLY_KEY_X = 88,
  GLY_KEY_Y = 89,
  GLY_KEY_Z = 90,
  GLY_KEY_LEFT_BRACKET = 91,
  GLY_KEY_BACKSLASH = 92,
  GLY_KEY_RIGHT_BRACKET = 93,
  GLY_KEY_GRAVE_ACCENT = 96,
  GLY_KEY_WORLD1 = 256,
  GLY_KEY_WORLD2 = 257,
  GLY_KEY_ESCAPE = 65307,
  GLY_KEY_ENTER = 65293,
  GLY_KEY_TAB = 65289,
  GLY_KEY_BACKSPACE = 65288,
  GLY_KEY_INSERT = 65379,
  GLY_KEY_DELETE = 65535,
  GLY_KEY_RIGHT = 65363,
  GLY_KEY_LEFT = 65361,
  GLY_KEY_DOWN = 65364,
  GLY_KEY_UP = 65362,
  GLY_KEY_PAGE_UP = 65365,
  GLY_KEY_PAGE_DOWN = 65366,
  GLY_KEY_HOME = 65360,
  GLY_KEY_END = 65367,
  GLY_KEY_CAPS_LOCK = 65509,
  GLY_KEY_SCROLL_LOCK = 65300,
  GLY_KEY_NUM_LOCK = 65407,
  GLY_KEY_PRINT_SCREEN = 64797,
  GLY_KEY_PAUSE = 65299,
  GLY_KEY_F1 = 65470,
  GLY_KEY_F2 = 65471,
  GLY_KEY_F3 = 65472,
  GLY_KEY_F4 = 65473,
  GLY_KEY_F5 = 65474,
  GLY_KEY_F6 = 65475,
  GLY_KEY_F7 = 65476,
  GLY_KEY_F8 = 65477,
  GLY_KEY_F9 = 65478,
  GLY_KEY_F10 = 65479,
  GLY_KEY_F11 = 65480,
  GLY_KEY_F12 = 65481,
  GLY_KEY_F13 = 65482,
  GLY_KEY_F14 = 65483,
  GLY_KEY_F15 = 65484,
  GLY_KEY_F16 = 65485,
  GLY_KEY_F17 = 65486,
  GLY_KEY_F18 = 65487,
  GLY_KEY_F19 = 65488,
  GLY_KEY_F20 = 65489,
  GLY_KEY_F21 = 65490,
  GLY_KEY_F22 = 65491,
  GLY_KEY_F23 = 65492,
  GLY_KEY_F24 = 65493,
  GLY_KEY_F25 = 65494,
  GLY_KEY_KP0 = 65456,
  GLY_KEY_KP1 = 65457,
  GLY_KEY_KP2 = 65458,
  GLY_KEY_KP3 = 65459,
  GLY_KEY_KP4 = 65460,
  GLY_KEY_KP5 = 65461,
  GLY_KEY_KP6 = 65462,
  GLY_KEY_KP7 = 65463,
  GLY_KEY_KP8 = 65464,
  GLY_KEY_KP9 = 65465,
  GLY_KEY_KP_DECIMAL = 65454,
  GLY_KEY_KP_DIVIDE = 65455,
  GLY_KEY_KP_MULTIPLY = 65450,
  GLY_KEY_KP_SUBTRACT = 65453,
  GLY_KEY_KP_ADD = 65451,
  GLY_KEY_KP_ENTER = 65421,
  GLY_KEY_KP_EQUAL = 65469,
  GLY_KEY_LEFT_SHIFT = 65505,
  GLY_KEY_LEFT_CONTROL = 65507,
  GLY_KEY_LEFT_ALT = 65513,
  GLY_KEY_LEFT_SUPER = 65515,
  GLY_KEY_RIGHT_SHIFT = 65506,
  GLY_KEY_RIGHT_CONTROL = 65508,
  GLY_KEY_RIGHT_ALT = 65514,
  GLY_KEY_RIGHT_SUPER = 65516,
  GLY_KEY_MENU = 65383,
  GLY_KEY_BACK = 65284,
  GLY_KEY_UNKNOWN = 511,
};
#ifndef __cplusplus
#if __STDC_VERSION__ >= 202311L
typedef enum GlyKey GlyKey;
#else
typedef uint16_t GlyKey;
#endif // __STDC_VERSION__ >= 202311L
#endif // __cplusplus

// The four batches rebuilt each frame, for `gly_layer`.
enum GlyLayer
#if defined(__cplusplus) || __STDC_VERSION__ >= 202311L
  : uint32_t
#endif // defined(__cplusplus) || __STDC_VERSION__ >= 202311L
 {
  // What moves, sampled from the player.
  GLY_LAYER_ACTORS,
  // What lies still, sampled from the world.
  GLY_LAYER_STILL,
  // Close-ups, drawn large over everything but the UI.
  GLY_LAYER_CLOSE,
  // Text and glyphs in window pixels, y up.
  GLY_LAYER_UI,
};
#ifndef __cplusplus
#if __STDC_VERSION__ >= 202311L
typedef enum GlyLayer GlyLayer;
#else
typedef uint32_t GlyLayer;
#endif // __STDC_VERSION__ >= 202311L
#endif // __cplusplus

// The bits of `GlyInput`'s buttons.
enum GlyButton
#if defined(__cplusplus) || __STDC_VERSION__ >= 202311L
  : uint32_t
#endif // defined(__cplusplus) || __STDC_VERSION__ >= 202311L
 {
  GLY_BUTTON_LEFT = 1,
  GLY_BUTTON_RIGHT = 2,
  GLY_BUTTON_MIDDLE = 4,
};
#ifndef __cplusplus
#if __STDC_VERSION__ >= 202311L
typedef enum GlyButton GlyButton;
#else
typedef uint32_t GlyButton;
#endif // __STDC_VERSION__ >= 202311L
#endif // __cplusplus

// The kinds of `GlyBodyDef`.
enum GlyBody
#if defined(__cplusplus) || __STDC_VERSION__ >= 202311L
  : uint32_t
#endif // defined(__cplusplus) || __STDC_VERSION__ >= 202311L
 {
  // Never moves by itself.
  GLY_BODY_FIXED,
  // Falls, and is pushed about.
  GLY_BODY_DYNAMIC,
  // Goes only where it is sent.
  GLY_BODY_KINEMATIC,
};
#ifndef __cplusplus
#if __STDC_VERSION__ >= 202311L
typedef enum GlyBody GlyBody;
#else
typedef uint32_t GlyBody;
#endif // __STDC_VERSION__ >= 202311L
#endif // __cplusplus

// The shapes of `GlyBodyDef`, and what of `size` each reads.
enum GlyShape
#if defined(__cplusplus) || __STDC_VERSION__ >= 202311L
  : uint32_t
#endif // defined(__cplusplus) || __STDC_VERSION__ >= 202311L
 {
  // `x` is the radius.
  GLY_SHAPE_BALL,
  // Half extents.
  GLY_SHAPE_BLOCK,
  // Upright: `x` is the radius, `z` half the straight part's height.
  GLY_SHAPE_CAPSULE,
};
#ifndef __cplusplus
#if __STDC_VERSION__ >= 202311L
typedef enum GlyShape GlyShape;
#else
typedef uint32_t GlyShape;
#endif // __STDC_VERSION__ >= 202311L
#endif // __cplusplus

// What the caller's function is given each frame.
typedef struct GlyApp GlyApp;

typedef struct GlyBatch GlyBatch;

// Sound samples, shared with the mixer while it plays them.
typedef struct GlySound GlySound;

// Hair, a mane or a tail: locks that hang, swing and blow about, each drawn as a few strands. One belongs to one head,
// and is kept from frame to frame.
typedef struct GlyHair GlyHair;

typedef struct GlyPhysics GlyPhysics;

// What window `gly_run` opens.
typedef struct GlyConfig {
  // NUL terminated, copied. NULL means "glyphlight".
  const char *title;
  int32_t width;
  int32_t height;
  bool fullscreen;
  // A window that is not resizable keeps the size asked for.
  bool resizable;
} GlyConfig;

// A point, direction or colour (red, green, blue from 0).
typedef struct GlyVec3 {
  float x;
  float y;
  float z;
} GlyVec3;

// What is to be seen this frame. The callback finds it filled with a plain view of the origin.
typedef struct GlyScene {
  // The point in the middle of the window.
  struct GlyVec3 camera_target;
  // 1 is usual, 2 twice as close. Must be within 0.01 to 100.
  float zoom;
  float time;
  // Figures keep their letters as this point moves.
  struct GlyVec3 player;
  struct GlyVec3 lantern;
  // 0 puts the lantern out.
  float lantern_radius;
  float moonlight;
  // 0 to 1: red ambient light.
  float dread;
  // 0 to 1: greys the picture.
  float memory;
  // Opens the view through scenery in front of the player. 0 is off, 1 usual.
  float cut_away;
  // Change it when the whole picture changes, so that old light is dropped.
  uint32_t cut;
} GlyScene;

// Called once a frame: read input, fill layers, write the scene. Must not throw or longjmp.
typedef void (*GlyFrameFn)(struct GlyApp *app, void *user, struct GlyScene *scene);

// Two numbers.
typedef struct GlyVec2 {
  float x;
  float y;
} GlyVec2;

// The gamepad. All zero without one, and always outside Linux.
typedef struct GlyPad {
  // -1 to 1, y up.
  struct GlyVec2 stick;
  bool south;
  bool east;
  bool west;
  bool north;
  bool right_shoulder;
  bool start;
} GlyPad;

// What `gly_input` tells about the current frame.
typedef struct GlyInput {
  // Frames before this one.
  uint64_t frame;
  // Seconds since the last frame, at most 0.05.
  float dt;
  // Sum of every `dt`.
  float time;
  // Window size in pixels.
  float width;
  float height;
  // Window pixels, y up.
  struct GlyVec2 mouse;
  // How far the wheel turned since the last frame.
  struct GlyVec2 wheel;
  // `GlyButton` bits.
  uint32_t buttons_down;
  // Those that went down since the last frame.
  uint32_t buttons_pressed;
  struct GlyPad pad;
  // The window is closing: this is the last call, so save now.
  bool closing;
} GlyInput;

// One square of the static world. The batch is only read.
typedef struct GlyChunk {
  struct GlyVec2 centre;
  const struct GlyBatch *batch;
} GlyChunk;

// Switches over how frames look.
typedef struct GlyLook {
  float bloom;
  float fog;
  bool antialias;
  bool boughs;
  struct GlyVec3 lamp_tint;
  struct GlyVec3 sky_tint;
} GlyLook;

// One corner of a mesh. `material` is a `GlyMaterial`.
typedef struct GlyVertex {
  struct GlyVec3 position;
  // Any length above zero.
  struct GlyVec3 normal;
  struct GlyVec3 color;
  uint32_t material;
} GlyVertex;

// One point along a tube.
typedef struct GlyRing {
  struct GlyVec3 centre;
  float radius;
} GlyRing;

// A coat for `gly_batch_fur`. Start from `gly_fur_default`.
typedef struct GlyFur {
  // 0 to 100, as is `thick`, the width of a tuft at its root.
  float length;
  float thick;
  // Tufts to a square unit.
  float density;
  // The way it is combed. No length stands on end, 1 leans over halfway, more lies flatter.
  struct GlyVec3 lie;
  // 0 is brushed, 1 sticks out every way.
  float unkempt;
  // What the colour beneath is multiplied by at the root, and at the tip.
  struct GlyVec3 root;
  struct GlyVec3 tip;
  // How far the wind carries the tips, in lengths of the fur. It comes in waves as `time` passes.
  struct GlyVec3 wind;
  float time;
} GlyFur;

// Where a lock of hair grows, from the middle of the head, and the way it grows there, of any length above zero.
typedef struct GlyRoot {
  struct GlyVec3 position;
  struct GlyVec3 out;
} GlyRoot;

// How hair looks and hangs. Start from `gly_hair_style_default`.
typedef struct GlyHairStyle {
  // 0 falls limp from its roots, 1 keeps its shape.
  float stiffness;
  // 0 is straight, 1 is ringlets.
  float curl;
  // Width of a strand at its root, 0 to 100, and how far the strands of a lock stand from one another there.
  float thick;
  float spread;
  // Strands to a lock, 1 to 64.
  uint32_t strands;
} GlyHairStyle;

// A rotation. All zeros is not one; no rotation is w = 1.
typedef struct GlyQuat {
  float x;
  float y;
  float z;
  float w;
} GlyQuat;

// Something hair keeps out of.
typedef struct GlyBall {
  struct GlyVec3 centre;
  float radius;
} GlyBall;

// A body to be added. Start from `gly_body_def_default`.
typedef struct GlyBodyDef {
  // A `GlyBody`.
  uint32_t kind;
  // A `GlyShape`.
  uint32_t shape;
  // Read as the shape says. What is read must be 0.001 to 10000.
  struct GlyVec3 size;
  struct GlyVec3 position;
  struct GlyQuat rotation;
  // 0 to 1000000.
  float density;
  float friction;
  float restitution;
} GlyBodyDef;

// Where a ray met a body.
typedef struct GlyHit {
  uint64_t body;
  float distance;
  struct GlyVec3 normal;
} GlyHit;

// A sheet of cloth to be added. Start from `gly_cloth_def_default`. Its points are named by column, counted along
// `across` from `corner`, and row, counted along `down`.
typedef struct GlyClothDef {
  // Where point (0, 0) is.
  struct GlyVec3 corner;
  // The whole edges from there, each at most 100 long and not parallel.
  struct GlyVec3 across;
  struct GlyVec3 down;
  // 2 to 32 points each way, at least 0.02 apart. 16 is a good number: more costs more and stretches more.
  uint32_t cols;
  uint32_t rows;
  // Weight of one square unit, 0.01 to 1000.
  float weight;
  // How hard it is to bend, in hertz, 0 to 60: 0 is silk.
  float stiffness;
  // 0 to 1000000.
  float friction;
} GlyClothDef;

// Two bodies began or stopped touching.
typedef struct GlyContact {
  uint64_t a;
  uint64_t b;
  bool started;
} GlyContact;

#ifdef __cplusplus
extern "C" {
#endif // __cplusplus

// Opens the window and calls `frame` once a frame until it is closed, then returns true. A program can do this only
// once. `user` is passed back untouched. False if the input is refused or a window was opened before.
bool gly_run(const struct GlyConfig *config,
             GlyFrameFn frame,
             void *user);

// Closes the window once this frame is drawn. The callback is then called once more, with `closing` set.
bool gly_quit(struct GlyApp *app);

// Writes this frame's clock, window, mouse and gamepad to `out`. False, and `out` untouched, on null.
bool gly_input(struct GlyApp *app,
               struct GlyInput *out);

// Whether the key (a `GlyKey`) is held. False for an unknown key or a null app.
bool gly_key_down(struct GlyApp *app, uint32_t key);

// Whether the key went down since the last frame. A repeating key does not count.
bool gly_key_pressed(struct GlyApp *app, uint32_t key);

// Writes this frame to `path` (UTF-8, copied) as a PPM picture, once it is drawn. A file that cannot be written is
// reported on stderr then. False on null or bad UTF-8.
bool gly_save_frame(struct GlyApp *app,
                    const char *path);

// Uploads the static world in place of the last: `n` chunks, each a batch and its centre. All is copied. Slow, as
// the moonlight is traced here. No chunks at all empties the world. False, and nothing changed, on bad input.
bool gly_load_world(struct GlyApp *app,
                    const struct GlyChunk *chunks,
                    size_t n);

// One of the four batches rebuilt each frame (a `GlyLayer`), empty as the frame begins. Borrowed: good only inside
// this callback, never to be freed. NULL on bad input.
struct GlyBatch *gly_layer(struct GlyApp *app,
                           uint32_t which);

// The look a window starts with.
struct GlyLook gly_look_default(void);

// Sets how frames look from now on. False, and nothing changed, on bad input.
bool gly_set_look(struct GlyApp *app, const struct GlyLook *settings);

// Sets the size of the characters that the world and the figures are written in from now on: 1 is usual,
// smaller is finer, from 0.5 to 2. Loose glyphs and words keep their own size. False, and nothing changed,
// on bad input.
bool gly_set_grain(struct GlyApp *app,
                   float size);

// Sets the size of the static world's characters beside `gly_set_grain` from now on, from 0.5 to 2: above 1,
// broad surfaces are written larger than figures and fine things. False, and nothing changed, on bad input.
bool gly_set_world_grain(struct GlyApp *app,
                         float size);

// Sets how much of each cell's own shaded colour lies behind its letter from now on, from 0, the usual, to 1.
// False, and nothing changed, on bad input.
bool gly_set_wash(struct GlyApp *app,
                  float amount);

// Sets the width of the strokes of the loose glyphs that bend in the wind from now on, from 0.25 to 1, the
// usual. False, and nothing changed, on bad input.
bool gly_set_stroke(struct GlyApp *app,
                    float width);

// Cuts the finished picture from now on along the line through (`x`, `y`), in window pixels with y up, at `angle`
// radians anticlockwise from rightwards: its two sides slide `apart` window pixels past one another, and the words
// of the UI layer stay whole. `apart` 0 is no cut, as at the start. False, and nothing changed, on bad input.
bool gly_set_slice(struct GlyApp *app,
                   float x,
                   float y,
                   float angle,
                   float apart);

// Turns the view from now on, `radians` about the vertical; 0 is usual. The world, its moon and its traced maps
// stay where they are. False, and nothing changed, on bad input.
bool gly_set_turn(struct GlyApp *app,
                  float radians);

// How much of chunk `chunk` of the last `gly_load_world` is drawn: 1 all of it (as loaded), 0 none. Light is still
// traced from the whole world. An index out of range does nothing. False, and nothing changed, on bad input.
bool gly_fade(struct GlyApp *app,
              size_t chunk,
              float shown);

// Where in the window (pixels, y up) `point` of the world falls as `scene` sees it. False on bad input.
bool gly_project(struct GlyApp *app,
                 const struct GlyScene *scene,
                 struct GlyVec3 point,
                 struct GlyVec2 *out);

// A new empty batch, the caller's until `gly_batch_free`.
struct GlyBatch *gly_batch_new(void);

// Frees a batch of `gly_batch_new`. NULL does nothing; a layer is refused.
void gly_batch_free(struct GlyBatch *batch);

// Empties a batch. False on null.
bool gly_batch_clear(struct GlyBatch *batch);

// Solids added to the batch from now on are written with the small characters of figures, or no longer. It only
// matters in the static world. `gly_batch_clear` turns it off. False on null.
bool gly_batch_set_fine(struct GlyBatch *batch,
                        bool fine);

// Adds a copy of all of `other` to `batch`. False on null, or if both are one batch.
bool gly_batch_append(struct GlyBatch *batch, const struct GlyBatch *other);

// Adds triangles. `indices` count into `vertices`, three to a triangle. All is copied. False, and nothing added, on
// bad input.
bool gly_batch_mesh(struct GlyBatch *batch,
                    const struct GlyVertex *vertices,
                    size_t vertex_count,
                    const uint32_t *indices,
                    size_t index_count);

// Adds a closed tube through `n` rings, at least 2. Neighbouring centres, and those one apart, must differ. False,
// and nothing added, on bad input.
bool gly_batch_tube(struct GlyBatch *batch,
                    const struct GlyRing *rings,
                    size_t n,
                    struct GlyVec3 color,
                    uint32_t material_id);

// Adds an ellipsoid with radii of 0.0001 or more; `rough` roughens its surface, 0 is smooth. False on bad input.
bool gly_batch_blob(struct GlyBatch *batch,
                    struct GlyVec3 centre,
                    struct GlyVec3 radii,
                    float rough,
                    struct GlyVec3 color,
                    uint32_t material_id);

// Adds a box of half extents `half`, turned `yaw` radians about the vertical. False on bad input.
bool gly_batch_block(struct GlyBatch *batch,
                     struct GlyVec3 centre,
                     struct GlyVec3 half,
                     float yaw,
                     struct GlyVec3 color,
                     uint32_t material_id);

// Adds one loose character (32 to 127, 127 a filled cell) `size` high. In the UI layer `position` and `size` are
// window pixels. `sway` is how far wind bends it; negative makes it give its own light, and -2 or less also
// keeps it from being cut away round the player. False on bad input.
bool gly_batch_glyph(struct GlyBatch *batch,
                     struct GlyVec3 position,
                     uint32_t ch,
                     float size,
                     float angle,
                     float sway,
                     struct GlyVec3 color);

// Adds a character floating on water, which only the static world draws. `moon` is how far it lies from the moon's
// image, `run` its drift speed towards `flow` (radians), `shine` how brightly it mirrors. False on bad input.
bool gly_batch_water_tile(struct GlyBatch *batch,
                          struct GlyVec3 position,
                          uint32_t ch,
                          float size,
                          struct GlyVec2 moon,
                          float run,
                          float flow,
                          float shine);

// Writes NUL terminated text for the UI layer, `size` pixels high, the bottom left of its first letter at
// `position`. Bytes other than printable ASCII show as '?'; there are no line breaks. False on bad input.
bool gly_batch_text(struct GlyBatch *batch,
                    struct GlyVec2 position,
                    uint32_t face_id,
                    float size,
                    struct GlyVec3 color,
                    const char *string);

// Writes a face in another font: the `n` bytes of a TrueType or OpenType file, copied. Call it before `gly_run` and
// before any text is measured. Characters the font lacks keep the engine's own. False if it is refused.
bool gly_set_font(uint32_t face_id,
                  const uint8_t *bytes,
                  size_t n);

// The width of `string` as `gly_batch_text` would write it. 0 on bad input.
float gly_text_width(uint32_t face_id, float size, const char *string);

// How many indices a batch holds: where the next solid begins, for `gly_batch_fur`. 0 on null.
size_t gly_batch_index_count(const struct GlyBatch *batch);

// A short, tidy coat that hangs down.
struct GlyFur gly_fur_default(void);

// Grows fur on every triangle from the index `from` on: ask `gly_batch_index_count` before adding what is to be furry.
// It takes the colours of what it grows on. False, and nothing added, on bad input or above 200000 tufts.
bool gly_batch_fur(struct GlyBatch *batch,
                   size_t from,
                   const struct GlyFur *fur);

// Writes up to `n` roots for a head shaped like an ellipsoid of `radii`, whose face looks along `face`, combed back from
// it. Gives how many it wrote, or 0 on bad input.
size_t gly_scalp(struct GlyVec3 radii,
                 struct GlyVec3 face,
                 struct GlyRoot *roots,
                 size_t n);

// Hair of `length`, 0.01 to 100, with a lock to each of `n` roots, 1 to 4096. The caller's until `gly_hair_free`. NULL on
// bad input.
struct GlyHair *gly_hair_new(const struct GlyRoot *roots,
                             size_t n,
                             float length);

// Frees hair. NULL does nothing.
void gly_hair_free(struct GlyHair *hair);

// What new hair has: straight and rather limp.
struct GlyHairStyle gly_hair_style_default(void);

// Changes how hair looks and hangs. False, and nothing changed, on bad input.
bool gly_hair_set_style(struct GlyHair *hair, const struct GlyHairStyle *style);

// Lets `dt` seconds pass, with the head now at `position` and turned by `rotation`. The hair stays out of the `n` `balls`:
// give it the head itself and the shoulders. A jump farther than its own length puts it down there at rest. The wind is
// at most 50. False on bad input.
bool gly_hair_step(struct GlyHair *hair,
                   float dt,
                   struct GlyVec3 position,
                   struct GlyQuat rotation,
                   struct GlyVec3 wind,
                   const struct GlyBall *balls,
                   size_t n);

// Models hair as of the last step, in colours from `root` to `tip`. Before the first step there is none. False, and nothing
// added, on bad input.
bool gly_hair_draw(const struct GlyHair *hair,
                   struct GlyBatch *batch,
                   struct GlyVec3 root,
                   struct GlyVec3 tip,
                   uint32_t material_id);

// A sound of `n` mono samples, 44100 to the second, copied. The caller's until `gly_sound_free`. NULL on bad input.
struct GlySound *gly_sound_new(const float *samples,
                               size_t n);

// Frees a sound. It plays on if it is playing. NULL does nothing; never free one twice.
void gly_sound_free(struct GlySound *sound);

// Opens the sound device with `n` looping sounds, silent until `gly_loop` raises them. Opening again replaces all
// that. Without a device all sound calls still succeed and nothing is heard. False on bad input.
bool gly_audio_open(struct GlyApp *app,
                    const struct GlySound *const *loops,
                    size_t n);

// Plays a sound once. `pan` is -1 (left) to 1. False on bad input or before `gly_audio_open`.
bool gly_play(struct GlyApp *app, const struct GlySound *sound, float gain, float pan);

// Sets the loudness and place of loop `slot`, its position in the array given to `gly_audio_open`. A slot that is
// not there is ignored. False on bad input or before `gly_audio_open`.
bool gly_loop(struct GlyApp *app,
              uint32_t slot,
              float gain,
              float pan);

// Sets the loudness of everything. False on bad input or before `gly_audio_open`.
bool gly_volume(struct GlyApp *app, float gain);

// A new world of bodies with z up, the caller's until `gly_physics_free`. NULL on bad input.
struct GlyPhysics *gly_physics_new(struct GlyVec3 gravity);

// Frees a physics world and its bodies. NULL does nothing; never free one twice.
void gly_physics_free(struct GlyPhysics *physics);

// Lets `dt` seconds pass, in steps of 1/60; the rest is kept. At most 0.25 is caught up. False on bad input.
bool gly_physics_step(struct GlyPhysics *physics,
                      float dt);

// A dynamic ball of radius 0.5 at the origin.
struct GlyBodyDef gly_body_def_default(void);

// Adds a body and gives its id. `GLY_NO_BODY` on bad input.
uint64_t gly_body_add(struct GlyPhysics *physics, const struct GlyBodyDef *def);

// Adds a fixed body shaped like the solids of `batch`, which is copied; water and pure black are left out.
// `GLY_NO_BODY` on null or if no triangle is left.
uint64_t gly_body_add_mesh(struct GlyPhysics *physics,
                           const struct GlyBatch *batch);

// Takes a body out. False if there is none, as with all `gly_body_*`.
bool gly_body_remove(struct GlyPhysics *physics, uint64_t body);

// Writes where a body is and how it is turned. False, and both untouched, if there is none.
bool gly_body_transform(const struct GlyPhysics *physics,
                        uint64_t body,
                        struct GlyVec3 *position,
                        struct GlyQuat *rotation);

// Puts a body somewhere at once, pushing nothing on the way. False on bad input.
bool gly_body_set_transform(struct GlyPhysics *physics,
                            uint64_t body,
                            struct GlyVec3 position,
                            struct GlyQuat rotation);

// Writes a body's velocity. False if there is no such body.
bool gly_body_velocity(const struct GlyPhysics *physics, uint64_t body, struct GlyVec3 *out);

// Sets a body's velocity. False on bad input.
bool gly_body_set_velocity(struct GlyPhysics *physics, uint64_t body, struct GlyVec3 velocity);

// Strikes a dynamic body. False on bad input.
bool gly_body_impulse(struct GlyPhysics *physics, uint64_t body, struct GlyVec3 impulse);

// Sends a kinematic body to `position`, where the next step takes it. False for any other kind, or bad input.
bool gly_body_move(struct GlyPhysics *physics,
                   uint64_t body,
                   struct GlyVec3 position);

// Walks a kinematic body `by`, sliding along what it cannot pass and shoving what it can. `grounded`, if not NULL,
// is told whether it stands on something. It climbs no steps; put gravity into `by`. It sees the world as of the
// last step. False for any other kind of body, or bad input.
bool gly_character_move(struct GlyPhysics *physics,
                        uint64_t body,
                        struct GlyVec3 by,
                        float dt,
                        bool *grounded);

// Finds the first body along `direction` within `max`, as of the last step. False if there is none (silently), or
// on bad input.
bool gly_ray_cast(const struct GlyPhysics *physics,
                  struct GlyVec3 origin,
                  struct GlyVec3 direction,
                  float max,
                  struct GlyHit *out);

// A square of cloth of side 1 at the origin, hanging from its first row, with 16 by 16 points.
struct GlyClothDef gly_cloth_def_default(void);

// Adds a cloth and gives its id, a body id: `gly_body_remove`, `gly_body_transform` (its middle), rays and contacts
// know it; the setters of bodies refuse it. `GLY_NO_BODY` on bad input.
uint64_t gly_cloth_add(struct GlyPhysics *physics,
                       const struct GlyClothDef *def);

// Holds a point where it is: to the body `to`, which carries it along, or in the air if `to` is `GLY_NO_BODY`. False
// on bad input, as with all `gly_cloth_*`.
bool gly_cloth_hold(struct GlyPhysics *physics,
                    uint64_t cloth,
                    uint32_t col,
                    uint32_t row,
                    uint64_t to);

// Moves a point held in the air to `position`, where the next step takes it. False for any other point.
bool gly_cloth_move_hold(struct GlyPhysics *physics,
                         uint64_t cloth,
                         uint32_t col,
                         uint32_t row,
                         struct GlyVec3 position);

// Lets a point go. True also if nothing held it.
bool gly_cloth_release(struct GlyPhysics *physics, uint64_t cloth, uint32_t col, uint32_t row);

// Writes where a point of a cloth is.
bool gly_cloth_point(const struct GlyPhysics *physics,
                     uint64_t cloth,
                     uint32_t col,
                     uint32_t row,
                     struct GlyVec3 *out);

// Models a cloth into `batch` as it now is, both of its sides.
bool gly_cloth_draw(const struct GlyPhysics *physics,
                    uint64_t cloth,
                    struct GlyBatch *batch,
                    struct GlyVec3 color,
                    uint32_t material_id);

// Sets the velocity of the air, at most 50 long, which blows cloth about and nothing else. Vary it to make cloth
// flutter. False on bad input.
bool gly_physics_wind(struct GlyPhysics *physics,
                      struct GlyVec3 wind);

// Takes the oldest contact not yet read. False when there is none (silently), or on null. 1024 are kept.
bool gly_next_contact(struct GlyPhysics *physics,
                      struct GlyContact *out);

#ifdef __cplusplus
}  // extern "C"
#endif  // __cplusplus

#endif  /* GLYPHLIGHT_H */
