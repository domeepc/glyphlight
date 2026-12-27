//@ solid.vert aa99cc09a94a6001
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
};

static inline __attribute__((always_inline))
float3 iso(thread const float3& p, constant Uniforms& _49)
{
    float right = (p.x - p.y) * 0.707106769084930419921875;
    float away = (p.x + p.y) * 0.707106769084930419921875;
    float depth = (((away * 0.865999996662139892578125) - (p.z * 0.5)) - _49.u_mood.w) / 40.0;
    return float3(float2(right, (away * 0.5) + (p.z * 0.865999996662139892578125)) * _49.u_player.w, depth);
}

static inline __attribute__((always_inline))
float4 to_clip(thread const float3& iso_px, constant Uniforms& _49)
{
    return float4((((iso_px.xy - _49.u_view.xy) / _49.u_view.zw) * 2.0) - float2(1.0), iso_px.z, 1.0);
}

vertex main0_out main0(main0_in in [[stage_in]], constant Uniforms& _49 [[buffer(0)]])
{
    main0_out out = {};
    out.v_pos = in.pos;
    out.v_normal = in.normal;
    out.v_color = in.color;
    float3 _125;
    if (_49.u_grid.z > 1.5)
    {
        _125 = float3(in.pos.xy, (-0.4000000059604644775390625) - in.pos.z);
    }
    else
    {
        _125 = in.pos;
    }
    float3 param = _125;
    float3 param_1 = iso(param, _49);
    out.gl_Position = to_clip(param_1, _49);
    out.gl_Position.z = (out.gl_Position.z + out.gl_Position.w) * 0.5;       // Adjust clip-space for Metal
    out.gl_Position.y = -(out.gl_Position.y);    // Invert Y-axis for Metal
    return out;
}

//@ solid.frag 78ddf7e75e969516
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
};

constant spvUnsafeArray<int, 16> _171 = spvUnsafeArray<int, 16>({ 0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5 });
constant spvUnsafeArray<float4, 5> _671 = spvUnsafeArray<float4, 5>({ float4(0.939999997615814208984375, 0.3400000035762786865234375, 0.89999997615814208984375, 0.699999988079071044921875), float4(0.2599999904632568359375, 0.9700000286102294921875, 2.2999999523162841796875, 1.2999999523162841796875), float4(-0.769999980926513671875, 0.63999998569488525390625, 3.400000095367431640625, 1.60000002384185791015625), float4(0.63999998569488525390625, -0.769999980926513671875, 4.599999904632568359375, 2.099999904632568359375), float4(-0.17000000178813934326171875, -0.980000019073486328125, 6.099999904632568359375, 2.400000095367431640625) });
constant spvUnsafeArray<float, 5> _679 = spvUnsafeArray<float, 5>({ 0.0500000007450580596923828125, 0.064999997615814208984375, 0.054999999701976776123046875, 0.04500000178813934326171875, 0.02999999932944774627685546875 });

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
float damp(thread const float2& p, texture2d<float> u_moon, sampler u_moonSmplr)
{
    int2 at = int2(floor(p / float2(0.125)));
    bool _1084 = any(at < int2(0));
    bool _1094;
    if (!_1084)
    {
        _1094 = any(at >= int2(u_moon.get_width(), u_moon.get_height()));
    }
    else
    {
        _1094 = _1084;
    }
    if (_1094)
    {
        return 0.0;
    }
    return u_moon.read(uint2(at), 0).w;
}

static inline __attribute__((always_inline))
float3 iso(thread const float3& p, constant Uniforms& _255)
{
    float right = (p.x - p.y) * 0.707106769084930419921875;
    float away = (p.x + p.y) * 0.707106769084930419921875;
    float depth = (((away * 0.865999996662139892578125) - (p.z * 0.5)) - _255.u_mood.w) / 40.0;
    return float3(float2(right, (away * 0.5) + (p.z * 0.865999996662139892578125)) * _255.u_player.w, depth);
}

static inline __attribute__((always_inline))
float bayer(thread const float2& at)
{
    int2 p = int2(mod(at, float2(4.0)));
    int i = p.x + (p.y * 4);
    return (float(_171[i]) + 0.5) / 16.0;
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
    float _200 = hash(param);
    float2 param_1 = i + float2(1.0, 0.0);
    float _207 = hash(param_1);
    float2 param_2 = i + float2(0.0, 1.0);
    float _215 = hash(param_2);
    float2 param_3 = i + float2(1.0);
    float _220 = hash(param_3);
    return mix(mix(_200, _207, f.x), mix(_215, _220, f.x), f.y);
}

static inline __attribute__((always_inline))
float2 waves(thread const float2& p, thread const float& t)
{
    float2 slope = float2(0.0);
    for (int i = 0; i < 5; i++)
    {
        float4 w = _671[i];
        float2 param = (p * 0.449999988079071044921875) + float2(float(i) * 7.30000019073486328125);
        float bend = 1.60000002384185791015625 * _noise(param);
        slope += ((w.xy * _679[i]) * cos((((dot(w.xy, p) * w.z) - (w.w * t)) + bend) + (float(i) * 1.89999997615814208984375)));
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
float tree_at(thread const int2& p, texture2d<float> u_moon, sampler u_moonSmplr)
{
    return u_moon.read(uint2(clamp(p, int2(0), int2(u_moon.get_width(), u_moon.get_height()) - int2(1))), 0).z;
}

static inline __attribute__((always_inline))
float mirrored(thread const float2& q, texture2d<float> u_moon, sampler u_moonSmplr)
{
    float2 at = (q / float2(0.125)) - float2(0.5);
    int2 i = int2(floor(at));
    float2 f = at - floor(at);
    int2 param = i;
    int2 param_1 = i + int2(1, 0);
    int2 param_2 = i + int2(0, 1);
    int2 param_3 = i + int2(1);
    return mix(mix(tree_at(param, u_moon, u_moonSmplr), tree_at(param_1, u_moon, u_moonSmplr), f.x), mix(tree_at(param_2, u_moon, u_moonSmplr), tree_at(param_3, u_moon, u_moonSmplr), f.x), f.y);
}

static inline __attribute__((always_inline))
float4 probe(thread const int3& at, texture2d<float> u_probes, sampler u_probesSmplr)
{
    int2 xy = int2(mod(float2(at.xy), float2(48.0)));
    float4 t = u_probes.read(uint2(int2(xy.x + (48 * clamp(at.z, 0, 5)), xy.y)), 0);
    return float4(t.xyz * t.xyz, t.w);
}

static inline __attribute__((always_inline))
float4 probes(thread const float3& p, constant Uniforms& _255, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float inside = 1.0 - smoothstep(10.0, 11.5, length(p.xy - _255.u_fx.zw));
    if (inside <= 0.0)
    {
        return float4(0.0, 0.0, 0.0, 1.0);
    }
    float3 at = (p / float3(0.5, 0.5, 0.60000002384185791015625)) - float3(0.5);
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
    return mix(float4(0.0, 0.0, 0.0, 1.0), mix(low, high, float4(f.z)), float4(inside));
}

static inline __attribute__((always_inline))
float sixteen(thread const float2& rg)
{
    return ((rg.x * 65280.0) + (rg.y * 255.0)) / 65535.0;
}

static inline __attribute__((always_inline))
float under_moon(thread const int2& at, thread const float& z, texture2d<float> u_moon, sampler u_moonSmplr)
{
    float2 param = u_moon.read(uint2(at), 0).xy;
    float low = (sixteen(param) * 16.0) + (-2.0);
    return smoothstep(-0.300000011920928955078125, -0.0599999986588954925537109375, z - low);
}

static inline __attribute__((always_inline))
float moon_seen(thread const float3& p, texture2d<float> u_moon, sampler u_moonSmplr)
{
    float2 at = ((p.xy - (float2(-1.1875, 0.125) * p.z)) / float2(0.125)) - float2(0.5);
    int2 i = int2(floor(at));
    bool _528 = any(i < int2(0));
    bool _540;
    if (!_528)
    {
        _540 = any((i + int2(1)) >= int2(u_moon.get_width(), u_moon.get_height()));
    }
    else
    {
        _540 = _528;
    }
    if (_540)
    {
        return 1.0;
    }
    float2 f = at - floor(at);
    int2 param = i;
    float param_1 = p.z;
    int2 param_2 = i + int2(1, 0);
    float param_3 = p.z;
    int2 param_4 = i + int2(0, 1);
    float param_5 = p.z;
    int2 param_6 = i + int2(1);
    float param_7 = p.z;
    return mix(mix(under_moon(param, param_1, u_moon, u_moonSmplr), under_moon(param_2, param_3, u_moon, u_moonSmplr), f.x), mix(under_moon(param_4, param_5, u_moon, u_moonSmplr), under_moon(param_6, param_7, u_moon, u_moonSmplr), f.x), f.y);
}

static inline __attribute__((always_inline))
float blocker(thread const float2& at, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    int2 p = int2(int(mod(at.x, 256.0)), int(fast::clamp(at.y, 0.0, 63.0)));
    float2 param = u_lantern.read(uint2(p), 0).xy;
    return sixteen(param) * 16.0;
}

static inline __attribute__((always_inline))
float past(thread const float2& at, thread const float& d, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float2 param = at;
    float b = blocker(param, u_lantern, u_lanternSmplr);
    return 1.0 - smoothstep(b + 0.0500000007450580596923828125, b + 0.300000011920928955078125, d);
}

static inline __attribute__((always_inline))
float lamp_seen(thread const float3& dir, thread const float& d, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float2 at = (float2(precise::atan2(dir.y, dir.x) / 6.283185482025146484375, 0.5 + ((0.5 * sign(dir.z)) * sqrt(abs(dir.z)))) * float2(256.0, 64.0)) - float2(0.5);
    float2 mid = floor(at + float2(0.5));
    float2 param = mid;
    float2 param_1 = mid + float2(3.0, 0.0);
    float2 param_2 = mid - float2(3.0, 0.0);
    float2 param_3 = mid + float2(0.0, 3.0);
    float2 param_4 = mid - float2(0.0, 3.0);
    float b = fast::min(blocker(param, u_lantern, u_lanternSmplr), fast::min(fast::min(blocker(param_1, u_lantern, u_lanternSmplr), blocker(param_2, u_lantern, u_lanternSmplr)), fast::min(blocker(param_3, u_lantern, u_lanternSmplr), blocker(param_4, u_lantern, u_lanternSmplr))));
    if (d <= (b + 0.0500000007450580596923828125))
    {
        return 1.0;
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
            float2 param_5 = i;
            float param_6 = d;
            float2 param_7 = i + float2(1.0, 0.0);
            float param_8 = d;
            float2 param_9 = i + float2(0.0, 1.0);
            float param_10 = d;
            float2 param_11 = i + float2(1.0);
            float param_12 = d;
            seen += mix(mix(past(param_5, param_6, u_lantern, u_lanternSmplr), past(param_7, param_8, u_lantern, u_lanternSmplr), f.x), mix(past(param_9, param_10, u_lantern, u_lanternSmplr), past(param_11, param_12, u_lantern, u_lanternSmplr), f.x), f.y);
        }
    }
    return seen / 9.0;
}

static inline __attribute__((always_inline))
float3 lit(thread const float3& p, thread const float3& n, thread const float3& albedo, constant Uniforms& _255, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_moon, sampler u_moonSmplr, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float3 param = p + (n * 0.300000011920928955078125);
    float4 around = probes(param, _255, u_probes, u_probesSmplr);
    float facing = fast::max(dot(n, float3(-0.7599999904632568359375, 0.07999999821186065673828125, 0.63999998569488525390625)), 0.0);
    float _927;
    if (facing > 0.0)
    {
        float3 param_1 = p;
        _927 = moon_seen(param_1, u_moon, u_moonSmplr) * facing;
    }
    else
    {
        _927 = 0.0;
    }
    float direct = _927;
    float3 moon = ((float3(0.300000011920928955078125, 0.4199999868869781494140625, 0.7200000286102294921875) * _255.u_mood.y) * ((0.4000000059604644775390625 * around.w) + (0.60000002384185791015625 * direct))) * _255.u_sky.xyz;
    float3 to = _255.u_light.xyz - p;
    float d = length(to);
    float reach = fast::max(1.0 - (d / fast::max(_255.u_light.w, 0.001000000047497451305389404296875)), 0.0);
    float3 lamp = float3(0.0);
    if (reach > 0.0)
    {
        float3 toward = to / float3(fast::max(d, 0.001000000047497451305389404296875));
        float square = fast::max(dot(n, toward), 0.0);
        float3 param_2 = -toward;
        float param_3 = d - (0.20000000298023223876953125 * (1.0 - square));
        float seen = lamp_seen(param_2, param_3, u_lantern, u_lanternSmplr);
        lamp = (((float3(2.2999999523162841796875, 1.37999999523162841796875, 0.60000002384185791015625) * _255.u_lamp.xyz) * powr(reach, 1.7000000476837158203125)) * ((0.119999997317790985107421875 * around.w) + (0.87999999523162841796875 * seen))) * (0.3400000035762786865234375 + (0.660000026226043701171875 * square));
    }
    float3 dread = float3(0.1599999964237213134765625, 0.0, 0.0) * _255.u_mood.z;
    return albedo * (((moon + lamp) + dread) + (around.xyz * 1.7999999523162841796875));
}

static inline __attribute__((always_inline))
float3 water(thread const float2& local, constant Uniforms& _255, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_moon, sampler u_moonSmplr, texture2d<float> u_probes, sampler u_probesSmplr, thread float3& v_pos)
{
    float t = _255.u_mood.x;
    float2 param = v_pos.xy;
    float param_1 = t;
    float2 slope = waves(param, param_1);
    float2 view = float2(local.x - local.y, (local.x + local.y) * 0.5) * 0.707099974155426025390625;
    float2 param_2 = (view + (float2(0.300000011920928955078125, -0.300000011920928955078125) * slope.x)) + (float2(-0.20000000298023223876953125, 0.4000000059604644775390625) * slope.y);
    float moon = 1.7999999523162841796875 * moon_face(param_2);
    float2 param_3 = v_pos.xy + (slope * 2.0);
    float tree = mirrored(param_3, u_moon, u_moonSmplr);
    float3 sky = ((float3(0.04500000178813934326171875, 0.085000000894069671630859375, 0.1500000059604644775390625) * (0.4000000059604644775390625 + (0.60000002384185791015625 * _255.u_mood.y))) * (1.0 + (2.0 * dot(slope, float2(0.699999988079071044921875))))) * _255.u_sky.xyz;
    float3 glow = (((float3(0.12999999523162841796875, 0.180000007152557373046875, 0.2599999904632568359375) * moon) * (0.4000000059604644775390625 + _255.u_mood.y)) * (1.0 - tree)) * _255.u_sky.xyz;
    float3 param_4 = v_pos;
    float3 param_5 = float3(0.0, 0.0, 1.0);
    float3 param_6 = float3(0.5);
    return (mix(sky, float3(0.008000000379979610443115234375, 0.01600000075995922088623046875, 0.0240000002086162567138671875), float3(tree)) + glow) + (lit(param_4, param_5, param_6, _255, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr, u_probes, u_probesSmplr) * 0.070000000298023223876953125);
}

static inline __attribute__((always_inline))
float bank(thread const float2& p, constant Uniforms& _255)
{
    float t = _255.u_mood.x;
    float2 param = (p * 0.300000011920928955078125) + (float2(0.1599999964237213134765625, 0.0500000007450580596923828125) * t);
    float2 param_1 = (p * 0.949999988079071044921875) - (float2(0.0500000007450580596923828125, 0.10999999940395355224609375) * t);
    return smoothstep(0.4600000083446502685546875, 0.800000011920928955078125, (_noise(param) * 0.699999988079071044921875) + (_noise(param_1) * 0.300000011920928955078125));
}

static inline __attribute__((always_inline))
float3 mist(thread const float3& c, thread const float3& p, constant Uniforms& _255, texture2d<float> u_moon, sampler u_moonSmplr)
{
    float t = _255.u_mood.x;
    float2 param = p.xy;
    float low = bank(param, _255) * (1.0 - smoothstep(0.1500000059604644775390625, 1.10000002384185791015625, p.z));
    float2 param_1 = (((p.xy + float2(p.z * 0.699999988079071044921875)) * 0.10999999940395355224609375) - (float2(0.04500000178813934326171875, 0.0199999995529651641845703125) * t)) + float2(31.0);
    float high = smoothstep(0.5, 0.89999997615814208984375, _noise(param_1)) * (1.0 - smoothstep(1.0, 3.5, p.z));
    float2 param_2 = p.xy;
    return c + (((((float3(0.054999999701976776123046875, 0.085000000894069671630859375, 0.125) * _255.u_mood.y) * (low + (high * 0.550000011920928955078125))) * (1.0 + (1.60000002384185791015625 * damp(param_2, u_moon, u_moonSmplr)))) * _255.u_sky.xyz) * _255.u_lamp.w);
}

static inline __attribute__((always_inline))
float3 lamplit(thread const float3& c, thread const float3& p, constant Uniforms& _255, texture2d<float> u_fog, sampler u_fogSmplr)
{
    if (_255.u_light.w <= 0.0)
    {
        return c;
    }
    float2 g = p.xy + float2(1.22399997711181640625 * p.z);
    float2 off = abs((g - _255.u_light.xy) - float2(1.22399997711181640625));
    bool _1136 = fast::max(off.x, off.y) > 12.700000762939453125;
    bool _1143;
    if (!_1136)
    {
        _1143 = p.z >= 2.0;
    }
    else
    {
        _1143 = _1136;
    }
    if (_1143)
    {
        return c;
    }
    float4 at = u_fog.sample(u_fogSmplr, (g / float2(26.40000152587890625)), level(0.0));
    float h = (fast::max(p.z, 0.0) / 2.0) * 4.0;
    int i = int(h);
    float _1171;
    if (i < 3)
    {
        _1171 = at[i + 1];
    }
    else
    {
        _1171 = 0.0;
    }
    float s = mix(at[i], _1171, h - float(i));
    float2 param = g;
    return c + ((((((float3(1.0, 0.699999988079071044921875, 0.4199999868869781494140625) * s) * s) * 1.10000002384185791015625) * (0.60000002384185791015625 + (0.800000011920928955078125 * bank(param, _255)))) * _255.u_lamp.xyz) * _255.u_lamp.w);
}

fragment main0_out main0(main0_in in [[stage_in]], constant Uniforms& _255 [[buffer(0)]], texture2d<float> u_lantern [[texture(0)]], texture2d<float> u_moon [[texture(1)]], texture2d<float> u_probes [[texture(2)]], texture2d<float> u_fog [[texture(3)]], sampler u_lanternSmplr [[sampler(0)]], sampler u_moonSmplr [[sampler(1)]], sampler u_probesSmplr [[sampler(2)]], sampler u_fogSmplr [[sampler(3)]], float4 gl_FragCoord [[position]])
{
    main0_out out = {};
    float material = floor(in.v_color.w + 0.5);
    bool mirror = _255.u_grid.z > 1.5;
    bool _1402 = _255.u_grid.z > 0.5;
    bool _1409;
    if (_1402)
    {
        _1409 = _255.u_grid.z < 2.5;
    }
    else
    {
        _1409 = _1402;
    }
    bool actor = _1409;
    float high = in.v_pos.z - (-0.20000000298023223876953125);
    bool _1425;
    if (mirror)
    {
        _1425 = ((high < 0.0) || (material == 3.0)) || (material == 2.0);
    }
    else
    {
        _1425 = mirror;
    }
    if (_1425)
    {
        discard_fragment();
    }
    bool _1430 = material == 2.0;
    bool _1438;
    if (_1430)
    {
        float2 param = in.v_pos.xy;
        _1438 = damp(param, u_moon, u_moonSmplr) < 0.5;
    }
    else
    {
        _1438 = _1430;
    }
    if (_1438)
    {
        discard_fragment();
    }
    bool _1446 = (!actor) && (!mirror);
    bool _1452;
    if (_1446)
    {
        _1452 = _255.u_fx.y > 0.5;
    }
    else
    {
        _1452 = _1446;
    }
    bool _1458 = (_1452 && (material != 3.0)) && (material != 2.0);
    bool _1465;
    if (_1458)
    {
        _1465 = in.v_pos.z > 0.25;
    }
    else
    {
        _1465 = _1458;
    }
    if (_1465)
    {
        float3 param_1 = in.v_pos;
        float3 here = iso(param_1, _255);
        float3 param_2 = _255.u_player.xyz + float3(0.0, 0.0, 0.800000011920928955078125);
        float3 him = iso(param_2, _255);
        float2 off = (here.xy - him.xy) / float2(_255.u_player.w);
        float hole = 1.0 - smoothstep(1.2000000476837158203125, 2.2999999523162841796875, length(off * float2(0.85000002384185791015625, 0.800000011920928955078125)) / _255.u_fx.y);
        bool _1508 = here.z < (him.z - 0.01200000010430812835693359375);
        bool _1523;
        if (_1508)
        {
            float2 param_3 = gl_FragCoord.xy + _255.u_grid.xy;
            _1523 = bayer(param_3) < (hole * 1.60000002384185791015625);
        }
        else
        {
            _1523 = _1508;
        }
        if (_1523)
        {
            discard_fragment();
        }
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
            float2 param_4 = in.v_color.xy;
            c = water(param_4, _255, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr, u_probes, u_probesSmplr, in.v_pos);
        }
        else
        {
            if (actor)
            {
                float3 n = fast::normalize(in.v_normal);
                float3 view = float3(-0.61000001430511474609375, -0.61000001430511474609375, 0.5);
                float3 param_5 = in.v_pos;
                float3 param_6 = n;
                float3 param_7 = float3(1.2999999523162841796875);
                float3 light = lit(param_5, param_6, param_7, _255, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr, u_probes, u_probesSmplr) + (float3(0.75, 0.85000002384185791015625, 1.0) * (0.14000000059604644775390625 + (0.23999999463558197021484375 * fast::max(dot(n, view), 0.0))));
                float e = fast::max(light.x, fast::max(light.y, light.z));
                float level0 = 0.3400000035762786865234375 + (0.17000000178813934326171875 * (((smoothstep(0.25, 0.449999988079071044921875, e) + smoothstep(0.449999988079071044921875, 0.699999988079071044921875, e)) + smoothstep(0.699999988079071044921875, 1.0499999523162841796875, e)) + smoothstep(1.0499999523162841796875, 1.60000002384185791015625, e)));
                level0 *= (0.579999983310699462890625 + (0.560000002384185791015625 * smoothstep(-0.300000011920928955078125, 0.949999988079071044921875, dot(n, float3(-0.7200000286102294921875, 0.119999997317790985107421875, 0.680000007152557373046875)))));
                c = ((in.v_color.xyz * light) / float3(e)) * level0;
                float rim = smoothstep(0.550000011920928955078125, 0.25, dot(n, view)) * smoothstep(0.20000000298023223876953125, 0.5, dot(n, float3(-0.60000002384185791015625, 0.60000002384185791015625, 0.5)));
                c += ((float3(0.07999999821186065673828125, 0.12999999523162841796875, 0.2199999988079071044921875) * rim) * _255.u_sky.xyz);
                c += float3(0.006000000052154064178466796875);
            }
            else
            {
                float _1653;
                if (material == 3.0)
                {
                    float2 param_8 = in.v_pos.xy * 2.2999999523162841796875;
                    float2 param_9 = (in.v_pos.xy * 7.0) + float2(9.0);
                    _1653 = 0.3499999940395355224609375 + ((1.5 * _noise(param_8)) * _noise(param_9));
                }
                else
                {
                    float2 param_10 = (in.v_pos.xy * 6.0) + float2(in.v_pos.z * 1.7000000476837158203125, in.v_pos.z * 5.0);
                    _1653 = 1.10000002384185791015625 + (1.0 * _noise(param_10));
                }
                float grain = _1653;
                float3 param_11 = in.v_pos;
                float3 param_12 = fast::normalize(in.v_normal);
                float3 param_13 = in.v_color.xyz * grain;
                c = lit(param_11, param_12, param_13, _255, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr, u_probes, u_probesSmplr);
            }
        }
    }
    if (!actor)
    {
        float3 param_14 = c;
        float3 param_15 = in.v_pos;
        c = mist(param_14, param_15, _255, u_moon, u_moonSmplr);
    }
    if ((!actor) && (material != 6.0))
    {
        float3 param_16 = c;
        float3 param_17 = in.v_pos;
        c = lamplit(param_16, param_17, _255, u_fog, u_fogSmplr);
    }
    bool _1735;
    if (actor)
    {
        _1735 = fast::max(c.x, fast::max(c.y, c.z)) == 0.0;
    }
    else
    {
        _1735 = actor;
    }
    bool shadow = _1735;
    bool _1748;
    if (shadow)
    {
        float2 param_18 = gl_FragCoord.xy + _255.u_grid.xy;
        _1748 = bayer(param_18) > 0.60000002384185791015625;
    }
    else
    {
        _1748 = shadow;
    }
    if (_1748)
    {
        discard_fragment();
    }
    if (mirror)
    {
        if (shadow)
        {
            discard_fragment();
        }
        float _1763;
        if (actor)
        {
            _1763 = mix(1.0, 0.60000002384185791015625, smoothstep(0.300000011920928955078125, 2.400000095367431640625, high));
        }
        else
        {
            _1763 = mix(0.800000011920928955078125, 0.300000011920928955078125, smoothstep(0.300000011920928955078125, 5.0, high));
        }
        out.frag = float4(c, _1763);
        return out;
    }
    out.frag = float4(c, (material + 1.0) / 16.0);
    return out;
}

//@ cells.vert db591bb1c352c659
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
    out.gl_Position = float4(in.corner.x * 4.0, (in.corner.y * 4.0) - 1.0, 0.0, 1.0);
    out.gl_Position.z = (out.gl_Position.z + out.gl_Position.w) * 0.5;       // Adjust clip-space for Metal
    out.gl_Position.y = -(out.gl_Position.y);    // Invert Y-axis for Metal
    return out;
}

//@ cells.frag 69b060e92621f7c9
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
float3 grade(thread float3& c, thread const float& depth, thread const float& fade, constant Uniforms& _78)
{
    float far = smoothstep(0.02999999932944774627685546875, 0.2599999904632568359375, depth);
    float near = smoothstep(0.0, -0.180000007152557373046875, depth);
    float grey = dot(c, float3(0.300000011920928955078125, 0.550000011920928955078125, 0.1500000059604644775390625));
    c = mix(c, ((float3(0.02999999932944774627685546875, 0.0579999983310699462890625, 0.100000001490116119384765625) * _78.u_mood.y) + (float3(0.300000011920928955078125, 0.4199999868869781494140625, 0.62000000476837158203125) * grey)) * _78.u_sky.xyz, float3(far * 0.64999997615814208984375));
    c = fast::max(mix(float3(grey), c, float3(1.0 + (near * 0.300000011920928955078125))), float3(0.0)) * (1.0 - (near * 0.119999997317790985107421875));
    float3 past = float3(0.085000000894069671630859375, 0.085000000894069671630859375, 0.078000001609325408935546875) + (float3(0.980000019073486328125, 0.949999988079071044921875, 0.839999973773956298828125) * dot(c, float3(0.300000011920928955078125, 0.550000011920928955078125, 0.1500000059604644775390625)));
    return mix(c, past, float3(_78.u_fx.x * fade));
}

fragment main0_out main0(constant Uniforms& _78 [[buffer(0)]], texture2d<float> tex0 [[texture(0)]], texture2d<float> tex1 [[texture(1)]], texture2d<float> tex2 [[texture(2)]], sampler tex0Smplr [[sampler(0)]], sampler tex1Smplr [[sampler(1)]], sampler tex2Smplr [[sampler(2)]], float4 gl_FragCoord [[position]])
{
    main0_out out = {};
    float2 at = (gl_FragCoord.xy + _78.u_cell.zw) / _78.u_cell.xy;
    int2 cell = int2(floor(at));
    float4 c = tex1.read(uint2(cell), 0);
    if (c.w < 0.00999999977648258209228515625)
    {
        discard_fragment();
    }
    out.gl_FragDepth = tex2.read(uint2(cell), 0).x;
    float2 id = _78.u_grid.xy + float2(cell);
    float peak = fast::max(fast::max(c.x, c.y), fast::max(c.z, 9.9999997473787516355514526367188e-05));
    float bright = powr(fast::min(peak, 1.0), 0.60000002384185791015625);
    float2 param = id;
    float _220 = hash(param);
    float x = (bright * 16.0) + ((_220 - 0.5) * 3.0);
    float row = (24.0 + floor((c.w * 16.0) + 0.5)) - 1.0;
    float2 in_cell = fract(at);
    float2 glyph = float2(in_cell.x, 1.0 - in_cell.y);
    float2 to_uv = float2(32.0, 52.0) / float2(int2(tex0.get_width(), tex0.get_height()));
    float lod = log2(fast::max(32.0 / _78.u_cell.x, 52.0 / _78.u_cell.y));
    float2 levels = fast::clamp(float2(floor(x)) + float2(0.0, 1.0), float2(0.0), float2(15.0));
    float ink = mix(tex0.sample(tex0Smplr, ((float2(levels.x, row) + glyph) * to_uv), level(lod)).x, tex0.sample(tex0Smplr, ((float2(levels.y, row) + glyph) * to_uv), level(lod)).x, smoothstep(0.75, 1.0, fract(x)));
    float material = floor((c.w * 16.0) + 0.5) - 1.0;
    if (material == 2.0)
    {
        ink *= 0.449999988079071044921875;
    }
    float3 color = (fast::min(c.xyz, float3(1.0)) * 0.2199999988079071044921875) + (((c.xyz / float3(peak)) * bright) * ink);
    float glows = float(material == 6.0);
    float3 param_1 = color;
    float param_2 = (out.gl_FragDepth * 2.0) - 1.0;
    float param_3 = 0.819999992847442626953125;
    float3 _351 = grade(param_1, param_2, param_3, _78);
    out.frag = float4(_351, glows);
    return out;
}

//@ letters.vert 97565ff50a9ae372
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
    out.gl_Position = float4(in.corner.x * 4.0, (in.corner.y * 4.0) - 1.0, 0.0, 1.0);
    out.gl_Position.z = (out.gl_Position.z + out.gl_Position.w) * 0.5;       // Adjust clip-space for Metal
    out.gl_Position.y = -(out.gl_Position.y);    // Invert Y-axis for Metal
    return out;
}

//@ letters.frag 02746b9875d6251e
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
};

constant spvUnsafeArray<float4, 5> _273 = spvUnsafeArray<float4, 5>({ float4(0.939999997615814208984375, 0.3400000035762786865234375, 0.89999997615814208984375, 0.699999988079071044921875), float4(0.2599999904632568359375, 0.9700000286102294921875, 2.2999999523162841796875, 1.2999999523162841796875), float4(-0.769999980926513671875, 0.63999998569488525390625, 3.400000095367431640625, 1.60000002384185791015625), float4(0.63999998569488525390625, -0.769999980926513671875, 4.599999904632568359375, 2.099999904632568359375), float4(-0.17000000178813934326171875, -0.980000019073486328125, 6.099999904632568359375, 2.400000095367431640625) });
constant spvUnsafeArray<float, 5> _282 = spvUnsafeArray<float, 5>({ 0.0500000007450580596923828125, 0.064999997615814208984375, 0.054999999701976776123046875, 0.04500000178813934326171875, 0.02999999932944774627685546875 });
constant spvUnsafeArray<float2, 6> _568 = spvUnsafeArray<float2, 6>({ float2(1.0, 0.0), float2(0.0, 1.0), float2(1.0), float2(-1.0, 1.0), float2(2.0, 0.0), float2(0.0, 2.0) });

struct main0_out
{
    float4 frag [[color(0)]];
    float gl_FragDepth [[depth(any)]];
};

static inline __attribute__((always_inline))
bool on_water(constant Uniforms& _186, thread float4& gl_FragCoord, texture2d<float> tex4, sampler tex4Smplr)
{
    float2 size = round((float2(6.0, 10.0) * _186.u_view.w) / float2(720.0)) * _186.u_view.z;
    int2 at = int2((gl_FragCoord.xy + mod(_186.u_view.xy, size)) / size);
    return (floor((tex4.read(uint2(at), 0).w * 16.0) + 0.5) - 1.0) == 2.0;
}

static inline __attribute__((always_inline))
float3 afloat(thread float2& px, constant Uniforms& _186)
{
    px = (px + _186.u_view.xy) / float2(_186.u_player.w);
    float away = 2.0 * (px.y - (-0.17319999635219573974609375));
    return float3(float2(away + px.x, away - px.x) * 0.707106769084930419921875, -0.20000000298023223876953125);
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
    float _130 = hash(param);
    float2 param_1 = i + float2(1.0, 0.0);
    float _137 = hash(param_1);
    float2 param_2 = i + float2(0.0, 1.0);
    float _145 = hash(param_2);
    float2 param_3 = i + float2(1.0);
    float _150 = hash(param_3);
    return mix(mix(_130, _137, f.x), mix(_145, _150, f.x), f.y);
}

static inline __attribute__((always_inline))
float2 waves(thread const float2& p, thread const float& t)
{
    float2 slope = float2(0.0);
    for (int i = 0; i < 5; i++)
    {
        float4 w = _273[i];
        float2 param = (p * 0.449999988079071044921875) + float2(float(i) * 7.30000019073486328125);
        float bend = 1.60000002384185791015625 * _noise(param);
        slope += ((w.xy * _282[i]) * cos((((dot(w.xy, p) * w.z) - (w.w * t)) + bend) + (float(i) * 1.89999997615814208984375)));
    }
    return slope;
}

static inline __attribute__((always_inline))
float3 iso(thread const float3& p, constant Uniforms& _186)
{
    float right = (p.x - p.y) * 0.707106769084930419921875;
    float away = (p.x + p.y) * 0.707106769084930419921875;
    float depth = (((away * 0.865999996662139892578125) - (p.z * 0.5)) - _186.u_mood.w) / 40.0;
    return float3(float2(right, (away * 0.5) + (p.z * 0.865999996662139892578125)) * _186.u_player.w, depth);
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
    bool _454 = c.w > 0.0;
    bool _462;
    if (_454)
    {
        float3 param = c.xyz;
        _462 = peak(param) > 0.0;
    }
    else
    {
        _462 = _454;
    }
    return _462;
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
float3 grade(thread float3& c, thread const float& depth, thread const float& fade, constant Uniforms& _186)
{
    float far = smoothstep(0.02999999932944774627685546875, 0.2599999904632568359375, depth);
    float near = smoothstep(0.0, -0.180000007152557373046875, depth);
    float grey = dot(c, float3(0.300000011920928955078125, 0.550000011920928955078125, 0.1500000059604644775390625));
    c = mix(c, ((float3(0.02999999932944774627685546875, 0.0579999983310699462890625, 0.100000001490116119384765625) * _186.u_mood.y) + (float3(0.300000011920928955078125, 0.4199999868869781494140625, 0.62000000476837158203125) * grey)) * _186.u_sky.xyz, float3(far * 0.64999997615814208984375));
    c = fast::max(mix(float3(grey), c, float3(1.0 + (near * 0.300000011920928955078125))), float3(0.0)) * (1.0 - (near * 0.119999997317790985107421875));
    float3 past = float3(0.085000000894069671630859375, 0.085000000894069671630859375, 0.078000001609325408935546875) + (float3(0.980000019073486328125, 0.949999988079071044921875, 0.839999973773956298828125) * dot(c, float3(0.300000011920928955078125, 0.550000011920928955078125, 0.1500000059604644775390625)));
    return mix(c, past, float3(_186.u_fx.x * fade));
}

static inline __attribute__((always_inline))
void put(thread const float3& c, thread const float& depth, thread const float& glows, constant Uniforms& _186, thread float& gl_FragDepth, thread float4& frag)
{
    gl_FragDepth = (_186.u_grid.w > 0.5) ? 0.0 : depth;
    float3 param = c;
    float param_1 = (gl_FragDepth * 2.0) - 1.0;
    float param_2 = (_186.u_grid.w > 0.5) ? 0.4099999964237213134765625 : 0.550000011920928955078125;
    float3 _750 = grade(param, param_1, param_2, _186);
    frag = float4(_750, (_186.u_grid.w > 0.5) ? 0.0 : glows);
}

static inline __attribute__((always_inline))
float beyond(thread const float2& cell, thread const float2& step_, thread const float& depth, texture2d<float> tex1, sampler tex1Smplr, texture2d<float> tex3, sampler tex3Smplr)
{
    int2 p = int2(((cell + step_) + float2(0.5)) * float2(4.0, 6.0));
    int2 param = p;
    float _543;
    if (solid_at(param, tex1, tex1Smplr))
    {
        _543 = (tex3.read(uint2(p), 0).x - depth) / 0.0108000002801418304443359375;
    }
    else
    {
        _543 = 9.0;
    }
    return _543;
}

static inline __attribute__((always_inline))
float3 relief(thread const float2& cell, thread const float& depth, texture2d<float> tex1, sampler tex1Smplr, texture2d<float> tex3, sampler tex3Smplr)
{
    float shade = 0.0;
    float edge = 0.0;
    float sum = 0.0;
    float count = 0.0;
    float2 _630;
    float _646;
    for (int i = 0; i < 6; i++)
    {
        float2 param = cell;
        float2 param_1 = _568[i];
        float param_2 = depth;
        float a = beyond(param, param_1, param_2, tex1, tex1Smplr, tex3, tex3Smplr);
        float2 param_3 = cell;
        float2 param_4 = -_568[i];
        float param_5 = depth;
        float b = beyond(param_3, param_4, param_5, tex1, tex1Smplr, tex3, tex3Smplr);
        float reach = (i < 4) ? 1.0 : 0.60000002384185791015625;
        for (int side = 0; side < 2; side++)
        {
            float here = (side == 0) ? a : b;
            float there = (side == 0) ? b : a;
            if (side == 0)
            {
                _630 = _568[i];
            }
            else
            {
                _630 = -_568[i];
            }
            float2 to = _630;
            if (there < 8.0)
            {
                _646 = fast::clamp(-there, -0.119999997317790985107421875, 0.119999997317790985107421875);
            }
            else
            {
                _646 = 0.0;
            }
            float slope = _646;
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

fragment main0_out main0(constant Uniforms& _186 [[buffer(0)]], texture2d<float> tex0 [[texture(0)]], texture2d<float> tex1 [[texture(1)]], texture2d<float> tex2 [[texture(2)]], texture2d<float> tex3 [[texture(3)]], texture2d<float> tex4 [[texture(4)]], sampler tex0Smplr [[sampler(0)]], sampler tex1Smplr [[sampler(1)]], sampler tex2Smplr [[sampler(2)]], sampler tex3Smplr [[sampler(3)]], sampler tex4Smplr [[sampler(4)]], float4 gl_FragCoord [[position]])
{
    main0_out out = {};
    float2 at = (gl_FragCoord.xy + _186.u_cell.zw) / _186.u_cell.xy;
    float2 cell = floor(at);
    float2 from = cell;
    bool mirror = _186.u_grid.z > 1.5;
    float sheet = 0.0;
    float facing = 1.0;
    if (mirror)
    {
        if (!on_water(_186, gl_FragCoord, tex4, tex4Smplr))
        {
            discard_fragment();
        }
        float2 param = ((cell + float2(0.5)) * _186.u_cell.xy) - _186.u_cell.zw;
        float3 _846 = afloat(param, _186);
        float2 param_1 = _846.xy;
        float param_2 = _186.u_mood.x;
        float2 slope = waves(param_1, param_2);
        float2 swerve = float2(slope.x - slope.y, slope.x + slope.y);
        from += (((swerve * float2(0.550000011920928955078125, 0.3499999940395355224609375)) * _186.u_player.w) / _186.u_cell.xy);
        facing = smoothstep(-0.1599999964237213134765625, 0.0199999995529651641845703125, swerve.y);
        float2 param_3 = gl_FragCoord.xy;
        float3 _886 = afloat(param_3, _186);
        float3 param_4 = _886;
        sheet = ((iso(param_4, _186).z * 0.5) + 0.5) - 0.00200000009499490261077880859375;
    }
    float4 sum = float4(0.0);
    float4 best = float4(0.0);
    float top = 0.0;
    float low = 1.0;
    float mean = 0.0;
    spvUnsafeArray<float, 6> v;
    for (int i = 0; i < 6; i++)
    {
        float2 param_5 = ((from * float2(4.0, 6.0)) + (float2(float(i % 2), float(2 - (i / 2))) * 2.0)) + float2(1.0);
        float4 c = tap(param_5, tex1, tex1Smplr);
        sum += (c / float4(6.0));
        float3 param_6 = c.xyz;
        v[i] = powr(fast::min(peak(param_6), 1.0), 0.60000002384185791015625);
        if (v[i] > top)
        {
            best = c;
        }
        top = fast::max(top, v[i]);
        low = fast::min(low, v[i]);
        mean += (v[i] / 6.0);
    }
    if (sum.w == 0.0)
    {
        discard_fragment();
    }
    float2 param_7 = from;
    float param_8;
    float _978 = nearest(param_7, param_8, tex1, tex1Smplr, tex3, tex3Smplr);
    float cover = param_8;
    float depth = _978;
    if (cover == 0.0)
    {
        bool _996;
        if (!mirror)
        {
            _996 = tex1.read(uint2(int2(at * float2(4.0, 6.0))), 0).w == 0.0;
        }
        else
        {
            _996 = mirror;
        }
        if (_996)
        {
            discard_fragment();
        }
        if (on_water(_186, gl_FragCoord, tex4, tex4Smplr))
        {
            discard_fragment();
        }
        float3 param_9 = float3(0.0);
        float param_10 = depth;
        float param_11 = 0.0;
        put(param_9, param_10, param_11, _186, out.gl_FragDepth, out.frag);
        return out;
    }
    bool drawing = _186.u_grid.w > 0.5;
    bool even = low > (0.800000011920928955078125 * top);
    float steps = even ? 2.0 : 3.0;
    if (drawing && even)
    {
        float _1030;
        if (top < 0.5)
        {
            _1030 = 1.0;
        }
        else
        {
            _1030 = (top < 0.800000011920928955078125) ? 2.0 : 3.0;
        }
        steps = _1030;
    }
    float close_by = smoothstep(8.0, 11.0, _186.u_player.w / _186.u_cell.y);
    float3 _1048;
    if (drawing)
    {
        _1048 = float3(0.0);
    }
    else
    {
        float2 param_12 = from;
        float param_13 = depth;
        _1048 = relief(param_12, param_13, tex1, tex1Smplr, tex3, tex3Smplr) * close_by;
    }
    float3 form = _1048;
    steps *= ((1.0 + (0.25 * fast::min(form.z, 0.0))) - (0.20000000298023223876953125 * form.x));
    int2 key = int2(0);
    for (int i_1 = 0; i_1 < 6; i_1++)
    {
        int level0 = int((steps * powr(v[i_1] / top, 1.60000002384185791015625)) + 0.5);
        int _1095 = i_1 / 3;
        key[_1095] += (level0 << (2 * (i_1 % 3)));
    }
    float2 param_14 = cell + _186.u_grid.xy;
    float _1119 = hash(param_14);
    float letter = floor((tex2.read(uint2(key), 0)[int(_1119 * 4.0) & 3] * 255.0) + 0.5);
    float2 in_cell = fract(at);
    float2 slot = float2(mod(letter, 16.0), floor(letter / 16.0));
    float2 px = ((slot + float2(in_cell.x, 0.0)) * float2(32.0, 52.0)) + float2(0.0, 0.0 + ((1.0 - in_cell.y) * 40.0));
    float lod = log2(fast::max(32.0 / _186.u_cell.x, 40.0 / _186.u_cell.y)) - 0.800000011920928955078125;
    float ink = tex0.sample(tex0Smplr, (px / float2(int2(tex0.get_width(), tex0.get_height()))), level(lod)).x;
    float _1180;
    if (top < 0.0500000007450580596923828125)
    {
        _1180 = 0.0;
    }
    else
    {
        _1180 = 0.25 + (0.949999988079071044921875 * top);
    }
    float lit = _1180;
    if (drawing)
    {
        lit = 0.07999999821186065673828125 + ((1.10000002384185791015625 * top) * top);
        lit *= mix(0.300000011920928955078125, 1.0, smoothstep(0.5, 0.949999988079071044921875, mean / fast::max(top, 0.001000000047497451305389404296875)));
    }
    float backing = drawing ? 0.2199999988079071044921875 : 0.300000011920928955078125;
    if ((cover < (0.5 * close_by)) && (ink < 0.3499999940395355224609375))
    {
        discard_fragment();
    }
    float3 own = sum.xyz / float3(fast::max(cover, 0.5));
    float3 param_15 = best.xyz;
    float3 c_1 = (own * backing) + (((best.xyz / float3(fast::max(peak(param_15), 0.0040000001899898052215576171875))) * lit) * ink);
    float3 param_16 = c_1;
    c_1 = mix(c_1, (((c_1 * c_1) / float3(fast::max(peak(param_16), 0.0040000001899898052215576171875))) * 0.3499999940395355224609375) + (c_1 * 0.119999997317790985107421875), float3(form.x * 0.949999988079071044921875));
    c_1 *= ((1.0 + (0.20000000298023223876953125 * form.z)) + (0.300000011920928955078125 * form.y));
    c_1 += (((float3(0.0199999995529651641845703125, 0.0320000015199184417724609375, 0.0599999986588954925537109375) * _186.u_sky.xyz) * form.y) * (0.4000000059604644775390625 + ink));
    if (mirror)
    {
        out.gl_FragDepth = sheet;
        c_1 = fast::min(c_1, float3(0.800000011920928955078125)) * float3(0.660000026226043701171875, 0.7599999904632568359375, 1.0);
        float3 param_17 = c_1;
        float param_18 = (sheet * 2.0) - 1.0;
        float param_19 = 0.550000011920928955078125;
        float3 _1309 = grade(param_17, param_18, param_19, _186);
        out.frag = float4(_1309, best.w * mix(0.449999988079071044921875, 1.0, facing));
        return out;
    }
    bool _1325 = best.w > 0.4199999868869781494140625;
    bool _1332;
    if (_1325)
    {
        _1332 = best.w < 0.4699999988079071044921875;
    }
    else
    {
        _1332 = _1325;
    }
    float3 param_20 = c_1;
    float param_21 = drawing ? 0.0 : depth;
    float param_22 = float(_1332);
    put(param_20, param_21, param_22, _186, out.gl_FragDepth, out.frag);
    return out;
}

//@ bright.vert 6d64c9e4bd6a3ccb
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
    out.gl_Position = float4(in.corner.x * 4.0, (in.corner.y * 4.0) - 1.0, 0.0, 1.0);
    out.gl_Position.z = (out.gl_Position.z + out.gl_Position.w) * 0.5;       // Adjust clip-space for Metal
    out.gl_Position.y = -(out.gl_Position.y);    // Invert Y-axis for Metal
    return out;
}

//@ bright.frag 35d11afdabc26042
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
};

struct main0_out
{
    float4 frag [[color(0)]];
};

fragment main0_out main0(constant Uniforms& _61 [[buffer(0)]], texture2d<float> tex0 [[texture(0)]], sampler tex0Smplr [[sampler(0)]], float4 gl_FragCoord [[position]])
{
    main0_out out = {};
    float3 sum = float3(0.0);
    for (int y = 0; y < 4; y++)
    {
        for (int x = 0; x < 4; x++)
        {
            float4 t = tex0.sample(tex0Smplr, ((floor(gl_FragCoord.xy) + ((float2(float(x), float(y)) + float2(0.5)) / float2(4.0))) / _61.u_view.zw));
            sum += (t.xyz * t.w);
        }
    }
    out.frag = float4((sum / float3(16.0)) * 30.0, 1.0);
    return out;
}

//@ blur.vert c90e73471497f3c2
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
    out.gl_Position = float4(in.corner.x * 4.0, (in.corner.y * 4.0) - 1.0, 0.0, 1.0);
    out.gl_Position.z = (out.gl_Position.z + out.gl_Position.w) * 0.5;       // Adjust clip-space for Metal
    out.gl_Position.y = -(out.gl_Position.y);    // Invert Y-axis for Metal
    return out;
}

//@ blur.frag c37045a04b8635bd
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
};

struct main0_out
{
    float4 frag [[color(0)]];
};

fragment main0_out main0(constant Uniforms& _49 [[buffer(0)]], texture2d<float> tex0 [[texture(0)]], sampler tex0Smplr [[sampler(0)]], float4 gl_FragCoord [[position]])
{
    main0_out out = {};
    float3 sum = float3(0.0);
    float weights = 0.0;
    for (int i = -10; i <= 10; i++)
    {
        float w = exp((-float(i * i)) / 32.0);
        sum += (tex0.sample(tex0Smplr, ((gl_FragCoord.xy / _49.u_view.zw) + (_49.u_cell.xy * float(i)))).xyz * w);
        weights += w;
    }
    out.frag = float4(sum / float3(weights), 1.0);
    return out;
}

//@ compose.vert db591bb1c352c659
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
    out.gl_Position = float4(in.corner.x * 4.0, (in.corner.y * 4.0) - 1.0, 0.0, 1.0);
    out.gl_Position.z = (out.gl_Position.z + out.gl_Position.w) * 0.5;       // Adjust clip-space for Metal
    out.gl_Position.y = -(out.gl_Position.y);    // Invert Y-axis for Metal
    return out;
}

//@ compose.frag 8d9a4fa1dd487142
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
};

constant spvUnsafeArray<int, 16> _53 = spvUnsafeArray<int, 16>({ 0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5 });

struct main0_out
{
    float4 frag [[color(0)]];
};

static inline __attribute__((always_inline))
float bayer(thread const float2& at)
{
    int2 p = int2(mod(at, float2(4.0)));
    int i = p.x + (p.y * 4);
    return (float(_53[i]) + 0.5) / 16.0;
}

fragment main0_out main0(constant Uniforms& _72 [[buffer(0)]], texture2d<float> tex0 [[texture(0)]], texture2d<float> tex1 [[texture(1)]], sampler tex0Smplr [[sampler(0)]], sampler tex1Smplr [[sampler(1)]], float4 gl_FragCoord [[position]])
{
    main0_out out = {};
    float2 uv = gl_FragCoord.xy / _72.u_view.zw;
    float3 c = tex0.sample(tex0Smplr, uv).xyz;
    float3 glow = tex1.sample(tex1Smplr, uv).xyz;
    glow *= (((float3(1.0) - (c * 0.699999988079071044921875)) * (0.60000002384185791015625 / (1.0 + (1.5 * fast::max(glow.x, fast::max(glow.y, glow.z)))))) * _72.u_sky.w);
    float3 _132;
    if (all(glow == float3(0.0)))
    {
        _132 = float3(0.0);
    }
    else
    {
        float2 param = gl_FragCoord.xy;
        _132 = float3((bayer(param) - 0.5) / 255.0);
    }
    float3 grain = _132;
    out.frag = float4((c + glow) + grain, 1.0);
    return out;
}

//@ glyph.vert 02b4e8ec5d5f5b28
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
};

constant spvUnsafeArray<float4, 5> _628 = spvUnsafeArray<float4, 5>({ float4(0.939999997615814208984375, 0.3400000035762786865234375, 0.89999997615814208984375, 0.699999988079071044921875), float4(0.2599999904632568359375, 0.9700000286102294921875, 2.2999999523162841796875, 1.2999999523162841796875), float4(-0.769999980926513671875, 0.63999998569488525390625, 3.400000095367431640625, 1.60000002384185791015625), float4(0.63999998569488525390625, -0.769999980926513671875, 4.599999904632568359375, 2.099999904632568359375), float4(-0.17000000178813934326171875, -0.980000019073486328125, 6.099999904632568359375, 2.400000095367431640625) });
constant spvUnsafeArray<float, 5> _636 = spvUnsafeArray<float, 5>({ 0.0500000007450580596923828125, 0.064999997615814208984375, 0.054999999701976776123046875, 0.04500000178813934326171875, 0.02999999932944774627685546875 });

struct main0_out
{
    float2 v_uv [[user(locn0)]];
    float3 v_color [[user(locn1)]];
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
float4 probe(thread const int3& at, texture2d<float> u_probes, sampler u_probesSmplr)
{
    int2 xy = int2(mod(float2(at.xy), float2(48.0)));
    float4 t = u_probes.read(uint2(int2(xy.x + (48 * clamp(at.z, 0, 5)), xy.y)), 0);
    return float4(t.xyz * t.xyz, t.w);
}

static inline __attribute__((always_inline))
float4 probes(thread const float3& p, constant Uniforms& _207, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float inside = 1.0 - smoothstep(10.0, 11.5, length(p.xy - _207.u_fx.zw));
    if (inside <= 0.0)
    {
        return float4(0.0, 0.0, 0.0, 1.0);
    }
    float3 at = (p / float3(0.5, 0.5, 0.60000002384185791015625)) - float3(0.5);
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
    return mix(float4(0.0, 0.0, 0.0, 1.0), mix(low, high, float4(f.z)), float4(inside));
}

static inline __attribute__((always_inline))
float sixteen(thread const float2& rg)
{
    return ((rg.x * 65280.0) + (rg.y * 255.0)) / 65535.0;
}

static inline __attribute__((always_inline))
float under_moon(thread const int2& at, thread const float& z, texture2d<float> u_moon, sampler u_moonSmplr)
{
    float2 param = u_moon.read(uint2(at), 0).xy;
    float low = (sixteen(param) * 16.0) + (-2.0);
    return smoothstep(-0.300000011920928955078125, -0.0599999986588954925537109375, z - low);
}

static inline __attribute__((always_inline))
float moon_seen(thread const float3& p, texture2d<float> u_moon, sampler u_moonSmplr)
{
    float2 at = ((p.xy - (float2(-1.1875, 0.125) * p.z)) / float2(0.125)) - float2(0.5);
    int2 i = int2(floor(at));
    bool _539 = any(i < int2(0));
    bool _551;
    if (!_539)
    {
        _551 = any((i + int2(1)) >= int2(u_moon.get_width(), u_moon.get_height()));
    }
    else
    {
        _551 = _539;
    }
    if (_551)
    {
        return 1.0;
    }
    float2 f = at - floor(at);
    int2 param = i;
    float param_1 = p.z;
    int2 param_2 = i + int2(1, 0);
    float param_3 = p.z;
    int2 param_4 = i + int2(0, 1);
    float param_5 = p.z;
    int2 param_6 = i + int2(1);
    float param_7 = p.z;
    return mix(mix(under_moon(param, param_1, u_moon, u_moonSmplr), under_moon(param_2, param_3, u_moon, u_moonSmplr), f.x), mix(under_moon(param_4, param_5, u_moon, u_moonSmplr), under_moon(param_6, param_7, u_moon, u_moonSmplr), f.x), f.y);
}

static inline __attribute__((always_inline))
float blocker(thread const float2& at, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    int2 p = int2(int(mod(at.x, 256.0)), int(fast::clamp(at.y, 0.0, 63.0)));
    float2 param = u_lantern.read(uint2(p), 0).xy;
    return sixteen(param) * 16.0;
}

static inline __attribute__((always_inline))
float past(thread const float2& at, thread const float& d, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float2 param = at;
    float b = blocker(param, u_lantern, u_lanternSmplr);
    return 1.0 - smoothstep(b + 0.0500000007450580596923828125, b + 0.300000011920928955078125, d);
}

static inline __attribute__((always_inline))
float lamp_seen(thread const float3& dir, thread const float& d, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float2 at = (float2(precise::atan2(dir.y, dir.x) / 6.283185482025146484375, 0.5 + ((0.5 * sign(dir.z)) * sqrt(abs(dir.z)))) * float2(256.0, 64.0)) - float2(0.5);
    float2 mid = floor(at + float2(0.5));
    float2 param = mid;
    float2 param_1 = mid + float2(3.0, 0.0);
    float2 param_2 = mid - float2(3.0, 0.0);
    float2 param_3 = mid + float2(0.0, 3.0);
    float2 param_4 = mid - float2(0.0, 3.0);
    float b = fast::min(blocker(param, u_lantern, u_lanternSmplr), fast::min(fast::min(blocker(param_1, u_lantern, u_lanternSmplr), blocker(param_2, u_lantern, u_lanternSmplr)), fast::min(blocker(param_3, u_lantern, u_lanternSmplr), blocker(param_4, u_lantern, u_lanternSmplr))));
    if (d <= (b + 0.0500000007450580596923828125))
    {
        return 1.0;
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
            float2 param_5 = i;
            float param_6 = d;
            float2 param_7 = i + float2(1.0, 0.0);
            float param_8 = d;
            float2 param_9 = i + float2(0.0, 1.0);
            float param_10 = d;
            float2 param_11 = i + float2(1.0);
            float param_12 = d;
            seen += mix(mix(past(param_5, param_6, u_lantern, u_lanternSmplr), past(param_7, param_8, u_lantern, u_lanternSmplr), f.x), mix(past(param_9, param_10, u_lantern, u_lanternSmplr), past(param_11, param_12, u_lantern, u_lanternSmplr), f.x), f.y);
        }
    }
    return seen / 9.0;
}

static inline __attribute__((always_inline))
float3 lit(thread const float3& p, thread const float3& n, thread const float3& albedo, constant Uniforms& _207, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_moon, sampler u_moonSmplr, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float3 param = p + (n * 0.300000011920928955078125);
    float4 around = probes(param, _207, u_probes, u_probesSmplr);
    float facing = fast::max(dot(n, float3(-0.7599999904632568359375, 0.07999999821186065673828125, 0.63999998569488525390625)), 0.0);
    float _864;
    if (facing > 0.0)
    {
        float3 param_1 = p;
        _864 = moon_seen(param_1, u_moon, u_moonSmplr) * facing;
    }
    else
    {
        _864 = 0.0;
    }
    float direct = _864;
    float3 moon = ((float3(0.300000011920928955078125, 0.4199999868869781494140625, 0.7200000286102294921875) * _207.u_mood.y) * ((0.4000000059604644775390625 * around.w) + (0.60000002384185791015625 * direct))) * _207.u_sky.xyz;
    float3 to = _207.u_light.xyz - p;
    float d = length(to);
    float reach = fast::max(1.0 - (d / fast::max(_207.u_light.w, 0.001000000047497451305389404296875)), 0.0);
    float3 lamp = float3(0.0);
    if (reach > 0.0)
    {
        float3 toward = to / float3(fast::max(d, 0.001000000047497451305389404296875));
        float square = fast::max(dot(n, toward), 0.0);
        float3 param_2 = -toward;
        float param_3 = d - (0.20000000298023223876953125 * (1.0 - square));
        float seen = lamp_seen(param_2, param_3, u_lantern, u_lanternSmplr);
        lamp = (((float3(2.2999999523162841796875, 1.37999999523162841796875, 0.60000002384185791015625) * _207.u_lamp.xyz) * powr(reach, 1.7000000476837158203125)) * ((0.119999997317790985107421875 * around.w) + (0.87999999523162841796875 * seen))) * (0.3400000035762786865234375 + (0.660000026226043701171875 * square));
    }
    float3 dread = float3(0.1599999964237213134765625, 0.0, 0.0) * _207.u_mood.z;
    return albedo * (((moon + lamp) + dread) + (around.xyz * 1.7999999523162841796875));
}

static inline __attribute__((always_inline))
float3 iso(thread const float3& p, constant Uniforms& _207)
{
    float right = (p.x - p.y) * 0.707106769084930419921875;
    float away = (p.x + p.y) * 0.707106769084930419921875;
    float depth = (((away * 0.865999996662139892578125) - (p.z * 0.5)) - _207.u_mood.w) / 40.0;
    return float3(float2(right, (away * 0.5) + (p.z * 0.865999996662139892578125)) * _207.u_player.w, depth);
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
    float _151 = hash(param);
    float2 param_1 = i + float2(1.0, 0.0);
    float _158 = hash(param_1);
    float2 param_2 = i + float2(0.0, 1.0);
    float _166 = hash(param_2);
    float2 param_3 = i + float2(1.0);
    float _171 = hash(param_3);
    return mix(mix(_151, _158, f.x), mix(_166, _171, f.x), f.y);
}

static inline __attribute__((always_inline))
float bank(thread const float2& p, constant Uniforms& _207)
{
    float t = _207.u_mood.x;
    float2 param = (p * 0.300000011920928955078125) + (float2(0.1599999964237213134765625, 0.0500000007450580596923828125) * t);
    float2 param_1 = (p * 0.949999988079071044921875) - (float2(0.0500000007450580596923828125, 0.10999999940395355224609375) * t);
    return smoothstep(0.4600000083446502685546875, 0.800000011920928955078125, (_noise(param) * 0.699999988079071044921875) + (_noise(param_1) * 0.300000011920928955078125));
}

static inline __attribute__((always_inline))
float damp(thread const float2& p, texture2d<float> u_moon, sampler u_moonSmplr)
{
    int2 at = int2(floor(p / float2(0.125)));
    bool _1023 = any(at < int2(0));
    bool _1033;
    if (!_1023)
    {
        _1033 = any(at >= int2(u_moon.get_width(), u_moon.get_height()));
    }
    else
    {
        _1033 = _1023;
    }
    if (_1033)
    {
        return 0.0;
    }
    return u_moon.read(uint2(at), 0).w;
}

static inline __attribute__((always_inline))
float3 mist(thread const float3& c, thread const float3& p, constant Uniforms& _207, texture2d<float> u_moon, sampler u_moonSmplr)
{
    float t = _207.u_mood.x;
    float2 param = p.xy;
    float low = bank(param, _207) * (1.0 - smoothstep(0.1500000059604644775390625, 1.10000002384185791015625, p.z));
    float2 param_1 = (((p.xy + float2(p.z * 0.699999988079071044921875)) * 0.10999999940395355224609375) - (float2(0.04500000178813934326171875, 0.0199999995529651641845703125) * t)) + float2(31.0);
    float high = smoothstep(0.5, 0.89999997615814208984375, _noise(param_1)) * (1.0 - smoothstep(1.0, 3.5, p.z));
    float2 param_2 = p.xy;
    return c + (((((float3(0.054999999701976776123046875, 0.085000000894069671630859375, 0.125) * _207.u_mood.y) * (low + (high * 0.550000011920928955078125))) * (1.0 + (1.60000002384185791015625 * damp(param_2, u_moon, u_moonSmplr)))) * _207.u_sky.xyz) * _207.u_lamp.w);
}

static inline __attribute__((always_inline))
float3 lamplit(thread const float3& c, thread const float3& p, constant Uniforms& _207, texture2d<float> u_fog, sampler u_fogSmplr)
{
    if (_207.u_light.w <= 0.0)
    {
        return c;
    }
    float2 g = p.xy + float2(1.22399997711181640625 * p.z);
    float2 off = abs((g - _207.u_light.xy) - float2(1.22399997711181640625));
    bool _1075 = fast::max(off.x, off.y) > 12.700000762939453125;
    bool _1082;
    if (!_1075)
    {
        _1082 = p.z >= 2.0;
    }
    else
    {
        _1082 = _1075;
    }
    if (_1082)
    {
        return c;
    }
    float4 at = u_fog.sample(u_fogSmplr, (g / float2(26.40000152587890625)), level(0.0));
    float h = (fast::max(p.z, 0.0) / 2.0) * 4.0;
    int i = int(h);
    float _1110;
    if (i < 3)
    {
        _1110 = at[i + 1];
    }
    else
    {
        _1110 = 0.0;
    }
    float s = mix(at[i], _1110, h - float(i));
    float2 param = g;
    return c + ((((((float3(1.0, 0.699999988079071044921875, 0.4199999868869781494140625) * s) * s) * 1.10000002384185791015625) * (0.60000002384185791015625 + (0.800000011920928955078125 * bank(param, _207)))) * _207.u_lamp.xyz) * _207.u_lamp.w);
}

static inline __attribute__((always_inline))
float3 grade(thread float3& c, thread const float& depth, thread const float& fade, constant Uniforms& _207)
{
    float far = smoothstep(0.02999999932944774627685546875, 0.2599999904632568359375, depth);
    float near = smoothstep(0.0, -0.180000007152557373046875, depth);
    float grey = dot(c, float3(0.300000011920928955078125, 0.550000011920928955078125, 0.1500000059604644775390625));
    c = mix(c, ((float3(0.02999999932944774627685546875, 0.0579999983310699462890625, 0.100000001490116119384765625) * _207.u_mood.y) + (float3(0.300000011920928955078125, 0.4199999868869781494140625, 0.62000000476837158203125) * grey)) * _207.u_sky.xyz, float3(far * 0.64999997615814208984375));
    c = fast::max(mix(float3(grey), c, float3(1.0 + (near * 0.300000011920928955078125))), float3(0.0)) * (1.0 - (near * 0.119999997317790985107421875));
    float3 past_1 = float3(0.085000000894069671630859375, 0.085000000894069671630859375, 0.078000001609325408935546875) + (float3(0.980000019073486328125, 0.949999988079071044921875, 0.839999973773956298828125) * dot(c, float3(0.300000011920928955078125, 0.550000011920928955078125, 0.1500000059604644775390625)));
    return mix(c, past_1, float3(_207.u_fx.x * fade));
}

static inline __attribute__((always_inline))
float2 waves(thread const float2& p, thread const float& t)
{
    float2 slope = float2(0.0);
    for (int i = 0; i < 5; i++)
    {
        float4 w = _628[i];
        float2 param = (p * 0.449999988079071044921875) + float2(float(i) * 7.30000019073486328125);
        float bend = 1.60000002384185791015625 * _noise(param);
        slope += ((w.xy * _636[i]) * cos((((dot(w.xy, p) * w.z) - (w.w * t)) + bend) + (float(i) * 1.89999997615814208984375)));
    }
    return slope;
}

static inline __attribute__((always_inline))
float3 afloat(thread float2& px, constant Uniforms& _207)
{
    px = (px + _207.u_view.xy) / float2(_207.u_player.w);
    float away = 2.0 * (px.y - (-0.17319999635219573974609375));
    return float3(float2(away + px.x, away - px.x) * 0.707106769084930419921875, -0.20000000298023223876953125);
}

static inline __attribute__((always_inline))
float4 to_clip(thread const float3& iso_px, constant Uniforms& _207)
{
    return float4((((iso_px.xy - _207.u_view.xy) / _207.u_view.zw) * 2.0) - float2(1.0), iso_px.z, 1.0);
}

vertex main0_out main0(main0_in in [[stage_in]], constant Uniforms& _207 [[buffer(0)]], texture2d<float> tex0 [[texture(0)]], texture2d<float> u_lantern [[texture(1)]], texture2d<float> u_moon [[texture(2)]], texture2d<float> u_probes [[texture(3)]], texture2d<float> u_fog [[texture(4)]], sampler tex0Smplr [[sampler(0)]], sampler u_lanternSmplr [[sampler(1)]], sampler u_moonSmplr [[sampler(2)]], sampler u_probesSmplr [[sampler(3)]], sampler u_fogSmplr [[sampler(4)]])
{
    main0_out out = {};
    float2 cell = fast::clamp(float2(in.corner.x + 0.5, 1.0 - in.corner.y), float2(0.015625, 0.009615384973585605621337890625), float2(0.984375, 0.990384638309478759765625));
    out.v_uv = ((float2(mod(in.style.x, 16.0), floor(in.style.x / 16.0) - 2.0) + cell) / float2(int2(tex0.get_width(), tex0.get_height()))) * float2(32.0, 52.0);
    float2 shape = float2((in.corner.x * 32.0) / 52.0, in.corner.y) * in.style.y;
    float t = _207.u_mood.x;
    float wind = ((sin(((t * 1.39999997615814208984375) + (in.pos.x * 0.60000002384185791015625)) + (in.pos.y * 0.4000000059604644775390625)) * 0.60000002384185791015625) + (sin(((t * 3.099999904632568359375) + (in.pos.x * 1.89999997615814208984375)) - in.pos.y) * 0.25)) + (sin((t * 0.310000002384185791015625) + (in.pos.y * 0.12999999523162841796875)) * 0.699999988079071044921875);
    float angle = in.style.z + (fast::max(in.style.w, 0.0) * wind);
    float2 off = in.pos.xy - _207.u_player.xy;
    float near = fast::max(1.0 - (length(off) / 0.75), 0.0);
    bool _1404 = in.pos.z < 0.800000011920928955078125;
    bool _1410;
    if (_1404)
    {
        _1410 = in.style.w > 0.0;
    }
    else
    {
        _1410 = _1404;
    }
    if (_1410)
    {
        angle -= ((fast::clamp((off.x - off.y) * 6.0, -1.0, 1.0) * near) * 1.10000002384185791015625);
    }
    float3 _1432;
    if (in.style.w < 0.0)
    {
        _1432 = in.color;
    }
    else
    {
        float3 param = in.pos;
        float3 param_1 = float3(0.0, 0.0, 1.0);
        float3 param_2 = in.color;
        _1432 = lit(param, param_1, param_2, _207, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr, u_probes, u_probesSmplr) * 1.5;
    }
    out.v_color = _1432;
    float3 param_3 = in.pos;
    float3 param_4 = _207.u_player.xyz + float3(0.0, 0.0, 0.89999997615814208984375);
    float2 from_player = (iso(param_3, _207).xy - iso(param_4, _207).xy) / float2(_207.u_player.w);
    float hole = 1.0 - smoothstep(2.0, 3.599999904632568359375, length(from_player * float2(0.85000002384185791015625, 1.0)) / fast::max(_207.u_fx.y, 1.0));
    bool _1481 = _207.u_fx.y > 0.5;
    bool _1487;
    if (_1481)
    {
        _1487 = in.style.w > (-2.0);
    }
    else
    {
        _1487 = _1481;
    }
    bool _1493;
    if (_1487)
    {
        _1493 = in.pos.z > 0.89999997615814208984375;
    }
    else
    {
        _1493 = _1487;
    }
    float _1494;
    if (_1493)
    {
        _1494 = 1.0 - smoothstep(0.300000011920928955078125, 0.699999988079071044921875, off.x + off.y);
    }
    else
    {
        _1494 = 0.0;
    }
    hole *= _1494;
    float peak = fast::max(out.v_color.x, fast::max(out.v_color.y, out.v_color.z));
    float2 param_5 = (in.pos.xy * 91.0) + float2(in.pos.z);
    float _1537 = hash(param_5);
    float size = smoothstep(0.01200000010430812835693359375, 0.02999999932944774627685546875, peak) * smoothstep((hole * 1.25) - 0.25, hole * 1.25, _1537);
    if (size <= 0.0)
    {
        out.gl_Position = float4(2.0, 2.0, 2.0, 1.0);
        out.gl_Position.z = (out.gl_Position.z + out.gl_Position.w) * 0.5;       // Adjust clip-space for Metal
        out.gl_Position.y = -(out.gl_Position.y);    // Invert Y-axis for Metal
        return out;
    }
    shape *= size;
    bool _1557 = _207.u_fx.y > 0.5;
    bool _1563;
    if (_1557)
    {
        _1563 = in.style.w > 0.0;
    }
    else
    {
        _1563 = _1557;
    }
    bool _1569;
    if (_1563)
    {
        _1569 = in.pos.z < 0.89999997615814208984375;
    }
    else
    {
        _1569 = _1563;
    }
    if (_1569)
    {
        shape *= (1.0 - ((0.60000002384185791015625 * (1.0 - smoothstep(0.60000002384185791015625, 1.60000002384185791015625, length(off) / fast::max(_207.u_fx.y, 1.0)))) * smoothstep(0.0, 0.300000011920928955078125, -(off.x + off.y))));
    }
    float s = sin(angle);
    float c = cos(angle);
    float3 param_6 = in.pos;
    float3 at = iso(param_6, _207);
    if (in.style.w >= 0.0)
    {
        float3 param_7 = out.v_color;
        float3 param_8 = in.pos;
        float3 param_9 = mist(param_7, param_8, _207, u_moon, u_moonSmplr);
        float3 param_10 = in.pos;
        out.v_color = lamplit(param_9, param_10, _207, u_fog, u_fogSmplr);
    }
    if (_207.u_grid.z > 1.5)
    {
        out.v_color *= float3(0.36000001430511474609375, 0.4199999868869781494140625, 0.550000011920928955078125);
    }
    float3 param_11 = out.v_color;
    float param_12 = at.z;
    float param_13 = 0.819999992847442626953125;
    float3 _1632 = grade(param_11, param_12, param_13, _207);
    out.v_color = _1632;
    float3 _1647 = at;
    float2 _1649 = _1647.xy + ((float2x2(float2(c, s), float2(-s, c)) * shape) * _207.u_player.w);
    at.x = _1649.x;
    at.y = _1649.y;
    if (_207.u_grid.z > 1.5)
    {
        float3 param_14 = float3(in.pos.xy, -0.20000000298023223876953125);
        float line = iso(param_14, _207).y;
        at.y = fast::min((2.0 * line) - at.y, line);
        float2 param_15 = in.pos.xy;
        float param_16 = _207.u_mood.x;
        float2 slope = waves(param_15, param_16);
        at.x += ((((slope.x - slope.y) * 0.550000011920928955078125) * _207.u_player.w) * fast::min(((line - at.y) / _207.u_player.w) * 2.0, 1.0));
        float2 param_17 = at.xy - _207.u_view.xy;
        float3 _1714 = afloat(param_17, _207);
        float3 param_18 = _1714;
        at.z = iso(param_18, _207).z - 0.0030000000260770320892333984375;
    }
    float3 param_19 = at;
    out.gl_Position = to_clip(param_19, _207);
    out.gl_Position.z = (out.gl_Position.z + out.gl_Position.w) * 0.5;       // Adjust clip-space for Metal
    out.gl_Position.y = -(out.gl_Position.y);    // Invert Y-axis for Metal
    return out;
}

//@ glyph.frag 296a14b31670f328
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
};

struct main0_out
{
    float4 frag [[color(0)]];
};

struct main0_in
{
    float2 v_uv [[user(locn0)]];
    float3 v_color [[user(locn1)]];
};

fragment main0_out main0(main0_in in [[stage_in]], texture2d<float> tex0 [[texture(0)]], sampler tex0Smplr [[sampler(0)]])
{
    main0_out out = {};
    float ink = tex0.sample(tex0Smplr, in.v_uv).x;
    if (ink < 0.25)
    {
        discard_fragment();
    }
    out.frag = float4(in.v_color, ink);
    return out;
}

//@ floating.vert 0c324d053caa4160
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
};

constant spvUnsafeArray<float4, 5> _647 = spvUnsafeArray<float4, 5>({ float4(0.939999997615814208984375, 0.3400000035762786865234375, 0.89999997615814208984375, 0.699999988079071044921875), float4(0.2599999904632568359375, 0.9700000286102294921875, 2.2999999523162841796875, 1.2999999523162841796875), float4(-0.769999980926513671875, 0.63999998569488525390625, 3.400000095367431640625, 1.60000002384185791015625), float4(0.63999998569488525390625, -0.769999980926513671875, 4.599999904632568359375, 2.099999904632568359375), float4(-0.17000000178813934326171875, -0.980000019073486328125, 6.099999904632568359375, 2.400000095367431640625) });
constant spvUnsafeArray<float, 5> _655 = spvUnsafeArray<float, 5>({ 0.0500000007450580596923828125, 0.064999997615814208984375, 0.054999999701976776123046875, 0.04500000178813934326171875, 0.02999999932944774627685546875 });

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
    float _147 = hash(param);
    float2 param_1 = i + float2(1.0, 0.0);
    float _154 = hash(param_1);
    float2 param_2 = i + float2(0.0, 1.0);
    float _162 = hash(param_2);
    float2 param_3 = i + float2(1.0);
    float _167 = hash(param_3);
    return mix(mix(_147, _154, f.x), mix(_162, _167, f.x), f.y);
}

static inline __attribute__((always_inline))
float2 waves(thread const float2& p, thread const float& t)
{
    float2 slope = float2(0.0);
    for (int i = 0; i < 5; i++)
    {
        float4 w = _647[i];
        float2 param = (p * 0.449999988079071044921875) + float2(float(i) * 7.30000019073486328125);
        float bend = 1.60000002384185791015625 * _noise(param);
        slope += ((w.xy * _655[i]) * cos((((dot(w.xy, p) * w.z) - (w.w * t)) + bend) + (float(i) * 1.89999997615814208984375)));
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
float tree_at(thread const int2& p, texture2d<float> u_moon, sampler u_moonSmplr)
{
    return u_moon.read(uint2(clamp(p, int2(0), int2(u_moon.get_width(), u_moon.get_height()) - int2(1))), 0).z;
}

static inline __attribute__((always_inline))
float mirrored(thread const float2& q, texture2d<float> u_moon, sampler u_moonSmplr)
{
    float2 at = (q / float2(0.125)) - float2(0.5);
    int2 i = int2(floor(at));
    float2 f = at - floor(at);
    int2 param = i;
    int2 param_1 = i + int2(1, 0);
    int2 param_2 = i + int2(0, 1);
    int2 param_3 = i + int2(1);
    return mix(mix(tree_at(param, u_moon, u_moonSmplr), tree_at(param_1, u_moon, u_moonSmplr), f.x), mix(tree_at(param_2, u_moon, u_moonSmplr), tree_at(param_3, u_moon, u_moonSmplr), f.x), f.y);
}

static inline __attribute__((always_inline))
float sixteen(thread const float2& rg)
{
    return ((rg.x * 65280.0) + (rg.y * 255.0)) / 65535.0;
}

static inline __attribute__((always_inline))
float under_moon(thread const int2& at, thread const float& z, texture2d<float> u_moon, sampler u_moonSmplr)
{
    float2 param = u_moon.read(uint2(at), 0).xy;
    float low = (sixteen(param) * 16.0) + (-2.0);
    return smoothstep(-0.300000011920928955078125, -0.0599999986588954925537109375, z - low);
}

static inline __attribute__((always_inline))
float moon_seen(thread const float3& p, texture2d<float> u_moon, sampler u_moonSmplr)
{
    float2 at = ((p.xy - (float2(-1.1875, 0.125) * p.z)) / float2(0.125)) - float2(0.5);
    int2 i = int2(floor(at));
    bool _504 = any(i < int2(0));
    bool _516;
    if (!_504)
    {
        _516 = any((i + int2(1)) >= int2(u_moon.get_width(), u_moon.get_height()));
    }
    else
    {
        _516 = _504;
    }
    if (_516)
    {
        return 1.0;
    }
    float2 f = at - floor(at);
    int2 param = i;
    float param_1 = p.z;
    int2 param_2 = i + int2(1, 0);
    float param_3 = p.z;
    int2 param_4 = i + int2(0, 1);
    float param_5 = p.z;
    int2 param_6 = i + int2(1);
    float param_7 = p.z;
    return mix(mix(under_moon(param, param_1, u_moon, u_moonSmplr), under_moon(param_2, param_3, u_moon, u_moonSmplr), f.x), mix(under_moon(param_4, param_5, u_moon, u_moonSmplr), under_moon(param_6, param_7, u_moon, u_moonSmplr), f.x), f.y);
}

static inline __attribute__((always_inline))
float blocker(thread const float2& at, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    int2 p = int2(int(mod(at.x, 256.0)), int(fast::clamp(at.y, 0.0, 63.0)));
    float2 param = u_lantern.read(uint2(p), 0).xy;
    return sixteen(param) * 16.0;
}

static inline __attribute__((always_inline))
float past(thread const float2& at, thread const float& d, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float2 param = at;
    float b = blocker(param, u_lantern, u_lanternSmplr);
    return 1.0 - smoothstep(b + 0.0500000007450580596923828125, b + 0.300000011920928955078125, d);
}

static inline __attribute__((always_inline))
float lamp_seen(thread const float3& dir, thread const float& d, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float2 at = (float2(precise::atan2(dir.y, dir.x) / 6.283185482025146484375, 0.5 + ((0.5 * sign(dir.z)) * sqrt(abs(dir.z)))) * float2(256.0, 64.0)) - float2(0.5);
    float2 mid = floor(at + float2(0.5));
    float2 param = mid;
    float2 param_1 = mid + float2(3.0, 0.0);
    float2 param_2 = mid - float2(3.0, 0.0);
    float2 param_3 = mid + float2(0.0, 3.0);
    float2 param_4 = mid - float2(0.0, 3.0);
    float b = fast::min(blocker(param, u_lantern, u_lanternSmplr), fast::min(fast::min(blocker(param_1, u_lantern, u_lanternSmplr), blocker(param_2, u_lantern, u_lanternSmplr)), fast::min(blocker(param_3, u_lantern, u_lanternSmplr), blocker(param_4, u_lantern, u_lanternSmplr))));
    if (d <= (b + 0.0500000007450580596923828125))
    {
        return 1.0;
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
            float2 param_5 = i;
            float param_6 = d;
            float2 param_7 = i + float2(1.0, 0.0);
            float param_8 = d;
            float2 param_9 = i + float2(0.0, 1.0);
            float param_10 = d;
            float2 param_11 = i + float2(1.0);
            float param_12 = d;
            seen += mix(mix(past(param_5, param_6, u_lantern, u_lanternSmplr), past(param_7, param_8, u_lantern, u_lanternSmplr), f.x), mix(past(param_9, param_10, u_lantern, u_lanternSmplr), past(param_11, param_12, u_lantern, u_lanternSmplr), f.x), f.y);
        }
    }
    return seen / 9.0;
}

static inline __attribute__((always_inline))
float4 probe(thread const int3& at, texture2d<float> u_probes, sampler u_probesSmplr)
{
    int2 xy = int2(mod(float2(at.xy), float2(48.0)));
    float4 t = u_probes.read(uint2(int2(xy.x + (48 * clamp(at.z, 0, 5)), xy.y)), 0);
    return float4(t.xyz * t.xyz, t.w);
}

static inline __attribute__((always_inline))
float4 probes(thread const float3& p, constant Uniforms& _203, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float inside = 1.0 - smoothstep(10.0, 11.5, length(p.xy - _203.u_fx.zw));
    if (inside <= 0.0)
    {
        return float4(0.0, 0.0, 0.0, 1.0);
    }
    float3 at = (p / float3(0.5, 0.5, 0.60000002384185791015625)) - float3(0.5);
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
    return mix(float4(0.0, 0.0, 0.0, 1.0), mix(low, high, float4(f.z)), float4(inside));
}

static inline __attribute__((always_inline))
float bank(thread const float2& p, constant Uniforms& _203)
{
    float t = _203.u_mood.x;
    float2 param = (p * 0.300000011920928955078125) + (float2(0.1599999964237213134765625, 0.0500000007450580596923828125) * t);
    float2 param_1 = (p * 0.949999988079071044921875) - (float2(0.0500000007450580596923828125, 0.10999999940395355224609375) * t);
    return smoothstep(0.4600000083446502685546875, 0.800000011920928955078125, (_noise(param) * 0.699999988079071044921875) + (_noise(param_1) * 0.300000011920928955078125));
}

static inline __attribute__((always_inline))
float damp(thread const float2& p, texture2d<float> u_moon, sampler u_moonSmplr)
{
    int2 at = int2(floor(p / float2(0.125)));
    bool _925 = any(at < int2(0));
    bool _935;
    if (!_925)
    {
        _935 = any(at >= int2(u_moon.get_width(), u_moon.get_height()));
    }
    else
    {
        _935 = _925;
    }
    if (_935)
    {
        return 0.0;
    }
    return u_moon.read(uint2(at), 0).w;
}

static inline __attribute__((always_inline))
float3 mist(thread const float3& c, thread const float3& p, constant Uniforms& _203, texture2d<float> u_moon, sampler u_moonSmplr)
{
    float t = _203.u_mood.x;
    float2 param = p.xy;
    float low = bank(param, _203) * (1.0 - smoothstep(0.1500000059604644775390625, 1.10000002384185791015625, p.z));
    float2 param_1 = (((p.xy + float2(p.z * 0.699999988079071044921875)) * 0.10999999940395355224609375) - (float2(0.04500000178813934326171875, 0.0199999995529651641845703125) * t)) + float2(31.0);
    float high = smoothstep(0.5, 0.89999997615814208984375, _noise(param_1)) * (1.0 - smoothstep(1.0, 3.5, p.z));
    float2 param_2 = p.xy;
    return c + (((((float3(0.054999999701976776123046875, 0.085000000894069671630859375, 0.125) * _203.u_mood.y) * (low + (high * 0.550000011920928955078125))) * (1.0 + (1.60000002384185791015625 * damp(param_2, u_moon, u_moonSmplr)))) * _203.u_sky.xyz) * _203.u_lamp.w);
}

static inline __attribute__((always_inline))
float3 iso(thread const float3& p, constant Uniforms& _203)
{
    float right = (p.x - p.y) * 0.707106769084930419921875;
    float away = (p.x + p.y) * 0.707106769084930419921875;
    float depth = (((away * 0.865999996662139892578125) - (p.z * 0.5)) - _203.u_mood.w) / 40.0;
    return float3(float2(right, (away * 0.5) + (p.z * 0.865999996662139892578125)) * _203.u_player.w, depth);
}

static inline __attribute__((always_inline))
float3 grade(thread float3& c, thread const float& depth, thread const float& fade, constant Uniforms& _203)
{
    float far = smoothstep(0.02999999932944774627685546875, 0.2599999904632568359375, depth);
    float near = smoothstep(0.0, -0.180000007152557373046875, depth);
    float grey = dot(c, float3(0.300000011920928955078125, 0.550000011920928955078125, 0.1500000059604644775390625));
    c = mix(c, ((float3(0.02999999932944774627685546875, 0.0579999983310699462890625, 0.100000001490116119384765625) * _203.u_mood.y) + (float3(0.300000011920928955078125, 0.4199999868869781494140625, 0.62000000476837158203125) * grey)) * _203.u_sky.xyz, float3(far * 0.64999997615814208984375));
    c = fast::max(mix(float3(grey), c, float3(1.0 + (near * 0.300000011920928955078125))), float3(0.0)) * (1.0 - (near * 0.119999997317790985107421875));
    float3 past_1 = float3(0.085000000894069671630859375, 0.085000000894069671630859375, 0.078000001609325408935546875) + (float3(0.980000019073486328125, 0.949999988079071044921875, 0.839999973773956298828125) * dot(c, float3(0.300000011920928955078125, 0.550000011920928955078125, 0.1500000059604644775390625)));
    return mix(c, past_1, float3(_203.u_fx.x * fade));
}

static inline __attribute__((always_inline))
float4 to_clip(thread const float3& iso_px, constant Uniforms& _203)
{
    return float4((((iso_px.xy - _203.u_view.xy) / _203.u_view.zw) * 2.0) - float2(1.0), iso_px.z, 1.0);
}

vertex main0_out main0(main0_in in [[stage_in]], constant Uniforms& _203 [[buffer(0)]], texture2d<float> tex0 [[texture(0)]], texture2d<float> u_lantern [[texture(1)]], texture2d<float> u_moon [[texture(2)]], texture2d<float> u_probes [[texture(3)]], sampler tex0Smplr [[sampler(0)]], sampler u_lanternSmplr [[sampler(1)]], sampler u_moonSmplr [[sampler(2)]], sampler u_probesSmplr [[sampler(3)]])
{
    main0_out out = {};
    float2 cell = fast::clamp(float2(in.corner.x + 0.5, 1.0 - in.corner.y), float2(0.015625, 0.009615384973585605621337890625), float2(0.984375, 0.990384638309478759765625));
    out.v_uv = ((float2(mod(in.style.x, 16.0), floor(in.style.x / 16.0) - 2.0) + cell) / float2(int2(tex0.get_width(), tex0.get_height()))) * float2(32.0, 52.0);
    float2 shape = float2((in.corner.x * 32.0) / 52.0, in.corner.y) * in.style.y;
    float t = _203.u_mood.x;
    float run = (-2.0) - in.style.w;
    float2 param = in.pos.xy * 37.0;
    float _1153 = hash(param);
    float own = _1153;
    float3 p = in.pos;
    float size = in.style.y;
    float2 way = float2(cos(in.style.z), sin(in.style.z));
    if (run > 0.0)
    {
        float s = fract(((t * run) / 1.2999999523162841796875) + own);
        float3 _1184 = p;
        float2 _1186 = _1184.xy + ((way * (s - 0.5)) * 1.2999999523162841796875);
        p.x = _1186.x;
        p.y = _1186.y;
        size *= (smoothstep(0.0, 0.25, s) * smoothstep(1.0, 0.75, s));
    }
    float2 _1202;
    if (run > 0.0)
    {
        float2 param_1 = (p.xy - ((way * t) * run)) * 1.89999997615814208984375;
        float param_2 = t * 1.2999999523162841796875;
        _1202 = waves(param_1, param_2) * 1.25;
    }
    else
    {
        float2 param_3 = p.xy;
        float param_4 = t;
        _1202 = waves(param_3, param_4);
    }
    float2 slope = _1202;
    float3 normal = fast::normalize(float3(-slope, 1.0));
    float3 view = float3(-0.611999988555908203125, -0.611999988555908203125, 0.5);
    float3 ray = reflect(-view, normal);
    float3 still = float3(0.611999988555908203125, 0.611999988555908203125, 0.5);
    float2 swerve = float2(dot(ray - still, float3(0.707099974155426025390625, -0.707099974155426025390625, 0.0)), dot(ray - still, float3(0.707099974155426025390625, 0.707099974155426025390625, 0.0)));
    float2 from_moon = float2(in.color.x - in.color.y, (in.color.x + in.color.y) * 0.5) * 0.707099974155426025390625;
    float2 param_5 = from_moon + (swerve * float2(0.25, 0.4000000059604644775390625));
    float disc = moon_face(param_5);
    float below = (-from_moon.y) - 1.25;
    float spark = ((smoothstep(1.0, 0.5, abs(from_moon.x + (swerve.x * 1.5)) / fast::max(1.0 - (0.25 * below), 0.20000000298023223876953125)) * smoothstep(0.0, 0.20000000298023223876953125, below)) * smoothstep(2.400000095367431640625, 0.800000011920928955078125, below)) * smoothstep(-0.119999997317790985107421875, 0.039999999105930328369140625, swerve.y);
    float2 param_6 = p.xy + (swerve * 0.699999988079071044921875);
    float tree = mirrored(param_6, u_moon, u_moonSmplr);
    float moon = fast::max(disc, spark) * in.color.z;
    if (moon > 0.0)
    {
        float3 param_7 = p;
        moon *= ((moon_seen(param_7, u_moon, u_moonSmplr) * (1.0 - tree)) * fast::min(0.4000000059604644775390625 + _203.u_mood.y, 1.0));
    }
    float lamp = 0.0;
    float3 to = _203.u_light.xyz - p;
    float far = length(to);
    float reach = fast::max(1.0 - (far / fast::max(_203.u_light.w, 0.001000000047497451305389404296875)), 0.0);
    if (reach > 0.0)
    {
        float3 toward = to / float3(far);
        float toward_it = fast::max(dot(reflect(-view, fast::normalize(float3((-slope) * 1.60000002384185791015625, 1.0))), toward), 0.0);
        float3 param_8 = -toward;
        float param_9 = far;
        lamp = ((((powr(toward_it, 90.0) + (0.2199999988079071044921875 * powr(toward_it, 8.0))) + ((0.699999988079071044921875 * reach) * reach)) * fast::min(reach * 2.0, 1.0)) * lamp_seen(param_8, param_9, u_lantern, u_lanternSmplr)) * fast::min(in.color.z * 2.0, 1.0);
    }
    float slant = 1.0 - fast::max(dot(normal, view), 0.0);
    float3 sky = (((((float3(0.12999999523162841796875, 0.25, 0.4099999964237213134765625) * (0.4000000059604644775390625 + (0.60000002384185791015625 * _203.u_mood.y))) * (0.25 + ((2.599999904632568359375 * slant) * slant))) * (1.0 - (0.85000002384185791015625 * tree))) * fast::min(in.color.z * 2.0, 1.0)) * ((run > 0.0) ? 1.35000002384185791015625 : 1.0)) * _203.u_sky.xyz;
    float3 glint = ((float3(0.5, 0.62000000476837158203125, 0.7799999713897705078125) * _203.u_sky.xyz) * moon) + (((float3(1.0, 0.62000000476837158203125, 0.2700000107288360595703125) * _203.u_lamp.xyz) * fast::min(lamp, 1.0)) * (1.0 - (0.800000011920928955078125 * disc)));
    out.v_color = (sky * (1.0 - fast::min(moon + lamp, 1.0))) + glint;
    float3 param_10 = p + float3(0.0, 0.0, 0.300000011920928955078125);
    out.v_color += (probes(param_10, _203, u_probes, u_probesSmplr).xyz * 0.1500000059604644775390625);
    float3 param_11 = out.v_color;
    float3 param_12 = p;
    float3 param_13 = p;
    float3 param_14 = mist(param_11, param_12, _203, u_moon, u_moonSmplr);
    float param_15 = iso(param_13, _203).z;
    float param_16 = 0.819999992847442626953125;
    float3 _1518 = grade(param_14, param_15, param_16, _203);
    out.v_color = _1518;
    out.v_glow = smoothstep(0.300000011920928955078125, 0.89999997615814208984375, fast::max(moon * 0.60000002384185791015625, lamp)) * 0.14000000059604644775390625;
    size *= (0.819999992847442626953125 + (0.3400000035762786865234375 * fast::min(moon + lamp, 1.0)));
    float3 lean = fast::normalize(float3((-slope) * 4.5, 1.0));
    float spin = (-0.785399973392486572265625) + (0.800000011920928955078125 * sin((t * (0.25 + (0.5 * own))) + (own * 40.0)));
    float3 side = float3(cos(spin), sin(spin), 0.0);
    float3 u = fast::normalize(side - (lean * dot(side, lean)));
    float3 v = cross(lean, u);
    float2 across = float2(dot(u.xy, float2(0.707099974155426025390625, -0.707099974155426025390625)), (dot(u.xy, float2(0.707099974155426025390625)) * 0.5) + (u.z * 0.865999996662139892578125));
    float2 up = float2(dot(v.xy, float2(0.707099974155426025390625, -0.707099974155426025390625)), (dot(v.xy, float2(0.707099974155426025390625)) * 0.5) + (v.z * 0.865999996662139892578125));
    up.y = sqrt((up.y * up.y) + 0.0500000007450580596923828125);
    float3 param_17 = p;
    float3 at = iso(param_17, _203);
    float3 _1642 = at;
    float2 _1644 = _1642.xy + ((((across * shape.x) + ((up * (shape.y - (size * 0.5))) * (size / in.style.y))) * _203.u_player.w) * (size / in.style.y));
    at.x = _1644.x;
    at.y = _1644.y;
    at.z -= 0.007000000216066837310791015625;
    float3 param_18 = at;
    out.gl_Position = to_clip(param_18, _203);
    out.gl_Position.z = (out.gl_Position.z + out.gl_Position.w) * 0.5;       // Adjust clip-space for Metal
    out.gl_Position.y = -(out.gl_Position.y);    // Invert Y-axis for Metal
    return out;
}

//@ floating.frag ed188184e717bb90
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
    float ink = tex0.sample(tex0Smplr, in.v_uv).x;
    out.frag = float4(in.v_color * ink, in.v_glow * ink);
    return out;
}

//@ ui.vert 8ede5eb5c118c670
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
};

struct main0_out
{
    float2 v_uv [[user(locn0)]];
    float3 v_color [[user(locn1)]];
    float4 gl_Position [[position]];
};

struct main0_in
{
    float2 corner [[attribute(0)]];
    float3 pos [[attribute(1)]];
    float3 color [[attribute(2)]];
    float4 style [[attribute(3)]];
};

vertex main0_out main0(main0_in in [[stage_in]], constant Uniforms& _115 [[buffer(0)]], texture2d<float> tex0 [[texture(0)]], sampler tex0Smplr [[sampler(0)]])
{
    main0_out out = {};
    float2 cell = fast::clamp(float2(in.corner.x + 0.5, 1.0 - in.corner.y), float2(0.015625, 0.009615384973585605621337890625), float2(0.984375, 0.990384638309478759765625));
    out.v_uv = ((float2(mod(in.style.x, 16.0), floor(in.style.x / 16.0) - 2.0) + cell) / float2(int2(tex0.get_width(), tex0.get_height()))) * float2(32.0, 52.0);
    float2 shape = float2((in.corner.x * 32.0) / 52.0, in.corner.y) * in.style.y;
    out.v_color = in.color;
    float s = sin(in.style.z);
    float c = cos(in.style.z);
    out.gl_Position = float4((((in.pos.xy + (float2x2(float2(c, s), float2(-s, c)) * shape)) / _115.u_view.zw) * 2.0) - float2(1.0), in.pos.z, 1.0);
    out.gl_Position.z = (out.gl_Position.z + out.gl_Position.w) * 0.5;       // Adjust clip-space for Metal
    out.gl_Position.y = -(out.gl_Position.y);    // Invert Y-axis for Metal
    return out;
}

//@ ui.frag 36cf35a1282204e0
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
};

struct main0_out
{
    float4 frag [[color(0)]];
};

struct main0_in
{
    float2 v_uv [[user(locn0)]];
    float3 v_color [[user(locn1)]];
};

fragment main0_out main0(main0_in in [[stage_in]], texture2d<float> tex0 [[texture(0)]], sampler tex0Smplr [[sampler(0)]])
{
    main0_out out = {};
    float ink = tex0.sample(tex0Smplr, in.v_uv).x;
    if (ink < 0.25)
    {
        discard_fragment();
    }
    out.frag = float4(in.v_color, ink);
    return out;
}

