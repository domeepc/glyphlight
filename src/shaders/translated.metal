//@ solid.vert 3d2f2bda410acb8f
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
    float4 u_lamps[12];
    float4 u_rings[32];
    float4 u_plants;
    float4 u_treads[64];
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
float2 unturned(thread const float2& v, constant Uniforms& _37)
{
    return float2((v.x * _37.u_turn.x) + (v.y * _37.u_turn.y), (v.y * _37.u_turn.x) - (v.x * _37.u_turn.y));
}

static inline __attribute__((always_inline))
float3 iso(thread const float3& p, constant Uniforms& _37)
{
    float2 param = p.xy;
    float2 q = unturned(param, _37);
    float right = (q.x - q.y) * 0.707106769084930419921875;
    float away = (q.x + q.y) * 0.707106769084930419921875;
    float depth = ((((away * 0.865999996662139892578125) - (p.z * 0.5)) - _37.u_mood.w) / 40.0) * _37.u_tall.z;
    return float3(float2(right, (away * 0.5) + (p.z * 0.865999996662139892578125)) * _37.u_player.w, depth);
}

static inline __attribute__((always_inline))
float4 to_clip(thread const float3& iso_px, constant Uniforms& _37)
{
    return float4((((iso_px.xy - _37.u_view.xy) / _37.u_view.zw) * 2.0) - float2(1.0), iso_px.z, 1.0);
}

vertex main0_out main0(main0_in in [[stage_in]], constant Uniforms& _37 [[buffer(0)]])
{
    main0_out out = {};
    out.v_pos = in.pos;
    out.v_normal = in.normal;
    out.v_color = in.color;
    float3 _171;
    if (_37.u_grid.z > 1.5)
    {
        _171 = float3(in.pos.xy, (-0.4000000059604644775390625) - in.pos.z);
    }
    else
    {
        _171 = in.pos;
    }
    float3 param = _171;
    float3 param_1 = iso(param, _37);
    out.gl_Position = to_clip(param_1, _37);
    bool _194 = _37.u_grid.w > 1.5;
    bool _201;
    if (_194)
    {
        _201 = in.color.w < 16.0;
    }
    else
    {
        _201 = _194;
    }
    if (_201)
    {
        out.gl_Position = float4(2.0, 2.0, 2.0, 1.0);
    }
    out.gl_Position.z = (out.gl_Position.z + out.gl_Position.w) * 0.5;       // Adjust clip-space for Metal
    out.gl_Position.y = -(out.gl_Position.y);    // Invert Y-axis for Metal
    return out;
}

//@ solid.frag af33da69bc125bba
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
    float4 u_lamps[12];
    float4 u_rings[32];
    float4 u_plants;
    float4 u_treads[64];
};

constant spvUnsafeArray<int, 16> _279 = spvUnsafeArray<int, 16>({ 0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5 });
constant spvUnsafeArray<float4, 5> _1399 = spvUnsafeArray<float4, 5>({ float4(0.939999997615814208984375, 0.3400000035762786865234375, 0.89999997615814208984375, 0.699999988079071044921875), float4(0.2599999904632568359375, 0.9700000286102294921875, 2.2999999523162841796875, 1.2999999523162841796875), float4(-0.769999980926513671875, 0.63999998569488525390625, 3.400000095367431640625, 1.60000002384185791015625), float4(0.63999998569488525390625, -0.769999980926513671875, 4.599999904632568359375, 2.099999904632568359375), float4(-0.17000000178813934326171875, -0.980000019073486328125, 6.099999904632568359375, 2.400000095367431640625) });
constant spvUnsafeArray<float, 5> _1407 = spvUnsafeArray<float, 5>({ 0.0500000007450580596923828125, 0.064999997615814208984375, 0.054999999701976776123046875, 0.04500000178813934326171875, 0.02999999932944774627685546875 });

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
int2 moon_size(constant Uniforms& _347, texture2d<float> u_moon, sampler u_moonSmplr)
{
    return int2(u_moon.get_width(), u_moon.get_height()) / int2(1, (_347.u_snow.z > 0.5) ? 2 : 1);
}

static inline __attribute__((always_inline))
int2 held(thread const int2& from, constant Uniforms& _347, texture2d<float> u_moon, sampler u_moonSmplr)
{
    return (from + int2(_347.u_window.zw)) % moon_size(_347, u_moon, u_moonSmplr);
}

static inline __attribute__((always_inline))
float damp(thread const float2& p, constant Uniforms& _347, texture2d<float> u_moon, sampler u_moonSmplr)
{
    int2 at = int2(floor(p / float2(0.125))) - int2(_347.u_window.xy);
    bool _1482 = any(at < int2(0));
    bool _1490;
    if (!_1482)
    {
        _1490 = any(at >= moon_size(_347, u_moon, u_moonSmplr));
    }
    else
    {
        _1490 = _1482;
    }
    if (_1490)
    {
        return 0.0;
    }
    int2 param = at;
    return u_moon.read(uint2(held(param, _347, u_moon, u_moonSmplr)), 0).w;
}

static inline __attribute__((always_inline))
float bayer(thread const float2& at)
{
    int2 p = int2(mod(at, float2(4.0)));
    int i = p.x + (p.y * 4);
    return (float(_279[i]) + 0.5) / 16.0;
}

static inline __attribute__((always_inline))
float2 unturned(thread const float2& v, constant Uniforms& _347)
{
    return float2((v.x * _347.u_turn.x) + (v.y * _347.u_turn.y), (v.y * _347.u_turn.x) - (v.x * _347.u_turn.y));
}

static inline __attribute__((always_inline))
float3 iso(thread const float3& p, constant Uniforms& _347)
{
    float2 param = p.xy;
    float2 q = unturned(param, _347);
    float right = (q.x - q.y) * 0.707106769084930419921875;
    float away = (q.x + q.y) * 0.707106769084930419921875;
    float depth = ((((away * 0.865999996662139892578125) - (p.z * 0.5)) - _347.u_mood.w) / 40.0) * _347.u_tall.z;
    return float3(float2(right, (away * 0.5) + (p.z * 0.865999996662139892578125)) * _347.u_player.w, depth);
}

static inline __attribute__((always_inline))
float opened(thread const float3& p, constant Uniforms& _347)
{
    float within = 1.0 - smoothstep(_347.u_hole.z - fast::min(2.5, _347.u_hole.z * 0.4000000059604644775390625), _347.u_hole.z, length(p.xy - _347.u_hole.xy));
    return (_347.u_air.x * within) * smoothstep(_347.u_hole.w, _347.u_hole.w + 1.0, p.z);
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
    float _308 = hash(param);
    float2 param_1 = i + float2(1.0, 0.0);
    float _315 = hash(param_1);
    float2 param_2 = i + float2(0.0, 1.0);
    float _323 = hash(param_2);
    float2 param_3 = i + float2(1.0);
    float _328 = hash(param_3);
    return mix(mix(_308, _315, f.x), mix(_323, _328, f.x), f.y);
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
bool splashes(thread const float2& p, constant Uniforms& _347)
{
    bool _1542 = _347.u_open.w > 0.4000000059604644775390625;
    bool _1552;
    if (_1542)
    {
        float2 param = p;
        float param_1 = _347.u_open.w;
        _1552 = puddles(param, param_1) > 0.20000000298023223876953125;
    }
    else
    {
        _1552 = _1542;
    }
    return _1552;
}

static inline __attribute__((always_inline))
float3 rings(thread const float2& p, constant Uniforms& _347)
{
    float3 sum = float3(0.0);
    for (int i = 0; i < int(_347.u_snow.w); i++)
    {
        float4 r = _347.u_rings[i];
        float2 off = p - r.xy;
        float d = length(off);
        float behind = (r.z * 1.5) - d;
        bool _1591 = (behind < 0.0) || (behind > 1.60000002384185791015625);
        bool _1606;
        if (!_1591)
        {
            bool _1597 = r.w < 0.0;
            bool _1605;
            if (_1597)
            {
                float2 param = r.xy;
                _1605 = !splashes(param, _347);
            }
            else
            {
                _1605 = _1597;
            }
            _1606 = _1605;
        }
        else
        {
            _1606 = _1591;
        }
        if (_1606)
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
        float4 w = _1399[i];
        float2 param = (p * 0.449999988079071044921875) + float2(float(i) * 7.30000019073486328125);
        float bend = 1.60000002384185791015625 * _noise(param);
        slope += ((w.xy * _1407[i]) * cos((((dot(w.xy, p) * w.z) - (w.w * t)) + bend) + (float(i) * 1.89999997615814208984375)));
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
float tree_at(thread const int2& p, constant Uniforms& _347, texture2d<float> u_moon, sampler u_moonSmplr)
{
    int2 param = clamp(p - int2(_347.u_window.xy), int2(0), moon_size(_347, u_moon, u_moonSmplr) - int2(1));
    return u_moon.read(uint2(held(param, _347, u_moon, u_moonSmplr)), 0).z;
}

static inline __attribute__((always_inline))
float mirrored(thread const float2& q, constant Uniforms& _347, texture2d<float> u_moon, sampler u_moonSmplr)
{
    float2 at = (q / float2(0.125)) - float2(0.5);
    int2 i = int2(floor(at));
    float2 f = at - floor(at);
    int2 param = i;
    int2 param_1 = i + int2(1, 0);
    int2 param_2 = i + int2(0, 1);
    int2 param_3 = i + int2(1);
    return mix(mix(tree_at(param, _347, u_moon, u_moonSmplr), tree_at(param_1, _347, u_moon, u_moonSmplr), f.x), mix(tree_at(param_2, _347, u_moon, u_moonSmplr), tree_at(param_3, _347, u_moon, u_moonSmplr), f.x), f.y);
}

static inline __attribute__((always_inline))
float4 probe(thread const int3& at, texture2d<float> u_probes, sampler u_probesSmplr)
{
    int2 xy = int2(mod(float2(at.xy), float2(48.0)));
    float4 t = u_probes.read(uint2(int2(xy.x + (48 * clamp(at.z, 0, 5)), xy.y)), 0);
    return float4(t.xyz * t.xyz, t.w);
}

static inline __attribute__((always_inline))
float4 fine_probes(thread const float3& p, texture2d<float> u_probes, sampler u_probesSmplr)
{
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
float4 deep_probes(thread const float3& p, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float3 at = (p / float3(2.0)) - float3(0.5);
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
float4 probes(thread const float3& p, thread const float3& n, constant Uniforms& _347, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float inside = 1.0 - smoothstep(10.0, 11.5, length(p.xy - _347.u_fx.zw));
    float4 none = float4(0.0, 0.0, 0.0, 1.0);
    if (_347.u_tall.w < 0.5)
    {
        float4 _1954;
        if (inside <= 0.0)
        {
            _1954 = none;
        }
        else
        {
            float3 param = p;
            _1954 = mix(none, fine_probes(param, u_probes, u_probesSmplr), float4(inside));
        }
        return _1954;
    }
    inside *= (1.0 - smoothstep(2.5, 3.2999999523162841796875, p.z));
    float2 off = abs(p.xy - _347.u_fx.zw);
    float edge = 1.0 - smoothstep(26.0, 30.0, fast::max(off.x, off.y));
    float4 _2000;
    if ((inside < 1.0) && (edge > 0.0))
    {
        float3 param_1 = p + (n * 0.699999988079071044921875);
        _2000 = mix(none, deep_probes(param_1, u_probes, u_probesSmplr), float4(edge));
    }
    else
    {
        _2000 = none;
    }
    float4 far = _2000;
    float4 _2018;
    if (inside > 0.0)
    {
        float3 param_2 = p;
        _2018 = mix(far, fine_probes(param_2, u_probes, u_probesSmplr), float4(inside));
    }
    else
    {
        _2018 = far;
    }
    return _2018;
}

static inline __attribute__((always_inline))
float open_sky(thread const float3& p, thread const float3& n, constant Uniforms& _347, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float3 param = p + (n * 0.300000011920928955078125);
    float3 param_1 = n;
    return smoothstep(0.300000011920928955078125, 0.699999988079071044921875, probes(param, param_1, _347, u_probes, u_probesSmplr).w);
}

static inline __attribute__((always_inline))
float2 turned(thread const float2& v, constant Uniforms& _347)
{
    return float2((v.x * _347.u_turn.x) - (v.y * _347.u_turn.y), (v.x * _347.u_turn.y) + (v.y * _347.u_turn.x));
}

static inline __attribute__((always_inline))
float2 toward_at(thread const float3& dir)
{
    return (float2(precise::atan2(dir.y, dir.x) / 6.283185482025146484375, 0.5 + ((0.5 * sign(dir.z)) * sqrt(abs(dir.z)))) * float2(256.0, 64.0)) - float2(0.5);
}

static inline __attribute__((always_inline))
float4 map_at(thread const float2& at, thread const int& map, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    int2 p = int2(int(mod(at.x, 256.0)), int(fast::clamp(at.y, 0.0, 63.0) + (float(map) * 64.0)));
    return u_lantern.read(uint2(p), 0);
}

static inline __attribute__((always_inline))
float sixteen(thread const float2& rg)
{
    return ((rg.x * 65280.0) + (rg.y * 255.0)) / 65535.0;
}

static inline __attribute__((always_inline))
float2 held_at(thread const float2& at, thread const int& map, thread const float& far, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float2 param = at;
    int param_1 = map;
    float4 t = map_at(param, param_1, u_lantern, u_lanternSmplr);
    float2 param_2 = t.xy;
    float2 param_3 = t.zw;
    return float2(sixteen(param_2), sixteen(param_3)) * far;
}

static inline __attribute__((always_inline))
float past(thread const float2& at, thread const float& d, thread const int& map, thread const float& far, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float2 param = at;
    int param_1 = map;
    float param_2 = far;
    float b = held_at(param, param_1, param_2, u_lantern, u_lanternSmplr).x;
    return 1.0 - smoothstep(b + 0.0500000007450580596923828125, b + 0.300000011920928955078125, d);
}

static inline __attribute__((always_inline))
float3 glints(thread const float3& p, thread const float3& n, thread const float3& view, thread const float& sharp, constant Uniforms& _347, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float3 sum = float3(0.0);
    for (int i = 0; i < int(_347.u_air.z); i++)
    {
        float4 at = _347.u_lamps[2 * i];
        float4 colour = _347.u_lamps[(2 * i) + 1];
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
            float3 param = -toward;
            float2 param_1 = toward_at(param);
            float param_2 = d;
            int param_3 = i + 1;
            float param_4 = colour.w;
            sum += ((colour.xyz * shine) * past(param_1, param_2, param_3, param_4, u_lantern, u_lanternSmplr));
        }
    }
    return sum;
}

static inline __attribute__((always_inline))
float under_moon(thread const int2& at, thread const float& z, constant Uniforms& _347, texture2d<float> u_moon, sampler u_moonSmplr)
{
    int2 param = at;
    float2 param_1 = u_moon.read(uint2(held(param, _347, u_moon, u_moonSmplr)), 0).xy;
    float low = (sixteen(param_1) * _347.u_tall.x) + (-2.0);
    return smoothstep(-0.300000011920928955078125, -0.0599999986588954925537109375, z - low);
}

static inline __attribute__((always_inline))
float moon_seen(thread const float3& p, constant Uniforms& _347, texture2d<float> u_moon, sampler u_moonSmplr)
{
    float2 at = ((p.xy - ((_347.u_toward.xy / float2(_347.u_toward.z)) * p.z)) / float2(0.125)) - float2(0.5);
    int2 i = int2(floor(at)) - int2(_347.u_window.xy);
    bool _1118 = any(i < int2(0));
    bool _1128;
    if (!_1118)
    {
        _1128 = any((i + int2(1)) >= moon_size(_347, u_moon, u_moonSmplr));
    }
    else
    {
        _1128 = _1118;
    }
    if (_1128)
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
    return mix(mix(under_moon(param, param_1, _347, u_moon, u_moonSmplr), under_moon(param_2, param_3, _347, u_moon, u_moonSmplr), f.x), mix(under_moon(param_4, param_5, _347, u_moon, u_moonSmplr), under_moon(param_6, param_7, _347, u_moon, u_moonSmplr), f.x), f.y);
}

static inline __attribute__((always_inline))
float cloud(thread const float2& p, constant Uniforms& _347)
{
    float2 q = (p - (float2(0.3499999940395355224609375, 0.20000000298023223876953125) * _347.u_mood.x)) - (_347.u_wind.zw * 0.60000002384185791015625);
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
float4 past_pane(thread const int2& at, thread const float& z, constant Uniforms& _347, texture2d<float> u_moon, sampler u_moonSmplr)
{
    int2 param = at;
    float4 t = u_moon.read(uint2((held(param, _347, u_moon, u_moonSmplr) + int2(0, moon_size(_347, u_moon, u_moonSmplr).y))), 0);
    float2 param_1 = t.xy;
    float pane = (sixteen(param_1) * _347.u_tall.x) + (-2.0);
    float below = 1.0 - smoothstep(-0.300000011920928955078125, -0.0599999986588954925537109375, z - pane);
    float2 param_2 = t.zw;
    return float4(mix(float3(1.0), dye(param_2), float3(below)), below);
}

static inline __attribute__((always_inline))
float4 moon_stained(thread const float3& p, constant Uniforms& _347, texture2d<float> u_moon, sampler u_moonSmplr)
{
    if (_347.u_snow.z < 0.5)
    {
        return float4(1.0, 1.0, 1.0, 0.0);
    }
    float2 at = ((p.xy - ((_347.u_toward.xy / float2(_347.u_toward.z)) * p.z)) / float2(0.125)) - float2(0.5);
    int2 i = int2(floor(at)) - int2(_347.u_window.xy);
    bool _1254 = any(i < int2(0));
    bool _1264;
    if (!_1254)
    {
        _1264 = any((i + int2(1)) >= moon_size(_347, u_moon, u_moonSmplr));
    }
    else
    {
        _1264 = _1254;
    }
    if (_1264)
    {
        return float4(1.0, 1.0, 1.0, 0.0);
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
    return mix(mix(past_pane(param, param_1, _347, u_moon, u_moonSmplr), past_pane(param_2, param_3, _347, u_moon, u_moonSmplr), float4(f.x)), mix(past_pane(param_4, param_5, _347, u_moon, u_moonSmplr), past_pane(param_6, param_7, _347, u_moon, u_moonSmplr), float4(f.x)), float4(f.y));
}

static inline __attribute__((always_inline))
float map_seen(thread const float3& dir, thread const float& d, thread const int& map, thread const float& far, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float3 param = dir;
    float2 at = toward_at(param);
    float2 mid = floor(at + float2(0.5));
    float2 param_1 = mid;
    int param_2 = map;
    float param_3 = far;
    float2 here = held_at(param_1, param_2, param_3, u_lantern, u_lanternSmplr);
    bool _580 = here.y < (far * 0.999000012874603271484375);
    bool _588;
    if (_580)
    {
        _588 = d > (here.y + 0.0500000007450580596923828125);
    }
    else
    {
        _588 = _580;
    }
    float through = _588 ? 0.4000000059604644775390625 : 1.0;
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
    float b = fast::min(here.x, fast::min(fast::min(held_at(param_4, param_5, param_6, u_lantern, u_lanternSmplr).x, held_at(param_7, param_8, param_9, u_lantern, u_lanternSmplr).x), fast::min(held_at(param_10, param_11, param_12, u_lantern, u_lanternSmplr).x, held_at(param_13, param_14, param_15, u_lantern, u_lanternSmplr).x)));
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
            seen += mix(mix(past(param_16, param_17, param_18, param_19, u_lantern, u_lanternSmplr), past(param_20, param_21, param_22, param_23, u_lantern, u_lanternSmplr), f.x), mix(past(param_24, param_25, param_26, param_27, u_lantern, u_lanternSmplr), past(param_28, param_29, param_30, param_31, u_lantern, u_lanternSmplr), f.x), f.y);
        }
    }
    return (seen / 9.0) * through;
}

static inline __attribute__((always_inline))
float lamp_seen(thread const float3& dir, thread const float& d, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float3 param = dir;
    float param_1 = d;
    int param_2 = 0;
    float param_3 = 16.0;
    return map_seen(param, param_1, param_2, param_3, u_lantern, u_lanternSmplr);
}

static inline __attribute__((always_inline))
float3 stained(thread const float3& dir, thread const float& d, thread const int& map, thread const float& far, constant Uniforms& _347, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    if (_347.u_snow.z < 0.5)
    {
        return float3(1.0);
    }
    float3 param = dir;
    float2 param_1 = floor(toward_at(param) + float2(0.5));
    int param_2 = (map + 6) + 1;
    float4 t = map_at(param_1, param_2, u_lantern, u_lanternSmplr);
    float2 param_3 = t.xy;
    float pane = sixteen(param_3);
    bool _810 = pane < 0.999000012874603271484375;
    bool _819;
    if (_810)
    {
        _819 = d > ((pane * far) + 0.0500000007450580596923828125);
    }
    else
    {
        _819 = _810;
    }
    float3 _820;
    if (_819)
    {
        float2 param_4 = t.zw;
        _820 = dye(param_4);
    }
    else
    {
        _820 = float3(1.0);
    }
    return _820;
}

static inline __attribute__((always_inline))
float3 lamps(thread const float3& p, thread const float3& n, constant Uniforms& _347, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float3 sum = float3(0.0);
    for (int i = 0; i < int(_347.u_air.z); i++)
    {
        float4 at = _347.u_lamps[2 * i];
        float4 colour = _347.u_lamps[(2 * i) + 1];
        float3 to = at.xyz - p;
        float d = length(to);
        if (d >= at.w)
        {
            continue;
        }
        float3 toward = to / float3(fast::max(d, 0.001000000047497451305389404296875));
        float square = fast::max(dot(n, toward), 0.0);
        float3 param = -toward;
        float param_1 = d - (0.20000000298023223876953125 * (1.0 - square));
        int param_2 = i + 1;
        float param_3 = colour.w;
        float seen = map_seen(param, param_1, param_2, param_3, u_lantern, u_lanternSmplr);
        float3 param_4 = -toward;
        float param_5 = d;
        int param_6 = i + 1;
        float param_7 = colour.w;
        sum += ((((colour.xyz * powr(1.0 - (d / at.w), 1.7000000476837158203125)) * seen) * (0.3400000035762786865234375 + (0.660000026226043701171875 * square))) * stained(param_4, param_5, param_6, param_7, _347, u_lantern, u_lanternSmplr));
    }
    return sum;
}

static inline __attribute__((always_inline))
float3 lit(thread const float3& p, thread const float3& n, thread const float3& albedo, constant Uniforms& _347, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_moon, sampler u_moonSmplr, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float3 param = p + (n * 0.300000011920928955078125);
    float3 param_1 = n;
    float4 around = probes(param, param_1, _347, u_probes, u_probesSmplr);
    float facing = fast::max(dot(n, _347.u_toward.xyz), 0.0);
    float _2131;
    if (facing > 0.0)
    {
        float3 param_2 = p;
        _2131 = moon_seen(param_2, _347, u_moon, u_moonSmplr) * facing;
    }
    else
    {
        _2131 = 0.0;
    }
    float direct = _2131;
    if (_347.u_toward.w > 0.0)
    {
        float2 param_3 = p.xy;
        direct *= (1.0 - (_347.u_toward.w * cloud(param_3, _347)));
    }
    float3 param_4 = p;
    float3 moon = ((float3(0.300000011920928955078125, 0.4199999868869781494140625, 0.7200000286102294921875) * _347.u_mood.y) * ((_347.u_open.xyz * (0.4000000059604644775390625 * around.w)) + ((_347.u_direct.xyz * (0.60000002384185791015625 * direct)) * moon_stained(param_4, _347, u_moon, u_moonSmplr).xyz))) * _347.u_sky.xyz;
    float3 to = _347.u_light.xyz - p;
    float d = length(to);
    float reach = fast::max(1.0 - (d / fast::max(_347.u_light.w, 0.001000000047497451305389404296875)), 0.0);
    float3 lamp = float3(0.0);
    if (reach > 0.0)
    {
        float3 toward = to / float3(fast::max(d, 0.001000000047497451305389404296875));
        float square = fast::max(dot(n, toward), 0.0);
        float3 param_5 = -toward;
        float param_6 = d - (0.20000000298023223876953125 * (1.0 - square));
        float seen = lamp_seen(param_5, param_6, u_lantern, u_lanternSmplr);
        float3 param_7 = -toward;
        float param_8 = d;
        int param_9 = 0;
        float param_10 = 16.0;
        lamp = ((((float3(2.2999999523162841796875, 1.37999999523162841796875, 0.60000002384185791015625) * _347.u_lamp.xyz) * powr(reach, 1.7000000476837158203125)) * ((0.119999997317790985107421875 * around.w) + (0.87999999523162841796875 * seen))) * (0.3400000035762786865234375 + (0.660000026226043701171875 * square))) * stained(param_7, param_8, param_9, param_10, _347, u_lantern, u_lanternSmplr);
    }
    float3 dread = float3(0.1599999964237213134765625, 0.0, 0.0) * _347.u_mood.z;
    float3 param_11 = p;
    float3 param_12 = n;
    return albedo * ((((moon + lamp) + lamps(param_11, param_12, _347, u_lantern, u_lanternSmplr)) + dread) + (around.xyz * 1.7999999523162841796875));
}

static inline __attribute__((always_inline))
float3 water(thread const float2& local, constant Uniforms& _347, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_moon, sampler u_moonSmplr, texture2d<float> u_probes, sampler u_probesSmplr, thread float3& v_pos)
{
    float t = _347.u_mood.x;
    float2 param = v_pos.xy;
    float3 ring = rings(param, _347);
    float2 param_1 = v_pos.xy;
    float param_2 = t;
    float2 slope = waves(param_1, param_2) + ring.xy;
    float2 param_3 = local;
    float2 lies = unturned(param_3, _347);
    float2 param_4 = slope;
    float2 ripple = unturned(param_4, _347);
    float2 view = float2(lies.x - lies.y, (lies.x + lies.y) * 0.5) * 0.707099974155426025390625;
    float2 param_5 = (view + (float2(0.300000011920928955078125, -0.300000011920928955078125) * ripple.x)) + (float2(-0.20000000298023223876953125, 0.4000000059604644775390625) * ripple.y);
    float moon = (1.7999999523162841796875 * moon_face(param_5)) * _347.u_direct.w;
    float2 param_6 = v_pos.xy + (slope * 2.0);
    float tree = mirrored(param_6, _347, u_moon, u_moonSmplr);
    float3 sky = ((float3(0.04500000178813934326171875, 0.085000000894069671630859375, 0.1500000059604644775390625) * (0.4000000059604644775390625 + (0.60000002384185791015625 * _347.u_mood.y))) * (1.0 + (2.0 * dot(ripple, float2(0.699999988079071044921875))))) * _347.u_sky.xyz;
    if (_347.u_tall.w > 0.5)
    {
        float3 param_7 = v_pos;
        float3 param_8 = float3(0.0, 0.0, 1.0);
        sky *= (0.07999999821186065673828125 + (0.920000016689300537109375 * open_sky(param_7, param_8, _347, u_probes, u_probesSmplr)));
    }
    float3 glow = (((float3(0.12999999523162841796875, 0.180000007152557373046875, 0.2599999904632568359375) * moon) * (0.4000000059604644775390625 + _347.u_mood.y)) * (1.0 - tree)) * _347.u_sky.xyz;
    float3 face = fast::normalize(float3(-slope, 1.0));
    float2 param_9 = float2(-0.611999988555908203125);
    float3 param_10 = v_pos;
    float3 param_11 = face;
    float3 param_12 = float3(turned(param_9, _347), 0.5);
    float param_13 = 50.0;
    float3 shone = glints(param_10, param_11, param_12, param_13, _347, u_lantern, u_lanternSmplr) * 0.119999997317790985107421875;
    float3 param_14 = v_pos;
    float3 param_15 = float3(0.0, 0.0, 1.0);
    float3 param_16 = float3(0.5);
    float3 light = lit(param_14, param_15, param_16, _347, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr, u_probes, u_probesSmplr);
    return (((mix(sky, float3(0.008000000379979610443115234375, 0.01600000075995922088623046875, 0.0240000002086162567138671875), float3(tree)) + glow) + shone) + (light * 0.070000000298023223876953125)) + (((sky * 9.0) + (light * 1.2000000476837158203125)) * fast::max(ring.z, 0.0));
}

static inline __attribute__((always_inline))
float3 weathered(thread const float3& p, thread const float3& n, thread float3& albedo, thread const float& material, constant Uniforms& _347, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_moon, sampler u_moonSmplr, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float white = _347.u_snow.x;
    float wet = _347.u_open.w;
    if ((white <= 0.0) && (wet <= 0.0))
    {
        float3 param = p;
        float3 param_1 = n;
        float3 param_2 = albedo;
        return lit(param, param_1, param_2, _347, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr, u_probes, u_probesSmplr);
    }
    float3 param_3 = p;
    float3 param_4 = n;
    float open = open_sky(param_3, param_4, _347, u_probes, u_probesSmplr);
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
    float3 c = lit(param_8, param_9, param_10, _347, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr, u_probes, u_probesSmplr);
    float peak = fast::max(c.x, fast::max(c.y, c.z));
    float over = fast::max(peak - 0.449999988079071044921875, 0.0);
    c *= mix(1.0, ((peak - over) + (over / (1.0 + (1.60000002384185791015625 * over)))) / fast::max(peak, 0.001000000047497451305389404296875), snow);
    if ((wet * up) <= 0.0)
    {
        return c;
    }
    float _2863;
    if (material == 3.0)
    {
        float2 param_11 = p.xy;
        float param_12 = wet;
        _2863 = puddles(param_11, param_12);
    }
    else
    {
        _2863 = 0.0;
    }
    float puddle = _2863;
    float3 _2877;
    if (puddle > 0.0)
    {
        float2 param_13 = p.xy;
        _2877 = rings(param_13, _347) * puddle;
    }
    else
    {
        _2877 = float3(0.0);
    }
    float3 ring = _2877;
    float2 param_14 = float2(-0.611999988555908203125);
    float3 view = fast::normalize(float3(turned(param_14, _347), 0.5));
    float2 param_15 = p.xy * 6.0;
    float2 param_16 = (p.xy * 6.0) + float2(40.0);
    float3 rough = float3(_noise(param_15), _noise(param_16), 0.5) - float3(0.5);
    float3 face = fast::normalize((n + ((rough * 0.5) * (1.0 - puddle))) - float3(ring.xy, 0.0));
    float2 param_17 = (p.xy * 2.0) + (float2(0.300000011920928955078125, 0.20000000298023223876953125) * _347.u_mood.x);
    float2 param_18 = p.xy * 9.0;
    float shine = 0.02999999932944774627685546875 + (((0.0900000035762786865234375 * puddle) * _noise(param_17)) * (0.4000000059604644775390625 + (1.2000000476837158203125 * _noise(param_18))));
    float3 sheen = (((((float3(0.550000011920928955078125, 0.75, 1.10000002384185791015625) * shine) * _347.u_mood.y) * _347.u_sky.xyz) * _347.u_open.xyz) * wet) * up;
    float bright = fast::max(sheen.x, fast::max(sheen.y, sheen.z));
    c += (sheen / float3(1.0 + (bright * 7.0)));
    c += (((c * 4.0) + (((float3(0.2800000011920928955078125, 0.37999999523162841796875, 0.560000002384185791015625) * _347.u_mood.y) * _347.u_sky.xyz) * _347.u_open.xyz)) * fast::max(ring.z, 0.0));
    float3 param_19 = p;
    float3 param_20 = face;
    float3 param_21 = view;
    float param_22 = mix(12.0, 60.0, puddle);
    c += (((glints(param_19, param_20, param_21, param_22, _347, u_lantern, u_lanternSmplr) * (0.100000001490116119384765625 + (0.25 * puddle))) * wet) * up);
    float3 to = _347.u_light.xyz - p;
    float d = length(to);
    float reach = fast::max(1.0 - (d / fast::max(_347.u_light.w, 0.001000000047497451305389404296875)), 0.0);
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
        c += ((((((float3(2.2999999523162841796875, 1.37999999523162841796875, 0.60000002384185791015625) * _347.u_lamp.xyz) * glint) * lamp_seen(param_23, param_24, u_lantern, u_lanternSmplr)) * wet) * up) * stained(param_25, param_26, param_27, param_28, _347, u_lantern, u_lanternSmplr));
    }
    return c;
}

static inline __attribute__((always_inline))
float bank(thread float2& p, constant Uniforms& _347)
{
    float t = _347.u_mood.x;
    p -= (_347.u_wind.zw * 0.4000000059604644775390625);
    float2 param = (p * 0.300000011920928955078125) + (float2(0.1599999964237213134765625, 0.0500000007450580596923828125) * t);
    float2 param_1 = (p * 0.949999988079071044921875) - (float2(0.0500000007450580596923828125, 0.10999999940395355224609375) * t);
    return smoothstep(0.4600000083446502685546875, 0.800000011920928955078125, (_noise(param) * 0.699999988079071044921875) + (_noise(param_1) * 0.300000011920928955078125));
}

static inline __attribute__((always_inline))
float3 mist(thread const float3& c, thread const float3& p, constant Uniforms& _347, texture2d<float> u_moon, sampler u_moonSmplr, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float t = _347.u_mood.x;
    float2 param = p.xy;
    float _2458 = bank(param, _347);
    float low = _2458 * (1.0 - smoothstep(0.1500000059604644775390625, 1.10000002384185791015625, p.z));
    float2 param_1 = ((((p.xy - (_347.u_wind.zw * 0.4000000059604644775390625)) + float2(p.z * 0.699999988079071044921875)) * 0.10999999940395355224609375) - (float2(0.04500000178813934326171875, 0.0199999995529651641845703125) * t)) + float2(31.0);
    float high = smoothstep(0.5, 0.89999997615814208984375, _noise(param_1)) * (1.0 - smoothstep(1.0, 3.5, p.z));
    float _2498;
    if (_347.u_tall.w > 0.5)
    {
        float3 param_2 = p + float3(0.0, 0.0, 0.300000011920928955078125);
        float3 param_3 = float3(0.0, 0.0, 1.0);
        _2498 = probes(param_2, param_3, _347, u_probes, u_probesSmplr).w;
    }
    else
    {
        _2498 = 1.0;
    }
    float under = _2498;
    float2 param_4 = p.xy;
    return c + ((((((float3(0.054999999701976776123046875, 0.085000000894069671630859375, 0.125) * _347.u_mood.y) * (low + (high * 0.550000011920928955078125))) * (1.0 + (1.60000002384185791015625 * damp(param_4, _347, u_moon, u_moonSmplr)))) * _347.u_sky.xyz) * _347.u_lamp.w) * under);
}

static inline __attribute__((always_inline))
float3 lamplit(thread const float3& c, thread const float3& p, constant Uniforms& _347, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_fog, sampler u_fogSmplr)
{
    if (_347.u_light.w <= 0.0)
    {
        return c;
    }
    float2 param = float2(1.22399997711181640625);
    float2 slant = turned(param, _347);
    float2 g = p.xy + (slant * p.z);
    float2 off = abs((g - _347.u_light.xy) - ((slant * 2.0) * 0.5));
    bool _2357 = fast::max(off.x, off.y) > 12.700000762939453125;
    bool _2364;
    if (!_2357)
    {
        _2364 = p.z >= 2.0;
    }
    else
    {
        _2364 = _2357;
    }
    if (_2364)
    {
        return c;
    }
    float4 at = u_fog.sample(u_fogSmplr, (g / float2(26.40000152587890625)), level(0.0));
    float h = (fast::max(p.z, 0.0) / 2.0) * 4.0;
    int i = int(h);
    float _2392;
    if (i < 3)
    {
        _2392 = at[i + 1];
    }
    else
    {
        _2392 = 0.0;
    }
    float s = mix(at[i], _2392, h - float(i));
    float3 from = p - _347.u_light.xyz;
    float d = fast::max(length(from), 0.001000000047497451305389404296875);
    float2 param_1 = g;
    float _2426 = bank(param_1, _347);
    float3 param_2 = from / float3(d);
    float param_3 = d;
    int param_4 = 0;
    float param_5 = 16.0;
    return c + (((((((float3(1.0, 0.699999988079071044921875, 0.4199999868869781494140625) * s) * s) * 1.10000002384185791015625) * (0.60000002384185791015625 + (0.800000011920928955078125 * _2426))) * _347.u_lamp.xyz) * _347.u_lamp.w) * stained(param_2, param_3, param_4, param_5, _347, u_lantern, u_lanternSmplr));
}

static inline __attribute__((always_inline))
float3 dust(thread const float3& p, constant Uniforms& _347, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_moon, sampler u_moonSmplr, texture2d<float> u_probes, sampler u_probesSmplr, thread float4& gl_FragCoord)
{
    float2 param = float2(-0.611999988555908203125);
    float3 view = fast::normalize(float3(turned(param, _347), 0.5));
    float2 param_1 = gl_FragCoord.xy + _347.u_grid.xy;
    float shift = bayer(param_1);
    int steps = (_347.u_snow.z > 0.5) ? 48 : 12;
    float far = 28.799999237060546875 / float(steps);
    float3 lit_air = float3(0.0);
    float _3189;
    for (int i = 0; i < steps; i++)
    {
        float3 q = p + ((view * (float(i) + shift)) * far);
        float thin = 1.0 - smoothstep(20.0, 32.0, q.z);
        if (thin <= 0.0)
        {
            break;
        }
        float3 param_2 = q;
        float4 pane = moon_stained(param_2, _347, u_moon, u_moonSmplr);
        bool _3182 = _347.u_tall.w > 0.5;
        bool _3188;
        if (_3182)
        {
            _3188 = pane.w < 1.0;
        }
        else
        {
            _3188 = _3182;
        }
        if (_3188)
        {
            float3 param_3 = q;
            float3 param_4 = float3(0.0);
            _3189 = 1.0 - smoothstep(0.0500000007450580596923828125, 0.5, probes(param_3, param_4, _347, u_probes, u_probesSmplr).w);
        }
        else
        {
            _3189 = 1.0;
        }
        float under = _3189;
        under = mix(under, 6.0, pane.w);
        if (under > 0.0)
        {
            float3 param_5 = q;
            float2 param_6 = (q.xy * 0.449999988079071044921875) + (float2(0.300000011920928955078125, -0.20000000298023223876953125) * q.z);
            lit_air += (pane.xyz * (((moon_seen(param_5, _347, u_moon, u_moonSmplr) * under) * thin) * (0.550000011920928955078125 + (0.89999997615814208984375 * _noise(param_6)))));
        }
    }
    if (_347.u_snow.z > 0.5)
    {
        lit_air *= (12.0 / float(steps));
    }
    float3 c = ((((float3(0.300000011920928955078125, 0.4199999868869781494140625, 0.7200000286102294921875) * _347.u_mood.y) * _347.u_direct.xyz) * _347.u_sky.xyz) * lit_air) * 0.0350000001490116119384765625;
    float _3318;
    for (int i_1 = 0; i_1 < int(_347.u_air.z); i_1++)
    {
        float4 at = _347.u_lamps[2 * i_1];
        float4 colour = _347.u_lamps[(2 * i_1) + 1];
        float3 off = (p + (view * fast::max(dot(at.xyz - p, view), 0.0))) - at.xyz;
        float d = length(off);
        float glow = fast::max(1.0 - (d / (at.w * 0.449999988079071044921875)), 0.0);
        if (glow <= 0.0)
        {
            continue;
        }
        if (d < 0.300000011920928955078125)
        {
            _3318 = 1.0;
        }
        else
        {
            float3 param_7 = off / float3(d);
            float2 param_8 = toward_at(param_7);
            float param_9 = d;
            int param_10 = i_1 + 1;
            float param_11 = colour.w;
            _3318 = past(param_8, param_9, param_10, param_11, u_lantern, u_lanternSmplr);
        }
        float seen = _3318;
        float3 param_12 = off / float3(fast::max(d, 0.001000000047497451305389404296875));
        float param_13 = d;
        int param_14 = i_1 + 1;
        float param_15 = colour.w;
        c += (((((((colour.xyz * glow) * glow) * glow) * (0.20000000298023223876953125 + (0.800000011920928955078125 * seen))) * 0.0900000035762786865234375) * _347.u_lamp.w) * stained(param_12, param_13, param_14, param_15, _347, u_lantern, u_lanternSmplr));
    }
    c *= _347.u_air.y;
    return c / float3(1.0 + (fast::max(c.x, fast::max(c.y, c.z)) * 2.0));
}

fragment main0_out main0(main0_in in [[stage_in]], constant Uniforms& _347 [[buffer(0)]], texture2d<float> u_lantern [[texture(0)]], texture2d<float> u_moon [[texture(1)]], texture2d<float> u_probes [[texture(2)]], texture2d<float> u_fog [[texture(3)]], sampler u_lanternSmplr [[sampler(0)]], sampler u_moonSmplr [[sampler(1)]], sampler u_probesSmplr [[sampler(2)]], sampler u_fogSmplr [[sampler(3)]], float4 gl_FragCoord [[position]])
{
    main0_out out = {};
    float material = floor(in.v_color.w + 0.5);
    bool mirror = _347.u_grid.z > 1.5;
    bool _3409 = _347.u_grid.z > 0.5;
    bool _3415;
    if (_3409)
    {
        _3415 = _347.u_grid.z < 2.5;
    }
    else
    {
        _3415 = _3409;
    }
    bool actor = _3415;
    float high = in.v_pos.z - (-0.20000000298023223876953125);
    bool fine = material >= 16.0;
    bool placed = _347.u_grid.w > 1.5;
    if (fine)
    {
        material -= 16.0;
    }
    bool _3438;
    if (fine)
    {
        _3438 = _347.u_grid.z < 0.5;
    }
    else
    {
        _3438 = fine;
    }
    bool _3444;
    if (_3438)
    {
        _3444 = _347.u_grid.w < 0.5;
    }
    else
    {
        _3444 = _3438;
    }
    if (_3444)
    {
        discard_fragment();
    }
    bool _3456;
    if (mirror)
    {
        _3456 = (high < 0.0) || (material == 2.0);
    }
    else
    {
        _3456 = mirror;
    }
    if (_3456)
    {
        discard_fragment();
    }
    if (mirror && (material == 3.0))
    {
        out.frag = float4(0.0);
        return out;
    }
    bool _3471 = material == 2.0;
    bool _3479;
    if (_3471)
    {
        float2 param = in.v_pos.xy;
        _3479 = damp(param, _347, u_moon, u_moonSmplr) < 0.5;
    }
    else
    {
        _3479 = _3471;
    }
    if (_3479)
    {
        discard_fragment();
    }
    bool _3485 = _347.u_turn.z > 0.0;
    bool _3499;
    if (_3485)
    {
        float2 param_1 = gl_FragCoord.xy + _347.u_grid.xy;
        _3499 = bayer(param_1) < _347.u_turn.z;
    }
    else
    {
        _3499 = _3485;
    }
    if (_3499)
    {
        discard_fragment();
    }
    bool _3509 = ((!actor) || placed) && (!mirror);
    bool _3515;
    if (_3509)
    {
        _3515 = _347.u_fx.y > 0.5;
    }
    else
    {
        _3515 = _3509;
    }
    bool _3521 = (_3515 && (material != 3.0)) && (material != 2.0);
    bool _3527;
    if (_3521)
    {
        _3527 = in.v_pos.z > 0.25;
    }
    else
    {
        _3527 = _3521;
    }
    if (_3527)
    {
        float3 param_2 = in.v_pos;
        float3 here = iso(param_2, _347);
        float3 param_3 = _347.u_player.xyz + float3(0.0, 0.0, 0.800000011920928955078125);
        float3 him = iso(param_3, _347);
        float2 off = (here.xy - him.xy) / float2(_347.u_player.w);
        float hole = 1.0 - smoothstep(1.2000000476837158203125, 2.2999999523162841796875, length(off * float2(0.85000002384185791015625, 0.800000011920928955078125)) / _347.u_fx.y);
        bool _3572 = here.z < (him.z - (0.01200000010430812835693359375 * _347.u_tall.z));
        bool _3586;
        if (_3572)
        {
            float2 param_4 = gl_FragCoord.xy + _347.u_grid.xy;
            _3586 = bayer(param_4) < (hole * 1.60000002384185791015625);
        }
        else
        {
            _3586 = _3572;
        }
        if (_3586)
        {
            discard_fragment();
        }
    }
    bool _3592 = _347.u_air.x > 0.0;
    bool _3599;
    if (_3592)
    {
        _3599 = (!actor) || placed;
    }
    else
    {
        _3599 = _3592;
    }
    bool _3602 = _3599 && (material != 2.0);
    bool _3617;
    if (_3602)
    {
        float2 param_5 = gl_FragCoord.xy + _347.u_grid.xy;
        float3 param_6 = in.v_pos;
        _3617 = bayer(param_5) < opened(param_6, _347);
    }
    else
    {
        _3617 = _3602;
    }
    if (_3617)
    {
        discard_fragment();
    }
    bool _3622 = material == 9.0;
    bool _3634;
    if (_3622)
    {
        float2 param_7 = gl_FragCoord.xy + _347.u_grid.xy;
        _3634 = bayer(param_7) > 0.4000000059604644775390625;
    }
    else
    {
        _3634 = _3622;
    }
    if (_3634)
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
            c = water(param_8, _347, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr, u_probes, u_probesSmplr, in.v_pos);
        }
        else
        {
            if (placed)
            {
                float3 param_9 = in.v_pos;
                float3 param_10 = fast::normalize(in.v_normal);
                float3 param_11 = in.v_color.xyz * 1.7000000476837158203125;
                float param_12 = material;
                float3 _3673 = weathered(param_9, param_10, param_11, param_12, _347, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr, u_probes, u_probesSmplr);
                c = _3673;
            }
            else
            {
                if (actor)
                {
                    float3 n = fast::normalize(in.v_normal);
                    float2 param_13 = float2(-0.61000001430511474609375);
                    float3 view = float3(turned(param_13, _347), 0.5);
                    float2 param_14 = n.xy;
                    float3 seen = float3(unturned(param_14, _347), n.z);
                    float deep = _347.u_snow.y;
                    float3 param_15 = in.v_pos;
                    float3 param_16 = n;
                    float3 param_17 = float3(1.2999999523162841796875);
                    float3 light = lit(param_15, param_16, param_17, _347, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr, u_probes, u_probesSmplr) + (float3(0.75, 0.85000002384185791015625, 1.0) * mix(0.14000000059604644775390625 + (0.23999999463558197021484375 * fast::max(dot(n, view), 0.0)), 0.0500000007450580596923828125 + (0.100000001490116119384765625 * fast::max(dot(n, view), 0.0)), deep));
                    float e = fast::max(light.x, fast::max(light.y, light.z));
                    float4 steps = float4(smoothstep(0.25, 0.449999988079071044921875, e), smoothstep(0.449999988079071044921875, 0.699999988079071044921875, e), smoothstep(0.699999988079071044921875, 1.0499999523162841796875, e), smoothstep(1.0499999523162841796875, 1.60000002384185791015625, e));
                    float level0 = mix(0.3400000035762786865234375 + (0.17000000178813934326171875 * dot(steps, float4(1.0))), 0.100000001490116119384765625 + dot(steps, float4(0.1599999964237213134765625, 0.2199999988079071044921875, 0.2599999904632568359375, 0.300000011920928955078125)), deep);
                    float facing = dot(seen, float3(-0.7200000286102294921875, 0.119999997317790985107421875, 0.680000007152557373046875));
                    level0 *= mix(0.579999983310699462890625 + (0.560000002384185791015625 * smoothstep(-0.300000011920928955078125, 0.949999988079071044921875, facing)), 0.1599999964237213134765625 + (1.2000000476837158203125 * smoothstep(0.0, 0.949999988079071044921875, facing)), deep);
                    c = ((in.v_color.xyz * light) / float3(e)) * level0;
                    float rim = smoothstep(0.550000011920928955078125, 0.25, dot(n, view)) * smoothstep(0.20000000298023223876953125, 0.5, dot(seen, float3(-0.60000002384185791015625, 0.60000002384185791015625, 0.5)));
                    c += (((float3(0.07999999821186065673828125, 0.12999999523162841796875, 0.2199999988079071044921875) * rim) * _347.u_sky.xyz) * (1.0 + (1.60000002384185791015625 * deep)));
                    c += float3(0.006000000052154064178466796875);
                }
                else
                {
                    float _3822;
                    if (material == 3.0)
                    {
                        float2 param_18 = in.v_pos.xy * 2.2999999523162841796875;
                        float2 param_19 = (in.v_pos.xy * 7.0) + float2(9.0);
                        _3822 = 0.3499999940395355224609375 + ((1.5 * _noise(param_18)) * _noise(param_19));
                    }
                    else
                    {
                        float2 param_20 = (in.v_pos.xy * 6.0) + float2(in.v_pos.z * 1.7000000476837158203125, in.v_pos.z * 5.0);
                        _3822 = 1.10000002384185791015625 + (1.0 * _noise(param_20));
                    }
                    float grain = _3822;
                    float3 n_1 = fast::normalize(in.v_normal);
                    if ((material == 8.0) || (material == 9.0))
                    {
                        float2 param_21 = float2(-0.61000001430511474609375);
                        if (dot(n_1, float3(turned(param_21, _347), 0.5)) < 0.0)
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
                        c = lit(param_23, param_24, param_25, _347, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr, u_probes, u_probesSmplr) + lit(param_26, param_27, param_28, _347, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr, u_probes, u_probesSmplr);
                        c /= float3(1.0 + (fast::max(c.x, fast::max(c.y, c.z)) * 0.89999997615814208984375));
                    }
                    else
                    {
                        float3 param_29 = in.v_pos;
                        float3 param_30 = n_1;
                        float3 param_31 = in.v_color.xyz * grain;
                        float param_32 = material;
                        float3 _3942 = weathered(param_29, param_30, param_31, param_32, _347, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr, u_probes, u_probesSmplr);
                        c = _3942;
                    }
                }
            }
        }
    }
    if ((!actor) || placed)
    {
        float3 param_33 = c;
        float3 param_34 = in.v_pos;
        c = mist(param_33, param_34, _347, u_moon, u_moonSmplr, u_probes, u_probesSmplr);
    }
    if (((!actor) || placed) && (material != 6.0))
    {
        float3 param_35 = c;
        float3 param_36 = in.v_pos;
        c = lamplit(param_35, param_36, _347, u_lantern, u_lanternSmplr, u_fog, u_fogSmplr);
    }
    bool _3970 = _347.u_air.y > 0.0;
    bool _3976;
    if (_3970)
    {
        _3976 = _347.u_grid.z < 0.5;
    }
    else
    {
        _3976 = _3970;
    }
    bool _3982;
    if (_3976)
    {
        _3982 = _347.u_grid.w < 0.5;
    }
    else
    {
        _3982 = _3976;
    }
    if (_3982)
    {
        float3 param_37 = in.v_pos;
        c += dust(param_37, _347, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr, u_probes, u_probesSmplr, gl_FragCoord);
    }
    bool _4003;
    if (actor)
    {
        _4003 = fast::max(c.x, fast::max(c.y, c.z)) == 0.0;
    }
    else
    {
        _4003 = actor;
    }
    bool shadow = _4003;
    bool _4016;
    if (shadow)
    {
        float2 param_38 = gl_FragCoord.xy + _347.u_grid.xy;
        _4016 = bayer(param_38) > 0.60000002384185791015625;
    }
    else
    {
        _4016 = shadow;
    }
    if (_4016)
    {
        discard_fragment();
    }
    if (mirror)
    {
        if (shadow)
        {
            discard_fragment();
        }
        float _4029;
        if (actor)
        {
            _4029 = mix(1.0, 0.60000002384185791015625, smoothstep(0.300000011920928955078125, 2.400000095367431640625, high));
        }
        else
        {
            _4029 = mix(0.800000011920928955078125, 0.300000011920928955078125, smoothstep(0.300000011920928955078125, 5.0, high));
        }
        out.frag = float4(c, _4029);
        return out;
    }
    out.frag = float4(c, (material + 1.0) / 16.0);
    return out;
}

//@ cells.vert 2c03dc635fddbcdd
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
    float4 u_lamps[12];
    float4 u_rings[32];
    float4 u_plants;
    float4 u_treads[64];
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

//@ cells.frag 3663a536ce37c0e0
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
    float4 u_lamps[12];
    float4 u_rings[32];
    float4 u_plants;
    float4 u_treads[64];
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
float3 grade(thread float3& c, thread const float& depth, thread const float& fade, constant Uniforms& _84)
{
    float far = smoothstep(0.02999999932944774627685546875, 0.2599999904632568359375, depth);
    float near = smoothstep(0.0, -0.180000007152557373046875, depth);
    float grey = dot(c, float3(0.300000011920928955078125, 0.550000011920928955078125, 0.1500000059604644775390625));
    c = mix(c, (((float3(0.02999999932944774627685546875, 0.0579999983310699462890625, 0.100000001490116119384765625) * _84.u_mood.y) * _84.u_air.w) + (float3(0.300000011920928955078125, 0.4199999868869781494140625, 0.62000000476837158203125) * grey)) * _84.u_sky.xyz, float3(far * 0.64999997615814208984375));
    c = fast::max(mix(float3(grey), c, float3(1.0 + (near * 0.300000011920928955078125))), float3(0.0)) * (1.0 - (near * 0.119999997317790985107421875));
    float3 past = float3(0.085000000894069671630859375, 0.085000000894069671630859375, 0.078000001609325408935546875) + (float3(0.980000019073486328125, 0.949999988079071044921875, 0.839999973773956298828125) * dot(c, float3(0.300000011920928955078125, 0.550000011920928955078125, 0.1500000059604644775390625)));
    return mix(c, past, float3(_84.u_fx.x * fade));
}

fragment main0_out main0(constant Uniforms& _84 [[buffer(0)]], texture2d<float> tex0 [[texture(0)]], texture2d<float> tex1 [[texture(1)]], texture2d<float> tex2 [[texture(2)]], sampler tex0Smplr [[sampler(0)]], sampler tex1Smplr [[sampler(1)]], sampler tex2Smplr [[sampler(2)]], float4 gl_FragCoord [[position]])
{
    main0_out out = {};
    float2 at = (gl_FragCoord.xy + _84.u_cell.zw) / _84.u_cell.xy;
    int2 cell = int2(floor(at));
    float4 c = tex1.read(uint2(cell), 0);
    if (c.w < 0.00999999977648258209228515625)
    {
        discard_fragment();
    }
    out.gl_FragDepth = tex2.read(uint2(cell), 0).x;
    float2 id = _84.u_grid.xy + float2(cell);
    float peak = fast::max(fast::max(c.x, c.y), fast::max(c.z, 9.9999997473787516355514526367188e-05));
    float bright = powr(fast::min(peak, 1.0), 0.60000002384185791015625);
    float2 param = id;
    float _230 = hash(param);
    float x = (bright * 16.0) + ((_230 - 0.5) * 3.0);
    float material = floor((c.w * 16.0) + 0.5) - 1.0;
    float row = ((24.0 + material) - float(material >= 7.0)) - float(material == 9.0);
    float2 in_cell = fract(at);
    float2 glyph = float2(in_cell.x, 1.0 - in_cell.y);
    float inside = 1.0;
    if (_84.u_turn.w > 0.0)
    {
        float size = 1.0 - ((_84.u_turn.w * 0.4000000059604644775390625) * (1.0 - bright));
        float2 param_1 = id + float2(7.0);
        float _295 = hash(param_1);
        glyph = (((glyph - float2(0.5)) / float2(size)) + float2(0.5)) + float2(0.0, ((_295 - 0.5) * 0.1599999964237213134765625) * _84.u_turn.w);
        bool _308 = all(glyph >= float2(0.0));
        bool _315;
        if (_308)
        {
            _315 = all(glyph <= float2(1.0));
        }
        else
        {
            _315 = _308;
        }
        inside = float(_315);
    }
    float2 to_uv = float2(32.0, 52.0) / float2(int2(tex0.get_width(), tex0.get_height()));
    float lod = log2(fast::max(32.0 / _84.u_cell.x, 52.0 / _84.u_cell.y));
    float2 levels = fast::clamp(float2(floor(x)) + float2(0.0, 1.0), float2(0.0), float2(15.0));
    float ink = mix(tex0.sample(tex0Smplr, ((float2(levels.x, row) + glyph) * to_uv), level(lod)).x, tex0.sample(tex0Smplr, ((float2(levels.y, row) + glyph) * to_uv), level(lod)).x, smoothstep(0.75, 1.0, fract(x)));
    ink *= inside;
    if (material == 2.0)
    {
        ink *= 0.449999988079071044921875;
    }
    float3 color = (fast::min(c.xyz, float3(1.0)) * 0.2199999988079071044921875) + (((c.xyz / float3(peak)) * bright) * ink);
    float wash = _84.u_turn.w;
    if (wash > 0.0)
    {
        color = ((fast::min(c.xyz, float3(1.0)) * mix(0.2199999988079071044921875, 0.699999988079071044921875, wash)) + ((((c.xyz / float3(peak)) * bright) * ink) * (1.0 - (0.64999997615814208984375 * wash)))) + ((float3(0.00999999977648258209228515625, 0.01600000075995922088623046875, 0.0280000008642673492431640625) * wash) * _84.u_sky.xyz);
    }
    float glows = float(material == 6.0);
    float3 param_2 = color;
    float param_3 = ((out.gl_FragDepth * 2.0) - 1.0) * _84.u_tall.y;
    float param_4 = 0.819999992847442626953125;
    float3 _462 = grade(param_2, param_3, param_4, _84);
    out.frag = float4(_462, glows);
    return out;
}

//@ letters.vert 4e79251780bad52e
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
    float4 u_lamps[12];
    float4 u_rings[32];
    float4 u_plants;
    float4 u_treads[64];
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

//@ letters.frag 811606f097f4ef78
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
    float4 u_lamps[12];
    float4 u_rings[32];
    float4 u_plants;
    float4 u_treads[64];
};

constant spvUnsafeArray<float4, 5> _375 = spvUnsafeArray<float4, 5>({ float4(0.939999997615814208984375, 0.3400000035762786865234375, 0.89999997615814208984375, 0.699999988079071044921875), float4(0.2599999904632568359375, 0.9700000286102294921875, 2.2999999523162841796875, 1.2999999523162841796875), float4(-0.769999980926513671875, 0.63999998569488525390625, 3.400000095367431640625, 1.60000002384185791015625), float4(0.63999998569488525390625, -0.769999980926513671875, 4.599999904632568359375, 2.099999904632568359375), float4(-0.17000000178813934326171875, -0.980000019073486328125, 6.099999904632568359375, 2.400000095367431640625) });
constant spvUnsafeArray<float, 5> _384 = spvUnsafeArray<float, 5>({ 0.0500000007450580596923828125, 0.064999997615814208984375, 0.054999999701976776123046875, 0.04500000178813934326171875, 0.02999999932944774627685546875 });
constant spvUnsafeArray<float2, 6> _842 = spvUnsafeArray<float2, 6>({ float2(1.0, 0.0), float2(0.0, 1.0), float2(1.0), float2(-1.0, 1.0), float2(2.0, 0.0), float2(0.0, 2.0) });

struct main0_out
{
    float4 frag [[color(0)]];
    float gl_FragDepth [[depth(any)]];
};

static inline __attribute__((always_inline))
bool on_water(constant Uniforms& _192, thread float4& gl_FragCoord, texture2d<float> tex4, sampler tex4Smplr)
{
    float2 size = round((float2(6.0, 10.0) * _192.u_view.w) / float2(720.0)) * _192.u_view.z;
    int2 at = int2((gl_FragCoord.xy + mod(_192.u_view.xy, size)) / size);
    return (floor((tex4.read(uint2(at), 0).w * 16.0) + 0.5) - 1.0) == 2.0;
}

static inline __attribute__((always_inline))
float2 turned(thread const float2& v, constant Uniforms& _192)
{
    return float2((v.x * _192.u_turn.x) - (v.y * _192.u_turn.y), (v.x * _192.u_turn.y) + (v.y * _192.u_turn.x));
}

static inline __attribute__((always_inline))
float3 afloat(thread float2& px, constant Uniforms& _192)
{
    px = (px + _192.u_view.xy) / float2(_192.u_player.w);
    float away = 2.0 * (px.y - (-0.17319999635219573974609375));
    float2 param = float2(away + px.x, away - px.x) * 0.707106769084930419921875;
    return float3(turned(param, _192), -0.20000000298023223876953125);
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
    float _153 = hash(param);
    float2 param_1 = i + float2(1.0, 0.0);
    float _160 = hash(param_1);
    float2 param_2 = i + float2(0.0, 1.0);
    float _168 = hash(param_2);
    float2 param_3 = i + float2(1.0);
    float _173 = hash(param_3);
    return mix(mix(_153, _160, f.x), mix(_168, _173, f.x), f.y);
}

static inline __attribute__((always_inline))
float2 waves(thread const float2& p, thread const float& t)
{
    float2 slope = float2(0.0);
    for (int i = 0; i < 5; i++)
    {
        float4 w = _375[i];
        float2 param = (p * 0.449999988079071044921875) + float2(float(i) * 7.30000019073486328125);
        float bend = 1.60000002384185791015625 * _noise(param);
        slope += ((w.xy * _384[i]) * cos((((dot(w.xy, p) * w.z) - (w.w * t)) + bend) + (float(i) * 1.89999997615814208984375)));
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
bool splashes(thread const float2& p, constant Uniforms& _192)
{
    bool _491 = _192.u_open.w > 0.4000000059604644775390625;
    bool _502;
    if (_491)
    {
        float2 param = p;
        float param_1 = _192.u_open.w;
        _502 = puddles(param, param_1) > 0.20000000298023223876953125;
    }
    else
    {
        _502 = _491;
    }
    return _502;
}

static inline __attribute__((always_inline))
float3 rings(thread const float2& p, constant Uniforms& _192)
{
    float3 sum = float3(0.0);
    for (int i = 0; i < int(_192.u_snow.w); i++)
    {
        float4 r = _192.u_rings[i];
        float2 off = p - r.xy;
        float d = length(off);
        float behind = (r.z * 1.5) - d;
        bool _543 = (behind < 0.0) || (behind > 1.60000002384185791015625);
        bool _558;
        if (!_543)
        {
            bool _549 = r.w < 0.0;
            bool _557;
            if (_549)
            {
                float2 param = r.xy;
                _557 = !splashes(param, _192);
            }
            else
            {
                _557 = _549;
            }
            _558 = _557;
        }
        else
        {
            _558 = _543;
        }
        if (_558)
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
float2 unturned(thread const float2& v, constant Uniforms& _192)
{
    return float2((v.x * _192.u_turn.x) + (v.y * _192.u_turn.y), (v.y * _192.u_turn.x) - (v.x * _192.u_turn.y));
}

static inline __attribute__((always_inline))
float3 iso(thread const float3& p, constant Uniforms& _192)
{
    float2 param = p.xy;
    float2 q = unturned(param, _192);
    float right = (q.x - q.y) * 0.707106769084930419921875;
    float away = (q.x + q.y) * 0.707106769084930419921875;
    float depth = ((((away * 0.865999996662139892578125) - (p.z * 0.5)) - _192.u_mood.w) / 40.0) * _192.u_tall.z;
    return float3(float2(right, (away * 0.5) + (p.z * 0.865999996662139892578125)) * _192.u_player.w, depth);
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
    bool _725 = c.w > 0.0;
    bool _733;
    if (_725)
    {
        float3 param = c.xyz;
        _733 = peak(param) > 0.0;
    }
    else
    {
        _733 = _725;
    }
    return _733;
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
float in_mirror(thread const float& sheet, thread const float& depth)
{
    return (sheet - 0.00150000001303851604461669921875) - (0.001000000047497451305389404296875 * (1.0 - fast::clamp(depth, 0.0, 1.0)));
}

static inline __attribute__((always_inline))
float3 grade(thread float3& c, thread const float& depth, thread const float& fade, constant Uniforms& _192)
{
    float far = smoothstep(0.02999999932944774627685546875, 0.2599999904632568359375, depth);
    float near = smoothstep(0.0, -0.180000007152557373046875, depth);
    float grey = dot(c, float3(0.300000011920928955078125, 0.550000011920928955078125, 0.1500000059604644775390625));
    c = mix(c, (((float3(0.02999999932944774627685546875, 0.0579999983310699462890625, 0.100000001490116119384765625) * _192.u_mood.y) * _192.u_air.w) + (float3(0.300000011920928955078125, 0.4199999868869781494140625, 0.62000000476837158203125) * grey)) * _192.u_sky.xyz, float3(far * 0.64999997615814208984375));
    c = fast::max(mix(float3(grey), c, float3(1.0 + (near * 0.300000011920928955078125))), float3(0.0)) * (1.0 - (near * 0.119999997317790985107421875));
    float3 past = float3(0.085000000894069671630859375, 0.085000000894069671630859375, 0.078000001609325408935546875) + (float3(0.980000019073486328125, 0.949999988079071044921875, 0.839999973773956298828125) * dot(c, float3(0.300000011920928955078125, 0.550000011920928955078125, 0.1500000059604644775390625)));
    return mix(c, past, float3(_192.u_fx.x * fade));
}

static inline __attribute__((always_inline))
void put(thread const float3& c, thread const float& depth, thread const float& glows, constant Uniforms& _192, thread float& gl_FragDepth, thread float4& frag)
{
    gl_FragDepth = (_192.u_grid.w > 0.5) ? 0.0 : depth;
    float far = ((gl_FragDepth * 2.0) - 1.0) * _192.u_tall.y;
    float3 param = c;
    float param_1 = far;
    float param_2 = (_192.u_grid.w > 0.5) ? 0.4099999964237213134765625 : 0.550000011920928955078125;
    float3 _1026 = grade(param, param_1, param_2, _192);
    frag = float4(_1026, (_192.u_grid.w > 0.5) ? 0.0 : glows);
}

static inline __attribute__((always_inline))
float beyond(thread const float2& cell, thread const float2& step_, thread const float& depth, constant Uniforms& _192, texture2d<float> tex1, sampler tex1Smplr, texture2d<float> tex3, sampler tex3Smplr)
{
    int2 p = int2(((cell + step_) + float2(0.5)) * float2(4.0, 6.0));
    int2 param = p;
    float _814;
    if (solid_at(param, tex1, tex1Smplr))
    {
        _814 = (tex3.read(uint2(p), 0).x - depth) / (0.0108000002801418304443359375 * _192.u_tall.z);
    }
    else
    {
        _814 = 9.0;
    }
    return _814;
}

static inline __attribute__((always_inline))
float3 relief(thread const float2& cell, thread const float& depth, constant Uniforms& _192, texture2d<float> tex1, sampler tex1Smplr, texture2d<float> tex3, sampler tex3Smplr)
{
    float shade = 0.0;
    float edge = 0.0;
    float sum = 0.0;
    float count = 0.0;
    float2 _903;
    float _919;
    for (int i = 0; i < 6; i++)
    {
        float2 param = cell;
        float2 param_1 = _842[i];
        float param_2 = depth;
        float a = beyond(param, param_1, param_2, _192, tex1, tex1Smplr, tex3, tex3Smplr);
        float2 param_3 = cell;
        float2 param_4 = -_842[i];
        float param_5 = depth;
        float b = beyond(param_3, param_4, param_5, _192, tex1, tex1Smplr, tex3, tex3Smplr);
        float reach = (i < 4) ? 1.0 : 0.60000002384185791015625;
        for (int side = 0; side < 2; side++)
        {
            float here = (side == 0) ? a : b;
            float there = (side == 0) ? b : a;
            if (side == 0)
            {
                _903 = _842[i];
            }
            else
            {
                _903 = -_842[i];
            }
            float2 to = _903;
            if (there < 8.0)
            {
                _919 = fast::clamp(-there, -0.119999997317790985107421875, 0.119999997317790985107421875);
            }
            else
            {
                _919 = 0.0;
            }
            float slope = _919;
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

fragment main0_out main0(constant Uniforms& _192 [[buffer(0)]], texture2d<float> tex0 [[texture(0)]], texture2d<float> tex1 [[texture(1)]], texture2d<float> tex2 [[texture(2)]], texture2d<float> tex3 [[texture(3)]], texture2d<float> tex4 [[texture(4)]], sampler tex0Smplr [[sampler(0)]], sampler tex1Smplr [[sampler(1)]], sampler tex2Smplr [[sampler(2)]], sampler tex3Smplr [[sampler(3)]], sampler tex4Smplr [[sampler(4)]], float4 gl_FragCoord [[position]])
{
    main0_out out = {};
    float2 at = (gl_FragCoord.xy + _192.u_cell.zw) / _192.u_cell.xy;
    float2 cell = floor(at);
    float2 from = cell;
    bool mirror = _192.u_grid.z > 1.5;
    bool first = _192.u_grid.z > 3.5;
    float sheet = 0.0;
    float facing = 1.0;
    if (mirror)
    {
        if (!on_water(_192, gl_FragCoord, tex4, tex4Smplr))
        {
            discard_fragment();
        }
        float2 param = ((cell + float2(0.5)) * _192.u_cell.xy) - _192.u_cell.zw;
        float3 _1126 = afloat(param, _192);
        float2 at_1 = _1126.xy;
        float2 param_1 = at_1;
        float param_2 = _192.u_mood.x;
        float2 param_3 = at_1;
        float2 param_4 = waves(param_1, param_2) + rings(param_3, _192).xy;
        float2 slope = unturned(param_4, _192);
        float2 swerve = float2(slope.x - slope.y, slope.x + slope.y);
        from += (((swerve * float2(0.550000011920928955078125, 0.3499999940395355224609375)) * _192.u_player.w) / _192.u_cell.xy);
        facing = smoothstep(-0.1599999964237213134765625, 0.0199999995529651641845703125, swerve.y);
        float2 param_5 = gl_FragCoord.xy;
        float3 _1175 = afloat(param_5, _192);
        float3 param_6 = _1175;
        sheet = (iso(param_6, _192).z * 0.5) + 0.5;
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
    float _1268 = nearest(param_9, param_10, tex1, tex1Smplr, tex3, tex3Smplr);
    float cover = param_10;
    float depth = _1268;
    if (cover == 0.0)
    {
        if (first && (depth < 1.0))
        {
            float param_11 = sheet;
            float param_12 = depth;
            out.gl_FragDepth = in_mirror(param_11, param_12);
            out.frag = float4(0.0);
            return out;
        }
        bool _1298;
        if (!mirror)
        {
            _1298 = tex1.read(uint2(int2(at * float2(4.0, 6.0))), 0).w == 0.0;
        }
        else
        {
            _1298 = mirror;
        }
        if (_1298)
        {
            discard_fragment();
        }
        if (on_water(_192, gl_FragCoord, tex4, tex4Smplr))
        {
            discard_fragment();
        }
        float3 param_13 = float3(0.0);
        float param_14 = depth;
        float param_15 = 0.0;
        put(param_13, param_14, param_15, _192, out.gl_FragDepth, out.frag);
        return out;
    }
    bool drawing = _192.u_grid.w > 0.5;
    bool even = low > (0.800000011920928955078125 * top);
    float steps = even ? 2.0 : 3.0;
    if (drawing && even)
    {
        float _1331;
        if (top < 0.5)
        {
            _1331 = 1.0;
        }
        else
        {
            _1331 = (top < 0.800000011920928955078125) ? 2.0 : 3.0;
        }
        steps = _1331;
    }
    float close_by = smoothstep(8.0, 11.0, _192.u_player.w / _192.u_cell.y);
    float3 _1348;
    if (drawing)
    {
        _1348 = float3(0.0);
    }
    else
    {
        float2 param_16 = from;
        float param_17 = depth;
        _1348 = relief(param_16, param_17, _192, tex1, tex1Smplr, tex3, tex3Smplr) * close_by;
    }
    float3 form = _1348;
    steps *= ((1.0 + (0.25 * fast::min(form.z, 0.0))) - (0.20000000298023223876953125 * form.x));
    int2 key = int2(0);
    for (int i_1 = 0; i_1 < 6; i_1++)
    {
        int level0 = int((steps * powr(v[i_1] / top, 1.60000002384185791015625)) + 0.5);
        int _1393 = i_1 / 3;
        key[_1393] += (level0 << (2 * (i_1 % 3)));
    }
    float2 param_18 = cell + _192.u_grid.xy;
    float _1417 = hash(param_18);
    float letter = floor((tex2.read(uint2(key), 0)[int(_1417 * 4.0) & 3] * 255.0) + 0.5);
    float2 in_cell = fract(at);
    float2 slot = float2(mod(letter, 16.0), floor(letter / 16.0));
    float2 px = ((slot + float2(in_cell.x, 0.0)) * float2(32.0, 52.0)) + float2(0.0, 0.0 + ((1.0 - in_cell.y) * 40.0));
    float lod = log2(fast::max(32.0 / _192.u_cell.x, 40.0 / _192.u_cell.y)) - 0.800000011920928955078125;
    float ink = tex0.sample(tex0Smplr, (px / float2(int2(tex0.get_width(), tex0.get_height()))), level(lod)).x;
    float _1478;
    if (top < 0.0500000007450580596923828125)
    {
        _1478 = 0.0;
    }
    else
    {
        _1478 = 0.25 + (0.949999988079071044921875 * top);
    }
    float lit = _1478;
    if (drawing)
    {
        lit = 0.07999999821186065673828125 + ((1.10000002384185791015625 * top) * top);
        lit *= mix(0.300000011920928955078125, 1.0, smoothstep(0.5, 0.949999988079071044921875, mean / fast::max(top, 0.001000000047497451305389404296875)));
    }
    float backing = drawing ? 0.2199999988079071044921875 : 0.300000011920928955078125;
    float _1509;
    if (drawing)
    {
        _1509 = 0.0;
    }
    else
    {
        _1509 = _192.u_turn.w;
    }
    float wash = _1509;
    float3 own = sum.xyz / float3(fast::max(cover, 0.5));
    if (wash > 0.0)
    {
        float4 texel = tex1.read(uint2(int2(from * float2(4.0, 6.0))), 0);
        bool _1537 = texel.w > 0.0;
        bool _1545;
        if (_1537)
        {
            float3 param_19 = texel.xyz;
            _1545 = peak(param_19) > 0.0;
        }
        else
        {
            _1545 = _1537;
        }
        bool there = _1545;
        if ((!there) && (ink < 0.3499999940395355224609375))
        {
            bool _1560;
            if (!mirror)
            {
                _1560 = texel.w == 0.0;
            }
            else
            {
                _1560 = mirror;
            }
            bool _1565;
            if (!_1560)
            {
                _1565 = on_water(_192, gl_FragCoord, tex4, tex4Smplr);
            }
            else
            {
                _1565 = _1560;
            }
            if (_1565)
            {
                discard_fragment();
            }
            float3 param_20 = float3(0.0);
            float param_21 = depth;
            float param_22 = 0.0;
            put(param_20, param_21, param_22, _192, out.gl_FragDepth, out.frag);
            return out;
        }
        float3 _1576;
        if (there)
        {
            _1576 = mix(sum.xyz / float3(cover), texel.xyz, float3(0.699999988079071044921875));
        }
        else
        {
            _1576 = sum.xyz / float3(cover);
        }
        own = _1576;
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
    c_1 += (((float3(0.0199999995529651641845703125, 0.0320000015199184417724609375, 0.0599999986588954925537109375) * _192.u_sky.xyz) * form.y) * (0.4000000059604644775390625 + ink));
    if (mirror)
    {
        float param_25 = sheet;
        float param_26 = depth;
        out.gl_FragDepth = in_mirror(param_25, param_26);
        c_1 = fast::min(c_1, float3(0.800000011920928955078125)) * float3(0.660000026226043701171875, 0.7599999904632568359375, 1.0);
        float3 param_27 = c_1;
        float param_28 = ((sheet * 2.0) - 1.0) * _192.u_tall.y;
        float param_29 = 0.550000011920928955078125;
        float3 _1702 = grade(param_27, param_28, param_29, _192);
        float _1704;
        if (first)
        {
            _1704 = 0.0;
        }
        else
        {
            _1704 = best.w * mix(0.449999988079071044921875, 1.0, facing);
        }
        out.frag = float4(_1702, _1704);
        return out;
    }
    bool _1724 = best.w > 0.4199999868869781494140625;
    bool _1731;
    if (_1724)
    {
        _1731 = best.w < 0.4699999988079071044921875;
    }
    else
    {
        _1731 = _1724;
    }
    float3 param_30 = c_1;
    float param_31 = drawing ? 0.0 : depth;
    float param_32 = float(_1731);
    put(param_30, param_31, param_32, _192, out.gl_FragDepth, out.frag);
    return out;
}

//@ bright.vert 36b06954d22b0a37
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
    float4 u_lamps[12];
    float4 u_rings[32];
    float4 u_plants;
    float4 u_treads[64];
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

//@ bright.frag a943d02b37f40b84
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
    float4 u_lamps[12];
    float4 u_rings[32];
    float4 u_plants;
    float4 u_treads[64];
};

struct main0_out
{
    float4 frag [[color(0)]];
};

fragment main0_out main0(constant Uniforms& _68 [[buffer(0)]], texture2d<float> tex0 [[texture(0)]], sampler tex0Smplr [[sampler(0)]], float4 gl_FragCoord [[position]])
{
    main0_out out = {};
    float3 sum = float3(0.0);
    for (int y = 0; y < 4; y++)
    {
        for (int x = 0; x < 4; x++)
        {
            float4 t = tex0.sample(tex0Smplr, ((floor(gl_FragCoord.xy) + ((float2(float(x), float(y)) + float2(0.5)) / float2(4.0))) / _68.u_view.zw));
            sum += (t.xyz * t.w);
        }
    }
    out.frag = float4((sum / float3(16.0)) * 30.0, 1.0);
    return out;
}

//@ blur.vert 34c3ebe13f066d8e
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
    float4 u_lamps[12];
    float4 u_rings[32];
    float4 u_plants;
    float4 u_treads[64];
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

//@ blur.frag 6b09f9a044dc48ab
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
    float4 u_lamps[12];
    float4 u_rings[32];
    float4 u_plants;
    float4 u_treads[64];
};

struct main0_out
{
    float4 frag [[color(0)]];
};

fragment main0_out main0(constant Uniforms& _56 [[buffer(0)]], texture2d<float> tex0 [[texture(0)]], sampler tex0Smplr [[sampler(0)]], float4 gl_FragCoord [[position]])
{
    main0_out out = {};
    float3 sum = float3(0.0);
    float weights = 0.0;
    for (int i = -10; i <= 10; i++)
    {
        float w = exp((-float(i * i)) / 32.0);
        sum += (tex0.sample(tex0Smplr, ((gl_FragCoord.xy / _56.u_view.zw) + (_56.u_cell.xy * float(i)))).xyz * w);
        weights += w;
    }
    out.frag = float4(sum / float3(weights), 1.0);
    return out;
}

//@ compose.vert 2c03dc635fddbcdd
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
    float4 u_lamps[12];
    float4 u_rings[32];
    float4 u_plants;
    float4 u_treads[64];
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

//@ compose.frag ce1cc8d20f445164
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
    float4 u_lamps[12];
    float4 u_rings[32];
    float4 u_plants;
    float4 u_treads[64];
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

fragment main0_out main0(constant Uniforms& _78 [[buffer(0)]], texture2d<float> tex0 [[texture(0)]], texture2d<float> tex1 [[texture(1)]], sampler tex0Smplr [[sampler(0)]], sampler tex1Smplr [[sampler(1)]], float4 gl_FragCoord [[position]])
{
    main0_out out = {};
    float2 at = gl_FragCoord.xy;
    if (any(_78.u_cell.xy != float2(0.0)))
    {
        float2 _101;
        if (dot(at, _78.u_grid.xy) > _78.u_grid.z)
        {
            _101 = _78.u_cell.xy;
        }
        else
        {
            _101 = -_78.u_cell.xy;
        }
        at -= _101;
    }
    float2 uv = at / _78.u_view.zw;
    float3 c = tex0.sample(tex0Smplr, uv).xyz;
    float3 glow = tex1.sample(tex1Smplr, uv).xyz;
    glow *= (((float3(1.0) - (c * 0.699999988079071044921875)) * (0.60000002384185791015625 / (1.0 + (1.5 * fast::max(glow.x, fast::max(glow.y, glow.z)))))) * _78.u_sky.w);
    float3 _171;
    if (all(glow == float3(0.0)))
    {
        _171 = float3(0.0);
    }
    else
    {
        float2 param = gl_FragCoord.xy;
        _171 = float3((bayer(param) - 0.5) / 255.0);
    }
    float3 grain = _171;
    out.frag = float4((c + glow) + grain, 1.0);
    return out;
}

//@ glyph.vert 6058e64f65d45415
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
    float4 u_lamps[12];
    float4 u_rings[32];
    float4 u_plants;
    float4 u_treads[64];
};

constant spvUnsafeArray<float4, 5> _1279 = spvUnsafeArray<float4, 5>({ float4(0.939999997615814208984375, 0.3400000035762786865234375, 0.89999997615814208984375, 0.699999988079071044921875), float4(0.2599999904632568359375, 0.9700000286102294921875, 2.2999999523162841796875, 1.2999999523162841796875), float4(-0.769999980926513671875, 0.63999998569488525390625, 3.400000095367431640625, 1.60000002384185791015625), float4(0.63999998569488525390625, -0.769999980926513671875, 4.599999904632568359375, 2.099999904632568359375), float4(-0.17000000178813934326171875, -0.980000019073486328125, 6.099999904632568359375, 2.400000095367431640625) });
constant spvUnsafeArray<float, 5> _1287 = spvUnsafeArray<float, 5>({ 0.0500000007450580596923828125, 0.064999997615814208984375, 0.054999999701976776123046875, 0.04500000178813934326171875, 0.02999999932944774627685546875 });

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
    float _261 = hash(param);
    float2 param_1 = i + float2(1.0, 0.0);
    float _268 = hash(param_1);
    float2 param_2 = i + float2(0.0, 1.0);
    float _276 = hash(param_2);
    float2 param_3 = i + float2(1.0);
    float _281 = hash(param_3);
    return mix(mix(_261, _268, f.x), mix(_276, _281, f.x), f.y);
}

static inline __attribute__((always_inline))
float2 unturned(thread const float2& v, constant Uniforms& _300)
{
    return float2((v.x * _300.u_turn.x) + (v.y * _300.u_turn.y), (v.y * _300.u_turn.x) - (v.x * _300.u_turn.y));
}

static inline __attribute__((always_inline))
float gust(thread const float2& q)
{
    float2 param = q * 0.2199999988079071044921875;
    float2 param_1 = (q * 0.61000001430511474609375) + float2(7.0);
    return smoothstep(0.4199999868869781494140625, 0.800000011920928955078125, (_noise(param) * 0.800000011920928955078125) + (_noise(param_1) * 0.20000000298023223876953125));
}

static inline __attribute__((always_inline))
float3 leaning(thread const float2& at, thread const float& sway, thread const float& up, constant Uniforms& _300)
{
    float t = _300.u_mood.x;
    float blows = length(_300.u_plants.xy);
    float2 q = at - (_300.u_wind.zw * 1.60000002384185791015625);
    float2 back = ((_300.u_plants.xy * 1.60000002384185791015625) * 2.5) * (0.2199999988079071044921875 + (0.100000001490116119384765625 * fast::min(up, 5.0)));
    float2 param = q + back;
    float2 param_1 = q + (back * 3.0);
    float push = fast::max((1.4500000476837158203125 * gust(param)) - (0.449999988079071044921875 * gust(param_1)), -0.4000000059604644775390625);
    float2 lean = (_300.u_plants.xy * sway) * (0.5 + (3.2000000476837158203125 * push));
    lean += ((float2(sin(((t * 1.39999997615814208984375) + (at.x * 0.60000002384185791015625)) + (at.y * 0.4000000059604644775390625)), sin(((t * 1.10000002384185791015625) + (at.y * 0.5)) - (at.x * 0.300000011920928955078125))) * sway) * (0.300000011920928955078125 + (0.25 * blows)));
    return float3(lean / float2(1.0 + (0.4000000059604644775390625 * length(lean))), push * fast::min(blows, 1.0));
}

static inline __attribute__((always_inline))
float2 trodden(thread const float3& root, constant Uniforms& _300)
{
    float2 sum = float2(0.0);
    for (int i = 0; i < int(_300.u_plants.w); i++)
    {
        float2 off = root.xy - _300.u_treads[i].xy;
        float far = length(off);
        float near = fast::max(1.0 - (far / 0.800000011920928955078125), 0.0) * _300.u_treads[i].w;
        bool _2630 = near > 0.0;
        bool _2641;
        if (_2630)
        {
            _2641 = abs(root.z - _300.u_treads[i].z) < 0.699999988079071044921875;
        }
        else
        {
            _2641 = _2630;
        }
        if (_2641)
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
float4 fine_probes(thread const float3& p, texture2d<float> u_probes, sampler u_probesSmplr)
{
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
float4 deep_probes(thread const float3& p, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float3 at = (p / float3(2.0)) - float3(0.5);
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
float4 probes(thread const float3& p, thread const float3& n, constant Uniforms& _300, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float inside = 1.0 - smoothstep(10.0, 11.5, length(p.xy - _300.u_fx.zw));
    float4 none = float4(0.0, 0.0, 0.0, 1.0);
    if (_300.u_tall.w < 0.5)
    {
        float4 _1814;
        if (inside <= 0.0)
        {
            _1814 = none;
        }
        else
        {
            float3 param = p;
            _1814 = mix(none, fine_probes(param, u_probes, u_probesSmplr), float4(inside));
        }
        return _1814;
    }
    inside *= (1.0 - smoothstep(2.5, 3.2999999523162841796875, p.z));
    float2 off = abs(p.xy - _300.u_fx.zw);
    float edge = 1.0 - smoothstep(26.0, 30.0, fast::max(off.x, off.y));
    float4 _1860;
    if ((inside < 1.0) && (edge > 0.0))
    {
        float3 param_1 = p + (n * 0.699999988079071044921875);
        _1860 = mix(none, deep_probes(param_1, u_probes, u_probesSmplr), float4(edge));
    }
    else
    {
        _1860 = none;
    }
    float4 far = _1860;
    float4 _1878;
    if (inside > 0.0)
    {
        float3 param_2 = p;
        _1878 = mix(far, fine_probes(param_2, u_probes, u_probesSmplr), float4(inside));
    }
    else
    {
        _1878 = far;
    }
    return _1878;
}

static inline __attribute__((always_inline))
float open_sky(thread const float3& p, thread const float3& n, constant Uniforms& _300, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float3 param = p + (n * 0.300000011920928955078125);
    float3 param_1 = n;
    return smoothstep(0.300000011920928955078125, 0.699999988079071044921875, probes(param, param_1, _300, u_probes, u_probesSmplr).w);
}

static inline __attribute__((always_inline))
int2 moon_size(constant Uniforms& _300, texture2d<float> u_moon, sampler u_moonSmplr)
{
    return int2(u_moon.get_width(), u_moon.get_height()) / int2(1, (_300.u_snow.z > 0.5) ? 2 : 1);
}

static inline __attribute__((always_inline))
int2 held(thread const int2& from, constant Uniforms& _300, texture2d<float> u_moon, sampler u_moonSmplr)
{
    return (from + int2(_300.u_window.zw)) % moon_size(_300, u_moon, u_moonSmplr);
}

static inline __attribute__((always_inline))
float sixteen(thread const float2& rg)
{
    return ((rg.x * 65280.0) + (rg.y * 255.0)) / 65535.0;
}

static inline __attribute__((always_inline))
float under_moon(thread const int2& at, thread const float& z, constant Uniforms& _300, texture2d<float> u_moon, sampler u_moonSmplr)
{
    int2 param = at;
    float2 param_1 = u_moon.read(uint2(held(param, _300, u_moon, u_moonSmplr)), 0).xy;
    float low = (sixteen(param_1) * _300.u_tall.x) + (-2.0);
    return smoothstep(-0.300000011920928955078125, -0.0599999986588954925537109375, z - low);
}

static inline __attribute__((always_inline))
float moon_seen(thread const float3& p, constant Uniforms& _300, texture2d<float> u_moon, sampler u_moonSmplr)
{
    float2 at = ((p.xy - ((_300.u_toward.xy / float2(_300.u_toward.z)) * p.z)) / float2(0.125)) - float2(0.5);
    int2 i = int2(floor(at)) - int2(_300.u_window.xy);
    bool _1057 = any(i < int2(0));
    bool _1067;
    if (!_1057)
    {
        _1067 = any((i + int2(1)) >= moon_size(_300, u_moon, u_moonSmplr));
    }
    else
    {
        _1067 = _1057;
    }
    if (_1067)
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
    return mix(mix(under_moon(param, param_1, _300, u_moon, u_moonSmplr), under_moon(param_2, param_3, _300, u_moon, u_moonSmplr), f.x), mix(under_moon(param_4, param_5, _300, u_moon, u_moonSmplr), under_moon(param_6, param_7, _300, u_moon, u_moonSmplr), f.x), f.y);
}

static inline __attribute__((always_inline))
float cloud(thread const float2& p, constant Uniforms& _300)
{
    float2 q = (p - (float2(0.3499999940395355224609375, 0.20000000298023223876953125) * _300.u_mood.x)) - (_300.u_wind.zw * 0.60000002384185791015625);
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
float4 past_pane(thread const int2& at, thread const float& z, constant Uniforms& _300, texture2d<float> u_moon, sampler u_moonSmplr)
{
    int2 param = at;
    float4 t = u_moon.read(uint2((held(param, _300, u_moon, u_moonSmplr) + int2(0, moon_size(_300, u_moon, u_moonSmplr).y))), 0);
    float2 param_1 = t.xy;
    float pane = (sixteen(param_1) * _300.u_tall.x) + (-2.0);
    float below = 1.0 - smoothstep(-0.300000011920928955078125, -0.0599999986588954925537109375, z - pane);
    float2 param_2 = t.zw;
    return float4(mix(float3(1.0), dye(param_2), float3(below)), below);
}

static inline __attribute__((always_inline))
float4 moon_stained(thread const float3& p, constant Uniforms& _300, texture2d<float> u_moon, sampler u_moonSmplr)
{
    if (_300.u_snow.z < 0.5)
    {
        return float4(1.0, 1.0, 1.0, 0.0);
    }
    float2 at = ((p.xy - ((_300.u_toward.xy / float2(_300.u_toward.z)) * p.z)) / float2(0.125)) - float2(0.5);
    int2 i = int2(floor(at)) - int2(_300.u_window.xy);
    bool _1193 = any(i < int2(0));
    bool _1203;
    if (!_1193)
    {
        _1203 = any((i + int2(1)) >= moon_size(_300, u_moon, u_moonSmplr));
    }
    else
    {
        _1203 = _1193;
    }
    if (_1203)
    {
        return float4(1.0, 1.0, 1.0, 0.0);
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
    return mix(mix(past_pane(param, param_1, _300, u_moon, u_moonSmplr), past_pane(param_2, param_3, _300, u_moon, u_moonSmplr), float4(f.x)), mix(past_pane(param_4, param_5, _300, u_moon, u_moonSmplr), past_pane(param_6, param_7, _300, u_moon, u_moonSmplr), float4(f.x)), float4(f.y));
}

static inline __attribute__((always_inline))
float2 toward_at(thread const float3& dir)
{
    return (float2(precise::atan2(dir.y, dir.x) / 6.283185482025146484375, 0.5 + ((0.5 * sign(dir.z)) * sqrt(abs(dir.z)))) * float2(256.0, 64.0)) - float2(0.5);
}

static inline __attribute__((always_inline))
float4 map_at(thread const float2& at, thread const int& map, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    int2 p = int2(int(mod(at.x, 256.0)), int(fast::clamp(at.y, 0.0, 63.0) + (float(map) * 64.0)));
    return u_lantern.read(uint2(p), 0);
}

static inline __attribute__((always_inline))
float2 held_at(thread const float2& at, thread const int& map, thread const float& far, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float2 param = at;
    int param_1 = map;
    float4 t = map_at(param, param_1, u_lantern, u_lanternSmplr);
    float2 param_2 = t.xy;
    float2 param_3 = t.zw;
    return float2(sixteen(param_2), sixteen(param_3)) * far;
}

static inline __attribute__((always_inline))
float past(thread const float2& at, thread const float& d, thread const int& map, thread const float& far, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float2 param = at;
    int param_1 = map;
    float param_2 = far;
    float b = held_at(param, param_1, param_2, u_lantern, u_lanternSmplr).x;
    return 1.0 - smoothstep(b + 0.0500000007450580596923828125, b + 0.300000011920928955078125, d);
}

static inline __attribute__((always_inline))
float map_seen(thread const float3& dir, thread const float& d, thread const int& map, thread const float& far, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float3 param = dir;
    float2 at = toward_at(param);
    float2 mid = floor(at + float2(0.5));
    float2 param_1 = mid;
    int param_2 = map;
    float param_3 = far;
    float2 here = held_at(param_1, param_2, param_3, u_lantern, u_lanternSmplr);
    bool _603 = here.y < (far * 0.999000012874603271484375);
    bool _611;
    if (_603)
    {
        _611 = d > (here.y + 0.0500000007450580596923828125);
    }
    else
    {
        _611 = _603;
    }
    float through = _611 ? 0.4000000059604644775390625 : 1.0;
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
    float b = fast::min(here.x, fast::min(fast::min(held_at(param_4, param_5, param_6, u_lantern, u_lanternSmplr).x, held_at(param_7, param_8, param_9, u_lantern, u_lanternSmplr).x), fast::min(held_at(param_10, param_11, param_12, u_lantern, u_lanternSmplr).x, held_at(param_13, param_14, param_15, u_lantern, u_lanternSmplr).x)));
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
            seen += mix(mix(past(param_16, param_17, param_18, param_19, u_lantern, u_lanternSmplr), past(param_20, param_21, param_22, param_23, u_lantern, u_lanternSmplr), f.x), mix(past(param_24, param_25, param_26, param_27, u_lantern, u_lanternSmplr), past(param_28, param_29, param_30, param_31, u_lantern, u_lanternSmplr), f.x), f.y);
        }
    }
    return (seen / 9.0) * through;
}

static inline __attribute__((always_inline))
float lamp_seen(thread const float3& dir, thread const float& d, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float3 param = dir;
    float param_1 = d;
    int param_2 = 0;
    float param_3 = 16.0;
    return map_seen(param, param_1, param_2, param_3, u_lantern, u_lanternSmplr);
}

static inline __attribute__((always_inline))
float3 stained(thread const float3& dir, thread const float& d, thread const int& map, thread const float& far, constant Uniforms& _300, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    if (_300.u_snow.z < 0.5)
    {
        return float3(1.0);
    }
    float3 param = dir;
    float2 param_1 = floor(toward_at(param) + float2(0.5));
    int param_2 = (map + 6) + 1;
    float4 t = map_at(param_1, param_2, u_lantern, u_lanternSmplr);
    float2 param_3 = t.xy;
    float pane = sixteen(param_3);
    bool _839 = pane < 0.999000012874603271484375;
    bool _848;
    if (_839)
    {
        _848 = d > ((pane * far) + 0.0500000007450580596923828125);
    }
    else
    {
        _848 = _839;
    }
    float3 _849;
    if (_848)
    {
        float2 param_4 = t.zw;
        _849 = dye(param_4);
    }
    else
    {
        _849 = float3(1.0);
    }
    return _849;
}

static inline __attribute__((always_inline))
float3 lamps(thread const float3& p, thread const float3& n, constant Uniforms& _300, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float3 sum = float3(0.0);
    for (int i = 0; i < int(_300.u_air.z); i++)
    {
        float4 at = _300.u_lamps[2 * i];
        float4 colour = _300.u_lamps[(2 * i) + 1];
        float3 to = at.xyz - p;
        float d = length(to);
        if (d >= at.w)
        {
            continue;
        }
        float3 toward = to / float3(fast::max(d, 0.001000000047497451305389404296875));
        float square = fast::max(dot(n, toward), 0.0);
        float3 param = -toward;
        float param_1 = d - (0.20000000298023223876953125 * (1.0 - square));
        int param_2 = i + 1;
        float param_3 = colour.w;
        float seen = map_seen(param, param_1, param_2, param_3, u_lantern, u_lanternSmplr);
        float3 param_4 = -toward;
        float param_5 = d;
        int param_6 = i + 1;
        float param_7 = colour.w;
        sum += ((((colour.xyz * powr(1.0 - (d / at.w), 1.7000000476837158203125)) * seen) * (0.3400000035762786865234375 + (0.660000026226043701171875 * square))) * stained(param_4, param_5, param_6, param_7, _300, u_lantern, u_lanternSmplr));
    }
    return sum;
}

static inline __attribute__((always_inline))
float3 lit(thread const float3& p, thread const float3& n, thread const float3& albedo, constant Uniforms& _300, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_moon, sampler u_moonSmplr, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float3 param = p + (n * 0.300000011920928955078125);
    float3 param_1 = n;
    float4 around = probes(param, param_1, _300, u_probes, u_probesSmplr);
    float facing = fast::max(dot(n, _300.u_toward.xyz), 0.0);
    float _1992;
    if (facing > 0.0)
    {
        float3 param_2 = p;
        _1992 = moon_seen(param_2, _300, u_moon, u_moonSmplr) * facing;
    }
    else
    {
        _1992 = 0.0;
    }
    float direct = _1992;
    if (_300.u_toward.w > 0.0)
    {
        float2 param_3 = p.xy;
        direct *= (1.0 - (_300.u_toward.w * cloud(param_3, _300)));
    }
    float3 param_4 = p;
    float3 moon = ((float3(0.300000011920928955078125, 0.4199999868869781494140625, 0.7200000286102294921875) * _300.u_mood.y) * ((_300.u_open.xyz * (0.4000000059604644775390625 * around.w)) + ((_300.u_direct.xyz * (0.60000002384185791015625 * direct)) * moon_stained(param_4, _300, u_moon, u_moonSmplr).xyz))) * _300.u_sky.xyz;
    float3 to = _300.u_light.xyz - p;
    float d = length(to);
    float reach = fast::max(1.0 - (d / fast::max(_300.u_light.w, 0.001000000047497451305389404296875)), 0.0);
    float3 lamp = float3(0.0);
    if (reach > 0.0)
    {
        float3 toward = to / float3(fast::max(d, 0.001000000047497451305389404296875));
        float square = fast::max(dot(n, toward), 0.0);
        float3 param_5 = -toward;
        float param_6 = d - (0.20000000298023223876953125 * (1.0 - square));
        float seen = lamp_seen(param_5, param_6, u_lantern, u_lanternSmplr);
        float3 param_7 = -toward;
        float param_8 = d;
        int param_9 = 0;
        float param_10 = 16.0;
        lamp = ((((float3(2.2999999523162841796875, 1.37999999523162841796875, 0.60000002384185791015625) * _300.u_lamp.xyz) * powr(reach, 1.7000000476837158203125)) * ((0.119999997317790985107421875 * around.w) + (0.87999999523162841796875 * seen))) * (0.3400000035762786865234375 + (0.660000026226043701171875 * square))) * stained(param_7, param_8, param_9, param_10, _300, u_lantern, u_lanternSmplr);
    }
    float3 dread = float3(0.1599999964237213134765625, 0.0, 0.0) * _300.u_mood.z;
    float3 param_11 = p;
    float3 param_12 = n;
    return albedo * ((((moon + lamp) + lamps(param_11, param_12, _300, u_lantern, u_lanternSmplr)) + dread) + (around.xyz * 1.7999999523162841796875));
}

static inline __attribute__((always_inline))
float3 iso(thread const float3& p, constant Uniforms& _300)
{
    float2 param = p.xy;
    float2 q = unturned(param, _300);
    float right = (q.x - q.y) * 0.707106769084930419921875;
    float away = (q.x + q.y) * 0.707106769084930419921875;
    float depth = ((((away * 0.865999996662139892578125) - (p.z * 0.5)) - _300.u_mood.w) / 40.0) * _300.u_tall.z;
    return float3(float2(right, (away * 0.5) + (p.z * 0.865999996662139892578125)) * _300.u_player.w, depth);
}

static inline __attribute__((always_inline))
float opened(thread const float3& p, constant Uniforms& _300)
{
    float within = 1.0 - smoothstep(_300.u_hole.z - fast::min(2.5, _300.u_hole.z * 0.4000000059604644775390625), _300.u_hole.z, length(p.xy - _300.u_hole.xy));
    return (_300.u_air.x * within) * smoothstep(_300.u_hole.w, _300.u_hole.w + 1.0, p.z);
}

static inline __attribute__((always_inline))
float damp(thread const float2& p, constant Uniforms& _300, texture2d<float> u_moon, sampler u_moonSmplr)
{
    int2 at = int2(floor(p / float2(0.125))) - int2(_300.u_window.xy);
    bool _1362 = any(at < int2(0));
    bool _1370;
    if (!_1362)
    {
        _1370 = any(at >= moon_size(_300, u_moon, u_moonSmplr));
    }
    else
    {
        _1370 = _1362;
    }
    if (_1370)
    {
        return 0.0;
    }
    int2 param = at;
    return u_moon.read(uint2(held(param, _300, u_moon, u_moonSmplr)), 0).w;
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
bool splashes(thread const float2& p, constant Uniforms& _300)
{
    bool _1423 = _300.u_open.w > 0.4000000059604644775390625;
    bool _1433;
    if (_1423)
    {
        float2 param = p;
        float param_1 = _300.u_open.w;
        _1433 = puddles(param, param_1) > 0.20000000298023223876953125;
    }
    else
    {
        _1433 = _1423;
    }
    return _1433;
}

static inline __attribute__((always_inline))
float bank(thread float2& p, constant Uniforms& _300)
{
    float t = _300.u_mood.x;
    p -= (_300.u_wind.zw * 0.4000000059604644775390625);
    float2 param = (p * 0.300000011920928955078125) + (float2(0.1599999964237213134765625, 0.0500000007450580596923828125) * t);
    float2 param_1 = (p * 0.949999988079071044921875) - (float2(0.0500000007450580596923828125, 0.10999999940395355224609375) * t);
    return smoothstep(0.4600000083446502685546875, 0.800000011920928955078125, (_noise(param) * 0.699999988079071044921875) + (_noise(param_1) * 0.300000011920928955078125));
}

static inline __attribute__((always_inline))
float3 mist(thread const float3& c, thread const float3& p, constant Uniforms& _300, texture2d<float> u_moon, sampler u_moonSmplr, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float t = _300.u_mood.x;
    float2 param = p.xy;
    float _2321 = bank(param, _300);
    float low = _2321 * (1.0 - smoothstep(0.1500000059604644775390625, 1.10000002384185791015625, p.z));
    float2 param_1 = ((((p.xy - (_300.u_wind.zw * 0.4000000059604644775390625)) + float2(p.z * 0.699999988079071044921875)) * 0.10999999940395355224609375) - (float2(0.04500000178813934326171875, 0.0199999995529651641845703125) * t)) + float2(31.0);
    float high = smoothstep(0.5, 0.89999997615814208984375, _noise(param_1)) * (1.0 - smoothstep(1.0, 3.5, p.z));
    float _2361;
    if (_300.u_tall.w > 0.5)
    {
        float3 param_2 = p + float3(0.0, 0.0, 0.300000011920928955078125);
        float3 param_3 = float3(0.0, 0.0, 1.0);
        _2361 = probes(param_2, param_3, _300, u_probes, u_probesSmplr).w;
    }
    else
    {
        _2361 = 1.0;
    }
    float under = _2361;
    float2 param_4 = p.xy;
    return c + ((((((float3(0.054999999701976776123046875, 0.085000000894069671630859375, 0.125) * _300.u_mood.y) * (low + (high * 0.550000011920928955078125))) * (1.0 + (1.60000002384185791015625 * damp(param_4, _300, u_moon, u_moonSmplr)))) * _300.u_sky.xyz) * _300.u_lamp.w) * under);
}

static inline __attribute__((always_inline))
float2 turned(thread const float2& v, constant Uniforms& _300)
{
    return float2((v.x * _300.u_turn.x) - (v.y * _300.u_turn.y), (v.x * _300.u_turn.y) + (v.y * _300.u_turn.x));
}

static inline __attribute__((always_inline))
float3 lamplit(thread const float3& c, thread const float3& p, constant Uniforms& _300, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_fog, sampler u_fogSmplr)
{
    if (_300.u_light.w <= 0.0)
    {
        return c;
    }
    float2 param = float2(1.22399997711181640625);
    float2 slant = turned(param, _300);
    float2 g = p.xy + (slant * p.z);
    float2 off = abs((g - _300.u_light.xy) - ((slant * 2.0) * 0.5));
    bool _2220 = fast::max(off.x, off.y) > 12.700000762939453125;
    bool _2227;
    if (!_2220)
    {
        _2227 = p.z >= 2.0;
    }
    else
    {
        _2227 = _2220;
    }
    if (_2227)
    {
        return c;
    }
    float4 at = u_fog.sample(u_fogSmplr, (g / float2(26.40000152587890625)), level(0.0));
    float h = (fast::max(p.z, 0.0) / 2.0) * 4.0;
    int i = int(h);
    float _2255;
    if (i < 3)
    {
        _2255 = at[i + 1];
    }
    else
    {
        _2255 = 0.0;
    }
    float s = mix(at[i], _2255, h - float(i));
    float3 from = p - _300.u_light.xyz;
    float d = fast::max(length(from), 0.001000000047497451305389404296875);
    float2 param_1 = g;
    float _2289 = bank(param_1, _300);
    float3 param_2 = from / float3(d);
    float param_3 = d;
    int param_4 = 0;
    float param_5 = 16.0;
    return c + (((((((float3(1.0, 0.699999988079071044921875, 0.4199999868869781494140625) * s) * s) * 1.10000002384185791015625) * (0.60000002384185791015625 + (0.800000011920928955078125 * _2289))) * _300.u_lamp.xyz) * _300.u_lamp.w) * stained(param_2, param_3, param_4, param_5, _300, u_lantern, u_lanternSmplr));
}

static inline __attribute__((always_inline))
float3 grade(thread float3& c, thread const float& depth, thread const float& fade, constant Uniforms& _300)
{
    float far = smoothstep(0.02999999932944774627685546875, 0.2599999904632568359375, depth);
    float near = smoothstep(0.0, -0.180000007152557373046875, depth);
    float grey = dot(c, float3(0.300000011920928955078125, 0.550000011920928955078125, 0.1500000059604644775390625));
    c = mix(c, (((float3(0.02999999932944774627685546875, 0.0579999983310699462890625, 0.100000001490116119384765625) * _300.u_mood.y) * _300.u_air.w) + (float3(0.300000011920928955078125, 0.4199999868869781494140625, 0.62000000476837158203125) * grey)) * _300.u_sky.xyz, float3(far * 0.64999997615814208984375));
    c = fast::max(mix(float3(grey), c, float3(1.0 + (near * 0.300000011920928955078125))), float3(0.0)) * (1.0 - (near * 0.119999997317790985107421875));
    float3 past_1 = float3(0.085000000894069671630859375, 0.085000000894069671630859375, 0.078000001609325408935546875) + (float3(0.980000019073486328125, 0.949999988079071044921875, 0.839999973773956298828125) * dot(c, float3(0.300000011920928955078125, 0.550000011920928955078125, 0.1500000059604644775390625)));
    return mix(c, past_1, float3(_300.u_fx.x * fade));
}

static inline __attribute__((always_inline))
float2 waves(thread const float2& p, thread const float& t)
{
    float2 slope = float2(0.0);
    for (int i = 0; i < 5; i++)
    {
        float4 w = _1279[i];
        float2 param = (p * 0.449999988079071044921875) + float2(float(i) * 7.30000019073486328125);
        float bend = 1.60000002384185791015625 * _noise(param);
        slope += ((w.xy * _1287[i]) * cos((((dot(w.xy, p) * w.z) - (w.w * t)) + bend) + (float(i) * 1.89999997615814208984375)));
    }
    return slope;
}

static inline __attribute__((always_inline))
float3 rings(thread const float2& p, constant Uniforms& _300)
{
    float3 sum = float3(0.0);
    for (int i = 0; i < int(_300.u_snow.w); i++)
    {
        float4 r = _300.u_rings[i];
        float2 off = p - r.xy;
        float d = length(off);
        float behind = (r.z * 1.5) - d;
        bool _1472 = (behind < 0.0) || (behind > 1.60000002384185791015625);
        bool _1487;
        if (!_1472)
        {
            bool _1478 = r.w < 0.0;
            bool _1486;
            if (_1478)
            {
                float2 param = r.xy;
                _1486 = !splashes(param, _300);
            }
            else
            {
                _1486 = _1478;
            }
            _1487 = _1486;
        }
        else
        {
            _1487 = _1472;
        }
        if (_1487)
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
float3 afloat(thread float2& px, constant Uniforms& _300)
{
    px = (px + _300.u_view.xy) / float2(_300.u_player.w);
    float away = 2.0 * (px.y - (-0.17319999635219573974609375));
    float2 param = float2(away + px.x, away - px.x) * 0.707106769084930419921875;
    return float3(turned(param, _300), -0.20000000298023223876953125);
}

static inline __attribute__((always_inline))
float in_mirror(thread const float& sheet, thread const float& depth)
{
    return (sheet - 0.00150000001303851604461669921875) - (0.001000000047497451305389404296875 * (1.0 - fast::clamp(depth, 0.0, 1.0)));
}

static inline __attribute__((always_inline))
float4 to_clip(thread const float3& iso_px, constant Uniforms& _300)
{
    return float4((((iso_px.xy - _300.u_view.xy) / _300.u_view.zw) * 2.0) - float2(1.0), iso_px.z, 1.0);
}

vertex main0_out main0(main0_in in [[stage_in]], constant Uniforms& _300 [[buffer(0)]], texture2d<float> tex0 [[texture(0)]], texture2d<float> u_lantern [[texture(1)]], texture2d<float> u_moon [[texture(2)]], texture2d<float> u_probes [[texture(3)]], texture2d<float> u_fog [[texture(4)]], sampler tex0Smplr [[sampler(0)]], sampler u_lanternSmplr [[sampler(1)]], sampler u_moonSmplr [[sampler(2)]], sampler u_probesSmplr [[sampler(3)]], sampler u_fogSmplr [[sampler(4)]])
{
    main0_out out = {};
    float2 cell = fast::clamp(float2(in.corner.x + 0.5, 1.0 - in.corner.y), float2(0.015625, 0.009615384973585605621337890625), float2(0.984375, 0.990384638309478759765625));
    float ch = mod(in.style.x, 1024.0);
    out.v_uv = ((float2(mod(ch, 16.0), floor(ch / 16.0) - 2.0) + cell) / float2(int2(tex0.get_width(), tex0.get_height()))) * float2(32.0, 52.0);
    float2 shape = float2((in.corner.x * 32.0) / 52.0, in.corner.y) * in.style.y;
    float t = _300.u_mood.x;
    float wind = ((sin(((t * 1.39999997615814208984375) + (in.pos.x * 0.60000002384185791015625)) + (in.pos.y * 0.4000000059604644775390625)) * 0.60000002384185791015625) + (sin(((t * 3.099999904632568359375) + (in.pos.x * 1.89999997615814208984375)) - in.pos.y) * 0.25)) + (sin((t * 0.310000002384185791015625) + (in.pos.y * 0.12999999523162841796875)) * 0.699999988079071044921875);
    float angle = in.style.z;
    float tall = 1.0;
    float3 stands = in.pos;
    bool _2774 = _300.u_plants.z > 0.5;
    bool _2780;
    if (_2774)
    {
        _2780 = in.style.w > 0.0;
    }
    else
    {
        _2780 = _2774;
    }
    bool plant = _2780;
    if (!plant)
    {
        angle += (fast::max(in.style.w, 0.0) * wind);
    }
    bool _2793 = !plant;
    bool _2801;
    if (_2793)
    {
        _2801 = any(_300.u_wind.xy != float2(0.0));
    }
    else
    {
        _2801 = _2793;
    }
    bool _2807;
    if (_2801)
    {
        _2807 = in.style.w > 0.0;
    }
    else
    {
        _2807 = _2801;
    }
    if (_2807)
    {
        float2 param = (in.pos.xy - (_300.u_wind.zw * 1.60000002384185791015625)) * 0.2199999988079071044921875;
        float gust_1 = _noise(param);
        float2 param_1 = _300.u_wind.xy;
        float2 blows = unturned(param_1, _300);
        float across = ((blows.x - blows.y) * 0.707099974155426025390625) + ((0.25 * (blows.x + blows.y)) * 0.707099974155426025390625);
        angle += (in.style.w * ((wind * length(blows)) - (across * (0.60000002384185791015625 + ((4.0 * gust_1) * gust_1)))));
    }
    float2 off = in.pos.xy - _300.u_player.xy;
    float2 param_2 = off;
    float2 lies = unturned(param_2, _300);
    float near = fast::max(1.0 - (length(off) / 0.75), 0.0);
    bool _2878 = !plant;
    bool _2884;
    if (_2878)
    {
        _2884 = in.pos.z < 0.800000011920928955078125;
    }
    else
    {
        _2884 = _2878;
    }
    bool _2890;
    if (_2884)
    {
        _2890 = in.style.w > 0.0;
    }
    else
    {
        _2890 = _2884;
    }
    if (_2890)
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
        float3 lean = leaning(param_3, param_4, param_5, _300);
        float3 param_6 = float3(in.pos.xy, in.pos.z - up);
        float3 _2950 = lean;
        float2 _2952 = _2950.xy + (trodden(param_6, _300) * smoothstep(0.02999999932944774627685546875, 0.100000001490116119384765625, in.style.w));
        lean.x = _2952.x;
        lean.y = _2952.y;
        push = lean.z;
        stands += ((fast::normalize(float3(lean.xy * (1.0 + (0.100000001490116119384765625 * up)), 1.0)) - float3(0.0, 0.0, 1.0)) * up);
        float3 stem = fast::normalize(float3(lean.xy * (1.0 + (0.20000000298023223876953125 * up)), 1.0));
        float2 param_7 = stem.xy;
        float2 level0 = unturned(param_7, _300);
        float2 shown = float2((level0.x - level0.y) * 0.707099974155426025390625, ((level0.x + level0.y) * 0.3535499870777130126953125) + (stem.z * 0.865999996662139892578125));
        angle += precise::atan2(-shown.x, shown.y);
        if (leaf)
        {
            float2 param_8 = (in.pos.xy * 53.0) + float2(in.pos.z);
            float _3030 = hash(param_8);
            float own = _3030;
            float shake = fast::min(length(_300.u_plants.xy), 1.5) * (0.25 + fast::max(push, 0.0));
            angle += ((sin((t * (5.0 + (4.0 * own))) + (own * 40.0)) * 0.3499999940395355224609375) * shake);
            stands.z += ((sin((t * (5.0 + (4.0 * own))) + (own * 70.0)) * 0.02999999932944774627685546875) * shake);
        }
        else
        {
            tall = fast::clamp(length(shown) / 0.865999996662139892578125, 0.20000000298023223876953125, 1.25);
        }
    }
    bool _3081 = _300.u_grid.w < 0.5;
    bool _3087;
    if (_3081)
    {
        _3087 = _300.u_grid.z < 0.5;
    }
    else
    {
        _3087 = _3081;
    }
    bool _3093;
    if (_3087)
    {
        _3093 = _300.u_snow.x > 0.0;
    }
    else
    {
        _3093 = _3087;
    }
    bool _3099;
    if (_3093)
    {
        _3099 = in.style.w >= 0.0;
    }
    else
    {
        _3099 = _3093;
    }
    float _3100;
    if (_3099)
    {
        float3 param_9 = in.pos;
        float3 param_10 = float3(0.0, 0.0, 1.0);
        _3100 = _300.u_snow.x * open_sky(param_9, param_10, _300, u_probes, u_probesSmplr);
    }
    else
    {
        _3100 = 0.0;
    }
    float white = _3100;
    float2 param_11 = in.pos.xy * 53.0;
    float _3129 = hash(param_11);
    float snow = (white * mix(0.25, 1.0, fast::max(in.corner.y, smoothstep(0.20000000298023223876953125, 1.5, in.pos.z)))) * smoothstep(-0.20000000298023223876953125, 0.300000011920928955078125, (_300.u_snow.x * 1.2999999523162841796875) - _3129);
    float3 _3135;
    if (plant)
    {
        _3135 = in.color * (1.0 + (0.449999988079071044921875 * push));
    }
    else
    {
        _3135 = in.color;
    }
    float3 own_1 = mix(_3135, float3(0.62000000476837158203125, 0.680000007152557373046875, 0.7799999713897705078125), float3(fast::clamp(snow, 0.0, 1.0)));
    float3 _3159;
    if (in.style.w < 0.0)
    {
        _3159 = in.color;
    }
    else
    {
        float3 param_12 = in.pos;
        float3 param_13 = float3(0.0, 0.0, 1.0);
        float3 param_14 = own_1;
        _3159 = lit(param_12, param_13, param_14, _300, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr, u_probes, u_probesSmplr) * 1.5;
    }
    out.v_color = _3159;
    float3 param_15 = in.pos;
    float3 param_16 = _300.u_player.xyz + float3(0.0, 0.0, 0.89999997615814208984375);
    float2 from_player = (iso(param_15, _300).xy - iso(param_16, _300).xy) / float2(_300.u_player.w);
    float hole = 1.0 - smoothstep(2.0, 3.599999904632568359375, length(from_player * float2(0.85000002384185791015625, 1.0)) / fast::max(_300.u_fx.y, 1.0));
    bool _3205 = _300.u_fx.y > 0.5;
    bool _3211;
    if (_3205)
    {
        _3211 = in.style.w > (-2.0);
    }
    else
    {
        _3211 = _3205;
    }
    bool _3217;
    if (_3211)
    {
        _3217 = _300.u_grid.w < 2.5;
    }
    else
    {
        _3217 = _3211;
    }
    bool _3223;
    if (_3217)
    {
        _3223 = in.pos.z > 0.89999997615814208984375;
    }
    else
    {
        _3223 = _3217;
    }
    float _3224;
    if (_3223)
    {
        _3224 = 1.0 - smoothstep(0.300000011920928955078125, 0.699999988079071044921875, lies.x + lies.y);
    }
    else
    {
        _3224 = 0.0;
    }
    hole *= _3224;
    float peak = fast::max(out.v_color.x, fast::max(out.v_color.y, out.v_color.z));
    float2 param_17 = (in.pos.xy * 91.0) + float2(in.pos.z);
    float _3266 = hash(param_17);
    float size = smoothstep(0.01200000010430812835693359375, 0.02999999932944774627685546875, peak) * smoothstep((hole * 1.25) - 0.25, hole * 1.25, _3266);
    size *= (1.0 - _300.u_turn.z);
    bool _3276 = _300.u_air.x > 0.0;
    bool _3282;
    if (_3276)
    {
        _3282 = _300.u_grid.w < 0.5;
    }
    else
    {
        _3282 = _3276;
    }
    if (_3282)
    {
        float2 param_18 = (in.pos.xy * 57.0) + float2(in.pos.z);
        float _3295 = hash(param_18);
        float3 param_19 = in.pos;
        size *= smoothstep(-0.0500000007450580596923828125, 0.0500000007450580596923828125, _3295 - opened(param_19, _300));
    }
    if (_300.u_grid.w > 3.5)
    {
        bool _3310 = in.pos.z < 0.60000002384185791015625;
        bool _3318;
        if (_3310)
        {
            float2 param_20 = in.pos.xy;
            _3318 = damp(param_20, _300, u_moon, u_moonSmplr) > 0.980000019073486328125;
        }
        else
        {
            _3318 = _3310;
        }
        bool _3326;
        if (!_3318)
        {
            float2 param_21 = in.pos.xy;
            _3326 = splashes(param_21, _300);
        }
        else
        {
            _3326 = _3318;
        }
        size *= float(_3326);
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
    bool _3352 = _300.u_grid.w > 2.5;
    bool _3359;
    if (_3352)
    {
        _3359 = in.style.x == 124.0;
    }
    else
    {
        _3359 = _3352;
    }
    if (_3359)
    {
        shape.x *= 0.550000011920928955078125;
    }
    bool _3369 = _300.u_cell.x > 0.0;
    bool _3375;
    if (_3369)
    {
        _3375 = in.style.w > 0.0;
    }
    else
    {
        _3375 = _3369;
    }
    if (_3375)
    {
        shape.x *= _300.u_cell.x;
    }
    bool _3386 = in.style.w > 0.0;
    bool _3392;
    if (_3386)
    {
        _3392 = in.pos.z < 0.89999997615814208984375;
    }
    else
    {
        _3392 = _3386;
    }
    if (_3392)
    {
        shape.y *= (1.0 - (0.3499999940395355224609375 * white));
    }
    bool _3404 = _300.u_fx.y > 0.5;
    bool _3410;
    if (_3404)
    {
        _3410 = in.style.w > 0.0;
    }
    else
    {
        _3410 = _3404;
    }
    bool _3416;
    if (_3410)
    {
        _3416 = in.pos.z < 0.89999997615814208984375;
    }
    else
    {
        _3416 = _3410;
    }
    if (_3416)
    {
        shape *= (1.0 - ((0.60000002384185791015625 * (1.0 - smoothstep(0.60000002384185791015625, 1.60000002384185791015625, length(off) / fast::max(_300.u_fx.y, 1.0)))) * smoothstep(0.0, 0.300000011920928955078125, -(lies.x + lies.y))));
    }
    float s = sin(angle);
    float c = cos(angle);
    float3 param_22 = in.pos;
    float3 at = iso(param_22, _300);
    if (plant)
    {
        float3 param_23 = stands;
        float2 _3455 = iso(param_23, _300).xy;
        at.x = _3455.x;
        at.y = _3455.y;
    }
    if (in.style.w >= 0.0)
    {
        float3 param_24 = out.v_color;
        float3 param_25 = in.pos;
        float3 param_26 = mist(param_24, param_25, _300, u_moon, u_moonSmplr, u_probes, u_probesSmplr);
        float3 param_27 = in.pos;
        out.v_color = lamplit(param_26, param_27, _300, u_lantern, u_lanternSmplr, u_fog, u_fogSmplr);
    }
    if (_300.u_grid.z > 1.5)
    {
        out.v_color *= float3(0.36000001430511474609375, 0.4199999868869781494140625, 0.550000011920928955078125);
    }
    float3 param_28 = out.v_color;
    float param_29 = at.z * _300.u_tall.y;
    float param_30 = 0.819999992847442626953125;
    float3 _3493 = grade(param_28, param_29, param_30, _300);
    out.v_color = _3493;
    float3 _3508 = at;
    float2 _3510 = _3508.xy + ((float2x2(float2(c, s), float2(-s, c)) * shape) * _300.u_player.w);
    at.x = _3510.x;
    at.y = _3510.y;
    if (_300.u_grid.z > 1.5)
    {
        float3 param_31 = float3(in.pos.xy, -0.20000000298023223876953125);
        float line = iso(param_31, _300).y;
        at.y = fast::min((2.0 * line) - at.y, line);
        float2 param_32 = in.pos.xy;
        float param_33 = _300.u_mood.x;
        float2 param_34 = in.pos.xy;
        float2 param_35 = waves(param_32, param_33) + rings(param_34, _300).xy;
        float2 slope = unturned(param_35, _300);
        at.x += ((((slope.x - slope.y) * 0.550000011920928955078125) * _300.u_player.w) * fast::min(((line - at.y) / _300.u_player.w) * 2.0, 1.0));
        float2 param_36 = at.xy - _300.u_view.xy;
        float3 _3584 = afloat(param_36, _300);
        float3 param_37 = _3584;
        float sheet = (iso(param_37, _300).z * 0.5) + 0.5;
        float3 param_38 = float3(in.pos.xy, (-0.4000000059604644775390625) - in.pos.z);
        float param_39 = sheet;
        float param_40 = (iso(param_38, _300).z * 0.5) + 0.5;
        at.z = (in_mirror(param_39, param_40) * 2.0) - 1.0;
    }
    float3 param_41 = at;
    out.gl_Position = to_clip(param_41, _300);
    out.gl_Position.z = (out.gl_Position.z + out.gl_Position.w) * 0.5;       // Adjust clip-space for Metal
    out.gl_Position.y = -(out.gl_Position.y);    // Invert Y-axis for Metal
    return out;
}

//@ glyph.frag a09bc4753837cd2d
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
    float4 u_lamps[12];
    float4 u_rings[32];
    float4 u_plants;
    float4 u_treads[64];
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

fragment main0_out main0(main0_in in [[stage_in]], constant Uniforms& _44 [[buffer(0)]], texture2d<float> tex0 [[texture(0)]], sampler tex0Smplr [[sampler(0)]])
{
    main0_out out = {};
    float ink = tex0.sample(tex0Smplr, in.v_uv).x;
    if (ink < 0.25)
    {
        discard_fragment();
    }
    float _53;
    if (_44.u_grid.z > 3.5)
    {
        _53 = 0.0;
    }
    else
    {
        float _63;
        if (_44.u_grid.w > 2.5)
        {
            _63 = ink * 0.60000002384185791015625;
        }
        else
        {
            _63 = ink;
        }
        _53 = _63;
    }
    out.frag = float4(in.v_color, _53);
    return out;
}

//@ floating.vert 37d32226f3493729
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
    float4 u_lamps[12];
    float4 u_rings[32];
    float4 u_plants;
    float4 u_treads[64];
};

constant spvUnsafeArray<float4, 5> _1022 = spvUnsafeArray<float4, 5>({ float4(0.939999997615814208984375, 0.3400000035762786865234375, 0.89999997615814208984375, 0.699999988079071044921875), float4(0.2599999904632568359375, 0.9700000286102294921875, 2.2999999523162841796875, 1.2999999523162841796875), float4(-0.769999980926513671875, 0.63999998569488525390625, 3.400000095367431640625, 1.60000002384185791015625), float4(0.63999998569488525390625, -0.769999980926513671875, 4.599999904632568359375, 2.099999904632568359375), float4(-0.17000000178813934326171875, -0.980000019073486328125, 6.099999904632568359375, 2.400000095367431640625) });
constant spvUnsafeArray<float, 5> _1030 = spvUnsafeArray<float, 5>({ 0.0500000007450580596923828125, 0.064999997615814208984375, 0.054999999701976776123046875, 0.04500000178813934326171875, 0.02999999932944774627685546875 });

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
    float _220 = hash(param);
    float2 param_1 = i + float2(1.0, 0.0);
    float _227 = hash(param_1);
    float2 param_2 = i + float2(0.0, 1.0);
    float _235 = hash(param_2);
    float2 param_3 = i + float2(1.0);
    float _240 = hash(param_3);
    return mix(mix(_220, _227, f.x), mix(_235, _240, f.x), f.y);
}

static inline __attribute__((always_inline))
float2 waves(thread const float2& p, thread const float& t)
{
    float2 slope = float2(0.0);
    for (int i = 0; i < 5; i++)
    {
        float4 w = _1022[i];
        float2 param = (p * 0.449999988079071044921875) + float2(float(i) * 7.30000019073486328125);
        float bend = 1.60000002384185791015625 * _noise(param);
        slope += ((w.xy * _1030[i]) * cos((((dot(w.xy, p) * w.z) - (w.w * t)) + bend) + (float(i) * 1.89999997615814208984375)));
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
bool splashes(thread const float2& p, constant Uniforms& _259)
{
    bool _1167 = _259.u_open.w > 0.4000000059604644775390625;
    bool _1178;
    if (_1167)
    {
        float2 param = p;
        float param_1 = _259.u_open.w;
        _1178 = puddles(param, param_1) > 0.20000000298023223876953125;
    }
    else
    {
        _1178 = _1167;
    }
    return _1178;
}

static inline __attribute__((always_inline))
float3 rings(thread const float2& p, constant Uniforms& _259)
{
    float3 sum = float3(0.0);
    for (int i = 0; i < int(_259.u_snow.w); i++)
    {
        float4 r = _259.u_rings[i];
        float2 off = p - r.xy;
        float d = length(off);
        float behind = (r.z * 1.5) - d;
        bool _1217 = (behind < 0.0) || (behind > 1.60000002384185791015625);
        bool _1232;
        if (!_1217)
        {
            bool _1223 = r.w < 0.0;
            bool _1231;
            if (_1223)
            {
                float2 param = r.xy;
                _1231 = !splashes(param, _259);
            }
            else
            {
                _1231 = _1223;
            }
            _1232 = _1231;
        }
        else
        {
            _1232 = _1217;
        }
        if (_1232)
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
float2 turned(thread const float2& v, constant Uniforms& _259)
{
    return float2((v.x * _259.u_turn.x) - (v.y * _259.u_turn.y), (v.x * _259.u_turn.y) + (v.y * _259.u_turn.x));
}

static inline __attribute__((always_inline))
float2 unturned(thread const float2& v, constant Uniforms& _259)
{
    return float2((v.x * _259.u_turn.x) + (v.y * _259.u_turn.y), (v.y * _259.u_turn.x) - (v.x * _259.u_turn.y));
}

static inline __attribute__((always_inline))
float moon_face(thread const float2& q)
{
    float2 param = (q * 1.25) + float2(5.30000019073486328125, 1.89999997615814208984375);
    float seas = smoothstep(0.449999988079071044921875, 0.60000002384185791015625, _noise(param));
    return smoothstep(1.2999999523162841796875, 1.16999995708465576171875, length(q)) * (1.0 - (0.62000000476837158203125 * seas));
}

static inline __attribute__((always_inline))
int2 moon_size(constant Uniforms& _259, texture2d<float> u_moon, sampler u_moonSmplr)
{
    return int2(u_moon.get_width(), u_moon.get_height()) / int2(1, (_259.u_snow.z > 0.5) ? 2 : 1);
}

static inline __attribute__((always_inline))
int2 held(thread const int2& from, constant Uniforms& _259, texture2d<float> u_moon, sampler u_moonSmplr)
{
    return (from + int2(_259.u_window.zw)) % moon_size(_259, u_moon, u_moonSmplr);
}

static inline __attribute__((always_inline))
float tree_at(thread const int2& p, constant Uniforms& _259, texture2d<float> u_moon, sampler u_moonSmplr)
{
    int2 param = clamp(p - int2(_259.u_window.xy), int2(0), moon_size(_259, u_moon, u_moonSmplr) - int2(1));
    return u_moon.read(uint2(held(param, _259, u_moon, u_moonSmplr)), 0).z;
}

static inline __attribute__((always_inline))
float mirrored(thread const float2& q, constant Uniforms& _259, texture2d<float> u_moon, sampler u_moonSmplr)
{
    float2 at = (q / float2(0.125)) - float2(0.5);
    int2 i = int2(floor(at));
    float2 f = at - floor(at);
    int2 param = i;
    int2 param_1 = i + int2(1, 0);
    int2 param_2 = i + int2(0, 1);
    int2 param_3 = i + int2(1);
    return mix(mix(tree_at(param, _259, u_moon, u_moonSmplr), tree_at(param_1, _259, u_moon, u_moonSmplr), f.x), mix(tree_at(param_2, _259, u_moon, u_moonSmplr), tree_at(param_3, _259, u_moon, u_moonSmplr), f.x), f.y);
}

static inline __attribute__((always_inline))
float sixteen(thread const float2& rg)
{
    return ((rg.x * 65280.0) + (rg.y * 255.0)) / 65535.0;
}

static inline __attribute__((always_inline))
float under_moon(thread const int2& at, thread const float& z, constant Uniforms& _259, texture2d<float> u_moon, sampler u_moonSmplr)
{
    int2 param = at;
    float2 param_1 = u_moon.read(uint2(held(param, _259, u_moon, u_moonSmplr)), 0).xy;
    float low = (sixteen(param_1) * _259.u_tall.x) + (-2.0);
    return smoothstep(-0.300000011920928955078125, -0.0599999986588954925537109375, z - low);
}

static inline __attribute__((always_inline))
float moon_seen(thread const float3& p, constant Uniforms& _259, texture2d<float> u_moon, sampler u_moonSmplr)
{
    float2 at = ((p.xy - ((_259.u_toward.xy / float2(_259.u_toward.z)) * p.z)) / float2(0.125)) - float2(0.5);
    int2 i = int2(floor(at)) - int2(_259.u_window.xy);
    bool _876 = any(i < int2(0));
    bool _886;
    if (!_876)
    {
        _886 = any((i + int2(1)) >= moon_size(_259, u_moon, u_moonSmplr));
    }
    else
    {
        _886 = _876;
    }
    if (_886)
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
    return mix(mix(under_moon(param, param_1, _259, u_moon, u_moonSmplr), under_moon(param_2, param_3, _259, u_moon, u_moonSmplr), f.x), mix(under_moon(param_4, param_5, _259, u_moon, u_moonSmplr), under_moon(param_6, param_7, _259, u_moon, u_moonSmplr), f.x), f.y);
}

static inline __attribute__((always_inline))
float2 toward_at(thread const float3& dir)
{
    return (float2(precise::atan2(dir.y, dir.x) / 6.283185482025146484375, 0.5 + ((0.5 * sign(dir.z)) * sqrt(abs(dir.z)))) * float2(256.0, 64.0)) - float2(0.5);
}

static inline __attribute__((always_inline))
float4 map_at(thread const float2& at, thread const int& map, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    int2 p = int2(int(mod(at.x, 256.0)), int(fast::clamp(at.y, 0.0, 63.0) + (float(map) * 64.0)));
    return u_lantern.read(uint2(p), 0);
}

static inline __attribute__((always_inline))
float2 held_at(thread const float2& at, thread const int& map, thread const float& far, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float2 param = at;
    int param_1 = map;
    float4 t = map_at(param, param_1, u_lantern, u_lanternSmplr);
    float2 param_2 = t.xy;
    float2 param_3 = t.zw;
    return float2(sixteen(param_2), sixteen(param_3)) * far;
}

static inline __attribute__((always_inline))
float past(thread const float2& at, thread const float& d, thread const int& map, thread const float& far, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float2 param = at;
    int param_1 = map;
    float param_2 = far;
    float b = held_at(param, param_1, param_2, u_lantern, u_lanternSmplr).x;
    return 1.0 - smoothstep(b + 0.0500000007450580596923828125, b + 0.300000011920928955078125, d);
}

static inline __attribute__((always_inline))
float map_seen(thread const float3& dir, thread const float& d, thread const int& map, thread const float& far, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float3 param = dir;
    float2 at = toward_at(param);
    float2 mid = floor(at + float2(0.5));
    float2 param_1 = mid;
    int param_2 = map;
    float param_3 = far;
    float2 here = held_at(param_1, param_2, param_3, u_lantern, u_lanternSmplr);
    bool _518 = here.y < (far * 0.999000012874603271484375);
    bool _526;
    if (_518)
    {
        _526 = d > (here.y + 0.0500000007450580596923828125);
    }
    else
    {
        _526 = _518;
    }
    float through = _526 ? 0.4000000059604644775390625 : 1.0;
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
    float b = fast::min(here.x, fast::min(fast::min(held_at(param_4, param_5, param_6, u_lantern, u_lanternSmplr).x, held_at(param_7, param_8, param_9, u_lantern, u_lanternSmplr).x), fast::min(held_at(param_10, param_11, param_12, u_lantern, u_lanternSmplr).x, held_at(param_13, param_14, param_15, u_lantern, u_lanternSmplr).x)));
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
            seen += mix(mix(past(param_16, param_17, param_18, param_19, u_lantern, u_lanternSmplr), past(param_20, param_21, param_22, param_23, u_lantern, u_lanternSmplr), f.x), mix(past(param_24, param_25, param_26, param_27, u_lantern, u_lanternSmplr), past(param_28, param_29, param_30, param_31, u_lantern, u_lanternSmplr), f.x), f.y);
        }
    }
    return (seen / 9.0) * through;
}

static inline __attribute__((always_inline))
float lamp_seen(thread const float3& dir, thread const float& d, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float3 param = dir;
    float param_1 = d;
    int param_2 = 0;
    float param_3 = 16.0;
    return map_seen(param, param_1, param_2, param_3, u_lantern, u_lanternSmplr);
}

static inline __attribute__((always_inline))
float3 glints(thread const float3& p, thread const float3& n, thread const float3& view, thread const float& sharp, constant Uniforms& _259, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float3 sum = float3(0.0);
    for (int i = 0; i < int(_259.u_air.z); i++)
    {
        float4 at = _259.u_lamps[2 * i];
        float4 colour = _259.u_lamps[(2 * i) + 1];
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
            float3 param = -toward;
            float2 param_1 = toward_at(param);
            float param_2 = d;
            int param_3 = i + 1;
            float param_4 = colour.w;
            sum += ((colour.xyz * shine) * past(param_1, param_2, param_3, param_4, u_lantern, u_lanternSmplr));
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
float4 fine_probes(thread const float3& p, texture2d<float> u_probes, sampler u_probesSmplr)
{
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
float4 deep_probes(thread const float3& p, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float3 at = (p / float3(2.0)) - float3(0.5);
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
float4 probes(thread const float3& p, thread const float3& n, constant Uniforms& _259, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float inside = 1.0 - smoothstep(10.0, 11.5, length(p.xy - _259.u_fx.zw));
    float4 none = float4(0.0, 0.0, 0.0, 1.0);
    if (_259.u_tall.w < 0.5)
    {
        float4 _1581;
        if (inside <= 0.0)
        {
            _1581 = none;
        }
        else
        {
            float3 param = p;
            _1581 = mix(none, fine_probes(param, u_probes, u_probesSmplr), float4(inside));
        }
        return _1581;
    }
    inside *= (1.0 - smoothstep(2.5, 3.2999999523162841796875, p.z));
    float2 off = abs(p.xy - _259.u_fx.zw);
    float edge = 1.0 - smoothstep(26.0, 30.0, fast::max(off.x, off.y));
    float4 _1627;
    if ((inside < 1.0) && (edge > 0.0))
    {
        float3 param_1 = p + (n * 0.699999988079071044921875);
        _1627 = mix(none, deep_probes(param_1, u_probes, u_probesSmplr), float4(edge));
    }
    else
    {
        _1627 = none;
    }
    float4 far = _1627;
    float4 _1645;
    if (inside > 0.0)
    {
        float3 param_2 = p;
        _1645 = mix(far, fine_probes(param_2, u_probes, u_probesSmplr), float4(inside));
    }
    else
    {
        _1645 = far;
    }
    return _1645;
}

static inline __attribute__((always_inline))
float open_sky(thread const float3& p, thread const float3& n, constant Uniforms& _259, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float3 param = p + (n * 0.300000011920928955078125);
    float3 param_1 = n;
    return smoothstep(0.300000011920928955078125, 0.699999988079071044921875, probes(param, param_1, _259, u_probes, u_probesSmplr).w);
}

static inline __attribute__((always_inline))
float bank(thread float2& p, constant Uniforms& _259)
{
    float t = _259.u_mood.x;
    p -= (_259.u_wind.zw * 0.4000000059604644775390625);
    float2 param = (p * 0.300000011920928955078125) + (float2(0.1599999964237213134765625, 0.0500000007450580596923828125) * t);
    float2 param_1 = (p * 0.949999988079071044921875) - (float2(0.0500000007450580596923828125, 0.10999999940395355224609375) * t);
    return smoothstep(0.4600000083446502685546875, 0.800000011920928955078125, (_noise(param) * 0.699999988079071044921875) + (_noise(param_1) * 0.300000011920928955078125));
}

static inline __attribute__((always_inline))
float damp(thread const float2& p, constant Uniforms& _259, texture2d<float> u_moon, sampler u_moonSmplr)
{
    int2 at = int2(floor(p / float2(0.125))) - int2(_259.u_window.xy);
    bool _1106 = any(at < int2(0));
    bool _1114;
    if (!_1106)
    {
        _1114 = any(at >= moon_size(_259, u_moon, u_moonSmplr));
    }
    else
    {
        _1114 = _1106;
    }
    if (_1114)
    {
        return 0.0;
    }
    int2 param = at;
    return u_moon.read(uint2(held(param, _259, u_moon, u_moonSmplr)), 0).w;
}

static inline __attribute__((always_inline))
float3 mist(thread const float3& c, thread const float3& p, constant Uniforms& _259, texture2d<float> u_moon, sampler u_moonSmplr, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float t = _259.u_mood.x;
    float2 param = p.xy;
    float _1715 = bank(param, _259);
    float low = _1715 * (1.0 - smoothstep(0.1500000059604644775390625, 1.10000002384185791015625, p.z));
    float2 param_1 = ((((p.xy - (_259.u_wind.zw * 0.4000000059604644775390625)) + float2(p.z * 0.699999988079071044921875)) * 0.10999999940395355224609375) - (float2(0.04500000178813934326171875, 0.0199999995529651641845703125) * t)) + float2(31.0);
    float high = smoothstep(0.5, 0.89999997615814208984375, _noise(param_1)) * (1.0 - smoothstep(1.0, 3.5, p.z));
    float _1757;
    if (_259.u_tall.w > 0.5)
    {
        float3 param_2 = p + float3(0.0, 0.0, 0.300000011920928955078125);
        float3 param_3 = float3(0.0, 0.0, 1.0);
        _1757 = probes(param_2, param_3, _259, u_probes, u_probesSmplr).w;
    }
    else
    {
        _1757 = 1.0;
    }
    float under = _1757;
    float2 param_4 = p.xy;
    return c + ((((((float3(0.054999999701976776123046875, 0.085000000894069671630859375, 0.125) * _259.u_mood.y) * (low + (high * 0.550000011920928955078125))) * (1.0 + (1.60000002384185791015625 * damp(param_4, _259, u_moon, u_moonSmplr)))) * _259.u_sky.xyz) * _259.u_lamp.w) * under);
}

static inline __attribute__((always_inline))
float3 iso(thread const float3& p, constant Uniforms& _259)
{
    float2 param = p.xy;
    float2 q = unturned(param, _259);
    float right = (q.x - q.y) * 0.707106769084930419921875;
    float away = (q.x + q.y) * 0.707106769084930419921875;
    float depth = ((((away * 0.865999996662139892578125) - (p.z * 0.5)) - _259.u_mood.w) / 40.0) * _259.u_tall.z;
    return float3(float2(right, (away * 0.5) + (p.z * 0.865999996662139892578125)) * _259.u_player.w, depth);
}

static inline __attribute__((always_inline))
float3 grade(thread float3& c, thread const float& depth, thread const float& fade, constant Uniforms& _259)
{
    float far = smoothstep(0.02999999932944774627685546875, 0.2599999904632568359375, depth);
    float near = smoothstep(0.0, -0.180000007152557373046875, depth);
    float grey = dot(c, float3(0.300000011920928955078125, 0.550000011920928955078125, 0.1500000059604644775390625));
    c = mix(c, (((float3(0.02999999932944774627685546875, 0.0579999983310699462890625, 0.100000001490116119384765625) * _259.u_mood.y) * _259.u_air.w) + (float3(0.300000011920928955078125, 0.4199999868869781494140625, 0.62000000476837158203125) * grey)) * _259.u_sky.xyz, float3(far * 0.64999997615814208984375));
    c = fast::max(mix(float3(grey), c, float3(1.0 + (near * 0.300000011920928955078125))), float3(0.0)) * (1.0 - (near * 0.119999997317790985107421875));
    float3 past_1 = float3(0.085000000894069671630859375, 0.085000000894069671630859375, 0.078000001609325408935546875) + (float3(0.980000019073486328125, 0.949999988079071044921875, 0.839999973773956298828125) * dot(c, float3(0.300000011920928955078125, 0.550000011920928955078125, 0.1500000059604644775390625)));
    return mix(c, past_1, float3(_259.u_fx.x * fade));
}

static inline __attribute__((always_inline))
float4 to_clip(thread const float3& iso_px, constant Uniforms& _259)
{
    return float4((((iso_px.xy - _259.u_view.xy) / _259.u_view.zw) * 2.0) - float2(1.0), iso_px.z, 1.0);
}

vertex main0_out main0(main0_in in [[stage_in]], constant Uniforms& _259 [[buffer(0)]], texture2d<float> tex0 [[texture(0)]], texture2d<float> u_lantern [[texture(1)]], texture2d<float> u_moon [[texture(2)]], texture2d<float> u_probes [[texture(3)]], sampler tex0Smplr [[sampler(0)]], sampler u_lanternSmplr [[sampler(1)]], sampler u_moonSmplr [[sampler(2)]], sampler u_probesSmplr [[sampler(3)]])
{
    main0_out out = {};
    float2 cell = fast::clamp(float2(in.corner.x + 0.5, 1.0 - in.corner.y), float2(0.015625, 0.009615384973585605621337890625), float2(0.984375, 0.990384638309478759765625));
    float ch = mod(in.style.x, 1024.0);
    out.v_uv = ((float2(mod(ch, 16.0), floor(ch / 16.0) - 2.0) + cell) / float2(int2(tex0.get_width(), tex0.get_height()))) * float2(32.0, 52.0);
    float2 shape = float2((in.corner.x * 32.0) / 52.0, in.corner.y) * in.style.y;
    float t = _259.u_mood.x;
    float run = (-2.0) - in.style.w;
    float2 param = in.pos.xy * 37.0;
    float _1943 = hash(param);
    float own = _1943;
    float3 p = in.pos;
    float size = in.style.y;
    float2 way = float2(cos(in.style.z), sin(in.style.z));
    if (run > 0.0)
    {
        float s = fract(((t * run) / 1.2999999523162841796875) + own);
        float3 _1974 = p;
        float2 _1976 = _1974.xy + ((way * (s - 0.5)) * 1.2999999523162841796875);
        p.x = _1976.x;
        p.y = _1976.y;
        size *= (smoothstep(0.0, 0.25, s) * smoothstep(1.0, 0.75, s));
    }
    float2 _1991;
    if (run > 0.0)
    {
        float2 param_1 = (p.xy - ((way * t) * run)) * 1.89999997615814208984375;
        float param_2 = t * 1.2999999523162841796875;
        _1991 = waves(param_1, param_2) * 1.25;
    }
    else
    {
        float2 param_3 = p.xy;
        float param_4 = t;
        _1991 = waves(param_3, param_4);
    }
    float2 slope = _1991;
    float2 param_5 = p.xy;
    float3 ring = rings(param_5, _259);
    slope += ring.xy;
    float3 normal = fast::normalize(float3(-slope, 1.0));
    float2 param_6 = float2(-0.611999988555908203125);
    float3 view = float3(turned(param_6, _259), 0.5);
    float3 ray = reflect(-view, normal);
    float2 param_7 = float2(0.611999988555908203125);
    float3 still = float3(turned(param_7, _259), 0.5);
    float2 param_8 = (ray - still).xy;
    float2 moved = unturned(param_8, _259);
    float2 swerve = float2(dot(moved, float2(0.707099974155426025390625, -0.707099974155426025390625)), dot(moved, float2(0.707099974155426025390625)));
    float2 param_9 = in.color.xy;
    float2 off_moon = unturned(param_9, _259);
    float2 from_moon = float2(off_moon.x - off_moon.y, (off_moon.x + off_moon.y) * 0.5) * 0.707099974155426025390625;
    float2 param_10 = from_moon + (swerve * float2(0.25, 0.4000000059604644775390625));
    float disc = moon_face(param_10);
    float below = (-from_moon.y) - 1.25;
    float spark = ((smoothstep(1.0, 0.5, abs(from_moon.x + (swerve.x * 1.5)) / fast::max(1.0 - (0.25 * below), 0.20000000298023223876953125)) * smoothstep(0.0, 0.20000000298023223876953125, below)) * smoothstep(2.400000095367431640625, 0.800000011920928955078125, below)) * smoothstep(-0.119999997317790985107421875, 0.039999999105930328369140625, swerve.y);
    float2 param_11 = p.xy + (swerve * 0.699999988079071044921875);
    float tree = mirrored(param_11, _259, u_moon, u_moonSmplr);
    float moon = (fast::max(disc, spark) * in.color.z) * _259.u_direct.w;
    if (moon > 0.0)
    {
        float3 param_12 = p;
        moon *= ((moon_seen(param_12, _259, u_moon, u_moonSmplr) * (1.0 - tree)) * fast::min(0.4000000059604644775390625 + _259.u_mood.y, 1.0));
    }
    float lamp = 0.0;
    float3 to = _259.u_light.xyz - p;
    float far = length(to);
    float reach = fast::max(1.0 - (far / fast::max(_259.u_light.w, 0.001000000047497451305389404296875)), 0.0);
    if (reach > 0.0)
    {
        float3 toward = to / float3(far);
        float toward_it = fast::max(dot(reflect(-view, fast::normalize(float3((-slope) * 1.60000002384185791015625, 1.0))), toward), 0.0);
        float3 param_13 = -toward;
        float param_14 = far;
        lamp = ((((powr(toward_it, 90.0) + (0.2199999988079071044921875 * powr(toward_it, 8.0))) + ((0.699999988079071044921875 * reach) * reach)) * fast::min(reach * 2.0, 1.0)) * lamp_seen(param_13, param_14, u_lantern, u_lanternSmplr)) * fast::min(in.color.z * 2.0, 1.0);
    }
    float3 param_15 = p;
    float3 param_16 = fast::normalize(float3((-slope) * 1.60000002384185791015625, 1.0));
    float3 param_17 = view;
    float param_18 = 60.0;
    float3 others = glints(param_15, param_16, param_17, param_18, _259, u_lantern, u_lanternSmplr) * fast::min(in.color.z * 2.0, 1.0);
    float slant = 1.0 - fast::max(dot(normal, view), 0.0);
    float3 sky = (((((float3(0.12999999523162841796875, 0.25, 0.4099999964237213134765625) * (0.4000000059604644775390625 + (0.60000002384185791015625 * _259.u_mood.y))) * (0.25 + ((2.599999904632568359375 * slant) * slant))) * (1.0 - (0.85000002384185791015625 * tree))) * fast::min(in.color.z * 2.0, 1.0)) * ((run > 0.0) ? 1.35000002384185791015625 : 1.0)) * _259.u_sky.xyz;
    if (_259.u_tall.w > 0.5)
    {
        float3 param_19 = p;
        float3 param_20 = float3(0.0, 0.0, 1.0);
        sky *= (0.07999999821186065673828125 + (0.920000016689300537109375 * open_sky(param_19, param_20, _259, u_probes, u_probesSmplr)));
    }
    float3 glint = ((float3(0.5, 0.62000000476837158203125, 0.7799999713897705078125) * _259.u_sky.xyz) * moon) + (((float3(1.0, 0.62000000476837158203125, 0.2700000107288360595703125) * _259.u_lamp.xyz) * fast::min(lamp, 1.0)) * (1.0 - (0.800000011920928955078125 * disc)));
    out.v_color = (sky * (1.0 - fast::min(moon + lamp, 1.0))) + glint;
    float3 param_21 = p + float3(0.0, 0.0, 0.300000011920928955078125);
    float3 param_22 = float3(0.0, 0.0, 1.0);
    out.v_color += ((probes(param_21, param_22, _259, u_probes, u_probesSmplr).xyz * 0.1500000059604644775390625) + (others * 0.4000000059604644775390625));
    out.v_color *= (1.0 + (3.0 * fast::max(ring.z, -0.25)));
    float3 param_23 = out.v_color;
    float3 param_24 = p;
    float3 param_25 = p;
    float3 param_26 = mist(param_23, param_24, _259, u_moon, u_moonSmplr, u_probes, u_probesSmplr);
    float param_27 = iso(param_25, _259).z * _259.u_tall.y;
    float param_28 = 0.819999992847442626953125;
    float3 _2383 = grade(param_26, param_27, param_28, _259);
    out.v_color = _2383;
    out.v_glow = smoothstep(0.300000011920928955078125, 0.89999997615814208984375, fast::max(moon * 0.60000002384185791015625, lamp)) * 0.14000000059604644775390625;
    size *= (0.819999992847442626953125 + (0.3400000035762786865234375 * fast::min(moon + lamp, 1.0)));
    float3 lean = fast::normalize(float3((-slope) * 4.5, 1.0));
    float spin = (-0.785399973392486572265625) + (0.800000011920928955078125 * sin((t * (0.25 + (0.5 * own))) + (own * 40.0)));
    float2 param_29 = float2(cos(spin), sin(spin));
    float3 side = float3(turned(param_29, _259), 0.0);
    float3 u = fast::normalize(side - (lean * dot(side, lean)));
    float3 v = cross(lean, u);
    float2 param_30 = u.xy;
    float2 us = unturned(param_30, _259);
    float2 param_31 = v.xy;
    float2 vs = unturned(param_31, _259);
    float2 across = float2(dot(us, float2(0.707099974155426025390625, -0.707099974155426025390625)), (dot(us, float2(0.707099974155426025390625)) * 0.5) + (u.z * 0.865999996662139892578125));
    float2 up = float2(dot(vs, float2(0.707099974155426025390625, -0.707099974155426025390625)), (dot(vs, float2(0.707099974155426025390625)) * 0.5) + (v.z * 0.865999996662139892578125));
    up.y = sqrt((up.y * up.y) + 0.0500000007450580596923828125);
    size *= (1.0 - _259.u_turn.z);
    float3 param_32 = p;
    float3 at = iso(param_32, _259);
    float3 _2521 = at;
    float2 _2523 = _2521.xy + ((((across * shape.x) + ((up * (shape.y - (size * 0.5))) * (size / in.style.y))) * _259.u_player.w) * (size / in.style.y));
    at.x = _2523.x;
    at.y = _2523.y;
    at.z -= 0.007000000216066837310791015625;
    float3 param_33 = at;
    out.gl_Position = to_clip(param_33, _259);
    out.gl_Position.z = (out.gl_Position.z + out.gl_Position.w) * 0.5;       // Adjust clip-space for Metal
    out.gl_Position.y = -(out.gl_Position.y);    // Invert Y-axis for Metal
    return out;
}

//@ floating.frag dfe67e6c8fabdda9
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
    float4 u_lamps[12];
    float4 u_rings[32];
    float4 u_plants;
    float4 u_treads[64];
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

//@ ui.vert 33199a6736a690b1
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
    float4 u_lamps[12];
    float4 u_rings[32];
    float4 u_plants;
    float4 u_treads[64];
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

vertex main0_out main0(main0_in in [[stage_in]], constant Uniforms& _124 [[buffer(0)]], texture2d<float> tex0 [[texture(0)]], sampler tex0Smplr [[sampler(0)]])
{
    main0_out out = {};
    float2 cell = fast::clamp(float2(in.corner.x + 0.5, 1.0 - in.corner.y), float2(0.015625, 0.009615384973585605621337890625), float2(0.984375, 0.990384638309478759765625));
    float ch = mod(in.style.x, 1024.0);
    out.v_uv = ((float2(mod(ch, 16.0), floor(ch / 16.0) - 2.0) + cell) / float2(int2(tex0.get_width(), tex0.get_height()))) * float2(32.0, 52.0);
    float2 shape = float2((in.corner.x * 32.0) / 52.0, in.corner.y) * in.style.y;
    out.v_color = in.color;
    float s = sin(in.style.z);
    float c = cos(in.style.z);
    out.gl_Position = float4((((in.pos.xy + (float2x2(float2(c, s), float2(-s, c)) * shape)) / _124.u_view.zw) * 2.0) - float2(1.0), in.pos.z, 1.0);
    out.gl_Position.z = (out.gl_Position.z + out.gl_Position.w) * 0.5;       // Adjust clip-space for Metal
    out.gl_Position.y = -(out.gl_Position.y);    // Invert Y-axis for Metal
    return out;
}

//@ ui.frag 46a793cf616484c1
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
    float4 u_lamps[12];
    float4 u_rings[32];
    float4 u_plants;
    float4 u_treads[64];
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

fragment main0_out main0(main0_in in [[stage_in]], constant Uniforms& _44 [[buffer(0)]], texture2d<float> tex0 [[texture(0)]], sampler tex0Smplr [[sampler(0)]])
{
    main0_out out = {};
    float ink = tex0.sample(tex0Smplr, in.v_uv).x;
    if (ink < 0.25)
    {
        discard_fragment();
    }
    float _53;
    if (_44.u_grid.z > 3.5)
    {
        _53 = 0.0;
    }
    else
    {
        float _63;
        if (_44.u_grid.w > 2.5)
        {
            _63 = ink * 0.60000002384185791015625;
        }
        else
        {
            _63 = ink;
        }
        _53 = _63;
    }
    out.frag = float4(in.v_color, _53);
    return out;
}

