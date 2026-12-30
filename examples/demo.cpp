// A courtyard at night, through the C interface alone: a walker with a lantern among falling balls, and a banner.
//
// Walk with WASD or the arrows, Space drops another ball, M opens the menu, Escape closes it or leaves.
// C opens the camera flight editor on flight.txt, V plays that file (and stops it).
// demo --shot <file.ppm> [<width>x<height>] saves one picture and exits.
#include "glyphlight.h"

#include <cmath>
#include <cstdio>
#include <cstring>
#include <fstream>
#include <iterator>
#include <string>
#include <vector>

namespace {

constexpr float MIDDLE = 64.0f;
constexpr float DIAGONAL = 0.70710678f;
constexpr float STEP = 1.0f / 60.0f;
constexpr uint64_t SHOT_FRAME = 240;

// A point `right` and `away` of the middle as seen on screen.
GlyVec3 at(float right, float away, float up) {
    return {MIDDLE + (right + away) * DIAGONAL, MIDDLE + (away - right) * DIAGONAL, up};
}

GlyVec3 add(GlyVec3 a, GlyVec3 b) { return {a.x + b.x, a.y + b.y, a.z + b.z}; }

struct Ball {
    uint64_t id;
    float radius;
    GlyVec3 color;
};

struct Demo {
    const char *shot = nullptr;
    GlyPhysics *physics = gly_physics_new({0.0f, 0.0f, -9.81f});
    GlyBatch *ground = gly_batch_new();
    GlySound *tap = nullptr;
    uint64_t walker = GLY_NO_BODY;
    uint64_t banner = GLY_NO_BODY;
    float clock = 0.0f;  // Seconds gone by, for the gusts.
    bool menu = false;
    float gusts = 1.0f;  // The wind's strength, set in the menu.
    GlyFlight *flight = nullptr;  // The one being played.
    float flown = 0.0f;           // Seconds into it.
    std::vector<Ball> balls;
    unsigned seed = 11;

    Demo() {
        std::vector<float> samples(GLY_SAMPLE_RATE / 20);
        for (size_t i = 0; i < samples.size(); ++i)
            samples[i] = std::sin(i * 0.09f) * (1.0f - float(i) / samples.size());
        tap = gly_sound_new(samples.data(), samples.size());
        rigged();
        watching();
        burning();
    }
    Demo(const Demo &) = delete;
    Demo &operator=(const Demo &) = delete;
    ~Demo() {
        gly_flight_free(flight);
        gly_sound_free(tap);
        gly_batch_free(ground);
        gly_physics_free(physics);
    }

    // The calls of a rig, built by hand here (`gly_rig_load` reads a .glb), drawn into a batch that is not shown.
    static void rigged() {
        GlyRig *rig = gly_rig_new();
        const GlyTransform rest = {{0.0f, 0.0f, 1.0f}, {0.0f, 0.0f, 0.0f, 1.0f}, {1.0f, 1.0f, 1.0f}};
        const int32_t bone = gly_rig_add_bone(rig, "root", -1, rest);
        GlyBatch *batch = gly_batch_new();
        gly_batch_block(batch, {0.0f, 0.0f, 0.0f}, {0.1f, 0.1f, 0.3f}, 0.0f, {0.6f, 0.4f, 0.2f}, GLY_MATERIAL_WOOD);
        gly_rig_add_part(rig, bone, batch);
        GlyPose *pose = gly_pose_new(rig);
        gly_pose_draw(pose, rig, {{0.0f, 0.0f, 0.0f}, 0.0f, 1.0f}, batch);
        gly_pose_free(pose);
        gly_rig_free(rig);
        gly_batch_free(batch);
    }

    // The calls of a watch, on a file that is not there.
    static void watching() {
        GlyWatch *watch = gly_watch_new();
        gly_watch_add(watch, "figure.glb"); // Before reading the file.
        while (gly_watch_next(watch) >= 0) { // In a game each frame: read it again.
        }
        gly_watch_free(watch);
    }

    // The calls of an emitter, drawn into a batch that is not shown.
    static void burning() {
        GlyEmitterDef def;
        gly_emitter_preset(GLY_EMITTER_KIND_FIRE, {0.0f, 0.0f, 0.0f}, {0.3f, 0.0f, 0.0f}, &def);
        GlyEmitter *fire = gly_emitter_new(&def, 1);
        GlyBatch *batch = gly_batch_new();
        gly_emitter_step(nullptr, fire, 0.1f); // In a game each frame, with its `GlyApp`.
        gly_emitter_draw(fire, batch);
        GlyLamp lamp; // For `gly_set_lamps`.
        gly_emitter_lamp(fire, &lamp);
        gly_batch_free(batch);
        gly_emitter_free(fire);
    }

    // 0 to 1, the same run every time.
    float random() {
        seed = seed * 1103515245u + 12345u;
        return float((seed >> 16) & 0x7fff) / 32767.0f;
    }

    void drop_ball(float height) {
        const GlyVec3 colors[] = {{0.25f, 0.5f, 0.75f}, {0.7f, 0.62f, 0.3f}, {0.35f, 0.6f, 0.35f}};
        GlyBodyDef def = gly_body_def_default();
        const float radius = 0.22f + 0.18f * random();
        def.size = {radius, radius, radius};
        const float right = -1.0f + 4.0f * random();
        const float away = -1.2f + 3.0f * random();
        def.position = at(right, away, height);
        def.density = 0.15f;
        balls.push_back({gly_body_add(physics, &def), radius, colors[balls.size() % 3]});
    }

    // Held at four points of its top, closer together than it is wide, so that it hangs in folds.
    void hang_banner() {
        GlyClothDef def = gly_cloth_def_default();
        def.corner = at(1.175f, 3.6f, 3.27f);
        def.across = {2.0f * DIAGONAL, -2.0f * DIAGONAL, 0.0f};
        def.down = {0.0f, 0.0f, -1.6f};
        def.cols = def.rows = 14;
        def.stiffness = 1.0f;
        banner = gly_cloth_add(physics, &def);
        for (uint32_t col : {0u, 4u, 9u, 13u}) {
            gly_cloth_hold(physics, banner, col, 0, GLY_NO_BODY);
            gly_cloth_move_hold(physics, banner, col, 0, at(2.175f + (col / 13.0f - 0.5f) * 1.35f, 3.6f, 3.27f));
        }
    }

    // The paved ground, a wall, the banner's posts, two lamps and some trees.
    void build() {
        constexpr int CELLS = 96;
        constexpr float SIDE = 48.0f;
        std::vector<GlyVertex> vertices;
        std::vector<uint32_t> indices;
        for (int y = 0; y <= CELLS; ++y) {
            for (int x = 0; x <= CELLS; ++x) {
                const float px = MIDDLE + (float(x) / CELLS - 0.5f) * SIDE;
                const float py = MIDDLE + (float(y) / CELLS - 0.5f) * SIDE;
                const bool paved = std::hypot(px - MIDDLE, py - MIDDLE) < 6.0f;
                const float shade = 0.8f + 0.4f * random();
                const GlyVec3 color = paved ? GlyVec3{0.27f * shade, 0.26f * shade, 0.23f * shade}
                                            : GlyVec3{0.16f * shade, 0.21f * shade, 0.15f * shade};
                vertices.push_back({{px, py, 0.0f}, {0.0f, 0.0f, 1.0f}, color, GLY_MATERIAL_GROUND});
            }
        }
        for (uint32_t y = 0; y < CELLS; ++y) {
            for (uint32_t x = 0; x < CELLS; ++x) {
                const uint32_t a = y * (CELLS + 1) + x;
                const uint32_t b = a + CELLS + 1;
                indices.insert(indices.end(), {a, a + 1, b, b, a + 1, b + 1});
            }
        }
        gly_batch_mesh(ground, vertices.data(), vertices.size(), indices.data(), indices.size());

        const float yaw = -0.78539816f;
        for (int i = -8; i <= 8; ++i) {
            if (i == 2 || i == 3) continue;
            const float height = 0.45f + random();
            gly_batch_block(ground, at(i * 0.95f, 4.2f, height * 0.5f), {0.45f, 0.3f, height * 0.5f}, yaw,
                            {0.32f, 0.32f, 0.34f}, GLY_MATERIAL_STONE);
        }
        const GlyVec3 wood = {0.46f, 0.33f, 0.2f};
        for (float right : {1.35f, 3.0f}) {
            const GlyRing post[] = {{at(right, 3.6f, 0.0f), 0.14f}, {at(right, 3.6f, 3.4f), 0.08f}};
            gly_batch_tube(ground, post, 2, wood, GLY_MATERIAL_WOOD);
        }
        const GlyRing bar[] = {{at(1.35f, 3.6f, 3.33f), 0.05f}, {at(3.0f, 3.6f, 3.33f), 0.05f}};
        gly_batch_tube(ground, bar, 2, wood, GLY_MATERIAL_WOOD);
        const GlyVec3 glows[] = {{0.35f, 0.9f, 1.0f}, {1.0f, 0.45f, 0.8f}};
        for (int i = 0; i < 2; ++i) {
            const GlyVec3 foot = at(i == 0 ? -3.6f : 3.7f, 2.8f, 0.0f);
            const GlyRing post[] = {{foot, 0.3f}, {add(foot, {0.0f, 0.0f, 1.7f}), 0.18f}};
            gly_batch_tube(ground, post, 2, {0.3f, 0.28f, 0.26f}, GLY_MATERIAL_STONE);
            gly_batch_blob(ground, add(foot, {0.0f, 0.0f, 2.0f}), {0.28f, 0.28f, 0.28f}, 0.0f, glows[i],
                           GLY_MATERIAL_GLOW);
        }
        for (int i = 0; i < 30; ++i) {
            const float right = -14.0f + 28.0f * random();
            const GlyVec3 foot = at(right, 6.0f + 8.0f * random(), 0.0f);
            const float girth = 0.18f + 0.24f * random();
            const GlyRing trunk[] = {{foot, girth * 1.6f},
                                     {add(foot, {0.0f, 0.0f, 0.8f}), girth},
                                     {add(foot, {random() - 0.5f, random() - 0.5f, 5.0f}), girth * 0.4f}};
            gly_batch_tube(ground, trunk, 3, {0.2f, 0.17f, 0.15f}, GLY_MATERIAL_WOOD);
        }
        for (int i = 0; i < 5000; ++i) {
            const float x = MIDDLE - 22.0f + 44.0f * random();
            const float y = MIDDLE - 22.0f + 44.0f * random();
            if (std::hypot(x - MIDDLE, y - MIDDLE) < 6.0f) continue;
            const float size = 0.2f + 0.2f * random();
            gly_batch_glyph(ground, {x, y, 0.0f}, "/|\\"[i % 3], size, random() - 0.5f, 0.22f,
                            {0.2f, 0.34f, 0.2f});
        }
    }

    void start(GlyApp *app) {
        build();
        const GlyChunk chunk = {{MIDDLE, MIDDLE}, ground};
        gly_load_world(app, &chunk, 1);
        gly_body_add_mesh(physics, ground);
        gly_audio_open(app, nullptr, 0);
        GlyLook look = gly_look_default();
        look.antialias = true;
        gly_set_look(app, &look);

        GlyBodyDef def = gly_body_def_default();
        def.kind = GLY_BODY_KINEMATIC;
        def.shape = GLY_SHAPE_CAPSULE;
        def.size = {0.35f, 0.35f, 0.55f};
        def.position = at(-4.0f, -0.8f, 0.91f);
        def.density = 8.0f;  // How hard he shoves.
        walker = gly_body_add(physics, &def);
        hang_banner();
        for (int i = 0; i < 14; ++i) drop_ball(1.0f + i * 0.7f);
    }

    // Models what moves, and gives where the walker's feet are.
    GlyVec3 model(GlyBatch *actors) {
        // Pure black is the engine's contact shadow.
        auto shadow = [actors](GlyVec3 p, float radius) {
            gly_batch_blob(actors, {p.x, p.y, 0.02f}, {radius, radius, 0.012f}, 0.0f, {0.0f, 0.0f, 0.0f},
                           GLY_MATERIAL_GLOW);
        };
        GlyVec3 position;
        GlyQuat rotation;
        // Between the physics' steps, but not for `--shot`.
        const auto pose = shot ? gly_body_transform : gly_body_smooth_transform;
        for (const Ball &ball : balls) {
            if (!pose(physics, ball.id, &position, &rotation)) continue;
            gly_batch_blob(actors, position, {ball.radius, ball.radius, ball.radius}, 0.0f, ball.color,
                           GLY_MATERIAL_CLOTH);
            shadow(position, ball.radius);
        }
        pose(physics, walker, &position, &rotation);
        const GlyVec3 foot = add(position, {0.0f, 0.0f, -0.9f});
        shadow(foot, 0.42f);
        for (float side : {-0.15f, 0.15f}) {
            const GlyRing leg[] = {{add(foot, {side, -side, 0.8f}), 0.13f}, {add(foot, {side, -side, 0.0f}), 0.09f}};
            gly_batch_tube(actors, leg, 2, {0.22f, 0.24f, 0.36f}, GLY_MATERIAL_CLOTH);
        }
        const GlyRing coat[] = {{add(foot, {0.0f, 0.0f, 0.75f}), 0.24f}, {add(foot, {0.0f, 0.0f, 1.42f}), 0.3f}};
        gly_batch_tube(actors, coat, 2, {0.85f, 0.16f, 0.1f}, GLY_MATERIAL_CLOTH);
        gly_batch_blob(actors, add(foot, {0.0f, 0.0f, 1.7f}), {0.2f, 0.2f, 0.23f}, 0.0f, {0.85f, 0.62f, 0.45f},
                       GLY_MATERIAL_FLESH);
        return foot;
    }

    void frame(GlyApp *app, GlyScene *scene) {
        GlyInput input;
        if (!gly_input(app, &input) || input.closing) return;
        if (input.frame == 0) start(app);

        // While the menu is open, the keys and the pad are its own.
        gly_ui_begin(app);
        const bool busy = gly_ui_wants_keys(app);
        auto held = [app, busy](GlyKey a, GlyKey b) {
            return !busy && (gly_key_down(app, a) || gly_key_down(app, b)) ? 1.0f : 0.0f;
        };
        auto pressed = [app, busy](GlyKey key) { return !busy && gly_key_pressed(app, key); };
        float right = held(GLY_KEY_D, GLY_KEY_RIGHT) - held(GLY_KEY_A, GLY_KEY_LEFT) + (busy ? 0.0f : input.pad.stick.x);
        float away = held(GLY_KEY_W, GLY_KEY_UP) - held(GLY_KEY_S, GLY_KEY_DOWN) + (busy ? 0.0f : input.pad.stick.y);
        float dt = input.dt, time = input.time;
        if (shot) {
            // The same picture every time: a fixed clock, and a walk into the balls.
            dt = STEP;
            time = input.frame * STEP;
            right = input.frame >= 90 && input.frame < 180 ? 1.0f : 0.0f;
            away = 0.0f;
            if (input.frame == SHOT_FRAME) {
                gly_save_frame(app, shot);
                gly_quit(app);
            }
            if (input.frame == 215) drop_ball(3.2f);
        }
        if (pressed(GLY_KEY_SPACE)) drop_ball(6.0f);
        // P shows where each frame's time goes, O measures what each switch of the look costs.
        static bool profiled = false;
        if (pressed(GLY_KEY_P)) gly_set_profile(app, profiled = !profiled);
        if (pressed(GLY_KEY_O)) {
            gly_set_profile(app, profiled = true);
            gly_compare(app);
        }
        const bool edit = pressed(GLY_KEY_C);
        const bool play = pressed(GLY_KEY_V);
        if ((edit || play) && flight) {
            gly_set_turn(app, 0.0f);
            gly_flight_free(flight);
            flight = nullptr;
        } else if (play) {
            std::ifstream file("flight.txt", std::ios::binary);
            const std::string text{std::istreambuf_iterator<char>(file), std::istreambuf_iterator<char>()};
            flight = gly_flight_load(reinterpret_cast<const uint8_t *>(text.data()), text.size());
            flown = 0.0f;
        }
        if (edit) gly_edit_flight(app, "flight.txt");
        if (pressed(GLY_KEY_ESCAPE)) gly_quit(app);
        if (pressed(GLY_KEY_M)) menu = true;

        const float length = std::hypot(right, away);
        const float speed = length > 0.0f ? 2.6f * dt / length : 0.0f;
        // Gusts from behind the wall: cloth hardly flutters in a steady wind.
        clock += dt;
        const float gust = gusts * (2.0f + 1.6f * std::sin(clock * 2.3f));
        const float side = gusts * 1.5f * std::sin(clock * 1.3f);
        gly_physics_wind(physics, {(side - gust) * DIAGONAL, (-side - gust) * DIAGONAL, 0.0f});
        gly_physics_step(physics, dt);
        gly_character_move(physics, walker,
                           {(right + away) * DIAGONAL * speed, (away - right) * DIAGONAL * speed, -4.0f * dt}, dt,
                           nullptr);
        GlyContact contact;
        while (gly_next_contact(physics, &contact))
            if (contact.started && !shot) gly_play(app, tap, 0.15f, 0.0f);

        const GlyVec3 foot = model(gly_layer(app, GLY_LAYER_ACTORS));
        const auto draw = shot ? gly_cloth_draw : gly_cloth_draw_smooth;
        draw(physics, banner, gly_layer(app, GLY_LAYER_ACTORS), {0.75f, 0.09f, 0.07f}, GLY_MATERIAL_CLOTH);
        const GlyVec3 lantern = add(foot, {0.45f, 0.1f, 0.95f});
        gly_batch_blob(gly_layer(app, GLY_LAYER_ACTORS), lantern, {0.11f, 0.11f, 0.11f}, 0.0f, {1.0f, 0.72f, 0.3f},
                       GLY_MATERIAL_GLOW);

        const char *words = "The lantern is lit. Something is still falling.";
        const float size = std::fmin(input.height, input.width) * 0.035f;
        const float x = (input.width - gly_text_width(GLY_FACE_TITLE, size, words)) * 0.5f;
        GlyBatch *ui = gly_layer(app, GLY_LAYER_UI);
        // A dark copy behind, so that it reads over anything.
        gly_batch_text(ui, {x - 2.0f, input.height * 0.08f - 2.0f}, GLY_FACE_TITLE, size, {0.0f, 0.0f, 0.0f}, words);
        gly_batch_text(ui, {x, input.height * 0.08f}, GLY_FACE_TITLE, size, {0.85f, 0.8f, 0.68f}, words);

        if (menu) {
            gly_ui_panel(app, {0.5f, 0.6f}, 32);
            gly_ui_slider(app, "Wind", &gusts, 0.0f, 3.0f, 0.1f);
            if (gly_ui_button(app, "Drop a ball")) drop_ball(6.0f);
            if (gly_ui_button(app, "Close") || gly_ui_back(app)) menu = false;
            gly_ui_panel_end(app);
        }
        gly_ui_end(app);

        scene->camera_target = at(0.0f, 0.8f, 0.8f);
        // Stands further off in a narrow window, so that the lamps stay in view.
        scene->zoom = 1.25f * std::fmax(0.55f, std::fmin(1.0f, input.width / input.height / 1.6f));
        scene->time = time;
        scene->player = foot;
        scene->lantern = lantern;
        scene->lantern_radius = 9.0f;
        scene->moonlight = 1.1f;
        scene->cut_away = 1.0f;
        if (flight) {
            gly_flight_at(app, flight, flown, scene);
            flown += dt;
            if (flown > gly_flight_duration(flight)) {
                gly_flight_free(flight);
                flight = nullptr;
                gly_set_turn(app, 0.0f);
            }
        }
    }
};

}  // namespace

int main(int argc, char **argv) {
    Demo demo;
    GlyConfig config = {"glyphlight demo", 1280, 720, false, true};
    if (argc > 1) {
        const bool sized = argc == 4 && std::sscanf(argv[3], "%dx%d", &config.width, &config.height) == 2;
        if (std::strcmp(argv[1], "--shot") != 0 || !(argc == 3 || sized)) {
            std::fprintf(stderr, "usage: demo [--shot <file.ppm> [<width>x<height>]]\n");
            return 2;
        }
        demo.shot = argv[2];
        config.resizable = false;
    }
    const GlyFrameFn frame = [](GlyApp *app, void *user, GlyScene *scene) {
        static_cast<Demo *>(user)->frame(app, scene);
    };
    return gly_run(&config, frame, &demo) ? 0 : 1;
}
