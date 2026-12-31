/* The C interface of glyphlight. Generated from src/ffi.rs: do not edit. See docs/C_API.md. */

#ifndef GLYPHLIGHT_H
#define GLYPHLIGHT_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#define GLY_NO_BODY UINT64_MAX
#define GLY_NO_JOINT UINT64_MAX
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
  // Lets lamp light through, dimly, and glows on its far side by what is behind it.
  GLY_MATERIAL_PAPER,
  // Seen through, and lets every light through in its own colour, darker where that is dark.
  GLY_MATERIAL_GLASS,
  // Mirrors the lantern and the lamps in its own colour: blades, armour, buckles.
  GLY_MATERIAL_METAL,
  // Hard and slippery to look at: it mirrors them white, and the sky a little.
  GLY_MATERIAL_ICE,
};
#ifndef __cplusplus
#if __STDC_VERSION__ >= 202311L
typedef enum GlyMaterial GlyMaterial;
#else
typedef uint32_t GlyMaterial;
#endif // __STDC_VERSION__ >= 202311L
#endif // __cplusplus

// What `Batch::plant` plants.
enum GlyPlant
#if defined(__cplusplus) || __STDC_VERSION__ >= 202311L
  : uint32_t
#endif // defined(__cplusplus) || __STDC_VERSION__ >= 202311L
 {
  // A round patch of grass; its size is the radius.
  GLY_PLANT_GRASS,
  // A round stand of reeds, some 1.5 high; its size is the radius.
  GLY_PLANT_REEDS,
  // A low bush; its size is the height.
  GLY_PLANT_BUSH,
  // Trunk and boughs of wood, twigs and leaves; its size is the height.
  GLY_PLANT_TREE,
};
#ifndef __cplusplus
#if __STDC_VERSION__ >= 202311L
typedef enum GlyPlant GlyPlant;
#else
typedef uint32_t GlyPlant;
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

// The kinds of `GlyJoint`.
enum GlyJointKind
#if defined(__cplusplus) || __STDC_VERSION__ >= 202311L
  : uint32_t
#endif // defined(__cplusplus) || __STDC_VERSION__ >= 202311L
 {
  // Not at all.
  GLY_JOINT_KIND_FIXED,
  // Turn any way about the point.
  GLY_JOINT_KIND_BALL,
  // Turn about the axis through the point: doors, wheels.
  GLY_JOINT_KIND_HINGE,
  // Slide along the axis without turning: lifts, drawers.
  GLY_JOINT_KIND_SLIDER,
};
#ifndef __cplusplus
#if __STDC_VERSION__ >= 202311L
typedef enum GlyJointKind GlyJointKind;
#else
typedef uint32_t GlyJointKind;
#endif // __STDC_VERSION__ >= 202311L
#endif // __cplusplus

// The kinds of `gly_emitter_preset`, and what of `size` each reads.
enum GlyEmitterKind
#if defined(__cplusplus) || __STDC_VERSION__ >= 202311L
  : uint32_t
#endif // defined(__cplusplus) || __STDC_VERSION__ >= 202311L
 {
  // Flames that light what is round them. `x` is the radius of the hearth.
  GLY_EMITTER_KIND_FIRE,
  // Smoke that throws a soft shadow. `x` is the radius of the opening.
  GLY_EMITTER_KIND_SMOKE,
  // Sparks that fall and hop. `x` is the radius they start in.
  GLY_EMITTER_KIND_SPARKS,
  // Motes in the air. Half the size of the room.
  GLY_EMITTER_KIND_DUST,
  // Leaves that fall and lie. Half the size of the crown.
  GLY_EMITTER_KIND_LEAVES,
};
#ifndef __cplusplus
#if __STDC_VERSION__ >= 202311L
typedef enum GlyEmitterKind GlyEmitterKind;
#else
typedef uint32_t GlyEmitterKind;
#endif // __STDC_VERSION__ >= 202311L
#endif // __cplusplus

// The shapes of `GlyEmitterDef`, and what of `extent` each reads.
enum GlyEmitterShape
#if defined(__cplusplus) || __STDC_VERSION__ >= 202311L
  : uint32_t
#endif // defined(__cplusplus) || __STDC_VERSION__ >= 202311L
 {
  GLY_EMITTER_SHAPE_POINT,
  // `x` is the radius.
  GLY_EMITTER_SHAPE_ROUND,
  // Half its size.
  GLY_EMITTER_SHAPE_ROOM,
  // The way from `position` to its other end.
  GLY_EMITTER_SHAPE_LINE,
};
#ifndef __cplusplus
#if __STDC_VERSION__ >= 202311L
typedef enum GlyEmitterShape GlyEmitterShape;
#else
typedef uint32_t GlyEmitterShape;
#endif // __STDC_VERSION__ >= 202311L
#endif // __cplusplus

// What becomes of a particle that meets something.
enum GlyMeets
#if defined(__cplusplus) || __STDC_VERSION__ >= 202311L
  : uint32_t
#endif // defined(__cplusplus) || __STDC_VERSION__ >= 202311L
 {
  GLY_MEETS_NOTHING,
  GLY_MEETS_DIES,
  GLY_MEETS_LIES,
  // It keeps the share `bounce` of its speed.
  GLY_MEETS_BOUNCES,
};
#ifndef __cplusplus
#if __STDC_VERSION__ >= 202311L
typedef enum GlyMeets GlyMeets;
#else
typedef uint32_t GlyMeets;
#endif // __STDC_VERSION__ >= 202311L
#endif // __cplusplus

// How `gly_net_send` sends.
enum GlySend
#if defined(__cplusplus) || __STDC_VERSION__ >= 202311L
  : uint32_t
#endif // defined(__cplusplus) || __STDC_VERSION__ >= 202311L
 {
  // May be lost and arrive out of order, up to 1200 bytes: for what the next one replaces.
  GLY_SEND_ONCE,
  // Arrives, and in the order sent, up to a megabyte (1048576 bytes).
  GLY_SEND_SURELY,
};
#ifndef __cplusplus
#if __STDC_VERSION__ >= 202311L
typedef enum GlySend GlySend;
#else
typedef uint32_t GlySend;
#endif // __STDC_VERSION__ >= 202311L
#endif // __cplusplus

// The kinds of `GlyNetEvent`.
enum GlyNetKind
#if defined(__cplusplus) || __STDC_VERSION__ >= 202311L
  : uint32_t
#endif // defined(__cplusplus) || __STDC_VERSION__ >= 202311L
 {
  // To a host: `peer` came in, and `bytes` is its greeting. To a guest: the host let it in.
  GLY_NET_KIND_JOINED,
  // `peer` is gone, `why` says how. For a guest it is the end: free the net and join anew.
  GLY_NET_KIND_LEFT,
  // `peer` sent `bytes`.
  GLY_NET_KIND_MESSAGE,
};
#ifndef __cplusplus
#if __STDC_VERSION__ >= 202311L
typedef enum GlyNetKind GlyNetKind;
#else
typedef uint32_t GlyNetKind;
#endif // __STDC_VERSION__ >= 202311L
#endif // __cplusplus

// Why a peer is gone.
enum GlyNetWhy
#if defined(__cplusplus) || __STDC_VERSION__ >= 202311L
  : uint32_t
#endif // defined(__cplusplus) || __STDC_VERSION__ >= 202311L
 {
  // It left, or the host put this guest out or closed the game.
  GLY_NET_WHY_CLOSED,
  // Nothing was heard of it for ten seconds.
  GLY_NET_WHY_SILENT,
  // The host never answered: a wrong address, key or version, or no way through its router.
  GLY_NET_WHY_NO_ANSWER,
  // The host has all the guests it takes.
  GLY_NET_WHY_FULL,
  // It sent what is no part of the protocol, or too much is waiting for it.
  GLY_NET_WHY_BROKEN,
};
#ifndef __cplusplus
#if __STDC_VERSION__ >= 202311L
typedef enum GlyNetWhy GlyNetWhy;
#else
typedef uint32_t GlyNetWhy;
#endif // __STDC_VERSION__ >= 202311L
#endif // __cplusplus

// What `gly_saves_read` found.
enum GlySaveRead
#if defined(__cplusplus) || __STDC_VERSION__ >= 202311L
  : uint32_t
#endif // defined(__cplusplus) || __STDC_VERSION__ >= 202311L
 {
  // Bad input, or neither the save nor its backup can be used.
  GLY_SAVE_READ_REFUSED,
  // The slot was never written.
  GLY_SAVE_READ_NONE,
  // The newest save.
  GLY_SAVE_READ_NEWEST,
  // The backup, one save older: the newest could not be used.
  GLY_SAVE_READ_BACKUP,
};
#ifndef __cplusplus
#if __STDC_VERSION__ >= 202311L
typedef enum GlySaveRead GlySaveRead;
#else
typedef uint32_t GlySaveRead;
#endif // __STDC_VERSION__ >= 202311L
#endif // __cplusplus

// What `gly_grid_find` found.
enum GlyRoute
#if defined(__cplusplus) || __STDC_VERSION__ >= 202311L
  : uint32_t
#endif // defined(__cplusplus) || __STDC_VERSION__ >= 202311L
 {
  // Bad input: nothing was written.
  GLY_ROUTE_REFUSED,
  GLY_ROUTE_FOUND,
  // There is none: proof.
  GLY_ROUTE_NO_WAY,
  // The limit was reached: there may still be one.
  GLY_ROUTE_GAVE_UP,
};
#ifndef __cplusplus
#if __STDC_VERSION__ >= 202311L
typedef enum GlyRoute GlyRoute;
#else
typedef uint32_t GlyRoute;
#endif // __STDC_VERSION__ >= 202311L
#endif // __cplusplus

// How hair is gathered.
enum GlyTie
#if defined(__cplusplus) || __STDC_VERSION__ >= 202311L
  : uint32_t
#endif // defined(__cplusplus) || __STDC_VERSION__ >= 202311L
 {
  GLY_TIE_LOOSE,
  GLY_TIE_TAIL,
  GLY_TIE_BUN,
  GLY_TIE_BRAID,
};
#ifndef __cplusplus
#if __STDC_VERSION__ >= 202311L
typedef enum GlyTie GlyTie;
#else
typedef uint32_t GlyTie;
#endif // __STDC_VERSION__ >= 202311L
#endif // __cplusplus

// From the skin outward: each lies over all that come before it.
enum GlyWear
#if defined(__cplusplus) || __STDC_VERSION__ >= 202311L
  : uint32_t
#endif // defined(__cplusplus) || __STDC_VERSION__ >= 202311L
 {
  // Trunks.
  GLY_WEAR_UNDER,
  GLY_WEAR_TROUSERS,
  GLY_WEAR_SHORTS,
  GLY_WEAR_SHIRT,
  GLY_WEAR_DRESS,
  GLY_WEAR_SKIRT,
  // Straps over the shoulders.
  GLY_WEAR_SUSPENDERS,
  GLY_WEAR_BOOTS,
  GLY_WEAR_GLOVES,
  GLY_WEAR_VEST,
  GLY_WEAR_ARMOUR,
  // To the knee, with sleeves.
  GLY_WEAR_COAT,
  // To the ankle, with sleeves.
  GLY_WEAR_ROBE,
  GLY_WEAR_BELT,
  // Down the back only. One that blows in the wind is a cloth of `physics`.
  GLY_WEAR_CLOAK,
  // With a brim.
  GLY_WEAR_HAT,
  GLY_WEAR_HELMET,
  GLY_WEAR_HOOD,
};
#ifndef __cplusplus
#if __STDC_VERSION__ >= 202311L
typedef enum GlyWear GlyWear;
#else
typedef uint32_t GlyWear;
#endif // __STDC_VERSION__ >= 202311L
#endif // __cplusplus

// How a hand is held, see `hand`.
enum GlyGrip
#if defined(__cplusplus) || __STDC_VERSION__ >= 202311L
  : uint32_t
#endif // defined(__cplusplus) || __STDC_VERSION__ >= 202311L
 {
  GLY_GRIP_OPEN,
  GLY_GRIP_RELAXED,
  GLY_GRIP_FIST,
  GLY_GRIP_HALF_FIST,
  // Round a handle.
  GLY_GRIP_HOLD,
  GLY_GRIP_PINCH,
  GLY_GRIP_POINT,
  GLY_GRIP_VICTORY,
  GLY_GRIP_CUP,
  // Flat, bent back at the wrist.
  GLY_GRIP_PUSH,
  GLY_GRIP_REACH,
  GLY_GRIP_CLAW,
};
#ifndef __cplusplus
#if __STDC_VERSION__ >= 202311L
typedef enum GlyGrip GlyGrip;
#else
typedef uint32_t GlyGrip;
#endif // __STDC_VERSION__ >= 202311L
#endif // __cplusplus

// What the caller's function is given each frame.
typedef struct GlyApp GlyApp;

typedef struct GlyBatch GlyBatch;

// Fur made of strands, or scales: planted once on a shape and kept, so that every strand stays where it grows however
// the shape is bent, and fur swings behind as it moves. One belongs to one body, or better one to each limb, each
// combed its own way. Unlike `Batch::fur`, `Fur::wind` and `Fur::time` are not used: `grow` is told both.
typedef struct GlyCoatState GlyCoatState;

typedef struct GlyEmitter GlyEmitter;

// A way for the camera through the world, by keys in rising time.
typedef struct GlyFlight GlyFlight;

// What a guest did and the host has not yet confirmed.
typedef struct GlyInputs GlyInputs;

// One end of a game over the network.
typedef struct GlyNet GlyNet;

// Where one game keeps its saves.
typedef struct GlySaves GlySaves;

// Sound samples, shared with the mixer while it plays them.
typedef struct GlySound GlySound;

// The ground a game has told of. Cells must be within -2^30 to 2^30.
typedef struct GlyGrid GlyGrid;

// Hair, a mane or a tail: locks that hang, swing and blow about, each drawn as a few strands. One belongs to one head,
// and is kept from frame to frame.
typedef struct GlyHair GlyHair;

typedef struct GlyPhysics GlyPhysics;

// One transform for each bone of a rig, in the rig's order.
typedef struct GlyPose GlyPose;

// A skeleton, the solids that hang on it and the clips that move it. Its figures are drawn into `Layers::actors`,
// where all figures together throw shadows only up to 200,000 triangles.
typedef struct GlyRig GlyRig;

// Smooths what someone else moves: news of it comes unevenly and is missed, so it is drawn a little in the past,
// between the two places known on either side.
typedef struct GlyTrack GlyTrack;

// Looks at a set of files every quarter of a second, on the thread that asks. A change is reported once the file has
// looked the same twice, so that it is no longer being written. A missing file is not reported until it is back.
//
// shortcut: a second save of the same length within the file system's time step (2 s on FAT) is missed; compare
// contents if that matters.
typedef struct GlyWatch GlyWatch;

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

// The gamepad. All zero without one.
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

// The great light of the sky, sun or moon. `moonlight` in `GlyScene` is its strength. The usual is `toward`
// (-0.76, 0.08, 0.64), `direct` and `open` 1, `face` 1 and `clouds` 0.
typedef struct GlySky {
  // The way to the light, in the world. Held well above the ground.
  struct GlyVec3 toward;
  // Multiplies what comes straight from it, which shadows take away.
  struct GlyVec3 direct;
  // Multiplies what comes from all round, which shadows keep.
  struct GlyVec3 open;
  // How much of its round image shows in water, 0 to 1.
  float face;
  // Shadows of clouds drifting over the land, 0 to 1.
  float clouds;
} GlySky;

// All zero is a still, dry night.
typedef struct GlyWeather {
  // How much is falling, 0 to 1.
  float rain;
  float snow;
  // How wet what lies under the sky is, 0 to 1.
  float wet;
  // How far snow lies on it, 0 to 1.
  float white;
  // The way the wind blows over the ground, its length the strength, at most 2.
  struct GlyVec2 wind;
} GlyWeather;

// What lies on the ground somewhere, for `gly_underfoot`. All but `open` are 0 to 1.
typedef struct GlyUnderfoot {
  // 1 under the open sky, else 0, and then all the rest is 0 too.
  uint32_t open;
  // How much rain and snow is falling here.
  float rain;
  float snow;
  // How wet the ground is.
  float wet;
  // How deep in a puddle this is: from 0.2 on a step splashes.
  float puddle;
  // How far snow covers it.
  float white;
} GlyUnderfoot;

// A light besides the lantern.
typedef struct GlyLamp {
  struct GlyVec3 at;
  // How far it reaches, 0 to 32. 0 is out.
  float radius;
  // What a surface right at it gets, each part 0 to 16: the lantern's is (2.3, 1.38, 0.6).
  struct GlyVec3 color;
} GlyLamp;

// One stage of a frame, as `gly_profile` gives it.
typedef struct GlyStage {
  // NUL-terminated, and there for good.
  const char *name;
  // 0 the main thread, 1 the tracing thread (times are per trace), 2 the graphics card.
  uint32_t part;
  // Smoothed milliseconds, -1 while never measured.
  float ms;
} GlyStage;

// What one switch of the look costs in milliseconds, as `gly_costs` gives it.
typedef struct GlyCost {
  // NUL-terminated, and there for good.
  const char *name;
  // The main thread's work, without the game and the wait for the light.
  float main;
  float trace;
  float gpu;
} GlyCost;

// One character of the cursor, see `gly_set_cursor`.
typedef struct GlyCursorGlyph {
  // Where its middle lies from the pointer, in window pixels, y up.
  struct GlyVec2 offset;
  // A character from 32 to 127.
  uint32_t ch;
  // Height in window pixels, 1 to 256.
  float size;
  // Radians anticlockwise.
  float angle;
  struct GlyVec3 color;
} GlyCursorGlyph;

// How the menus look, see `gly_ui_style`. All fields count.
typedef struct GlyUiStyle {
  // Height of a character in pixels where the window's shorter side is 720, 4 to 200. Starts at 22.
  float size;
  // The colours, each part 0 to 16. Starts at (0.9, 0.95, 0.85).
  struct GlyVec3 text;
  // The panel, and the inside of the focused text field. Starts at (0.03, 0.035, 0.05).
  struct GlyVec3 back;
  // Behind a widget. Starts at (0.09, 0.10, 0.13).
  struct GlyVec3 field;
  // Behind the focused one. Starts at (0.42, 0.27, 0.08).
  struct GlyVec3 focus;
  // Text of the focused one, and the caret. Starts at (1.0, 0.9, 0.6).
  struct GlyVec3 lit;
} GlyUiStyle;

// A rotation. All zeros is not one; no rotation is w = 1.
typedef struct GlyQuat {
  float x;
  float y;
  float z;
  float w;
} GlyQuat;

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

// A coat of strands or scales for `gly_coat_new`. Start from `gly_coat_default`.
typedef struct GlyCoat {
  // Its `wind` and `time` are not used: `gly_coat_grow` is told both.
  struct GlyFur fur;
  // How far the strands of a lock draw together at the tips, 0 to 1.
  float clump;
  // 0 is hair, 1 scales, `fur.length` long and `fur.thick` wide.
  uint32_t kind;
} GlyCoat;

// Where on an animal the coat is of its own kind, as at the ruff, the belly or the tail.
typedef struct GlyZone {
  // Its middle, on the shape at rest, and how far it reaches, 0.001 to 1000. It gives way to its neighbours little by
  // little.
  struct GlyVec3 centre;
  float reach;
  // The way it is combed there. No length stands on end, 1 leans over halfway, more lies flatter.
  struct GlyVec3 lie;
  // How long the hair is there, of the fur's length, 0 to 100.
  float length;
} GlyZone;

// Where a lock of hair grows, from the middle of the head, and the way it grows there, of any length above zero.
typedef struct GlyRoot {
  struct GlyVec3 position;
  struct GlyVec3 out;
} GlyRoot;

// A haircut, the same for a head of any size. Start from `gly_cut_default` or `gly_cut_named`.
typedef struct GlyCut {
  // How far it reaches from the crown, over the head and down, in heights of the head, 0 to 20. Of tied hair, how long
  // the tail or braid is. 0 is shaved.
  float length;
  // How far it comes down the forehead: 0 is combed back, 1 to the eyes.
  float fringe;
  // Where it is parted: -1 at one ear, 0 in the middle, 1 at the other. Anything above 1 is no parting: it falls every
  // way from the crown.
  float part;
  // How far it stands off the head, 0 to 1.
  float volume;
  // 0 is combed, 1 goes every way.
  float messy;
  // 0 is straight, 0.3 wavy, 1 ringlets.
  float curl;
  // A `GlyTie`.
  uint32_t tie;
  // Where it is tied, 0 at the nape to 1 on the crown.
  float knot;
  // How many tails, buns or braids, 1 to 12, spread from behind one ear to behind the other.
  uint32_t tails;
  // How far round to a side they sit: -1 at one ear, 0 behind, 1 at the other.
  float aside;
  // 1 if only the upper half is tied, and the rest hangs loose to the same length. Else 0.
  uint32_t half;
  // How long the sides and the back are, of `length`, 0 to 1. What is shorter than the rest is not tied, and 0 is
  // shaved.
  float sides;
  float back;
  // How far from the middle the top goes and the sides begin, 0 to 1 at the ears: 0.6 for an undercut, 0.2 for a
  // crest.
  float top;
  // 0 lies along the head, 1 stands straight out of it and holds. Of loose hair.
  float up;
  // How far the hairline has gone back from the forehead: 0 not at all, 1 to the crown.
  float hairline;
} GlyCut;

// Hair on a face, for a head of any size. Start from `gly_beard_default` or `gly_beard_named`.
typedef struct GlyBeard {
  // How long it is at the chin, in heights of the head, 0 to 20. It is shorter towards the ears.
  float length;
  // 1 if it grows on the chin, else 0.
  uint32_t chin;
  // How far it goes up the jaw: 0 not at all, 1 to the hair at the ears.
  float cheeks;
  // How long the moustache is to each side, in heights of the head, 0 to 20. 0 is none, and above 0.25 its ends hang.
  float moustache;
  // How far it stands off the face, 0 to 1.
  float volume;
  // 0 is combed, 1 goes every way.
  float messy;
  // 0 is straight, 0.3 wavy, 1 ringlets.
  float curl;
} GlyBeard;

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

// Something hair keeps out of.
typedef struct GlyBall {
  struct GlyVec3 centre;
  float radius;
} GlyBall;

// How an emitter's particles begin, move and look. Start from `gly_emitter_preset`.
typedef struct GlyEmitterDef {
  struct GlyVec3 position;
  // A `GlyEmitterShape`.
  uint32_t shape;
  struct GlyVec3 extent;
  // How many begin each second, up to 100000.
  float rate;
  // Shortest and longest life in seconds, 0.01 to 600.
  float life_min;
  float life_max;
  // What they begin with, in units a second, and how far from it any may be.
  struct GlyVec3 velocity;
  float spread;
  // Units a second gained each second upwards: below 0 it falls.
  float lift;
  // How soon the air takes them along, a second.
  float drag;
  // How fast the air whirls about, in units a second.
  float turbulence;
  // Radians a second any may turn.
  float spin;
  // Height of the character at first and at last.
  float size_first;
  float size_last;
  struct GlyVec3 color_first;
  struct GlyVec3 color_middle;
  struct GlyVec3 color_last;
  // How much of what is behind it hides, 0 to 1.
  float opacity;
  // Its characters over its life, or, `mixed`, any one of them for good. Filled up with 0; 16 need no 0.
  char chars[16];
  bool mixed;
  // It gives off its own light and has a halo.
  bool glows;
  // How much light one takes, 0 to 1, for their shadow under `gly_set_shadows`.
  float thick;
  // A `GlyMeets`.
  uint32_t meets;
  float bounce;
  // How far all of it together shines, 0 to 32, and in what colour: see `gly_emitter_lamp`. 0 is not at all.
  float light_radius;
  struct GlyVec3 light_color;
  // No more than this many at a time, 1 to 5000.
  uint32_t most;
} GlyEmitterDef;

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

// A body began or stopped being inside a zone.
typedef struct GlyVisit {
  uint64_t zone;
  uint64_t body;
  bool entered;
} GlyVisit;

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

// A joint to be made, between bodies as they now stand. Start from `gly_joint_default`.
typedef struct GlyJoint {
  uint64_t body;
  // What `body` is joined to; `GLY_NO_BODY` is the fixed world.
  uint64_t to;
  // A `GlyJointKind`.
  uint32_t kind;
  // Where they are joined, in the world.
  struct GlyVec3 at;
  // A hinge's or a slider's direction in the world, of any length but 0. Not read for the others.
  struct GlyVec3 axis;
  // 1 to go no further than `low` and `high` from where it is now, 0 for any way. A hinge or a slider only.
  uint32_t limited;
  // Radians from -pi to pi, or units, `low` not above `high`. Positive is `body` going along the axis, or turning
  // right-handed about it, as seen from `to`. Not read with `limited` 0.
  float low;
  float high;
} GlyJoint;

// Two bodies began or stopped touching.
typedef struct GlyContact {
  uint64_t a;
  uint64_t b;
  bool started;
} GlyContact;

// The ground of one cell of a `GlyGrid`.
typedef struct GlyCell {
  float height;
  // 0 to 255. 0: not walkable. 1: the cheapest ground. 9: nine times as dear.
  uint32_t cost;
} GlyCell;

// What `gly_net_next` tells.
typedef struct GlyNetEvent {
  // A `GlyNetKind`.
  uint32_t kind;
  // 0 is the host; guests count from 1 in the order they came, and no number is used twice.
  uint32_t peer;
  // A `GlyNetWhy`, for `GLY_NET_KIND_LEFT` alone.
  uint32_t why;
  // Good until the next `gly_net_next` or `gly_net_free` with this net. From someone else: check it. NULL when empty.
  const uint8_t *bytes;
  size_t len;
} GlyNetEvent;

// What `gly_saves_read` gives.
typedef struct GlySave {
  // The version it was written with: convert older ones, refuse newer ones.
  uint32_t version;
  // Good until the next `gly_saves_read` or `gly_saves_free` with this handle. NULL when empty.
  const uint8_t *bytes;
  size_t len;
} GlySave;

// A slot that has been written, as `gly_saves_list` gives it.
typedef struct GlySlot {
  // NUL-terminated.
  char name[33];
  // When it was written, in seconds since 1970.
  int64_t time;
} GlySlot;

// Someone for `gly_human_new`. Start from `gly_human_default`.
typedef struct GlyHuman {
  // 0.8 to 2.4, which sets the proportions too: a grown man is 1.8, a child 1.25, a small one 0.9.
  float height;
  // How broad, 0.6 to 1.6, 1 usual.
  float build;
  struct GlyVec3 skin;
  // 0 for close-ups, with fingers and a face, 1 usual, 2 far off. All have the same bones, so a pose fits each.
  uint32_t detail;
} GlyHuman;

// Something a `GlyHuman` wears. What lies over what goes by the kind.
typedef struct GlyGarment {
  // A `GlyWear`.
  uint32_t kind;
  // A `GlyMaterial`.
  uint32_t material;
  struct GlyVec3 color;
} GlyGarment;

// Where a bone is in its parent: scaled, then turned, then moved.
typedef struct GlyTransform {
  struct GlyVec3 position;
  struct GlyQuat rotation;
  struct GlyVec3 scale;
} GlyTransform;

// Where a figure stands: `yaw` radians about the vertical, `scale` 0.001 to 1000.
typedef struct GlyPlace {
  struct GlyVec3 position;
  float yaw;
  float scale;
} GlyPlace;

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

// Reads a camera flight, as the editor saves it, held in `n` bytes. NULL on bad input.
struct GlyFlight *gly_flight_load(const uint8_t *bytes, size_t n);

// Frees a flight. NULL does nothing.
void gly_flight_free(struct GlyFlight *flight);

// Seconds from 0 to the last key; -1 on a bad handle.
float gly_flight_duration(const struct GlyFlight *flight);

// Puts `scene`'s camera where the flight is `time` seconds in: sets `camera_target` and `zoom`, and turns the view
// as `gly_set_turn` does, which stays until set again. False, and nothing changed, on bad input.
bool gly_flight_at(struct GlyApp *app,
                   const struct GlyFlight *flight,
                   float time,
                   struct GlyScene *scene);

// Opens the flight editor on the file at `path` (UTF-8, copied), a new one if there is none. While it is open the
// camera is its own, the UI layer is dropped, and the keys, buttons, wheel and gamepad read as untouched. False if
// one is open already, on a file that is not a flight, which is left alone, and on bad input.
bool gly_edit_flight(struct GlyApp *app,
                     const char *path);

// Whether the flight editor is open. False on null.
bool gly_editing(struct GlyApp *app);

// Uploads the static world in place of the last: `n` chunks, each a batch and its centre. All is copied. Slow, as
// the moonlight is traced here. No chunks at all empties the world. False, and nothing changed, on bad input.
bool gly_load_world(struct GlyApp *app,
                    const struct GlyChunk *chunks,
                    size_t n);

// Adds one chunk to the world while it is played, for a world too large to load at once, and writes to `key` what
// to remove or fade it by. All is copied. x and y may run from -5000 to 5000. From the first call until the next
// `gly_load_world` light is traced only round the camera: add chunks well before they come into view. False, and
// nothing changed, on bad input.
bool gly_add_chunk(struct GlyApp *app,
                   const struct GlyChunk *chunk,
                   size_t *key);

// Takes a chunk out of the world, by its key from `gly_add_chunk` or its index in the last `gly_load_world`. A key
// that holds nothing does nothing; a key may be given out again. False on a null app.
bool gly_remove_chunk(struct GlyApp *app,
                      size_t key);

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

// Sets how figures are written and lit from now on, apart from the world: `grain` the size of their characters
// beside `gly_set_grain`, from 0.5 to 2; `wash` the share of `gly_set_wash` behind them, 0 to 1; `shade` how deep
// their shade is, 0 to 1. 1, 1 and 0 are usual. False, and nothing changed, on bad input.
bool gly_set_figures(struct GlyApp *app,
                     float grain,
                     float wash,
                     float shade);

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

// Darkens the finished picture from now on from its edges, for words to stand in. `left`, `bottom`, `right` and `top`
// are how far in the darkness reaches from each, 0 to 4 as a share of the window, whole over the first half of that
// and then thinning to nothing; `dark`, 0 to 1, is how dark it is where whole. The UI layer stays as it is. `dark` 0 is
// none, as at the start. False, and nothing changed, on bad input.
bool gly_set_shade(struct GlyApp *app,
                   float left,
                   float bottom,
                   float right,
                   float top,
                   float dark);

// Sets the great light from now on: where it stands and what colour it gives. Its shadows are traced anew as it
// moves, a little each frame, or all at once after a leap. False, and nothing changed, on bad input.
bool gly_set_sky(struct GlyApp *app,
                 const struct GlySky *settings);

// Sets the weather from now on. False, and nothing changed, on bad input.
bool gly_set_weather(struct GlyApp *app, const struct GlyWeather *settings);

// Sets the puddles on ground under the open sky from now on: `density`, 0 to 1, is how much of it can hold one, and
// `filled`, 0 to 1, how full they are, which `gly_settle` then raises and lowers. With `on` false, as at the start,
// they go by `GlyWeather::wet` alone. False, and nothing changed, on bad input.
bool gly_set_puddles(struct GlyApp *app,
                     bool on,
                     float density,
                     float filled);

// Lets `dt` seconds, 0 to a million, of the weather pass over the ground: rain wets it and fills the puddles of
// `gly_set_puddles`, snow comes to lie, and once neither falls it dries and melts. Once a frame; more seconds than have
// passed have it quicker. Writes how full the puddles are now to `filled`, which may be NULL. False on bad input.
bool gly_settle(struct GlyApp *app,
                float dt,
                float *filled);

// Writes what the weather has made of the ground at `at`: whether a step there splashes, or treads in snow. False on
// bad input.
bool gly_underfoot(struct GlyApp *app,
                   struct GlyVec3 at,
                   struct GlyUnderfoot *out);

// Turns on bounced light in large spaces from now on: a closed hall or cave is dark away from its lamps and
// openings, and the great light bounces off what it falls on. Off at the start. False, and nothing changed, on bad
// input.
bool gly_set_deep(struct GlyApp *app,
                  bool on);

// Sets how strongly what glows lights what is round it: every surface of `GLY_MATERIAL_GLOW` that is not black, 1
// usual, at most 8, 0 none. False, and nothing changed, if the number is out of range.
bool gly_set_glow_light(struct GlyApp *app,
                        float strength);

// Says that the game's map lies between the heights `low` and `high`, wherever they are: all of it is then lit,
// shaded and drawn right, its ground is what is of `GLY_MATERIAL_GROUND` instead of the plane at height 0, and the
// great light's map follows the camera. Set it before the world is loaded or added. Water stays at
// `GLY_WATER_LEVEL`. Chunks may then reach past z -1000 to 1000 as far as the range does. False, and nothing
// changed, unless both are finite numbers within a million and `low` is below `high`.
bool gly_set_heights(struct GlyApp *app,
                     float low,
                     float high);

// Has figures stand in the way of the light of what glows from now on (see `gly_set_glow_light`): those of the layers
// that throw shadows, but for their `GLY_MATERIAL_GLOW` surfaces. Off at the start. False, and nothing changed, on bad
// input.
bool gly_set_glow_shadows(struct GlyApp *app,
                          bool on);

// Sets how strongly the great light is seen in the dust where it comes in, and lamps glow in the air, from now on:
// 0 is none, as at the start, 1 usual, at most 4. False, and nothing changed, on bad input.
bool gly_set_shafts(struct GlyApp *app,
                    float strength);

// Looks into a hall or under rock from now on: what stands above `height` over the ground within `radius` of
// (`x`, `y`) dissolves, by `amount` from 0 (none, as at the start) to 1. It still casts its shadow and stops the
// rain. False, and nothing changed, on bad input.
bool gly_set_open(struct GlyApp *app,
                  float x,
                  float y,
                  float radius,
                  float height,
                  float amount);

// Sets how many of `gly_set_lamps` are obeyed at once from now on, 6 unless set: those that matter most to the view.
// Set it at loading: a change drops all the light traced so far. Each takes about 0.6 MB of memory on the graphics
// card; more than fit in one image are left out, with a line on stderr. False, and nothing changed, on bad input.
bool gly_set_lamp_limit(struct GlyApp *app,
                        uint32_t n);

// Replaces the lights besides the lantern with these `n`; 0 puts them all out. Those that matter most to the view are
// obeyed, as many as `gly_set_lamp_limit` says. False, and nothing changed, on bad input.
bool gly_set_lamps(struct GlyApp *app,
                   const struct GlyLamp *lamps,
                   size_t n);

// Has plants answer the wind of `gly_set_weather` from now on: loose glyphs that bend lean the way it blows, gusts run
// through them, they spring back, and whoever walks treads them down. Off at the start. False, and nothing changed, on
// bad input.
bool gly_set_plants(struct GlyApp *app,
                    bool on);

// Has shadows answer the light from now on: soft where what throws them is far off, sharp at its foot, thrown by the
// still layer and by smoke too, with corners and what a figure stands on darker. Pure black in the layers of figures,
// the painted shadow, is then left out. Off at the start. False, and nothing changed, on bad input.
bool gly_set_shadows(struct GlyApp *app,
                     bool on);

// Shows where each frame's time goes over the picture, and times the graphics card, from now on. Off at the start.
// False on null.
bool gly_set_profile(struct GlyApp *app,
                     bool on);

// Writes up to `n` stages to `out` and gives how many there are: call with 0 to ask. 0 on bad input.
size_t gly_profile(struct GlyApp *app,
                   struct GlyStage *out,
                   size_t n);

// Measures what each switch of the look now on costs: each is off for a while in turn, 90 frames a phase, twice as
// many phases as switches and one. False on null.
bool gly_compare(struct GlyApp *app);

// Writes up to `n` findings of the last `gly_compare` to `out` and gives how many there are, 0 until it is done. 0 on
// bad input.
size_t gly_costs(struct GlyApp *app,
                 struct GlyCost *out,
                 size_t n);

// Where the feet of the `n` figures besides the player are, until it is called again: with `gly_set_plants` on they
// tread down what they stand on. False, and nothing changed, on bad input.
bool gly_set_walkers(struct GlyApp *app,
                     const struct GlyVec3 *feet,
                     size_t n);

// Rings spread from `at`, as from a step, wherever there is open water or a puddle of `wet`; on dry land nothing is
// seen. From a `strength` of 0.3 drops jump up too, 1 is the most. Call it for each footfall. False on bad input.
bool gly_ripple(struct GlyApp *app,
                struct GlyVec3 at,
                float strength);

// Draws a pointer of these `n` characters, at most 64, over everything from now on, in place of the system's; 0
// gives the system's back. False, and nothing changed, on bad input.
bool gly_set_cursor(struct GlyApp *app,
                    const struct GlyCursorGlyph *glyphs,
                    size_t n);

// Turns the view from now on, `radians` about the vertical; 0 is usual. The world, its moon and its traced maps
// stay where they are. False, and nothing changed, on bad input.
bool gly_set_turn(struct GlyApp *app,
                  float radians);

// How much of a chunk, by its index in the last `gly_load_world` or its key from `gly_add_chunk`, is drawn: 1 all of
// it (as loaded), 0 none. Light is still traced from the whole world. A key that holds nothing does nothing. False,
// and nothing changed, on bad input.
bool gly_fade(struct GlyApp *app,
              size_t chunk,
              float shown);

// Where in the window (pixels, y up) `point` of the world falls as `scene` sees it. False on bad input.
bool gly_project(struct GlyApp *app,
                 const struct GlyScene *scene,
                 struct GlyVec3 point,
                 struct GlyVec2 *out);

// Takes the frame's input for the menus. Call this and `gly_ui_end` once every frame, also with no menu open.
bool gly_ui_begin(struct GlyApp *app);

// Draws what was made since `gly_ui_begin` into `GLY_LAYER_UI`. False without a begin, or with a panel not ended.
bool gly_ui_end(struct GlyApp *app);

// Sets how the menus look from the next widget on.
bool gly_ui_style(struct GlyApp *app, const struct GlyUiStyle *style);

// Opens a box of widgets `columns` characters wide (1 to 200). `place` is 0 to 1 of the window, y up.
bool gly_ui_panel(struct GlyApp *app,
                  struct GlyVec2 place,
                  size_t columns);

// Closes the panel of `gly_ui_panel`.
bool gly_ui_panel_end(struct GlyApp *app);

// The widgets up to `gly_ui_row_end` stand side by side, `cells` of them (1 to 64) sharing the width.
bool gly_ui_row(struct GlyApp *app,
                size_t cells);

// Closes the row of `gly_ui_row`.
bool gly_ui_row_end(struct GlyApp *app);

// The widgets up to `gly_ui_column_end` stand one below the other, in one cell of a row.
bool gly_ui_column(struct GlyApp *app);

// Closes the column of `gly_ui_column`.
bool gly_ui_column_end(struct GlyApp *app);

// One line of text. True if it was drawn.
bool gly_ui_label(struct GlyApp *app, const char *text);

// True when pressed.
bool gly_ui_button(struct GlyApp *app, const char *text);

// True when toggled, and `*on` is the new state.
bool gly_ui_checkbox(struct GlyApp *app, const char *text, bool *on);

// A value from `low` to `high`, moved in `step`s; a `step` of 0 is smooth. True when changed.
bool gly_ui_slider(struct GlyApp *app,
                   const char *text,
                   float *value,
                   float low,
                   float high,
                   float step);

// `rows` (1 to 100) of the `n` items at a time, `*chosen` of them marked. True when the choice moves or an item is
// pressed.
bool gly_ui_list(struct GlyApp *app,
                 const char *text,
                 const char *const *items,
                 size_t n,
                 size_t *chosen,
                 size_t rows);

// A line to type in: UTF-8 ending in NUL within `capacity` (1 to 65536) bytes, edited in place. True when changed.
bool gly_ui_text(struct GlyApp *app,
                 const char *text,
                 char *buffer,
                 size_t capacity);

// Escape or the pad's east button, on a frame after one with a panel. True once.
bool gly_ui_back(struct GlyApp *app);

// The mouse is over a panel, or its button was pressed on one. As of `gly_ui_begin`.
bool gly_ui_wants_mouse(struct GlyApp *app);

// There were widgets last frame: the keys and the pad are theirs. As of `gly_ui_begin`.
bool gly_ui_wants_keys(struct GlyApp *app);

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

// `gly_batch_append`, with all but water and coats turned and then moved from where it was modelled: a thing made once, put down anywhere or, with `gly_pose_bone_at`, into a hand. False on bad input.
bool gly_batch_put(struct GlyBatch *batch,
                   const struct GlyBatch *other,
                   struct GlyVec3 position,
                   struct GlyQuat rotation);

// Begins a figure standing at `at`: what is added to `batch` from here on has characters of its own that go along with
// it, so that they do not flicker as it moves: its body, hair, coat and what it holds. NULL ends it, as does the next
// one, or clearing the batch. `gly_pose_draw` does this by itself for the body alone. Only the layer of actors heeds
// it. False on bad input.
bool gly_batch_figure(struct GlyBatch *batch,
                      const struct GlyVec3 *at);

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

// `gly_batch_glyph` for a part of a plant that hangs together: `up`, 0 to 63, is how high `position` is over its root,
// so that with `gly_set_plants` all of it bends as one, and a `leaf` flutters besides. False on bad input.
bool gly_batch_sprig(struct GlyBatch *batch,
                     struct GlyVec3 position,
                     uint32_t ch,
                     float size,
                     float angle,
                     float sway,
                     struct GlyVec3 color,
                     float up,
                     bool leaf);

// Plants a `GlyPlant` at `at` on level ground, in leaves of about `color`; every `seed` gives another. `size`, 0.1 to
// 32, is the radius of a patch of grass or reeds and the height of a bush or tree. False on bad input.
bool gly_batch_plant(struct GlyBatch *batch,
                     uint32_t kind,
                     struct GlyVec3 at,
                     float size,
                     uint32_t seed,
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

// A coat of hair: `gly_fur_default`, clumped.
struct GlyCoat gly_coat_default(void);

// Plants a coat of strands or scales on every triangle from the index `from` on, the shape at rest. The caller's until
// `gly_coat_free`. NULL on bad input, or above 200000 strands, scales or rows of scales over its triangles.
struct GlyCoatState *gly_coat_new(const struct GlyBatch *batch,
                                  size_t from,
                                  const struct GlyCoat *def);

// `gly_coat_new`, but combed and as long as each of `n` `zones` says, at most 256, one flowing into the next, so that one
// coat covers a whole animal. Scales take no zones.
struct GlyCoatState *gly_coat_new_zoned(const struct GlyBatch *batch,
                                        size_t from,
                                        const struct GlyCoat *def,
                                        const struct GlyZone *zones,
                                        size_t n);

// Writes the pelt `name` to `out`, for an animal `height` high at the back, 0.04 to 100: "short", "medium", "long",
// "shaggy", "tufted", "soft" or "coarse". False, and nothing written, on any other name or bad input.
bool gly_coat_named(const char *name,
                    float height,
                    struct GlyCoat *out);

// Frees a coat. NULL does nothing.
void gly_coat_free(struct GlyCoatState *coat);

// Grows a coat on its shape as it now is, after `dt` more seconds in a `wind` of at most 50: call it each frame, on
// the shape modelled anew from the index `from` on, as it was planted but bent as you like. It darkens the shape itself
// under hair. False, and nothing added, on bad input or if the batch holds too few triangles from there.
bool gly_coat_grow(struct GlyCoatState *coat,
                   struct GlyBatch *batch,
                   size_t from,
                   float dt,
                   struct GlyVec3 wind);

// `gly_coat_grow`, but each strand is built on the graphics card, which spares the processor nearly all of it: for
// crowds and thick coats, with the same picture. The batch still holds the shape itself, and does not count the strands
// among its indices. It is for the layers of moving things: a batch loaded as the world shows no such coat. False, and
// nothing added, on bad input or if the batch holds too few triangles from there.
bool gly_coat_grow_instanced(struct GlyCoatState *coat,
                             struct GlyBatch *batch,
                             size_t from,
                             float dt,
                             struct GlyVec3 wind);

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

// A plain cut of middling length with a fringe.
struct GlyCut gly_cut_default(void);

// Writes the cut `name` to `out`: "short", "messy", "parted", "topknot", "samurai", "bun", "shaved", "long", "bob", "tied",
// "low bun", "braid", "double braid", "half up", "updo", "straight", "wavy", "curly", "thick", "slicked", "undercut", "fade",
// "mohawk", "spiky", "afro", "receding", "side tail", "pigtails", "space buns" or "box braids". False, and nothing written, on any other name or bad input.
bool gly_cut_named(const char *name,
                   struct GlyCut *out);

// Hair cut and combed for a head shaped like an ellipsoid of `radii`, 0.01 to 100, whose face looks along `face`, in about
// `locks` locks, 1 to 2000: 90 will do. It lies along the head, keeps out of it by itself, and only what hangs from it
// swings. Its curl is the cut's, and `gly_hair_set_style` takes sizes, not shares of the head. The caller's until
// `gly_hair_free`. NULL on bad input.
struct GlyHair *gly_hair_cut(struct GlyVec3 radii,
                             struct GlyVec3 face,
                             const struct GlyCut *cut,
                             size_t locks);

// A full beard of middling length.
struct GlyBeard gly_beard_default(void);

// Writes the beard `name` to `out`: "stubble", "moustache", "goatee", "sideburns", "full" or "long". False, and nothing
// written, on any other name or bad input.
bool gly_beard_named(const char *name,
                     struct GlyBeard *out);

// A beard for the same head as `gly_hair_cut`, in about `locks` locks, 1 to 2000: 60 will do. It is hair of its own beside
// that on the head, so step and draw both. The caller's until `gly_hair_free`. NULL on bad input.
struct GlyHair *gly_hair_beard(struct GlyVec3 radii,
                               struct GlyVec3 face,
                               const struct GlyBeard *beard,
                               size_t locks);

// Frees hair. NULL does nothing.
void gly_hair_free(struct GlyHair *hair);

// What new hair has: straight and rather limp.
struct GlyHairStyle gly_hair_style_default(void);

// Changes how hair looks and hangs. False, and nothing changed, on bad input.
bool gly_hair_set_style(struct GlyHair *hair, const struct GlyHairStyle *style);

// How many times a second, 0 to 240, hair swings on, carried along stiffly with the head in between: give it the rate of
// its figure's `gly_rig_set_rate`, or it flickers. 0, as hair begins, is at every step. False on bad input.
bool gly_hair_set_rate(struct GlyHair *hair,
                       float rate);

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

// Writes how an emitter of a `GlyEmitterKind` at `position` works: `size` as the kind reads it, 0.01 to 100. False, and
// nothing written, on bad input.
bool gly_emitter_preset(uint32_t kind,
                        struct GlyVec3 position,
                        struct GlyVec3 size,
                        struct GlyEmitterDef *out);

// An emitter; the same seed and steps give the same particles. The caller's until `gly_emitter_free`. NULL on bad input.
struct GlyEmitter *gly_emitter_new(const struct GlyEmitterDef *def,
                                   uint32_t seed);

// Frees an emitter. NULL does nothing.
void gly_emitter_free(struct GlyEmitter *emitter);

// Changes an emitter, as to move it or let it go out. What is in the air goes on. False, and nothing changed, on bad
// input.
bool gly_emitter_set(struct GlyEmitter *emitter,
                     const struct GlyEmitterDef *def);

// Has `count` particles more, up to 5000, begin with the next step. False on bad input.
bool gly_emitter_burst(struct GlyEmitter *emitter, uint32_t count);

// Lets `dt` seconds pass, in the wind of `gly_set_weather` and among the solids of the static world. With NULL for
// `app` the air is still and nothing is in the way. False on bad input.
bool gly_emitter_step(struct GlyApp *app,
                      struct GlyEmitter *emitter,
                      float dt);

// Adds an emitter's particles to a batch, the layer of figures as a rule. False on bad input.
bool gly_emitter_draw(const struct GlyEmitter *emitter, struct GlyBatch *batch);

// Writes the lamp that all of it together is, for `gly_set_lamps`. False, and nothing written, if it gives no light now
// or on bad input.
bool gly_emitter_lamp(const struct GlyEmitter *emitter,
                      struct GlyLamp *out);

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

// `gly_ray_cast`, seeing only what is in one of the layers `meets`; what those things meet does not count.
bool gly_ray_cast_layers(const struct GlyPhysics *physics,
                         struct GlyVec3 origin,
                         struct GlyVec3 direction,
                         float max,
                         uint32_t meets,
                         struct GlyHit *out);

// Adds a zone, a place bodies pass through, and gives its id: `gly_next_visit` tells of each that enters or leaves.
// `shape_id` and `size` are read as `GlyBodyDef`'s `shape` and `size`. It is moved and removed as a kinematic body is,
// but does not walk. `GLY_NO_BODY` on bad input.
uint64_t gly_zone_add(struct GlyPhysics *physics,
                      uint32_t shape_id,
                      struct GlyVec3 size,
                      struct GlyVec3 position,
                      struct GlyQuat rotation);

// Takes the oldest visit not yet read. False when there is none (silently), or on null. 1024 are kept.
bool gly_next_visit(struct GlyPhysics *physics,
                    struct GlyVisit *out);

// Puts a body, cloth or zone into the layers `is`, a bit each, and lets it meet only what is in `meets`. Two things
// meet if each is something the other meets; all begin in every layer, meeting every one. False if there is none.
bool gly_body_set_layers(struct GlyPhysics *physics,
                         uint64_t body,
                         uint32_t is,
                         uint32_t meets);

// Finds the bodies in one of the layers `meets` that a shape there would overlap, as of the last step, zones left
// out. Writes at most `capacity` ids, in order, and gives how many there are; `ids` may be NULL if `capacity` is 0.
// 0 on bad input. A mesh counts by its surface.
size_t gly_overlap(const struct GlyPhysics *physics,
                   uint32_t shape_id,
                   struct GlyVec3 size,
                   struct GlyVec3 position,
                   struct GlyQuat rotation,
                   uint32_t meets,
                   uint64_t *ids,
                   size_t capacity);

// `gly_body_transform` blended between the last two steps by the time left over, so that motion does not judder
// above 60 Hz; it lags up to a step behind. False, and both untouched, if there is no such body.
bool gly_body_smooth_transform(const struct GlyPhysics *physics,
                               uint64_t body,
                               struct GlyVec3 *position,
                               struct GlyQuat *rotation);

// A square of cloth of side 1 at the origin, hanging from its first row, with 16 by 16 points.
struct GlyClothDef gly_cloth_def_default(void);

// A hinge about z at the origin, without limits, between no bodies yet: set `body`.
struct GlyJoint gly_joint_default(void);

// Joins two bodies, or one to the world, and gives the joint's id. They no longer collide with each other, and
// removing one removes its joints. `GLY_NO_JOINT` on bad input.
uint64_t gly_joint_add(struct GlyPhysics *physics,
                       const struct GlyJoint *def);

// Drives a hinge or a slider at `speed`, radians or units a second, using at most `force` (a torque for a hinge).
// It replaces any motor before it. False for another kind of joint, or bad input.
bool gly_joint_motor_speed(struct GlyPhysics *physics,
                           uint64_t joint,
                           float speed,
                           float force);

// As `gly_joint_motor_speed`, but to an angle or a distance from where it was joined, and there it holds. A hinge
// goes the short way round, whatever its limits bar.
bool gly_joint_motor_position(struct GlyPhysics *physics,
                              uint64_t joint,
                              float position,
                              float force);

// Takes the motor off a hinge or a slider, which then swings free.
bool gly_joint_motor_off(struct GlyPhysics *physics, uint64_t joint);

// Takes a joint out. False if there is none.
bool gly_joint_remove(struct GlyPhysics *physics, uint64_t joint);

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

// `gly_cloth_draw`, blended between the last two steps as `gly_body_smooth_transform` is.
bool gly_cloth_draw_smooth(const struct GlyPhysics *physics,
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

// A grid of square cells to find ways over, `size` world units a side, 0.01 to 1000. Cell (x, y) covers `x * size` to
// `(x + 1) * size`, likewise y. All cells start not walkable. The caller's until `gly_grid_free`. NULL on bad input.
struct GlyGrid *gly_grid_new(float size);

// Frees a grid. NULL does nothing.
void gly_grid_free(struct GlyGrid *grid);

// Writes `height` rows of `width` cells, along x and then up y, from the cell (`x`, `y`): one cell or a loaded chunk,
// all within -1073741824 to 1073741824. To unload, write cells of cost 0. False, and nothing written, on bad input.
bool gly_grid_set(struct GlyGrid *grid,
                  int32_t x,
                  int32_t y,
                  size_t width,
                  size_t height,
                  const struct GlyCell *cells);

// The cheapest way from the cell under `from` to the one under `to`, climbing or dropping at most `step` from a cell to
// the next, searching at most `limit` cells, itself at most 4194304. Writes at most `capacity` points and puts how
// many the way has in `count`: a cut way is still good to walk as far as it goes. `points` may be NULL if `capacity`
// is 0. `count` is 0 if there is no way or the search gave up. A `GlyRoute`; nothing is written when it is refused.
uint32_t gly_grid_find(const struct GlyGrid *grid,
                       struct GlyVec2 from,
                       struct GlyVec2 to,
                       float step,
                       size_t limit,
                       struct GlyVec3 *points,
                       size_t capacity,
                       size_t *count);

// Writes a new random key into `key`: 64 digits and a NUL. Whoever has it can join. False on null.
bool gly_net_key(char (*key)[65]);

// Hosts a game for up to `guests` others, 1 to 1024, on a UDP port, 0 for any that is free. Only games with the same
// `version` meet. The caller's until `gly_net_free`. NULL on bad input or a port in use.
struct GlyNet *gly_net_host(uint16_t port,
                            const char *key,
                            uint64_t version,
                            uint32_t guests);

// Asks the host at `address` ("192.168.1.5:7777") to be let in, and has it hear `hello`, at most 255 bytes, such as a
// name. Whether it answers, `gly_net_next` tells. The caller's until `gly_net_free`. NULL on bad input.
struct GlyNet *gly_net_join(const char *address,
                            const char *key,
                            uint64_t version,
                            const uint8_t *hello,
                            size_t len);

// Leaves, or closes the game for all, and frees it. NULL does nothing.
void gly_net_free(struct GlyNet *net);

// The UDP port this end uses, 0 on a bad handle.
uint16_t gly_net_port(const struct GlyNet *net);

// Takes in what has arrived. Call it once a frame, then `gly_net_next` until it is false.
bool gly_net_update(struct GlyNet *net);

// Writes what happened next, oldest first. False, silently, when there is no more.
bool gly_net_next(struct GlyNet *net, struct GlyNetEvent *out);

// Puts a message in line for a peer; `how` is a `GlySend`. False on bad input, and silently when the peer is not there
// or too much is still waiting for it.
bool gly_net_send(struct GlyNet *net,
                  uint32_t peer,
                  const uint8_t *bytes,
                  size_t len,
                  uint32_t how);

// Sends what is in line, up to 8000 bytes to a peer. Call it once a frame, after the last `gly_net_send`.
bool gly_net_flush(struct GlyNet *net);

// Puts a guest out, or leaves the host. Nothing more is told of that peer. False if it is not there.
bool gly_net_remove(struct GlyNet *net,
                    uint32_t peer);

// To try a game on a bad line: what this end sends arrives about `delay` seconds later, 0 to 10, and the share `loss`
// of it, 0 to 1, never. False on bad input.
bool gly_net_worsen(struct GlyNet *net,
                    float delay,
                    float loss);

// Smooths something that another moves, drawing it `delay` seconds in the past, 0 to 10; 0.1 suits 20 messages a second.
// The caller's until `gly_track_free`. NULL on bad input.
struct GlyTrack *gly_track_new(float delay);

// Frees a track. NULL does nothing.
void gly_track_free(struct GlyTrack *track);

// Tells where it was at `time` seconds on the sender's clock. What is older than the last is left out. False on bad
// input.
bool gly_track_push(struct GlyTrack *track,
                    double time,
                    struct GlyVec3 position,
                    struct GlyQuat rotation);

// Lets `dt` seconds pass and writes where to draw it. False on bad input, and silently before the first
// `gly_track_push`.
bool gly_track_step(struct GlyTrack *track,
                    float dt,
                    struct GlyVec3 *position,
                    struct GlyQuat *rotation);

// Keeps what a guest did until the host confirms it, to do it again from where the host says. The caller's until
// `gly_inputs_free`.
struct GlyInputs *gly_inputs_new(void);

// Frees it. NULL does nothing.
void gly_inputs_free(struct GlyInputs *inputs);

// Adds one, copied, at most 1200 bytes, and gives its number, from 1. 0 on bad input.
uint32_t gly_inputs_push(struct GlyInputs *inputs, const uint8_t *bytes, size_t len);

// The host has done all up to `number`: they are let go. False on a bad handle.
bool gly_inputs_confirm(struct GlyInputs *inputs, uint32_t number);

// Writes the one `index` places after the oldest not yet confirmed; `bytes` are good until the next call with
// `inputs`. False, silently, past the last.
bool gly_inputs_get(const struct GlyInputs *inputs,
                    size_t index,
                    uint32_t *number,
                    const uint8_t **bytes,
                    size_t *len);

// The saves of a game, whose name is 1 to 64 of letters, digits, spaces, `-` and `_`. They are kept in `dir`, or in
// the system's folder if it is NULL. Creates nothing yet. The caller's until `gly_saves_free`. NULL on bad input.
struct GlySaves *gly_saves_new(const char *game,
                               const char *dir);

// Frees it; the saves stay. NULL does nothing.
void gly_saves_free(struct GlySaves *saves);

// Saves `len` bytes, at most 64 MiB, in a slot of 1 to 32 of `a-z 0-9 - _`, and keeps what it held as the backup.
// Waits for the disk. False on bad input or if it cannot be written.
bool gly_saves_write(struct GlySaves *saves,
                     const char *slot,
                     uint32_t version,
                     const uint8_t *bytes,
                     size_t len);

// Reads a slot and gives a `GlySaveRead`. `out` is written for the newest save and for the backup alone.
uint32_t gly_saves_read(struct GlySaves *saves,
                        const char *slot,
                        struct GlySave *out);

// Writes up to `n` slots to `out`, newest first, and gives how many there are: call with 0 to ask. 0 on bad input.
size_t gly_saves_list(struct GlySaves *saves,
                      struct GlySlot *out,
                      size_t n);

// Reads a binary glTF file (`.glb`) held in `n` bytes, which are copied. NULL on bad input.
struct GlyRig *gly_rig_load(const uint8_t *bytes, size_t n);

// An empty rig, to build with `gly_rig_add_bone` and `gly_rig_add_part`.
struct GlyRig *gly_rig_new(void);

// Frees a rig. NULL does nothing. Its poses stay yours to free.
void gly_rig_free(struct GlyRig *rig);

// How many times a second, 0 to 240, `gly_pose_sample` takes a new pose of this rig, so that a figure keeps its
// characters in between: 12 is lively and calm. 0, as a rig begins, is every frame. False on bad input.
bool gly_rig_set_rate(struct GlyRig *rig,
                      float rate);

// Someone 1.8 tall, bare, of the usual detail.
struct GlyHuman gly_human_default(void);

// A rig of someone in `n` garments, at most 32, with a skeleton down to the fingers and the clips `idle`, `walk`,
// `run`, `sneak`, `push`, `carry`, `crouch`, `sit` and `block`, which go round, and `jump`, `pick_up`, `attack`, `hit`
// and `die`, which do not. It faces -y, and its rate is 12. Things hang on the bones `grip.L`, `grip.R`, `back`,
// `belt.L`, `belt.R` and `head.top`; hair grows round `head.middle`, see `gly_human_measures`. NULL on bad input.
struct GlyRig *gly_human_new(const struct GlyHuman *who,
                             const struct GlyGarment *wears,
                             size_t n);

// Writes the radii of someone's head, for `gly_hair_cut`, and the speeds in units a second that their clips `walk` and
// `run` are made for: play these faster or slower by how fast they really go. Each may be NULL. False on bad input.
bool gly_human_measures(const struct GlyHuman *who,
                        struct GlyVec3 *head,
                        float *walk,
                        float *run);

// Adds a bone under the bone `parent`, or under none if it is -1, and gives its index; -1 on bad input. Poses made
// before no longer fit the rig.
int32_t gly_rig_add_bone(struct GlyRig *rig,
                         const char *name,
                         int32_t parent,
                         struct GlyTransform rest);

// Hangs a copy of the solids of a batch on a bone, modelled round that bone's joint. False on bad input.
bool gly_rig_add_part(struct GlyRig *rig,
                      uint32_t bone,
                      const struct GlyBatch *batch);

// The index of the bone of this name, or -1: silently if there is none.
int32_t gly_rig_bone(const struct GlyRig *rig, const char *name);

// The index of the clip of this name, or -1: silently if there is none.
int32_t gly_rig_clip(const struct GlyRig *rig, const char *name);

// The length of a clip in seconds; 0 on bad input.
float gly_rig_duration(const struct GlyRig *rig, uint32_t clip);

// A new pose of a rig, at rest, yours until `gly_pose_free`. NULL on bad input.
struct GlyPose *gly_pose_new(const struct GlyRig *rig);

void gly_pose_free(struct GlyPose *pose);

// Puts every bone back as the rig was built, and fits the pose to a rig that has grown.
bool gly_pose_rest(struct GlyPose *pose, const struct GlyRig *rig);

// Sets the pose to what a clip shows `time` seconds in, going round if `looped` and held at the ends if not.
bool gly_pose_sample(struct GlyPose *pose,
                     const struct GlyRig *rig,
                     uint32_t clip,
                     float time,
                     bool looped);

// Moves a pose `weight` (0 to 1) of the way to `other`, a pose of the same rig: all of it if `from` is -1, else only
// that bone and what hangs on it.
bool gly_pose_blend(struct GlyPose *pose,
                    const struct GlyPose *other,
                    float weight,
                    const struct GlyRig *rig,
                    int32_t from);

// Writes where a bone is in its parent.
bool gly_pose_get(const struct GlyPose *pose,
                  const struct GlyRig *rig,
                  uint32_t bone,
                  struct GlyTransform *out);

// Sets where a bone is in its parent. The rotation is made of unit length.
bool gly_pose_set(struct GlyPose *pose,
                  const struct GlyRig *rig,
                  uint32_t bone,
                  struct GlyTransform to);

// Gives a hand of a rig of `gly_human_new`, the left one (0) or the right (1), the shape of a `GlyGrip`. False on bad
// input.
bool gly_pose_hand(struct GlyPose *pose,
                   const struct GlyRig *rig,
                   uint32_t side,
                   uint32_t grip);

// Turns back every joint of someone made by `gly_human_new` that `gly_pose_set` or `gly_pose_reach` has bent further
// than it goes. False on bad input.
bool gly_pose_hold(struct GlyPose *pose,
                   const struct GlyRig *rig);

// Two bone IK: turns the parent and grandparent of the bone `end` so that it comes to `target`, the middle joint bent
// towards `pole`, both points in the world. False on bad input, or if the bone has no such two above it.
bool gly_pose_reach(struct GlyPose *pose,
                    const struct GlyRig *rig,
                    struct GlyPlace at,
                    uint32_t end,
                    struct GlyVec3 target,
                    struct GlyVec3 pole);

// Writes where a bone of a posed figure is in the world, and how it is turned: for what it holds or wears.
bool gly_pose_bone_at(const struct GlyPose *pose,
                      const struct GlyRig *rig,
                      struct GlyPlace at,
                      uint32_t bone,
                      struct GlyVec3 *position,
                      struct GlyQuat *rotation);

// Models the rig as posed into a batch, standing at `at`. False, and nothing added, on bad input.
bool gly_pose_draw(const struct GlyPose *pose,
                   const struct GlyRig *rig,
                   struct GlyPlace at,
                   struct GlyBatch *batch);

// `gly_pose_draw`, but bent on the graphics card from a model kept there, which spares the processor nearly all of it:
// for crowds. The batch does not get the solids themselves, so no coat grows on them. It is for the layers of moving
// things: a batch loaded as the world shows none. False, and nothing added, on bad input.
bool gly_pose_draw_instanced(const struct GlyPose *pose,
                             const struct GlyRig *rig,
                             struct GlyPlace at,
                             struct GlyBatch *batch);

// Watches files for changes, so that a game can read them again while it runs. Free it with `gly_watch_free`.
struct GlyWatch *gly_watch_new(void);

// Frees it. NULL does nothing.
void gly_watch_free(struct GlyWatch *watch);

// Watches the file at `path`, which need not exist yet, and gives its number, from 0. Call it before first reading the
// file, or a change between the two is missed. -1 on bad input.
int32_t gly_watch_add(struct GlyWatch *watch,
                      const char *path);

// The number of a file that has changed and is no longer being written: call it each frame until it gives -1. -1,
// silently, when there is none, and on a bad handle.
int32_t gly_watch_next(struct GlyWatch *watch);

#ifdef __cplusplus
}  // extern "C"
#endif  // __cplusplus

#endif  /* GLYPHLIGHT_H */
