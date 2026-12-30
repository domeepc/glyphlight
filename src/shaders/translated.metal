//@ solid.vert 99ebbc7a5aca5b26
#pragma clang diagnostic ignored "-Wmissing-prototypes"
#pragma clang diagnostic ignored "-Wmissing-braces"

#include <metal_stdlib>
#include <simd/simd.h>

using namespace metal;

template<typename T, size_t Num>
struct spvUnsafeArray
{
    T elements[Num ? Num : 1];
    
    thread T& operator [] (size_t pos) thread
    {
        return elements[pos];
    }
    constexpr const thread T& operator [] (size_t pos) const thread
    {
        return elements[pos];
    }
    
    device T& operator [] (size_t pos) device
    {
        return elements[pos];
    }
    constexpr const device T& operator [] (size_t pos) const device
    {
        return elements[pos];
    }
    
    constexpr const constant T& operator [] (size_t pos) const constant
    {
        return elements[pos];
    }
    
    threadgroup T& operator [] (size_t pos) threadgroup
    {
        return elements[pos];
    }
    constexpr const threadgroup T& operator [] (size_t pos) const threadgroup
    {
        return elements[pos];
    }
};

struct Uniforms
{
    float4 u_view;
    float4 u_light;
    float4 u_player;
    float4 u_mood;
    float4 u_cell;
    float4 u_grid;
    float4 u_fx;
    float4 u_lamp;
    float4 u_sky;
    float4 u_turn;
    float4 u_toward;
    float4 u_direct;
    float4 u_open;
    float4 u_wind;
    float4 u_snow;
    float4 u_window;
    float4 u_tall;
    float4 u_hole;
    float4 u_air;
    float4 u_tiles[2];
    float4 u_rings[32];
    float4 u_plants;
    float4 u_treads[64];
    float4 u_shade;
    float4 u_span;
};

struct main0_out
{
    float3 v_pos [[user(locn0)]];
    float3 v_normal [[user(locn1)]];
    float4 v_color [[user(locn2)]];
    float4 gl_Position [[position]];
};

struct main0_in
{
    float3 pos [[attribute(0)]];
    float3 normal [[attribute(1)]];
    float4 color [[attribute(2)]];
    float4 joints [[attribute(3)]];
    float4 weights [[attribute(4)]];
    float2 figure [[attribute(5)]];
};

static inline __attribute__((always_inline))
float4 texel(thread const int& i, texture2d<float> u_bones, sampler u_bonesSmplr)
{
    return u_bones.read(uint2(int2(i & 2047, i >> 11)), 0);
}

static inline __attribute__((always_inline))
float3 rooted(thread const float3x3& of, thread float4& weights)
{
    return (of[0] + ((of[1] - of[0]) * weights.x)) + ((of[2] - of[0]) * weights.y);
}

static inline __attribute__((always_inline))
float3 unit(thread const float3& v, thread const float3& other)
{
    float d = dot(v, v);
    float3 _207;
    if (d > 0.0)
    {
        _207 = v * rsqrt(d);
    }
    else
    {
        _207 = other;
    }
    return _207;
}

static inline __attribute__((always_inline))
float3 square_to(thread const float3& v)
{
    float s = (v.z < 0.0) ? (-1.0) : 1.0;
    float a = (-1.0) / (s + v.z);
    return float3((v.x * v.y) * a, s + ((v.y * v.y) * a), -v.y);
}

static inline __attribute__((always_inline))
void grow(thread float3& at, thread float3& n, thread float4& paint, texture2d<float> u_bones, sampler u_bonesSmplr, thread float4& weights, thread float2& figure, thread float4& joints, thread float3& normal, thread float3& pos, thread float4& color)
{
    int first = int(figure.x);
    int param = first;
    float4 shape = texel(param, u_bones, u_bonesSmplr);
    int param_1 = first + 1;
    float4 dark = texel(param_1, u_bones, u_bonesSmplr);
    int param_2 = first + 2;
    float4 light = texel(param_2, u_bones, u_bonesSmplr);
    float3x3 corners;
    float3x3 normals;
    float3x3 colors;
    for (int k = 0; k < 3; k++)
    {
        int i = ((first + 3) + int(light.w)) + (3 * int(joints[k]));
        int param_3 = i;
        float4 corner = texel(param_3, u_bones, u_bonesSmplr);
        corners[k] = corner.xyz;
        int param_4 = i + 1;
        normals[k] = texel(param_4, u_bones, u_bonesSmplr).xyz;
        int param_5 = i + 2;
        colors[k] = texel(param_5, u_bones, u_bonesSmplr).xyz;
        if (k == 0)
        {
            paint.w = corner.w;
        }
    }
    float3x3 param_6 = corners;
    float3 root = rooted(param_6, weights);
    float3x3 param_7 = normals;
    float3 param_8 = rooted(param_7, weights);
    float3 param_9 = float3(0.0, 0.0, 1.0);
    float3 up = unit(param_8, param_9);
    float3 comb = ((corners[1] - corners[0]) * weights.z) + ((corners[2] - corners[0]) * weights.w);
    comb -= (up * dot(comb, up));
    float3 param_10 = up;
    float3 param_11 = comb;
    float3 param_12 = square_to(param_10);
    float3 along = unit(param_11, param_12);
    float3 across = cross(up, along);
    float3x3 param_13 = colors;
    float3 tint = rooted(param_13, weights) * normal.z;
    float len = shape.x;
    float thick = shape.y;
    float3 round_up = up;
    int joint = int(pos.x);
    int last = 2;
    spvUnsafeArray<float3, 4> path;
    float wide;
    float2 form;
    if (figure.y < 3.5)
    {
        float lean = length(comb);
        float clump = shape.w;
        float2 aside = normal.xy;
        float3 astray = (((along * color.x) + (across * color.y)) + (up * abs(color.z))) * shape.z;
        float3 param_14 = (up + ((along * lean) * 0.5)) + (astray * 0.5);
        float3 param_15 = up;
        float3 low = unit(param_14, param_15);
        float3 param_16 = ((up * 0.4000000059604644775390625) + (along * lean)) + astray;
        float3 param_17 = up;
        float3 high = unit(param_16, param_17);
        float3 gather = ((-(((across * aside.y) / float3(1.60000002384185791015625)) + ((along * aside.x) * 0.4000000059604644775390625))) * dark.w) * clump;
        int param_18 = (first + 3) + int(joints.w);
        float3 drift = texel(param_18, u_bones, u_bonesSmplr).xyz;
        len *= color.w;
        path[0] = root;
        path[1] = ((root + ((low * len) * 0.449999988079071044921875)) + (gather * 0.4000000059604644775390625)) + (drift * 0.300000011920928955078125);
        path[2] = ((path[1] + ((high * len) * 0.550000011920928955078125)) + (gather * 0.60000002384185791015625)) + (drift * 0.699999988079071044921875);
        path[3] = path[2];
        float _570;
        if (joint == 0)
        {
            _570 = 1.0;
        }
        else
        {
            _570 = (joint == 1) ? 0.800000011920928955078125 : 0.0;
        }
        wide = (thick * 0.5) * _570;
        form = float2(1.0, 0.449999988079071044921875);
        float rim = fast::min(length(aside), 1.2000000476837158203125);
        float deep = 1.0 - (((0.60000002384185791015625 * clump) * rim) * rim);
        float3 param_19 = up + ((((across * aside.y) + ((along * aside.x) * 0.60000002384185791015625)) * 0.89999997615814208984375) * clump);
        float3 param_20 = up;
        round_up = unit(param_19, param_20);
        float3 _631 = tint * mix(dark.xyz * deep, light.xyz * (0.5 + (0.5 * deep)), float3(float(joint) / 2.0));
        paint.x = _631.x;
        paint.y = _631.y;
        paint.z = _631.z;
    }
    else
    {
        last = 3;
        float3 param_21 = along + (up * 0.2199999988079071044921875);
        float3 param_22 = up;
        float3 way = unit(param_21, param_22);
        root += ((up * thick) * 0.039999999105930328369140625);
        path[0] = root;
        path[1] = root + ((way * len) * 0.550000011920928955078125);
        path[2] = root + ((way * len) * 0.85000002384185791015625);
        path[3] = root + (way * len);
        float _684;
        if (joint == 0)
        {
            _684 = 0.800000011920928955078125;
        }
        else
        {
            float _690;
            if (joint == 1)
            {
                _690 = 1.0;
            }
            else
            {
                _690 = (joint == 2) ? 0.60000002384185791015625 : 0.0;
            }
            _684 = _690;
        }
        wide = (thick * 0.62000000476837158203125) * _684;
        form = float2(0.300000011920928955078125, 0.699999988079071044921875);
        float3 _704;
        if (joint < 2)
        {
            _704 = dark.xyz;
        }
        else
        {
            _704 = light.xyz * ((joint == 2) ? 1.0 : 0.60000002384185791015625);
        }
        float3 _717 = tint * _704;
        paint.x = _717.x;
        paint.y = _717.y;
        paint.z = _717.z;
    }
    float3 param_23 = path[min((joint + 1), last)] - path[max((joint - 1), 0)];
    float3 param_24 = float3(0.0, 0.0, 1.0);
    float3 way_1 = unit(param_23, param_24);
    float3 param_25 = way_1;
    float3 param_26 = cross(way_1, round_up);
    float3 param_27 = square_to(param_25);
    float3 u = unit(param_26, param_27);
    float3 v = cross(u, way_1);
    at = path[joint] + (((u * pos.y) + ((v * pos.z) * form.x)) * wide);
    float3 param_28 = round_up + (((u * pos.y) + (v * pos.z)) * form.y);
    float3 param_29 = round_up;
    n = unit(param_28, param_29);
    float4 _790 = paint;
    float3 _794 = fast::max(_790.xyz, float3(0.0040000001899898052215576171875));
    paint.x = _794.x;
    paint.y = _794.y;
    paint.z = _794.z;
}

static inline __attribute__((always_inline))
void bend(thread float3& at, thread float3& n, thread float& row, texture2d<float> u_bones, sampler u_bonesSmplr, thread float4& weights, thread float2& figure, thread float4& joints)
{
    float4 x = float4(0.0);
    float4 y = float4(0.0);
    float4 z = float4(0.0);
    for (int k = 0; k < 4; k++)
    {
        if (weights[k] <= 0.0)
        {
            continue;
        }
        int i = int(figure.x) + (3 * int(joints[k]));
        int param = i;
        x += (texel(param, u_bones, u_bonesSmplr) * weights[k]);
        int param_1 = i + 1;
        y += (texel(param_1, u_bones, u_bonesSmplr) * weights[k]);
        int param_2 = i + 2;
        z += (texel(param_2, u_bones, u_bonesSmplr) * weights[k]);
    }
    at = float3(dot(x, float4(at, 1.0)), dot(y, float4(at, 1.0)), dot(z, float4(at, 1.0)));
    float3 a = float3(x.x, y.x, z.x);
    float3 b = float3(x.y, y.y, z.y);
    float3 c = float3(x.z, y.z, z.z);
    n = (((cross(b, c) * n.x) + (cross(c, a) * n.y)) + (cross(a, b) * n.z)) * ((dot(a, cross(b, c)) < 0.0) ? (-1.0) : 1.0);
    float3 param_3 = n;
    float3 param_4 = float3(0.0, 0.0, 1.0);
    n = unit(param_3, param_4);
    if ((figure.y > 1.5) && (row < 16.0))
    {
        row += 16.0;
    }
}

static inline __attribute__((always_inline))
float2 unturned(thread const float2& v, constant Uniforms& _74)
{
    return float2((v.x * _74.u_turn.x) + (v.y * _74.u_turn.y), (v.y * _74.u_turn.x) - (v.x * _74.u_turn.y));
}

static inline __attribute__((always_inline))
float3 iso(thread const float3& p, constant Uniforms& _74)
{
    float2 param = p.xy;
    float2 q = unturned(param, _74);
    float right = (q.x - q.y) * 0.707106769084930419921875;
    float away = (q.x + q.y) * 0.707106769084930419921875;
    float depth = ((((away * 0.865999996662139892578125) - (p.z * 0.5)) - _74.u_mood.w) / 40.0) * _74.u_tall.z;
    return float3(float2(right, (away * 0.5) + (p.z * 0.865999996662139892578125)) * _74.u_player.w, depth);
}

static inline __attribute__((always_inline))
float4 to_clip(thread const float3& iso_px, constant Uniforms& _74)
{
    return float4((((iso_px.xy - _74.u_view.xy) / _74.u_view.zw) * 2.0) - float2(1.0), iso_px.z, 1.0);
}

vertex main0_out main0(main0_in in [[stage_in]], constant Uniforms& _74 [[buffer(0)]], texture2d<float> u_bones [[texture(4)]], sampler u_bonesSmplr [[sampler(4)]])
{
    main0_out out = {};
    bool loose = false;
    float3 at = in.pos;
    float3 n = in.normal;
    float4 paint = in.color;
    if (in.figure.y > 2.5)
    {
        float3 param;
        float3 param_1;
        float4 param_2;
        grow(param, param_1, param_2, u_bones, u_bonesSmplr, in.weights, in.figure, in.joints, in.normal, in.pos, in.color);
        at = param;
        n = param_1;
        paint = param_2;
    }
    else
    {
        if (in.figure.y > 0.5)
        {
            float3 param_3 = at;
            float3 param_4 = n;
            float param_5 = paint.w;
            bend(param_3, param_4, param_5, u_bones, u_bonesSmplr, in.weights, in.figure, in.joints);
            at = param_3;
            n = param_4;
            paint.w = param_5;
        }
    }
    out.v_pos = at;
    out.v_normal = n;
    out.v_color = paint;
    float3 _1005;
    if (_74.u_grid.z > 1.5)
    {
        _1005 = float3(at.xy, (-0.4000000059604644775390625) - at.z);
    }
    else
    {
        _1005 = at;
    }
    float3 param_6 = _1005;
    float3 param_7 = iso(param_6, _74);
    out.gl_Position = to_clip(param_7, _74);
    bool _1027 = _74.u_grid.w > 1.5;
    bool _1033;
    if (_1027)
    {
        _1033 = paint.w < 16.0;
    }
    else
    {
        _1033 = _1027;
    }
    if (_1033)
    {
        out.gl_Position = float4(2.0, 2.0, 2.0, 1.0);
    }
    out.gl_Position.z = (out.gl_Position.z + out.gl_Position.w) * 0.5;       // Adjust clip-space for Metal
    out.gl_Position.y = -(out.gl_Position.y);    // Invert Y-axis for Metal
    return out;
}

//@ solid.frag e59bb766c6facd1b
#pragma clang diagnostic ignored "-Wmissing-prototypes"
#pragma clang diagnostic ignored "-Wmissing-braces"

#include <metal_stdlib>
#include <simd/simd.h>

using namespace metal;

template<typename T, size_t Num>
struct spvUnsafeArray
{
    T elements[Num ? Num : 1];
    
    thread T& operator [] (size_t pos) thread
    {
        return elements[pos];
    }
    constexpr const thread T& operator [] (size_t pos) const thread
    {
        return elements[pos];
    }
    
    device T& operator [] (size_t pos) device
    {
        return elements[pos];
    }
    constexpr const device T& operator [] (size_t pos) const device
    {
        return elements[pos];
    }
    
    constexpr const constant T& operator [] (size_t pos) const constant
    {
        return elements[pos];
    }
    
    threadgroup T& operator [] (size_t pos) threadgroup
    {
        return elements[pos];
    }
    constexpr const threadgroup T& operator [] (size_t pos) const threadgroup
    {
        return elements[pos];
    }
};

// Implementation of the GLSL mod() function, which is slightly different than Metal fmod()
template<typename Tx, typename Ty>
inline Tx mod(Tx x, Ty y)
{
    return x - y * floor(x / y);
}

struct Uniforms
{
    float4 u_view;
    float4 u_light;
    float4 u_player;
    float4 u_mood;
    float4 u_cell;
    float4 u_grid;
    float4 u_fx;
    float4 u_lamp;
    float4 u_sky;
    float4 u_turn;
    float4 u_toward;
    float4 u_direct;
    float4 u_open;
    float4 u_wind;
    float4 u_snow;
    float4 u_window;
    float4 u_tall;
    float4 u_hole;
    float4 u_air;
    float4 u_tiles[2];
    float4 u_rings[32];
    float4 u_plants;
    float4 u_treads[64];
    float4 u_shade;
    float4 u_span;
};

constant spvUnsafeArray<int, 16> _383 = spvUnsafeArray<int, 16>({ 0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5 });
constant spvUnsafeArray<float4, 5> _1840 = spvUnsafeArray<float4, 5>({ float4(0.939999997615814208984375, 0.3400000035762786865234375, 0.89999997615814208984375, 0.699999988079071044921875), float4(0.2599999904632568359375, 0.9700000286102294921875, 2.2999999523162841796875, 1.2999999523162841796875), float4(-0.769999980926513671875, 0.63999998569488525390625, 3.400000095367431640625, 1.60000002384185791015625), float4(0.63999998569488525390625, -0.769999980926513671875, 4.599999904632568359375, 2.099999904632568359375), float4(-0.17000000178813934326171875, -0.980000019073486328125, 6.099999904632568359375, 2.400000095367431640625) });
constant spvUnsafeArray<float, 5> _1848 = spvUnsafeArray<float, 5>({ 0.0500000007450580596923828125, 0.064999997615814208984375, 0.054999999701976776123046875, 0.04500000178813934326171875, 0.02999999932944774627685546875 });

struct main0_out
{
    float4 frag [[color(0)]];
};

struct main0_in
{
    float3 v_pos [[user(locn0)]];
    float3 v_normal [[user(locn1)]];
    float4 v_color [[user(locn2)]];
};

static inline __attribute__((always_inline))
int2 moon_size(constant Uniforms& _451, texture2d<float> u_moon, sampler u_moonSmplr)
{
    return int2(u_moon.get_width(), u_moon.get_height()) / int2(1, (_451.u_snow.z > 0.5) ? 2 : 1);
}

static inline __attribute__((always_inline))
int2 held(thread const int2& from, constant Uniforms& _451, texture2d<float> u_moon, sampler u_moonSmplr)
{
    return (from + int2(_451.u_window.zw)) % moon_size(_451, u_moon, u_moonSmplr);
}

static inline __attribute__((always_inline))
float damp(thread const float2& p, constant Uniforms& _451, texture2d<float> u_moon, sampler u_moonSmplr)
{
    int2 at = int2(floor(p / float2(0.125))) - int2(_451.u_window.xy);
    bool _1922 = any(at < int2(0));
    bool _1930;
    if (!_1922)
    {
        _1930 = any(at >= moon_size(_451, u_moon, u_moonSmplr));
    }
    else
    {
        _1930 = _1922;
    }
    if (_1930)
    {
        return 0.0;
    }
    int2 param = at;
    return u_moon.read(uint2(held(param, _451, u_moon, u_moonSmplr)), 0).w;
}

static inline __attribute__((always_inline))
float bayer(thread const float2& at)
{
    int2 p = int2(mod(at, float2(4.0)));
    int i = p.x + (p.y * 4);
    return (float(_383[i]) + 0.5) / 16.0;
}

static inline __attribute__((always_inline))
float2 unturned(thread const float2& v, constant Uniforms& _451)
{
    return float2((v.x * _451.u_turn.x) + (v.y * _451.u_turn.y), (v.y * _451.u_turn.x) - (v.x * _451.u_turn.y));
}

static inline __attribute__((always_inline))
float3 iso(thread const float3& p, constant Uniforms& _451)
{
    float2 param = p.xy;
    float2 q = unturned(param, _451);
    float right = (q.x - q.y) * 0.707106769084930419921875;
    float away = (q.x + q.y) * 0.707106769084930419921875;
    float depth = ((((away * 0.865999996662139892578125) - (p.z * 0.5)) - _451.u_mood.w) / 40.0) * _451.u_tall.z;
    return float3(float2(right, (away * 0.5) + (p.z * 0.865999996662139892578125)) * _451.u_player.w, depth);
}

static inline __attribute__((always_inline))
float opened(thread const float3& p, constant Uniforms& _451)
{
    float within = 1.0 - smoothstep(_451.u_hole.z - fast::min(2.5, _451.u_hole.z * 0.4000000059604644775390625), _451.u_hole.z, length(p.xy - _451.u_hole.xy));
    return (_451.u_air.x * within) * smoothstep(_451.u_hole.w, _451.u_hole.w + 1.0, p.z);
}

static inline __attribute__((always_inline))
float hash(thread float2& p)
{
    p = fract(p * float2(0.103100001811981201171875, 0.10300000011920928955078125));
    p += float2(dot(p, p.yx + float2(33.3300018310546875)));
    return fract(((p.x + p.y) * p.x) * 7.13000011444091796875);
}

static inline __attribute__((always_inline))
float _noise(thread const float2& p)
{
    float2 i = floor(p);
    float2 f = fract(p);
    f = (f * f) * (float2(3.0) - (f * 2.0));
    float2 param = i;
    float _412 = hash(param);
    float2 param_1 = i + float2(1.0, 0.0);
    float _419 = hash(param_1);
    float2 param_2 = i + float2(0.0, 1.0);
    float _427 = hash(param_2);
    float2 param_3 = i + float2(1.0);
    float _432 = hash(param_3);
    return mix(mix(_412, _419, f.x), mix(_427, _432, f.x), f.y);
}

static inline __attribute__((always_inline))
float puddles(thread const float2& p, thread const float& wet)
{
    float2 param = (p * 0.800000011920928955078125) + float2(11.0);
    float2 param_1 = (p * 2.2999999523162841796875) + float2(5.0);
    float2 param_2 = p * 6.5;
    float hollow = ((_noise(param) * 0.60000002384185791015625) + (_noise(param_1) * 0.25)) + (_noise(param_2) * 0.1500000059604644775390625);
    return smoothstep(0.5, 0.7200000286102294921875, hollow) * smoothstep(0.4000000059604644775390625, 1.0, wet);
}

static inline __attribute__((always_inline))
bool splashes(thread const float2& p, constant Uniforms& _451)
{
    bool _1982 = _451.u_open.w > 0.4000000059604644775390625;
    bool _1992;
    if (_1982)
    {
        float2 param = p;
        float param_1 = _451.u_open.w;
        _1992 = puddles(param, param_1) > 0.20000000298023223876953125;
    }
    else
    {
        _1992 = _1982;
    }
    return _1992;
}

static inline __attribute__((always_inline))
float3 rings(thread const float2& p, constant Uniforms& _451)
{
    float3 sum = float3(0.0);
    for (int i = 0; i < int(_451.u_snow.w); i++)
    {
        float4 r = _451.u_rings[i];
        float2 off = p - r.xy;
        float d = length(off);
        float behind = (r.z * 1.5) - d;
        bool _2031 = (behind < 0.0) || (behind > 1.60000002384185791015625);
        bool _2046;
        if (!_2031)
        {
            bool _2037 = r.w < 0.0;
            bool _2045;
            if (_2037)
            {
                float2 param = r.xy;
                _2045 = !splashes(param, _451);
            }
            else
            {
                _2045 = _2037;
            }
            _2046 = _2045;
        }
        else
        {
            _2046 = _2031;
        }
        if (_2046)
        {
            continue;
        }
        float left = 1.0 - (r.z / 2.599999904632568359375);
        float tall = ((((abs(r.w) * left) * sqrt(left)) * smoothstep(0.0, 0.25, behind)) * (1.0 - (behind / 1.60000002384185791015625))) / (0.699999988079071044921875 + (0.300000011920928955078125 * d));
        float turn = behind * 7.599999904632568359375;
        sum += (float3((off * ((-cos(turn)) * 0.449999988079071044921875)) / float2(fast::max(d, 0.100000001490116119384765625)), sin(turn)) * tall);
    }
    return sum;
}

static inline __attribute__((always_inline))
float2 waves(thread const float2& p, thread const float& t)
{
    float2 slope = float2(0.0);
    for (int i = 0; i < 5; i++)
    {
        float4 w = _1840[i];
        float2 param = (p * 0.449999988079071044921875) + float2(float(i) * 7.30000019073486328125);
        float bend = 1.60000002384185791015625 * _noise(param);
        slope += ((w.xy * _1848[i]) * cos((((dot(w.xy, p) * w.z) - (w.w * t)) + bend) + (float(i) * 1.89999997615814208984375)));
    }
    return slope;
}

static inline __attribute__((always_inline))
float moon_face(thread const float2& q)
{
    float2 param = (q * 1.25) + float2(5.30000019073486328125, 1.89999997615814208984375);
    float seas = smoothstep(0.449999988079071044921875, 0.60000002384185791015625, _noise(param));
    return smoothstep(1.2999999523162841796875, 1.16999995708465576171875, length(q)) * (1.0 - (0.62000000476837158203125 * seas));
}

static inline __attribute__((always_inline))
float tree_at(thread const int2& p, constant Uniforms& _451, texture2d<float> u_moon, sampler u_moonSmplr)
{
    int2 param = clamp(p - int2(_451.u_window.xy), int2(0), moon_size(_451, u_moon, u_moonSmplr) - int2(1));
    return u_moon.read(uint2(held(param, _451, u_moon, u_moonSmplr)), 0).z;
}

static inline __attribute__((always_inline))
float mirrored(thread const float2& q, constant Uniforms& _451, texture2d<float> u_moon, sampler u_moonSmplr)
{
    float2 at = (q / float2(0.125)) - float2(0.5);
    int2 i = int2(floor(at));
    float2 f = at - floor(at);
    int2 param = i;
    int2 param_1 = i + int2(1, 0);
    int2 param_2 = i + int2(0, 1);
    int2 param_3 = i + int2(1);
    return mix(mix(tree_at(param, _451, u_moon, u_moonSmplr), tree_at(param_1, _451, u_moon, u_moonSmplr), f.x), mix(tree_at(param_2, _451, u_moon, u_moonSmplr), tree_at(param_3, _451, u_moon, u_moonSmplr), f.x), f.y);
}

static inline __attribute__((always_inline))
float4 probe(thread const int3& at, texture2d<float> u_probes, sampler u_probesSmplr)
{
    int2 xy = int2(mod(float2(at.xy), float2(48.0)));
    float4 t = u_probes.read(uint2(int2(xy.x + (48 * clamp(at.z, 0, 5)), xy.y)), 0);
    return float4(t.xyz * t.xyz, t.w);
}

static inline __attribute__((always_inline))
float4 fine_probes(thread const float3& p, constant Uniforms& _451, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float3 at = ((p - float3(0.0, 0.0, _451.u_shade.z)) / float3(0.5, 0.5, 0.60000002384185791015625)) - float3(0.5);
    int3 i = int3(floor(at));
    float3 f = at - floor(at);
    int3 param = i;
    int3 param_1 = i + int3(1, 0, 0);
    int3 param_2 = i + int3(0, 1, 0);
    int3 param_3 = i + int3(1, 1, 0);
    float4 low = mix(mix(probe(param, u_probes, u_probesSmplr), probe(param_1, u_probes, u_probesSmplr), float4(f.x)), mix(probe(param_2, u_probes, u_probesSmplr), probe(param_3, u_probes, u_probesSmplr), float4(f.x)), float4(f.y));
    int3 param_4 = i + int3(0, 0, 1);
    int3 param_5 = i + int3(1, 0, 1);
    int3 param_6 = i + int3(0, 1, 1);
    int3 param_7 = i + int3(1);
    float4 high = mix(mix(probe(param_4, u_probes, u_probesSmplr), probe(param_5, u_probes, u_probesSmplr), float4(f.x)), mix(probe(param_6, u_probes, u_probesSmplr), probe(param_7, u_probes, u_probesSmplr), float4(f.x)), float4(f.y));
    return mix(low, high, float4(f.z));
}

static inline __attribute__((always_inline))
float4 deep_probe(thread const int3& at, texture2d<float> u_probes, sampler u_probesSmplr)
{
    int2 xy = int2(mod(float2(at.xy), float2(32.0)));
    int k = clamp(at.z, 0, 17);
    int2 layer = int2(k % 9, k / 9) * int2(32);
    float4 t = u_probes.read(uint2(((int2(0, 48) + layer) + xy)), 0);
    return float4(t.xyz * t.xyz, t.w);
}

static inline __attribute__((always_inline))
float4 deep_probes(thread const float3& p, constant Uniforms& _451, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float3 at = ((p - float3(0.0, 0.0, _451.u_shade.w)) / float3(2.0)) - float3(0.5);
    int3 i = int3(floor(at));
    float3 f = at - floor(at);
    int3 param = i;
    int3 param_1 = i + int3(1, 0, 0);
    int3 param_2 = i + int3(0, 1, 0);
    int3 param_3 = i + int3(1, 1, 0);
    float4 low = mix(mix(deep_probe(param, u_probes, u_probesSmplr), deep_probe(param_1, u_probes, u_probesSmplr), float4(f.x)), mix(deep_probe(param_2, u_probes, u_probesSmplr), deep_probe(param_3, u_probes, u_probesSmplr), float4(f.x)), float4(f.y));
    int3 param_4 = i + int3(0, 0, 1);
    int3 param_5 = i + int3(1, 0, 1);
    int3 param_6 = i + int3(0, 1, 1);
    int3 param_7 = i + int3(1);
    float4 high = mix(mix(deep_probe(param_4, u_probes, u_probesSmplr), deep_probe(param_5, u_probes, u_probesSmplr), float4(f.x)), mix(deep_probe(param_6, u_probes, u_probesSmplr), deep_probe(param_7, u_probes, u_probesSmplr), float4(f.x)), float4(f.y));
    return mix(low, high, float4(f.z));
}

static inline __attribute__((always_inline))
float4 probes(thread const float3& p, thread const float3& n, constant Uniforms& _451, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float inside = 1.0 - smoothstep(10.0, 11.5, length(p.xy - _451.u_fx.zw));
    float4 none = float4(0.0, 0.0, 0.0, 1.0);
    if (_451.u_tall.w < 0.5)
    {
        float4 _2402;
        if (inside <= 0.0)
        {
            _2402 = none;
        }
        else
        {
            float3 param = p;
            _2402 = mix(none, fine_probes(param, _451, u_probes, u_probesSmplr), float4(inside));
        }
        return _2402;
    }
    inside *= (1.0 - smoothstep(2.5, 3.2999999523162841796875, p.z - _451.u_shade.z));
    float2 off = abs(p.xy - _451.u_fx.zw);
    float edge = 1.0 - smoothstep(26.0, 30.0, fast::max(off.x, off.y));
    float4 _2451;
    if ((inside < 1.0) && (edge > 0.0))
    {
        float3 param_1 = p + (n * 0.699999988079071044921875);
        _2451 = mix(none, deep_probes(param_1, _451, u_probes, u_probesSmplr), float4(edge));
    }
    else
    {
        _2451 = none;
    }
    float4 far = _2451;
    float4 _2469;
    if (inside > 0.0)
    {
        float3 param_2 = p;
        _2469 = mix(far, fine_probes(param_2, _451, u_probes, u_probesSmplr), float4(inside));
    }
    else
    {
        _2469 = far;
    }
    return _2469;
}

static inline __attribute__((always_inline))
float open_sky(thread const float3& p, thread const float3& n, constant Uniforms& _451, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float3 param = p + (n * 0.300000011920928955078125);
    float3 param_1 = n;
    return smoothstep(0.300000011920928955078125, 0.699999988079071044921875, probes(param, param_1, _451, u_probes, u_probesSmplr).w);
}

static inline __attribute__((always_inline))
float2 turned(thread const float2& v, constant Uniforms& _451)
{
    return float2((v.x * _451.u_turn.x) - (v.y * _451.u_turn.y), (v.x * _451.u_turn.y) + (v.y * _451.u_turn.x));
}

static inline __attribute__((always_inline))
uint word(thread const int& i, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    uint4 b = uint4((u_lantern.read(uint2(int2(i % 512, 704 + (i / 512))), 0) * 255.0) + float4(0.5));
    return ((b.x | (b.y << uint(8))) | (b.z << uint(16))) | (b.w << uint(24));
}

static inline __attribute__((always_inline))
int2 listed(thread const int& g, thread const float2& p, constant Uniforms& _451, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float4 t = _451.u_tiles[g];
    int across = int(t.w);
    if (across == 0)
    {
        return int2(0);
    }
    float2 at = floor(p / float2(t.z)) - t.xy;
    bool _723 = any(at < float2(0.0));
    bool _733;
    if (!_723)
    {
        _733 = any(at >= float2(float(across)));
    }
    else
    {
        _733 = _723;
    }
    if (_733)
    {
        return int2(0);
    }
    int i = ((g * 1025) + (int(at.y) * across)) + int(at.x);
    int param = i;
    int param_1 = i + 1;
    return int2(int(word(param, u_lantern, u_lanternSmplr)), int(word(param_1, u_lantern, u_lanternSmplr)));
}

static inline __attribute__((always_inline))
int lamp_of(thread const int& k, thread float4& at, thread float4& colour, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    int param = k;
    int slot = int(word(param, u_lantern, u_lanternSmplr));
    int from = 2050 + (8 * slot);
    int param_1 = from;
    int param_2 = from + 1;
    int param_3 = from + 2;
    int param_4 = from + 3;
    at = as_type<float4>(uint4(word(param_1, u_lantern, u_lanternSmplr), word(param_2, u_lantern, u_lanternSmplr), word(param_3, u_lantern, u_lanternSmplr), word(param_4, u_lantern, u_lanternSmplr)));
    int param_5 = from + 4;
    int param_6 = from + 5;
    int param_7 = from + 6;
    int param_8 = from + 7;
    colour = as_type<float4>(uint4(word(param_5, u_lantern, u_lanternSmplr), word(param_6, u_lantern, u_lanternSmplr), word(param_7, u_lantern, u_lanternSmplr), word(param_8, u_lantern, u_lanternSmplr)));
    return slot;
}

static inline __attribute__((always_inline))
float2 map_size(constant Uniforms& _451)
{
    return float2(256.0, 64.0) * ((_451.u_shade.x > 0.5) ? 2.0 : 1.0);
}

static inline __attribute__((always_inline))
float2 toward_at(thread const float3& dir, constant Uniforms& _451)
{
    return (float2(precise::atan2(dir.y, dir.x) / 6.283185482025146484375, 0.5 + ((0.5 * sign(dir.z)) * sqrt(abs(dir.z)))) * map_size(_451)) - float2(0.5);
}

static inline __attribute__((always_inline))
int2 block(thread const int& map, constant Uniforms& _451, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    int across = int2(u_lantern.get_width(), u_lantern.get_height()).x / 512;
    return int2((map % across) * 512, int(_451.u_air.z) + ((map / across) * 288));
}

static inline __attribute__((always_inline))
float4 map_at(thread const float2& at, thread const int& map, thread const int& panes, constant Uniforms& _451, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float2 size = map_size(_451);
    int2 p = int2(int(mod(at.x, size.x)), int(fast::clamp(at.y, 0.0, size.y - 1.0)));
    int param = map;
    return u_lantern.read(uint2(((block(param, _451, u_lantern, u_lanternSmplr) + p) + int2(0, panes * 128))), 0);
}

static inline __attribute__((always_inline))
float sixteen(thread const float2& rg)
{
    return ((rg.x * 65280.0) + (rg.y * 255.0)) / 65535.0;
}

static inline __attribute__((always_inline))
float2 held_at(thread const float2& at, thread const int& map, thread const float& far, constant Uniforms& _451, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float2 param = at;
    int param_1 = map;
    int param_2 = 0;
    float4 t = map_at(param, param_1, param_2, _451, u_lantern, u_lanternSmplr);
    float2 param_3 = t.xy;
    float2 param_4 = t.zw;
    return float2(sixteen(param_3), sixteen(param_4)) * far;
}

static inline __attribute__((always_inline))
float past(thread const float2& at, thread const float& d, thread const int& map, thread const float& far, constant Uniforms& _451, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float2 param = at;
    int param_1 = map;
    float param_2 = far;
    float b = held_at(param, param_1, param_2, _451, u_lantern, u_lanternSmplr).x;
    return 1.0 - smoothstep(b + 0.0500000007450580596923828125, b + 0.300000011920928955078125, d);
}

static inline __attribute__((always_inline))
float3 glints(thread const float3& p, thread const float3& n, thread const float3& view, thread const float& sharp, constant Uniforms& _451, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float3 sum = float3(0.0);
    int param = 0;
    float2 param_1 = p.xy;
    int2 some = listed(param, param_1, _451, u_lantern, u_lanternSmplr);
    float4 param_3;
    float4 param_4;
    for (int k = some.x; k < some.y; k++)
    {
        int param_2 = k;
        int _1322 = lamp_of(param_2, param_3, param_4, u_lantern, u_lanternSmplr);
        float4 at = param_3;
        float4 colour = param_4;
        int i = _1322;
        float3 to = at.xyz - p;
        float d = length(to);
        if (d >= at.w)
        {
            continue;
        }
        float3 toward = to / float3(fast::max(d, 0.001000000047497451305389404296875));
        float shine = powr(fast::max(dot(reflect(-view, n), toward), 0.0), sharp) * (1.0 - (d / at.w));
        if (shine > 0.00200000009499490261077880859375)
        {
            float3 param_5 = -toward;
            float2 param_6 = toward_at(param_5, _451);
            float param_7 = d;
            int param_8 = i + 1;
            float param_9 = colour.w;
            sum += ((colour.xyz * shine) * past(param_6, param_7, param_8, param_9, _451, u_lantern, u_lanternSmplr));
        }
    }
    return sum;
}

static inline __attribute__((always_inline))
float air_at(thread const int3& cell, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    int2 xy = int2(mod(float2(cell.xy), float2(96.0)));
    int k = int(mod(float(cell.z), 24.0));
    int2 tile = int2((k / 4) % 3, (k / 4) / 3) * int2(96);
    return u_lantern.read(uint2(((tile + xy) + int2(0, 512))), 0)[k & 3];
}

static inline __attribute__((always_inline))
float unshut(thread const float3& p, thread const float3& n, constant Uniforms& _451, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float low = _451.u_shade.y;
    float top = low + 6.0;
    float inside = (1.0 - smoothstep(10.0, 11.5, length(p.xy - _451.u_fx.zw))) * (1.0 - smoothstep(top - 1.5, top - 0.5, p.z));
    if (inside <= 0.0)
    {
        return 1.0;
    }
    float3 at = ((p + (n * 0.25)) / float3(0.25)) - float3(0.5);
    at.z = fast::clamp(at.z, low / 0.25, (top / 0.25) - 1.00100004673004150390625);
    int3 i = int3(floor(at));
    float3 f = at - floor(at);
    float open = 0.0;
    for (int c = 0; c < 8; c++)
    {
        int3 corner = int3(c & 1, (c >> 1) & 1, c >> 2);
        float3 w = mix(float3(1.0) - f, f, float3(corner));
        int3 param = i + corner;
        open += (((w.x * w.y) * w.z) * air_at(param, u_lantern, u_lanternSmplr));
    }
    return mix(1.0, fast::min(open / 0.64296305179595947265625, 1.0), inside);
}

static inline __attribute__((always_inline))
float2 slanted(thread const float3& p, constant Uniforms& _451)
{
    return p.xy - ((_451.u_toward.xy / float2(_451.u_toward.z)) * (p.z - _451.u_span.y));
}

static inline __attribute__((always_inline))
int asked(thread const int& of, constant Uniforms& _451)
{
    int _2520;
    if (_451.u_grid.z > 0.5)
    {
        _2520 = of / 2;
    }
    else
    {
        _2520 = of;
    }
    return _2520;
}

static inline __attribute__((always_inline))
float2 point_in(thread const int& i, thread const float& far)
{
    float turn = float(i) * 2.399962902069091796875;
    return float2(cos(turn), sin(turn)) * far;
}

static inline __attribute__((always_inline))
float4 cast_at(thread const int2& at, constant Uniforms& _451, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float3 param = float3(_451.u_fx.zw, _451.u_span.w);
    float2 middle = slanted(param, _451);
    if (any(abs(float2(at) - (middle / float2(0.0625))) > float2(254.0)))
    {
        return float4(0.0);
    }
    return u_lantern.read(uint2(int2(mod(float2(at), float2(512.0)))), 0);
}

static inline __attribute__((always_inline))
float low_at(thread const int2& at, thread const bool& figures, constant Uniforms& _451, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_moon, sampler u_moonSmplr)
{
    if (figures)
    {
        int2 param = at;
        float2 param_1 = cast_at(param, _451, u_lantern, u_lanternSmplr).xy;
        return (sixteen(param_1) * _451.u_tall.x) + _451.u_span.x;
    }
    int2 i = at - int2(_451.u_window.xy);
    bool _2569 = any(i < int2(0));
    bool _2577;
    if (!_2569)
    {
        _2577 = any(i >= moon_size(_451, u_moon, u_moonSmplr));
    }
    else
    {
        _2577 = _2569;
    }
    if (_2577)
    {
        return _451.u_span.x;
    }
    int2 param_2 = i;
    float2 param_3 = u_moon.read(uint2(held(param_2, _451, u_moon, u_moonSmplr)), 0).xy;
    return (sixteen(param_3) * _451.u_tall.x) + _451.u_span.x;
}

static inline __attribute__((always_inline))
float over(thread const int2& at, thread const float2& g, thread const float& z, thread const float2& tilt, thread const bool& figures, constant Uniforms& _451, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_moon, sampler u_moonSmplr)
{
    float2 off = ((float2(at) + float2(0.5)) * (figures ? 0.0625 : 0.125)) - g;
    int2 param = at;
    bool param_1 = figures;
    return (low_at(param, param_1, _451, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr) - z) - fast::clamp(dot(tilt, off), -1.0, 1.0);
}

static inline __attribute__((always_inline))
float sun_part(thread const float2& g, thread const float& z, thread const float2& tilt, thread const bool& figures, constant Uniforms& _451, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_moon, sampler u_moonSmplr)
{
    float texel = figures ? 0.0625 : 0.125;
    float sum = 0.0;
    float count = 0.0;
    int param = 12;
    int looks = asked(param, _451);
    int param_1 = 8;
    int taps = asked(param_1, _451);
    for (int i = 0; i < looks; i++)
    {
        int param_2 = i;
        float param_3 = (1.10000002384185791015625 * (float(i) + 0.5)) / float(looks);
        float2 at = g + point_in(param_2, param_3);
        int2 param_4 = int2(floor(at / float2(texel)));
        float2 param_5 = g;
        float param_6 = z;
        float2 param_7 = tilt;
        bool param_8 = figures;
        float gap = over(param_4, param_5, param_6, param_7, param_8, _451, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr);
        if (gap > 0.07999999821186065673828125)
        {
            sum += gap;
            count += 1.0;
        }
    }
    if (count == 0.0)
    {
        return 1.0;
    }
    float wide = fast::clamp(((sum / count) / _451.u_toward.z) * 0.0599999986588954925537109375, texel, 1.10000002384185791015625);
    float seen = 0.0;
    for (int i_1 = 0; i_1 < taps; i_1++)
    {
        int param_9 = i_1;
        float param_10 = wide * sqrt((float(i_1) + 0.5) / float(taps));
        float2 at_1 = ((g + point_in(param_9, param_10)) / float2(texel)) - float2(0.5);
        float2 f = fract(at_1);
        int2 p = int2(floor(at_1));
        int2 param_11 = p;
        float2 param_12 = g;
        float param_13 = z;
        float2 param_14 = tilt;
        bool param_15 = figures;
        int2 param_16 = p + int2(1, 0);
        float2 param_17 = g;
        float param_18 = z;
        float2 param_19 = tilt;
        bool param_20 = figures;
        int2 param_21 = p + int2(0, 1);
        float2 param_22 = g;
        float param_23 = z;
        float2 param_24 = tilt;
        bool param_25 = figures;
        int2 param_26 = p + int2(1);
        float2 param_27 = g;
        float param_28 = z;
        float2 param_29 = tilt;
        bool param_30 = figures;
        float4 gaps = float4(over(param_11, param_12, param_13, param_14, param_15, _451, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr), over(param_16, param_17, param_18, param_19, param_20, _451, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr), over(param_21, param_22, param_23, param_24, param_25, _451, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr), over(param_26, param_27, param_28, param_29, param_30, _451, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr));
        float4 clear = float4(1.0) - smoothstep(float4(0.039999999105930328369140625), float4(0.100000001490116119384765625), gaps);
        seen += mix(mix(clear.x, clear.y, f.x), mix(clear.z, clear.w, f.x), f.y);
    }
    return seen / float(taps);
}

static inline __attribute__((always_inline))
float past_smoke(thread const float4& texel, thread const float& z, constant Uniforms& _451)
{
    float high = (texel.w * _451.u_tall.x) + _451.u_span.x;
    return 1.0 - (texel.z * smoothstep(0.300000011920928955078125, -0.300000011920928955078125, z - high));
}

static inline __attribute__((always_inline))
float sun_seen(thread float3& p, thread const float3& n, constant Uniforms& _451, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_moon, sampler u_moonSmplr)
{
    p += (n * 0.039999999105930328369140625);
    float2 slant = _451.u_toward.xy / float2(_451.u_toward.z);
    float3 param = p;
    float2 g = slanted(param, _451);
    float2 tilt = (-n.xy) / float2(fast::max(dot(n, float3(slant, 1.0)), 0.1500000059604644775390625));
    float2 param_1 = g;
    float param_2 = p.z;
    float2 param_3 = tilt;
    bool param_4 = false;
    float2 param_5 = g;
    float param_6 = p.z;
    float2 param_7 = tilt;
    bool param_8 = true;
    float seen = fast::min(sun_part(param_1, param_2, param_3, param_4, _451, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr), sun_part(param_5, param_6, param_7, param_8, _451, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr));
    int2 param_9 = int2(floor(g / float2(0.0625)));
    float4 param_10 = cast_at(param_9, _451, u_lantern, u_lanternSmplr);
    float param_11 = p.z;
    return seen * past_smoke(param_10, param_11, _451);
}

static inline __attribute__((always_inline))
float under_moon(thread const int2& at, thread const float& z, constant Uniforms& _451, texture2d<float> u_moon, sampler u_moonSmplr)
{
    int2 param = at;
    float2 param_1 = u_moon.read(uint2(held(param, _451, u_moon, u_moonSmplr)), 0).xy;
    float low = (sixteen(param_1) * _451.u_tall.x) + _451.u_span.x;
    return smoothstep(-0.300000011920928955078125, -0.0599999986588954925537109375, z - low);
}

static inline __attribute__((always_inline))
float world_seen(thread const float3& p, constant Uniforms& _451, texture2d<float> u_moon, sampler u_moonSmplr)
{
    float3 param = p;
    float2 at = (slanted(param, _451) / float2(0.125)) - float2(0.5);
    int2 i = int2(floor(at)) - int2(_451.u_window.xy);
    bool _1459 = any(i < int2(0));
    bool _1469;
    if (!_1459)
    {
        _1469 = any((i + int2(1)) >= moon_size(_451, u_moon, u_moonSmplr));
    }
    else
    {
        _1469 = _1459;
    }
    if (_1469)
    {
        return 1.0;
    }
    float2 f = at - floor(at);
    int2 param_1 = i;
    float param_2 = p.z;
    int2 param_3 = i + int2(1, 0);
    float param_4 = p.z;
    int2 param_5 = i + int2(0, 1);
    float param_6 = p.z;
    int2 param_7 = i + int2(1);
    float param_8 = p.z;
    return mix(mix(under_moon(param_1, param_2, _451, u_moon, u_moonSmplr), under_moon(param_3, param_4, _451, u_moon, u_moonSmplr), f.x), mix(under_moon(param_5, param_6, _451, u_moon, u_moonSmplr), under_moon(param_7, param_8, _451, u_moon, u_moonSmplr), f.x), f.y);
}

static inline __attribute__((always_inline))
float moon_seen(thread const float3& p, constant Uniforms& _451, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_moon, sampler u_moonSmplr)
{
    float3 param = p;
    float seen = world_seen(param, _451, u_moon, u_moonSmplr);
    if ((_451.u_shade.x < 0.5) || (seen <= 0.0))
    {
        return seen;
    }
    float3 param_1 = p;
    int2 param_2 = int2(floor(slanted(param_1, _451) / float2(0.0625)));
    float4 t = cast_at(param_2, _451, u_lantern, u_lanternSmplr);
    float2 param_3 = t.xy;
    float4 param_4 = t;
    float param_5 = p.z;
    return (seen * smoothstep(-0.20000000298023223876953125, -0.0500000007450580596923828125, (p.z - (sixteen(param_3) * _451.u_tall.x)) - _451.u_span.x)) * past_smoke(param_4, param_5, _451);
}

static inline __attribute__((always_inline))
float cloud(thread const float2& p, constant Uniforms& _451)
{
    float2 q = (p - (float2(0.3499999940395355224609375, 0.20000000298023223876953125) * _451.u_mood.x)) - (_451.u_wind.zw * 0.60000002384185791015625);
    float2 param = q * 0.07500000298023223876953125;
    float2 param_1 = (q * 0.189999997615814208984375) + float2(17.0);
    return smoothstep(0.4199999868869781494140625, 0.660000026226043701171875, (_noise(param) * 0.75) + (_noise(param_1) * 0.25));
}

static inline __attribute__((always_inline))
float3 dye(thread const float2& ba)
{
    int n = (int((ba.x * 255.0) + 0.5) * 256) + int((ba.y * 255.0) + 0.5);
    return float3(float(n >> 11) / 31.0, float((n >> 5) & 63) / 63.0, float(n & 31) / 31.0);
}

static inline __attribute__((always_inline))
float4 past_pane(thread const int2& at, thread const float& z, constant Uniforms& _451, texture2d<float> u_moon, sampler u_moonSmplr)
{
    int2 param = at;
    float4 t = u_moon.read(uint2((held(param, _451, u_moon, u_moonSmplr) + int2(0, moon_size(_451, u_moon, u_moonSmplr).y))), 0);
    float2 param_1 = t.xy;
    float pane = (sixteen(param_1) * _451.u_tall.x) + _451.u_span.x;
    float below = 1.0 - smoothstep(-0.300000011920928955078125, -0.0599999986588954925537109375, z - pane);
    float2 param_2 = t.zw;
    return float4(mix(float3(1.0), dye(param_2), float3(below)), below);
}

static inline __attribute__((always_inline))
float4 moon_stained(thread const float3& p, constant Uniforms& _451, texture2d<float> u_moon, sampler u_moonSmplr)
{
    if (_451.u_snow.z < 0.5)
    {
        return float4(1.0, 1.0, 1.0, 0.0);
    }
    float3 param = p;
    float2 at = (slanted(param, _451) / float2(0.125)) - float2(0.5);
    int2 i = int2(floor(at)) - int2(_451.u_window.xy);
    bool _1695 = any(i < int2(0));
    bool _1705;
    if (!_1695)
    {
        _1705 = any((i + int2(1)) >= moon_size(_451, u_moon, u_moonSmplr));
    }
    else
    {
        _1705 = _1695;
    }
    if (_1705)
    {
        return float4(1.0, 1.0, 1.0, 0.0);
    }
    float2 f = at - floor(at);
    int2 param_1 = i;
    float param_2 = p.z;
    int2 param_3 = i + int2(1, 0);
    float param_4 = p.z;
    int2 param_5 = i + int2(0, 1);
    float param_6 = p.z;
    int2 param_7 = i + int2(1);
    float param_8 = p.z;
    return mix(mix(past_pane(param_1, param_2, _451, u_moon, u_moonSmplr), past_pane(param_3, param_4, _451, u_moon, u_moonSmplr), float4(f.x)), mix(past_pane(param_5, param_6, _451, u_moon, u_moonSmplr), past_pane(param_7, param_8, _451, u_moon, u_moonSmplr), float4(f.x)), float4(f.y));
}

static inline __attribute__((always_inline))
float3 way_of(thread const float2& at, constant Uniforms& _451)
{
    float2 s = (at + float2(0.5)) / map_size(_451);
    float y = (s.y * 2.0) - 1.0;
    float z = y * abs(y);
    float turn = s.x * 6.283185482025146484375;
    return float3(float2(cos(turn), sin(turn)) * sqrt(fast::max(1.0 - (z * z), 0.0)), z);
}

static inline __attribute__((always_inline))
float behind(thread const float2& at, thread const float3& dir, thread const float& d, thread const float3& n, thread const int& map, thread const float& far, constant Uniforms& _451, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float faces = dot(n, dir);
    float2 param = at;
    float there = dot(n, way_of(param, _451));
    float _2949;
    if ((faces < (-0.02999999932944774627685546875)) && (there < (-0.00999999977648258209228515625)))
    {
        _2949 = fast::clamp((d * faces) / there, d * 0.60000002384185791015625, d * 1.7000000476837158203125);
    }
    else
    {
        _2949 = d;
    }
    float to = _2949;
    float2 param_1 = at;
    int param_2 = map;
    float param_3 = far;
    return to - held_at(param_1, param_2, param_3, _451, u_lantern, u_lanternSmplr).x;
}

static inline __attribute__((always_inline))
float lamp_soft(thread const float3& dir, thread const float& d, thread const float3& n, thread const int& map, thread const float& far, constant Uniforms& _451, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float3 param = dir;
    float2 param_1 = floor(toward_at(param, _451) + float2(0.5));
    int param_2 = map;
    float param_3 = far;
    float2 here = held_at(param_1, param_2, param_3, _451, u_lantern, u_lanternSmplr);
    bool _2995 = here.y < (far * 0.999000012874603271484375);
    bool _3003;
    if (_2995)
    {
        _3003 = d > (here.y + 0.0500000007450580596923828125);
    }
    else
    {
        _3003 = _2995;
    }
    float through = _3003 ? 0.4000000059604644775390625 : 1.0;
    float3 param_4 = dir;
    float2 at = (((toward_at(param_4, _451) + float2(0.5)) / map_size(_451)) * float2(64.0, 32.0)) - float2(0.5);
    float2 f = fract(at);
    for (int i = 0; i < 4; i++)
    {
        float2 c = float2(float(i & 1), float(i >> 1));
        float2 p = floor(at) + c;
        float2 w = mix(float2(1.0) - f, f, c);
        int2 q = int2(int(mod(p.x, 64.0)), int(fast::clamp(p.y, 0.0, 31.0)));
        int param_5 = map;
        float2 smoke = u_lantern.read(uint2(((block(param_5, _451, u_lantern, u_lanternSmplr) + q) + int2(0, 256))), 0).xy;
        through -= ((((through * w.x) * w.y) * smoke.x) * smoothstep(-0.300000011920928955078125, 0.300000011920928955078125, d - (smoke.y * far)));
    }
    float3 _3097;
    if (abs(dir.z) < 0.89999997615814208984375)
    {
        _3097 = cross(dir, float3(0.0, 0.0, 1.0));
    }
    else
    {
        _3097 = cross(dir, float3(1.0, 0.0, 0.0));
    }
    float3 u = fast::normalize(_3097);
    float3 v = cross(dir, u);
    float sum = 0.0;
    float count = 0.0;
    int param_6 = 12;
    int looks = asked(param_6, _451);
    int param_7 = 8;
    int taps = asked(param_7, _451);
    for (int i_1 = 0; i_1 < looks; i_1++)
    {
        int param_8 = i_1;
        float param_9 = (0.300000011920928955078125 * float(i_1)) / float(looks);
        float2 off = point_in(param_8, param_9);
        float3 param_10 = fast::normalize((dir + (u * off.x)) + (v * off.y));
        float2 at_1 = floor(toward_at(param_10, _451) + float2(0.5));
        float2 param_11 = at_1;
        float3 param_12 = dir;
        float param_13 = d;
        float3 param_14 = n;
        int param_15 = map;
        float param_16 = far;
        float gap = behind(param_11, param_12, param_13, param_14, param_15, param_16, _451, u_lantern, u_lanternSmplr);
        if (gap > 0.0599999986588954925537109375)
        {
            sum += (d - gap);
            count += 1.0;
        }
    }
    if (count == 0.0)
    {
        return through;
    }
    float b = fast::max(sum / count, 0.20000000298023223876953125);
    float wide = fast::clamp(0.1500000059604644775390625 * ((1.0 / b) - (1.0 / d)), 6.283185482025146484375 / map_size(_451).x, 0.300000011920928955078125);
    float seen = 0.0;
    for (int i_2 = 0; i_2 < taps; i_2++)
    {
        int param_17 = i_2;
        float param_18 = wide * sqrt((float(i_2) + 0.5) / float(taps));
        float2 off_1 = point_in(param_17, param_18);
        float3 param_19 = fast::normalize((dir + (u * off_1.x)) + (v * off_1.y));
        float2 at_2 = toward_at(param_19, _451);
        float2 p_1 = floor(at_2);
        float2 f_1 = at_2 - p_1;
        float2 param_20 = p_1;
        float3 param_21 = dir;
        float param_22 = d;
        float3 param_23 = n;
        int param_24 = map;
        float param_25 = far;
        float2 param_26 = p_1 + float2(1.0, 0.0);
        float3 param_27 = dir;
        float param_28 = d;
        float3 param_29 = n;
        int param_30 = map;
        float param_31 = far;
        float2 param_32 = p_1 + float2(0.0, 1.0);
        float3 param_33 = dir;
        float param_34 = d;
        float3 param_35 = n;
        int param_36 = map;
        float param_37 = far;
        float2 param_38 = p_1 + float2(1.0);
        float3 param_39 = dir;
        float param_40 = d;
        float3 param_41 = n;
        int param_42 = map;
        float param_43 = far;
        float4 gaps = float4(behind(param_20, param_21, param_22, param_23, param_24, param_25, _451, u_lantern, u_lanternSmplr), behind(param_26, param_27, param_28, param_29, param_30, param_31, _451, u_lantern, u_lanternSmplr), behind(param_32, param_33, param_34, param_35, param_36, param_37, _451, u_lantern, u_lanternSmplr), behind(param_38, param_39, param_40, param_41, param_42, param_43, _451, u_lantern, u_lanternSmplr));
        float4 clear = float4(1.0) - smoothstep(float4(0.0199999995529651641845703125), float4(0.100000001490116119384765625), gaps);
        seen += mix(mix(clear.x, clear.y, f_1.x), mix(clear.z, clear.w, f_1.x), f_1.y);
    }
    return (seen / float(taps)) * through;
}

static inline __attribute__((always_inline))
float map_seen(thread const float3& dir, thread const float& d, thread const int& map, thread const float& far, constant Uniforms& _451, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float3 param = dir;
    float2 at = toward_at(param, _451);
    float2 mid = floor(at + float2(0.5));
    float2 param_1 = mid;
    int param_2 = map;
    float param_3 = far;
    float2 here = held_at(param_1, param_2, param_3, _451, u_lantern, u_lanternSmplr);
    bool _898 = here.y < (far * 0.999000012874603271484375);
    bool _906;
    if (_898)
    {
        _906 = d > (here.y + 0.0500000007450580596923828125);
    }
    else
    {
        _906 = _898;
    }
    float through = _906 ? 0.4000000059604644775390625 : 1.0;
    float2 param_4 = mid + float2(3.0, 0.0);
    int param_5 = map;
    float param_6 = far;
    float2 param_7 = mid - float2(3.0, 0.0);
    int param_8 = map;
    float param_9 = far;
    float2 param_10 = mid + float2(0.0, 3.0);
    int param_11 = map;
    float param_12 = far;
    float2 param_13 = mid - float2(0.0, 3.0);
    int param_14 = map;
    float param_15 = far;
    float b = fast::min(here.x, fast::min(fast::min(held_at(param_4, param_5, param_6, _451, u_lantern, u_lanternSmplr).x, held_at(param_7, param_8, param_9, _451, u_lantern, u_lanternSmplr).x), fast::min(held_at(param_10, param_11, param_12, _451, u_lantern, u_lanternSmplr).x, held_at(param_13, param_14, param_15, _451, u_lantern, u_lanternSmplr).x)));
    if (d <= (b + 0.0500000007450580596923828125))
    {
        return through;
    }
    float spread = fast::clamp(((d - b) / fast::max(b, 0.100000001490116119384765625)) * 2.0, 0.75, 4.0);
    float seen = 0.0;
    for (int y = -1; y <= 1; y++)
    {
        for (int x = -1; x <= 1; x++)
        {
            float2 p = at + (float2(float(x), float(y)) * spread);
            float2 i = floor(p);
            float2 f = p - i;
            float2 param_16 = i;
            float param_17 = d;
            int param_18 = map;
            float param_19 = far;
            float2 param_20 = i + float2(1.0, 0.0);
            float param_21 = d;
            int param_22 = map;
            float param_23 = far;
            float2 param_24 = i + float2(0.0, 1.0);
            float param_25 = d;
            int param_26 = map;
            float param_27 = far;
            float2 param_28 = i + float2(1.0);
            float param_29 = d;
            int param_30 = map;
            float param_31 = far;
            seen += mix(mix(past(param_16, param_17, param_18, param_19, _451, u_lantern, u_lanternSmplr), past(param_20, param_21, param_22, param_23, _451, u_lantern, u_lanternSmplr), f.x), mix(past(param_24, param_25, param_26, param_27, _451, u_lantern, u_lanternSmplr), past(param_28, param_29, param_30, param_31, _451, u_lantern, u_lanternSmplr), f.x), f.y);
        }
    }
    return (seen / 9.0) * through;
}

static inline __attribute__((always_inline))
float lamp_seen(thread const float3& dir, thread const float& d, constant Uniforms& _451, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float3 param = dir;
    float param_1 = d;
    int param_2 = 0;
    float param_3 = 16.0;
    return map_seen(param, param_1, param_2, param_3, _451, u_lantern, u_lanternSmplr);
}

static inline __attribute__((always_inline))
float3 stained(thread const float3& dir, thread const float& d, thread const int& map, thread const float& far, constant Uniforms& _451, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    if (_451.u_snow.z < 0.5)
    {
        return float3(1.0);
    }
    float3 param = dir;
    float2 param_1 = floor(toward_at(param, _451) + float2(0.5));
    int param_2 = map;
    int param_3 = 1;
    float4 t = map_at(param_1, param_2, param_3, _451, u_lantern, u_lanternSmplr);
    float2 param_4 = t.xy;
    float pane = sixteen(param_4);
    bool _1128 = pane < 0.999000012874603271484375;
    bool _1137;
    if (_1128)
    {
        _1137 = d > ((pane * far) + 0.0500000007450580596923828125);
    }
    else
    {
        _1137 = _1128;
    }
    float3 _1138;
    if (_1137)
    {
        float2 param_5 = t.zw;
        _1138 = dye(param_5);
    }
    else
    {
        _1138 = float3(1.0);
    }
    return _1138;
}

static inline __attribute__((always_inline))
float3 lamps(thread const float3& p, thread const float3& n, thread bool& loose, constant Uniforms& _451, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float3 sum = float3(0.0);
    int param = 0;
    float2 param_1 = p.xy;
    int2 some = listed(param, param_1, _451, u_lantern, u_lanternSmplr);
    float4 param_3;
    float4 param_4;
    float _1222;
    for (int k = some.x; k < some.y; k++)
    {
        int param_2 = k;
        int _1185 = lamp_of(param_2, param_3, param_4, u_lantern, u_lanternSmplr);
        float4 at = param_3;
        float4 colour = param_4;
        int i = _1185;
        float3 to = at.xyz - p;
        float d = length(to);
        if (d >= at.w)
        {
            continue;
        }
        float3 toward = to / float3(fast::max(d, 0.001000000047497451305389404296875));
        float square = fast::max(dot(n, toward), 0.0);
        if ((_451.u_shade.x > 0.5) && (!loose))
        {
            float3 param_5 = -toward;
            float param_6 = d;
            float3 param_7 = n;
            int param_8 = i + 1;
            float param_9 = colour.w;
            _1222 = lamp_soft(param_5, param_6, param_7, param_8, param_9, _451, u_lantern, u_lanternSmplr);
        }
        else
        {
            float3 param_10 = -toward;
            float param_11 = d - (0.20000000298023223876953125 * (1.0 - square));
            int param_12 = i + 1;
            float param_13 = colour.w;
            _1222 = map_seen(param_10, param_11, param_12, param_13, _451, u_lantern, u_lanternSmplr);
        }
        float seen = _1222;
        float3 param_14 = -toward;
        float param_15 = d;
        int param_16 = i + 1;
        float param_17 = colour.w;
        sum += ((((colour.xyz * powr(1.0 - (d / at.w), 1.7000000476837158203125)) * seen) * (0.3400000035762786865234375 + (0.660000026226043701171875 * square))) * stained(param_14, param_15, param_16, param_17, _451, u_lantern, u_lanternSmplr));
    }
    return sum;
}

static inline __attribute__((always_inline))
float3 lit(thread const float3& p, thread const float3& n, thread const float3& albedo, thread bool& loose, constant Uniforms& _451, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_moon, sampler u_moonSmplr, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float3 param = p + (n * 0.300000011920928955078125);
    float3 param_1 = n;
    float4 around = probes(param, param_1, _451, u_probes, u_probesSmplr);
    if (_451.u_shade.x > 0.5)
    {
        float3 param_2 = p;
        float3 param_3 = n;
        around *= unshut(param_2, param_3, _451, u_lantern, u_lanternSmplr);
    }
    float facing = fast::max(dot(n, _451.u_toward.xyz), 0.0);
    float _3575;
    if (facing > 0.0)
    {
        float _3584;
        if ((_451.u_shade.x > 0.5) && (!loose))
        {
            float3 param_4 = p;
            float3 param_5 = n;
            float _3591 = sun_seen(param_4, param_5, _451, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr);
            _3584 = _3591;
        }
        else
        {
            float3 param_6 = p;
            _3584 = moon_seen(param_6, _451, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr);
        }
        _3575 = _3584 * facing;
    }
    else
    {
        _3575 = 0.0;
    }
    float direct = _3575;
    if (_451.u_toward.w > 0.0)
    {
        float2 param_7 = p.xy;
        direct *= (1.0 - (_451.u_toward.w * cloud(param_7, _451)));
    }
    float3 param_8 = p;
    float3 moon = ((float3(0.300000011920928955078125, 0.4199999868869781494140625, 0.7200000286102294921875) * _451.u_mood.y) * ((_451.u_open.xyz * (0.4000000059604644775390625 * around.w)) + ((_451.u_direct.xyz * (0.60000002384185791015625 * direct)) * moon_stained(param_8, _451, u_moon, u_moonSmplr).xyz))) * _451.u_sky.xyz;
    float3 to = _451.u_light.xyz - p;
    float d = length(to);
    float reach = fast::max(1.0 - (d / fast::max(_451.u_light.w, 0.001000000047497451305389404296875)), 0.0);
    float3 lamp = float3(0.0);
    if (reach > 0.0)
    {
        float3 toward = to / float3(fast::max(d, 0.001000000047497451305389404296875));
        float square = fast::max(dot(n, toward), 0.0);
        float _3685;
        if ((_451.u_shade.x > 0.5) && (!loose))
        {
            float3 param_9 = -toward;
            float param_10 = d;
            float3 param_11 = n;
            int param_12 = 0;
            float param_13 = 16.0;
            _3685 = lamp_soft(param_9, param_10, param_11, param_12, param_13, _451, u_lantern, u_lanternSmplr);
        }
        else
        {
            float3 param_14 = -toward;
            float param_15 = d - (0.20000000298023223876953125 * (1.0 - square));
            _3685 = lamp_seen(param_14, param_15, _451, u_lantern, u_lanternSmplr);
        }
        float seen = _3685;
        float3 param_16 = -toward;
        float param_17 = d;
        int param_18 = 0;
        float param_19 = 16.0;
        lamp = ((((float3(2.2999999523162841796875, 1.37999999523162841796875, 0.60000002384185791015625) * _451.u_lamp.xyz) * powr(reach, 1.7000000476837158203125)) * ((0.119999997317790985107421875 * around.w) + (0.87999999523162841796875 * seen))) * (0.3400000035762786865234375 + (0.660000026226043701171875 * square))) * stained(param_16, param_17, param_18, param_19, _451, u_lantern, u_lanternSmplr);
    }
    float3 dread = float3(0.1599999964237213134765625, 0.0, 0.0) * _451.u_mood.z;
    float3 param_20 = p;
    float3 param_21 = n;
    return albedo * ((((moon + lamp) + lamps(param_20, param_21, loose, _451, u_lantern, u_lanternSmplr)) + dread) + (around.xyz * 1.7999999523162841796875));
}

static inline __attribute__((always_inline))
float3 water(thread const float2& local, thread bool& loose, constant Uniforms& _451, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_moon, sampler u_moonSmplr, texture2d<float> u_probes, sampler u_probesSmplr, thread float3& v_pos)
{
    float t = _451.u_mood.x;
    float2 param = v_pos.xy;
    float3 ring = rings(param, _451);
    float2 param_1 = v_pos.xy;
    float param_2 = t;
    float2 slope = waves(param_1, param_2) + ring.xy;
    float2 param_3 = local;
    float2 lies = unturned(param_3, _451);
    float2 param_4 = slope;
    float2 ripple = unturned(param_4, _451);
    float2 view = float2(lies.x - lies.y, (lies.x + lies.y) * 0.5) * 0.707099974155426025390625;
    float2 param_5 = (view + (float2(0.300000011920928955078125, -0.300000011920928955078125) * ripple.x)) + (float2(-0.20000000298023223876953125, 0.4000000059604644775390625) * ripple.y);
    float moon = (1.7999999523162841796875 * moon_face(param_5)) * _451.u_direct.w;
    float2 param_6 = v_pos.xy + (slope * 2.0);
    float tree = mirrored(param_6, _451, u_moon, u_moonSmplr);
    float3 sky = ((float3(0.04500000178813934326171875, 0.085000000894069671630859375, 0.1500000059604644775390625) * (0.4000000059604644775390625 + (0.60000002384185791015625 * _451.u_mood.y))) * (1.0 + (2.0 * dot(ripple, float2(0.699999988079071044921875))))) * _451.u_sky.xyz;
    if (_451.u_tall.w > 0.5)
    {
        float3 param_7 = v_pos;
        float3 param_8 = float3(0.0, 0.0, 1.0);
        sky *= (0.07999999821186065673828125 + (0.920000016689300537109375 * open_sky(param_7, param_8, _451, u_probes, u_probesSmplr)));
    }
    float3 glow = (((float3(0.12999999523162841796875, 0.180000007152557373046875, 0.2599999904632568359375) * moon) * (0.4000000059604644775390625 + _451.u_mood.y)) * (1.0 - tree)) * _451.u_sky.xyz;
    float3 face = fast::normalize(float3(-slope, 1.0));
    float2 param_9 = float2(-0.611999988555908203125);
    float3 param_10 = v_pos;
    float3 param_11 = face;
    float3 param_12 = float3(turned(param_9, _451), 0.5);
    float param_13 = 50.0;
    float3 shone = glints(param_10, param_11, param_12, param_13, _451, u_lantern, u_lanternSmplr) * 0.119999997317790985107421875;
    float3 param_14 = v_pos;
    float3 param_15 = float3(0.0, 0.0, 1.0);
    float3 param_16 = float3(0.5);
    float3 light = lit(param_14, param_15, param_16, loose, _451, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr, u_probes, u_probesSmplr);
    return (((mix(sky, float3(0.008000000379979610443115234375, 0.01600000075995922088623046875, 0.0240000002086162567138671875), float3(tree)) + glow) + shone) + (light * 0.070000000298023223876953125)) + (((sky * 9.0) + (light * 1.2000000476837158203125)) * fast::max(ring.z, 0.0));
}

static inline __attribute__((always_inline))
float3 weathered(thread const float3& p, thread const float3& n, thread float3& albedo, thread const float& material, thread bool& loose, constant Uniforms& _451, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_moon, sampler u_moonSmplr, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float white = _451.u_snow.x;
    float wet = _451.u_open.w;
    if ((white <= 0.0) && (wet <= 0.0))
    {
        float3 param = p;
        float3 param_1 = n;
        float3 param_2 = albedo;
        return lit(param, param_1, param_2, loose, _451, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr, u_probes, u_probesSmplr);
    }
    float3 param_3 = p;
    float3 param_4 = n;
    float open = open_sky(param_3, param_4, _451, u_probes, u_probesSmplr);
    float up = smoothstep(0.3499999940395355224609375, 0.800000011920928955078125, n.z);
    float2 param_5 = p.xy * 1.2999999523162841796875;
    float2 param_6 = (p.xy * 4.099999904632568359375) + float2(3.0);
    float patchy = (_noise(param_5) * 0.699999988079071044921875) + (_noise(param_6) * 0.300000011920928955078125);
    float snow = (open * up) * smoothstep(0.0, 0.20000000298023223876953125, (white * 1.2000000476837158203125) - patchy);
    wet *= ((open * (1.0 - snow)) * float(((material == 0.0) || (material == 3.0)) || (material == 1.0)));
    float2 param_7 = p.xy * 5.0;
    albedo = mix(albedo * mix(1.0, 0.550000011920928955078125, wet * up), float3(0.62000000476837158203125, 0.680000007152557373046875, 0.7799999713897705078125) * (0.920000016689300537109375 + (0.1599999964237213134765625 * _noise(param_7))), float3(snow));
    float3 param_8 = p;
    float3 param_9 = n;
    float3 param_10 = albedo;
    float3 c = lit(param_8, param_9, param_10, loose, _451, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr, u_probes, u_probesSmplr);
    float peak = fast::max(c.x, fast::max(c.y, c.z));
    float over_1 = fast::max(peak - 0.449999988079071044921875, 0.0);
    c *= mix(1.0, ((peak - over_1) + (over_1 / (1.0 + (1.60000002384185791015625 * over_1)))) / fast::max(peak, 0.001000000047497451305389404296875), snow);
    if ((wet * up) <= 0.0)
    {
        return c;
    }
    float _4342;
    if (material == 3.0)
    {
        float2 param_11 = p.xy;
        float param_12 = wet;
        _4342 = puddles(param_11, param_12);
    }
    else
    {
        _4342 = 0.0;
    }
    float puddle = _4342;
    float3 _4356;
    if (puddle > 0.0)
    {
        float2 param_13 = p.xy;
        _4356 = rings(param_13, _451) * puddle;
    }
    else
    {
        _4356 = float3(0.0);
    }
    float3 ring = _4356;
    float2 param_14 = float2(-0.611999988555908203125);
    float3 view = fast::normalize(float3(turned(param_14, _451), 0.5));
    float2 param_15 = p.xy * 6.0;
    float2 param_16 = (p.xy * 6.0) + float2(40.0);
    float3 rough = float3(_noise(param_15), _noise(param_16), 0.5) - float3(0.5);
    float3 face = fast::normalize((n + ((rough * 0.5) * (1.0 - puddle))) - float3(ring.xy, 0.0));
    float2 param_17 = (p.xy * 2.0) + (float2(0.300000011920928955078125, 0.20000000298023223876953125) * _451.u_mood.x);
    float2 param_18 = p.xy * 9.0;
    float shine = 0.02999999932944774627685546875 + (((0.0900000035762786865234375 * puddle) * _noise(param_17)) * (0.4000000059604644775390625 + (1.2000000476837158203125 * _noise(param_18))));
    float3 sheen = (((((float3(0.550000011920928955078125, 0.75, 1.10000002384185791015625) * shine) * _451.u_mood.y) * _451.u_sky.xyz) * _451.u_open.xyz) * wet) * up;
    float bright = fast::max(sheen.x, fast::max(sheen.y, sheen.z));
    c += (sheen / float3(1.0 + (bright * 7.0)));
    c += (((c * 4.0) + (((float3(0.2800000011920928955078125, 0.37999999523162841796875, 0.560000002384185791015625) * _451.u_mood.y) * _451.u_sky.xyz) * _451.u_open.xyz)) * fast::max(ring.z, 0.0));
    float3 param_19 = p;
    float3 param_20 = face;
    float3 param_21 = view;
    float param_22 = mix(12.0, 60.0, puddle);
    c += (((glints(param_19, param_20, param_21, param_22, _451, u_lantern, u_lanternSmplr) * (0.100000001490116119384765625 + (0.25 * puddle))) * wet) * up);
    float3 to = _451.u_light.xyz - p;
    float d = length(to);
    float reach = fast::max(1.0 - (d / fast::max(_451.u_light.w, 0.001000000047497451305389404296875)), 0.0);
    if (reach > 0.0)
    {
        float back = fast::max(dot(reflect(-view, face), to / float3(d)), 0.0);
        float glint = (powr(back, mix(12.0, 60.0, puddle)) * (0.3499999940395355224609375 + (0.64999997615814208984375 * puddle))) * reach;
        float3 param_23 = (-to) / float3(d);
        float param_24 = d;
        float3 param_25 = (-to) / float3(d);
        float param_26 = d;
        int param_27 = 0;
        float param_28 = 16.0;
        c += ((((((float3(2.2999999523162841796875, 1.37999999523162841796875, 0.60000002384185791015625) * _451.u_lamp.xyz) * glint) * lamp_seen(param_23, param_24, _451, u_lantern, u_lanternSmplr)) * wet) * up) * stained(param_25, param_26, param_27, param_28, _451, u_lantern, u_lanternSmplr));
    }
    return c;
}

static inline __attribute__((always_inline))
float bank(thread float2& p, constant Uniforms& _451)
{
    float t = _451.u_mood.x;
    p -= (_451.u_wind.zw * 0.4000000059604644775390625);
    float2 param = (p * 0.300000011920928955078125) + (float2(0.1599999964237213134765625, 0.0500000007450580596923828125) * t);
    float2 param_1 = (p * 0.949999988079071044921875) - (float2(0.0500000007450580596923828125, 0.10999999940395355224609375) * t);
    return smoothstep(0.4600000083446502685546875, 0.800000011920928955078125, (_noise(param) * 0.699999988079071044921875) + (_noise(param_1) * 0.300000011920928955078125));
}

static inline __attribute__((always_inline))
float3 mist(thread const float3& c, thread const float3& p, constant Uniforms& _451, texture2d<float> u_moon, sampler u_moonSmplr, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float t = _451.u_mood.x;
    float up = p.z - _451.u_span.w;
    float2 param = p.xy;
    float _3944 = bank(param, _451);
    float low = _3944 * (1.0 - smoothstep(0.1500000059604644775390625, 1.10000002384185791015625, up));
    float2 param_1 = ((((p.xy - (_451.u_wind.zw * 0.4000000059604644775390625)) + float2(up * 0.699999988079071044921875)) * 0.10999999940395355224609375) - (float2(0.04500000178813934326171875, 0.0199999995529651641845703125) * t)) + float2(31.0);
    float high = smoothstep(0.5, 0.89999997615814208984375, _noise(param_1)) * (1.0 - smoothstep(1.0, 3.5, up));
    float _3980;
    if (_451.u_tall.w > 0.5)
    {
        float3 param_2 = p + float3(0.0, 0.0, 0.300000011920928955078125);
        float3 param_3 = float3(0.0, 0.0, 1.0);
        _3980 = probes(param_2, param_3, _451, u_probes, u_probesSmplr).w;
    }
    else
    {
        _3980 = 1.0;
    }
    float under = _3980;
    float2 param_4 = p.xy;
    return c + ((((((float3(0.054999999701976776123046875, 0.085000000894069671630859375, 0.125) * _451.u_mood.y) * (low + (high * 0.550000011920928955078125))) * (1.0 + (1.60000002384185791015625 * damp(param_4, _451, u_moon, u_moonSmplr)))) * _451.u_sky.xyz) * _451.u_lamp.w) * under);
}

static inline __attribute__((always_inline))
float3 lamplit(thread const float3& c, thread const float3& p, constant Uniforms& _451, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_fog, sampler u_fogSmplr)
{
    if (_451.u_light.w <= 0.0)
    {
        return c;
    }
    float2 param = float2(1.22399997711181640625);
    float2 slant = turned(param, _451);
    float up = p.z - _451.u_span.w;
    float2 g = p.xy + (slant * up);
    float2 off = abs((g - _451.u_light.xy) - ((slant * 2.0) * 0.5));
    if ((fast::max(off.x, off.y) > 12.700000762939453125) || (up >= 2.0))
    {
        return c;
    }
    float4 at = u_fog.sample(u_fogSmplr, (g / float2(26.40000152587890625)), level(0.0));
    float h = (fast::max(up, 0.0) / 2.0) * 4.0;
    int i = int(h);
    float _3873;
    if (i < 3)
    {
        _3873 = at[i + 1];
    }
    else
    {
        _3873 = 0.0;
    }
    float s = mix(at[i], _3873, h - float(i));
    float3 from = p - _451.u_light.xyz;
    float d = fast::max(length(from), 0.001000000047497451305389404296875);
    float2 param_1 = g;
    float _3906 = bank(param_1, _451);
    float3 param_2 = from / float3(d);
    float param_3 = d;
    int param_4 = 0;
    float param_5 = 16.0;
    return c + (((((((float3(1.0, 0.699999988079071044921875, 0.4199999868869781494140625) * s) * s) * 1.10000002384185791015625) * (0.60000002384185791015625 + (0.800000011920928955078125 * _3906))) * _451.u_lamp.xyz) * _451.u_lamp.w) * stained(param_2, param_3, param_4, param_5, _451, u_lantern, u_lanternSmplr));
}

static inline __attribute__((always_inline))
float3 dust(thread const float3& p, constant Uniforms& _451, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_moon, sampler u_moonSmplr, texture2d<float> u_probes, sampler u_probesSmplr, thread float4& gl_FragCoord)
{
    float2 param = float2(-0.611999988555908203125);
    float3 view = fast::normalize(float3(turned(param, _451), 0.5));
    float2 param_1 = gl_FragCoord.xy + _451.u_grid.xy;
    float shift = bayer(param_1);
    int steps = (_451.u_snow.z > 0.5) ? 48 : 12;
    float far = 28.799999237060546875 / float(steps);
    float3 lit_air = float3(0.0);
    float _4670;
    for (int i = 0; i < steps; i++)
    {
        float3 q = p + ((view * (float(i) + shift)) * far);
        float thin = 1.0 - smoothstep(20.0, 32.0, q.z - _451.u_span.w);
        if (thin <= 0.0)
        {
            break;
        }
        float3 param_2 = q;
        float4 pane = moon_stained(param_2, _451, u_moon, u_moonSmplr);
        bool _4663 = _451.u_tall.w > 0.5;
        bool _4669;
        if (_4663)
        {
            _4669 = pane.w < 1.0;
        }
        else
        {
            _4669 = _4663;
        }
        if (_4669)
        {
            float3 param_3 = q;
            float3 param_4 = float3(0.0);
            _4670 = 1.0 - smoothstep(0.0500000007450580596923828125, 0.5, probes(param_3, param_4, _451, u_probes, u_probesSmplr).w);
        }
        else
        {
            _4670 = 1.0;
        }
        float under = _4670;
        under = mix(under, 6.0, pane.w);
        if (under > 0.0)
        {
            float3 param_5 = q;
            float2 param_6 = (q.xy * 0.449999988079071044921875) + (float2(0.300000011920928955078125, -0.20000000298023223876953125) * q.z);
            lit_air += (pane.xyz * (((moon_seen(param_5, _451, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr) * under) * thin) * (0.550000011920928955078125 + (0.89999997615814208984375 * _noise(param_6)))));
        }
    }
    if (_451.u_snow.z > 0.5)
    {
        lit_air *= (12.0 / float(steps));
    }
    float3 c = ((((float3(0.300000011920928955078125, 0.4199999868869781494140625, 0.7200000286102294921875) * _451.u_mood.y) * _451.u_direct.xyz) * _451.u_sky.xyz) * lit_air) * 0.0350000001490116119384765625;
    int param_7 = 1;
    float2 param_8 = p.xy - ((view.xy / float2(view.z)) * p.z);
    int2 some = listed(param_7, param_8, _451, u_lantern, u_lanternSmplr);
    float4 param_10;
    float4 param_11;
    float _4815;
    for (int k = some.x; k < some.y; k++)
    {
        int param_9 = k;
        int _4778 = lamp_of(param_9, param_10, param_11, u_lantern, u_lanternSmplr);
        float4 at = param_10;
        float4 colour = param_11;
        int i_1 = _4778;
        float3 off = (p + (view * fast::max(dot(at.xyz - p, view), 0.0))) - at.xyz;
        float d = length(off);
        float glow = fast::max(1.0 - (d / (at.w * 0.449999988079071044921875)), 0.0);
        if (glow <= 0.0)
        {
            continue;
        }
        if (d < 0.300000011920928955078125)
        {
            _4815 = 1.0;
        }
        else
        {
            float3 param_12 = off / float3(d);
            float2 param_13 = toward_at(param_12, _451);
            float param_14 = d;
            int param_15 = i_1 + 1;
            float param_16 = colour.w;
            _4815 = past(param_13, param_14, param_15, param_16, _451, u_lantern, u_lanternSmplr);
        }
        float seen = _4815;
        float3 param_17 = off / float3(fast::max(d, 0.001000000047497451305389404296875));
        float param_18 = d;
        int param_19 = i_1 + 1;
        float param_20 = colour.w;
        c += (((((((colour.xyz * glow) * glow) * glow) * (0.20000000298023223876953125 + (0.800000011920928955078125 * seen))) * 0.0900000035762786865234375) * _451.u_lamp.w) * stained(param_17, param_18, param_19, param_20, _451, u_lantern, u_lanternSmplr));
    }
    c *= _451.u_air.y;
    return c / float3(1.0 + (fast::max(c.x, fast::max(c.y, c.z)) * 2.0));
}

fragment main0_out main0(main0_in in [[stage_in]], constant Uniforms& _451 [[buffer(0)]], texture2d<float> u_lantern [[texture(0)]], texture2d<float> u_moon [[texture(1)]], texture2d<float> u_probes [[texture(2)]], texture2d<float> u_fog [[texture(3)]], sampler u_lanternSmplr [[sampler(0)]], sampler u_moonSmplr [[sampler(1)]], sampler u_probesSmplr [[sampler(2)]], sampler u_fogSmplr [[sampler(3)]], float4 gl_FragCoord [[position]])
{
    main0_out out = {};
    bool loose = false;
    float material = floor(in.v_color.w + 0.5);
    bool mirror = _451.u_grid.z > 1.5;
    bool _4905 = _451.u_grid.z > 0.5;
    bool _4911;
    if (_4905)
    {
        _4911 = _451.u_grid.z < 2.5;
    }
    else
    {
        _4911 = _4905;
    }
    bool actor = _4911;
    float high = in.v_pos.z - (-0.20000000298023223876953125);
    bool fine = material >= 16.0;
    bool placed = _451.u_grid.w > 1.5;
    if (fine)
    {
        material -= 16.0;
    }
    bool _4934;
    if (fine)
    {
        _4934 = _451.u_grid.z < 0.5;
    }
    else
    {
        _4934 = fine;
    }
    bool _4940;
    if (_4934)
    {
        _4940 = _451.u_grid.w < 0.5;
    }
    else
    {
        _4940 = _4934;
    }
    if (_4940)
    {
        discard_fragment();
    }
    bool _4952;
    if (mirror)
    {
        _4952 = (high < 0.0) || (material == 2.0);
    }
    else
    {
        _4952 = mirror;
    }
    if (_4952)
    {
        discard_fragment();
    }
    if (mirror && (material == 3.0))
    {
        out.frag = float4(0.0);
        return out;
    }
    bool _4966 = material == 2.0;
    bool _4974;
    if (_4966)
    {
        float2 param = in.v_pos.xy;
        _4974 = damp(param, _451, u_moon, u_moonSmplr) < 0.5;
    }
    else
    {
        _4974 = _4966;
    }
    if (_4974)
    {
        discard_fragment();
    }
    bool _4980 = _451.u_turn.z > 0.0;
    bool _4994;
    if (_4980)
    {
        float2 param_1 = gl_FragCoord.xy + _451.u_grid.xy;
        _4994 = bayer(param_1) < _451.u_turn.z;
    }
    else
    {
        _4994 = _4980;
    }
    if (_4994)
    {
        discard_fragment();
    }
    bool _5004 = ((!actor) || placed) && (!mirror);
    bool _5010;
    if (_5004)
    {
        _5010 = _451.u_fx.y > 0.5;
    }
    else
    {
        _5010 = _5004;
    }
    bool _5016 = (_5010 && (material != 3.0)) && (material != 2.0);
    bool _5025;
    if (_5016)
    {
        _5025 = (in.v_pos.z - _451.u_span.w) > 0.25;
    }
    else
    {
        _5025 = _5016;
    }
    if (_5025)
    {
        float3 param_2 = in.v_pos;
        float3 here = iso(param_2, _451);
        float3 param_3 = _451.u_player.xyz + float3(0.0, 0.0, 0.800000011920928955078125);
        float3 him = iso(param_3, _451);
        float2 off = (here.xy - him.xy) / float2(_451.u_player.w);
        float hole = 1.0 - smoothstep(1.2000000476837158203125, 2.2999999523162841796875, length(off * float2(0.85000002384185791015625, 0.800000011920928955078125)) / _451.u_fx.y);
        bool _5070 = here.z < (him.z - (0.01200000010430812835693359375 * _451.u_tall.z));
        bool _5084;
        if (_5070)
        {
            float2 param_4 = gl_FragCoord.xy + _451.u_grid.xy;
            _5084 = bayer(param_4) < (hole * 1.60000002384185791015625);
        }
        else
        {
            _5084 = _5070;
        }
        if (_5084)
        {
            discard_fragment();
        }
    }
    bool _5090 = _451.u_air.x > 0.0;
    bool _5097;
    if (_5090)
    {
        _5097 = (!actor) || placed;
    }
    else
    {
        _5097 = _5090;
    }
    bool _5100 = _5097 && (material != 2.0);
    bool _5115;
    if (_5100)
    {
        float2 param_5 = gl_FragCoord.xy + _451.u_grid.xy;
        float3 param_6 = in.v_pos;
        _5115 = bayer(param_5) < opened(param_6, _451);
    }
    else
    {
        _5115 = _5100;
    }
    if (_5115)
    {
        discard_fragment();
    }
    bool _5120 = material == 9.0;
    bool _5132;
    if (_5120)
    {
        float2 param_7 = gl_FragCoord.xy + _451.u_grid.xy;
        _5132 = bayer(param_7) > 0.4000000059604644775390625;
    }
    else
    {
        _5132 = _5120;
    }
    if (_5132)
    {
        discard_fragment();
    }
    float3 c;
    if ((material == 6.0) || (material == 7.0))
    {
        c = in.v_color.xyz;
    }
    else
    {
        if (material == 2.0)
        {
            float2 param_8 = in.v_color.xy;
            c = water(param_8, loose, _451, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr, u_probes, u_probesSmplr, in.v_pos);
        }
        else
        {
            if (placed)
            {
                float3 param_9 = in.v_pos;
                float3 param_10 = fast::normalize(in.v_normal);
                float3 param_11 = in.v_color.xyz * 1.7000000476837158203125;
                float param_12 = material;
                float3 _5171 = weathered(param_9, param_10, param_11, param_12, loose, _451, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr, u_probes, u_probesSmplr);
                c = _5171;
            }
            else
            {
                if (actor)
                {
                    float3 n = fast::normalize(in.v_normal);
                    float2 param_13 = float2(-0.61000001430511474609375);
                    float3 view = float3(turned(param_13, _451), 0.5);
                    float2 param_14 = n.xy;
                    float3 seen = float3(unturned(param_14, _451), n.z);
                    float deep = _451.u_snow.y;
                    float3 param_15 = in.v_pos;
                    float3 param_16 = n;
                    float3 param_17 = float3(1.2999999523162841796875);
                    float3 light = lit(param_15, param_16, param_17, loose, _451, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr, u_probes, u_probesSmplr) + (float3(0.75, 0.85000002384185791015625, 1.0) * mix(0.14000000059604644775390625 + (0.23999999463558197021484375 * fast::max(dot(n, view), 0.0)), 0.0500000007450580596923828125 + (0.100000001490116119384765625 * fast::max(dot(n, view), 0.0)), deep));
                    float e = fast::max(light.x, fast::max(light.y, light.z));
                    float4 steps = float4(smoothstep(0.25, 0.449999988079071044921875, e), smoothstep(0.449999988079071044921875, 0.699999988079071044921875, e), smoothstep(0.699999988079071044921875, 1.0499999523162841796875, e), smoothstep(1.0499999523162841796875, 1.60000002384185791015625, e));
                    float level0 = mix(0.3400000035762786865234375 + (0.17000000178813934326171875 * dot(steps, float4(1.0))), 0.100000001490116119384765625 + dot(steps, float4(0.1599999964237213134765625, 0.2199999988079071044921875, 0.2599999904632568359375, 0.300000011920928955078125)), deep);
                    float facing = dot(seen, float3(-0.7200000286102294921875, 0.119999997317790985107421875, 0.680000007152557373046875));
                    level0 *= mix(0.579999983310699462890625 + (0.560000002384185791015625 * smoothstep(-0.300000011920928955078125, 0.949999988079071044921875, facing)), 0.1599999964237213134765625 + (1.2000000476837158203125 * smoothstep(0.0, 0.949999988079071044921875, facing)), deep);
                    c = ((in.v_color.xyz * light) / float3(e)) * level0;
                    float rim = smoothstep(0.550000011920928955078125, 0.25, dot(n, view)) * smoothstep(0.20000000298023223876953125, 0.5, dot(seen, float3(-0.60000002384185791015625, 0.60000002384185791015625, 0.5)));
                    c += (((float3(0.07999999821186065673828125, 0.12999999523162841796875, 0.2199999988079071044921875) * rim) * _451.u_sky.xyz) * (1.0 + (1.60000002384185791015625 * deep)));
                    c += float3(0.006000000052154064178466796875);
                }
                else
                {
                    float _5320;
                    if (material == 3.0)
                    {
                        float2 param_18 = in.v_pos.xy * 2.2999999523162841796875;
                        float2 param_19 = (in.v_pos.xy * 7.0) + float2(9.0);
                        _5320 = 0.3499999940395355224609375 + ((1.5 * _noise(param_18)) * _noise(param_19));
                    }
                    else
                    {
                        float2 param_20 = (in.v_pos.xy * 6.0) + float2(in.v_pos.z * 1.7000000476837158203125, in.v_pos.z * 5.0);
                        _5320 = 1.10000002384185791015625 + (1.0 * _noise(param_20));
                    }
                    float grain = _5320;
                    float3 n_1 = fast::normalize(in.v_normal);
                    if ((material == 8.0) || (material == 9.0))
                    {
                        float2 param_21 = float2(-0.61000001430511474609375);
                        if (dot(n_1, float3(turned(param_21, _451), 0.5)) < 0.0)
                        {
                            n_1 = -n_1;
                        }
                        float2 param_22 = (in.v_pos.xy * 3.0) + float2(in.v_pos.z * 3.0);
                        float3 rib = in.v_color.xyz * (0.85000002384185791015625 + (0.300000011920928955078125 * _noise(param_22)));
                        float3 param_23 = in.v_pos;
                        float3 param_24 = n_1;
                        float3 param_25 = rib * 0.25;
                        float3 param_26 = in.v_pos - (n_1 * 0.300000011920928955078125);
                        float3 param_27 = -n_1;
                        float3 param_28 = rib * 0.60000002384185791015625;
                        c = lit(param_23, param_24, param_25, loose, _451, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr, u_probes, u_probesSmplr) + lit(param_26, param_27, param_28, loose, _451, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr, u_probes, u_probesSmplr);
                        c /= float3(1.0 + (fast::max(c.x, fast::max(c.y, c.z)) * 0.89999997615814208984375));
                    }
                    else
                    {
                        float3 param_29 = in.v_pos;
                        float3 param_30 = n_1;
                        float3 param_31 = in.v_color.xyz * grain;
                        float param_32 = material;
                        float3 _5440 = weathered(param_29, param_30, param_31, param_32, loose, _451, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr, u_probes, u_probesSmplr);
                        c = _5440;
                    }
                }
            }
        }
    }
    if ((!actor) || placed)
    {
        float3 param_33 = c;
        float3 param_34 = in.v_pos;
        c = mist(param_33, param_34, _451, u_moon, u_moonSmplr, u_probes, u_probesSmplr);
    }
    if (((!actor) || placed) && (material != 6.0))
    {
        float3 param_35 = c;
        float3 param_36 = in.v_pos;
        c = lamplit(param_35, param_36, _451, u_lantern, u_lanternSmplr, u_fog, u_fogSmplr);
    }
    bool _5468 = _451.u_air.y > 0.0;
    bool _5474;
    if (_5468)
    {
        _5474 = _451.u_grid.z < 0.5;
    }
    else
    {
        _5474 = _5468;
    }
    bool _5480;
    if (_5474)
    {
        _5480 = _451.u_grid.w < 0.5;
    }
    else
    {
        _5480 = _5474;
    }
    if (_5480)
    {
        float3 param_37 = in.v_pos;
        c += dust(param_37, _451, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr, u_probes, u_probesSmplr, gl_FragCoord);
    }
    bool _5501;
    if (actor)
    {
        _5501 = fast::max(c.x, fast::max(c.y, c.z)) == 0.0;
    }
    else
    {
        _5501 = actor;
    }
    bool shadow = _5501;
    bool _5521;
    if (shadow)
    {
        bool _5507 = _451.u_shade.x > 0.5;
        bool _5520;
        if (!_5507)
        {
            float2 param_38 = gl_FragCoord.xy + _451.u_grid.xy;
            _5520 = bayer(param_38) > 0.60000002384185791015625;
        }
        else
        {
            _5520 = _5507;
        }
        _5521 = _5520;
    }
    else
    {
        _5521 = shadow;
    }
    if (_5521)
    {
        discard_fragment();
    }
    if (mirror)
    {
        if (shadow)
        {
            discard_fragment();
        }
        float _5534;
        if (actor)
        {
            _5534 = mix(1.0, 0.60000002384185791015625, smoothstep(0.300000011920928955078125, 2.400000095367431640625, high));
        }
        else
        {
            _5534 = mix(0.800000011920928955078125, 0.300000011920928955078125, smoothstep(0.300000011920928955078125, 5.0, high));
        }
        out.frag = float4(c, _5534);
        return out;
    }
    out.frag = float4(c, (material + 1.0) / 16.0);
    return out;
}

//@ cells.vert 26267b5149dbe14e
#include <metal_stdlib>
#include <simd/simd.h>

using namespace metal;

struct Uniforms
{
    float4 u_view;
    float4 u_light;
    float4 u_player;
    float4 u_mood;
    float4 u_cell;
    float4 u_grid;
    float4 u_fx;
    float4 u_lamp;
    float4 u_sky;
    float4 u_turn;
    float4 u_toward;
    float4 u_direct;
    float4 u_open;
    float4 u_wind;
    float4 u_snow;
    float4 u_window;
    float4 u_tall;
    float4 u_hole;
    float4 u_air;
    float4 u_tiles[2];
    float4 u_rings[32];
    float4 u_plants;
    float4 u_treads[64];
    float4 u_shade;
    float4 u_span;
};

struct main0_out
{
    float4 gl_Position [[position]];
};

struct main0_in
{
    float2 corner [[attribute(0)]];
};

vertex main0_out main0(main0_in in [[stage_in]])
{
    main0_out out = {};
    bool loose = false;
    out.gl_Position = float4(in.corner.x * 4.0, (in.corner.y * 4.0) - 1.0, 0.0, 1.0);
    out.gl_Position.z = (out.gl_Position.z + out.gl_Position.w) * 0.5;       // Adjust clip-space for Metal
    out.gl_Position.y = -(out.gl_Position.y);    // Invert Y-axis for Metal
    return out;
}

//@ cells.frag 3cc6d1d432c712bf
#pragma clang diagnostic ignored "-Wmissing-prototypes"

#include <metal_stdlib>
#include <simd/simd.h>

using namespace metal;

struct Uniforms
{
    float4 u_view;
    float4 u_light;
    float4 u_player;
    float4 u_mood;
    float4 u_cell;
    float4 u_grid;
    float4 u_fx;
    float4 u_lamp;
    float4 u_sky;
    float4 u_turn;
    float4 u_toward;
    float4 u_direct;
    float4 u_open;
    float4 u_wind;
    float4 u_snow;
    float4 u_window;
    float4 u_tall;
    float4 u_hole;
    float4 u_air;
    float4 u_tiles[2];
    float4 u_rings[32];
    float4 u_plants;
    float4 u_treads[64];
    float4 u_shade;
    float4 u_span;
};

struct main0_out
{
    float4 frag [[color(0)]];
    float gl_FragDepth [[depth(any)]];
};

static inline __attribute__((always_inline))
float hash(thread float2& p)
{
    p = fract(p * float2(0.103100001811981201171875, 0.10300000011920928955078125));
    p += float2(dot(p, p.yx + float2(33.3300018310546875)));
    return fract(((p.x + p.y) * p.x) * 7.13000011444091796875);
}

static inline __attribute__((always_inline))
float3 grade(thread float3& c, thread const float& depth, thread const float& fade, constant Uniforms& _88)
{
    float far = smoothstep(0.02999999932944774627685546875, 0.2599999904632568359375, depth);
    float near = smoothstep(0.0, -0.180000007152557373046875, depth);
    float grey = dot(c, float3(0.300000011920928955078125, 0.550000011920928955078125, 0.1500000059604644775390625));
    c = mix(c, (((float3(0.02999999932944774627685546875, 0.0579999983310699462890625, 0.100000001490116119384765625) * _88.u_mood.y) * _88.u_air.w) + (float3(0.300000011920928955078125, 0.4199999868869781494140625, 0.62000000476837158203125) * grey)) * _88.u_sky.xyz, float3(far * 0.64999997615814208984375));
    c = fast::max(mix(float3(grey), c, float3(1.0 + (near * 0.300000011920928955078125))), float3(0.0)) * (1.0 - (near * 0.119999997317790985107421875));
    float3 past = float3(0.085000000894069671630859375, 0.085000000894069671630859375, 0.078000001609325408935546875) + (float3(0.980000019073486328125, 0.949999988079071044921875, 0.839999973773956298828125) * dot(c, float3(0.300000011920928955078125, 0.550000011920928955078125, 0.1500000059604644775390625)));
    return mix(c, past, float3(_88.u_fx.x * fade));
}

fragment main0_out main0(constant Uniforms& _88 [[buffer(0)]], texture2d<float> tex0 [[texture(0)]], texture2d<float> tex1 [[texture(1)]], texture2d<float> tex2 [[texture(2)]], sampler tex0Smplr [[sampler(0)]], sampler tex1Smplr [[sampler(1)]], sampler tex2Smplr [[sampler(2)]], float4 gl_FragCoord [[position]])
{
    main0_out out = {};
    bool loose = false;
    float2 at = (gl_FragCoord.xy + _88.u_cell.zw) / _88.u_cell.xy;
    int2 cell = int2(floor(at));
    float4 c = tex1.read(uint2(cell), 0);
    if (c.w < 0.00999999977648258209228515625)
    {
        discard_fragment();
    }
    out.gl_FragDepth = tex2.read(uint2(cell), 0).x;
    float2 id = _88.u_grid.xy + float2(cell);
    float peak = fast::max(fast::max(c.x, c.y), fast::max(c.z, 9.9999997473787516355514526367188e-05));
    float bright = powr(fast::min(peak, 1.0), 0.60000002384185791015625);
    float2 param = id;
    float _232 = hash(param);
    float x = (bright * 16.0) + ((_232 - 0.5) * 3.0);
    float material = floor((c.w * 16.0) + 0.5) - 1.0;
    float row = ((24.0 + material) - float(material >= 7.0)) - float(material == 9.0);
    float2 in_cell = fract(at);
    float2 glyph = float2(in_cell.x, 1.0 - in_cell.y);
    float inside = 1.0;
    if (_88.u_turn.w > 0.0)
    {
        float size = 1.0 - ((_88.u_turn.w * 0.4000000059604644775390625) * (1.0 - bright));
        float2 param_1 = id + float2(7.0);
        float _297 = hash(param_1);
        glyph = (((glyph - float2(0.5)) / float2(size)) + float2(0.5)) + float2(0.0, ((_297 - 0.5) * 0.1599999964237213134765625) * _88.u_turn.w);
        bool _310 = all(glyph >= float2(0.0));
        bool _317;
        if (_310)
        {
            _317 = all(glyph <= float2(1.0));
        }
        else
        {
            _317 = _310;
        }
        inside = float(_317);
    }
    float2 to_uv = float2(32.0, 52.0) / float2(int2(tex0.get_width(), tex0.get_height()));
    float lod = log2(fast::max(32.0 / _88.u_cell.x, 52.0 / _88.u_cell.y));
    float2 levels = fast::clamp(float2(floor(x)) + float2(0.0, 1.0), float2(0.0), float2(15.0));
    float ink = mix(tex0.sample(tex0Smplr, ((float2(levels.x, row) + glyph) * to_uv), level(lod)).x, tex0.sample(tex0Smplr, ((float2(levels.y, row) + glyph) * to_uv), level(lod)).x, smoothstep(0.75, 1.0, fract(x)));
    ink *= inside;
    if (material == 2.0)
    {
        ink *= 0.449999988079071044921875;
    }
    float3 color = (fast::min(c.xyz, float3(1.0)) * 0.2199999988079071044921875) + (((c.xyz / float3(peak)) * bright) * ink);
    float wash = _88.u_turn.w;
    if (wash > 0.0)
    {
        color = ((fast::min(c.xyz, float3(1.0)) * mix(0.2199999988079071044921875, 0.699999988079071044921875, wash)) + ((((c.xyz / float3(peak)) * bright) * ink) * (1.0 - (0.64999997615814208984375 * wash)))) + ((float3(0.00999999977648258209228515625, 0.01600000075995922088623046875, 0.0280000008642673492431640625) * wash) * _88.u_sky.xyz);
    }
    float glows = float(material == 6.0);
    float3 param_2 = color;
    float param_3 = ((out.gl_FragDepth * 2.0) - 1.0) * _88.u_tall.y;
    float param_4 = 0.819999992847442626953125;
    float3 _464 = grade(param_2, param_3, param_4, _88);
    out.frag = float4(_464, glows);
    return out;
}

//@ letters.vert b5cffbb0f2d37e09
#include <metal_stdlib>
#include <simd/simd.h>

using namespace metal;

struct Uniforms
{
    float4 u_view;
    float4 u_light;
    float4 u_player;
    float4 u_mood;
    float4 u_cell;
    float4 u_grid;
    float4 u_fx;
    float4 u_lamp;
    float4 u_sky;
    float4 u_turn;
    float4 u_toward;
    float4 u_direct;
    float4 u_open;
    float4 u_wind;
    float4 u_snow;
    float4 u_window;
    float4 u_tall;
    float4 u_hole;
    float4 u_air;
    float4 u_tiles[2];
    float4 u_rings[32];
    float4 u_plants;
    float4 u_treads[64];
    float4 u_shade;
    float4 u_span;
};

struct main0_out
{
    float4 gl_Position [[position]];
};

struct main0_in
{
    float2 corner [[attribute(0)]];
};

vertex main0_out main0(main0_in in [[stage_in]])
{
    main0_out out = {};
    bool loose = false;
    out.gl_Position = float4(in.corner.x * 4.0, (in.corner.y * 4.0) - 1.0, 0.0, 1.0);
    out.gl_Position.z = (out.gl_Position.z + out.gl_Position.w) * 0.5;       // Adjust clip-space for Metal
    out.gl_Position.y = -(out.gl_Position.y);    // Invert Y-axis for Metal
    return out;
}

//@ letters.frag 6f537d4258fe9a0d
#pragma clang diagnostic ignored "-Wmissing-prototypes"
#pragma clang diagnostic ignored "-Wmissing-braces"

#include <metal_stdlib>
#include <simd/simd.h>

using namespace metal;

template<typename T, size_t Num>
struct spvUnsafeArray
{
    T elements[Num ? Num : 1];
    
    thread T& operator [] (size_t pos) thread
    {
        return elements[pos];
    }
    constexpr const thread T& operator [] (size_t pos) const thread
    {
        return elements[pos];
    }
    
    device T& operator [] (size_t pos) device
    {
        return elements[pos];
    }
    constexpr const device T& operator [] (size_t pos) const device
    {
        return elements[pos];
    }
    
    constexpr const constant T& operator [] (size_t pos) const constant
    {
        return elements[pos];
    }
    
    threadgroup T& operator [] (size_t pos) threadgroup
    {
        return elements[pos];
    }
    constexpr const threadgroup T& operator [] (size_t pos) const threadgroup
    {
        return elements[pos];
    }
};

// Implementation of the GLSL mod() function, which is slightly different than Metal fmod()
template<typename Tx, typename Ty>
inline Tx mod(Tx x, Ty y)
{
    return x - y * floor(x / y);
}

struct Uniforms
{
    float4 u_view;
    float4 u_light;
    float4 u_player;
    float4 u_mood;
    float4 u_cell;
    float4 u_grid;
    float4 u_fx;
    float4 u_lamp;
    float4 u_sky;
    float4 u_turn;
    float4 u_toward;
    float4 u_direct;
    float4 u_open;
    float4 u_wind;
    float4 u_snow;
    float4 u_window;
    float4 u_tall;
    float4 u_hole;
    float4 u_air;
    float4 u_tiles[2];
    float4 u_rings[32];
    float4 u_plants;
    float4 u_treads[64];
    float4 u_shade;
    float4 u_span;
};

constant spvUnsafeArray<float4, 5> _381 = spvUnsafeArray<float4, 5>({ float4(0.939999997615814208984375, 0.3400000035762786865234375, 0.89999997615814208984375, 0.699999988079071044921875), float4(0.2599999904632568359375, 0.9700000286102294921875, 2.2999999523162841796875, 1.2999999523162841796875), float4(-0.769999980926513671875, 0.63999998569488525390625, 3.400000095367431640625, 1.60000002384185791015625), float4(0.63999998569488525390625, -0.769999980926513671875, 4.599999904632568359375, 2.099999904632568359375), float4(-0.17000000178813934326171875, -0.980000019073486328125, 6.099999904632568359375, 2.400000095367431640625) });
constant spvUnsafeArray<float, 5> _390 = spvUnsafeArray<float, 5>({ 0.0500000007450580596923828125, 0.064999997615814208984375, 0.054999999701976776123046875, 0.04500000178813934326171875, 0.02999999932944774627685546875 });
constant spvUnsafeArray<float2, 6> _848 = spvUnsafeArray<float2, 6>({ float2(1.0, 0.0), float2(0.0, 1.0), float2(1.0), float2(-1.0, 1.0), float2(2.0, 0.0), float2(0.0, 2.0) });

struct main0_out
{
    float4 frag [[color(0)]];
    float gl_FragDepth [[depth(any)]];
};

static inline __attribute__((always_inline))
bool on_water(constant Uniforms& _195, thread float4& gl_FragCoord, texture2d<float> tex4, sampler tex4Smplr)
{
    float2 size = round((float2(6.0, 10.0) * _195.u_view.w) / float2(720.0)) * _195.u_view.z;
    int2 at = int2((gl_FragCoord.xy + mod(_195.u_view.xy, size)) / size);
    return (floor((tex4.read(uint2(at), 0).w * 16.0) + 0.5) - 1.0) == 2.0;
}

static inline __attribute__((always_inline))
float2 turned(thread const float2& v, constant Uniforms& _195)
{
    return float2((v.x * _195.u_turn.x) - (v.y * _195.u_turn.y), (v.x * _195.u_turn.y) + (v.y * _195.u_turn.x));
}

static inline __attribute__((always_inline))
float3 afloat(thread float2& px, constant Uniforms& _195)
{
    px = (px + _195.u_view.xy) / float2(_195.u_player.w);
    float away = 2.0 * (px.y - (-0.17319999635219573974609375));
    float2 param = float2(away + px.x, away - px.x) * 0.707106769084930419921875;
    return float3(turned(param, _195), -0.20000000298023223876953125);
}

static inline __attribute__((always_inline))
float hash(thread float2& p)
{
    p = fract(p * float2(0.103100001811981201171875, 0.10300000011920928955078125));
    p += float2(dot(p, p.yx + float2(33.3300018310546875)));
    return fract(((p.x + p.y) * p.x) * 7.13000011444091796875);
}

static inline __attribute__((always_inline))
float _noise(thread const float2& p)
{
    float2 i = floor(p);
    float2 f = fract(p);
    f = (f * f) * (float2(3.0) - (f * 2.0));
    float2 param = i;
    float _156 = hash(param);
    float2 param_1 = i + float2(1.0, 0.0);
    float _163 = hash(param_1);
    float2 param_2 = i + float2(0.0, 1.0);
    float _171 = hash(param_2);
    float2 param_3 = i + float2(1.0);
    float _176 = hash(param_3);
    return mix(mix(_156, _163, f.x), mix(_171, _176, f.x), f.y);
}

static inline __attribute__((always_inline))
float2 waves(thread const float2& p, thread const float& t)
{
    float2 slope = float2(0.0);
    for (int i = 0; i < 5; i++)
    {
        float4 w = _381[i];
        float2 param = (p * 0.449999988079071044921875) + float2(float(i) * 7.30000019073486328125);
        float bend = 1.60000002384185791015625 * _noise(param);
        slope += ((w.xy * _390[i]) * cos((((dot(w.xy, p) * w.z) - (w.w * t)) + bend) + (float(i) * 1.89999997615814208984375)));
    }
    return slope;
}

static inline __attribute__((always_inline))
float puddles(thread const float2& p, thread const float& wet)
{
    float2 param = (p * 0.800000011920928955078125) + float2(11.0);
    float2 param_1 = (p * 2.2999999523162841796875) + float2(5.0);
    float2 param_2 = p * 6.5;
    float hollow = ((_noise(param) * 0.60000002384185791015625) + (_noise(param_1) * 0.25)) + (_noise(param_2) * 0.1500000059604644775390625);
    return smoothstep(0.5, 0.7200000286102294921875, hollow) * smoothstep(0.4000000059604644775390625, 1.0, wet);
}

static inline __attribute__((always_inline))
bool splashes(thread const float2& p, constant Uniforms& _195)
{
    bool _497 = _195.u_open.w > 0.4000000059604644775390625;
    bool _508;
    if (_497)
    {
        float2 param = p;
        float param_1 = _195.u_open.w;
        _508 = puddles(param, param_1) > 0.20000000298023223876953125;
    }
    else
    {
        _508 = _497;
    }
    return _508;
}

static inline __attribute__((always_inline))
float3 rings(thread const float2& p, constant Uniforms& _195)
{
    float3 sum = float3(0.0);
    for (int i = 0; i < int(_195.u_snow.w); i++)
    {
        float4 r = _195.u_rings[i];
        float2 off = p - r.xy;
        float d = length(off);
        float behind = (r.z * 1.5) - d;
        bool _549 = (behind < 0.0) || (behind > 1.60000002384185791015625);
        bool _564;
        if (!_549)
        {
            bool _555 = r.w < 0.0;
            bool _563;
            if (_555)
            {
                float2 param = r.xy;
                _563 = !splashes(param, _195);
            }
            else
            {
                _563 = _555;
            }
            _564 = _563;
        }
        else
        {
            _564 = _549;
        }
        if (_564)
        {
            continue;
        }
        float left = 1.0 - (r.z / 2.599999904632568359375);
        float tall = ((((abs(r.w) * left) * sqrt(left)) * smoothstep(0.0, 0.25, behind)) * (1.0 - (behind / 1.60000002384185791015625))) / (0.699999988079071044921875 + (0.300000011920928955078125 * d));
        float turn = behind * 7.599999904632568359375;
        sum += (float3((off * ((-cos(turn)) * 0.449999988079071044921875)) / float2(fast::max(d, 0.100000001490116119384765625)), sin(turn)) * tall);
    }
    return sum;
}

static inline __attribute__((always_inline))
float2 unturned(thread const float2& v, constant Uniforms& _195)
{
    return float2((v.x * _195.u_turn.x) + (v.y * _195.u_turn.y), (v.y * _195.u_turn.x) - (v.x * _195.u_turn.y));
}

static inline __attribute__((always_inline))
float3 iso(thread const float3& p, constant Uniforms& _195)
{
    float2 param = p.xy;
    float2 q = unturned(param, _195);
    float right = (q.x - q.y) * 0.707106769084930419921875;
    float away = (q.x + q.y) * 0.707106769084930419921875;
    float depth = ((((away * 0.865999996662139892578125) - (p.z * 0.5)) - _195.u_mood.w) / 40.0) * _195.u_tall.z;
    return float3(float2(right, (away * 0.5) + (p.z * 0.865999996662139892578125)) * _195.u_player.w, depth);
}

static inline __attribute__((always_inline))
float4 tap(thread const float2& at, texture2d<float> tex1, sampler tex1Smplr)
{
    return tex1.sample(tex1Smplr, (at / float2(int2(tex1.get_width(), tex1.get_height()))));
}

static inline __attribute__((always_inline))
float peak(thread const float3& c)
{
    return fast::max(c.x, fast::max(c.y, c.z));
}

static inline __attribute__((always_inline))
bool solid_at(thread const int2& p, texture2d<float> tex1, sampler tex1Smplr)
{
    float4 c = tex1.read(uint2(p), 0);
    bool _731 = c.w > 0.0;
    bool _739;
    if (_731)
    {
        float3 param = c.xyz;
        _739 = peak(param) > 0.0;
    }
    else
    {
        _739 = _731;
    }
    return _739;
}

static inline __attribute__((always_inline))
float nearest(thread const float2& cell, thread float& cover, texture2d<float> tex1, sampler tex1Smplr, texture2d<float> tex3, sampler tex3Smplr)
{
    int2 first = int2(cell * float2(4.0, 6.0));
    float depth = 1.0;
    float shadow = 1.0;
    cover = 0.0;
    for (int y = 0; y < 6; y++)
    {
        for (int x = 0; x < 4; x++)
        {
            float d = tex3.read(uint2((first + int2(x, y))), 0).x;
            int2 param = first + int2(x, y);
            if (solid_at(param, tex1, tex1Smplr))
            {
                depth = fast::min(depth, d);
                cover += 0.0416666679084300994873046875;
            }
            else
            {
                shadow = fast::min(shadow, d);
            }
        }
    }
    return (cover > 0.0) ? depth : shadow;
}

static inline __attribute__((always_inline))
float in_mirror(thread const float& sheet, thread const float& depth, constant Uniforms& _195)
{
    return sheet - ((0.00150000001303851604461669921875 + (0.001000000047497451305389404296875 * (1.0 - fast::clamp(depth, 0.0, 1.0)))) * _195.u_span.z);
}

static inline __attribute__((always_inline))
float3 grade(thread float3& c, thread const float& depth, thread const float& fade, constant Uniforms& _195)
{
    float far = smoothstep(0.02999999932944774627685546875, 0.2599999904632568359375, depth);
    float near = smoothstep(0.0, -0.180000007152557373046875, depth);
    float grey = dot(c, float3(0.300000011920928955078125, 0.550000011920928955078125, 0.1500000059604644775390625));
    c = mix(c, (((float3(0.02999999932944774627685546875, 0.0579999983310699462890625, 0.100000001490116119384765625) * _195.u_mood.y) * _195.u_air.w) + (float3(0.300000011920928955078125, 0.4199999868869781494140625, 0.62000000476837158203125) * grey)) * _195.u_sky.xyz, float3(far * 0.64999997615814208984375));
    c = fast::max(mix(float3(grey), c, float3(1.0 + (near * 0.300000011920928955078125))), float3(0.0)) * (1.0 - (near * 0.119999997317790985107421875));
    float3 past = float3(0.085000000894069671630859375, 0.085000000894069671630859375, 0.078000001609325408935546875) + (float3(0.980000019073486328125, 0.949999988079071044921875, 0.839999973773956298828125) * dot(c, float3(0.300000011920928955078125, 0.550000011920928955078125, 0.1500000059604644775390625)));
    return mix(c, past, float3(_195.u_fx.x * fade));
}

static inline __attribute__((always_inline))
void put(thread const float3& c, thread const float& depth, thread const float& glows, constant Uniforms& _195, thread float& gl_FragDepth, thread float4& frag)
{
    gl_FragDepth = (_195.u_grid.w > 0.5) ? 0.0 : depth;
    float far = ((gl_FragDepth * 2.0) - 1.0) * _195.u_tall.y;
    float3 param = c;
    float param_1 = far;
    float param_2 = (_195.u_grid.w > 0.5) ? 0.4099999964237213134765625 : 0.550000011920928955078125;
    float3 _1032 = grade(param, param_1, param_2, _195);
    frag = float4(_1032, (_195.u_grid.w > 0.5) ? 0.0 : glows);
}

static inline __attribute__((always_inline))
float beyond(thread const float2& cell, thread const float2& step_, thread const float& depth, constant Uniforms& _195, texture2d<float> tex1, sampler tex1Smplr, texture2d<float> tex3, sampler tex3Smplr)
{
    int2 p = int2(((cell + step_) + float2(0.5)) * float2(4.0, 6.0));
    int2 param = p;
    float _820;
    if (solid_at(param, tex1, tex1Smplr))
    {
        _820 = (tex3.read(uint2(p), 0).x - depth) / (0.0108000002801418304443359375 * _195.u_tall.z);
    }
    else
    {
        _820 = 9.0;
    }
    return _820;
}

static inline __attribute__((always_inline))
float3 relief(thread const float2& cell, thread const float& depth, constant Uniforms& _195, texture2d<float> tex1, sampler tex1Smplr, texture2d<float> tex3, sampler tex3Smplr)
{
    float shade = 0.0;
    float edge = 0.0;
    float sum = 0.0;
    float count = 0.0;
    float2 _909;
    float _925;
    for (int i = 0; i < 6; i++)
    {
        float2 param = cell;
        float2 param_1 = _848[i];
        float param_2 = depth;
        float a = beyond(param, param_1, param_2, _195, tex1, tex1Smplr, tex3, tex3Smplr);
        float2 param_3 = cell;
        float2 param_4 = -_848[i];
        float param_5 = depth;
        float b = beyond(param_3, param_4, param_5, _195, tex1, tex1Smplr, tex3, tex3Smplr);
        float reach = (i < 4) ? 1.0 : 0.60000002384185791015625;
        for (int side = 0; side < 2; side++)
        {
            float here = (side == 0) ? a : b;
            float there = (side == 0) ? b : a;
            if (side == 0)
            {
                _909 = _848[i];
            }
            else
            {
                _909 = -_848[i];
            }
            float2 to = _909;
            if (there < 8.0)
            {
                _925 = fast::clamp(-there, -0.119999997317790985107421875, 0.119999997317790985107421875);
            }
            else
            {
                _925 = 0.0;
            }
            float slope = _925;
            float facing = dot(fast::normalize(to), float2(-0.60000002384185791015625, 0.800000011920928955078125));
            if (here < 8.0)
            {
                shade = fast::max(shade, reach * smoothstep(0.02500000037252902984619140625, 0.14000000059604644775390625, (-here) + slope));
                sum += fast::clamp(here, -0.5, 0.5);
                count += 1.0;
            }
            else
            {
                if (i < 2)
                {
                    shade = fast::max(shade, -facing);
                }
            }
            if (i < 4)
            {
                edge = fast::max(edge, fast::clamp((1.2000000476837158203125 * facing) - 0.0500000007450580596923828125, 0.0, 1.0) * smoothstep(0.0500000007450580596923828125, 0.2199999988079071044921875, here - slope));
            }
        }
    }
    return float3(shade, edge * (1.0 - shade), fast::clamp((sum / fast::max(count, 1.0)) * 5.0, -1.0, 1.0));
}

fragment main0_out main0(constant Uniforms& _195 [[buffer(0)]], texture2d<float> tex0 [[texture(0)]], texture2d<float> tex1 [[texture(1)]], texture2d<float> tex2 [[texture(2)]], texture2d<float> tex3 [[texture(3)]], texture2d<float> tex4 [[texture(4)]], sampler tex0Smplr [[sampler(0)]], sampler tex1Smplr [[sampler(1)]], sampler tex2Smplr [[sampler(2)]], sampler tex3Smplr [[sampler(3)]], sampler tex4Smplr [[sampler(4)]], float4 gl_FragCoord [[position]])
{
    main0_out out = {};
    bool loose = false;
    float2 at = (gl_FragCoord.xy + _195.u_cell.zw) / _195.u_cell.xy;
    float2 cell = floor(at);
    float2 from = cell;
    bool mirror = _195.u_grid.z > 1.5;
    bool first = _195.u_grid.z > 3.5;
    float sheet = 0.0;
    float facing = 1.0;
    if (mirror)
    {
        if (!on_water(_195, gl_FragCoord, tex4, tex4Smplr))
        {
            discard_fragment();
        }
        float2 param = ((cell + float2(0.5)) * _195.u_cell.xy) - _195.u_cell.zw;
        float3 _1132 = afloat(param, _195);
        float2 at_1 = _1132.xy;
        float2 param_1 = at_1;
        float param_2 = _195.u_mood.x;
        float2 param_3 = at_1;
        float2 param_4 = waves(param_1, param_2) + rings(param_3, _195).xy;
        float2 slope = unturned(param_4, _195);
        float2 swerve = float2(slope.x - slope.y, slope.x + slope.y);
        from += (((swerve * float2(0.550000011920928955078125, 0.3499999940395355224609375)) * _195.u_player.w) / _195.u_cell.xy);
        facing = smoothstep(-0.1599999964237213134765625, 0.0199999995529651641845703125, swerve.y);
        float2 param_5 = gl_FragCoord.xy;
        float3 _1181 = afloat(param_5, _195);
        float3 param_6 = _1181;
        sheet = (iso(param_6, _195).z * 0.5) + 0.5;
    }
    float4 sum = float4(0.0);
    float4 best = float4(0.0);
    float top = 0.0;
    float low = 1.0;
    float mean = 0.0;
    spvUnsafeArray<float, 6> v;
    for (int i = 0; i < 6; i++)
    {
        float2 param_7 = ((from * float2(4.0, 6.0)) + (float2(float(i % 2), float(2 - (i / 2))) * 2.0)) + float2(1.0);
        float4 c = tap(param_7, tex1, tex1Smplr);
        sum += (c / float4(6.0));
        float3 param_8 = c.xyz;
        v[i] = powr(fast::min(peak(param_8), 1.0), 0.60000002384185791015625);
        if (v[i] > top)
        {
            best = c;
        }
        top = fast::max(top, v[i]);
        low = fast::min(low, v[i]);
        mean += (v[i] / 6.0);
    }
    if ((sum.w == 0.0) && (!first))
    {
        discard_fragment();
    }
    float2 param_9 = from;
    float param_10;
    float _1274 = nearest(param_9, param_10, tex1, tex1Smplr, tex3, tex3Smplr);
    float cover = param_10;
    float depth = _1274;
    if (cover == 0.0)
    {
        if (first && (depth < 1.0))
        {
            float param_11 = sheet;
            float param_12 = depth;
            out.gl_FragDepth = in_mirror(param_11, param_12, _195);
            out.frag = float4(0.0);
            return out;
        }
        bool _1304;
        if (!mirror)
        {
            _1304 = tex1.read(uint2(int2(at * float2(4.0, 6.0))), 0).w == 0.0;
        }
        else
        {
            _1304 = mirror;
        }
        if (_1304)
        {
            discard_fragment();
        }
        if (on_water(_195, gl_FragCoord, tex4, tex4Smplr))
        {
            discard_fragment();
        }
        float3 param_13 = float3(0.0);
        float param_14 = depth;
        float param_15 = 0.0;
        put(param_13, param_14, param_15, _195, out.gl_FragDepth, out.frag);
        return out;
    }
    bool drawing = _195.u_grid.w > 0.5;
    bool even = low > (0.800000011920928955078125 * top);
    float steps = even ? 2.0 : 3.0;
    if (drawing && even)
    {
        float _1337;
        if (top < 0.5)
        {
            _1337 = 1.0;
        }
        else
        {
            _1337 = (top < 0.800000011920928955078125) ? 2.0 : 3.0;
        }
        steps = _1337;
    }
    float close_by = smoothstep(8.0, 11.0, _195.u_player.w / _195.u_cell.y);
    float3 _1354;
    if (drawing)
    {
        _1354 = float3(0.0);
    }
    else
    {
        float2 param_16 = from;
        float param_17 = depth;
        _1354 = relief(param_16, param_17, _195, tex1, tex1Smplr, tex3, tex3Smplr) * close_by;
    }
    float3 form = _1354;
    steps *= ((1.0 + (0.25 * fast::min(form.z, 0.0))) - (0.20000000298023223876953125 * form.x));
    int2 key = int2(0);
    for (int i_1 = 0; i_1 < 6; i_1++)
    {
        int level0 = int((steps * powr(v[i_1] / top, 1.60000002384185791015625)) + 0.5);
        int _1399 = i_1 / 3;
        key[_1399] += (level0 << (2 * (i_1 % 3)));
    }
    float2 param_18 = cell + _195.u_grid.xy;
    float _1423 = hash(param_18);
    float letter = floor((tex2.read(uint2(key), 0)[int(_1423 * 4.0) & 3] * 255.0) + 0.5);
    float2 in_cell = fract(at);
    float2 slot = float2(mod(letter, 16.0), floor(letter / 16.0));
    float2 px = ((slot + float2(in_cell.x, 0.0)) * float2(32.0, 52.0)) + float2(0.0, 0.0 + ((1.0 - in_cell.y) * 40.0));
    float lod = log2(fast::max(32.0 / _195.u_cell.x, 40.0 / _195.u_cell.y)) - 0.800000011920928955078125;
    float ink = tex0.sample(tex0Smplr, (px / float2(int2(tex0.get_width(), tex0.get_height()))), level(lod)).x;
    float _1484;
    if (top < 0.0500000007450580596923828125)
    {
        _1484 = 0.0;
    }
    else
    {
        _1484 = 0.25 + (0.949999988079071044921875 * top);
    }
    float lit = _1484;
    if (drawing)
    {
        lit = 0.07999999821186065673828125 + ((1.10000002384185791015625 * top) * top);
        lit *= mix(0.300000011920928955078125, 1.0, smoothstep(0.5, 0.949999988079071044921875, mean / fast::max(top, 0.001000000047497451305389404296875)));
    }
    float backing = drawing ? 0.2199999988079071044921875 : 0.300000011920928955078125;
    float _1515;
    if (drawing)
    {
        _1515 = 0.0;
    }
    else
    {
        _1515 = _195.u_turn.w;
    }
    float wash = _1515;
    float3 own = sum.xyz / float3(fast::max(cover, 0.5));
    if (wash > 0.0)
    {
        float4 texel = tex1.read(uint2(int2(from * float2(4.0, 6.0))), 0);
        bool _1543 = texel.w > 0.0;
        bool _1551;
        if (_1543)
        {
            float3 param_19 = texel.xyz;
            _1551 = peak(param_19) > 0.0;
        }
        else
        {
            _1551 = _1543;
        }
        bool there = _1551;
        if ((!there) && (ink < 0.3499999940395355224609375))
        {
            bool _1566;
            if (!mirror)
            {
                _1566 = texel.w == 0.0;
            }
            else
            {
                _1566 = mirror;
            }
            bool _1571;
            if (!_1566)
            {
                _1571 = on_water(_195, gl_FragCoord, tex4, tex4Smplr);
            }
            else
            {
                _1571 = _1566;
            }
            if (_1571)
            {
                discard_fragment();
            }
            float3 param_20 = float3(0.0);
            float param_21 = depth;
            float param_22 = 0.0;
            put(param_20, param_21, param_22, _195, out.gl_FragDepth, out.frag);
            return out;
        }
        float3 _1582;
        if (there)
        {
            _1582 = mix(sum.xyz / float3(cover), texel.xyz, float3(0.699999988079071044921875));
        }
        else
        {
            _1582 = sum.xyz / float3(cover);
        }
        own = _1582;
        backing = mix(backing, 1.0, wash);
        lit *= (1.0 - (0.699999988079071044921875 * wash));
    }
    else
    {
        if ((cover < (0.5 * close_by)) && (ink < 0.3499999940395355224609375))
        {
            discard_fragment();
        }
    }
    float3 param_23 = best.xyz;
    float3 c_1 = (own * backing) + (((best.xyz / float3(fast::max(peak(param_23), 0.0040000001899898052215576171875))) * lit) * ink);
    float3 param_24 = c_1;
    c_1 = mix(c_1, (((c_1 * c_1) / float3(fast::max(peak(param_24), 0.0040000001899898052215576171875))) * 0.3499999940395355224609375) + (c_1 * 0.119999997317790985107421875), float3(form.x * 0.949999988079071044921875));
    c_1 *= ((1.0 + (0.20000000298023223876953125 * form.z)) + (0.300000011920928955078125 * form.y));
    c_1 += (((float3(0.0199999995529651641845703125, 0.0320000015199184417724609375, 0.0599999986588954925537109375) * _195.u_sky.xyz) * form.y) * (0.4000000059604644775390625 + ink));
    if (mirror)
    {
        float param_25 = sheet;
        float param_26 = depth;
        out.gl_FragDepth = in_mirror(param_25, param_26, _195);
        c_1 = fast::min(c_1, float3(0.800000011920928955078125)) * float3(0.660000026226043701171875, 0.7599999904632568359375, 1.0);
        float3 param_27 = c_1;
        float param_28 = ((sheet * 2.0) - 1.0) * _195.u_tall.y;
        float param_29 = 0.550000011920928955078125;
        float3 _1708 = grade(param_27, param_28, param_29, _195);
        float _1710;
        if (first)
        {
            _1710 = 0.0;
        }
        else
        {
            _1710 = best.w * mix(0.449999988079071044921875, 1.0, facing);
        }
        out.frag = float4(_1708, _1710);
        return out;
    }
    bool _1730 = best.w > 0.4199999868869781494140625;
    bool _1737;
    if (_1730)
    {
        _1737 = best.w < 0.4699999988079071044921875;
    }
    else
    {
        _1737 = _1730;
    }
    float3 param_30 = c_1;
    float param_31 = drawing ? 0.0 : depth;
    float param_32 = float(_1737);
    put(param_30, param_31, param_32, _195, out.gl_FragDepth, out.frag);
    return out;
}

//@ bright.vert 6e0d7f24f91d97ec
#include <metal_stdlib>
#include <simd/simd.h>

using namespace metal;

struct Uniforms
{
    float4 u_view;
    float4 u_light;
    float4 u_player;
    float4 u_mood;
    float4 u_cell;
    float4 u_grid;
    float4 u_fx;
    float4 u_lamp;
    float4 u_sky;
    float4 u_turn;
    float4 u_toward;
    float4 u_direct;
    float4 u_open;
    float4 u_wind;
    float4 u_snow;
    float4 u_window;
    float4 u_tall;
    float4 u_hole;
    float4 u_air;
    float4 u_tiles[2];
    float4 u_rings[32];
    float4 u_plants;
    float4 u_treads[64];
    float4 u_shade;
    float4 u_span;
};

struct main0_out
{
    float4 gl_Position [[position]];
};

struct main0_in
{
    float2 corner [[attribute(0)]];
};

vertex main0_out main0(main0_in in [[stage_in]])
{
    main0_out out = {};
    bool loose = false;
    out.gl_Position = float4(in.corner.x * 4.0, (in.corner.y * 4.0) - 1.0, 0.0, 1.0);
    out.gl_Position.z = (out.gl_Position.z + out.gl_Position.w) * 0.5;       // Adjust clip-space for Metal
    out.gl_Position.y = -(out.gl_Position.y);    // Invert Y-axis for Metal
    return out;
}

//@ bright.frag a7ddce9dc4c5b9c4
#include <metal_stdlib>
#include <simd/simd.h>

using namespace metal;

struct Uniforms
{
    float4 u_view;
    float4 u_light;
    float4 u_player;
    float4 u_mood;
    float4 u_cell;
    float4 u_grid;
    float4 u_fx;
    float4 u_lamp;
    float4 u_sky;
    float4 u_turn;
    float4 u_toward;
    float4 u_direct;
    float4 u_open;
    float4 u_wind;
    float4 u_snow;
    float4 u_window;
    float4 u_tall;
    float4 u_hole;
    float4 u_air;
    float4 u_tiles[2];
    float4 u_rings[32];
    float4 u_plants;
    float4 u_treads[64];
    float4 u_shade;
    float4 u_span;
};

struct main0_out
{
    float4 frag [[color(0)]];
};

fragment main0_out main0(constant Uniforms& _71 [[buffer(0)]], texture2d<float> tex0 [[texture(0)]], sampler tex0Smplr [[sampler(0)]], float4 gl_FragCoord [[position]])
{
    main0_out out = {};
    bool loose = false;
    float3 sum = float3(0.0);
    for (int y = 0; y < 4; y++)
    {
        for (int x = 0; x < 4; x++)
        {
            float4 t = tex0.sample(tex0Smplr, ((floor(gl_FragCoord.xy) + ((float2(float(x), float(y)) + float2(0.5)) / float2(4.0))) / _71.u_view.zw));
            sum += (t.xyz * t.w);
        }
    }
    out.frag = float4((sum / float3(16.0)) * 30.0, 1.0);
    return out;
}

//@ blur.vert 843d93503aa730d1
#include <metal_stdlib>
#include <simd/simd.h>

using namespace metal;

struct Uniforms
{
    float4 u_view;
    float4 u_light;
    float4 u_player;
    float4 u_mood;
    float4 u_cell;
    float4 u_grid;
    float4 u_fx;
    float4 u_lamp;
    float4 u_sky;
    float4 u_turn;
    float4 u_toward;
    float4 u_direct;
    float4 u_open;
    float4 u_wind;
    float4 u_snow;
    float4 u_window;
    float4 u_tall;
    float4 u_hole;
    float4 u_air;
    float4 u_tiles[2];
    float4 u_rings[32];
    float4 u_plants;
    float4 u_treads[64];
    float4 u_shade;
    float4 u_span;
};

struct main0_out
{
    float4 gl_Position [[position]];
};

struct main0_in
{
    float2 corner [[attribute(0)]];
};

vertex main0_out main0(main0_in in [[stage_in]])
{
    main0_out out = {};
    bool loose = false;
    out.gl_Position = float4(in.corner.x * 4.0, (in.corner.y * 4.0) - 1.0, 0.0, 1.0);
    out.gl_Position.z = (out.gl_Position.z + out.gl_Position.w) * 0.5;       // Adjust clip-space for Metal
    out.gl_Position.y = -(out.gl_Position.y);    // Invert Y-axis for Metal
    return out;
}

//@ blur.frag f7390292825fa819
#include <metal_stdlib>
#include <simd/simd.h>

using namespace metal;

struct Uniforms
{
    float4 u_view;
    float4 u_light;
    float4 u_player;
    float4 u_mood;
    float4 u_cell;
    float4 u_grid;
    float4 u_fx;
    float4 u_lamp;
    float4 u_sky;
    float4 u_turn;
    float4 u_toward;
    float4 u_direct;
    float4 u_open;
    float4 u_wind;
    float4 u_snow;
    float4 u_window;
    float4 u_tall;
    float4 u_hole;
    float4 u_air;
    float4 u_tiles[2];
    float4 u_rings[32];
    float4 u_plants;
    float4 u_treads[64];
    float4 u_shade;
    float4 u_span;
};

struct main0_out
{
    float4 frag [[color(0)]];
};

fragment main0_out main0(constant Uniforms& _59 [[buffer(0)]], texture2d<float> tex0 [[texture(0)]], sampler tex0Smplr [[sampler(0)]], float4 gl_FragCoord [[position]])
{
    main0_out out = {};
    bool loose = false;
    float3 sum = float3(0.0);
    float weights = 0.0;
    for (int i = -10; i <= 10; i++)
    {
        float w = exp((-float(i * i)) / 32.0);
        sum += (tex0.sample(tex0Smplr, ((gl_FragCoord.xy / _59.u_view.zw) + (_59.u_cell.xy * float(i)))).xyz * w);
        weights += w;
    }
    out.frag = float4(sum / float3(weights), 1.0);
    return out;
}

//@ compose.vert 26267b5149dbe14e
#include <metal_stdlib>
#include <simd/simd.h>

using namespace metal;

struct Uniforms
{
    float4 u_view;
    float4 u_light;
    float4 u_player;
    float4 u_mood;
    float4 u_cell;
    float4 u_grid;
    float4 u_fx;
    float4 u_lamp;
    float4 u_sky;
    float4 u_turn;
    float4 u_toward;
    float4 u_direct;
    float4 u_open;
    float4 u_wind;
    float4 u_snow;
    float4 u_window;
    float4 u_tall;
    float4 u_hole;
    float4 u_air;
    float4 u_tiles[2];
    float4 u_rings[32];
    float4 u_plants;
    float4 u_treads[64];
    float4 u_shade;
    float4 u_span;
};

struct main0_out
{
    float4 gl_Position [[position]];
};

struct main0_in
{
    float2 corner [[attribute(0)]];
};

vertex main0_out main0(main0_in in [[stage_in]])
{
    main0_out out = {};
    bool loose = false;
    out.gl_Position = float4(in.corner.x * 4.0, (in.corner.y * 4.0) - 1.0, 0.0, 1.0);
    out.gl_Position.z = (out.gl_Position.z + out.gl_Position.w) * 0.5;       // Adjust clip-space for Metal
    out.gl_Position.y = -(out.gl_Position.y);    // Invert Y-axis for Metal
    return out;
}

//@ compose.frag cdf1d1c05cf562b4
#pragma clang diagnostic ignored "-Wmissing-prototypes"
#pragma clang diagnostic ignored "-Wmissing-braces"

#include <metal_stdlib>
#include <simd/simd.h>

using namespace metal;

template<typename T, size_t Num>
struct spvUnsafeArray
{
    T elements[Num ? Num : 1];
    
    thread T& operator [] (size_t pos) thread
    {
        return elements[pos];
    }
    constexpr const thread T& operator [] (size_t pos) const thread
    {
        return elements[pos];
    }
    
    device T& operator [] (size_t pos) device
    {
        return elements[pos];
    }
    constexpr const device T& operator [] (size_t pos) const device
    {
        return elements[pos];
    }
    
    constexpr const constant T& operator [] (size_t pos) const constant
    {
        return elements[pos];
    }
    
    threadgroup T& operator [] (size_t pos) threadgroup
    {
        return elements[pos];
    }
    constexpr const threadgroup T& operator [] (size_t pos) const threadgroup
    {
        return elements[pos];
    }
};

// Implementation of the GLSL mod() function, which is slightly different than Metal fmod()
template<typename Tx, typename Ty>
inline Tx mod(Tx x, Ty y)
{
    return x - y * floor(x / y);
}

struct Uniforms
{
    float4 u_view;
    float4 u_light;
    float4 u_player;
    float4 u_mood;
    float4 u_cell;
    float4 u_grid;
    float4 u_fx;
    float4 u_lamp;
    float4 u_sky;
    float4 u_turn;
    float4 u_toward;
    float4 u_direct;
    float4 u_open;
    float4 u_wind;
    float4 u_snow;
    float4 u_window;
    float4 u_tall;
    float4 u_hole;
    float4 u_air;
    float4 u_tiles[2];
    float4 u_rings[32];
    float4 u_plants;
    float4 u_treads[64];
    float4 u_shade;
    float4 u_span;
};

constant spvUnsafeArray<int, 16> _57 = spvUnsafeArray<int, 16>({ 0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5 });

struct main0_out
{
    float4 frag [[color(0)]];
};

static inline __attribute__((always_inline))
float bayer(thread const float2& at)
{
    int2 p = int2(mod(at, float2(4.0)));
    int i = p.x + (p.y * 4);
    return (float(_57[i]) + 0.5) / 16.0;
}

fragment main0_out main0(constant Uniforms& _82 [[buffer(0)]], texture2d<float> tex0 [[texture(0)]], texture2d<float> tex1 [[texture(1)]], sampler tex0Smplr [[sampler(0)]], sampler tex1Smplr [[sampler(1)]], float4 gl_FragCoord [[position]])
{
    main0_out out = {};
    bool loose = false;
    float2 at = gl_FragCoord.xy;
    if (any(_82.u_cell.xy != float2(0.0)))
    {
        float2 _103;
        if (dot(at, _82.u_grid.xy) > _82.u_grid.z)
        {
            _103 = _82.u_cell.xy;
        }
        else
        {
            _103 = -_82.u_cell.xy;
        }
        at -= _103;
    }
    float2 uv = at / _82.u_view.zw;
    float3 c = tex0.sample(tex0Smplr, uv).xyz;
    float3 glow = tex1.sample(tex1Smplr, uv).xyz;
    glow *= (((float3(1.0) - (c * 0.699999988079071044921875)) * (0.60000002384185791015625 / (1.0 + (1.5 * fast::max(glow.x, fast::max(glow.y, glow.z)))))) * _82.u_sky.w);
    float3 _173;
    if (all(glow == float3(0.0)))
    {
        _173 = float3(0.0);
    }
    else
    {
        float2 param = gl_FragCoord.xy;
        _173 = float3((bayer(param) - 0.5) / 255.0);
    }
    float3 grain = _173;
    float3 lit = c + glow;
    if (_82.u_cell.z > 0.0)
    {
        float2 p = gl_FragCoord.xy / _82.u_view.zw;
        float4 from = float4(p, float2(1.0) - p);
        float4 k = float4(1.0) - smoothstep(_82.u_fx * 0.5, fast::max(_82.u_fx, float4(9.9999997473787516355514526367188e-05)), from);
        k *= step(float4(9.9999997473787516355514526367188e-05), _82.u_fx);
        lit *= (1.0 - (_82.u_cell.z * fast::max(fast::max(k.x, k.y), fast::max(k.z, k.w))));
        float2 param_1 = gl_FragCoord.xy;
        grain = float3((bayer(param_1) - 0.5) / 255.0);
    }
    out.frag = float4(lit + grain, 1.0);
    return out;
}

//@ glyph.vert 69967d5865ef392c
#pragma clang diagnostic ignored "-Wmissing-prototypes"
#pragma clang diagnostic ignored "-Wmissing-braces"

#include <metal_stdlib>
#include <simd/simd.h>

using namespace metal;

template<typename T, size_t Num>
struct spvUnsafeArray
{
    T elements[Num ? Num : 1];
    
    thread T& operator [] (size_t pos) thread
    {
        return elements[pos];
    }
    constexpr const thread T& operator [] (size_t pos) const thread
    {
        return elements[pos];
    }
    
    device T& operator [] (size_t pos) device
    {
        return elements[pos];
    }
    constexpr const device T& operator [] (size_t pos) const device
    {
        return elements[pos];
    }
    
    constexpr const constant T& operator [] (size_t pos) const constant
    {
        return elements[pos];
    }
    
    threadgroup T& operator [] (size_t pos) threadgroup
    {
        return elements[pos];
    }
    constexpr const threadgroup T& operator [] (size_t pos) const threadgroup
    {
        return elements[pos];
    }
};

// Implementation of the GLSL mod() function, which is slightly different than Metal fmod()
template<typename Tx, typename Ty>
inline Tx mod(Tx x, Ty y)
{
    return x - y * floor(x / y);
}

struct Uniforms
{
    float4 u_view;
    float4 u_light;
    float4 u_player;
    float4 u_mood;
    float4 u_cell;
    float4 u_grid;
    float4 u_fx;
    float4 u_lamp;
    float4 u_sky;
    float4 u_turn;
    float4 u_toward;
    float4 u_direct;
    float4 u_open;
    float4 u_wind;
    float4 u_snow;
    float4 u_window;
    float4 u_tall;
    float4 u_hole;
    float4 u_air;
    float4 u_tiles[2];
    float4 u_rings[32];
    float4 u_plants;
    float4 u_treads[64];
    float4 u_shade;
    float4 u_span;
};

constant spvUnsafeArray<float4, 5> _1719 = spvUnsafeArray<float4, 5>({ float4(0.939999997615814208984375, 0.3400000035762786865234375, 0.89999997615814208984375, 0.699999988079071044921875), float4(0.2599999904632568359375, 0.9700000286102294921875, 2.2999999523162841796875, 1.2999999523162841796875), float4(-0.769999980926513671875, 0.63999998569488525390625, 3.400000095367431640625, 1.60000002384185791015625), float4(0.63999998569488525390625, -0.769999980926513671875, 4.599999904632568359375, 2.099999904632568359375), float4(-0.17000000178813934326171875, -0.980000019073486328125, 6.099999904632568359375, 2.400000095367431640625) });
constant spvUnsafeArray<float, 5> _1727 = spvUnsafeArray<float, 5>({ 0.0500000007450580596923828125, 0.064999997615814208984375, 0.054999999701976776123046875, 0.04500000178813934326171875, 0.02999999932944774627685546875 });

struct main0_out
{
    float2 v_uv [[user(locn0)]];
    float3 v_color [[user(locn1)]];
    float v_shown [[user(locn2)]];
    float4 gl_Position [[position]];
};

struct main0_in
{
    float2 corner [[attribute(0)]];
    float3 pos [[attribute(1)]];
    float3 color [[attribute(2)]];
    float4 style [[attribute(3)]];
};

static inline __attribute__((always_inline))
float hash(thread float2& p)
{
    p = fract(p * float2(0.103100001811981201171875, 0.10300000011920928955078125));
    p += float2(dot(p, p.yx + float2(33.3300018310546875)));
    return fract(((p.x + p.y) * p.x) * 7.13000011444091796875);
}

static inline __attribute__((always_inline))
float _noise(thread const float2& p)
{
    float2 i = floor(p);
    float2 f = fract(p);
    f = (f * f) * (float2(3.0) - (f * 2.0));
    float2 param = i;
    float _365 = hash(param);
    float2 param_1 = i + float2(1.0, 0.0);
    float _372 = hash(param_1);
    float2 param_2 = i + float2(0.0, 1.0);
    float _380 = hash(param_2);
    float2 param_3 = i + float2(1.0);
    float _385 = hash(param_3);
    return mix(mix(_365, _372, f.x), mix(_380, _385, f.x), f.y);
}

static inline __attribute__((always_inline))
float2 unturned(thread const float2& v, constant Uniforms& _404)
{
    return float2((v.x * _404.u_turn.x) + (v.y * _404.u_turn.y), (v.y * _404.u_turn.x) - (v.x * _404.u_turn.y));
}

static inline __attribute__((always_inline))
float gust(thread const float2& q)
{
    float2 param = q * 0.2199999988079071044921875;
    float2 param_1 = (q * 0.61000001430511474609375) + float2(7.0);
    return smoothstep(0.4199999868869781494140625, 0.800000011920928955078125, (_noise(param) * 0.800000011920928955078125) + (_noise(param_1) * 0.20000000298023223876953125));
}

static inline __attribute__((always_inline))
float3 leaning(thread const float2& at, thread const float& sway, thread const float& up, constant Uniforms& _404)
{
    float t = _404.u_mood.x;
    float blows = length(_404.u_plants.xy);
    float2 q = at - (_404.u_wind.zw * 1.60000002384185791015625);
    float2 back = ((_404.u_plants.xy * 1.60000002384185791015625) * 2.5) * (0.2199999988079071044921875 + (0.100000001490116119384765625 * fast::min(up, 5.0)));
    float2 param = q + back;
    float2 param_1 = q + (back * 3.0);
    float push = fast::max((1.4500000476837158203125 * gust(param)) - (0.449999988079071044921875 * gust(param_1)), -0.4000000059604644775390625);
    float2 lean = (_404.u_plants.xy * sway) * (0.5 + (3.2000000476837158203125 * push));
    lean += ((float2(sin(((t * 1.39999997615814208984375) + (at.x * 0.60000002384185791015625)) + (at.y * 0.4000000059604644775390625)), sin(((t * 1.10000002384185791015625) + (at.y * 0.5)) - (at.x * 0.300000011920928955078125))) * sway) * (0.300000011920928955078125 + (0.25 * blows)));
    return float3(lean / float2(1.0 + (0.4000000059604644775390625 * length(lean))), push * fast::min(blows, 1.0));
}

static inline __attribute__((always_inline))
float2 trodden(thread const float3& root, constant Uniforms& _404)
{
    float2 sum = float2(0.0);
    for (int i = 0; i < int(_404.u_plants.w); i++)
    {
        float2 off = root.xy - _404.u_treads[i].xy;
        float far = length(off);
        float near = fast::max(1.0 - (far / 0.800000011920928955078125), 0.0) * _404.u_treads[i].w;
        bool _4108 = near > 0.0;
        bool _4119;
        if (_4108)
        {
            _4119 = abs(root.z - _404.u_treads[i].z) < 0.699999988079071044921875;
        }
        else
        {
            _4119 = _4108;
        }
        if (_4119)
        {
            sum += (((off / float2(fast::max(far, 0.0500000007450580596923828125))) * near) * 2.2000000476837158203125);
        }
    }
    return sum / float2(1.0 + (0.300000011920928955078125 * length(sum)));
}

static inline __attribute__((always_inline))
float4 probe(thread const int3& at, texture2d<float> u_probes, sampler u_probesSmplr)
{
    int2 xy = int2(mod(float2(at.xy), float2(48.0)));
    float4 t = u_probes.read(uint2(int2(xy.x + (48 * clamp(at.z, 0, 5)), xy.y)), 0);
    return float4(t.xyz * t.xyz, t.w);
}

static inline __attribute__((always_inline))
float4 fine_probes(thread const float3& p, constant Uniforms& _404, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float3 at = ((p - float3(0.0, 0.0, _404.u_shade.z)) / float3(0.5, 0.5, 0.60000002384185791015625)) - float3(0.5);
    int3 i = int3(floor(at));
    float3 f = at - floor(at);
    int3 param = i;
    int3 param_1 = i + int3(1, 0, 0);
    int3 param_2 = i + int3(0, 1, 0);
    int3 param_3 = i + int3(1, 1, 0);
    float4 low = mix(mix(probe(param, u_probes, u_probesSmplr), probe(param_1, u_probes, u_probesSmplr), float4(f.x)), mix(probe(param_2, u_probes, u_probesSmplr), probe(param_3, u_probes, u_probesSmplr), float4(f.x)), float4(f.y));
    int3 param_4 = i + int3(0, 0, 1);
    int3 param_5 = i + int3(1, 0, 1);
    int3 param_6 = i + int3(0, 1, 1);
    int3 param_7 = i + int3(1);
    float4 high = mix(mix(probe(param_4, u_probes, u_probesSmplr), probe(param_5, u_probes, u_probesSmplr), float4(f.x)), mix(probe(param_6, u_probes, u_probesSmplr), probe(param_7, u_probes, u_probesSmplr), float4(f.x)), float4(f.y));
    return mix(low, high, float4(f.z));
}

static inline __attribute__((always_inline))
float4 deep_probe(thread const int3& at, texture2d<float> u_probes, sampler u_probesSmplr)
{
    int2 xy = int2(mod(float2(at.xy), float2(32.0)));
    int k = clamp(at.z, 0, 17);
    int2 layer = int2(k % 9, k / 9) * int2(32);
    float4 t = u_probes.read(uint2(((int2(0, 48) + layer) + xy)), 0);
    return float4(t.xyz * t.xyz, t.w);
}

static inline __attribute__((always_inline))
float4 deep_probes(thread const float3& p, constant Uniforms& _404, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float3 at = ((p - float3(0.0, 0.0, _404.u_shade.w)) / float3(2.0)) - float3(0.5);
    int3 i = int3(floor(at));
    float3 f = at - floor(at);
    int3 param = i;
    int3 param_1 = i + int3(1, 0, 0);
    int3 param_2 = i + int3(0, 1, 0);
    int3 param_3 = i + int3(1, 1, 0);
    float4 low = mix(mix(deep_probe(param, u_probes, u_probesSmplr), deep_probe(param_1, u_probes, u_probesSmplr), float4(f.x)), mix(deep_probe(param_2, u_probes, u_probesSmplr), deep_probe(param_3, u_probes, u_probesSmplr), float4(f.x)), float4(f.y));
    int3 param_4 = i + int3(0, 0, 1);
    int3 param_5 = i + int3(1, 0, 1);
    int3 param_6 = i + int3(0, 1, 1);
    int3 param_7 = i + int3(1);
    float4 high = mix(mix(deep_probe(param_4, u_probes, u_probesSmplr), deep_probe(param_5, u_probes, u_probesSmplr), float4(f.x)), mix(deep_probe(param_6, u_probes, u_probesSmplr), deep_probe(param_7, u_probes, u_probesSmplr), float4(f.x)), float4(f.y));
    return mix(low, high, float4(f.z));
}

static inline __attribute__((always_inline))
float4 probes(thread const float3& p, thread const float3& n, constant Uniforms& _404, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float inside = 1.0 - smoothstep(10.0, 11.5, length(p.xy - _404.u_fx.zw));
    float4 none = float4(0.0, 0.0, 0.0, 1.0);
    if (_404.u_tall.w < 0.5)
    {
        float4 _2261;
        if (inside <= 0.0)
        {
            _2261 = none;
        }
        else
        {
            float3 param = p;
            _2261 = mix(none, fine_probes(param, _404, u_probes, u_probesSmplr), float4(inside));
        }
        return _2261;
    }
    inside *= (1.0 - smoothstep(2.5, 3.2999999523162841796875, p.z - _404.u_shade.z));
    float2 off = abs(p.xy - _404.u_fx.zw);
    float edge = 1.0 - smoothstep(26.0, 30.0, fast::max(off.x, off.y));
    float4 _2310;
    if ((inside < 1.0) && (edge > 0.0))
    {
        float3 param_1 = p + (n * 0.699999988079071044921875);
        _2310 = mix(none, deep_probes(param_1, _404, u_probes, u_probesSmplr), float4(edge));
    }
    else
    {
        _2310 = none;
    }
    float4 far = _2310;
    float4 _2328;
    if (inside > 0.0)
    {
        float3 param_2 = p;
        _2328 = mix(far, fine_probes(param_2, _404, u_probes, u_probesSmplr), float4(inside));
    }
    else
    {
        _2328 = far;
    }
    return _2328;
}

static inline __attribute__((always_inline))
float open_sky(thread const float3& p, thread const float3& n, constant Uniforms& _404, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float3 param = p + (n * 0.300000011920928955078125);
    float3 param_1 = n;
    return smoothstep(0.300000011920928955078125, 0.699999988079071044921875, probes(param, param_1, _404, u_probes, u_probesSmplr).w);
}

static inline __attribute__((always_inline))
float air_at(thread const int3& cell, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    int2 xy = int2(mod(float2(cell.xy), float2(96.0)));
    int k = int(mod(float(cell.z), 24.0));
    int2 tile = int2((k / 4) % 3, (k / 4) / 3) * int2(96);
    return u_lantern.read(uint2(((tile + xy) + int2(0, 512))), 0)[k & 3];
}

static inline __attribute__((always_inline))
float unshut(thread const float3& p, thread const float3& n, constant Uniforms& _404, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float low = _404.u_shade.y;
    float top = low + 6.0;
    float inside = (1.0 - smoothstep(10.0, 11.5, length(p.xy - _404.u_fx.zw))) * (1.0 - smoothstep(top - 1.5, top - 0.5, p.z));
    if (inside <= 0.0)
    {
        return 1.0;
    }
    float3 at = ((p + (n * 0.25)) / float3(0.25)) - float3(0.5);
    at.z = fast::clamp(at.z, low / 0.25, (top / 0.25) - 1.00100004673004150390625);
    int3 i = int3(floor(at));
    float3 f = at - floor(at);
    float open = 0.0;
    for (int c = 0; c < 8; c++)
    {
        int3 corner = int3(c & 1, (c >> 1) & 1, c >> 2);
        float3 w = mix(float3(1.0) - f, f, float3(corner));
        int3 param = i + corner;
        open += (((w.x * w.y) * w.z) * air_at(param, u_lantern, u_lanternSmplr));
    }
    return mix(1.0, fast::min(open / 0.64296305179595947265625, 1.0), inside);
}

static inline __attribute__((always_inline))
float2 slanted(thread const float3& p, constant Uniforms& _404)
{
    return p.xy - ((_404.u_toward.xy / float2(_404.u_toward.z)) * (p.z - _404.u_span.y));
}

static inline __attribute__((always_inline))
int asked(thread const int& of, constant Uniforms& _404)
{
    int _2380;
    if (_404.u_grid.z > 0.5)
    {
        _2380 = of / 2;
    }
    else
    {
        _2380 = of;
    }
    return _2380;
}

static inline __attribute__((always_inline))
float2 point_in(thread const int& i, thread const float& far)
{
    float turn = float(i) * 2.399962902069091796875;
    return float2(cos(turn), sin(turn)) * far;
}

static inline __attribute__((always_inline))
float4 cast_at(thread const int2& at, constant Uniforms& _404, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float3 param = float3(_404.u_fx.zw, _404.u_span.w);
    float2 middle = slanted(param, _404);
    if (any(abs(float2(at) - (middle / float2(0.0625))) > float2(254.0)))
    {
        return float4(0.0);
    }
    return u_lantern.read(uint2(int2(mod(float2(at), float2(512.0)))), 0);
}

static inline __attribute__((always_inline))
float sixteen(thread const float2& rg)
{
    return ((rg.x * 65280.0) + (rg.y * 255.0)) / 65535.0;
}

static inline __attribute__((always_inline))
int2 moon_size(constant Uniforms& _404, texture2d<float> u_moon, sampler u_moonSmplr)
{
    return int2(u_moon.get_width(), u_moon.get_height()) / int2(1, (_404.u_snow.z > 0.5) ? 2 : 1);
}

static inline __attribute__((always_inline))
int2 held(thread const int2& from, constant Uniforms& _404, texture2d<float> u_moon, sampler u_moonSmplr)
{
    return (from + int2(_404.u_window.zw)) % moon_size(_404, u_moon, u_moonSmplr);
}

static inline __attribute__((always_inline))
float low_at(thread const int2& at, thread const bool& figures, constant Uniforms& _404, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_moon, sampler u_moonSmplr)
{
    if (figures)
    {
        int2 param = at;
        float2 param_1 = cast_at(param, _404, u_lantern, u_lanternSmplr).xy;
        return (sixteen(param_1) * _404.u_tall.x) + _404.u_span.x;
    }
    int2 i = at - int2(_404.u_window.xy);
    bool _2429 = any(i < int2(0));
    bool _2437;
    if (!_2429)
    {
        _2437 = any(i >= moon_size(_404, u_moon, u_moonSmplr));
    }
    else
    {
        _2437 = _2429;
    }
    if (_2437)
    {
        return _404.u_span.x;
    }
    int2 param_2 = i;
    float2 param_3 = u_moon.read(uint2(held(param_2, _404, u_moon, u_moonSmplr)), 0).xy;
    return (sixteen(param_3) * _404.u_tall.x) + _404.u_span.x;
}

static inline __attribute__((always_inline))
float over(thread const int2& at, thread const float2& g, thread const float& z, thread const float2& tilt, thread const bool& figures, constant Uniforms& _404, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_moon, sampler u_moonSmplr)
{
    float2 off = ((float2(at) + float2(0.5)) * (figures ? 0.0625 : 0.125)) - g;
    int2 param = at;
    bool param_1 = figures;
    return (low_at(param, param_1, _404, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr) - z) - fast::clamp(dot(tilt, off), -1.0, 1.0);
}

static inline __attribute__((always_inline))
float sun_part(thread const float2& g, thread const float& z, thread const float2& tilt, thread const bool& figures, constant Uniforms& _404, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_moon, sampler u_moonSmplr)
{
    float texel = figures ? 0.0625 : 0.125;
    float sum = 0.0;
    float count = 0.0;
    int param = 12;
    int looks = asked(param, _404);
    int param_1 = 8;
    int taps = asked(param_1, _404);
    for (int i = 0; i < looks; i++)
    {
        int param_2 = i;
        float param_3 = (1.10000002384185791015625 * (float(i) + 0.5)) / float(looks);
        float2 at = g + point_in(param_2, param_3);
        int2 param_4 = int2(floor(at / float2(texel)));
        float2 param_5 = g;
        float param_6 = z;
        float2 param_7 = tilt;
        bool param_8 = figures;
        float gap = over(param_4, param_5, param_6, param_7, param_8, _404, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr);
        if (gap > 0.07999999821186065673828125)
        {
            sum += gap;
            count += 1.0;
        }
    }
    if (count == 0.0)
    {
        return 1.0;
    }
    float wide = fast::clamp(((sum / count) / _404.u_toward.z) * 0.0599999986588954925537109375, texel, 1.10000002384185791015625);
    float seen = 0.0;
    for (int i_1 = 0; i_1 < taps; i_1++)
    {
        int param_9 = i_1;
        float param_10 = wide * sqrt((float(i_1) + 0.5) / float(taps));
        float2 at_1 = ((g + point_in(param_9, param_10)) / float2(texel)) - float2(0.5);
        float2 f = fract(at_1);
        int2 p = int2(floor(at_1));
        int2 param_11 = p;
        float2 param_12 = g;
        float param_13 = z;
        float2 param_14 = tilt;
        bool param_15 = figures;
        int2 param_16 = p + int2(1, 0);
        float2 param_17 = g;
        float param_18 = z;
        float2 param_19 = tilt;
        bool param_20 = figures;
        int2 param_21 = p + int2(0, 1);
        float2 param_22 = g;
        float param_23 = z;
        float2 param_24 = tilt;
        bool param_25 = figures;
        int2 param_26 = p + int2(1);
        float2 param_27 = g;
        float param_28 = z;
        float2 param_29 = tilt;
        bool param_30 = figures;
        float4 gaps = float4(over(param_11, param_12, param_13, param_14, param_15, _404, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr), over(param_16, param_17, param_18, param_19, param_20, _404, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr), over(param_21, param_22, param_23, param_24, param_25, _404, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr), over(param_26, param_27, param_28, param_29, param_30, _404, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr));
        float4 clear = float4(1.0) - smoothstep(float4(0.039999999105930328369140625), float4(0.100000001490116119384765625), gaps);
        seen += mix(mix(clear.x, clear.y, f.x), mix(clear.z, clear.w, f.x), f.y);
    }
    return seen / float(taps);
}

static inline __attribute__((always_inline))
float past_smoke(thread const float4& texel, thread const float& z, constant Uniforms& _404)
{
    float high = (texel.w * _404.u_tall.x) + _404.u_span.x;
    return 1.0 - (texel.z * smoothstep(0.300000011920928955078125, -0.300000011920928955078125, z - high));
}

static inline __attribute__((always_inline))
float sun_seen(thread float3& p, thread const float3& n, constant Uniforms& _404, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_moon, sampler u_moonSmplr)
{
    p += (n * 0.039999999105930328369140625);
    float2 slant = _404.u_toward.xy / float2(_404.u_toward.z);
    float3 param = p;
    float2 g = slanted(param, _404);
    float2 tilt = (-n.xy) / float2(fast::max(dot(n, float3(slant, 1.0)), 0.1500000059604644775390625));
    float2 param_1 = g;
    float param_2 = p.z;
    float2 param_3 = tilt;
    bool param_4 = false;
    float2 param_5 = g;
    float param_6 = p.z;
    float2 param_7 = tilt;
    bool param_8 = true;
    float seen = fast::min(sun_part(param_1, param_2, param_3, param_4, _404, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr), sun_part(param_5, param_6, param_7, param_8, _404, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr));
    int2 param_9 = int2(floor(g / float2(0.0625)));
    float4 param_10 = cast_at(param_9, _404, u_lantern, u_lanternSmplr);
    float param_11 = p.z;
    return seen * past_smoke(param_10, param_11, _404);
}

static inline __attribute__((always_inline))
float under_moon(thread const int2& at, thread const float& z, constant Uniforms& _404, texture2d<float> u_moon, sampler u_moonSmplr)
{
    int2 param = at;
    float2 param_1 = u_moon.read(uint2(held(param, _404, u_moon, u_moonSmplr)), 0).xy;
    float low = (sixteen(param_1) * _404.u_tall.x) + _404.u_span.x;
    return smoothstep(-0.300000011920928955078125, -0.0599999986588954925537109375, z - low);
}

static inline __attribute__((always_inline))
float world_seen(thread const float3& p, constant Uniforms& _404, texture2d<float> u_moon, sampler u_moonSmplr)
{
    float3 param = p;
    float2 at = (slanted(param, _404) / float2(0.125)) - float2(0.5);
    int2 i = int2(floor(at)) - int2(_404.u_window.xy);
    bool _1398 = any(i < int2(0));
    bool _1408;
    if (!_1398)
    {
        _1408 = any((i + int2(1)) >= moon_size(_404, u_moon, u_moonSmplr));
    }
    else
    {
        _1408 = _1398;
    }
    if (_1408)
    {
        return 1.0;
    }
    float2 f = at - floor(at);
    int2 param_1 = i;
    float param_2 = p.z;
    int2 param_3 = i + int2(1, 0);
    float param_4 = p.z;
    int2 param_5 = i + int2(0, 1);
    float param_6 = p.z;
    int2 param_7 = i + int2(1);
    float param_8 = p.z;
    return mix(mix(under_moon(param_1, param_2, _404, u_moon, u_moonSmplr), under_moon(param_3, param_4, _404, u_moon, u_moonSmplr), f.x), mix(under_moon(param_5, param_6, _404, u_moon, u_moonSmplr), under_moon(param_7, param_8, _404, u_moon, u_moonSmplr), f.x), f.y);
}

static inline __attribute__((always_inline))
float moon_seen(thread const float3& p, constant Uniforms& _404, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_moon, sampler u_moonSmplr)
{
    float3 param = p;
    float seen = world_seen(param, _404, u_moon, u_moonSmplr);
    if ((_404.u_shade.x < 0.5) || (seen <= 0.0))
    {
        return seen;
    }
    float3 param_1 = p;
    int2 param_2 = int2(floor(slanted(param_1, _404) / float2(0.0625)));
    float4 t = cast_at(param_2, _404, u_lantern, u_lanternSmplr);
    float2 param_3 = t.xy;
    float4 param_4 = t;
    float param_5 = p.z;
    return (seen * smoothstep(-0.20000000298023223876953125, -0.0500000007450580596923828125, (p.z - (sixteen(param_3) * _404.u_tall.x)) - _404.u_span.x)) * past_smoke(param_4, param_5, _404);
}

static inline __attribute__((always_inline))
float cloud(thread const float2& p, constant Uniforms& _404)
{
    float2 q = (p - (float2(0.3499999940395355224609375, 0.20000000298023223876953125) * _404.u_mood.x)) - (_404.u_wind.zw * 0.60000002384185791015625);
    float2 param = q * 0.07500000298023223876953125;
    float2 param_1 = (q * 0.189999997615814208984375) + float2(17.0);
    return smoothstep(0.4199999868869781494140625, 0.660000026226043701171875, (_noise(param) * 0.75) + (_noise(param_1) * 0.25));
}

static inline __attribute__((always_inline))
float3 dye(thread const float2& ba)
{
    int n = (int((ba.x * 255.0) + 0.5) * 256) + int((ba.y * 255.0) + 0.5);
    return float3(float(n >> 11) / 31.0, float((n >> 5) & 63) / 63.0, float(n & 31) / 31.0);
}

static inline __attribute__((always_inline))
float4 past_pane(thread const int2& at, thread const float& z, constant Uniforms& _404, texture2d<float> u_moon, sampler u_moonSmplr)
{
    int2 param = at;
    float4 t = u_moon.read(uint2((held(param, _404, u_moon, u_moonSmplr) + int2(0, moon_size(_404, u_moon, u_moonSmplr).y))), 0);
    float2 param_1 = t.xy;
    float pane = (sixteen(param_1) * _404.u_tall.x) + _404.u_span.x;
    float below = 1.0 - smoothstep(-0.300000011920928955078125, -0.0599999986588954925537109375, z - pane);
    float2 param_2 = t.zw;
    return float4(mix(float3(1.0), dye(param_2), float3(below)), below);
}

static inline __attribute__((always_inline))
float4 moon_stained(thread const float3& p, constant Uniforms& _404, texture2d<float> u_moon, sampler u_moonSmplr)
{
    if (_404.u_snow.z < 0.5)
    {
        return float4(1.0, 1.0, 1.0, 0.0);
    }
    float3 param = p;
    float2 at = (slanted(param, _404) / float2(0.125)) - float2(0.5);
    int2 i = int2(floor(at)) - int2(_404.u_window.xy);
    bool _1633 = any(i < int2(0));
    bool _1643;
    if (!_1633)
    {
        _1643 = any((i + int2(1)) >= moon_size(_404, u_moon, u_moonSmplr));
    }
    else
    {
        _1643 = _1633;
    }
    if (_1643)
    {
        return float4(1.0, 1.0, 1.0, 0.0);
    }
    float2 f = at - floor(at);
    int2 param_1 = i;
    float param_2 = p.z;
    int2 param_3 = i + int2(1, 0);
    float param_4 = p.z;
    int2 param_5 = i + int2(0, 1);
    float param_6 = p.z;
    int2 param_7 = i + int2(1);
    float param_8 = p.z;
    return mix(mix(past_pane(param_1, param_2, _404, u_moon, u_moonSmplr), past_pane(param_3, param_4, _404, u_moon, u_moonSmplr), float4(f.x)), mix(past_pane(param_5, param_6, _404, u_moon, u_moonSmplr), past_pane(param_7, param_8, _404, u_moon, u_moonSmplr), float4(f.x)), float4(f.y));
}

static inline __attribute__((always_inline))
float2 map_size(constant Uniforms& _404)
{
    return float2(256.0, 64.0) * ((_404.u_shade.x > 0.5) ? 2.0 : 1.0);
}

static inline __attribute__((always_inline))
float2 toward_at(thread const float3& dir, constant Uniforms& _404)
{
    return (float2(precise::atan2(dir.y, dir.x) / 6.283185482025146484375, 0.5 + ((0.5 * sign(dir.z)) * sqrt(abs(dir.z)))) * map_size(_404)) - float2(0.5);
}

static inline __attribute__((always_inline))
int2 block(thread const int& map, constant Uniforms& _404, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    int across = int2(u_lantern.get_width(), u_lantern.get_height()).x / 512;
    return int2((map % across) * 512, int(_404.u_air.z) + ((map / across) * 288));
}

static inline __attribute__((always_inline))
float4 map_at(thread const float2& at, thread const int& map, thread const int& panes, constant Uniforms& _404, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float2 size = map_size(_404);
    int2 p = int2(int(mod(at.x, size.x)), int(fast::clamp(at.y, 0.0, size.y - 1.0)));
    int param = map;
    return u_lantern.read(uint2(((block(param, _404, u_lantern, u_lanternSmplr) + p) + int2(0, panes * 128))), 0);
}

static inline __attribute__((always_inline))
float2 held_at(thread const float2& at, thread const int& map, thread const float& far, constant Uniforms& _404, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float2 param = at;
    int param_1 = map;
    int param_2 = 0;
    float4 t = map_at(param, param_1, param_2, _404, u_lantern, u_lanternSmplr);
    float2 param_3 = t.xy;
    float2 param_4 = t.zw;
    return float2(sixteen(param_3), sixteen(param_4)) * far;
}

static inline __attribute__((always_inline))
float3 way_of(thread const float2& at, constant Uniforms& _404)
{
    float2 s = (at + float2(0.5)) / map_size(_404);
    float y = (s.y * 2.0) - 1.0;
    float z = y * abs(y);
    float turn = s.x * 6.283185482025146484375;
    return float3(float2(cos(turn), sin(turn)) * sqrt(fast::max(1.0 - (z * z), 0.0)), z);
}

static inline __attribute__((always_inline))
float behind(thread const float2& at, thread const float3& dir, thread const float& d, thread const float3& n, thread const int& map, thread const float& far, constant Uniforms& _404, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float faces = dot(n, dir);
    float2 param = at;
    float there = dot(n, way_of(param, _404));
    float _2809;
    if ((faces < (-0.02999999932944774627685546875)) && (there < (-0.00999999977648258209228515625)))
    {
        _2809 = fast::clamp((d * faces) / there, d * 0.60000002384185791015625, d * 1.7000000476837158203125);
    }
    else
    {
        _2809 = d;
    }
    float to = _2809;
    float2 param_1 = at;
    int param_2 = map;
    float param_3 = far;
    return to - held_at(param_1, param_2, param_3, _404, u_lantern, u_lanternSmplr).x;
}

static inline __attribute__((always_inline))
float lamp_soft(thread const float3& dir, thread const float& d, thread const float3& n, thread const int& map, thread const float& far, constant Uniforms& _404, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float3 param = dir;
    float2 param_1 = floor(toward_at(param, _404) + float2(0.5));
    int param_2 = map;
    float param_3 = far;
    float2 here = held_at(param_1, param_2, param_3, _404, u_lantern, u_lanternSmplr);
    bool _2855 = here.y < (far * 0.999000012874603271484375);
    bool _2863;
    if (_2855)
    {
        _2863 = d > (here.y + 0.0500000007450580596923828125);
    }
    else
    {
        _2863 = _2855;
    }
    float through = _2863 ? 0.4000000059604644775390625 : 1.0;
    float3 param_4 = dir;
    float2 at = (((toward_at(param_4, _404) + float2(0.5)) / map_size(_404)) * float2(64.0, 32.0)) - float2(0.5);
    float2 f = fract(at);
    for (int i = 0; i < 4; i++)
    {
        float2 c = float2(float(i & 1), float(i >> 1));
        float2 p = floor(at) + c;
        float2 w = mix(float2(1.0) - f, f, c);
        int2 q = int2(int(mod(p.x, 64.0)), int(fast::clamp(p.y, 0.0, 31.0)));
        int param_5 = map;
        float2 smoke = u_lantern.read(uint2(((block(param_5, _404, u_lantern, u_lanternSmplr) + q) + int2(0, 256))), 0).xy;
        through -= ((((through * w.x) * w.y) * smoke.x) * smoothstep(-0.300000011920928955078125, 0.300000011920928955078125, d - (smoke.y * far)));
    }
    float3 _2957;
    if (abs(dir.z) < 0.89999997615814208984375)
    {
        _2957 = cross(dir, float3(0.0, 0.0, 1.0));
    }
    else
    {
        _2957 = cross(dir, float3(1.0, 0.0, 0.0));
    }
    float3 u = fast::normalize(_2957);
    float3 v = cross(dir, u);
    float sum = 0.0;
    float count = 0.0;
    int param_6 = 12;
    int looks = asked(param_6, _404);
    int param_7 = 8;
    int taps = asked(param_7, _404);
    for (int i_1 = 0; i_1 < looks; i_1++)
    {
        int param_8 = i_1;
        float param_9 = (0.300000011920928955078125 * float(i_1)) / float(looks);
        float2 off = point_in(param_8, param_9);
        float3 param_10 = fast::normalize((dir + (u * off.x)) + (v * off.y));
        float2 at_1 = floor(toward_at(param_10, _404) + float2(0.5));
        float2 param_11 = at_1;
        float3 param_12 = dir;
        float param_13 = d;
        float3 param_14 = n;
        int param_15 = map;
        float param_16 = far;
        float gap = behind(param_11, param_12, param_13, param_14, param_15, param_16, _404, u_lantern, u_lanternSmplr);
        if (gap > 0.0599999986588954925537109375)
        {
            sum += (d - gap);
            count += 1.0;
        }
    }
    if (count == 0.0)
    {
        return through;
    }
    float b = fast::max(sum / count, 0.20000000298023223876953125);
    float wide = fast::clamp(0.1500000059604644775390625 * ((1.0 / b) - (1.0 / d)), 6.283185482025146484375 / map_size(_404).x, 0.300000011920928955078125);
    float seen = 0.0;
    for (int i_2 = 0; i_2 < taps; i_2++)
    {
        int param_17 = i_2;
        float param_18 = wide * sqrt((float(i_2) + 0.5) / float(taps));
        float2 off_1 = point_in(param_17, param_18);
        float3 param_19 = fast::normalize((dir + (u * off_1.x)) + (v * off_1.y));
        float2 at_2 = toward_at(param_19, _404);
        float2 p_1 = floor(at_2);
        float2 f_1 = at_2 - p_1;
        float2 param_20 = p_1;
        float3 param_21 = dir;
        float param_22 = d;
        float3 param_23 = n;
        int param_24 = map;
        float param_25 = far;
        float2 param_26 = p_1 + float2(1.0, 0.0);
        float3 param_27 = dir;
        float param_28 = d;
        float3 param_29 = n;
        int param_30 = map;
        float param_31 = far;
        float2 param_32 = p_1 + float2(0.0, 1.0);
        float3 param_33 = dir;
        float param_34 = d;
        float3 param_35 = n;
        int param_36 = map;
        float param_37 = far;
        float2 param_38 = p_1 + float2(1.0);
        float3 param_39 = dir;
        float param_40 = d;
        float3 param_41 = n;
        int param_42 = map;
        float param_43 = far;
        float4 gaps = float4(behind(param_20, param_21, param_22, param_23, param_24, param_25, _404, u_lantern, u_lanternSmplr), behind(param_26, param_27, param_28, param_29, param_30, param_31, _404, u_lantern, u_lanternSmplr), behind(param_32, param_33, param_34, param_35, param_36, param_37, _404, u_lantern, u_lanternSmplr), behind(param_38, param_39, param_40, param_41, param_42, param_43, _404, u_lantern, u_lanternSmplr));
        float4 clear = float4(1.0) - smoothstep(float4(0.0199999995529651641845703125), float4(0.100000001490116119384765625), gaps);
        seen += mix(mix(clear.x, clear.y, f_1.x), mix(clear.z, clear.w, f_1.x), f_1.y);
    }
    return (seen / float(taps)) * through;
}

static inline __attribute__((always_inline))
float past(thread const float2& at, thread const float& d, thread const int& map, thread const float& far, constant Uniforms& _404, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float2 param = at;
    int param_1 = map;
    float param_2 = far;
    float b = held_at(param, param_1, param_2, _404, u_lantern, u_lanternSmplr).x;
    return 1.0 - smoothstep(b + 0.0500000007450580596923828125, b + 0.300000011920928955078125, d);
}

static inline __attribute__((always_inline))
float map_seen(thread const float3& dir, thread const float& d, thread const int& map, thread const float& far, constant Uniforms& _404, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float3 param = dir;
    float2 at = toward_at(param, _404);
    float2 mid = floor(at + float2(0.5));
    float2 param_1 = mid;
    int param_2 = map;
    float param_3 = far;
    float2 here = held_at(param_1, param_2, param_3, _404, u_lantern, u_lanternSmplr);
    bool _930 = here.y < (far * 0.999000012874603271484375);
    bool _938;
    if (_930)
    {
        _938 = d > (here.y + 0.0500000007450580596923828125);
    }
    else
    {
        _938 = _930;
    }
    float through = _938 ? 0.4000000059604644775390625 : 1.0;
    float2 param_4 = mid + float2(3.0, 0.0);
    int param_5 = map;
    float param_6 = far;
    float2 param_7 = mid - float2(3.0, 0.0);
    int param_8 = map;
    float param_9 = far;
    float2 param_10 = mid + float2(0.0, 3.0);
    int param_11 = map;
    float param_12 = far;
    float2 param_13 = mid - float2(0.0, 3.0);
    int param_14 = map;
    float param_15 = far;
    float b = fast::min(here.x, fast::min(fast::min(held_at(param_4, param_5, param_6, _404, u_lantern, u_lanternSmplr).x, held_at(param_7, param_8, param_9, _404, u_lantern, u_lanternSmplr).x), fast::min(held_at(param_10, param_11, param_12, _404, u_lantern, u_lanternSmplr).x, held_at(param_13, param_14, param_15, _404, u_lantern, u_lanternSmplr).x)));
    if (d <= (b + 0.0500000007450580596923828125))
    {
        return through;
    }
    float spread = fast::clamp(((d - b) / fast::max(b, 0.100000001490116119384765625)) * 2.0, 0.75, 4.0);
    float seen = 0.0;
    for (int y = -1; y <= 1; y++)
    {
        for (int x = -1; x <= 1; x++)
        {
            float2 p = at + (float2(float(x), float(y)) * spread);
            float2 i = floor(p);
            float2 f = p - i;
            float2 param_16 = i;
            float param_17 = d;
            int param_18 = map;
            float param_19 = far;
            float2 param_20 = i + float2(1.0, 0.0);
            float param_21 = d;
            int param_22 = map;
            float param_23 = far;
            float2 param_24 = i + float2(0.0, 1.0);
            float param_25 = d;
            int param_26 = map;
            float param_27 = far;
            float2 param_28 = i + float2(1.0);
            float param_29 = d;
            int param_30 = map;
            float param_31 = far;
            seen += mix(mix(past(param_16, param_17, param_18, param_19, _404, u_lantern, u_lanternSmplr), past(param_20, param_21, param_22, param_23, _404, u_lantern, u_lanternSmplr), f.x), mix(past(param_24, param_25, param_26, param_27, _404, u_lantern, u_lanternSmplr), past(param_28, param_29, param_30, param_31, _404, u_lantern, u_lanternSmplr), f.x), f.y);
        }
    }
    return (seen / 9.0) * through;
}

static inline __attribute__((always_inline))
float lamp_seen(thread const float3& dir, thread const float& d, constant Uniforms& _404, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float3 param = dir;
    float param_1 = d;
    int param_2 = 0;
    float param_3 = 16.0;
    return map_seen(param, param_1, param_2, param_3, _404, u_lantern, u_lanternSmplr);
}

static inline __attribute__((always_inline))
float3 stained(thread const float3& dir, thread const float& d, thread const int& map, thread const float& far, constant Uniforms& _404, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    if (_404.u_snow.z < 0.5)
    {
        return float3(1.0);
    }
    float3 param = dir;
    float2 param_1 = floor(toward_at(param, _404) + float2(0.5));
    int param_2 = map;
    int param_3 = 1;
    float4 t = map_at(param_1, param_2, param_3, _404, u_lantern, u_lanternSmplr);
    float2 param_4 = t.xy;
    float pane = sixteen(param_4);
    bool _1163 = pane < 0.999000012874603271484375;
    bool _1172;
    if (_1163)
    {
        _1172 = d > ((pane * far) + 0.0500000007450580596923828125);
    }
    else
    {
        _1172 = _1163;
    }
    float3 _1173;
    if (_1172)
    {
        float2 param_5 = t.zw;
        _1173 = dye(param_5);
    }
    else
    {
        _1173 = float3(1.0);
    }
    return _1173;
}

static inline __attribute__((always_inline))
uint word(thread const int& i, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    uint4 b = uint4((u_lantern.read(uint2(int2(i % 512, 704 + (i / 512))), 0) * 255.0) + float4(0.5));
    return ((b.x | (b.y << uint(8))) | (b.z << uint(16))) | (b.w << uint(24));
}

static inline __attribute__((always_inline))
int2 listed(thread const int& g, thread const float2& p, constant Uniforms& _404, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float4 t = _404.u_tiles[g];
    int across = int(t.w);
    if (across == 0)
    {
        return int2(0);
    }
    float2 at = floor(p / float2(t.z)) - t.xy;
    bool _750 = any(at < float2(0.0));
    bool _760;
    if (!_750)
    {
        _760 = any(at >= float2(float(across)));
    }
    else
    {
        _760 = _750;
    }
    if (_760)
    {
        return int2(0);
    }
    int i = ((g * 1025) + (int(at.y) * across)) + int(at.x);
    int param = i;
    int param_1 = i + 1;
    return int2(int(word(param, u_lantern, u_lanternSmplr)), int(word(param_1, u_lantern, u_lanternSmplr)));
}

static inline __attribute__((always_inline))
int lamp_of(thread const int& k, thread float4& at, thread float4& colour, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    int param = k;
    int slot = int(word(param, u_lantern, u_lanternSmplr));
    int from = 2050 + (8 * slot);
    int param_1 = from;
    int param_2 = from + 1;
    int param_3 = from + 2;
    int param_4 = from + 3;
    at = as_type<float4>(uint4(word(param_1, u_lantern, u_lanternSmplr), word(param_2, u_lantern, u_lanternSmplr), word(param_3, u_lantern, u_lanternSmplr), word(param_4, u_lantern, u_lanternSmplr)));
    int param_5 = from + 4;
    int param_6 = from + 5;
    int param_7 = from + 6;
    int param_8 = from + 7;
    colour = as_type<float4>(uint4(word(param_5, u_lantern, u_lanternSmplr), word(param_6, u_lantern, u_lanternSmplr), word(param_7, u_lantern, u_lanternSmplr), word(param_8, u_lantern, u_lanternSmplr)));
    return slot;
}

static inline __attribute__((always_inline))
float3 lamps(thread const float3& p, thread const float3& n, thread bool& loose, constant Uniforms& _404, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float3 sum = float3(0.0);
    int param = 0;
    float2 param_1 = p.xy;
    int2 some = listed(param, param_1, _404, u_lantern, u_lanternSmplr);
    float4 param_3;
    float4 param_4;
    float _1257;
    for (int k = some.x; k < some.y; k++)
    {
        int param_2 = k;
        int _1221 = lamp_of(param_2, param_3, param_4, u_lantern, u_lanternSmplr);
        float4 at = param_3;
        float4 colour = param_4;
        int i = _1221;
        float3 to = at.xyz - p;
        float d = length(to);
        if (d >= at.w)
        {
            continue;
        }
        float3 toward = to / float3(fast::max(d, 0.001000000047497451305389404296875));
        float square = fast::max(dot(n, toward), 0.0);
        if ((_404.u_shade.x > 0.5) && (!loose))
        {
            float3 param_5 = -toward;
            float param_6 = d;
            float3 param_7 = n;
            int param_8 = i + 1;
            float param_9 = colour.w;
            _1257 = lamp_soft(param_5, param_6, param_7, param_8, param_9, _404, u_lantern, u_lanternSmplr);
        }
        else
        {
            float3 param_10 = -toward;
            float param_11 = d - (0.20000000298023223876953125 * (1.0 - square));
            int param_12 = i + 1;
            float param_13 = colour.w;
            _1257 = map_seen(param_10, param_11, param_12, param_13, _404, u_lantern, u_lanternSmplr);
        }
        float seen = _1257;
        float3 param_14 = -toward;
        float param_15 = d;
        int param_16 = i + 1;
        float param_17 = colour.w;
        sum += ((((colour.xyz * powr(1.0 - (d / at.w), 1.7000000476837158203125)) * seen) * (0.3400000035762786865234375 + (0.660000026226043701171875 * square))) * stained(param_14, param_15, param_16, param_17, _404, u_lantern, u_lanternSmplr));
    }
    return sum;
}

static inline __attribute__((always_inline))
float3 lit(thread const float3& p, thread const float3& n, thread const float3& albedo, thread bool& loose, constant Uniforms& _404, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_moon, sampler u_moonSmplr, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float3 param = p + (n * 0.300000011920928955078125);
    float3 param_1 = n;
    float4 around = probes(param, param_1, _404, u_probes, u_probesSmplr);
    if (_404.u_shade.x > 0.5)
    {
        float3 param_2 = p;
        float3 param_3 = n;
        around *= unshut(param_2, param_3, _404, u_lantern, u_lanternSmplr);
    }
    float facing = fast::max(dot(n, _404.u_toward.xyz), 0.0);
    float _3435;
    if (facing > 0.0)
    {
        float _3444;
        if ((_404.u_shade.x > 0.5) && (!loose))
        {
            float3 param_4 = p;
            float3 param_5 = n;
            float _3451 = sun_seen(param_4, param_5, _404, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr);
            _3444 = _3451;
        }
        else
        {
            float3 param_6 = p;
            _3444 = moon_seen(param_6, _404, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr);
        }
        _3435 = _3444 * facing;
    }
    else
    {
        _3435 = 0.0;
    }
    float direct = _3435;
    if (_404.u_toward.w > 0.0)
    {
        float2 param_7 = p.xy;
        direct *= (1.0 - (_404.u_toward.w * cloud(param_7, _404)));
    }
    float3 param_8 = p;
    float3 moon = ((float3(0.300000011920928955078125, 0.4199999868869781494140625, 0.7200000286102294921875) * _404.u_mood.y) * ((_404.u_open.xyz * (0.4000000059604644775390625 * around.w)) + ((_404.u_direct.xyz * (0.60000002384185791015625 * direct)) * moon_stained(param_8, _404, u_moon, u_moonSmplr).xyz))) * _404.u_sky.xyz;
    float3 to = _404.u_light.xyz - p;
    float d = length(to);
    float reach = fast::max(1.0 - (d / fast::max(_404.u_light.w, 0.001000000047497451305389404296875)), 0.0);
    float3 lamp = float3(0.0);
    if (reach > 0.0)
    {
        float3 toward = to / float3(fast::max(d, 0.001000000047497451305389404296875));
        float square = fast::max(dot(n, toward), 0.0);
        float _3545;
        if ((_404.u_shade.x > 0.5) && (!loose))
        {
            float3 param_9 = -toward;
            float param_10 = d;
            float3 param_11 = n;
            int param_12 = 0;
            float param_13 = 16.0;
            _3545 = lamp_soft(param_9, param_10, param_11, param_12, param_13, _404, u_lantern, u_lanternSmplr);
        }
        else
        {
            float3 param_14 = -toward;
            float param_15 = d - (0.20000000298023223876953125 * (1.0 - square));
            _3545 = lamp_seen(param_14, param_15, _404, u_lantern, u_lanternSmplr);
        }
        float seen = _3545;
        float3 param_16 = -toward;
        float param_17 = d;
        int param_18 = 0;
        float param_19 = 16.0;
        lamp = ((((float3(2.2999999523162841796875, 1.37999999523162841796875, 0.60000002384185791015625) * _404.u_lamp.xyz) * powr(reach, 1.7000000476837158203125)) * ((0.119999997317790985107421875 * around.w) + (0.87999999523162841796875 * seen))) * (0.3400000035762786865234375 + (0.660000026226043701171875 * square))) * stained(param_16, param_17, param_18, param_19, _404, u_lantern, u_lanternSmplr);
    }
    float3 dread = float3(0.1599999964237213134765625, 0.0, 0.0) * _404.u_mood.z;
    float3 param_20 = p;
    float3 param_21 = n;
    return albedo * ((((moon + lamp) + lamps(param_20, param_21, loose, _404, u_lantern, u_lanternSmplr)) + dread) + (around.xyz * 1.7999999523162841796875));
}

static inline __attribute__((always_inline))
float3 iso(thread const float3& p, constant Uniforms& _404)
{
    float2 param = p.xy;
    float2 q = unturned(param, _404);
    float right = (q.x - q.y) * 0.707106769084930419921875;
    float away = (q.x + q.y) * 0.707106769084930419921875;
    float depth = ((((away * 0.865999996662139892578125) - (p.z * 0.5)) - _404.u_mood.w) / 40.0) * _404.u_tall.z;
    return float3(float2(right, (away * 0.5) + (p.z * 0.865999996662139892578125)) * _404.u_player.w, depth);
}

static inline __attribute__((always_inline))
float opened(thread const float3& p, constant Uniforms& _404)
{
    float within = 1.0 - smoothstep(_404.u_hole.z - fast::min(2.5, _404.u_hole.z * 0.4000000059604644775390625), _404.u_hole.z, length(p.xy - _404.u_hole.xy));
    return (_404.u_air.x * within) * smoothstep(_404.u_hole.w, _404.u_hole.w + 1.0, p.z);
}

static inline __attribute__((always_inline))
float damp(thread const float2& p, constant Uniforms& _404, texture2d<float> u_moon, sampler u_moonSmplr)
{
    int2 at = int2(floor(p / float2(0.125))) - int2(_404.u_window.xy);
    bool _1801 = any(at < int2(0));
    bool _1809;
    if (!_1801)
    {
        _1809 = any(at >= moon_size(_404, u_moon, u_moonSmplr));
    }
    else
    {
        _1809 = _1801;
    }
    if (_1809)
    {
        return 0.0;
    }
    int2 param = at;
    return u_moon.read(uint2(held(param, _404, u_moon, u_moonSmplr)), 0).w;
}

static inline __attribute__((always_inline))
float puddles(thread const float2& p, thread const float& wet)
{
    float2 param = (p * 0.800000011920928955078125) + float2(11.0);
    float2 param_1 = (p * 2.2999999523162841796875) + float2(5.0);
    float2 param_2 = p * 6.5;
    float hollow = ((_noise(param) * 0.60000002384185791015625) + (_noise(param_1) * 0.25)) + (_noise(param_2) * 0.1500000059604644775390625);
    return smoothstep(0.5, 0.7200000286102294921875, hollow) * smoothstep(0.4000000059604644775390625, 1.0, wet);
}

static inline __attribute__((always_inline))
bool splashes(thread const float2& p, constant Uniforms& _404)
{
    bool _1862 = _404.u_open.w > 0.4000000059604644775390625;
    bool _1872;
    if (_1862)
    {
        float2 param = p;
        float param_1 = _404.u_open.w;
        _1872 = puddles(param, param_1) > 0.20000000298023223876953125;
    }
    else
    {
        _1872 = _1862;
    }
    return _1872;
}

static inline __attribute__((always_inline))
float bank(thread float2& p, constant Uniforms& _404)
{
    float t = _404.u_mood.x;
    p -= (_404.u_wind.zw * 0.4000000059604644775390625);
    float2 param = (p * 0.300000011920928955078125) + (float2(0.1599999964237213134765625, 0.0500000007450580596923828125) * t);
    float2 param_1 = (p * 0.949999988079071044921875) - (float2(0.0500000007450580596923828125, 0.10999999940395355224609375) * t);
    return smoothstep(0.4600000083446502685546875, 0.800000011920928955078125, (_noise(param) * 0.699999988079071044921875) + (_noise(param_1) * 0.300000011920928955078125));
}

static inline __attribute__((always_inline))
float3 mist(thread const float3& c, thread const float3& p, constant Uniforms& _404, texture2d<float> u_moon, sampler u_moonSmplr, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float t = _404.u_mood.x;
    float up = p.z - _404.u_span.w;
    float2 param = p.xy;
    float _3804 = bank(param, _404);
    float low = _3804 * (1.0 - smoothstep(0.1500000059604644775390625, 1.10000002384185791015625, up));
    float2 param_1 = ((((p.xy - (_404.u_wind.zw * 0.4000000059604644775390625)) + float2(up * 0.699999988079071044921875)) * 0.10999999940395355224609375) - (float2(0.04500000178813934326171875, 0.0199999995529651641845703125) * t)) + float2(31.0);
    float high = smoothstep(0.5, 0.89999997615814208984375, _noise(param_1)) * (1.0 - smoothstep(1.0, 3.5, up));
    float _3840;
    if (_404.u_tall.w > 0.5)
    {
        float3 param_2 = p + float3(0.0, 0.0, 0.300000011920928955078125);
        float3 param_3 = float3(0.0, 0.0, 1.0);
        _3840 = probes(param_2, param_3, _404, u_probes, u_probesSmplr).w;
    }
    else
    {
        _3840 = 1.0;
    }
    float under = _3840;
    float2 param_4 = p.xy;
    return c + ((((((float3(0.054999999701976776123046875, 0.085000000894069671630859375, 0.125) * _404.u_mood.y) * (low + (high * 0.550000011920928955078125))) * (1.0 + (1.60000002384185791015625 * damp(param_4, _404, u_moon, u_moonSmplr)))) * _404.u_sky.xyz) * _404.u_lamp.w) * under);
}

static inline __attribute__((always_inline))
float2 turned(thread const float2& v, constant Uniforms& _404)
{
    return float2((v.x * _404.u_turn.x) - (v.y * _404.u_turn.y), (v.x * _404.u_turn.y) + (v.y * _404.u_turn.x));
}

static inline __attribute__((always_inline))
float3 lamplit(thread const float3& c, thread const float3& p, constant Uniforms& _404, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_fog, sampler u_fogSmplr)
{
    if (_404.u_light.w <= 0.0)
    {
        return c;
    }
    float2 param = float2(1.22399997711181640625);
    float2 slant = turned(param, _404);
    float up = p.z - _404.u_span.w;
    float2 g = p.xy + (slant * up);
    float2 off = abs((g - _404.u_light.xy) - ((slant * 2.0) * 0.5));
    if ((fast::max(off.x, off.y) > 12.700000762939453125) || (up >= 2.0))
    {
        return c;
    }
    float4 at = u_fog.sample(u_fogSmplr, (g / float2(26.40000152587890625)), level(0.0));
    float h = (fast::max(up, 0.0) / 2.0) * 4.0;
    int i = int(h);
    float _3733;
    if (i < 3)
    {
        _3733 = at[i + 1];
    }
    else
    {
        _3733 = 0.0;
    }
    float s = mix(at[i], _3733, h - float(i));
    float3 from = p - _404.u_light.xyz;
    float d = fast::max(length(from), 0.001000000047497451305389404296875);
    float2 param_1 = g;
    float _3766 = bank(param_1, _404);
    float3 param_2 = from / float3(d);
    float param_3 = d;
    int param_4 = 0;
    float param_5 = 16.0;
    return c + (((((((float3(1.0, 0.699999988079071044921875, 0.4199999868869781494140625) * s) * s) * 1.10000002384185791015625) * (0.60000002384185791015625 + (0.800000011920928955078125 * _3766))) * _404.u_lamp.xyz) * _404.u_lamp.w) * stained(param_2, param_3, param_4, param_5, _404, u_lantern, u_lanternSmplr));
}

static inline __attribute__((always_inline))
float3 grade(thread float3& c, thread const float& depth, thread const float& fade, constant Uniforms& _404)
{
    float far = smoothstep(0.02999999932944774627685546875, 0.2599999904632568359375, depth);
    float near = smoothstep(0.0, -0.180000007152557373046875, depth);
    float grey = dot(c, float3(0.300000011920928955078125, 0.550000011920928955078125, 0.1500000059604644775390625));
    c = mix(c, (((float3(0.02999999932944774627685546875, 0.0579999983310699462890625, 0.100000001490116119384765625) * _404.u_mood.y) * _404.u_air.w) + (float3(0.300000011920928955078125, 0.4199999868869781494140625, 0.62000000476837158203125) * grey)) * _404.u_sky.xyz, float3(far * 0.64999997615814208984375));
    c = fast::max(mix(float3(grey), c, float3(1.0 + (near * 0.300000011920928955078125))), float3(0.0)) * (1.0 - (near * 0.119999997317790985107421875));
    float3 past_1 = float3(0.085000000894069671630859375, 0.085000000894069671630859375, 0.078000001609325408935546875) + (float3(0.980000019073486328125, 0.949999988079071044921875, 0.839999973773956298828125) * dot(c, float3(0.300000011920928955078125, 0.550000011920928955078125, 0.1500000059604644775390625)));
    return mix(c, past_1, float3(_404.u_fx.x * fade));
}

static inline __attribute__((always_inline))
float2 waves(thread const float2& p, thread const float& t)
{
    float2 slope = float2(0.0);
    for (int i = 0; i < 5; i++)
    {
        float4 w = _1719[i];
        float2 param = (p * 0.449999988079071044921875) + float2(float(i) * 7.30000019073486328125);
        float bend = 1.60000002384185791015625 * _noise(param);
        slope += ((w.xy * _1727[i]) * cos((((dot(w.xy, p) * w.z) - (w.w * t)) + bend) + (float(i) * 1.89999997615814208984375)));
    }
    return slope;
}

static inline __attribute__((always_inline))
float3 rings(thread const float2& p, constant Uniforms& _404)
{
    float3 sum = float3(0.0);
    for (int i = 0; i < int(_404.u_snow.w); i++)
    {
        float4 r = _404.u_rings[i];
        float2 off = p - r.xy;
        float d = length(off);
        float behind_1 = (r.z * 1.5) - d;
        bool _1911 = (behind_1 < 0.0) || (behind_1 > 1.60000002384185791015625);
        bool _1926;
        if (!_1911)
        {
            bool _1917 = r.w < 0.0;
            bool _1925;
            if (_1917)
            {
                float2 param = r.xy;
                _1925 = !splashes(param, _404);
            }
            else
            {
                _1925 = _1917;
            }
            _1926 = _1925;
        }
        else
        {
            _1926 = _1911;
        }
        if (_1926)
        {
            continue;
        }
        float left = 1.0 - (r.z / 2.599999904632568359375);
        float tall = ((((abs(r.w) * left) * sqrt(left)) * smoothstep(0.0, 0.25, behind_1)) * (1.0 - (behind_1 / 1.60000002384185791015625))) / (0.699999988079071044921875 + (0.300000011920928955078125 * d));
        float turn = behind_1 * 7.599999904632568359375;
        sum += (float3((off * ((-cos(turn)) * 0.449999988079071044921875)) / float2(fast::max(d, 0.100000001490116119384765625)), sin(turn)) * tall);
    }
    return sum;
}

static inline __attribute__((always_inline))
float3 afloat(thread float2& px, constant Uniforms& _404)
{
    px = (px + _404.u_view.xy) / float2(_404.u_player.w);
    float away = 2.0 * (px.y - (-0.17319999635219573974609375));
    float2 param = float2(away + px.x, away - px.x) * 0.707106769084930419921875;
    return float3(turned(param, _404), -0.20000000298023223876953125);
}

static inline __attribute__((always_inline))
float in_mirror(thread const float& sheet, thread const float& depth, constant Uniforms& _404)
{
    return sheet - ((0.00150000001303851604461669921875 + (0.001000000047497451305389404296875 * (1.0 - fast::clamp(depth, 0.0, 1.0)))) * _404.u_span.z);
}

static inline __attribute__((always_inline))
float4 to_clip(thread const float3& iso_px, constant Uniforms& _404)
{
    return float4((((iso_px.xy - _404.u_view.xy) / _404.u_view.zw) * 2.0) - float2(1.0), iso_px.z, 1.0);
}

vertex main0_out main0(main0_in in [[stage_in]], constant Uniforms& _404 [[buffer(0)]], texture2d<float> tex0 [[texture(0)]], texture2d<float> u_lantern [[texture(1)]], texture2d<float> u_moon [[texture(2)]], texture2d<float> u_probes [[texture(3)]], texture2d<float> u_fog [[texture(4)]], sampler tex0Smplr [[sampler(0)]], sampler u_lanternSmplr [[sampler(1)]], sampler u_moonSmplr [[sampler(2)]], sampler u_probesSmplr [[sampler(3)]], sampler u_fogSmplr [[sampler(4)]])
{
    main0_out out = {};
    bool loose = false;
    float2 cell = fast::clamp(float2(in.corner.x + 0.5, 1.0 - in.corner.y), float2(0.015625, 0.009615384973585605621337890625), float2(0.984375, 0.990384638309478759765625));
    float ch = mod(in.style.x, 1024.0);
    out.v_uv = ((float2(mod(ch, 16.0), floor(ch / 16.0) - 2.0) + cell) / float2(int2(tex0.get_width(), tex0.get_height()))) * float2(32.0, 52.0);
    float2 shape = float2((in.corner.x * 32.0) / 52.0, in.corner.y) * in.style.y;
    out.v_shown = 1.0;
    bool puff = _404.u_grid.w > 4.5;
    if (puff)
    {
        out.v_shown = mod(floor(in.style.x / 1024.0), 64.0) / 63.0;
        shape.y -= (in.style.y * 0.5);
    }
    float t = _404.u_mood.x;
    float wind = ((sin(((t * 1.39999997615814208984375) + (in.pos.x * 0.60000002384185791015625)) + (in.pos.y * 0.4000000059604644775390625)) * 0.60000002384185791015625) + (sin(((t * 3.099999904632568359375) + (in.pos.x * 1.89999997615814208984375)) - in.pos.y) * 0.25)) + (sin((t * 0.310000002384185791015625) + (in.pos.y * 0.12999999523162841796875)) * 0.699999988079071044921875);
    float angle = in.style.z;
    float tall = 1.0;
    float3 stands = in.pos;
    bool _4274 = _404.u_plants.z > 0.5;
    bool _4280;
    if (_4274)
    {
        _4280 = in.style.w > 0.0;
    }
    else
    {
        _4280 = _4274;
    }
    bool plant = _4280;
    if (!plant)
    {
        angle += (fast::max(in.style.w, 0.0) * wind);
    }
    bool _4293 = !plant;
    bool _4301;
    if (_4293)
    {
        _4301 = any(_404.u_wind.xy != float2(0.0));
    }
    else
    {
        _4301 = _4293;
    }
    bool _4307;
    if (_4301)
    {
        _4307 = in.style.w > 0.0;
    }
    else
    {
        _4307 = _4301;
    }
    if (_4307)
    {
        float2 param = (in.pos.xy - (_404.u_wind.zw * 1.60000002384185791015625)) * 0.2199999988079071044921875;
        float gust_1 = _noise(param);
        float2 param_1 = _404.u_wind.xy;
        float2 blows = unturned(param_1, _404);
        float across = ((blows.x - blows.y) * 0.707099974155426025390625) + ((0.25 * (blows.x + blows.y)) * 0.707099974155426025390625);
        angle += (in.style.w * ((wind * length(blows)) - (across * (0.60000002384185791015625 + ((4.0 * gust_1) * gust_1)))));
    }
    float2 off = in.pos.xy - _404.u_player.xy;
    float2 param_2 = off;
    float2 lies = unturned(param_2, _404);
    float near = fast::max(1.0 - (length(off) / 0.75), 0.0);
    float over_1 = in.pos.z - _404.u_span.w;
    bool _4387 = (!plant) && (over_1 < 0.800000011920928955078125);
    bool _4393;
    if (_4387)
    {
        _4393 = in.style.w > 0.0;
    }
    else
    {
        _4393 = _4387;
    }
    if (_4393)
    {
        angle -= ((fast::clamp((lies.x - lies.y) * 6.0, -1.0, 1.0) * near) * 1.10000002384185791015625);
    }
    float push = 0.0;
    if (plant)
    {
        float above = floor(in.style.x / 1024.0);
        float up = floor(above * 0.5) / 16.0;
        bool leaf = mod(above, 2.0) > 0.5;
        float2 param_3 = in.pos.xy;
        float param_4 = in.style.w;
        float param_5 = up;
        float3 lean = leaning(param_3, param_4, param_5, _404);
        float3 param_6 = float3(in.pos.xy, in.pos.z - up);
        float3 _4451 = lean;
        float2 _4453 = _4451.xy + (trodden(param_6, _404) * smoothstep(0.02999999932944774627685546875, 0.100000001490116119384765625, in.style.w));
        lean.x = _4453.x;
        lean.y = _4453.y;
        push = lean.z;
        stands += ((fast::normalize(float3(lean.xy * (1.0 + (0.100000001490116119384765625 * up)), 1.0)) - float3(0.0, 0.0, 1.0)) * up);
        float3 stem = fast::normalize(float3(lean.xy * (1.0 + (0.20000000298023223876953125 * up)), 1.0));
        float2 param_7 = stem.xy;
        float2 level0 = unturned(param_7, _404);
        float2 shown = float2((level0.x - level0.y) * 0.707099974155426025390625, ((level0.x + level0.y) * 0.3535499870777130126953125) + (stem.z * 0.865999996662139892578125));
        angle += precise::atan2(-shown.x, shown.y);
        if (leaf)
        {
            float2 param_8 = (in.pos.xy * 53.0) + float2(in.pos.z);
            float _4531 = hash(param_8);
            float own = _4531;
            float shake = fast::min(length(_404.u_plants.xy), 1.5) * (0.25 + fast::max(push, 0.0));
            angle += ((sin((t * (5.0 + (4.0 * own))) + (own * 40.0)) * 0.3499999940395355224609375) * shake);
            stands.z += ((sin((t * (5.0 + (4.0 * own))) + (own * 70.0)) * 0.02999999932944774627685546875) * shake);
        }
        else
        {
            tall = fast::clamp(length(shown) / 0.865999996662139892578125, 0.20000000298023223876953125, 1.25);
        }
    }
    bool _4582 = _404.u_grid.w < 0.5;
    bool _4588;
    if (_4582)
    {
        _4588 = _404.u_grid.z < 0.5;
    }
    else
    {
        _4588 = _4582;
    }
    bool _4594;
    if (_4588)
    {
        _4594 = _404.u_snow.x > 0.0;
    }
    else
    {
        _4594 = _4588;
    }
    bool _4600;
    if (_4594)
    {
        _4600 = in.style.w >= 0.0;
    }
    else
    {
        _4600 = _4594;
    }
    float _4601;
    if (_4600)
    {
        float3 param_9 = in.pos;
        float3 param_10 = float3(0.0, 0.0, 1.0);
        _4601 = _404.u_snow.x * open_sky(param_9, param_10, _404, u_probes, u_probesSmplr);
    }
    else
    {
        _4601 = 0.0;
    }
    float white = _4601;
    float2 param_11 = in.pos.xy * 53.0;
    float _4629 = hash(param_11);
    float snow = (white * mix(0.25, 1.0, fast::max(in.corner.y, smoothstep(0.20000000298023223876953125, 1.5, over_1)))) * smoothstep(-0.20000000298023223876953125, 0.300000011920928955078125, (_404.u_snow.x * 1.2999999523162841796875) - _4629);
    float3 _4635;
    if (plant)
    {
        _4635 = in.color * (1.0 + (0.449999988079071044921875 * push));
    }
    else
    {
        _4635 = in.color;
    }
    float3 own_1 = mix(_4635, float3(0.62000000476837158203125, 0.680000007152557373046875, 0.7799999713897705078125), float3(fast::clamp(snow, 0.0, 1.0)));
    loose = true;
    float3 _4659;
    if (in.style.w < 0.0)
    {
        _4659 = in.color;
    }
    else
    {
        float3 param_12 = in.pos;
        float3 param_13 = float3(0.0, 0.0, 1.0);
        float3 param_14 = own_1;
        _4659 = lit(param_12, param_13, param_14, loose, _404, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr, u_probes, u_probesSmplr) * 1.5;
    }
    out.v_color = _4659;
    float3 param_15 = in.pos;
    float3 param_16 = _404.u_player.xyz + float3(0.0, 0.0, 0.89999997615814208984375);
    float2 from_player = (iso(param_15, _404).xy - iso(param_16, _404).xy) / float2(_404.u_player.w);
    float hole = 1.0 - smoothstep(2.0, 3.599999904632568359375, length(from_player * float2(0.85000002384185791015625, 1.0)) / fast::max(_404.u_fx.y, 1.0));
    bool _4705 = _404.u_fx.y > 0.5;
    bool _4712;
    if (_4705)
    {
        _4712 = in.style.w > (-2.0);
    }
    else
    {
        _4712 = _4705;
    }
    bool _4718;
    if (_4712)
    {
        _4718 = _404.u_grid.w < 2.5;
    }
    else
    {
        _4718 = _4712;
    }
    float _4722;
    if (_4718 && (over_1 > 0.89999997615814208984375))
    {
        _4722 = 1.0 - smoothstep(0.300000011920928955078125, 0.699999988079071044921875, lies.x + lies.y);
    }
    else
    {
        _4722 = 0.0;
    }
    hole *= _4722;
    float peak = fast::max(out.v_color.x, fast::max(out.v_color.y, out.v_color.z));
    float2 param_17 = (in.pos.xy * 91.0) + float2(in.pos.z);
    float _4763 = hash(param_17);
    float size = smoothstep(0.01200000010430812835693359375, 0.02999999932944774627685546875, peak) * smoothstep((hole * 1.25) - 0.25, hole * 1.25, _4763);
    size *= (1.0 - _404.u_turn.z);
    bool _4773 = _404.u_air.x > 0.0;
    bool _4779;
    if (_4773)
    {
        _4779 = _404.u_grid.w < 0.5;
    }
    else
    {
        _4779 = _4773;
    }
    if (_4779)
    {
        float2 param_18 = (in.pos.xy * 57.0) + float2(in.pos.z);
        float _4791 = hash(param_18);
        float3 param_19 = in.pos;
        size *= smoothstep(-0.0500000007450580596923828125, 0.0500000007450580596923828125, _4791 - opened(param_19, _404));
    }
    if ((_404.u_grid.w > 3.5) && (!puff))
    {
        bool _4809 = in.pos.z < 0.60000002384185791015625;
        bool _4817;
        if (_4809)
        {
            float2 param_20 = in.pos.xy;
            _4817 = damp(param_20, _404, u_moon, u_moonSmplr) > 0.980000019073486328125;
        }
        else
        {
            _4817 = _4809;
        }
        bool _4825;
        if (!_4817)
        {
            float2 param_21 = in.pos.xy;
            _4825 = splashes(param_21, _404);
        }
        else
        {
            _4825 = _4817;
        }
        size *= float(_4825);
    }
    if (size <= 0.0)
    {
        out.gl_Position = float4(2.0, 2.0, 2.0, 1.0);
        out.gl_Position.z = (out.gl_Position.z + out.gl_Position.w) * 0.5;       // Adjust clip-space for Metal
        out.gl_Position.y = -(out.gl_Position.y);    // Invert Y-axis for Metal
        return out;
    }
    shape *= size;
    shape.y *= tall;
    bool _4851 = _404.u_grid.w > 2.5;
    bool _4858;
    if (_4851)
    {
        _4858 = in.style.x == 124.0;
    }
    else
    {
        _4858 = _4851;
    }
    if (_4858)
    {
        shape.x *= 0.550000011920928955078125;
    }
    bool _4867 = _404.u_cell.x > 0.0;
    bool _4873;
    if (_4867)
    {
        _4873 = in.style.w > 0.0;
    }
    else
    {
        _4873 = _4867;
    }
    if (_4873)
    {
        shape.x *= _404.u_cell.x;
    }
    if ((in.style.w > 0.0) && (over_1 < 0.89999997615814208984375))
    {
        shape.y *= (1.0 - (0.3499999940395355224609375 * white));
    }
    bool _4899 = _404.u_fx.y > 0.5;
    bool _4905;
    if (_4899)
    {
        _4905 = in.style.w > 0.0;
    }
    else
    {
        _4905 = _4899;
    }
    if (_4905 && (over_1 < 0.89999997615814208984375))
    {
        shape *= (1.0 - ((0.60000002384185791015625 * (1.0 - smoothstep(0.60000002384185791015625, 1.60000002384185791015625, length(off) / fast::max(_404.u_fx.y, 1.0)))) * smoothstep(0.0, 0.300000011920928955078125, -(lies.x + lies.y))));
    }
    float s = sin(angle);
    float c = cos(angle);
    float3 param_22 = in.pos;
    float3 at = iso(param_22, _404);
    if (plant)
    {
        float3 param_23 = stands;
        float2 _4947 = iso(param_23, _404).xy;
        at.x = _4947.x;
        at.y = _4947.y;
    }
    if (in.style.w >= 0.0)
    {
        float3 param_24 = out.v_color;
        float3 param_25 = in.pos;
        float3 param_26 = mist(param_24, param_25, _404, u_moon, u_moonSmplr, u_probes, u_probesSmplr);
        float3 param_27 = in.pos;
        out.v_color = lamplit(param_26, param_27, _404, u_lantern, u_lanternSmplr, u_fog, u_fogSmplr);
    }
    if (_404.u_grid.z > 1.5)
    {
        out.v_color *= float3(0.36000001430511474609375, 0.4199999868869781494140625, 0.550000011920928955078125);
    }
    float3 param_28 = out.v_color;
    float param_29 = at.z * _404.u_tall.y;
    float param_30 = 0.819999992847442626953125;
    float3 _4985 = grade(param_28, param_29, param_30, _404);
    out.v_color = _4985;
    float3 _5000 = at;
    float2 _5002 = _5000.xy + ((float2x2(float2(c, s), float2(-s, c)) * shape) * _404.u_player.w);
    at.x = _5002.x;
    at.y = _5002.y;
    if (_404.u_grid.z > 1.5)
    {
        float3 param_31 = float3(in.pos.xy, -0.20000000298023223876953125);
        float line = iso(param_31, _404).y;
        at.y = fast::min((2.0 * line) - at.y, line);
        float2 param_32 = in.pos.xy;
        float param_33 = _404.u_mood.x;
        float2 param_34 = in.pos.xy;
        float2 param_35 = waves(param_32, param_33) + rings(param_34, _404).xy;
        float2 slope = unturned(param_35, _404);
        at.x += ((((slope.x - slope.y) * 0.550000011920928955078125) * _404.u_player.w) * fast::min(((line - at.y) / _404.u_player.w) * 2.0, 1.0));
        float2 param_36 = at.xy - _404.u_view.xy;
        float3 _5076 = afloat(param_36, _404);
        float3 param_37 = _5076;
        float sheet = (iso(param_37, _404).z * 0.5) + 0.5;
        float3 param_38 = float3(in.pos.xy, (-0.4000000059604644775390625) - in.pos.z);
        float param_39 = sheet;
        float param_40 = (iso(param_38, _404).z * 0.5) + 0.5;
        at.z = (in_mirror(param_39, param_40, _404) * 2.0) - 1.0;
    }
    float3 param_41 = at;
    out.gl_Position = to_clip(param_41, _404);
    out.gl_Position.z = (out.gl_Position.z + out.gl_Position.w) * 0.5;       // Adjust clip-space for Metal
    out.gl_Position.y = -(out.gl_Position.y);    // Invert Y-axis for Metal
    return out;
}

//@ glyph.frag 5585cba2d524d113
#include <metal_stdlib>
#include <simd/simd.h>

using namespace metal;

struct Uniforms
{
    float4 u_view;
    float4 u_light;
    float4 u_player;
    float4 u_mood;
    float4 u_cell;
    float4 u_grid;
    float4 u_fx;
    float4 u_lamp;
    float4 u_sky;
    float4 u_turn;
    float4 u_toward;
    float4 u_direct;
    float4 u_open;
    float4 u_wind;
    float4 u_snow;
    float4 u_window;
    float4 u_tall;
    float4 u_hole;
    float4 u_air;
    float4 u_tiles[2];
    float4 u_rings[32];
    float4 u_plants;
    float4 u_treads[64];
    float4 u_shade;
    float4 u_span;
};

struct main0_out
{
    float4 frag [[color(0)]];
};

struct main0_in
{
    float2 v_uv [[user(locn0)]];
    float3 v_color [[user(locn1)]];
    float v_shown [[user(locn2)]];
};

fragment main0_out main0(main0_in in [[stage_in]], constant Uniforms& _35 [[buffer(0)]], texture2d<float> tex0 [[texture(0)]], sampler tex0Smplr [[sampler(0)]])
{
    main0_out out = {};
    bool loose = false;
    float ink = tex0.sample(tex0Smplr, in.v_uv).x;
    if (_35.u_grid.w > 4.5)
    {
        out.frag = (float4(in.v_color, 1.0) * ink) * in.v_shown;
        return out;
    }
    if (ink < 0.25)
    {
        discard_fragment();
    }
    float _75;
    if (_35.u_grid.z > 3.5)
    {
        _75 = 0.0;
    }
    else
    {
        float _84;
        if (_35.u_grid.w > 2.5)
        {
            _84 = ink * 0.60000002384185791015625;
        }
        else
        {
            _84 = ink;
        }
        _75 = _84;
    }
    out.frag = float4(in.v_color, _75);
    return out;
}

//@ floating.vert 1798d74dafcd0a04
#pragma clang diagnostic ignored "-Wmissing-prototypes"
#pragma clang diagnostic ignored "-Wmissing-braces"

#include <metal_stdlib>
#include <simd/simd.h>

using namespace metal;

template<typename T, size_t Num>
struct spvUnsafeArray
{
    T elements[Num ? Num : 1];
    
    thread T& operator [] (size_t pos) thread
    {
        return elements[pos];
    }
    constexpr const thread T& operator [] (size_t pos) const thread
    {
        return elements[pos];
    }
    
    device T& operator [] (size_t pos) device
    {
        return elements[pos];
    }
    constexpr const device T& operator [] (size_t pos) const device
    {
        return elements[pos];
    }
    
    constexpr const constant T& operator [] (size_t pos) const constant
    {
        return elements[pos];
    }
    
    threadgroup T& operator [] (size_t pos) threadgroup
    {
        return elements[pos];
    }
    constexpr const threadgroup T& operator [] (size_t pos) const threadgroup
    {
        return elements[pos];
    }
};

// Implementation of the GLSL mod() function, which is slightly different than Metal fmod()
template<typename Tx, typename Ty>
inline Tx mod(Tx x, Ty y)
{
    return x - y * floor(x / y);
}

struct Uniforms
{
    float4 u_view;
    float4 u_light;
    float4 u_player;
    float4 u_mood;
    float4 u_cell;
    float4 u_grid;
    float4 u_fx;
    float4 u_lamp;
    float4 u_sky;
    float4 u_turn;
    float4 u_toward;
    float4 u_direct;
    float4 u_open;
    float4 u_wind;
    float4 u_snow;
    float4 u_window;
    float4 u_tall;
    float4 u_hole;
    float4 u_air;
    float4 u_tiles[2];
    float4 u_rings[32];
    float4 u_plants;
    float4 u_treads[64];
    float4 u_shade;
    float4 u_span;
};

constant spvUnsafeArray<float4, 5> _1383 = spvUnsafeArray<float4, 5>({ float4(0.939999997615814208984375, 0.3400000035762786865234375, 0.89999997615814208984375, 0.699999988079071044921875), float4(0.2599999904632568359375, 0.9700000286102294921875, 2.2999999523162841796875, 1.2999999523162841796875), float4(-0.769999980926513671875, 0.63999998569488525390625, 3.400000095367431640625, 1.60000002384185791015625), float4(0.63999998569488525390625, -0.769999980926513671875, 4.599999904632568359375, 2.099999904632568359375), float4(-0.17000000178813934326171875, -0.980000019073486328125, 6.099999904632568359375, 2.400000095367431640625) });
constant spvUnsafeArray<float, 5> _1391 = spvUnsafeArray<float, 5>({ 0.0500000007450580596923828125, 0.064999997615814208984375, 0.054999999701976776123046875, 0.04500000178813934326171875, 0.02999999932944774627685546875 });

struct main0_out
{
    float2 v_uv [[user(locn0)]];
    float3 v_color [[user(locn1)]];
    float v_glow [[user(locn2)]];
    float4 gl_Position [[position]];
};

struct main0_in
{
    float2 corner [[attribute(0)]];
    float3 pos [[attribute(1)]];
    float3 color [[attribute(2)]];
    float4 style [[attribute(3)]];
};

static inline __attribute__((always_inline))
float hash(thread float2& p)
{
    p = fract(p * float2(0.103100001811981201171875, 0.10300000011920928955078125));
    p += float2(dot(p, p.yx + float2(33.3300018310546875)));
    return fract(((p.x + p.y) * p.x) * 7.13000011444091796875);
}

static inline __attribute__((always_inline))
float _noise(thread const float2& p)
{
    float2 i = floor(p);
    float2 f = fract(p);
    f = (f * f) * (float2(3.0) - (f * 2.0));
    float2 param = i;
    float _262 = hash(param);
    float2 param_1 = i + float2(1.0, 0.0);
    float _269 = hash(param_1);
    float2 param_2 = i + float2(0.0, 1.0);
    float _277 = hash(param_2);
    float2 param_3 = i + float2(1.0);
    float _282 = hash(param_3);
    return mix(mix(_262, _269, f.x), mix(_277, _282, f.x), f.y);
}

static inline __attribute__((always_inline))
float2 waves(thread const float2& p, thread const float& t)
{
    float2 slope = float2(0.0);
    for (int i = 0; i < 5; i++)
    {
        float4 w = _1383[i];
        float2 param = (p * 0.449999988079071044921875) + float2(float(i) * 7.30000019073486328125);
        float bend = 1.60000002384185791015625 * _noise(param);
        slope += ((w.xy * _1391[i]) * cos((((dot(w.xy, p) * w.z) - (w.w * t)) + bend) + (float(i) * 1.89999997615814208984375)));
    }
    return slope;
}

static inline __attribute__((always_inline))
float puddles(thread const float2& p, thread const float& wet)
{
    float2 param = (p * 0.800000011920928955078125) + float2(11.0);
    float2 param_1 = (p * 2.2999999523162841796875) + float2(5.0);
    float2 param_2 = p * 6.5;
    float hollow = ((_noise(param) * 0.60000002384185791015625) + (_noise(param_1) * 0.25)) + (_noise(param_2) * 0.1500000059604644775390625);
    return smoothstep(0.5, 0.7200000286102294921875, hollow) * smoothstep(0.4000000059604644775390625, 1.0, wet);
}

static inline __attribute__((always_inline))
bool splashes(thread const float2& p, constant Uniforms& _301)
{
    bool _1526 = _301.u_open.w > 0.4000000059604644775390625;
    bool _1537;
    if (_1526)
    {
        float2 param = p;
        float param_1 = _301.u_open.w;
        _1537 = puddles(param, param_1) > 0.20000000298023223876953125;
    }
    else
    {
        _1537 = _1526;
    }
    return _1537;
}

static inline __attribute__((always_inline))
float3 rings(thread const float2& p, constant Uniforms& _301)
{
    float3 sum = float3(0.0);
    for (int i = 0; i < int(_301.u_snow.w); i++)
    {
        float4 r = _301.u_rings[i];
        float2 off = p - r.xy;
        float d = length(off);
        float behind = (r.z * 1.5) - d;
        bool _1576 = (behind < 0.0) || (behind > 1.60000002384185791015625);
        bool _1591;
        if (!_1576)
        {
            bool _1582 = r.w < 0.0;
            bool _1590;
            if (_1582)
            {
                float2 param = r.xy;
                _1590 = !splashes(param, _301);
            }
            else
            {
                _1590 = _1582;
            }
            _1591 = _1590;
        }
        else
        {
            _1591 = _1576;
        }
        if (_1591)
        {
            continue;
        }
        float left = 1.0 - (r.z / 2.599999904632568359375);
        float tall = ((((abs(r.w) * left) * sqrt(left)) * smoothstep(0.0, 0.25, behind)) * (1.0 - (behind / 1.60000002384185791015625))) / (0.699999988079071044921875 + (0.300000011920928955078125 * d));
        float turn = behind * 7.599999904632568359375;
        sum += (float3((off * ((-cos(turn)) * 0.449999988079071044921875)) / float2(fast::max(d, 0.100000001490116119384765625)), sin(turn)) * tall);
    }
    return sum;
}

static inline __attribute__((always_inline))
float2 turned(thread const float2& v, constant Uniforms& _301)
{
    return float2((v.x * _301.u_turn.x) - (v.y * _301.u_turn.y), (v.x * _301.u_turn.y) + (v.y * _301.u_turn.x));
}

static inline __attribute__((always_inline))
float2 unturned(thread const float2& v, constant Uniforms& _301)
{
    return float2((v.x * _301.u_turn.x) + (v.y * _301.u_turn.y), (v.y * _301.u_turn.x) - (v.x * _301.u_turn.y));
}

static inline __attribute__((always_inline))
float moon_face(thread const float2& q)
{
    float2 param = (q * 1.25) + float2(5.30000019073486328125, 1.89999997615814208984375);
    float seas = smoothstep(0.449999988079071044921875, 0.60000002384185791015625, _noise(param));
    return smoothstep(1.2999999523162841796875, 1.16999995708465576171875, length(q)) * (1.0 - (0.62000000476837158203125 * seas));
}

static inline __attribute__((always_inline))
int2 moon_size(constant Uniforms& _301, texture2d<float> u_moon, sampler u_moonSmplr)
{
    return int2(u_moon.get_width(), u_moon.get_height()) / int2(1, (_301.u_snow.z > 0.5) ? 2 : 1);
}

static inline __attribute__((always_inline))
int2 held(thread const int2& from, constant Uniforms& _301, texture2d<float> u_moon, sampler u_moonSmplr)
{
    return (from + int2(_301.u_window.zw)) % moon_size(_301, u_moon, u_moonSmplr);
}

static inline __attribute__((always_inline))
float tree_at(thread const int2& p, constant Uniforms& _301, texture2d<float> u_moon, sampler u_moonSmplr)
{
    int2 param = clamp(p - int2(_301.u_window.xy), int2(0), moon_size(_301, u_moon, u_moonSmplr) - int2(1));
    return u_moon.read(uint2(held(param, _301, u_moon, u_moonSmplr)), 0).z;
}

static inline __attribute__((always_inline))
float mirrored(thread const float2& q, constant Uniforms& _301, texture2d<float> u_moon, sampler u_moonSmplr)
{
    float2 at = (q / float2(0.125)) - float2(0.5);
    int2 i = int2(floor(at));
    float2 f = at - floor(at);
    int2 param = i;
    int2 param_1 = i + int2(1, 0);
    int2 param_2 = i + int2(0, 1);
    int2 param_3 = i + int2(1);
    return mix(mix(tree_at(param, _301, u_moon, u_moonSmplr), tree_at(param_1, _301, u_moon, u_moonSmplr), f.x), mix(tree_at(param_2, _301, u_moon, u_moonSmplr), tree_at(param_3, _301, u_moon, u_moonSmplr), f.x), f.y);
}

static inline __attribute__((always_inline))
float2 slanted(thread const float3& p, constant Uniforms& _301)
{
    return p.xy - ((_301.u_toward.xy / float2(_301.u_toward.z)) * (p.z - _301.u_span.y));
}

static inline __attribute__((always_inline))
float sixteen(thread const float2& rg)
{
    return ((rg.x * 65280.0) + (rg.y * 255.0)) / 65535.0;
}

static inline __attribute__((always_inline))
float under_moon(thread const int2& at, thread const float& z, constant Uniforms& _301, texture2d<float> u_moon, sampler u_moonSmplr)
{
    int2 param = at;
    float2 param_1 = u_moon.read(uint2(held(param, _301, u_moon, u_moonSmplr)), 0).xy;
    float low = (sixteen(param_1) * _301.u_tall.x) + _301.u_span.x;
    return smoothstep(-0.300000011920928955078125, -0.0599999986588954925537109375, z - low);
}

static inline __attribute__((always_inline))
float world_seen(thread const float3& p, constant Uniforms& _301, texture2d<float> u_moon, sampler u_moonSmplr)
{
    float3 param = p;
    float2 at = (slanted(param, _301) / float2(0.125)) - float2(0.5);
    int2 i = int2(floor(at)) - int2(_301.u_window.xy);
    bool _1129 = any(i < int2(0));
    bool _1139;
    if (!_1129)
    {
        _1139 = any((i + int2(1)) >= moon_size(_301, u_moon, u_moonSmplr));
    }
    else
    {
        _1139 = _1129;
    }
    if (_1139)
    {
        return 1.0;
    }
    float2 f = at - floor(at);
    int2 param_1 = i;
    float param_2 = p.z;
    int2 param_3 = i + int2(1, 0);
    float param_4 = p.z;
    int2 param_5 = i + int2(0, 1);
    float param_6 = p.z;
    int2 param_7 = i + int2(1);
    float param_8 = p.z;
    return mix(mix(under_moon(param_1, param_2, _301, u_moon, u_moonSmplr), under_moon(param_3, param_4, _301, u_moon, u_moonSmplr), f.x), mix(under_moon(param_5, param_6, _301, u_moon, u_moonSmplr), under_moon(param_7, param_8, _301, u_moon, u_moonSmplr), f.x), f.y);
}

static inline __attribute__((always_inline))
float4 cast_at(thread const int2& at, constant Uniforms& _301, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float3 param = float3(_301.u_fx.zw, _301.u_span.w);
    float2 middle = slanted(param, _301);
    if (any(abs(float2(at) - (middle / float2(0.0625))) > float2(254.0)))
    {
        return float4(0.0);
    }
    return u_lantern.read(uint2(int2(mod(float2(at), float2(512.0)))), 0);
}

static inline __attribute__((always_inline))
float past_smoke(thread const float4& texel, thread const float& z, constant Uniforms& _301)
{
    float high = (texel.w * _301.u_tall.x) + _301.u_span.x;
    return 1.0 - (texel.z * smoothstep(0.300000011920928955078125, -0.300000011920928955078125, z - high));
}

static inline __attribute__((always_inline))
float moon_seen(thread const float3& p, constant Uniforms& _301, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_moon, sampler u_moonSmplr)
{
    float3 param = p;
    float seen = world_seen(param, _301, u_moon, u_moonSmplr);
    if ((_301.u_shade.x < 0.5) || (seen <= 0.0))
    {
        return seen;
    }
    float3 param_1 = p;
    int2 param_2 = int2(floor(slanted(param_1, _301) / float2(0.0625)));
    float4 t = cast_at(param_2, _301, u_lantern, u_lanternSmplr);
    float2 param_3 = t.xy;
    float4 param_4 = t;
    float param_5 = p.z;
    return (seen * smoothstep(-0.20000000298023223876953125, -0.0500000007450580596923828125, (p.z - (sixteen(param_3) * _301.u_tall.x)) - _301.u_span.x)) * past_smoke(param_4, param_5, _301);
}

static inline __attribute__((always_inline))
float2 map_size(constant Uniforms& _301)
{
    return float2(256.0, 64.0) * ((_301.u_shade.x > 0.5) ? 2.0 : 1.0);
}

static inline __attribute__((always_inline))
float2 toward_at(thread const float3& dir, constant Uniforms& _301)
{
    return (float2(precise::atan2(dir.y, dir.x) / 6.283185482025146484375, 0.5 + ((0.5 * sign(dir.z)) * sqrt(abs(dir.z)))) * map_size(_301)) - float2(0.5);
}

static inline __attribute__((always_inline))
int2 block(thread const int& map, constant Uniforms& _301, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    int across = int2(u_lantern.get_width(), u_lantern.get_height()).x / 512;
    return int2((map % across) * 512, int(_301.u_air.z) + ((map / across) * 288));
}

static inline __attribute__((always_inline))
float4 map_at(thread const float2& at, thread const int& map, thread const int& panes, constant Uniforms& _301, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float2 size = map_size(_301);
    int2 p = int2(int(mod(at.x, size.x)), int(fast::clamp(at.y, 0.0, size.y - 1.0)));
    int param = map;
    return u_lantern.read(uint2(((block(param, _301, u_lantern, u_lanternSmplr) + p) + int2(0, panes * 128))), 0);
}

static inline __attribute__((always_inline))
float2 held_at(thread const float2& at, thread const int& map, thread const float& far, constant Uniforms& _301, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float2 param = at;
    int param_1 = map;
    int param_2 = 0;
    float4 t = map_at(param, param_1, param_2, _301, u_lantern, u_lanternSmplr);
    float2 param_3 = t.xy;
    float2 param_4 = t.zw;
    return float2(sixteen(param_3), sixteen(param_4)) * far;
}

static inline __attribute__((always_inline))
float past(thread const float2& at, thread const float& d, thread const int& map, thread const float& far, constant Uniforms& _301, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float2 param = at;
    int param_1 = map;
    float param_2 = far;
    float b = held_at(param, param_1, param_2, _301, u_lantern, u_lanternSmplr).x;
    return 1.0 - smoothstep(b + 0.0500000007450580596923828125, b + 0.300000011920928955078125, d);
}

static inline __attribute__((always_inline))
float map_seen(thread const float3& dir, thread const float& d, thread const int& map, thread const float& far, constant Uniforms& _301, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float3 param = dir;
    float2 at = toward_at(param, _301);
    float2 mid = floor(at + float2(0.5));
    float2 param_1 = mid;
    int param_2 = map;
    float param_3 = far;
    float2 here = held_at(param_1, param_2, param_3, _301, u_lantern, u_lanternSmplr);
    bool _780 = here.y < (far * 0.999000012874603271484375);
    bool _788;
    if (_780)
    {
        _788 = d > (here.y + 0.0500000007450580596923828125);
    }
    else
    {
        _788 = _780;
    }
    float through = _788 ? 0.4000000059604644775390625 : 1.0;
    float2 param_4 = mid + float2(3.0, 0.0);
    int param_5 = map;
    float param_6 = far;
    float2 param_7 = mid - float2(3.0, 0.0);
    int param_8 = map;
    float param_9 = far;
    float2 param_10 = mid + float2(0.0, 3.0);
    int param_11 = map;
    float param_12 = far;
    float2 param_13 = mid - float2(0.0, 3.0);
    int param_14 = map;
    float param_15 = far;
    float b = fast::min(here.x, fast::min(fast::min(held_at(param_4, param_5, param_6, _301, u_lantern, u_lanternSmplr).x, held_at(param_7, param_8, param_9, _301, u_lantern, u_lanternSmplr).x), fast::min(held_at(param_10, param_11, param_12, _301, u_lantern, u_lanternSmplr).x, held_at(param_13, param_14, param_15, _301, u_lantern, u_lanternSmplr).x)));
    if (d <= (b + 0.0500000007450580596923828125))
    {
        return through;
    }
    float spread = fast::clamp(((d - b) / fast::max(b, 0.100000001490116119384765625)) * 2.0, 0.75, 4.0);
    float seen = 0.0;
    for (int y = -1; y <= 1; y++)
    {
        for (int x = -1; x <= 1; x++)
        {
            float2 p = at + (float2(float(x), float(y)) * spread);
            float2 i = floor(p);
            float2 f = p - i;
            float2 param_16 = i;
            float param_17 = d;
            int param_18 = map;
            float param_19 = far;
            float2 param_20 = i + float2(1.0, 0.0);
            float param_21 = d;
            int param_22 = map;
            float param_23 = far;
            float2 param_24 = i + float2(0.0, 1.0);
            float param_25 = d;
            int param_26 = map;
            float param_27 = far;
            float2 param_28 = i + float2(1.0);
            float param_29 = d;
            int param_30 = map;
            float param_31 = far;
            seen += mix(mix(past(param_16, param_17, param_18, param_19, _301, u_lantern, u_lanternSmplr), past(param_20, param_21, param_22, param_23, _301, u_lantern, u_lanternSmplr), f.x), mix(past(param_24, param_25, param_26, param_27, _301, u_lantern, u_lanternSmplr), past(param_28, param_29, param_30, param_31, _301, u_lantern, u_lanternSmplr), f.x), f.y);
        }
    }
    return (seen / 9.0) * through;
}

static inline __attribute__((always_inline))
float lamp_seen(thread const float3& dir, thread const float& d, constant Uniforms& _301, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float3 param = dir;
    float param_1 = d;
    int param_2 = 0;
    float param_3 = 16.0;
    return map_seen(param, param_1, param_2, param_3, _301, u_lantern, u_lanternSmplr);
}

static inline __attribute__((always_inline))
uint word(thread const int& i, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    uint4 b = uint4((u_lantern.read(uint2(int2(i % 512, 704 + (i / 512))), 0) * 255.0) + float4(0.5));
    return ((b.x | (b.y << uint(8))) | (b.z << uint(16))) | (b.w << uint(24));
}

static inline __attribute__((always_inline))
int2 listed(thread const int& g, thread const float2& p, constant Uniforms& _301, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float4 t = _301.u_tiles[g];
    int across = int(t.w);
    if (across == 0)
    {
        return int2(0);
    }
    float2 at = floor(p / float2(t.z)) - t.xy;
    bool _600 = any(at < float2(0.0));
    bool _610;
    if (!_600)
    {
        _610 = any(at >= float2(float(across)));
    }
    else
    {
        _610 = _600;
    }
    if (_610)
    {
        return int2(0);
    }
    int i = ((g * 1025) + (int(at.y) * across)) + int(at.x);
    int param = i;
    int param_1 = i + 1;
    return int2(int(word(param, u_lantern, u_lanternSmplr)), int(word(param_1, u_lantern, u_lanternSmplr)));
}

static inline __attribute__((always_inline))
int lamp_of(thread const int& k, thread float4& at, thread float4& colour, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    int param = k;
    int slot = int(word(param, u_lantern, u_lanternSmplr));
    int from = 2050 + (8 * slot);
    int param_1 = from;
    int param_2 = from + 1;
    int param_3 = from + 2;
    int param_4 = from + 3;
    at = as_type<float4>(uint4(word(param_1, u_lantern, u_lanternSmplr), word(param_2, u_lantern, u_lanternSmplr), word(param_3, u_lantern, u_lanternSmplr), word(param_4, u_lantern, u_lanternSmplr)));
    int param_5 = from + 4;
    int param_6 = from + 5;
    int param_7 = from + 6;
    int param_8 = from + 7;
    colour = as_type<float4>(uint4(word(param_5, u_lantern, u_lanternSmplr), word(param_6, u_lantern, u_lanternSmplr), word(param_7, u_lantern, u_lanternSmplr), word(param_8, u_lantern, u_lanternSmplr)));
    return slot;
}

static inline __attribute__((always_inline))
float3 glints(thread const float3& p, thread const float3& n, thread const float3& view, thread const float& sharp, constant Uniforms& _301, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float3 sum = float3(0.0);
    int param = 0;
    float2 param_1 = p.xy;
    int2 some = listed(param, param_1, _301, u_lantern, u_lanternSmplr);
    float4 param_3;
    float4 param_4;
    for (int k = some.x; k < some.y; k++)
    {
        int param_2 = k;
        int _989 = lamp_of(param_2, param_3, param_4, u_lantern, u_lanternSmplr);
        float4 at = param_3;
        float4 colour = param_4;
        int i = _989;
        float3 to = at.xyz - p;
        float d = length(to);
        if (d >= at.w)
        {
            continue;
        }
        float3 toward = to / float3(fast::max(d, 0.001000000047497451305389404296875));
        float shine = powr(fast::max(dot(reflect(-view, n), toward), 0.0), sharp) * (1.0 - (d / at.w));
        if (shine > 0.00200000009499490261077880859375)
        {
            float3 param_5 = -toward;
            float2 param_6 = toward_at(param_5, _301);
            float param_7 = d;
            int param_8 = i + 1;
            float param_9 = colour.w;
            sum += ((colour.xyz * shine) * past(param_6, param_7, param_8, param_9, _301, u_lantern, u_lanternSmplr));
        }
    }
    return sum;
}

static inline __attribute__((always_inline))
float4 probe(thread const int3& at, texture2d<float> u_probes, sampler u_probesSmplr)
{
    int2 xy = int2(mod(float2(at.xy), float2(48.0)));
    float4 t = u_probes.read(uint2(int2(xy.x + (48 * clamp(at.z, 0, 5)), xy.y)), 0);
    return float4(t.xyz * t.xyz, t.w);
}

static inline __attribute__((always_inline))
float4 fine_probes(thread const float3& p, constant Uniforms& _301, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float3 at = ((p - float3(0.0, 0.0, _301.u_shade.z)) / float3(0.5, 0.5, 0.60000002384185791015625)) - float3(0.5);
    int3 i = int3(floor(at));
    float3 f = at - floor(at);
    int3 param = i;
    int3 param_1 = i + int3(1, 0, 0);
    int3 param_2 = i + int3(0, 1, 0);
    int3 param_3 = i + int3(1, 1, 0);
    float4 low = mix(mix(probe(param, u_probes, u_probesSmplr), probe(param_1, u_probes, u_probesSmplr), float4(f.x)), mix(probe(param_2, u_probes, u_probesSmplr), probe(param_3, u_probes, u_probesSmplr), float4(f.x)), float4(f.y));
    int3 param_4 = i + int3(0, 0, 1);
    int3 param_5 = i + int3(1, 0, 1);
    int3 param_6 = i + int3(0, 1, 1);
    int3 param_7 = i + int3(1);
    float4 high = mix(mix(probe(param_4, u_probes, u_probesSmplr), probe(param_5, u_probes, u_probesSmplr), float4(f.x)), mix(probe(param_6, u_probes, u_probesSmplr), probe(param_7, u_probes, u_probesSmplr), float4(f.x)), float4(f.y));
    return mix(low, high, float4(f.z));
}

static inline __attribute__((always_inline))
float4 deep_probe(thread const int3& at, texture2d<float> u_probes, sampler u_probesSmplr)
{
    int2 xy = int2(mod(float2(at.xy), float2(32.0)));
    int k = clamp(at.z, 0, 17);
    int2 layer = int2(k % 9, k / 9) * int2(32);
    float4 t = u_probes.read(uint2(((int2(0, 48) + layer) + xy)), 0);
    return float4(t.xyz * t.xyz, t.w);
}

static inline __attribute__((always_inline))
float4 deep_probes(thread const float3& p, constant Uniforms& _301, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float3 at = ((p - float3(0.0, 0.0, _301.u_shade.w)) / float3(2.0)) - float3(0.5);
    int3 i = int3(floor(at));
    float3 f = at - floor(at);
    int3 param = i;
    int3 param_1 = i + int3(1, 0, 0);
    int3 param_2 = i + int3(0, 1, 0);
    int3 param_3 = i + int3(1, 1, 0);
    float4 low = mix(mix(deep_probe(param, u_probes, u_probesSmplr), deep_probe(param_1, u_probes, u_probesSmplr), float4(f.x)), mix(deep_probe(param_2, u_probes, u_probesSmplr), deep_probe(param_3, u_probes, u_probesSmplr), float4(f.x)), float4(f.y));
    int3 param_4 = i + int3(0, 0, 1);
    int3 param_5 = i + int3(1, 0, 1);
    int3 param_6 = i + int3(0, 1, 1);
    int3 param_7 = i + int3(1);
    float4 high = mix(mix(deep_probe(param_4, u_probes, u_probesSmplr), deep_probe(param_5, u_probes, u_probesSmplr), float4(f.x)), mix(deep_probe(param_6, u_probes, u_probesSmplr), deep_probe(param_7, u_probes, u_probesSmplr), float4(f.x)), float4(f.y));
    return mix(low, high, float4(f.z));
}

static inline __attribute__((always_inline))
float4 probes(thread const float3& p, thread const float3& n, constant Uniforms& _301, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float inside = 1.0 - smoothstep(10.0, 11.5, length(p.xy - _301.u_fx.zw));
    float4 none = float4(0.0, 0.0, 0.0, 1.0);
    if (_301.u_tall.w < 0.5)
    {
        float4 _1947;
        if (inside <= 0.0)
        {
            _1947 = none;
        }
        else
        {
            float3 param = p;
            _1947 = mix(none, fine_probes(param, _301, u_probes, u_probesSmplr), float4(inside));
        }
        return _1947;
    }
    inside *= (1.0 - smoothstep(2.5, 3.2999999523162841796875, p.z - _301.u_shade.z));
    float2 off = abs(p.xy - _301.u_fx.zw);
    float edge = 1.0 - smoothstep(26.0, 30.0, fast::max(off.x, off.y));
    float4 _1996;
    if ((inside < 1.0) && (edge > 0.0))
    {
        float3 param_1 = p + (n * 0.699999988079071044921875);
        _1996 = mix(none, deep_probes(param_1, _301, u_probes, u_probesSmplr), float4(edge));
    }
    else
    {
        _1996 = none;
    }
    float4 far = _1996;
    float4 _2014;
    if (inside > 0.0)
    {
        float3 param_2 = p;
        _2014 = mix(far, fine_probes(param_2, _301, u_probes, u_probesSmplr), float4(inside));
    }
    else
    {
        _2014 = far;
    }
    return _2014;
}

static inline __attribute__((always_inline))
float open_sky(thread const float3& p, thread const float3& n, constant Uniforms& _301, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float3 param = p + (n * 0.300000011920928955078125);
    float3 param_1 = n;
    return smoothstep(0.300000011920928955078125, 0.699999988079071044921875, probes(param, param_1, _301, u_probes, u_probesSmplr).w);
}

static inline __attribute__((always_inline))
float bank(thread float2& p, constant Uniforms& _301)
{
    float t = _301.u_mood.x;
    p -= (_301.u_wind.zw * 0.4000000059604644775390625);
    float2 param = (p * 0.300000011920928955078125) + (float2(0.1599999964237213134765625, 0.0500000007450580596923828125) * t);
    float2 param_1 = (p * 0.949999988079071044921875) - (float2(0.0500000007450580596923828125, 0.10999999940395355224609375) * t);
    return smoothstep(0.4600000083446502685546875, 0.800000011920928955078125, (_noise(param) * 0.699999988079071044921875) + (_noise(param_1) * 0.300000011920928955078125));
}

static inline __attribute__((always_inline))
float damp(thread const float2& p, constant Uniforms& _301, texture2d<float> u_moon, sampler u_moonSmplr)
{
    int2 at = int2(floor(p / float2(0.125))) - int2(_301.u_window.xy);
    bool _1465 = any(at < int2(0));
    bool _1473;
    if (!_1465)
    {
        _1473 = any(at >= moon_size(_301, u_moon, u_moonSmplr));
    }
    else
    {
        _1473 = _1465;
    }
    if (_1473)
    {
        return 0.0;
    }
    int2 param = at;
    return u_moon.read(uint2(held(param, _301, u_moon, u_moonSmplr)), 0).w;
}

static inline __attribute__((always_inline))
float3 mist(thread const float3& c, thread const float3& p, constant Uniforms& _301, texture2d<float> u_moon, sampler u_moonSmplr, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float t = _301.u_mood.x;
    float up = p.z - _301.u_span.w;
    float2 param = p.xy;
    float _2090 = bank(param, _301);
    float low = _2090 * (1.0 - smoothstep(0.1500000059604644775390625, 1.10000002384185791015625, up));
    float2 param_1 = ((((p.xy - (_301.u_wind.zw * 0.4000000059604644775390625)) + float2(up * 0.699999988079071044921875)) * 0.10999999940395355224609375) - (float2(0.04500000178813934326171875, 0.0199999995529651641845703125) * t)) + float2(31.0);
    float high = smoothstep(0.5, 0.89999997615814208984375, _noise(param_1)) * (1.0 - smoothstep(1.0, 3.5, up));
    float _2129;
    if (_301.u_tall.w > 0.5)
    {
        float3 param_2 = p + float3(0.0, 0.0, 0.300000011920928955078125);
        float3 param_3 = float3(0.0, 0.0, 1.0);
        _2129 = probes(param_2, param_3, _301, u_probes, u_probesSmplr).w;
    }
    else
    {
        _2129 = 1.0;
    }
    float under = _2129;
    float2 param_4 = p.xy;
    return c + ((((((float3(0.054999999701976776123046875, 0.085000000894069671630859375, 0.125) * _301.u_mood.y) * (low + (high * 0.550000011920928955078125))) * (1.0 + (1.60000002384185791015625 * damp(param_4, _301, u_moon, u_moonSmplr)))) * _301.u_sky.xyz) * _301.u_lamp.w) * under);
}

static inline __attribute__((always_inline))
float3 iso(thread const float3& p, constant Uniforms& _301)
{
    float2 param = p.xy;
    float2 q = unturned(param, _301);
    float right = (q.x - q.y) * 0.707106769084930419921875;
    float away = (q.x + q.y) * 0.707106769084930419921875;
    float depth = ((((away * 0.865999996662139892578125) - (p.z * 0.5)) - _301.u_mood.w) / 40.0) * _301.u_tall.z;
    return float3(float2(right, (away * 0.5) + (p.z * 0.865999996662139892578125)) * _301.u_player.w, depth);
}

static inline __attribute__((always_inline))
float3 grade(thread float3& c, thread const float& depth, thread const float& fade, constant Uniforms& _301)
{
    float far = smoothstep(0.02999999932944774627685546875, 0.2599999904632568359375, depth);
    float near = smoothstep(0.0, -0.180000007152557373046875, depth);
    float grey = dot(c, float3(0.300000011920928955078125, 0.550000011920928955078125, 0.1500000059604644775390625));
    c = mix(c, (((float3(0.02999999932944774627685546875, 0.0579999983310699462890625, 0.100000001490116119384765625) * _301.u_mood.y) * _301.u_air.w) + (float3(0.300000011920928955078125, 0.4199999868869781494140625, 0.62000000476837158203125) * grey)) * _301.u_sky.xyz, float3(far * 0.64999997615814208984375));
    c = fast::max(mix(float3(grey), c, float3(1.0 + (near * 0.300000011920928955078125))), float3(0.0)) * (1.0 - (near * 0.119999997317790985107421875));
    float3 past_1 = float3(0.085000000894069671630859375, 0.085000000894069671630859375, 0.078000001609325408935546875) + (float3(0.980000019073486328125, 0.949999988079071044921875, 0.839999973773956298828125) * dot(c, float3(0.300000011920928955078125, 0.550000011920928955078125, 0.1500000059604644775390625)));
    return mix(c, past_1, float3(_301.u_fx.x * fade));
}

static inline __attribute__((always_inline))
float4 to_clip(thread const float3& iso_px, constant Uniforms& _301)
{
    return float4((((iso_px.xy - _301.u_view.xy) / _301.u_view.zw) * 2.0) - float2(1.0), iso_px.z, 1.0);
}

vertex main0_out main0(main0_in in [[stage_in]], constant Uniforms& _301 [[buffer(0)]], texture2d<float> tex0 [[texture(0)]], texture2d<float> u_lantern [[texture(1)]], texture2d<float> u_moon [[texture(2)]], texture2d<float> u_probes [[texture(3)]], sampler tex0Smplr [[sampler(0)]], sampler u_lanternSmplr [[sampler(1)]], sampler u_moonSmplr [[sampler(2)]], sampler u_probesSmplr [[sampler(3)]])
{
    main0_out out = {};
    bool loose = false;
    float2 cell = fast::clamp(float2(in.corner.x + 0.5, 1.0 - in.corner.y), float2(0.015625, 0.009615384973585605621337890625), float2(0.984375, 0.990384638309478759765625));
    float ch = mod(in.style.x, 1024.0);
    out.v_uv = ((float2(mod(ch, 16.0), floor(ch / 16.0) - 2.0) + cell) / float2(int2(tex0.get_width(), tex0.get_height()))) * float2(32.0, 52.0);
    float2 shape = float2((in.corner.x * 32.0) / 52.0, in.corner.y) * in.style.y;
    float t = _301.u_mood.x;
    float run = (-2.0) - in.style.w;
    float2 param = in.pos.xy * 37.0;
    float _2314 = hash(param);
    float own = _2314;
    float3 p = in.pos;
    float size = in.style.y;
    float2 way = float2(cos(in.style.z), sin(in.style.z));
    if (run > 0.0)
    {
        float s = fract(((t * run) / 1.2999999523162841796875) + own);
        float3 _2345 = p;
        float2 _2347 = _2345.xy + ((way * (s - 0.5)) * 1.2999999523162841796875);
        p.x = _2347.x;
        p.y = _2347.y;
        size *= (smoothstep(0.0, 0.25, s) * smoothstep(1.0, 0.75, s));
    }
    float2 _2362;
    if (run > 0.0)
    {
        float2 param_1 = (p.xy - ((way * t) * run)) * 1.89999997615814208984375;
        float param_2 = t * 1.2999999523162841796875;
        _2362 = waves(param_1, param_2) * 1.25;
    }
    else
    {
        float2 param_3 = p.xy;
        float param_4 = t;
        _2362 = waves(param_3, param_4);
    }
    float2 slope = _2362;
    float2 param_5 = p.xy;
    float3 ring = rings(param_5, _301);
    slope += ring.xy;
    float3 normal = fast::normalize(float3(-slope, 1.0));
    float2 param_6 = float2(-0.611999988555908203125);
    float3 view = float3(turned(param_6, _301), 0.5);
    float3 ray = reflect(-view, normal);
    float2 param_7 = float2(0.611999988555908203125);
    float3 still = float3(turned(param_7, _301), 0.5);
    float2 param_8 = (ray - still).xy;
    float2 moved = unturned(param_8, _301);
    float2 swerve = float2(dot(moved, float2(0.707099974155426025390625, -0.707099974155426025390625)), dot(moved, float2(0.707099974155426025390625)));
    float2 param_9 = in.color.xy;
    float2 off_moon = unturned(param_9, _301);
    float2 from_moon = float2(off_moon.x - off_moon.y, (off_moon.x + off_moon.y) * 0.5) * 0.707099974155426025390625;
    float2 param_10 = from_moon + (swerve * float2(0.25, 0.4000000059604644775390625));
    float disc = moon_face(param_10);
    float below = (-from_moon.y) - 1.25;
    float spark = ((smoothstep(1.0, 0.5, abs(from_moon.x + (swerve.x * 1.5)) / fast::max(1.0 - (0.25 * below), 0.20000000298023223876953125)) * smoothstep(0.0, 0.20000000298023223876953125, below)) * smoothstep(2.400000095367431640625, 0.800000011920928955078125, below)) * smoothstep(-0.119999997317790985107421875, 0.039999999105930328369140625, swerve.y);
    float2 param_11 = p.xy + (swerve * 0.699999988079071044921875);
    float tree = mirrored(param_11, _301, u_moon, u_moonSmplr);
    float moon = (fast::max(disc, spark) * in.color.z) * _301.u_direct.w;
    if (moon > 0.0)
    {
        float3 param_12 = p;
        moon *= ((moon_seen(param_12, _301, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr) * (1.0 - tree)) * fast::min(0.4000000059604644775390625 + _301.u_mood.y, 1.0));
    }
    float lamp = 0.0;
    float3 to = _301.u_light.xyz - p;
    float far = length(to);
    float reach = fast::max(1.0 - (far / fast::max(_301.u_light.w, 0.001000000047497451305389404296875)), 0.0);
    if (reach > 0.0)
    {
        float3 toward = to / float3(far);
        float toward_it = fast::max(dot(reflect(-view, fast::normalize(float3((-slope) * 1.60000002384185791015625, 1.0))), toward), 0.0);
        float3 param_13 = -toward;
        float param_14 = far;
        lamp = ((((powr(toward_it, 90.0) + (0.2199999988079071044921875 * powr(toward_it, 8.0))) + ((0.699999988079071044921875 * reach) * reach)) * fast::min(reach * 2.0, 1.0)) * lamp_seen(param_13, param_14, _301, u_lantern, u_lanternSmplr)) * fast::min(in.color.z * 2.0, 1.0);
    }
    float3 param_15 = p;
    float3 param_16 = fast::normalize(float3((-slope) * 1.60000002384185791015625, 1.0));
    float3 param_17 = view;
    float param_18 = 60.0;
    float3 others = glints(param_15, param_16, param_17, param_18, _301, u_lantern, u_lanternSmplr) * fast::min(in.color.z * 2.0, 1.0);
    float slant = 1.0 - fast::max(dot(normal, view), 0.0);
    float3 sky = (((((float3(0.12999999523162841796875, 0.25, 0.4099999964237213134765625) * (0.4000000059604644775390625 + (0.60000002384185791015625 * _301.u_mood.y))) * (0.25 + ((2.599999904632568359375 * slant) * slant))) * (1.0 - (0.85000002384185791015625 * tree))) * fast::min(in.color.z * 2.0, 1.0)) * ((run > 0.0) ? 1.35000002384185791015625 : 1.0)) * _301.u_sky.xyz;
    if (_301.u_tall.w > 0.5)
    {
        float3 param_19 = p;
        float3 param_20 = float3(0.0, 0.0, 1.0);
        sky *= (0.07999999821186065673828125 + (0.920000016689300537109375 * open_sky(param_19, param_20, _301, u_probes, u_probesSmplr)));
    }
    float3 glint = ((float3(0.5, 0.62000000476837158203125, 0.7799999713897705078125) * _301.u_sky.xyz) * moon) + (((float3(1.0, 0.62000000476837158203125, 0.2700000107288360595703125) * _301.u_lamp.xyz) * fast::min(lamp, 1.0)) * (1.0 - (0.800000011920928955078125 * disc)));
    out.v_color = (sky * (1.0 - fast::min(moon + lamp, 1.0))) + glint;
    float3 param_21 = p + float3(0.0, 0.0, 0.300000011920928955078125);
    float3 param_22 = float3(0.0, 0.0, 1.0);
    out.v_color += ((probes(param_21, param_22, _301, u_probes, u_probesSmplr).xyz * 0.1500000059604644775390625) + (others * 0.4000000059604644775390625));
    out.v_color *= (1.0 + (3.0 * fast::max(ring.z, -0.25)));
    float3 param_23 = out.v_color;
    float3 param_24 = p;
    float3 param_25 = p;
    float3 param_26 = mist(param_23, param_24, _301, u_moon, u_moonSmplr, u_probes, u_probesSmplr);
    float param_27 = iso(param_25, _301).z * _301.u_tall.y;
    float param_28 = 0.819999992847442626953125;
    float3 _2754 = grade(param_26, param_27, param_28, _301);
    out.v_color = _2754;
    out.v_glow = smoothstep(0.300000011920928955078125, 0.89999997615814208984375, fast::max(moon * 0.60000002384185791015625, lamp)) * 0.14000000059604644775390625;
    size *= (0.819999992847442626953125 + (0.3400000035762786865234375 * fast::min(moon + lamp, 1.0)));
    float3 lean = fast::normalize(float3((-slope) * 4.5, 1.0));
    float spin = (-0.785399973392486572265625) + (0.800000011920928955078125 * sin((t * (0.25 + (0.5 * own))) + (own * 40.0)));
    float2 param_29 = float2(cos(spin), sin(spin));
    float3 side = float3(turned(param_29, _301), 0.0);
    float3 u = fast::normalize(side - (lean * dot(side, lean)));
    float3 v = cross(lean, u);
    float2 param_30 = u.xy;
    float2 us = unturned(param_30, _301);
    float2 param_31 = v.xy;
    float2 vs = unturned(param_31, _301);
    float2 across = float2(dot(us, float2(0.707099974155426025390625, -0.707099974155426025390625)), (dot(us, float2(0.707099974155426025390625)) * 0.5) + (u.z * 0.865999996662139892578125));
    float2 up = float2(dot(vs, float2(0.707099974155426025390625, -0.707099974155426025390625)), (dot(vs, float2(0.707099974155426025390625)) * 0.5) + (v.z * 0.865999996662139892578125));
    up.y = sqrt((up.y * up.y) + 0.0500000007450580596923828125);
    size *= (1.0 - _301.u_turn.z);
    float3 param_32 = p;
    float3 at = iso(param_32, _301);
    float3 _2892 = at;
    float2 _2894 = _2892.xy + ((((across * shape.x) + ((up * (shape.y - (size * 0.5))) * (size / in.style.y))) * _301.u_player.w) * (size / in.style.y));
    at.x = _2894.x;
    at.y = _2894.y;
    at.z -= (0.007000000216066837310791015625 * _301.u_span.z);
    float3 param_33 = at;
    out.gl_Position = to_clip(param_33, _301);
    out.gl_Position.z = (out.gl_Position.z + out.gl_Position.w) * 0.5;       // Adjust clip-space for Metal
    out.gl_Position.y = -(out.gl_Position.y);    // Invert Y-axis for Metal
    return out;
}

//@ floating.frag 8c9793aa3981767b
#include <metal_stdlib>
#include <simd/simd.h>

using namespace metal;

struct Uniforms
{
    float4 u_view;
    float4 u_light;
    float4 u_player;
    float4 u_mood;
    float4 u_cell;
    float4 u_grid;
    float4 u_fx;
    float4 u_lamp;
    float4 u_sky;
    float4 u_turn;
    float4 u_toward;
    float4 u_direct;
    float4 u_open;
    float4 u_wind;
    float4 u_snow;
    float4 u_window;
    float4 u_tall;
    float4 u_hole;
    float4 u_air;
    float4 u_tiles[2];
    float4 u_rings[32];
    float4 u_plants;
    float4 u_treads[64];
    float4 u_shade;
    float4 u_span;
};

struct main0_out
{
    float4 frag [[color(0)]];
};

struct main0_in
{
    float2 v_uv [[user(locn0)]];
    float3 v_color [[user(locn1)]];
    float v_glow [[user(locn2)]];
};

fragment main0_out main0(main0_in in [[stage_in]], texture2d<float> tex0 [[texture(0)]], sampler tex0Smplr [[sampler(0)]])
{
    main0_out out = {};
    bool loose = false;
    float ink = tex0.sample(tex0Smplr, in.v_uv).x;
    out.frag = float4(in.v_color * ink, in.v_glow * ink);
    return out;
}

//@ ui.vert fd8425fc4d0f4f30
#pragma clang diagnostic ignored "-Wmissing-prototypes"

#include <metal_stdlib>
#include <simd/simd.h>

using namespace metal;

// Implementation of the GLSL mod() function, which is slightly different than Metal fmod()
template<typename Tx, typename Ty>
inline Tx mod(Tx x, Ty y)
{
    return x - y * floor(x / y);
}

struct Uniforms
{
    float4 u_view;
    float4 u_light;
    float4 u_player;
    float4 u_mood;
    float4 u_cell;
    float4 u_grid;
    float4 u_fx;
    float4 u_lamp;
    float4 u_sky;
    float4 u_turn;
    float4 u_toward;
    float4 u_direct;
    float4 u_open;
    float4 u_wind;
    float4 u_snow;
    float4 u_window;
    float4 u_tall;
    float4 u_hole;
    float4 u_air;
    float4 u_tiles[2];
    float4 u_rings[32];
    float4 u_plants;
    float4 u_treads[64];
    float4 u_shade;
    float4 u_span;
};

struct main0_out
{
    float2 v_uv [[user(locn0)]];
    float3 v_color [[user(locn1)]];
    float v_shown [[user(locn2)]];
    float4 gl_Position [[position]];
};

struct main0_in
{
    float2 corner [[attribute(0)]];
    float3 pos [[attribute(1)]];
    float3 color [[attribute(2)]];
    float4 style [[attribute(3)]];
};

vertex main0_out main0(main0_in in [[stage_in]], constant Uniforms& _129 [[buffer(0)]], texture2d<float> tex0 [[texture(0)]], sampler tex0Smplr [[sampler(0)]])
{
    main0_out out = {};
    bool loose = false;
    float2 cell = fast::clamp(float2(in.corner.x + 0.5, 1.0 - in.corner.y), float2(0.015625, 0.009615384973585605621337890625), float2(0.984375, 0.990384638309478759765625));
    float ch = mod(in.style.x, 1024.0);
    out.v_uv = ((float2(mod(ch, 16.0), floor(ch / 16.0) - 2.0) + cell) / float2(int2(tex0.get_width(), tex0.get_height()))) * float2(32.0, 52.0);
    float2 shape = float2((in.corner.x * 32.0) / 52.0, in.corner.y) * in.style.y;
    out.v_shown = 1.0;
    out.v_color = in.color;
    float s = sin(in.style.z);
    float c = cos(in.style.z);
    out.gl_Position = float4((((in.pos.xy + (float2x2(float2(c, s), float2(-s, c)) * shape)) / _129.u_view.zw) * 2.0) - float2(1.0), in.pos.z, 1.0);
    out.gl_Position.z = (out.gl_Position.z + out.gl_Position.w) * 0.5;       // Adjust clip-space for Metal
    out.gl_Position.y = -(out.gl_Position.y);    // Invert Y-axis for Metal
    return out;
}

//@ ui.frag 601591d3d7eaccaf
#include <metal_stdlib>
#include <simd/simd.h>

using namespace metal;

struct Uniforms
{
    float4 u_view;
    float4 u_light;
    float4 u_player;
    float4 u_mood;
    float4 u_cell;
    float4 u_grid;
    float4 u_fx;
    float4 u_lamp;
    float4 u_sky;
    float4 u_turn;
    float4 u_toward;
    float4 u_direct;
    float4 u_open;
    float4 u_wind;
    float4 u_snow;
    float4 u_window;
    float4 u_tall;
    float4 u_hole;
    float4 u_air;
    float4 u_tiles[2];
    float4 u_rings[32];
    float4 u_plants;
    float4 u_treads[64];
    float4 u_shade;
    float4 u_span;
};

struct main0_out
{
    float4 frag [[color(0)]];
};

struct main0_in
{
    float2 v_uv [[user(locn0)]];
    float3 v_color [[user(locn1)]];
    float v_shown [[user(locn2)]];
};

fragment main0_out main0(main0_in in [[stage_in]], constant Uniforms& _35 [[buffer(0)]], texture2d<float> tex0 [[texture(0)]], sampler tex0Smplr [[sampler(0)]])
{
    main0_out out = {};
    bool loose = false;
    float ink = tex0.sample(tex0Smplr, in.v_uv).x;
    if (_35.u_grid.w > 4.5)
    {
        out.frag = (float4(in.v_color, 1.0) * ink) * in.v_shown;
        return out;
    }
    if (ink < 0.25)
    {
        discard_fragment();
    }
    float _75;
    if (_35.u_grid.z > 3.5)
    {
        _75 = 0.0;
    }
    else
    {
        float _84;
        if (_35.u_grid.w > 2.5)
        {
            _84 = ink * 0.60000002384185791015625;
        }
        else
        {
            _84 = ink;
        }
        _75 = _84;
    }
    out.frag = float4(in.v_color, _75);
    return out;
}

//@ maps.vert 99b03df70adb50c4
#include <metal_stdlib>
#include <simd/simd.h>

using namespace metal;

struct Uniforms
{
    float4 u_view;
    float4 u_light;
    float4 u_player;
    float4 u_mood;
    float4 u_cell;
    float4 u_grid;
    float4 u_fx;
    float4 u_lamp;
    float4 u_sky;
    float4 u_turn;
    float4 u_toward;
    float4 u_direct;
    float4 u_open;
    float4 u_wind;
    float4 u_snow;
    float4 u_window;
    float4 u_tall;
    float4 u_hole;
    float4 u_air;
    float4 u_tiles[2];
    float4 u_rings[32];
    float4 u_plants;
    float4 u_treads[64];
    float4 u_shade;
    float4 u_span;
};

struct main0_out
{
    float4 gl_Position [[position]];
};

struct main0_in
{
    float2 corner [[attribute(0)]];
};

vertex main0_out main0(main0_in in [[stage_in]], constant Uniforms& _24 [[buffer(0)]])
{
    main0_out out = {};
    bool loose = false;
    float2 at = _24.u_view.xy + (float2(in.corner.x + 0.5, in.corner.y) * _24.u_cell.xy);
    out.gl_Position = float4(((at / _24.u_view.zw) * 2.0) - float2(1.0), 0.0, 1.0);
    out.gl_Position.z = (out.gl_Position.z + out.gl_Position.w) * 0.5;       // Adjust clip-space for Metal
    out.gl_Position.y = -(out.gl_Position.y);    // Invert Y-axis for Metal
    return out;
}

//@ maps.frag e94749bc9c19492a
#pragma clang diagnostic ignored "-Wmissing-prototypes"

#include <metal_stdlib>
#include <simd/simd.h>

using namespace metal;

struct Uniforms
{
    float4 u_view;
    float4 u_light;
    float4 u_player;
    float4 u_mood;
    float4 u_cell;
    float4 u_grid;
    float4 u_fx;
    float4 u_lamp;
    float4 u_sky;
    float4 u_turn;
    float4 u_toward;
    float4 u_direct;
    float4 u_open;
    float4 u_wind;
    float4 u_snow;
    float4 u_window;
    float4 u_tall;
    float4 u_hole;
    float4 u_air;
    float4 u_tiles[2];
    float4 u_rings[32];
    float4 u_plants;
    float4 u_treads[64];
    float4 u_shade;
    float4 u_span;
};

struct main0_out
{
    float4 frag [[color(0)]];
};

static inline __attribute__((always_inline))
float4 texel(texture2d<float> s, sampler sSmplr, thread const int& i)
{
    return s.read(uint2(int2(i & 2047, i >> 11)), 0);
}

static inline __attribute__((always_inline))
float enter(texture2d<float> s, sampler sSmplr, thread const int& node, thread const float3& from, thread const float3& inv, thread const float& near, thread const float& far)
{
    int param = node;
    float3 lo = texel(s, sSmplr, param).xyz;
    int param_1 = node + 1;
    float3 hi = texel(s, sSmplr, param_1).xyz;
    bool3 back = inv < float3(0.0);
    float3 a = (select(lo, hi, back) - from) * inv;
    float3 b = (select(hi, lo, back) - from) * inv;
    float t0 = fast::max(fast::max(a.x, a.y), fast::max(a.z, near));
    float t1 = fast::min(fast::min(b.x, b.y), fast::min(b.z, far));
    return (t0 <= t1) ? t0 : 1000000015047466219876688855040.0;
}

static inline __attribute__((always_inline))
bool down(texture2d<float> s, sampler sSmplr, thread const int& nodes, thread int& at, thread uint& left, thread const float3& from, thread const float3& inv, thread const float& near, thread const float& far)
{
    int l = (2 * at) + 1;
    int param = nodes + (2 * l);
    float3 param_1 = from;
    float3 param_2 = inv;
    float param_3 = near;
    float param_4 = far;
    float tl = enter(s, sSmplr, param, param_1, param_2, param_3, param_4);
    int param_5 = (nodes + (2 * l)) + 2;
    float3 param_6 = from;
    float3 param_7 = inv;
    float param_8 = near;
    float param_9 = far;
    float tr = enter(s, sSmplr, param_5, param_6, param_7, param_8, param_9);
    bool a = tl < 1000000015047466219876688855040.0;
    bool b = tr < 1000000015047466219876688855040.0;
    if ((!a) && (!b))
    {
        return false;
    }
    bool _281;
    if (b)
    {
        _281 = (!a) || (tr < tl);
    }
    else
    {
        _281 = b;
    }
    at = l + int(_281);
    left = (left << uint(1)) | uint(a && b);
    return true;
}

static inline __attribute__((always_inline))
bool back(thread int& at, thread uint& left)
{
    if (left == 0u)
    {
        return false;
    }
    while ((left & 1u) == 0u)
    {
        at = (at - 1) / 2;
        left = left >> uint(1);
    }
    left ^= 1u;
    at = ((at - 1) ^ 1) + 1;
    return true;
}

static inline __attribute__((always_inline))
void tree(texture2d<float> s, sampler sSmplr, thread const int& nodes, thread const int& leaf, thread const int& tris, thread const int& count, thread const float3& from, thread const float3& dir, thread const float3& inv, thread const float& near, thread const bool& dull, thread float& far, thread bool& met, thread float3& colour)
{
    int at = 0;
    uint left = 0u;
    for (int n = 0; n < 4096; n++)
    {
        if (at >= leaf)
        {
            int first = (at - leaf) * 4;
            for (int k = first; k < min((first + 4), count); k++)
            {
                int param = tris + (3 * k);
                float4 a = texel(s, sSmplr, param);
                int param_1 = (tris + (3 * k)) + 1;
                float4 ab = texel(s, sSmplr, param_1);
                int param_2 = (tris + (3 * k)) + 2;
                float4 ac = texel(s, sSmplr, param_2);
                float3 p = cross(dir, ac.xyz);
                float over = 1.0 / dot(ab.xyz, p);
                float3 o = from - a.xyz;
                float u = dot(o, p) * over;
                float3 q = cross(o, ab.xyz);
                float v = dot(dir, q) * over;
                float d = dot(ac.xyz, q) * over;
                bool _397 = (u >= 0.0) && (v >= 0.0);
                bool _404;
                if (_397)
                {
                    _404 = (u + v) <= 1.0;
                }
                else
                {
                    _404 = _397;
                }
                bool _412 = (_404 && (d > near)) && (d < far);
                bool _424;
                if (_412)
                {
                    bool _422;
                    if (dull)
                    {
                        _422 = a.w < 0.0;
                    }
                    else
                    {
                        _422 = dull;
                    }
                    _424 = !_422;
                }
                else
                {
                    _424 = _412;
                }
                if (_424)
                {
                    far = d;
                    met = true;
                    colour = float3(a.w, ab.w, ac.w);
                }
            }
        }
        else
        {
            int param_3 = nodes;
            int param_4 = at;
            uint param_5 = left;
            float3 param_6 = from;
            float3 param_7 = inv;
            float param_8 = near;
            float param_9 = far;
            bool _452 = down(s, sSmplr, param_3, param_4, param_5, param_6, param_7, param_8, param_9);
            at = param_4;
            left = param_5;
            if (_452)
            {
                continue;
            }
        }
        int param_10 = at;
        uint param_11 = left;
        bool _462 = back(param_10, param_11);
        at = param_10;
        left = param_11;
        if (!_462)
        {
            return;
        }
    }
}

static inline __attribute__((always_inline))
void world(thread const int& mask, thread const float3& from, thread const float3& dir, thread const float3& inv, thread const float& near, thread float& far, thread bool& met, thread float3& colour, constant Uniforms& _481, texture2d<float> u_moving, sampler u_movingSmplr, texture2d<float> u_world, sampler u_worldSmplr)
{
    int4 top = int4(_481.u_rings[0]);
    bool _489 = top.w == 0;
    bool _507;
    if (!_489)
    {
        int param = top.x;
        float3 param_1 = from;
        float3 param_2 = inv;
        float param_3 = near;
        float param_4 = far;
        _507 = enter(u_moving, u_movingSmplr, param, param_1, param_2, param_3, param_4) == 1000000015047466219876688855040.0;
    }
    else
    {
        _507 = _489;
    }
    if (_507)
    {
        return;
    }
    int at = 0;
    uint left = 0u;
    for (int n = 0; n < 4096; n++)
    {
        if (at >= top.y)
        {
            int first = (at - top.y) * 4;
            for (int k = first; k < min((first + 4), top.w); k++)
            {
                int i = top.z + (3 * k);
                int param_5 = i;
                float4 a = texel(u_moving, u_movingSmplr, param_5);
                if ((int(a.w) & mask) == 0)
                {
                    continue;
                }
                int param_6 = i + 1;
                int base = int(texel(u_moving, u_movingSmplr, param_6).w) * 2048;
                int param_7 = i + 2;
                float4 c = texel(u_moving, u_movingSmplr, param_7);
                int nodes = base + int(c.x);
                int param_8 = nodes;
                float3 param_9 = from;
                float3 param_10 = inv;
                float param_11 = near;
                float param_12 = far;
                if (enter(u_world, u_worldSmplr, param_8, param_9, param_10, param_11, param_12) < 1000000015047466219876688855040.0)
                {
                    int param_13 = nodes;
                    int param_14 = int(c.y);
                    int param_15 = base + int(c.z);
                    int param_16 = int(c.w);
                    float3 param_17 = from;
                    float3 param_18 = dir;
                    float3 param_19 = inv;
                    float param_20 = near;
                    bool param_21 = false;
                    float param_22 = far;
                    bool param_23 = met;
                    float3 param_24 = colour;
                    tree(u_world, u_worldSmplr, param_13, param_14, param_15, param_16, param_17, param_18, param_19, param_20, param_21, param_22, param_23, param_24);
                    far = param_22;
                    met = param_23;
                    colour = param_24;
                }
            }
        }
        else
        {
            int param_25 = top.x;
            int param_26 = at;
            uint param_27 = left;
            float3 param_28 = from;
            float3 param_29 = inv;
            float param_30 = near;
            float param_31 = far;
            bool _654 = down(u_moving, u_movingSmplr, param_25, param_26, param_27, param_28, param_29, param_30, param_31);
            at = param_26;
            left = param_27;
            if (_654)
            {
                continue;
            }
        }
        int param_32 = at;
        uint param_33 = left;
        bool _664 = back(param_32, param_33);
        at = param_32;
        left = param_33;
        if (!_664)
        {
            return;
        }
    }
}

static inline __attribute__((always_inline))
float2 bytes(thread const float& x)
{
    int v = int(fast::clamp(x, 0.0, 1.0) * 65535.0);
    return float2(float(v >> 8), float(v & 255)) / float2(255.0);
}

static inline __attribute__((always_inline))
float2 dyed(thread const float3& colour)
{
    int3 c = int3((fast::clamp(colour, float3(0.0), float3(1.0)) * float3(31.0, 63.0, 31.0)) + float3(0.5));
    int n = ((c.x << 11) | (c.y << 5)) | c.z;
    return float2(float(n >> 8), float(n & 255)) / float2(255.0);
}

fragment main0_out main0(constant Uniforms& _481 [[buffer(0)]], texture2d<float> u_world [[texture(0)]], texture2d<float> u_moving [[texture(1)]], sampler u_worldSmplr [[sampler(0)]], sampler u_movingSmplr [[sampler(1)]], float4 gl_FragCoord [[position]])
{
    main0_out out = {};
    bool loose = false;
    int2 at = int2(gl_FragCoord.xy - _481.u_view.xy);
    float2 size = _481.u_cell.xy;
    float s = (((float(at.y) + 0.5) / size.y) * 2.0) - 1.0;
    float z = s * abs(s);
    float turn = ((float(at.x) + 0.5) / size.x) * 6.283185482025146484375;
    float3 dir = float3(float2(cos(turn), sin(turn)) * sqrt(1.0 - (z * z)), z);
    float3 inv = float3(1.0) / select(dir, float3(9.999999717180685365747194737196e-10), abs(dir) < float3(9.999999717180685365747194737196e-10));
    float3 from = _481.u_rings[2].xyz;
    float scale = _481.u_rings[3].x;
    bool _789 = z < 0.0;
    bool _795;
    if (_789)
    {
        _795 = _481.u_rings[3].w < 0.5;
    }
    else
    {
        _795 = _789;
    }
    float _796;
    if (_795)
    {
        _796 = fast::min(_481.u_rings[2].w, (from.z + 0.300000011920928955078125) / (-z));
    }
    else
    {
        _796 = _481.u_rings[2].w;
    }
    float far = _796;
    bool met = false;
    float3 colour = float3(0.0);
    if (_481.u_rings[3].z > 0.5)
    {
        int param = 16;
        float3 param_1 = from;
        float3 param_2 = dir;
        float3 param_3 = inv;
        float param_4 = 0.0500000007450580596923828125;
        float param_5 = far;
        bool param_6 = met;
        float3 param_7 = colour;
        world(param, param_1, param_2, param_3, param_4, param_5, param_6, param_7, _481, u_moving, u_movingSmplr, u_world, u_worldSmplr);
        far = param_5;
        met = param_6;
        colour = param_7;
        float4 _843;
        if (met)
        {
            float param_8 = far / scale;
            float3 param_9 = colour;
            _843 = float4(bytes(param_8), dyed(param_9));
        }
        else
        {
            _843 = float4(1.0);
        }
        out.frag = _843;
        return out;
    }
    float paper = far;
    int param_10 = 1;
    float3 param_11 = from;
    float3 param_12 = dir;
    float3 param_13 = inv;
    float param_14 = _481.u_rings[3].y;
    float param_15 = far;
    bool param_16 = met;
    float3 param_17 = colour;
    world(param_10, param_11, param_12, param_13, param_14, param_15, param_16, param_17, _481, u_moving, u_movingSmplr, u_world, u_worldSmplr);
    far = param_15;
    met = param_16;
    colour = param_17;
    int4 figures = int4(_481.u_rings[1]);
    bool _891 = figures.w > 0;
    bool _907;
    if (_891)
    {
        int param_18 = figures.x;
        float3 param_19 = from;
        float3 param_20 = inv;
        float param_21 = 0.699999988079071044921875;
        float param_22 = far;
        _907 = enter(u_moving, u_movingSmplr, param_18, param_19, param_20, param_21, param_22) < 1000000015047466219876688855040.0;
    }
    else
    {
        _907 = _891;
    }
    if (_907)
    {
        int param_23 = figures.x;
        int param_24 = figures.y;
        int param_25 = figures.z;
        int param_26 = figures.w;
        float3 param_27 = from;
        float3 param_28 = dir;
        float3 param_29 = inv;
        float param_30 = 0.699999988079071044921875;
        bool param_31 = false;
        float param_32 = far;
        bool param_33 = met;
        float3 param_34 = colour;
        tree(u_moving, u_movingSmplr, param_23, param_24, param_25, param_26, param_27, param_28, param_29, param_30, param_31, param_32, param_33, param_34);
        far = param_32;
        met = param_33;
        colour = param_34;
    }
    bool thin = false;
    int param_35 = 8;
    float3 param_36 = from;
    float3 param_37 = dir;
    float3 param_38 = inv;
    float param_39 = 0.0500000007450580596923828125;
    float param_40 = paper;
    bool param_41 = thin;
    float3 param_42 = colour;
    world(param_35, param_36, param_37, param_38, param_39, param_40, param_41, param_42, _481, u_moving, u_movingSmplr, u_world, u_worldSmplr);
    paper = param_40;
    thin = param_41;
    colour = param_42;
    float2 _960;
    if (met)
    {
        float param_43 = far / scale;
        _960 = bytes(param_43);
    }
    else
    {
        _960 = float2(1.0);
    }
    float2 _972;
    if (thin)
    {
        float param_44 = paper / scale;
        _972 = bytes(param_44);
    }
    else
    {
        _972 = float2(1.0);
    }
    out.frag = float4(_960, _972);
    return out;
}

//@ heights.vert 21c4481ef5ca55d0
#include <metal_stdlib>
#include <simd/simd.h>

using namespace metal;

struct Uniforms
{
    float4 u_view;
    float4 u_light;
    float4 u_player;
    float4 u_mood;
    float4 u_cell;
    float4 u_grid;
    float4 u_fx;
    float4 u_lamp;
    float4 u_sky;
    float4 u_turn;
    float4 u_toward;
    float4 u_direct;
    float4 u_open;
    float4 u_wind;
    float4 u_snow;
    float4 u_window;
    float4 u_tall;
    float4 u_hole;
    float4 u_air;
    float4 u_tiles[2];
    float4 u_rings[32];
    float4 u_plants;
    float4 u_treads[64];
    float4 u_shade;
    float4 u_span;
};

struct main0_out
{
    float4 gl_Position [[position]];
};

struct main0_in
{
    float2 corner [[attribute(0)]];
};

vertex main0_out main0(main0_in in [[stage_in]], constant Uniforms& _24 [[buffer(0)]])
{
    main0_out out = {};
    bool loose = false;
    float2 at = _24.u_view.xy + (float2(in.corner.x + 0.5, in.corner.y) * _24.u_cell.xy);
    out.gl_Position = float4(((at / _24.u_view.zw) * 2.0) - float2(1.0), 0.0, 1.0);
    out.gl_Position.z = (out.gl_Position.z + out.gl_Position.w) * 0.5;       // Adjust clip-space for Metal
    out.gl_Position.y = -(out.gl_Position.y);    // Invert Y-axis for Metal
    return out;
}

//@ heights.frag 4c45c66bd786cd7e
#pragma clang diagnostic ignored "-Wmissing-prototypes"

#include <metal_stdlib>
#include <simd/simd.h>

using namespace metal;

struct Uniforms
{
    float4 u_view;
    float4 u_light;
    float4 u_player;
    float4 u_mood;
    float4 u_cell;
    float4 u_grid;
    float4 u_fx;
    float4 u_lamp;
    float4 u_sky;
    float4 u_turn;
    float4 u_toward;
    float4 u_direct;
    float4 u_open;
    float4 u_wind;
    float4 u_snow;
    float4 u_window;
    float4 u_tall;
    float4 u_hole;
    float4 u_air;
    float4 u_tiles[2];
    float4 u_rings[32];
    float4 u_plants;
    float4 u_treads[64];
    float4 u_shade;
    float4 u_span;
};

struct main0_out
{
    float4 frag [[color(0)]];
};

static inline __attribute__((always_inline))
int2 wrapped(thread const int2& a, thread const int2& n)
{
    int2 m = abs(a) % n;
    bool _724 = a.x < 0;
    bool _730;
    if (_724)
    {
        _730 = m.x > 0;
    }
    else
    {
        _730 = _724;
    }
    int _731;
    if (_730)
    {
        _731 = n.x - m.x;
    }
    else
    {
        _731 = m.x;
    }
    bool _745 = a.y < 0;
    bool _751;
    if (_745)
    {
        _751 = m.y > 0;
    }
    else
    {
        _751 = _745;
    }
    int _752;
    if (_751)
    {
        _752 = n.y - m.y;
    }
    else
    {
        _752 = m.y;
    }
    return int2(_731, _752);
}

static inline __attribute__((always_inline))
float4 texel(texture2d<float> s, sampler sSmplr, thread const int& i)
{
    return s.read(uint2(int2(i & 2047, i >> 11)), 0);
}

static inline __attribute__((always_inline))
float enter(texture2d<float> s, sampler sSmplr, thread const int& node, thread const float3& from, thread const float3& inv, thread const float& near, thread const float& far)
{
    int param = node;
    float3 lo = texel(s, sSmplr, param).xyz;
    int param_1 = node + 1;
    float3 hi = texel(s, sSmplr, param_1).xyz;
    bool3 back = inv < float3(0.0);
    float3 a = (select(lo, hi, back) - from) * inv;
    float3 b = (select(hi, lo, back) - from) * inv;
    float t0 = fast::max(fast::max(a.x, a.y), fast::max(a.z, near));
    float t1 = fast::min(fast::min(b.x, b.y), fast::min(b.z, far));
    return (t0 <= t1) ? t0 : 1000000015047466219876688855040.0;
}

static inline __attribute__((always_inline))
bool down(texture2d<float> s, sampler sSmplr, thread const int& nodes, thread int& at, thread uint& left, thread const float3& from, thread const float3& inv, thread const float& near, thread const float& far)
{
    int l = (2 * at) + 1;
    int param = nodes + (2 * l);
    float3 param_1 = from;
    float3 param_2 = inv;
    float param_3 = near;
    float param_4 = far;
    float tl = enter(s, sSmplr, param, param_1, param_2, param_3, param_4);
    int param_5 = (nodes + (2 * l)) + 2;
    float3 param_6 = from;
    float3 param_7 = inv;
    float param_8 = near;
    float param_9 = far;
    float tr = enter(s, sSmplr, param_5, param_6, param_7, param_8, param_9);
    bool a = tl < 1000000015047466219876688855040.0;
    bool b = tr < 1000000015047466219876688855040.0;
    if ((!a) && (!b))
    {
        return false;
    }
    bool _287;
    if (b)
    {
        _287 = (!a) || (tr < tl);
    }
    else
    {
        _287 = b;
    }
    at = l + int(_287);
    left = (left << uint(1)) | uint(a && b);
    return true;
}

static inline __attribute__((always_inline))
bool back(thread int& at, thread uint& left)
{
    if (left == 0u)
    {
        return false;
    }
    while ((left & 1u) == 0u)
    {
        at = (at - 1) / 2;
        left = left >> uint(1);
    }
    left ^= 1u;
    at = ((at - 1) ^ 1) + 1;
    return true;
}

static inline __attribute__((always_inline))
void tree(texture2d<float> s, sampler sSmplr, thread const int& nodes, thread const int& leaf, thread const int& tris, thread const int& count, thread const float3& from, thread const float3& dir, thread const float3& inv, thread const float& near, thread const bool& dull, thread float& far, thread bool& met, thread float3& colour)
{
    int at = 0;
    uint left = 0u;
    for (int n = 0; n < 4096; n++)
    {
        if (at >= leaf)
        {
            int first = (at - leaf) * 4;
            for (int k = first; k < min((first + 4), count); k++)
            {
                int param = tris + (3 * k);
                float4 a = texel(s, sSmplr, param);
                int param_1 = (tris + (3 * k)) + 1;
                float4 ab = texel(s, sSmplr, param_1);
                int param_2 = (tris + (3 * k)) + 2;
                float4 ac = texel(s, sSmplr, param_2);
                float3 p = cross(dir, ac.xyz);
                float over = 1.0 / dot(ab.xyz, p);
                float3 o = from - a.xyz;
                float u = dot(o, p) * over;
                float3 q = cross(o, ab.xyz);
                float v = dot(dir, q) * over;
                float d = dot(ac.xyz, q) * over;
                bool _403 = (u >= 0.0) && (v >= 0.0);
                bool _410;
                if (_403)
                {
                    _410 = (u + v) <= 1.0;
                }
                else
                {
                    _410 = _403;
                }
                bool _418 = (_410 && (d > near)) && (d < far);
                bool _430;
                if (_418)
                {
                    bool _428;
                    if (dull)
                    {
                        _428 = a.w < 0.0;
                    }
                    else
                    {
                        _428 = dull;
                    }
                    _430 = !_428;
                }
                else
                {
                    _430 = _418;
                }
                if (_430)
                {
                    far = d;
                    met = true;
                    colour = float3(a.w, ab.w, ac.w);
                }
            }
        }
        else
        {
            int param_3 = nodes;
            int param_4 = at;
            uint param_5 = left;
            float3 param_6 = from;
            float3 param_7 = inv;
            float param_8 = near;
            float param_9 = far;
            bool _458 = down(s, sSmplr, param_3, param_4, param_5, param_6, param_7, param_8, param_9);
            at = param_4;
            left = param_5;
            if (_458)
            {
                continue;
            }
        }
        int param_10 = at;
        uint param_11 = left;
        bool _468 = back(param_10, param_11);
        at = param_10;
        left = param_11;
        if (!_468)
        {
            return;
        }
    }
}

static inline __attribute__((always_inline))
void world(thread const int& mask, thread const float3& from, thread const float3& dir, thread const float3& inv, thread const float& near, thread float& far, thread bool& met, thread float3& colour, constant Uniforms& _487, texture2d<float> u_moving, sampler u_movingSmplr, texture2d<float> u_world, sampler u_worldSmplr)
{
    int4 top = int4(_487.u_rings[0]);
    bool _495 = top.w == 0;
    bool _513;
    if (!_495)
    {
        int param = top.x;
        float3 param_1 = from;
        float3 param_2 = inv;
        float param_3 = near;
        float param_4 = far;
        _513 = enter(u_moving, u_movingSmplr, param, param_1, param_2, param_3, param_4) == 1000000015047466219876688855040.0;
    }
    else
    {
        _513 = _495;
    }
    if (_513)
    {
        return;
    }
    int at = 0;
    uint left = 0u;
    for (int n = 0; n < 4096; n++)
    {
        if (at >= top.y)
        {
            int first = (at - top.y) * 4;
            for (int k = first; k < min((first + 4), top.w); k++)
            {
                int i = top.z + (3 * k);
                int param_5 = i;
                float4 a = texel(u_moving, u_movingSmplr, param_5);
                if ((int(a.w) & mask) == 0)
                {
                    continue;
                }
                int param_6 = i + 1;
                int base = int(texel(u_moving, u_movingSmplr, param_6).w) * 2048;
                int param_7 = i + 2;
                float4 c = texel(u_moving, u_movingSmplr, param_7);
                int nodes = base + int(c.x);
                int param_8 = nodes;
                float3 param_9 = from;
                float3 param_10 = inv;
                float param_11 = near;
                float param_12 = far;
                if (enter(u_world, u_worldSmplr, param_8, param_9, param_10, param_11, param_12) < 1000000015047466219876688855040.0)
                {
                    int param_13 = nodes;
                    int param_14 = int(c.y);
                    int param_15 = base + int(c.z);
                    int param_16 = int(c.w);
                    float3 param_17 = from;
                    float3 param_18 = dir;
                    float3 param_19 = inv;
                    float param_20 = near;
                    bool param_21 = false;
                    float param_22 = far;
                    bool param_23 = met;
                    float3 param_24 = colour;
                    tree(u_world, u_worldSmplr, param_13, param_14, param_15, param_16, param_17, param_18, param_19, param_20, param_21, param_22, param_23, param_24);
                    far = param_22;
                    met = param_23;
                    colour = param_24;
                }
            }
        }
        else
        {
            int param_25 = top.x;
            int param_26 = at;
            uint param_27 = left;
            float3 param_28 = from;
            float3 param_29 = inv;
            float param_30 = near;
            float param_31 = far;
            bool _660 = down(u_moving, u_movingSmplr, param_25, param_26, param_27, param_28, param_29, param_30, param_31);
            at = param_26;
            left = param_27;
            if (_660)
            {
                continue;
            }
        }
        int param_32 = at;
        uint param_33 = left;
        bool _670 = back(param_32, param_33);
        at = param_32;
        left = param_33;
        if (!_670)
        {
            return;
        }
    }
}

static inline __attribute__((always_inline))
float2 bytes(thread const float& x)
{
    int v = int(fast::clamp(x, 0.0, 1.0) * 65535.0);
    return float2(float(v >> 8), float(v & 255)) / float2(255.0);
}

static inline __attribute__((always_inline))
float2 dyed(thread const float3& colour)
{
    int3 c = int3((fast::clamp(colour, float3(0.0), float3(1.0)) * float3(31.0, 63.0, 31.0)) + float3(0.5));
    int n = ((c.x << 11) | (c.y << 5)) | c.z;
    return float2(float(n >> 8), float(n & 255)) / float2(255.0);
}

fragment main0_out main0(constant Uniforms& _487 [[buffer(0)]], texture2d<float> u_world [[texture(0)]], texture2d<float> u_moving [[texture(1)]], sampler u_worldSmplr [[sampler(0)]], sampler u_movingSmplr [[sampler(1)]], float4 gl_FragCoord [[position]])
{
    main0_out out = {};
    bool loose = false;
    int2 first = int2(_487.u_rings[2].zw);
    int2 param = (int2(gl_FragCoord.xy) - int2(_487.u_rings[2].xy)) - first;
    int2 param_1 = int2(_487.u_rings[3].xy);
    int2 at = first + wrapped(param, param_1);
    float3 to = fast::normalize(_487.u_toward.xyz);
    float top = _487.u_rings[3].w;
    float3 from = float3((float2(at) + float2(0.5)) * _487.u_rings[3].z, _487.u_span.y) + ((to / float3(to.z)) * (top - _487.u_span.y));
    float3 dir = -to;
    float3 inv = float3(1.0) / select(dir, float3(9.999999717180685365747194737196e-10), abs(dir) < float3(9.999999717180685365747194737196e-10));
    float far = (top - _487.u_span.x) / to.z;
    bool met = false;
    float3 colour = float3(0.0);
    int mask = int(_487.u_rings[4].y);
    if (mask != 0)
    {
        int param_2 = mask;
        float3 param_3 = from;
        float3 param_4 = dir;
        float3 param_5 = inv;
        float param_6 = 0.0;
        float param_7 = far;
        bool param_8 = met;
        float3 param_9 = colour;
        world(param_2, param_3, param_4, param_5, param_6, param_7, param_8, param_9, _487, u_moving, u_movingSmplr, u_world, u_worldSmplr);
        far = param_7;
        met = param_8;
        colour = param_9;
    }
    int4 figures = int4(_487.u_rings[1]);
    bool _885 = _487.u_rings[4].z > 0.5;
    bool _900;
    if (_885)
    {
        int param_10 = figures.x;
        float3 param_11 = from;
        float3 param_12 = inv;
        float param_13 = 0.0;
        float param_14 = far;
        _900 = enter(u_moving, u_movingSmplr, param_10, param_11, param_12, param_13, param_14) < 1000000015047466219876688855040.0;
    }
    else
    {
        _900 = _885;
    }
    if (_900)
    {
        int param_15 = figures.x;
        int param_16 = figures.y;
        int param_17 = figures.z;
        int param_18 = figures.w;
        float3 param_19 = from;
        float3 param_20 = dir;
        float3 param_21 = inv;
        float param_22 = 0.0;
        bool param_23 = false;
        float param_24 = far;
        bool param_25 = met;
        float3 param_26 = colour;
        tree(u_moving, u_movingSmplr, param_15, param_16, param_17, param_18, param_19, param_20, param_21, param_22, param_23, param_24, param_25, param_26);
        far = param_24;
        met = param_25;
        colour = param_26;
    }
    float param_27 = ((top - (far * to.z)) - _487.u_span.x) / _487.u_rings[4].x;
    float2 low = bytes(param_27);
    if (_487.u_rings[4].w > 0.5)
    {
        float4 _957;
        if (met)
        {
            float3 param_28 = colour;
            _957 = float4(low, dyed(param_28));
        }
        else
        {
            _957 = float4(0.0);
        }
        out.frag = _957;
    }
    else
    {
        out.frag = float4(low, 0.0, 0.0);
    }
    return out;
}

//@ shine.vert b3c50a1f34146419
#include <metal_stdlib>
#include <simd/simd.h>

using namespace metal;

struct Uniforms
{
    float4 u_view;
    float4 u_light;
    float4 u_player;
    float4 u_mood;
    float4 u_cell;
    float4 u_grid;
    float4 u_fx;
    float4 u_lamp;
    float4 u_sky;
    float4 u_turn;
    float4 u_toward;
    float4 u_direct;
    float4 u_open;
    float4 u_wind;
    float4 u_snow;
    float4 u_window;
    float4 u_tall;
    float4 u_hole;
    float4 u_air;
    float4 u_tiles[2];
    float4 u_rings[32];
    float4 u_plants;
    float4 u_treads[64];
    float4 u_shade;
    float4 u_span;
};

struct main0_out
{
    float4 gl_Position [[position]];
};

struct main0_in
{
    float2 corner [[attribute(0)]];
};

vertex main0_out main0(main0_in in [[stage_in]], constant Uniforms& _24 [[buffer(0)]])
{
    main0_out out = {};
    bool loose = false;
    float2 at = _24.u_view.xy + (float2(in.corner.x + 0.5, in.corner.y) * _24.u_cell.xy);
    out.gl_Position = float4(((at / _24.u_view.zw) * 2.0) - float2(1.0), 0.0, 1.0);
    out.gl_Position.z = (out.gl_Position.z + out.gl_Position.w) * 0.5;       // Adjust clip-space for Metal
    out.gl_Position.y = -(out.gl_Position.y);    // Invert Y-axis for Metal
    return out;
}

//@ shine.frag 015362a8f1668b39
#pragma clang diagnostic ignored "-Wmissing-prototypes"

#include <metal_stdlib>
#include <simd/simd.h>

using namespace metal;

struct Uniforms
{
    float4 u_view;
    float4 u_light;
    float4 u_player;
    float4 u_mood;
    float4 u_cell;
    float4 u_grid;
    float4 u_fx;
    float4 u_lamp;
    float4 u_sky;
    float4 u_turn;
    float4 u_toward;
    float4 u_direct;
    float4 u_open;
    float4 u_wind;
    float4 u_snow;
    float4 u_window;
    float4 u_tall;
    float4 u_hole;
    float4 u_air;
    float4 u_tiles[2];
    float4 u_rings[32];
    float4 u_plants;
    float4 u_treads[64];
    float4 u_shade;
    float4 u_span;
};

struct main0_out
{
    float4 frag [[color(0)]];
};

static inline __attribute__((always_inline))
int3 standing(thread int2& origin, constant Uniforms& _469, thread float4& gl_FragCoord)
{
    int2 at = int2(gl_FragCoord.xy - _469.u_view.xy);
    int side = int(_469.u_rings[5].x);
    int2 block = at / int2(side);
    origin = int2(_469.u_view.xy) + (block * int2(side));
    return int3(at - (block * int2(side)), block.x + (block.y * int(_469.u_rings[5].z)));
}

static inline __attribute__((always_inline))
int2 wrapped(thread const int2& a, thread const int2& n)
{
    int2 m = abs(a) % n;
    bool _668 = a.x < 0;
    bool _674;
    if (_668)
    {
        _674 = m.x > 0;
    }
    else
    {
        _674 = _668;
    }
    int _675;
    if (_674)
    {
        _675 = n.x - m.x;
    }
    else
    {
        _675 = m.x;
    }
    bool _689 = a.y < 0;
    bool _695;
    if (_689)
    {
        _695 = m.y > 0;
    }
    else
    {
        _695 = _689;
    }
    int _696;
    if (_695)
    {
        _696 = n.y - m.y;
    }
    else
    {
        _696 = m.y;
    }
    return int2(_675, _696);
}

static inline __attribute__((always_inline))
int2 ray_at(thread const int2& slot, thread const int& k, thread const int& i, constant Uniforms& _469)
{
    int base = (_469.u_rings[6].y > 0.5) ? 288 : 0;
    return int2(((slot.x * 16) + i) * 3, (base + (slot.y * int(_469.u_rings[5].y))) + k);
}

static inline __attribute__((always_inline))
float4 texel(texture2d<float> s, sampler sSmplr, thread const int& i)
{
    return s.read(uint2(int2(i & 2047, i >> 11)), 0);
}

static inline __attribute__((always_inline))
float enter(texture2d<float> s, sampler sSmplr, thread const int& node, thread const float3& from, thread const float3& inv, thread const float& near, thread const float& far)
{
    int param = node;
    float3 lo = texel(s, sSmplr, param).xyz;
    int param_1 = node + 1;
    float3 hi = texel(s, sSmplr, param_1).xyz;
    bool3 back = inv < float3(0.0);
    float3 a = (select(lo, hi, back) - from) * inv;
    float3 b = (select(hi, lo, back) - from) * inv;
    float t0 = fast::max(fast::max(a.x, a.y), fast::max(a.z, near));
    float t1 = fast::min(fast::min(b.x, b.y), fast::min(b.z, far));
    return (t0 <= t1) ? t0 : 1000000015047466219876688855040.0;
}

static inline __attribute__((always_inline))
bool down(texture2d<float> s, sampler sSmplr, thread const int& nodes, thread int& at, thread uint& left, thread const float3& from, thread const float3& inv, thread const float& near, thread const float& far)
{
    int l = (2 * at) + 1;
    int param = nodes + (2 * l);
    float3 param_1 = from;
    float3 param_2 = inv;
    float param_3 = near;
    float param_4 = far;
    float tl = enter(s, sSmplr, param, param_1, param_2, param_3, param_4);
    int param_5 = (nodes + (2 * l)) + 2;
    float3 param_6 = from;
    float3 param_7 = inv;
    float param_8 = near;
    float param_9 = far;
    float tr = enter(s, sSmplr, param_5, param_6, param_7, param_8, param_9);
    bool a = tl < 1000000015047466219876688855040.0;
    bool b = tr < 1000000015047466219876688855040.0;
    if ((!a) && (!b))
    {
        return false;
    }
    bool _268;
    if (b)
    {
        _268 = (!a) || (tr < tl);
    }
    else
    {
        _268 = b;
    }
    at = l + int(_268);
    left = (left << uint(1)) | uint(a && b);
    return true;
}

static inline __attribute__((always_inline))
bool back(thread int& at, thread uint& left)
{
    if (left == 0u)
    {
        return false;
    }
    while ((left & 1u) == 0u)
    {
        at = (at - 1) / 2;
        left = left >> uint(1);
    }
    left ^= 1u;
    at = ((at - 1) ^ 1) + 1;
    return true;
}

static inline __attribute__((always_inline))
void tree(texture2d<float> s, sampler sSmplr, thread const int& nodes, thread const int& leaf, thread const int& tris, thread const int& count, thread const float3& from, thread const float3& dir, thread const float3& inv, thread const float& near, thread const bool& dull, thread float& far, thread bool& met, thread float3& colour)
{
    int at = 0;
    uint left = 0u;
    for (int n = 0; n < 4096; n++)
    {
        if (at >= leaf)
        {
            int first = (at - leaf) * 4;
            for (int k = first; k < min((first + 4), count); k++)
            {
                int param = tris + (3 * k);
                float4 a = texel(s, sSmplr, param);
                int param_1 = (tris + (3 * k)) + 1;
                float4 ab = texel(s, sSmplr, param_1);
                int param_2 = (tris + (3 * k)) + 2;
                float4 ac = texel(s, sSmplr, param_2);
                float3 p = cross(dir, ac.xyz);
                float over = 1.0 / dot(ab.xyz, p);
                float3 o = from - a.xyz;
                float u = dot(o, p) * over;
                float3 q = cross(o, ab.xyz);
                float v = dot(dir, q) * over;
                float d = dot(ac.xyz, q) * over;
                bool _385 = (u >= 0.0) && (v >= 0.0);
                bool _392;
                if (_385)
                {
                    _392 = (u + v) <= 1.0;
                }
                else
                {
                    _392 = _385;
                }
                bool _400 = (_392 && (d > near)) && (d < far);
                bool _412;
                if (_400)
                {
                    bool _410;
                    if (dull)
                    {
                        _410 = a.w < 0.0;
                    }
                    else
                    {
                        _410 = dull;
                    }
                    _412 = !_410;
                }
                else
                {
                    _412 = _400;
                }
                if (_412)
                {
                    far = d;
                    met = true;
                    colour = float3(a.w, ab.w, ac.w);
                }
            }
        }
        else
        {
            int param_3 = nodes;
            int param_4 = at;
            uint param_5 = left;
            float3 param_6 = from;
            float3 param_7 = inv;
            float param_8 = near;
            float param_9 = far;
            bool _440 = down(s, sSmplr, param_3, param_4, param_5, param_6, param_7, param_8, param_9);
            at = param_4;
            left = param_5;
            if (_440)
            {
                continue;
            }
        }
        int param_10 = at;
        uint param_11 = left;
        bool _450 = back(param_10, param_11);
        at = param_10;
        left = param_11;
        if (!_450)
        {
            return;
        }
    }
}

static inline __attribute__((always_inline))
void world(thread const int& mask, thread const float3& from, thread const float3& dir, thread const float3& inv, thread const float& near, thread float& far, thread bool& met, thread float3& colour, constant Uniforms& _469, texture2d<float> u_moving, sampler u_movingSmplr, texture2d<float> u_world, sampler u_worldSmplr)
{
    int4 top = int4(_469.u_rings[0]);
    bool _477 = top.w == 0;
    bool _495;
    if (!_477)
    {
        int param = top.x;
        float3 param_1 = from;
        float3 param_2 = inv;
        float param_3 = near;
        float param_4 = far;
        _495 = enter(u_moving, u_movingSmplr, param, param_1, param_2, param_3, param_4) == 1000000015047466219876688855040.0;
    }
    else
    {
        _495 = _477;
    }
    if (_495)
    {
        return;
    }
    int at = 0;
    uint left = 0u;
    for (int n = 0; n < 4096; n++)
    {
        if (at >= top.y)
        {
            int first = (at - top.y) * 4;
            for (int k = first; k < min((first + 4), top.w); k++)
            {
                int i = top.z + (3 * k);
                int param_5 = i;
                float4 a = texel(u_moving, u_movingSmplr, param_5);
                if ((int(a.w) & mask) == 0)
                {
                    continue;
                }
                int param_6 = i + 1;
                int base = int(texel(u_moving, u_movingSmplr, param_6).w) * 2048;
                int param_7 = i + 2;
                float4 c = texel(u_moving, u_movingSmplr, param_7);
                int nodes = base + int(c.x);
                int param_8 = nodes;
                float3 param_9 = from;
                float3 param_10 = inv;
                float param_11 = near;
                float param_12 = far;
                if (enter(u_world, u_worldSmplr, param_8, param_9, param_10, param_11, param_12) < 1000000015047466219876688855040.0)
                {
                    int param_13 = nodes;
                    int param_14 = int(c.y);
                    int param_15 = base + int(c.z);
                    int param_16 = int(c.w);
                    float3 param_17 = from;
                    float3 param_18 = dir;
                    float3 param_19 = inv;
                    float param_20 = near;
                    bool param_21 = false;
                    float param_22 = far;
                    bool param_23 = met;
                    float3 param_24 = colour;
                    tree(u_world, u_worldSmplr, param_13, param_14, param_15, param_16, param_17, param_18, param_19, param_20, param_21, param_22, param_23, param_24);
                    far = param_22;
                    met = param_23;
                    colour = param_24;
                }
            }
        }
        else
        {
            int param_25 = top.x;
            int param_26 = at;
            uint param_27 = left;
            float3 param_28 = from;
            float3 param_29 = inv;
            float param_30 = near;
            float param_31 = far;
            bool _642 = down(u_moving, u_movingSmplr, param_25, param_26, param_27, param_28, param_29, param_30, param_31);
            at = param_26;
            left = param_27;
            if (_642)
            {
                continue;
            }
        }
        int param_32 = at;
        uint param_33 = left;
        bool _652 = back(param_32, param_33);
        at = param_32;
        left = param_33;
        if (!_652)
        {
            return;
        }
    }
}

fragment main0_out main0(constant Uniforms& _469 [[buffer(0)]], texture2d<float> u_world [[texture(0)]], texture2d<float> u_moving [[texture(1)]], texture2d<float> u_previous [[texture(2)]], texture2d<float> u_hits [[texture(3)]], sampler u_worldSmplr [[sampler(0)]], sampler u_movingSmplr [[sampler(1)]], sampler u_previousSmplr [[sampler(2)]], sampler u_hitsSmplr [[sampler(3)]], float4 gl_FragCoord [[position]])
{
    main0_out out = {};
    bool loose = false;
    int2 param;
    int3 _794 = standing(param, _469, gl_FragCoord);
    int2 origin = param;
    int3 probe = _794;
    int side = int(_469.u_rings[5].x);
    int2 param_1 = probe.xy - int2(_469.u_rings[4].xy);
    int2 param_2 = int2(side);
    int2 cell = int2(_469.u_rings[4].xy) + wrapped(param_1, param_2);
    int2 tile = int2(floor(float2(cell) / float2(_469.u_rings[2].x))) - int2(_469.u_rings[1].yz);
    int across = int(_469.u_rings[1].w);
    float ease = _469.u_rings[2].w;
    int2 param_3 = probe.xy;
    int param_4 = probe.z;
    int param_5 = 2;
    bool born = (u_hits.read(uint2((ray_at(param_3, param_4, param_5, _469) + int2(1, 0))), 0).w == _469.u_rings[4].w) || (ease >= 1.0);
    out.frag = u_previous.read(uint2(int2(gl_FragCoord.xy)), 0);
    bool _874 = any(tile < int2(0));
    bool _883;
    if (!_874)
    {
        _883 = any(tile >= int2(across));
    }
    else
    {
        _883 = _874;
    }
    if (_883)
    {
        return out;
    }
    int param_6 = (int(_469.u_rings[1].x) + (tile.y * across)) + tile.x;
    int4 list = int4(texel(u_moving, u_movingSmplr, param_6));
    bool _903 = !born;
    bool _927;
    if (_903)
    {
        bool _908 = list.z == 0;
        bool _926;
        if (!_908)
        {
            _926 = (((probe.x + probe.y) + int(_469.u_rings[4].w)) % int(_469.u_rings[2].z)) != 0;
        }
        else
        {
            _926 = _908;
        }
        _927 = _926;
    }
    else
    {
        _927 = _903;
    }
    if (_927)
    {
        return out;
    }
    float _935;
    if (_469.u_rings[6].y > 0.5)
    {
        _935 = _469.u_shade.w;
    }
    else
    {
        _935 = _469.u_shade.z;
    }
    float floor_ = _935;
    float3 p = float3((float2(cell) + float2(0.5)) * _469.u_rings[5].w, floor_ + ((float(probe.z) + 0.5) * _469.u_rings[2].y));
    float3 sum = float3(0.0);
    float3 colour = float3(0.0);
    for (int i = 0; i < min(list.y, 64); i++)
    {
        int param_7 = list.x + (2 * i);
        float4 a = texel(u_moving, u_movingSmplr, param_7);
        int param_8 = (list.x + (2 * i)) + 1;
        float4 b = texel(u_moving, u_movingSmplr, param_8);
        float3 to = a.xyz - p;
        float d2 = dot(to, to);
        float reach2 = b.w * b.w;
        if (d2 >= reach2)
        {
            continue;
        }
        float d = sqrt(d2);
        if (d > 0.100000001490116119384765625)
        {
            float3 dir = to / float3(d);
            float3 inv = float3(1.0) / select(dir, float3(9.999999717180685365747194737196e-10), abs(dir) < float3(9.999999717180685365747194737196e-10));
            float far = d - 0.100000001490116119384765625;
            bool met = false;
            int param_9 = 32;
            float3 param_10 = p;
            float3 param_11 = dir;
            float3 param_12 = inv;
            float param_13 = 0.0;
            float param_14 = far;
            bool param_15 = met;
            float3 param_16 = colour;
            world(param_9, param_10, param_11, param_12, param_13, param_14, param_15, param_16, _469, u_moving, u_movingSmplr, u_world, u_worldSmplr);
            far = param_14;
            met = param_15;
            colour = param_16;
            int4 figures = int4(_469.u_rings[3]);
            bool _1068 = !met;
            bool _1074;
            if (_1068)
            {
                _1074 = figures.w > 0;
            }
            else
            {
                _1074 = _1068;
            }
            bool _1090;
            if (_1074)
            {
                int param_17 = figures.x;
                float3 param_18 = p;
                float3 param_19 = inv;
                float param_20 = 0.3499999940395355224609375;
                float param_21 = far;
                _1090 = enter(u_moving, u_movingSmplr, param_17, param_18, param_19, param_20, param_21) < 1000000015047466219876688855040.0;
            }
            else
            {
                _1090 = _1074;
            }
            if (_1090)
            {
                int param_22 = figures.x;
                int param_23 = figures.y;
                int param_24 = figures.z;
                int param_25 = figures.w;
                float3 param_26 = p;
                float3 param_27 = dir;
                float3 param_28 = inv;
                float param_29 = 0.3499999940395355224609375;
                bool param_30 = true;
                float param_31 = far;
                bool param_32 = met;
                float3 param_33 = colour;
                tree(u_moving, u_movingSmplr, param_22, param_23, param_24, param_25, param_26, param_27, param_28, param_29, param_30, param_31, param_32, param_33);
                far = param_31;
                met = param_32;
                colour = param_33;
            }
            if (met)
            {
                continue;
            }
        }
        float fade = 1.0 - ((d2 / reach2) * (d2 / reach2));
        sum += (b.xyz * (((a.w / (d2 + a.w)) * fade) * fade));
    }
    float3 _1155;
    if (born)
    {
        _1155 = sum;
    }
    else
    {
        _1155 = mix(out.frag.xyz, sum, float3(ease));
    }
    out.frag = float4(_1155, 0.0);
    return out;
}

//@ turned.vert 4e145944fe1974da
#include <metal_stdlib>
#include <simd/simd.h>

using namespace metal;

struct Uniforms
{
    float4 u_view;
    float4 u_light;
    float4 u_player;
    float4 u_mood;
    float4 u_cell;
    float4 u_grid;
    float4 u_fx;
    float4 u_lamp;
    float4 u_sky;
    float4 u_turn;
    float4 u_toward;
    float4 u_direct;
    float4 u_open;
    float4 u_wind;
    float4 u_snow;
    float4 u_window;
    float4 u_tall;
    float4 u_hole;
    float4 u_air;
    float4 u_tiles[2];
    float4 u_rings[32];
    float4 u_plants;
    float4 u_treads[64];
    float4 u_shade;
    float4 u_span;
};

struct main0_out
{
    float4 gl_Position [[position]];
};

struct main0_in
{
    float2 corner [[attribute(0)]];
};

vertex main0_out main0(main0_in in [[stage_in]], constant Uniforms& _24 [[buffer(0)]])
{
    main0_out out = {};
    bool loose = false;
    float2 at = _24.u_view.xy + (float2(in.corner.x + 0.5, in.corner.y) * _24.u_cell.xy);
    out.gl_Position = float4(((at / _24.u_view.zw) * 2.0) - float2(1.0), 0.0, 1.0);
    out.gl_Position.z = (out.gl_Position.z + out.gl_Position.w) * 0.5;       // Adjust clip-space for Metal
    out.gl_Position.y = -(out.gl_Position.y);    // Invert Y-axis for Metal
    return out;
}

//@ turned.frag 6030c59c0f6b2a0d
#include <metal_stdlib>
#include <simd/simd.h>

using namespace metal;

struct Uniforms
{
    float4 u_view;
    float4 u_light;
    float4 u_player;
    float4 u_mood;
    float4 u_cell;
    float4 u_grid;
    float4 u_fx;
    float4 u_lamp;
    float4 u_sky;
    float4 u_turn;
    float4 u_toward;
    float4 u_direct;
    float4 u_open;
    float4 u_wind;
    float4 u_snow;
    float4 u_window;
    float4 u_tall;
    float4 u_hole;
    float4 u_air;
    float4 u_tiles[2];
    float4 u_rings[32];
    float4 u_plants;
    float4 u_treads[64];
    float4 u_shade;
    float4 u_span;
};

struct main0_out
{
    float4 frag [[color(0)]];
};

fragment main0_out main0(texture2d<float> u_previous [[texture(0)]], sampler u_previousSmplr [[sampler(0)]], float4 gl_FragCoord [[position]])
{
    main0_out out = {};
    bool loose = false;
    out.frag = u_previous.read(uint2(int2(gl_FragCoord.xy)), 0);
    return out;
}

//@ mist.vert c4d8d04365f0c6ed
#include <metal_stdlib>
#include <simd/simd.h>

using namespace metal;

struct Uniforms
{
    float4 u_view;
    float4 u_light;
    float4 u_player;
    float4 u_mood;
    float4 u_cell;
    float4 u_grid;
    float4 u_fx;
    float4 u_lamp;
    float4 u_sky;
    float4 u_turn;
    float4 u_toward;
    float4 u_direct;
    float4 u_open;
    float4 u_wind;
    float4 u_snow;
    float4 u_window;
    float4 u_tall;
    float4 u_hole;
    float4 u_air;
    float4 u_tiles[2];
    float4 u_rings[32];
    float4 u_plants;
    float4 u_treads[64];
    float4 u_shade;
    float4 u_span;
};

struct main0_out
{
    float4 gl_Position [[position]];
};

struct main0_in
{
    float2 corner [[attribute(0)]];
};

vertex main0_out main0(main0_in in [[stage_in]], constant Uniforms& _24 [[buffer(0)]])
{
    main0_out out = {};
    bool loose = false;
    float2 at = _24.u_view.xy + (float2(in.corner.x + 0.5, in.corner.y) * _24.u_cell.xy);
    out.gl_Position = float4(((at / _24.u_view.zw) * 2.0) - float2(1.0), 0.0, 1.0);
    out.gl_Position.z = (out.gl_Position.z + out.gl_Position.w) * 0.5;       // Adjust clip-space for Metal
    out.gl_Position.y = -(out.gl_Position.y);    // Invert Y-axis for Metal
    return out;
}

//@ mist.frag 16eca68f581dfd24
#pragma clang diagnostic ignored "-Wmissing-prototypes"

#include <metal_stdlib>
#include <simd/simd.h>

using namespace metal;

// Implementation of the GLSL mod() function, which is slightly different than Metal fmod()
template<typename Tx, typename Ty>
inline Tx mod(Tx x, Ty y)
{
    return x - y * floor(x / y);
}

struct Uniforms
{
    float4 u_view;
    float4 u_light;
    float4 u_player;
    float4 u_mood;
    float4 u_cell;
    float4 u_grid;
    float4 u_fx;
    float4 u_lamp;
    float4 u_sky;
    float4 u_turn;
    float4 u_toward;
    float4 u_direct;
    float4 u_open;
    float4 u_wind;
    float4 u_snow;
    float4 u_window;
    float4 u_tall;
    float4 u_hole;
    float4 u_air;
    float4 u_tiles[2];
    float4 u_rings[32];
    float4 u_plants;
    float4 u_treads[64];
    float4 u_shade;
    float4 u_span;
};

struct main0_out
{
    float4 frag [[color(0)]];
};

static inline __attribute__((always_inline))
int2 wrapped(thread const int2& a, thread const int2& n)
{
    int2 m = abs(a) % n;
    bool _229 = a.x < 0;
    bool _235;
    if (_229)
    {
        _235 = m.x > 0;
    }
    else
    {
        _235 = _229;
    }
    int _236;
    if (_235)
    {
        _236 = n.x - m.x;
    }
    else
    {
        _236 = m.x;
    }
    bool _250 = a.y < 0;
    bool _256;
    if (_250)
    {
        _256 = m.y > 0;
    }
    else
    {
        _256 = _250;
    }
    int _257;
    if (_256)
    {
        _257 = n.y - m.y;
    }
    else
    {
        _257 = m.y;
    }
    return int2(_236, _257);
}

static inline __attribute__((always_inline))
float2 map_size(constant Uniforms& _96)
{
    return float2(256.0, 64.0) * ((_96.u_shade.x > 0.5) ? 2.0 : 1.0);
}

static inline __attribute__((always_inline))
float2 toward_at(thread const float3& dir, constant Uniforms& _96)
{
    return (float2(precise::atan2(dir.y, dir.x) / 6.283185482025146484375, 0.5 + ((0.5 * sign(dir.z)) * sqrt(abs(dir.z)))) * map_size(_96)) - float2(0.5);
}

static inline __attribute__((always_inline))
int2 block(thread const int& map, constant Uniforms& _96, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    int across = int2(u_lantern.get_width(), u_lantern.get_height()).x / 512;
    return int2((map % across) * 512, int(_96.u_air.z) + ((map / across) * 288));
}

static inline __attribute__((always_inline))
float4 map_at(thread const float2& at, thread const int& map, thread const int& panes, constant Uniforms& _96, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float2 size = map_size(_96);
    int2 p = int2(int(mod(at.x, size.x)), int(fast::clamp(at.y, 0.0, size.y - 1.0)));
    int param = map;
    return u_lantern.read(uint2(((block(param, _96, u_lantern, u_lanternSmplr) + p) + int2(0, panes * 128))), 0);
}

static inline __attribute__((always_inline))
float sixteen(thread const float2& rg)
{
    return ((rg.x * 65280.0) + (rg.y * 255.0)) / 65535.0;
}

static inline __attribute__((always_inline))
float seen_once(thread const float3& dir, thread const float& d, thread const int& map, thread const float& far, constant Uniforms& _96, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float3 param = dir;
    float2 param_1 = floor(toward_at(param, _96) + float2(0.5));
    int param_2 = map;
    int param_3 = 0;
    float4 t = map_at(param_1, param_2, param_3, _96, u_lantern, u_lanternSmplr);
    float2 param_4 = t.xy;
    float blocker = sixteen(param_4) * far;
    float2 param_5 = t.zw;
    float paper = sixteen(param_5);
    bool _299 = paper < 1.0;
    bool _309;
    if (_299)
    {
        _309 = d > ((paper * far) + 0.0500000007450580596923828125);
    }
    else
    {
        _309 = _299;
    }
    float through = _309 ? 0.4000000059604644775390625 : 1.0;
    return (1.0 - fast::clamp(((d - blocker) - 0.0500000007450580596923828125) / 0.25, 0.0, 1.0)) * through;
}

static inline __attribute__((always_inline))
int2 moon_size(constant Uniforms& _96, texture2d<float> u_moon, sampler u_moonSmplr)
{
    return int2(u_moon.get_width(), u_moon.get_height()) / int2(1, (_96.u_snow.z > 0.5) ? 2 : 1);
}

static inline __attribute__((always_inline))
bool mapped(thread const float2& p, thread int2& from, constant Uniforms& _96, texture2d<float> u_moon, sampler u_moonSmplr)
{
    from = int2(floor(p / float2(0.125))) - int2(_96.u_window.xy);
    bool _339 = all(from >= int2(0));
    bool _346;
    if (_339)
    {
        _346 = all(from < moon_size(_96, u_moon, u_moonSmplr));
    }
    else
    {
        _346 = _339;
    }
    return _346;
}

static inline __attribute__((always_inline))
int2 held(thread const int2& from, constant Uniforms& _96, texture2d<float> u_moon, sampler u_moonSmplr)
{
    return (from + int2(_96.u_window.zw)) % moon_size(_96, u_moon, u_moonSmplr);
}

static inline __attribute__((always_inline))
float damp_at(thread const float2& p, constant Uniforms& _96, texture2d<float> u_moon, sampler u_moonSmplr)
{
    float2 param = p;
    int2 param_1;
    bool _353 = mapped(param, param_1, _96, u_moon, u_moonSmplr);
    int2 from = param_1;
    float _355;
    if (_353)
    {
        int2 param_2 = from;
        _355 = u_moon.read(uint2(held(param_2, _96, u_moon, u_moonSmplr)), 0).w;
    }
    else
    {
        _355 = 0.0;
    }
    return _355;
}

fragment main0_out main0(constant Uniforms& _96 [[buffer(0)]], texture2d<float> u_lantern [[texture(0)]], texture2d<float> u_moon [[texture(1)]], texture2d<float> u_previous [[texture(2)]], sampler u_lanternSmplr [[sampler(0)]], sampler u_moonSmplr [[sampler(1)]], sampler u_previousSmplr [[sampler(2)]], float4 gl_FragCoord [[position]])
{
    main0_out out = {};
    bool loose = false;
    int2 slot = int2(gl_FragCoord.xy);
    int2 first = int2(_96.u_rings[3].xy);
    int2 param = slot - first;
    int2 param_1 = int2(88);
    int2 cell = first + wrapped(param, param_1);
    float2 ground = (float2(cell) + float2(0.5)) * 0.300000011920928955078125;
    float2 slant = _96.u_rings[3].zw;
    float3 from = _96.u_rings[2].xyz;
    float radius = _96.u_rings[2].w;
    float rise = 0.25;
    float sum = 0.0;
    float4 kept = float4(0.0);
    for (int k = 7; k >= 0; k--)
    {
        float z = (float(k) + 0.5) * rise;
        float2 p = ground - (slant * z);
        float2 off = p - from.xy;
        if (dot(off, off) < (radius * radius))
        {
            float3 to = float3(p, z + _96.u_span.w) - from;
            float d = fast::max(length(to), 0.00999999977648258209228515625);
            float3 param_2 = to / float3(d);
            float param_3 = d;
            int param_4 = 0;
            float param_5 = 16.0;
            float lit = powr(fast::max(1.0 - (d / radius), 0.0), 1.7000000476837158203125) * seen_once(param_2, param_3, param_4, param_5, _96, u_lantern, u_lanternSmplr);
            float2 param_6 = p;
            sum += ((((lit * (1.0 - (z / 2.0))) * (1.0 + (1.39999997615814208984375 * damp_at(param_6, _96, u_moon, u_moonSmplr)))) * rise) * 2.0);
        }
        if ((k % 2) == 0)
        {
            kept[k / 2] = sum;
        }
    }
    float ease = _96.u_rings[4].x;
    float4 _524;
    if (ease < 1.0)
    {
        _524 = mix(u_previous.read(uint2(slot), 0), kept, float4(ease));
    }
    else
    {
        _524 = kept;
    }
    out.frag = _524;
    return out;
}

//@ mist_out.vert 4f773e13bfb107af
#include <metal_stdlib>
#include <simd/simd.h>

using namespace metal;

struct Uniforms
{
    float4 u_view;
    float4 u_light;
    float4 u_player;
    float4 u_mood;
    float4 u_cell;
    float4 u_grid;
    float4 u_fx;
    float4 u_lamp;
    float4 u_sky;
    float4 u_turn;
    float4 u_toward;
    float4 u_direct;
    float4 u_open;
    float4 u_wind;
    float4 u_snow;
    float4 u_window;
    float4 u_tall;
    float4 u_hole;
    float4 u_air;
    float4 u_tiles[2];
    float4 u_rings[32];
    float4 u_plants;
    float4 u_treads[64];
    float4 u_shade;
    float4 u_span;
};

struct main0_out
{
    float4 gl_Position [[position]];
};

struct main0_in
{
    float2 corner [[attribute(0)]];
};

vertex main0_out main0(main0_in in [[stage_in]], constant Uniforms& _24 [[buffer(0)]])
{
    main0_out out = {};
    bool loose = false;
    float2 at = _24.u_view.xy + (float2(in.corner.x + 0.5, in.corner.y) * _24.u_cell.xy);
    out.gl_Position = float4(((at / _24.u_view.zw) * 2.0) - float2(1.0), 0.0, 1.0);
    out.gl_Position.z = (out.gl_Position.z + out.gl_Position.w) * 0.5;       // Adjust clip-space for Metal
    out.gl_Position.y = -(out.gl_Position.y);    // Invert Y-axis for Metal
    return out;
}

//@ mist_out.frag c6e486b16408a34a
#include <metal_stdlib>
#include <simd/simd.h>

using namespace metal;

struct Uniforms
{
    float4 u_view;
    float4 u_light;
    float4 u_player;
    float4 u_mood;
    float4 u_cell;
    float4 u_grid;
    float4 u_fx;
    float4 u_lamp;
    float4 u_sky;
    float4 u_turn;
    float4 u_toward;
    float4 u_direct;
    float4 u_open;
    float4 u_wind;
    float4 u_snow;
    float4 u_window;
    float4 u_tall;
    float4 u_hole;
    float4 u_air;
    float4 u_tiles[2];
    float4 u_rings[32];
    float4 u_plants;
    float4 u_treads[64];
    float4 u_shade;
    float4 u_span;
};

struct main0_out
{
    float4 frag [[color(0)]];
};

fragment main0_out main0(texture2d<float> u_previous [[texture(0)]], sampler u_previousSmplr [[sampler(0)]], float4 gl_FragCoord [[position]])
{
    main0_out out = {};
    bool loose = false;
    out.frag = sqrt(fast::min(u_previous.read(uint2(int2(gl_FragCoord.xy)), 0) * 0.14000000059604644775390625, float4(1.0)));
    return out;
}

//@ relit.vert aafff8d5513d2352
#include <metal_stdlib>
#include <simd/simd.h>

using namespace metal;

struct Uniforms
{
    float4 u_view;
    float4 u_light;
    float4 u_player;
    float4 u_mood;
    float4 u_cell;
    float4 u_grid;
    float4 u_fx;
    float4 u_lamp;
    float4 u_sky;
    float4 u_turn;
    float4 u_toward;
    float4 u_direct;
    float4 u_open;
    float4 u_wind;
    float4 u_snow;
    float4 u_window;
    float4 u_tall;
    float4 u_hole;
    float4 u_air;
    float4 u_tiles[2];
    float4 u_rings[32];
    float4 u_plants;
    float4 u_treads[64];
    float4 u_shade;
    float4 u_span;
};

struct main0_out
{
    float4 gl_Position [[position]];
};

struct main0_in
{
    float2 corner [[attribute(0)]];
};

vertex main0_out main0(main0_in in [[stage_in]], constant Uniforms& _24 [[buffer(0)]])
{
    main0_out out = {};
    bool loose = false;
    float2 at = _24.u_view.xy + (float2(in.corner.x + 0.5, in.corner.y) * _24.u_cell.xy);
    out.gl_Position = float4(((at / _24.u_view.zw) * 2.0) - float2(1.0), 0.0, 1.0);
    out.gl_Position.z = (out.gl_Position.z + out.gl_Position.w) * 0.5;       // Adjust clip-space for Metal
    out.gl_Position.y = -(out.gl_Position.y);    // Invert Y-axis for Metal
    return out;
}

//@ relit.frag a8c20d21e56eac34
#pragma clang diagnostic ignored "-Wmissing-prototypes"

#include <metal_stdlib>
#include <simd/simd.h>

using namespace metal;

// Implementation of the GLSL mod() function, which is slightly different than Metal fmod()
template<typename Tx, typename Ty>
inline Tx mod(Tx x, Ty y)
{
    return x - y * floor(x / y);
}

struct Uniforms
{
    float4 u_view;
    float4 u_light;
    float4 u_player;
    float4 u_mood;
    float4 u_cell;
    float4 u_grid;
    float4 u_fx;
    float4 u_lamp;
    float4 u_sky;
    float4 u_turn;
    float4 u_toward;
    float4 u_direct;
    float4 u_open;
    float4 u_wind;
    float4 u_snow;
    float4 u_window;
    float4 u_tall;
    float4 u_hole;
    float4 u_air;
    float4 u_tiles[2];
    float4 u_rings[32];
    float4 u_plants;
    float4 u_treads[64];
    float4 u_shade;
    float4 u_span;
};

struct main0_out
{
    float4 frag [[color(0)]];
};

static inline __attribute__((always_inline))
int3 standing(thread int2& origin, constant Uniforms& _131, thread float4& gl_FragCoord)
{
    int2 at = int2(gl_FragCoord.xy - _131.u_view.xy);
    int side = int(_131.u_rings[5].x);
    int2 block = at / int2(side);
    origin = int2(_131.u_view.xy) + (block * int2(side));
    return int3(at - (block * int2(side)), block.x + (block.y * int(_131.u_rings[5].z)));
}

static inline __attribute__((always_inline))
int2 wrapped(thread const int2& a, thread const int2& n)
{
    int2 m = abs(a) % n;
    bool _542 = a.x < 0;
    bool _548;
    if (_542)
    {
        _548 = m.x > 0;
    }
    else
    {
        _548 = _542;
    }
    int _549;
    if (_548)
    {
        _549 = n.x - m.x;
    }
    else
    {
        _549 = m.x;
    }
    bool _563 = a.y < 0;
    bool _569;
    if (_563)
    {
        _569 = m.y > 0;
    }
    else
    {
        _569 = _563;
    }
    int _570;
    if (_569)
    {
        _570 = n.y - m.y;
    }
    else
    {
        _570 = m.y;
    }
    return int2(_549, _570);
}

static inline __attribute__((always_inline))
int2 ray_at(thread const int2& slot, thread const int& k, thread const int& i, constant Uniforms& _131)
{
    int base = (_131.u_rings[6].y > 0.5) ? 288 : 0;
    return int2(((slot.x * 16) + i) * 3, (base + (slot.y * int(_131.u_rings[5].y))) + k);
}

static inline __attribute__((always_inline))
float2 map_size(constant Uniforms& _131)
{
    return float2(256.0, 64.0) * ((_131.u_shade.x > 0.5) ? 2.0 : 1.0);
}

static inline __attribute__((always_inline))
float2 toward_at(thread const float3& dir, constant Uniforms& _131)
{
    return (float2(precise::atan2(dir.y, dir.x) / 6.283185482025146484375, 0.5 + ((0.5 * sign(dir.z)) * sqrt(abs(dir.z)))) * map_size(_131)) - float2(0.5);
}

static inline __attribute__((always_inline))
int2 block(thread const int& map, constant Uniforms& _131, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    int across = int2(u_lantern.get_width(), u_lantern.get_height()).x / 512;
    return int2((map % across) * 512, int(_131.u_air.z) + ((map / across) * 288));
}

static inline __attribute__((always_inline))
float4 map_at(thread const float2& at, thread const int& map, thread const int& panes, constant Uniforms& _131, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float2 size = map_size(_131);
    int2 p = int2(int(mod(at.x, size.x)), int(fast::clamp(at.y, 0.0, size.y - 1.0)));
    int param = map;
    return u_lantern.read(uint2(((block(param, _131, u_lantern, u_lanternSmplr) + p) + int2(0, panes * 128))), 0);
}

static inline __attribute__((always_inline))
float sixteen(thread const float2& rg)
{
    return ((rg.x * 65280.0) + (rg.y * 255.0)) / 65535.0;
}

static inline __attribute__((always_inline))
float3 dye(thread const float2& ba)
{
    int n = (int((ba.x * 255.0) + 0.5) * 256) + int((ba.y * 255.0) + 0.5);
    return float3(float(n >> 11) / 31.0, float((n >> 5) & 63) / 63.0, float(n & 31) / 31.0);
}

static inline __attribute__((always_inline))
float3 stained(thread const float3& dir, thread const float& d, thread const int& map, thread const float& far, constant Uniforms& _131, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    if (_131.u_snow.z < 0.5)
    {
        return float3(1.0);
    }
    float3 param = dir;
    float2 param_1 = floor(toward_at(param, _131) + float2(0.5));
    int param_2 = map;
    int param_3 = 1;
    float4 t = map_at(param_1, param_2, param_3, _131, u_lantern, u_lanternSmplr);
    float2 param_4 = t.xy;
    float pane = sixteen(param_4);
    bool _490 = pane < 0.999000012874603271484375;
    bool _500;
    if (_490)
    {
        _500 = d > ((pane * far) + 0.0500000007450580596923828125);
    }
    else
    {
        _500 = _490;
    }
    float3 _501;
    if (_500)
    {
        float2 param_5 = t.zw;
        _501 = dye(param_5);
    }
    else
    {
        _501 = float3(1.0);
    }
    return _501;
}

static inline __attribute__((always_inline))
float seen_once(thread const float3& dir, thread const float& d, thread const int& map, thread const float& far, constant Uniforms& _131, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float3 param = dir;
    float2 param_1 = floor(toward_at(param, _131) + float2(0.5));
    int param_2 = map;
    int param_3 = 0;
    float4 t = map_at(param_1, param_2, param_3, _131, u_lantern, u_lanternSmplr);
    float2 param_4 = t.xy;
    float blocker = sixteen(param_4) * far;
    float2 param_5 = t.zw;
    float paper = sixteen(param_5);
    bool _611 = paper < 1.0;
    bool _620;
    if (_611)
    {
        _620 = d > ((paper * far) + 0.0500000007450580596923828125);
    }
    else
    {
        _620 = _611;
    }
    float through = _620 ? 0.4000000059604644775390625 : 1.0;
    return (1.0 - fast::clamp(((d - blocker) - 0.0500000007450580596923828125) / 0.25, 0.0, 1.0)) * through;
}

static inline __attribute__((always_inline))
float3 given(thread const float3& p, thread const float3& n, thread const float3& at, thread const float& radius, thread const int& map, thread const float& far, constant Uniforms& _131, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float3 to = at - p;
    float square = dot(n, to);
    float d2 = dot(to, to);
    bool _744 = square <= 0.0;
    bool _753;
    if (!_744)
    {
        _753 = d2 >= (radius * radius);
    }
    else
    {
        _753 = _744;
    }
    if (_753)
    {
        return float3(0.0);
    }
    float d = sqrt(d2);
    float3 dir = (-to) / float3(d);
    float3 param = dir;
    float param_1 = d;
    int param_2 = map;
    float param_3 = far;
    float3 param_4 = dir;
    float param_5 = d;
    int param_6 = map;
    float param_7 = far;
    return stained(param, param_1, param_2, param_3, _131, u_lantern, u_lanternSmplr) * (((seen_once(param_4, param_5, param_6, param_7, _131, u_lantern, u_lanternSmplr) * powr(1.0 - (d / radius), 1.7000000476837158203125)) * square) / fast::max(d, 0.001000000047497451305389404296875));
}

static inline __attribute__((always_inline))
uint word(thread const int& i, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    uint4 b = uint4((u_lantern.read(uint2(int2(i % 512, 704 + (i / 512))), 0) * 255.0) + float4(0.5));
    return ((b.x | (b.y << uint(8))) | (b.z << uint(16))) | (b.w << uint(24));
}

static inline __attribute__((always_inline))
int2 listed(thread const int& g, thread const float2& p, constant Uniforms& _131, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float4 t = _131.u_tiles[g];
    int across = int(t.w);
    if (across == 0)
    {
        return int2(0);
    }
    float2 at = floor(p / float2(t.z)) - t.xy;
    bool _309 = any(at < float2(0.0));
    bool _319;
    if (!_309)
    {
        _319 = any(at >= float2(float(across)));
    }
    else
    {
        _319 = _309;
    }
    if (_319)
    {
        return int2(0);
    }
    int i = ((g * 1025) + (int(at.y) * across)) + int(at.x);
    int param = i;
    int param_1 = i + 1;
    return int2(int(word(param, u_lantern, u_lanternSmplr)), int(word(param_1, u_lantern, u_lanternSmplr)));
}

static inline __attribute__((always_inline))
int lamp_of(thread const int& k, thread float4& at, thread float4& colour, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    int param = k;
    int slot = int(word(param, u_lantern, u_lanternSmplr));
    int from = 2050 + (8 * slot);
    int param_1 = from;
    int param_2 = from + 1;
    int param_3 = from + 2;
    int param_4 = from + 3;
    at = as_type<float4>(uint4(word(param_1, u_lantern, u_lanternSmplr), word(param_2, u_lantern, u_lanternSmplr), word(param_3, u_lantern, u_lanternSmplr), word(param_4, u_lantern, u_lanternSmplr)));
    int param_5 = from + 4;
    int param_6 = from + 5;
    int param_7 = from + 6;
    int param_8 = from + 7;
    colour = as_type<float4>(uint4(word(param_5, u_lantern, u_lanternSmplr), word(param_6, u_lantern, u_lanternSmplr), word(param_7, u_lantern, u_lanternSmplr), word(param_8, u_lantern, u_lanternSmplr)));
    return slot;
}

static inline __attribute__((always_inline))
float2 slanted(thread const float3& p, constant Uniforms& _131)
{
    return p.xy - ((_131.u_toward.xy / float2(_131.u_toward.z)) * (p.z - _131.u_span.y));
}

static inline __attribute__((always_inline))
int2 moon_size(constant Uniforms& _131, texture2d<float> u_moon, sampler u_moonSmplr)
{
    return int2(u_moon.get_width(), u_moon.get_height()) / int2(1, (_131.u_snow.z > 0.5) ? 2 : 1);
}

static inline __attribute__((always_inline))
bool mapped(thread const float2& p, thread int2& from, constant Uniforms& _131, texture2d<float> u_moon, sampler u_moonSmplr)
{
    from = int2(floor(p / float2(0.125))) - int2(_131.u_window.xy);
    bool _648 = all(from >= int2(0));
    bool _655;
    if (_648)
    {
        _655 = all(from < moon_size(_131, u_moon, u_moonSmplr));
    }
    else
    {
        _655 = _648;
    }
    return _655;
}

static inline __attribute__((always_inline))
int2 held(thread const int2& from, constant Uniforms& _131, texture2d<float> u_moon, sampler u_moonSmplr)
{
    return (from + int2(_131.u_window.zw)) % moon_size(_131, u_moon, u_moonSmplr);
}

static inline __attribute__((always_inline))
float3 sunned(thread const float3& p, constant Uniforms& _131, texture2d<float> u_moon, sampler u_moonSmplr)
{
    float3 param = p;
    float2 param_1 = slanted(param, _131);
    int2 param_2;
    bool _807 = mapped(param_1, param_2, _131, u_moon, u_moonSmplr);
    int2 from = param_2;
    if (!_807)
    {
        return float3(1.0);
    }
    int2 param_3 = from;
    int2 at = held(param_3, _131, u_moon, u_moonSmplr);
    float2 param_4 = u_moon.read(uint2(at), 0).xy;
    float low = (sixteen(param_4) * _131.u_tall.x) + _131.u_span.x;
    float3 sun = float3(fast::clamp(((p.z - low) + 0.300000011920928955078125) / 0.23999999463558197021484375, 0.0, 1.0));
    if (_131.u_snow.z > 0.5)
    {
        float4 t = u_moon.read(uint2((at + int2(0, moon_size(_131, u_moon, u_moonSmplr).y))), 0);
        float2 param_5 = t.xy;
        if (p.z < (((sixteen(param_5) * _131.u_tall.x) + _131.u_span.x) - 0.180000007152557373046875))
        {
            float2 param_6 = t.zw;
            sun *= dye(param_6);
        }
    }
    return sun;
}

fragment main0_out main0(constant Uniforms& _131 [[buffer(0)]], texture2d<float> u_hits [[texture(0)]], texture2d<float> u_previous [[texture(1)]], texture2d<float> u_lantern [[texture(2)]], texture2d<float> u_moon [[texture(3)]], sampler u_hitsSmplr [[sampler(0)]], sampler u_previousSmplr [[sampler(1)]], sampler u_lanternSmplr [[sampler(2)]], sampler u_moonSmplr [[sampler(3)]], float4 gl_FragCoord [[position]])
{
    main0_out out = {};
    bool loose = false;
    int2 param;
    int3 _886 = standing(param, _131, gl_FragCoord);
    int2 origin = param;
    int3 probe = _886;
    int side = int(_131.u_rings[5].x);
    int2 first = int2(_131.u_rings[4].xy);
    int2 param_1 = probe.xy - first;
    int2 param_2 = int2(side);
    float2 column = (float2(first + wrapped(param_1, param_2)) + float2(0.5)) * _131.u_rings[5].w;
    float3 from = _131.u_rings[2].xyz;
    float radius = _131.u_rings[2].w;
    bool _925 = radius > 0.0;
    bool _937;
    if (_925)
    {
        _937 = distance(column, from.xy) < (radius + _131.u_rings[6].x);
    }
    else
    {
        _937 = _925;
    }
    bool near = _937;
    float3 back_light = float3(0.0);
    float3 other = float3(0.0);
    float4 param_15;
    float4 param_16;
    for (int i = 0; i < 16; i++)
    {
        int2 param_3 = probe.xy;
        int param_4 = probe.z;
        int param_5 = i;
        int2 q = ray_at(param_3, param_4, param_5, _131);
        float4 hit = u_hits.read(uint2(q), 0);
        if (hit.w < 0.0)
        {
            continue;
        }
        float3 n = u_hits.read(uint2((q + int2(1, 0))), 0).xyz;
        float3 albedo = u_hits.read(uint2((q + int2(2, 0))), 0).xyz;
        if (near)
        {
            float3 param_6 = hit.xyz;
            float3 param_7 = n;
            float3 param_8 = from;
            float param_9 = radius;
            int param_10 = 0;
            float param_11 = 16.0;
            back_light += (albedo * given(param_6, param_7, param_8, param_9, param_10, param_11, _131, u_lantern, u_lanternSmplr));
        }
        float3 got = float3(0.0);
        int param_12 = 0;
        float2 param_13 = hit.xy;
        int2 some = listed(param_12, param_13, _131, u_lantern, u_lanternSmplr);
        for (int k = some.x; k < some.y; k++)
        {
            int param_14 = k;
            int _1032 = lamp_of(param_14, param_15, param_16, u_lantern, u_lanternSmplr);
            float4 at = param_15;
            float4 colour = param_16;
            int l = _1032;
            float3 param_17 = hit.xyz;
            float3 param_18 = n;
            float3 param_19 = at.xyz;
            float param_20 = at.w;
            int param_21 = l + 1;
            float param_22 = colour.w;
            got += (colour.xyz * given(param_17, param_18, param_19, param_20, param_21, param_22, _131, u_lantern, u_lanternSmplr));
        }
        float facing = fast::max(dot(n, fast::normalize(_131.u_toward.xyz)), 0.0);
        if ((_131.u_rings[7].w > 0.5) && (facing > 0.0))
        {
            float3 param_23 = hit.xyz;
            got += ((_131.u_rings[7].xyz * facing) * sunned(param_23, _131, u_moon, u_moonSmplr));
        }
        other += (albedo * got);
    }
    int2 param_24 = probe.xy;
    int param_25 = probe.z;
    int param_26 = 0;
    float open = u_hits.read(uint2((ray_at(param_24, param_25, param_26, _131) + int2(1, 0))), 0).w;
    float4 now = float4(((back_light * _131.u_rings[3].xyz) + other) / float3(16.0), open);
    int2 param_27 = probe.xy;
    int param_28 = probe.z;
    int param_29 = 2;
    float stamp = u_hits.read(uint2((ray_at(param_27, param_28, param_29, _131) + int2(1, 0))), 0).w;
    float ease = _131.u_rings[4].z;
    bool _1144 = ease < 1.0;
    bool _1151;
    if (_1144)
    {
        _1151 = stamp != _131.u_rings[4].w;
    }
    else
    {
        _1151 = _1144;
    }
    float4 _1152;
    if (_1151)
    {
        _1152 = mix(u_previous.read(uint2(int2(gl_FragCoord.xy)), 0), now, float4(ease));
    }
    else
    {
        _1152 = now;
    }
    out.frag = _1152;
    return out;
}

//@ relit_out.vert 7f0dcb396050f1ae
#include <metal_stdlib>
#include <simd/simd.h>

using namespace metal;

struct Uniforms
{
    float4 u_view;
    float4 u_light;
    float4 u_player;
    float4 u_mood;
    float4 u_cell;
    float4 u_grid;
    float4 u_fx;
    float4 u_lamp;
    float4 u_sky;
    float4 u_turn;
    float4 u_toward;
    float4 u_direct;
    float4 u_open;
    float4 u_wind;
    float4 u_snow;
    float4 u_window;
    float4 u_tall;
    float4 u_hole;
    float4 u_air;
    float4 u_tiles[2];
    float4 u_rings[32];
    float4 u_plants;
    float4 u_treads[64];
    float4 u_shade;
    float4 u_span;
};

struct main0_out
{
    float4 gl_Position [[position]];
};

struct main0_in
{
    float2 corner [[attribute(0)]];
};

vertex main0_out main0(main0_in in [[stage_in]], constant Uniforms& _24 [[buffer(0)]])
{
    main0_out out = {};
    bool loose = false;
    float2 at = _24.u_view.xy + (float2(in.corner.x + 0.5, in.corner.y) * _24.u_cell.xy);
    out.gl_Position = float4(((at / _24.u_view.zw) * 2.0) - float2(1.0), 0.0, 1.0);
    out.gl_Position.z = (out.gl_Position.z + out.gl_Position.w) * 0.5;       // Adjust clip-space for Metal
    out.gl_Position.y = -(out.gl_Position.y);    // Invert Y-axis for Metal
    return out;
}

//@ relit_out.frag 0e6be3788bbe5c6a
#pragma clang diagnostic ignored "-Wmissing-prototypes"

#include <metal_stdlib>
#include <simd/simd.h>

using namespace metal;

struct Uniforms
{
    float4 u_view;
    float4 u_light;
    float4 u_player;
    float4 u_mood;
    float4 u_cell;
    float4 u_grid;
    float4 u_fx;
    float4 u_lamp;
    float4 u_sky;
    float4 u_turn;
    float4 u_toward;
    float4 u_direct;
    float4 u_open;
    float4 u_wind;
    float4 u_snow;
    float4 u_window;
    float4 u_tall;
    float4 u_hole;
    float4 u_air;
    float4 u_tiles[2];
    float4 u_rings[32];
    float4 u_plants;
    float4 u_treads[64];
    float4 u_shade;
    float4 u_span;
};

struct main0_out
{
    float4 frag [[color(0)]];
};

static inline __attribute__((always_inline))
int3 standing(thread int2& origin, thread float4& gl_FragCoord, constant Uniforms& _109)
{
    int2 at = int2(gl_FragCoord.xy - _109.u_view.xy);
    int side = int(_109.u_rings[5].x);
    int2 block = at / int2(side);
    origin = int2(_109.u_view.xy) + (block * int2(side));
    return int3(at - (block * int2(side)), block.x + (block.y * int(_109.u_rings[5].z)));
}

static inline __attribute__((always_inline))
float4 lit(thread const int2& at, constant Uniforms& _109, texture2d<float> u_previous, sampler u_previousSmplr, texture2d<float> u_shine, sampler u_shineSmplr)
{
    float4 light = u_previous.read(uint2(at), 0);
    if (_109.u_rings[6].z > 0.5)
    {
        float4 _208 = light;
        float3 _210 = _208.xyz + u_shine.read(uint2(at), 0).xyz;
        light.x = _210.x;
        light.y = _210.y;
        light.z = _210.z;
    }
    return light;
}

static inline __attribute__((always_inline))
int2 ray_at(thread const int2& slot, thread const int& k, thread const int& i, constant Uniforms& _109)
{
    int base = (_109.u_rings[6].y > 0.5) ? 288 : 0;
    return int2(((slot.x * 16) + i) * 3, (base + (slot.y * int(_109.u_rings[5].y))) + k);
}

static inline __attribute__((always_inline))
bool buried(thread const int2& slot, thread const int& k, constant Uniforms& _109, texture2d<float> u_hits, sampler u_hitsSmplr)
{
    int2 param = slot;
    int param_1 = k;
    int param_2 = 1;
    return u_hits.read(uint2((ray_at(param, param_1, param_2, _109) + int2(1, 0))), 0).w > 0.5;
}

static inline __attribute__((always_inline))
int2 wrapped(thread const int2& a, thread const int2& n)
{
    int2 m = abs(a) % n;
    bool _51 = a.x < 0;
    bool _57;
    if (_51)
    {
        _57 = m.x > 0;
    }
    else
    {
        _57 = _51;
    }
    int _58;
    if (_57)
    {
        _58 = n.x - m.x;
    }
    else
    {
        _58 = m.x;
    }
    bool _73 = a.y < 0;
    bool _79;
    if (_73)
    {
        _79 = m.y > 0;
    }
    else
    {
        _79 = _73;
    }
    int _80;
    if (_79)
    {
        _80 = n.y - m.y;
    }
    else
    {
        _80 = m.y;
    }
    return int2(_58, _80);
}

fragment main0_out main0(constant Uniforms& _109 [[buffer(0)]], texture2d<float> u_previous [[texture(0)]], texture2d<float> u_hits [[texture(1)]], texture2d<float> u_shine [[texture(2)]], sampler u_previousSmplr [[sampler(0)]], sampler u_hitsSmplr [[sampler(1)]], sampler u_shineSmplr [[sampler(2)]], float4 gl_FragCoord [[position]])
{
    main0_out out = {};
    bool loose = false;
    int2 param;
    int3 _243 = standing(param, gl_FragCoord, _109);
    int2 origin = param;
    int3 probe = _243;
    int side = int(_109.u_rings[5].x);
    int2 param_1 = int2(gl_FragCoord.xy);
    float4 light = lit(param_1, _109, u_previous, u_previousSmplr, u_shine, u_shineSmplr);
    int2 param_2 = probe.xy;
    int param_3 = probe.z;
    if (buried(param_2, param_3, _109, u_hits, u_hitsSmplr))
    {
        float4 sum = float4(0.0);
        float clear = 0.0;
        int2 _281;
        for (int i = 0; i < 4; i++)
        {
            if (i < 2)
            {
                _281 = int2((i * 2) - 1, 0);
            }
            else
            {
                _281 = int2(0, (i * 2) - 5);
            }
            int2 _step = _281;
            int2 param_4 = probe.xy + _step;
            int2 param_5 = int2(side);
            int2 by = wrapped(param_4, param_5);
            int2 param_6 = by;
            int param_7 = probe.z;
            if (buried(param_6, param_7, _109, u_hits, u_hitsSmplr))
            {
                continue;
            }
            int2 param_8 = origin + by;
            sum += lit(param_8, _109, u_previous, u_previousSmplr, u_shine, u_shineSmplr);
            clear += 1.0;
        }
        if (clear > 0.0)
        {
            light = sum / float4(clear);
        }
    }
    out.frag = float4(sqrt(fast::min(light.xyz, float3(1.0))), light.w);
    return out;
}

