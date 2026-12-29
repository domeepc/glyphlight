//@ solid.vert ac1d6489942819a4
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
    float4 u_shade;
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
float2 unturned(thread const float2& v, constant Uniforms& _41)
{
    return float2((v.x * _41.u_turn.x) + (v.y * _41.u_turn.y), (v.y * _41.u_turn.x) - (v.x * _41.u_turn.y));
}

static inline __attribute__((always_inline))
float3 iso(thread const float3& p, constant Uniforms& _41)
{
    float2 param = p.xy;
    float2 q = unturned(param, _41);
    float right = (q.x - q.y) * 0.707106769084930419921875;
    float away = (q.x + q.y) * 0.707106769084930419921875;
    float depth = ((((away * 0.865999996662139892578125) - (p.z * 0.5)) - _41.u_mood.w) / 40.0) * _41.u_tall.z;
    return float3(float2(right, (away * 0.5) + (p.z * 0.865999996662139892578125)) * _41.u_player.w, depth);
}

static inline __attribute__((always_inline))
float4 to_clip(thread const float3& iso_px, constant Uniforms& _41)
{
    return float4((((iso_px.xy - _41.u_view.xy) / _41.u_view.zw) * 2.0) - float2(1.0), iso_px.z, 1.0);
}

vertex main0_out main0(main0_in in [[stage_in]], constant Uniforms& _41 [[buffer(0)]])
{
    main0_out out = {};
    bool loose = false;
    out.v_pos = in.pos;
    out.v_normal = in.normal;
    out.v_color = in.color;
    float3 _174;
    if (_41.u_grid.z > 1.5)
    {
        _174 = float3(in.pos.xy, (-0.4000000059604644775390625) - in.pos.z);
    }
    else
    {
        _174 = in.pos;
    }
    float3 param = _174;
    float3 param_1 = iso(param, _41);
    out.gl_Position = to_clip(param_1, _41);
    bool _197 = _41.u_grid.w > 1.5;
    bool _204;
    if (_197)
    {
        _204 = in.color.w < 16.0;
    }
    else
    {
        _204 = _197;
    }
    if (_204)
    {
        out.gl_Position = float4(2.0, 2.0, 2.0, 1.0);
    }
    out.gl_Position.z = (out.gl_Position.z + out.gl_Position.w) * 0.5;       // Adjust clip-space for Metal
    out.gl_Position.y = -(out.gl_Position.y);    // Invert Y-axis for Metal
    return out;
}

//@ solid.frag 2a0d3ee51dd4c6db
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
    float4 u_shade;
};

constant spvUnsafeArray<int, 16> _360 = spvUnsafeArray<int, 16>({ 0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5 });
constant spvUnsafeArray<float4, 5> _1630 = spvUnsafeArray<float4, 5>({ float4(0.939999997615814208984375, 0.3400000035762786865234375, 0.89999997615814208984375, 0.699999988079071044921875), float4(0.2599999904632568359375, 0.9700000286102294921875, 2.2999999523162841796875, 1.2999999523162841796875), float4(-0.769999980926513671875, 0.63999998569488525390625, 3.400000095367431640625, 1.60000002384185791015625), float4(0.63999998569488525390625, -0.769999980926513671875, 4.599999904632568359375, 2.099999904632568359375), float4(-0.17000000178813934326171875, -0.980000019073486328125, 6.099999904632568359375, 2.400000095367431640625) });
constant spvUnsafeArray<float, 5> _1638 = spvUnsafeArray<float, 5>({ 0.0500000007450580596923828125, 0.064999997615814208984375, 0.054999999701976776123046875, 0.04500000178813934326171875, 0.02999999932944774627685546875 });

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
int2 moon_size(constant Uniforms& _428, texture2d<float> u_moon, sampler u_moonSmplr)
{
    return int2(u_moon.get_width(), u_moon.get_height()) / int2(1, (_428.u_snow.z > 0.5) ? 2 : 1);
}

static inline __attribute__((always_inline))
int2 held(thread const int2& from, constant Uniforms& _428, texture2d<float> u_moon, sampler u_moonSmplr)
{
    return (from + int2(_428.u_window.zw)) % moon_size(_428, u_moon, u_moonSmplr);
}

static inline __attribute__((always_inline))
float damp(thread const float2& p, constant Uniforms& _428, texture2d<float> u_moon, sampler u_moonSmplr)
{
    int2 at = int2(floor(p / float2(0.125))) - int2(_428.u_window.xy);
    bool _1713 = any(at < int2(0));
    bool _1721;
    if (!_1713)
    {
        _1721 = any(at >= moon_size(_428, u_moon, u_moonSmplr));
    }
    else
    {
        _1721 = _1713;
    }
    if (_1721)
    {
        return 0.0;
    }
    int2 param = at;
    return u_moon.read(uint2(held(param, _428, u_moon, u_moonSmplr)), 0).w;
}

static inline __attribute__((always_inline))
float bayer(thread const float2& at)
{
    int2 p = int2(mod(at, float2(4.0)));
    int i = p.x + (p.y * 4);
    return (float(_360[i]) + 0.5) / 16.0;
}

static inline __attribute__((always_inline))
float2 unturned(thread const float2& v, constant Uniforms& _428)
{
    return float2((v.x * _428.u_turn.x) + (v.y * _428.u_turn.y), (v.y * _428.u_turn.x) - (v.x * _428.u_turn.y));
}

static inline __attribute__((always_inline))
float3 iso(thread const float3& p, constant Uniforms& _428)
{
    float2 param = p.xy;
    float2 q = unturned(param, _428);
    float right = (q.x - q.y) * 0.707106769084930419921875;
    float away = (q.x + q.y) * 0.707106769084930419921875;
    float depth = ((((away * 0.865999996662139892578125) - (p.z * 0.5)) - _428.u_mood.w) / 40.0) * _428.u_tall.z;
    return float3(float2(right, (away * 0.5) + (p.z * 0.865999996662139892578125)) * _428.u_player.w, depth);
}

static inline __attribute__((always_inline))
float opened(thread const float3& p, constant Uniforms& _428)
{
    float within = 1.0 - smoothstep(_428.u_hole.z - fast::min(2.5, _428.u_hole.z * 0.4000000059604644775390625), _428.u_hole.z, length(p.xy - _428.u_hole.xy));
    return (_428.u_air.x * within) * smoothstep(_428.u_hole.w, _428.u_hole.w + 1.0, p.z);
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
    float _389 = hash(param);
    float2 param_1 = i + float2(1.0, 0.0);
    float _396 = hash(param_1);
    float2 param_2 = i + float2(0.0, 1.0);
    float _404 = hash(param_2);
    float2 param_3 = i + float2(1.0);
    float _409 = hash(param_3);
    return mix(mix(_389, _396, f.x), mix(_404, _409, f.x), f.y);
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
bool splashes(thread const float2& p, constant Uniforms& _428)
{
    bool _1773 = _428.u_open.w > 0.4000000059604644775390625;
    bool _1783;
    if (_1773)
    {
        float2 param = p;
        float param_1 = _428.u_open.w;
        _1783 = puddles(param, param_1) > 0.20000000298023223876953125;
    }
    else
    {
        _1783 = _1773;
    }
    return _1783;
}

static inline __attribute__((always_inline))
float3 rings(thread const float2& p, constant Uniforms& _428)
{
    float3 sum = float3(0.0);
    for (int i = 0; i < int(_428.u_snow.w); i++)
    {
        float4 r = _428.u_rings[i];
        float2 off = p - r.xy;
        float d = length(off);
        float behind = (r.z * 1.5) - d;
        bool _1822 = (behind < 0.0) || (behind > 1.60000002384185791015625);
        bool _1837;
        if (!_1822)
        {
            bool _1828 = r.w < 0.0;
            bool _1836;
            if (_1828)
            {
                float2 param = r.xy;
                _1836 = !splashes(param, _428);
            }
            else
            {
                _1836 = _1828;
            }
            _1837 = _1836;
        }
        else
        {
            _1837 = _1822;
        }
        if (_1837)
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
        float4 w = _1630[i];
        float2 param = (p * 0.449999988079071044921875) + float2(float(i) * 7.30000019073486328125);
        float bend = 1.60000002384185791015625 * _noise(param);
        slope += ((w.xy * _1638[i]) * cos((((dot(w.xy, p) * w.z) - (w.w * t)) + bend) + (float(i) * 1.89999997615814208984375)));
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
float tree_at(thread const int2& p, constant Uniforms& _428, texture2d<float> u_moon, sampler u_moonSmplr)
{
    int2 param = clamp(p - int2(_428.u_window.xy), int2(0), moon_size(_428, u_moon, u_moonSmplr) - int2(1));
    return u_moon.read(uint2(held(param, _428, u_moon, u_moonSmplr)), 0).z;
}

static inline __attribute__((always_inline))
float mirrored(thread const float2& q, constant Uniforms& _428, texture2d<float> u_moon, sampler u_moonSmplr)
{
    float2 at = (q / float2(0.125)) - float2(0.5);
    int2 i = int2(floor(at));
    float2 f = at - floor(at);
    int2 param = i;
    int2 param_1 = i + int2(1, 0);
    int2 param_2 = i + int2(0, 1);
    int2 param_3 = i + int2(1);
    return mix(mix(tree_at(param, _428, u_moon, u_moonSmplr), tree_at(param_1, _428, u_moon, u_moonSmplr), f.x), mix(tree_at(param_2, _428, u_moon, u_moonSmplr), tree_at(param_3, _428, u_moon, u_moonSmplr), f.x), f.y);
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
float4 probes(thread const float3& p, thread const float3& n, constant Uniforms& _428, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float inside = 1.0 - smoothstep(10.0, 11.5, length(p.xy - _428.u_fx.zw));
    float4 none = float4(0.0, 0.0, 0.0, 1.0);
    if (_428.u_tall.w < 0.5)
    {
        float4 _2185;
        if (inside <= 0.0)
        {
            _2185 = none;
        }
        else
        {
            float3 param = p;
            _2185 = mix(none, fine_probes(param, u_probes, u_probesSmplr), float4(inside));
        }
        return _2185;
    }
    inside *= (1.0 - smoothstep(2.5, 3.2999999523162841796875, p.z));
    float2 off = abs(p.xy - _428.u_fx.zw);
    float edge = 1.0 - smoothstep(26.0, 30.0, fast::max(off.x, off.y));
    float4 _2231;
    if ((inside < 1.0) && (edge > 0.0))
    {
        float3 param_1 = p + (n * 0.699999988079071044921875);
        _2231 = mix(none, deep_probes(param_1, u_probes, u_probesSmplr), float4(edge));
    }
    else
    {
        _2231 = none;
    }
    float4 far = _2231;
    float4 _2249;
    if (inside > 0.0)
    {
        float3 param_2 = p;
        _2249 = mix(far, fine_probes(param_2, u_probes, u_probesSmplr), float4(inside));
    }
    else
    {
        _2249 = far;
    }
    return _2249;
}

static inline __attribute__((always_inline))
float open_sky(thread const float3& p, thread const float3& n, constant Uniforms& _428, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float3 param = p + (n * 0.300000011920928955078125);
    float3 param_1 = n;
    return smoothstep(0.300000011920928955078125, 0.699999988079071044921875, probes(param, param_1, _428, u_probes, u_probesSmplr).w);
}

static inline __attribute__((always_inline))
float2 turned(thread const float2& v, constant Uniforms& _428)
{
    return float2((v.x * _428.u_turn.x) - (v.y * _428.u_turn.y), (v.x * _428.u_turn.y) + (v.y * _428.u_turn.x));
}

static inline __attribute__((always_inline))
float2 map_size(constant Uniforms& _428)
{
    return float2(256.0, 64.0) * ((_428.u_shade.x > 0.5) ? 2.0 : 1.0);
}

static inline __attribute__((always_inline))
float2 toward_at(thread const float3& dir, constant Uniforms& _428)
{
    return (float2(precise::atan2(dir.y, dir.x) / 6.283185482025146484375, 0.5 + ((0.5 * sign(dir.z)) * sqrt(abs(dir.z)))) * map_size(_428)) - float2(0.5);
}

static inline __attribute__((always_inline))
float4 map_at(thread const float2& at, thread const int& map, constant Uniforms& _428, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float2 size = map_size(_428);
    int2 p = int2(int(mod(at.x, size.x)), int(fast::clamp(at.y, 0.0, size.y - 1.0) + (float(map) * size.y)));
    return u_lantern.read(uint2(p), 0);
}

static inline __attribute__((always_inline))
float sixteen(thread const float2& rg)
{
    return ((rg.x * 65280.0) + (rg.y * 255.0)) / 65535.0;
}

static inline __attribute__((always_inline))
float2 held_at(thread const float2& at, thread const int& map, thread const float& far, constant Uniforms& _428, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float2 param = at;
    int param_1 = map;
    float4 t = map_at(param, param_1, _428, u_lantern, u_lanternSmplr);
    float2 param_2 = t.xy;
    float2 param_3 = t.zw;
    return float2(sixteen(param_2), sixteen(param_3)) * far;
}

static inline __attribute__((always_inline))
float past(thread const float2& at, thread const float& d, thread const int& map, thread const float& far, constant Uniforms& _428, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float2 param = at;
    int param_1 = map;
    float param_2 = far;
    float b = held_at(param, param_1, param_2, _428, u_lantern, u_lanternSmplr).x;
    return 1.0 - smoothstep(b + 0.0500000007450580596923828125, b + 0.300000011920928955078125, d);
}

static inline __attribute__((always_inline))
float3 glints(thread const float3& p, thread const float3& n, thread const float3& view, thread const float& sharp, constant Uniforms& _428, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float3 sum = float3(0.0);
    for (int i = 0; i < int(_428.u_air.z); i++)
    {
        float4 at = _428.u_lamps[2 * i];
        float4 colour = _428.u_lamps[(2 * i) + 1];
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
            float2 param_1 = toward_at(param, _428);
            float param_2 = d;
            int param_3 = i + 1;
            float param_4 = colour.w;
            sum += ((colour.xyz * shine) * past(param_1, param_2, param_3, param_4, _428, u_lantern, u_lanternSmplr));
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
    return u_lantern.read(uint2(((tile + xy) + int2(0, 2336))), 0)[k & 3];
}

static inline __attribute__((always_inline))
float unshut(thread const float3& p, thread const float3& n, constant Uniforms& _428, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float low = _428.u_shade.y;
    float top = low + 6.0;
    float inside = (1.0 - smoothstep(10.0, 11.5, length(p.xy - _428.u_fx.zw))) * (1.0 - smoothstep(top - 1.5, top - 0.5, p.z));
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
int asked(thread const int& of, constant Uniforms& _428)
{
    int _2300;
    if (_428.u_grid.z > 0.5)
    {
        _2300 = of / 2;
    }
    else
    {
        _2300 = of;
    }
    return _2300;
}

static inline __attribute__((always_inline))
float2 point_in(thread const int& i, thread const float& far)
{
    float turn = float(i) * 2.399962902069091796875;
    return float2(cos(turn), sin(turn)) * far;
}

static inline __attribute__((always_inline))
float4 cast_at(thread const int2& at, constant Uniforms& _428, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    if (any(abs(float2(at) - (_428.u_fx.zw / float2(0.0625))) > float2(254.0)))
    {
        return float4(0.0);
    }
    return u_lantern.read(uint2((int2(mod(float2(at), float2(512.0))) + int2(0, 1792))), 0);
}

static inline __attribute__((always_inline))
float low_at(thread const int2& at, thread const bool& figures, constant Uniforms& _428, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_moon, sampler u_moonSmplr)
{
    if (figures)
    {
        int2 param = at;
        float2 param_1 = cast_at(param, _428, u_lantern, u_lanternSmplr).xy;
        return (sixteen(param_1) * _428.u_tall.x) + (-2.0);
    }
    int2 i = at - int2(_428.u_window.xy);
    bool _2347 = any(i < int2(0));
    bool _2355;
    if (!_2347)
    {
        _2355 = any(i >= moon_size(_428, u_moon, u_moonSmplr));
    }
    else
    {
        _2355 = _2347;
    }
    if (_2355)
    {
        return -2.0;
    }
    int2 param_2 = i;
    float2 param_3 = u_moon.read(uint2(held(param_2, _428, u_moon, u_moonSmplr)), 0).xy;
    return (sixteen(param_3) * _428.u_tall.x) + (-2.0);
}

static inline __attribute__((always_inline))
float over(thread const int2& at, thread const float2& g, thread const float& z, thread const float2& tilt, thread const bool& figures, constant Uniforms& _428, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_moon, sampler u_moonSmplr)
{
    float2 off = ((float2(at) + float2(0.5)) * (figures ? 0.0625 : 0.125)) - g;
    int2 param = at;
    bool param_1 = figures;
    return (low_at(param, param_1, _428, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr) - z) - fast::clamp(dot(tilt, off), -1.0, 1.0);
}

static inline __attribute__((always_inline))
float sun_part(thread const float2& g, thread const float& z, thread const float2& tilt, thread const bool& figures, constant Uniforms& _428, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_moon, sampler u_moonSmplr)
{
    float texel = figures ? 0.0625 : 0.125;
    float sum = 0.0;
    float count = 0.0;
    int param = 12;
    int looks = asked(param, _428);
    int param_1 = 8;
    int taps = asked(param_1, _428);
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
        float gap = over(param_4, param_5, param_6, param_7, param_8, _428, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr);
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
    float wide = fast::clamp(((sum / count) / _428.u_toward.z) * 0.0599999986588954925537109375, texel, 1.10000002384185791015625);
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
        float4 gaps = float4(over(param_11, param_12, param_13, param_14, param_15, _428, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr), over(param_16, param_17, param_18, param_19, param_20, _428, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr), over(param_21, param_22, param_23, param_24, param_25, _428, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr), over(param_26, param_27, param_28, param_29, param_30, _428, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr));
        float4 clear = float4(1.0) - smoothstep(float4(0.039999999105930328369140625), float4(0.100000001490116119384765625), gaps);
        seen += mix(mix(clear.x, clear.y, f.x), mix(clear.z, clear.w, f.x), f.y);
    }
    return seen / float(taps);
}

static inline __attribute__((always_inline))
float past_smoke(thread const float4& texel, thread const float& z, constant Uniforms& _428)
{
    float high = (texel.w * _428.u_tall.x) + (-2.0);
    return 1.0 - (texel.z * smoothstep(0.300000011920928955078125, -0.300000011920928955078125, z - high));
}

static inline __attribute__((always_inline))
float sun_seen(thread float3& p, thread const float3& n, constant Uniforms& _428, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_moon, sampler u_moonSmplr)
{
    p += (n * 0.039999999105930328369140625);
    float2 slant = _428.u_toward.xy / float2(_428.u_toward.z);
    float2 g = p.xy - (slant * p.z);
    float2 tilt = (-n.xy) / float2(fast::max(dot(n, float3(slant, 1.0)), 0.1500000059604644775390625));
    float2 param = g;
    float param_1 = p.z;
    float2 param_2 = tilt;
    bool param_3 = false;
    float2 param_4 = g;
    float param_5 = p.z;
    float2 param_6 = tilt;
    bool param_7 = true;
    float seen = fast::min(sun_part(param, param_1, param_2, param_3, _428, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr), sun_part(param_4, param_5, param_6, param_7, _428, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr));
    int2 param_8 = int2(floor(g / float2(0.0625)));
    float4 param_9 = cast_at(param_8, _428, u_lantern, u_lanternSmplr);
    float param_10 = p.z;
    return seen * past_smoke(param_9, param_10, _428);
}

static inline __attribute__((always_inline))
float under_moon(thread const int2& at, thread const float& z, constant Uniforms& _428, texture2d<float> u_moon, sampler u_moonSmplr)
{
    int2 param = at;
    float2 param_1 = u_moon.read(uint2(held(param, _428, u_moon, u_moonSmplr)), 0).xy;
    float low = (sixteen(param_1) * _428.u_tall.x) + (-2.0);
    return smoothstep(-0.300000011920928955078125, -0.0599999986588954925537109375, z - low);
}

static inline __attribute__((always_inline))
float world_seen(thread const float3& p, constant Uniforms& _428, texture2d<float> u_moon, sampler u_moonSmplr)
{
    float2 at = ((p.xy - ((_428.u_toward.xy / float2(_428.u_toward.z)) * p.z)) / float2(0.125)) - float2(0.5);
    int2 i = int2(floor(at)) - int2(_428.u_window.xy);
    bool _1241 = any(i < int2(0));
    bool _1251;
    if (!_1241)
    {
        _1251 = any((i + int2(1)) >= moon_size(_428, u_moon, u_moonSmplr));
    }
    else
    {
        _1251 = _1241;
    }
    if (_1251)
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
    return mix(mix(under_moon(param, param_1, _428, u_moon, u_moonSmplr), under_moon(param_2, param_3, _428, u_moon, u_moonSmplr), f.x), mix(under_moon(param_4, param_5, _428, u_moon, u_moonSmplr), under_moon(param_6, param_7, _428, u_moon, u_moonSmplr), f.x), f.y);
}

static inline __attribute__((always_inline))
float moon_seen(thread const float3& p, constant Uniforms& _428, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_moon, sampler u_moonSmplr)
{
    float3 param = p;
    float seen = world_seen(param, _428, u_moon, u_moonSmplr);
    if ((_428.u_shade.x < 0.5) || (seen <= 0.0))
    {
        return seen;
    }
    int2 param_1 = int2(floor((p.xy - ((_428.u_toward.xy / float2(_428.u_toward.z)) * p.z)) / float2(0.0625)));
    float4 t = cast_at(param_1, _428, u_lantern, u_lanternSmplr);
    float2 param_2 = t.xy;
    float4 param_3 = t;
    float param_4 = p.z;
    return (seen * smoothstep(-0.20000000298023223876953125, -0.0500000007450580596923828125, (p.z - (sixteen(param_2) * _428.u_tall.x)) - (-2.0))) * past_smoke(param_3, param_4, _428);
}

static inline __attribute__((always_inline))
float cloud(thread const float2& p, constant Uniforms& _428)
{
    float2 q = (p - (float2(0.3499999940395355224609375, 0.20000000298023223876953125) * _428.u_mood.x)) - (_428.u_wind.zw * 0.60000002384185791015625);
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
float4 past_pane(thread const int2& at, thread const float& z, constant Uniforms& _428, texture2d<float> u_moon, sampler u_moonSmplr)
{
    int2 param = at;
    float4 t = u_moon.read(uint2((held(param, _428, u_moon, u_moonSmplr) + int2(0, moon_size(_428, u_moon, u_moonSmplr).y))), 0);
    float2 param_1 = t.xy;
    float pane = (sixteen(param_1) * _428.u_tall.x) + (-2.0);
    float below = 1.0 - smoothstep(-0.300000011920928955078125, -0.0599999986588954925537109375, z - pane);
    float2 param_2 = t.zw;
    return float4(mix(float3(1.0), dye(param_2), float3(below)), below);
}

static inline __attribute__((always_inline))
float4 moon_stained(thread const float3& p, constant Uniforms& _428, texture2d<float> u_moon, sampler u_moonSmplr)
{
    if (_428.u_snow.z < 0.5)
    {
        return float4(1.0, 1.0, 1.0, 0.0);
    }
    float2 at = ((p.xy - ((_428.u_toward.xy / float2(_428.u_toward.z)) * p.z)) / float2(0.125)) - float2(0.5);
    int2 i = int2(floor(at)) - int2(_428.u_window.xy);
    bool _1485 = any(i < int2(0));
    bool _1495;
    if (!_1485)
    {
        _1495 = any((i + int2(1)) >= moon_size(_428, u_moon, u_moonSmplr));
    }
    else
    {
        _1495 = _1485;
    }
    if (_1495)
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
    return mix(mix(past_pane(param, param_1, _428, u_moon, u_moonSmplr), past_pane(param_2, param_3, _428, u_moon, u_moonSmplr), float4(f.x)), mix(past_pane(param_4, param_5, _428, u_moon, u_moonSmplr), past_pane(param_6, param_7, _428, u_moon, u_moonSmplr), float4(f.x)), float4(f.y));
}

static inline __attribute__((always_inline))
float3 way_of(thread const float2& at, constant Uniforms& _428)
{
    float2 s = (at + float2(0.5)) / map_size(_428);
    float y = (s.y * 2.0) - 1.0;
    float z = y * abs(y);
    float turn = s.x * 6.283185482025146484375;
    return float3(float2(cos(turn), sin(turn)) * sqrt(fast::max(1.0 - (z * z), 0.0)), z);
}

static inline __attribute__((always_inline))
float behind(thread const float2& at, thread const float3& dir, thread const float& d, thread const float3& n, thread const int& map, thread const float& far, constant Uniforms& _428, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float faces = dot(n, dir);
    float2 param = at;
    float there = dot(n, way_of(param, _428));
    float _2727;
    if ((faces < (-0.02999999932944774627685546875)) && (there < (-0.00999999977648258209228515625)))
    {
        _2727 = fast::clamp((d * faces) / there, d * 0.60000002384185791015625, d * 1.7000000476837158203125);
    }
    else
    {
        _2727 = d;
    }
    float to = _2727;
    float2 param_1 = at;
    int param_2 = map;
    float param_3 = far;
    return to - held_at(param_1, param_2, param_3, _428, u_lantern, u_lanternSmplr).x;
}

static inline __attribute__((always_inline))
float lamp_soft(thread const float3& dir, thread const float& d, thread const float3& n, thread const int& map, thread const float& far, constant Uniforms& _428, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float3 param = dir;
    float2 param_1 = floor(toward_at(param, _428) + float2(0.5));
    int param_2 = map;
    float param_3 = far;
    float2 here = held_at(param_1, param_2, param_3, _428, u_lantern, u_lanternSmplr);
    bool _2773 = here.y < (far * 0.999000012874603271484375);
    bool _2781;
    if (_2773)
    {
        _2781 = d > (here.y + 0.0500000007450580596923828125);
    }
    else
    {
        _2781 = _2773;
    }
    float through = _2781 ? 0.4000000059604644775390625 : 1.0;
    float3 param_4 = dir;
    float2 at = (((toward_at(param_4, _428) + float2(0.5)) / map_size(_428)) * float2(64.0, 32.0)) - float2(0.5);
    float2 f = fract(at);
    for (int i = 0; i < 4; i++)
    {
        float2 c = float2(float(i & 1), float(i >> 1));
        float2 p = floor(at) + c;
        float2 w = mix(float2(1.0) - f, f, c);
        int2 q = int2(int(mod(p.x, 64.0)), int(fast::clamp(p.y, 0.0, 31.0)));
        float2 smoke = u_lantern.read(uint2((q + int2(map * 64, 2304))), 0).xy;
        through -= ((((through * w.x) * w.y) * smoke.x) * smoothstep(-0.300000011920928955078125, 0.300000011920928955078125, d - (smoke.y * far)));
    }
    float3 _2875;
    if (abs(dir.z) < 0.89999997615814208984375)
    {
        _2875 = cross(dir, float3(0.0, 0.0, 1.0));
    }
    else
    {
        _2875 = cross(dir, float3(1.0, 0.0, 0.0));
    }
    float3 u = fast::normalize(_2875);
    float3 v = cross(dir, u);
    float sum = 0.0;
    float count = 0.0;
    int param_5 = 12;
    int looks = asked(param_5, _428);
    int param_6 = 8;
    int taps = asked(param_6, _428);
    for (int i_1 = 0; i_1 < looks; i_1++)
    {
        int param_7 = i_1;
        float param_8 = (0.300000011920928955078125 * float(i_1)) / float(looks);
        float2 off = point_in(param_7, param_8);
        float3 param_9 = fast::normalize((dir + (u * off.x)) + (v * off.y));
        float2 at_1 = floor(toward_at(param_9, _428) + float2(0.5));
        float2 param_10 = at_1;
        float3 param_11 = dir;
        float param_12 = d;
        float3 param_13 = n;
        int param_14 = map;
        float param_15 = far;
        float gap = behind(param_10, param_11, param_12, param_13, param_14, param_15, _428, u_lantern, u_lanternSmplr);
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
    float wide = fast::clamp(0.1500000059604644775390625 * ((1.0 / b) - (1.0 / d)), 6.283185482025146484375 / map_size(_428).x, 0.300000011920928955078125);
    float seen = 0.0;
    for (int i_2 = 0; i_2 < taps; i_2++)
    {
        int param_16 = i_2;
        float param_17 = wide * sqrt((float(i_2) + 0.5) / float(taps));
        float2 off_1 = point_in(param_16, param_17);
        float3 param_18 = fast::normalize((dir + (u * off_1.x)) + (v * off_1.y));
        float2 at_2 = toward_at(param_18, _428);
        float2 p_1 = floor(at_2);
        float2 f_1 = at_2 - p_1;
        float2 param_19 = p_1;
        float3 param_20 = dir;
        float param_21 = d;
        float3 param_22 = n;
        int param_23 = map;
        float param_24 = far;
        float2 param_25 = p_1 + float2(1.0, 0.0);
        float3 param_26 = dir;
        float param_27 = d;
        float3 param_28 = n;
        int param_29 = map;
        float param_30 = far;
        float2 param_31 = p_1 + float2(0.0, 1.0);
        float3 param_32 = dir;
        float param_33 = d;
        float3 param_34 = n;
        int param_35 = map;
        float param_36 = far;
        float2 param_37 = p_1 + float2(1.0);
        float3 param_38 = dir;
        float param_39 = d;
        float3 param_40 = n;
        int param_41 = map;
        float param_42 = far;
        float4 gaps = float4(behind(param_19, param_20, param_21, param_22, param_23, param_24, _428, u_lantern, u_lanternSmplr), behind(param_25, param_26, param_27, param_28, param_29, param_30, _428, u_lantern, u_lanternSmplr), behind(param_31, param_32, param_33, param_34, param_35, param_36, _428, u_lantern, u_lanternSmplr), behind(param_37, param_38, param_39, param_40, param_41, param_42, _428, u_lantern, u_lanternSmplr));
        float4 clear = float4(1.0) - smoothstep(float4(0.0199999995529651641845703125), float4(0.100000001490116119384765625), gaps);
        seen += mix(mix(clear.x, clear.y, f_1.x), mix(clear.z, clear.w, f_1.x), f_1.y);
    }
    return (seen / float(taps)) * through;
}

static inline __attribute__((always_inline))
float map_seen(thread const float3& dir, thread const float& d, thread const int& map, thread const float& far, constant Uniforms& _428, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float3 param = dir;
    float2 at = toward_at(param, _428);
    float2 mid = floor(at + float2(0.5));
    float2 param_1 = mid;
    int param_2 = map;
    float param_3 = far;
    float2 here = held_at(param_1, param_2, param_3, _428, u_lantern, u_lanternSmplr);
    bool _677 = here.y < (far * 0.999000012874603271484375);
    bool _685;
    if (_677)
    {
        _685 = d > (here.y + 0.0500000007450580596923828125);
    }
    else
    {
        _685 = _677;
    }
    float through = _685 ? 0.4000000059604644775390625 : 1.0;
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
    float b = fast::min(here.x, fast::min(fast::min(held_at(param_4, param_5, param_6, _428, u_lantern, u_lanternSmplr).x, held_at(param_7, param_8, param_9, _428, u_lantern, u_lanternSmplr).x), fast::min(held_at(param_10, param_11, param_12, _428, u_lantern, u_lanternSmplr).x, held_at(param_13, param_14, param_15, _428, u_lantern, u_lanternSmplr).x)));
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
            seen += mix(mix(past(param_16, param_17, param_18, param_19, _428, u_lantern, u_lanternSmplr), past(param_20, param_21, param_22, param_23, _428, u_lantern, u_lanternSmplr), f.x), mix(past(param_24, param_25, param_26, param_27, _428, u_lantern, u_lanternSmplr), past(param_28, param_29, param_30, param_31, _428, u_lantern, u_lanternSmplr), f.x), f.y);
        }
    }
    return (seen / 9.0) * through;
}

static inline __attribute__((always_inline))
float lamp_seen(thread const float3& dir, thread const float& d, constant Uniforms& _428, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float3 param = dir;
    float param_1 = d;
    int param_2 = 0;
    float param_3 = 16.0;
    return map_seen(param, param_1, param_2, param_3, _428, u_lantern, u_lanternSmplr);
}

static inline __attribute__((always_inline))
float3 stained(thread const float3& dir, thread const float& d, thread const int& map, thread const float& far, constant Uniforms& _428, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    if (_428.u_snow.z < 0.5)
    {
        return float3(1.0);
    }
    float3 param = dir;
    float2 param_1 = floor(toward_at(param, _428) + float2(0.5));
    int param_2 = (map + 6) + 1;
    float4 t = map_at(param_1, param_2, _428, u_lantern, u_lanternSmplr);
    float2 param_3 = t.xy;
    float pane = sixteen(param_3);
    bool _908 = pane < 0.999000012874603271484375;
    bool _917;
    if (_908)
    {
        _917 = d > ((pane * far) + 0.0500000007450580596923828125);
    }
    else
    {
        _917 = _908;
    }
    float3 _918;
    if (_917)
    {
        float2 param_4 = t.zw;
        _918 = dye(param_4);
    }
    else
    {
        _918 = float3(1.0);
    }
    return _918;
}

static inline __attribute__((always_inline))
float3 lamps(thread const float3& p, thread const float3& n, thread bool& loose, constant Uniforms& _428, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float3 sum = float3(0.0);
    float _999;
    for (int i = 0; i < int(_428.u_air.z); i++)
    {
        float4 at = _428.u_lamps[2 * i];
        float4 colour = _428.u_lamps[(2 * i) + 1];
        float3 to = at.xyz - p;
        float d = length(to);
        if (d >= at.w)
        {
            continue;
        }
        float3 toward = to / float3(fast::max(d, 0.001000000047497451305389404296875));
        float square = fast::max(dot(n, toward), 0.0);
        if ((_428.u_shade.x > 0.5) && (!loose))
        {
            float3 param = -toward;
            float param_1 = d;
            float3 param_2 = n;
            int param_3 = i + 1;
            float param_4 = colour.w;
            _999 = lamp_soft(param, param_1, param_2, param_3, param_4, _428, u_lantern, u_lanternSmplr);
        }
        else
        {
            float3 param_5 = -toward;
            float param_6 = d - (0.20000000298023223876953125 * (1.0 - square));
            int param_7 = i + 1;
            float param_8 = colour.w;
            _999 = map_seen(param_5, param_6, param_7, param_8, _428, u_lantern, u_lanternSmplr);
        }
        float seen = _999;
        float3 param_9 = -toward;
        float param_10 = d;
        int param_11 = i + 1;
        float param_12 = colour.w;
        sum += ((((colour.xyz * powr(1.0 - (d / at.w), 1.7000000476837158203125)) * seen) * (0.3400000035762786865234375 + (0.660000026226043701171875 * square))) * stained(param_9, param_10, param_11, param_12, _428, u_lantern, u_lanternSmplr));
    }
    return sum;
}

static inline __attribute__((always_inline))
float3 lit(thread const float3& p, thread const float3& n, thread const float3& albedo, thread bool& loose, constant Uniforms& _428, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_moon, sampler u_moonSmplr, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float3 param = p + (n * 0.300000011920928955078125);
    float3 param_1 = n;
    float4 around = probes(param, param_1, _428, u_probes, u_probesSmplr);
    if (_428.u_shade.x > 0.5)
    {
        float3 param_2 = p;
        float3 param_3 = n;
        around *= unshut(param_2, param_3, _428, u_lantern, u_lanternSmplr);
    }
    float facing = fast::max(dot(n, _428.u_toward.xyz), 0.0);
    float _3354;
    if (facing > 0.0)
    {
        float _3363;
        if ((_428.u_shade.x > 0.5) && (!loose))
        {
            float3 param_4 = p;
            float3 param_5 = n;
            float _3370 = sun_seen(param_4, param_5, _428, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr);
            _3363 = _3370;
        }
        else
        {
            float3 param_6 = p;
            _3363 = moon_seen(param_6, _428, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr);
        }
        _3354 = _3363 * facing;
    }
    else
    {
        _3354 = 0.0;
    }
    float direct = _3354;
    if (_428.u_toward.w > 0.0)
    {
        float2 param_7 = p.xy;
        direct *= (1.0 - (_428.u_toward.w * cloud(param_7, _428)));
    }
    float3 param_8 = p;
    float3 moon = ((float3(0.300000011920928955078125, 0.4199999868869781494140625, 0.7200000286102294921875) * _428.u_mood.y) * ((_428.u_open.xyz * (0.4000000059604644775390625 * around.w)) + ((_428.u_direct.xyz * (0.60000002384185791015625 * direct)) * moon_stained(param_8, _428, u_moon, u_moonSmplr).xyz))) * _428.u_sky.xyz;
    float3 to = _428.u_light.xyz - p;
    float d = length(to);
    float reach = fast::max(1.0 - (d / fast::max(_428.u_light.w, 0.001000000047497451305389404296875)), 0.0);
    float3 lamp = float3(0.0);
    if (reach > 0.0)
    {
        float3 toward = to / float3(fast::max(d, 0.001000000047497451305389404296875));
        float square = fast::max(dot(n, toward), 0.0);
        float _3464;
        if ((_428.u_shade.x > 0.5) && (!loose))
        {
            float3 param_9 = -toward;
            float param_10 = d;
            float3 param_11 = n;
            int param_12 = 0;
            float param_13 = 16.0;
            _3464 = lamp_soft(param_9, param_10, param_11, param_12, param_13, _428, u_lantern, u_lanternSmplr);
        }
        else
        {
            float3 param_14 = -toward;
            float param_15 = d - (0.20000000298023223876953125 * (1.0 - square));
            _3464 = lamp_seen(param_14, param_15, _428, u_lantern, u_lanternSmplr);
        }
        float seen = _3464;
        float3 param_16 = -toward;
        float param_17 = d;
        int param_18 = 0;
        float param_19 = 16.0;
        lamp = ((((float3(2.2999999523162841796875, 1.37999999523162841796875, 0.60000002384185791015625) * _428.u_lamp.xyz) * powr(reach, 1.7000000476837158203125)) * ((0.119999997317790985107421875 * around.w) + (0.87999999523162841796875 * seen))) * (0.3400000035762786865234375 + (0.660000026226043701171875 * square))) * stained(param_16, param_17, param_18, param_19, _428, u_lantern, u_lanternSmplr);
    }
    float3 dread = float3(0.1599999964237213134765625, 0.0, 0.0) * _428.u_mood.z;
    float3 param_20 = p;
    float3 param_21 = n;
    return albedo * ((((moon + lamp) + lamps(param_20, param_21, loose, _428, u_lantern, u_lanternSmplr)) + dread) + (around.xyz * 1.7999999523162841796875));
}

static inline __attribute__((always_inline))
float3 water(thread const float2& local, thread bool& loose, constant Uniforms& _428, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_moon, sampler u_moonSmplr, texture2d<float> u_probes, sampler u_probesSmplr, thread float3& v_pos)
{
    float t = _428.u_mood.x;
    float2 param = v_pos.xy;
    float3 ring = rings(param, _428);
    float2 param_1 = v_pos.xy;
    float param_2 = t;
    float2 slope = waves(param_1, param_2) + ring.xy;
    float2 param_3 = local;
    float2 lies = unturned(param_3, _428);
    float2 param_4 = slope;
    float2 ripple = unturned(param_4, _428);
    float2 view = float2(lies.x - lies.y, (lies.x + lies.y) * 0.5) * 0.707099974155426025390625;
    float2 param_5 = (view + (float2(0.300000011920928955078125, -0.300000011920928955078125) * ripple.x)) + (float2(-0.20000000298023223876953125, 0.4000000059604644775390625) * ripple.y);
    float moon = (1.7999999523162841796875 * moon_face(param_5)) * _428.u_direct.w;
    float2 param_6 = v_pos.xy + (slope * 2.0);
    float tree = mirrored(param_6, _428, u_moon, u_moonSmplr);
    float3 sky = ((float3(0.04500000178813934326171875, 0.085000000894069671630859375, 0.1500000059604644775390625) * (0.4000000059604644775390625 + (0.60000002384185791015625 * _428.u_mood.y))) * (1.0 + (2.0 * dot(ripple, float2(0.699999988079071044921875))))) * _428.u_sky.xyz;
    if (_428.u_tall.w > 0.5)
    {
        float3 param_7 = v_pos;
        float3 param_8 = float3(0.0, 0.0, 1.0);
        sky *= (0.07999999821186065673828125 + (0.920000016689300537109375 * open_sky(param_7, param_8, _428, u_probes, u_probesSmplr)));
    }
    float3 glow = (((float3(0.12999999523162841796875, 0.180000007152557373046875, 0.2599999904632568359375) * moon) * (0.4000000059604644775390625 + _428.u_mood.y)) * (1.0 - tree)) * _428.u_sky.xyz;
    float3 face = fast::normalize(float3(-slope, 1.0));
    float2 param_9 = float2(-0.611999988555908203125);
    float3 param_10 = v_pos;
    float3 param_11 = face;
    float3 param_12 = float3(turned(param_9, _428), 0.5);
    float param_13 = 50.0;
    float3 shone = glints(param_10, param_11, param_12, param_13, _428, u_lantern, u_lanternSmplr) * 0.119999997317790985107421875;
    float3 param_14 = v_pos;
    float3 param_15 = float3(0.0, 0.0, 1.0);
    float3 param_16 = float3(0.5);
    float3 light = lit(param_14, param_15, param_16, loose, _428, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr, u_probes, u_probesSmplr);
    return (((mix(sky, float3(0.008000000379979610443115234375, 0.01600000075995922088623046875, 0.0240000002086162567138671875), float3(tree)) + glow) + shone) + (light * 0.070000000298023223876953125)) + (((sky * 9.0) + (light * 1.2000000476837158203125)) * fast::max(ring.z, 0.0));
}

static inline __attribute__((always_inline))
float3 weathered(thread const float3& p, thread const float3& n, thread float3& albedo, thread const float& material, thread bool& loose, constant Uniforms& _428, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_moon, sampler u_moonSmplr, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float white = _428.u_snow.x;
    float wet = _428.u_open.w;
    if ((white <= 0.0) && (wet <= 0.0))
    {
        float3 param = p;
        float3 param_1 = n;
        float3 param_2 = albedo;
        return lit(param, param_1, param_2, loose, _428, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr, u_probes, u_probesSmplr);
    }
    float3 param_3 = p;
    float3 param_4 = n;
    float open = open_sky(param_3, param_4, _428, u_probes, u_probesSmplr);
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
    float3 c = lit(param_8, param_9, param_10, loose, _428, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr, u_probes, u_probesSmplr);
    float peak = fast::max(c.x, fast::max(c.y, c.z));
    float over_1 = fast::max(peak - 0.449999988079071044921875, 0.0);
    c *= mix(1.0, ((peak - over_1) + (over_1 / (1.0 + (1.60000002384185791015625 * over_1)))) / fast::max(peak, 0.001000000047497451305389404296875), snow);
    if ((wet * up) <= 0.0)
    {
        return c;
    }
    float _4118;
    if (material == 3.0)
    {
        float2 param_11 = p.xy;
        float param_12 = wet;
        _4118 = puddles(param_11, param_12);
    }
    else
    {
        _4118 = 0.0;
    }
    float puddle = _4118;
    float3 _4132;
    if (puddle > 0.0)
    {
        float2 param_13 = p.xy;
        _4132 = rings(param_13, _428) * puddle;
    }
    else
    {
        _4132 = float3(0.0);
    }
    float3 ring = _4132;
    float2 param_14 = float2(-0.611999988555908203125);
    float3 view = fast::normalize(float3(turned(param_14, _428), 0.5));
    float2 param_15 = p.xy * 6.0;
    float2 param_16 = (p.xy * 6.0) + float2(40.0);
    float3 rough = float3(_noise(param_15), _noise(param_16), 0.5) - float3(0.5);
    float3 face = fast::normalize((n + ((rough * 0.5) * (1.0 - puddle))) - float3(ring.xy, 0.0));
    float2 param_17 = (p.xy * 2.0) + (float2(0.300000011920928955078125, 0.20000000298023223876953125) * _428.u_mood.x);
    float2 param_18 = p.xy * 9.0;
    float shine = 0.02999999932944774627685546875 + (((0.0900000035762786865234375 * puddle) * _noise(param_17)) * (0.4000000059604644775390625 + (1.2000000476837158203125 * _noise(param_18))));
    float3 sheen = (((((float3(0.550000011920928955078125, 0.75, 1.10000002384185791015625) * shine) * _428.u_mood.y) * _428.u_sky.xyz) * _428.u_open.xyz) * wet) * up;
    float bright = fast::max(sheen.x, fast::max(sheen.y, sheen.z));
    c += (sheen / float3(1.0 + (bright * 7.0)));
    c += (((c * 4.0) + (((float3(0.2800000011920928955078125, 0.37999999523162841796875, 0.560000002384185791015625) * _428.u_mood.y) * _428.u_sky.xyz) * _428.u_open.xyz)) * fast::max(ring.z, 0.0));
    float3 param_19 = p;
    float3 param_20 = face;
    float3 param_21 = view;
    float param_22 = mix(12.0, 60.0, puddle);
    c += (((glints(param_19, param_20, param_21, param_22, _428, u_lantern, u_lanternSmplr) * (0.100000001490116119384765625 + (0.25 * puddle))) * wet) * up);
    float3 to = _428.u_light.xyz - p;
    float d = length(to);
    float reach = fast::max(1.0 - (d / fast::max(_428.u_light.w, 0.001000000047497451305389404296875)), 0.0);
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
        c += ((((((float3(2.2999999523162841796875, 1.37999999523162841796875, 0.60000002384185791015625) * _428.u_lamp.xyz) * glint) * lamp_seen(param_23, param_24, _428, u_lantern, u_lanternSmplr)) * wet) * up) * stained(param_25, param_26, param_27, param_28, _428, u_lantern, u_lanternSmplr));
    }
    return c;
}

static inline __attribute__((always_inline))
float bank(thread float2& p, constant Uniforms& _428)
{
    float t = _428.u_mood.x;
    p -= (_428.u_wind.zw * 0.4000000059604644775390625);
    float2 param = (p * 0.300000011920928955078125) + (float2(0.1599999964237213134765625, 0.0500000007450580596923828125) * t);
    float2 param_1 = (p * 0.949999988079071044921875) - (float2(0.0500000007450580596923828125, 0.10999999940395355224609375) * t);
    return smoothstep(0.4600000083446502685546875, 0.800000011920928955078125, (_noise(param) * 0.699999988079071044921875) + (_noise(param_1) * 0.300000011920928955078125));
}

static inline __attribute__((always_inline))
float3 mist(thread const float3& c, thread const float3& p, constant Uniforms& _428, texture2d<float> u_moon, sampler u_moonSmplr, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float t = _428.u_mood.x;
    float2 param = p.xy;
    float _3717 = bank(param, _428);
    float low = _3717 * (1.0 - smoothstep(0.1500000059604644775390625, 1.10000002384185791015625, p.z));
    float2 param_1 = ((((p.xy - (_428.u_wind.zw * 0.4000000059604644775390625)) + float2(p.z * 0.699999988079071044921875)) * 0.10999999940395355224609375) - (float2(0.04500000178813934326171875, 0.0199999995529651641845703125) * t)) + float2(31.0);
    float high = smoothstep(0.5, 0.89999997615814208984375, _noise(param_1)) * (1.0 - smoothstep(1.0, 3.5, p.z));
    float _3756;
    if (_428.u_tall.w > 0.5)
    {
        float3 param_2 = p + float3(0.0, 0.0, 0.300000011920928955078125);
        float3 param_3 = float3(0.0, 0.0, 1.0);
        _3756 = probes(param_2, param_3, _428, u_probes, u_probesSmplr).w;
    }
    else
    {
        _3756 = 1.0;
    }
    float under = _3756;
    float2 param_4 = p.xy;
    return c + ((((((float3(0.054999999701976776123046875, 0.085000000894069671630859375, 0.125) * _428.u_mood.y) * (low + (high * 0.550000011920928955078125))) * (1.0 + (1.60000002384185791015625 * damp(param_4, _428, u_moon, u_moonSmplr)))) * _428.u_sky.xyz) * _428.u_lamp.w) * under);
}

static inline __attribute__((always_inline))
float3 lamplit(thread const float3& c, thread const float3& p, constant Uniforms& _428, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_fog, sampler u_fogSmplr)
{
    if (_428.u_light.w <= 0.0)
    {
        return c;
    }
    float2 param = float2(1.22399997711181640625);
    float2 slant = turned(param, _428);
    float2 g = p.xy + (slant * p.z);
    float2 off = abs((g - _428.u_light.xy) - ((slant * 2.0) * 0.5));
    bool _3617 = fast::max(off.x, off.y) > 12.700000762939453125;
    bool _3624;
    if (!_3617)
    {
        _3624 = p.z >= 2.0;
    }
    else
    {
        _3624 = _3617;
    }
    if (_3624)
    {
        return c;
    }
    float4 at = u_fog.sample(u_fogSmplr, (g / float2(26.40000152587890625)), level(0.0));
    float h = (fast::max(p.z, 0.0) / 2.0) * 4.0;
    int i = int(h);
    float _3652;
    if (i < 3)
    {
        _3652 = at[i + 1];
    }
    else
    {
        _3652 = 0.0;
    }
    float s = mix(at[i], _3652, h - float(i));
    float3 from = p - _428.u_light.xyz;
    float d = fast::max(length(from), 0.001000000047497451305389404296875);
    float2 param_1 = g;
    float _3685 = bank(param_1, _428);
    float3 param_2 = from / float3(d);
    float param_3 = d;
    int param_4 = 0;
    float param_5 = 16.0;
    return c + (((((((float3(1.0, 0.699999988079071044921875, 0.4199999868869781494140625) * s) * s) * 1.10000002384185791015625) * (0.60000002384185791015625 + (0.800000011920928955078125 * _3685))) * _428.u_lamp.xyz) * _428.u_lamp.w) * stained(param_2, param_3, param_4, param_5, _428, u_lantern, u_lanternSmplr));
}

static inline __attribute__((always_inline))
float3 dust(thread const float3& p, constant Uniforms& _428, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_moon, sampler u_moonSmplr, texture2d<float> u_probes, sampler u_probesSmplr, thread float4& gl_FragCoord)
{
    float2 param = float2(-0.611999988555908203125);
    float3 view = fast::normalize(float3(turned(param, _428), 0.5));
    float2 param_1 = gl_FragCoord.xy + _428.u_grid.xy;
    float shift = bayer(param_1);
    int steps = (_428.u_snow.z > 0.5) ? 48 : 12;
    float far = 28.799999237060546875 / float(steps);
    float3 lit_air = float3(0.0);
    float _4443;
    for (int i = 0; i < steps; i++)
    {
        float3 q = p + ((view * (float(i) + shift)) * far);
        float thin = 1.0 - smoothstep(20.0, 32.0, q.z);
        if (thin <= 0.0)
        {
            break;
        }
        float3 param_2 = q;
        float4 pane = moon_stained(param_2, _428, u_moon, u_moonSmplr);
        bool _4436 = _428.u_tall.w > 0.5;
        bool _4442;
        if (_4436)
        {
            _4442 = pane.w < 1.0;
        }
        else
        {
            _4442 = _4436;
        }
        if (_4442)
        {
            float3 param_3 = q;
            float3 param_4 = float3(0.0);
            _4443 = 1.0 - smoothstep(0.0500000007450580596923828125, 0.5, probes(param_3, param_4, _428, u_probes, u_probesSmplr).w);
        }
        else
        {
            _4443 = 1.0;
        }
        float under = _4443;
        under = mix(under, 6.0, pane.w);
        if (under > 0.0)
        {
            float3 param_5 = q;
            float2 param_6 = (q.xy * 0.449999988079071044921875) + (float2(0.300000011920928955078125, -0.20000000298023223876953125) * q.z);
            lit_air += (pane.xyz * (((moon_seen(param_5, _428, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr) * under) * thin) * (0.550000011920928955078125 + (0.89999997615814208984375 * _noise(param_6)))));
        }
    }
    if (_428.u_snow.z > 0.5)
    {
        lit_air *= (12.0 / float(steps));
    }
    float3 c = ((((float3(0.300000011920928955078125, 0.4199999868869781494140625, 0.7200000286102294921875) * _428.u_mood.y) * _428.u_direct.xyz) * _428.u_sky.xyz) * lit_air) * 0.0350000001490116119384765625;
    float _4572;
    for (int i_1 = 0; i_1 < int(_428.u_air.z); i_1++)
    {
        float4 at = _428.u_lamps[2 * i_1];
        float4 colour = _428.u_lamps[(2 * i_1) + 1];
        float3 off = (p + (view * fast::max(dot(at.xyz - p, view), 0.0))) - at.xyz;
        float d = length(off);
        float glow = fast::max(1.0 - (d / (at.w * 0.449999988079071044921875)), 0.0);
        if (glow <= 0.0)
        {
            continue;
        }
        if (d < 0.300000011920928955078125)
        {
            _4572 = 1.0;
        }
        else
        {
            float3 param_7 = off / float3(d);
            float2 param_8 = toward_at(param_7, _428);
            float param_9 = d;
            int param_10 = i_1 + 1;
            float param_11 = colour.w;
            _4572 = past(param_8, param_9, param_10, param_11, _428, u_lantern, u_lanternSmplr);
        }
        float seen = _4572;
        float3 param_12 = off / float3(fast::max(d, 0.001000000047497451305389404296875));
        float param_13 = d;
        int param_14 = i_1 + 1;
        float param_15 = colour.w;
        c += (((((((colour.xyz * glow) * glow) * glow) * (0.20000000298023223876953125 + (0.800000011920928955078125 * seen))) * 0.0900000035762786865234375) * _428.u_lamp.w) * stained(param_12, param_13, param_14, param_15, _428, u_lantern, u_lanternSmplr));
    }
    c *= _428.u_air.y;
    return c / float3(1.0 + (fast::max(c.x, fast::max(c.y, c.z)) * 2.0));
}

fragment main0_out main0(main0_in in [[stage_in]], constant Uniforms& _428 [[buffer(0)]], texture2d<float> u_lantern [[texture(0)]], texture2d<float> u_moon [[texture(1)]], texture2d<float> u_probes [[texture(2)]], texture2d<float> u_fog [[texture(3)]], sampler u_lanternSmplr [[sampler(0)]], sampler u_moonSmplr [[sampler(1)]], sampler u_probesSmplr [[sampler(2)]], sampler u_fogSmplr [[sampler(3)]], float4 gl_FragCoord [[position]])
{
    main0_out out = {};
    bool loose = false;
    float material = floor(in.v_color.w + 0.5);
    bool mirror = _428.u_grid.z > 1.5;
    bool _4662 = _428.u_grid.z > 0.5;
    bool _4668;
    if (_4662)
    {
        _4668 = _428.u_grid.z < 2.5;
    }
    else
    {
        _4668 = _4662;
    }
    bool actor = _4668;
    float high = in.v_pos.z - (-0.20000000298023223876953125);
    bool fine = material >= 16.0;
    bool placed = _428.u_grid.w > 1.5;
    if (fine)
    {
        material -= 16.0;
    }
    bool _4691;
    if (fine)
    {
        _4691 = _428.u_grid.z < 0.5;
    }
    else
    {
        _4691 = fine;
    }
    bool _4697;
    if (_4691)
    {
        _4697 = _428.u_grid.w < 0.5;
    }
    else
    {
        _4697 = _4691;
    }
    if (_4697)
    {
        discard_fragment();
    }
    bool _4709;
    if (mirror)
    {
        _4709 = (high < 0.0) || (material == 2.0);
    }
    else
    {
        _4709 = mirror;
    }
    if (_4709)
    {
        discard_fragment();
    }
    if (mirror && (material == 3.0))
    {
        out.frag = float4(0.0);
        return out;
    }
    bool _4723 = material == 2.0;
    bool _4731;
    if (_4723)
    {
        float2 param = in.v_pos.xy;
        _4731 = damp(param, _428, u_moon, u_moonSmplr) < 0.5;
    }
    else
    {
        _4731 = _4723;
    }
    if (_4731)
    {
        discard_fragment();
    }
    bool _4737 = _428.u_turn.z > 0.0;
    bool _4751;
    if (_4737)
    {
        float2 param_1 = gl_FragCoord.xy + _428.u_grid.xy;
        _4751 = bayer(param_1) < _428.u_turn.z;
    }
    else
    {
        _4751 = _4737;
    }
    if (_4751)
    {
        discard_fragment();
    }
    bool _4761 = ((!actor) || placed) && (!mirror);
    bool _4767;
    if (_4761)
    {
        _4767 = _428.u_fx.y > 0.5;
    }
    else
    {
        _4767 = _4761;
    }
    bool _4773 = (_4767 && (material != 3.0)) && (material != 2.0);
    bool _4779;
    if (_4773)
    {
        _4779 = in.v_pos.z > 0.25;
    }
    else
    {
        _4779 = _4773;
    }
    if (_4779)
    {
        float3 param_2 = in.v_pos;
        float3 here = iso(param_2, _428);
        float3 param_3 = _428.u_player.xyz + float3(0.0, 0.0, 0.800000011920928955078125);
        float3 him = iso(param_3, _428);
        float2 off = (here.xy - him.xy) / float2(_428.u_player.w);
        float hole = 1.0 - smoothstep(1.2000000476837158203125, 2.2999999523162841796875, length(off * float2(0.85000002384185791015625, 0.800000011920928955078125)) / _428.u_fx.y);
        bool _4824 = here.z < (him.z - (0.01200000010430812835693359375 * _428.u_tall.z));
        bool _4838;
        if (_4824)
        {
            float2 param_4 = gl_FragCoord.xy + _428.u_grid.xy;
            _4838 = bayer(param_4) < (hole * 1.60000002384185791015625);
        }
        else
        {
            _4838 = _4824;
        }
        if (_4838)
        {
            discard_fragment();
        }
    }
    bool _4844 = _428.u_air.x > 0.0;
    bool _4851;
    if (_4844)
    {
        _4851 = (!actor) || placed;
    }
    else
    {
        _4851 = _4844;
    }
    bool _4854 = _4851 && (material != 2.0);
    bool _4869;
    if (_4854)
    {
        float2 param_5 = gl_FragCoord.xy + _428.u_grid.xy;
        float3 param_6 = in.v_pos;
        _4869 = bayer(param_5) < opened(param_6, _428);
    }
    else
    {
        _4869 = _4854;
    }
    if (_4869)
    {
        discard_fragment();
    }
    bool _4874 = material == 9.0;
    bool _4886;
    if (_4874)
    {
        float2 param_7 = gl_FragCoord.xy + _428.u_grid.xy;
        _4886 = bayer(param_7) > 0.4000000059604644775390625;
    }
    else
    {
        _4886 = _4874;
    }
    if (_4886)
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
            c = water(param_8, loose, _428, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr, u_probes, u_probesSmplr, in.v_pos);
        }
        else
        {
            if (placed)
            {
                float3 param_9 = in.v_pos;
                float3 param_10 = fast::normalize(in.v_normal);
                float3 param_11 = in.v_color.xyz * 1.7000000476837158203125;
                float param_12 = material;
                float3 _4925 = weathered(param_9, param_10, param_11, param_12, loose, _428, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr, u_probes, u_probesSmplr);
                c = _4925;
            }
            else
            {
                if (actor)
                {
                    float3 n = fast::normalize(in.v_normal);
                    float2 param_13 = float2(-0.61000001430511474609375);
                    float3 view = float3(turned(param_13, _428), 0.5);
                    float2 param_14 = n.xy;
                    float3 seen = float3(unturned(param_14, _428), n.z);
                    float deep = _428.u_snow.y;
                    float3 param_15 = in.v_pos;
                    float3 param_16 = n;
                    float3 param_17 = float3(1.2999999523162841796875);
                    float3 light = lit(param_15, param_16, param_17, loose, _428, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr, u_probes, u_probesSmplr) + (float3(0.75, 0.85000002384185791015625, 1.0) * mix(0.14000000059604644775390625 + (0.23999999463558197021484375 * fast::max(dot(n, view), 0.0)), 0.0500000007450580596923828125 + (0.100000001490116119384765625 * fast::max(dot(n, view), 0.0)), deep));
                    float e = fast::max(light.x, fast::max(light.y, light.z));
                    float4 steps = float4(smoothstep(0.25, 0.449999988079071044921875, e), smoothstep(0.449999988079071044921875, 0.699999988079071044921875, e), smoothstep(0.699999988079071044921875, 1.0499999523162841796875, e), smoothstep(1.0499999523162841796875, 1.60000002384185791015625, e));
                    float level0 = mix(0.3400000035762786865234375 + (0.17000000178813934326171875 * dot(steps, float4(1.0))), 0.100000001490116119384765625 + dot(steps, float4(0.1599999964237213134765625, 0.2199999988079071044921875, 0.2599999904632568359375, 0.300000011920928955078125)), deep);
                    float facing = dot(seen, float3(-0.7200000286102294921875, 0.119999997317790985107421875, 0.680000007152557373046875));
                    level0 *= mix(0.579999983310699462890625 + (0.560000002384185791015625 * smoothstep(-0.300000011920928955078125, 0.949999988079071044921875, facing)), 0.1599999964237213134765625 + (1.2000000476837158203125 * smoothstep(0.0, 0.949999988079071044921875, facing)), deep);
                    c = ((in.v_color.xyz * light) / float3(e)) * level0;
                    float rim = smoothstep(0.550000011920928955078125, 0.25, dot(n, view)) * smoothstep(0.20000000298023223876953125, 0.5, dot(seen, float3(-0.60000002384185791015625, 0.60000002384185791015625, 0.5)));
                    c += (((float3(0.07999999821186065673828125, 0.12999999523162841796875, 0.2199999988079071044921875) * rim) * _428.u_sky.xyz) * (1.0 + (1.60000002384185791015625 * deep)));
                    c += float3(0.006000000052154064178466796875);
                }
                else
                {
                    float _5074;
                    if (material == 3.0)
                    {
                        float2 param_18 = in.v_pos.xy * 2.2999999523162841796875;
                        float2 param_19 = (in.v_pos.xy * 7.0) + float2(9.0);
                        _5074 = 0.3499999940395355224609375 + ((1.5 * _noise(param_18)) * _noise(param_19));
                    }
                    else
                    {
                        float2 param_20 = (in.v_pos.xy * 6.0) + float2(in.v_pos.z * 1.7000000476837158203125, in.v_pos.z * 5.0);
                        _5074 = 1.10000002384185791015625 + (1.0 * _noise(param_20));
                    }
                    float grain = _5074;
                    float3 n_1 = fast::normalize(in.v_normal);
                    if ((material == 8.0) || (material == 9.0))
                    {
                        float2 param_21 = float2(-0.61000001430511474609375);
                        if (dot(n_1, float3(turned(param_21, _428), 0.5)) < 0.0)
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
                        c = lit(param_23, param_24, param_25, loose, _428, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr, u_probes, u_probesSmplr) + lit(param_26, param_27, param_28, loose, _428, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr, u_probes, u_probesSmplr);
                        c /= float3(1.0 + (fast::max(c.x, fast::max(c.y, c.z)) * 0.89999997615814208984375));
                    }
                    else
                    {
                        float3 param_29 = in.v_pos;
                        float3 param_30 = n_1;
                        float3 param_31 = in.v_color.xyz * grain;
                        float param_32 = material;
                        float3 _5194 = weathered(param_29, param_30, param_31, param_32, loose, _428, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr, u_probes, u_probesSmplr);
                        c = _5194;
                    }
                }
            }
        }
    }
    if ((!actor) || placed)
    {
        float3 param_33 = c;
        float3 param_34 = in.v_pos;
        c = mist(param_33, param_34, _428, u_moon, u_moonSmplr, u_probes, u_probesSmplr);
    }
    if (((!actor) || placed) && (material != 6.0))
    {
        float3 param_35 = c;
        float3 param_36 = in.v_pos;
        c = lamplit(param_35, param_36, _428, u_lantern, u_lanternSmplr, u_fog, u_fogSmplr);
    }
    bool _5222 = _428.u_air.y > 0.0;
    bool _5228;
    if (_5222)
    {
        _5228 = _428.u_grid.z < 0.5;
    }
    else
    {
        _5228 = _5222;
    }
    bool _5234;
    if (_5228)
    {
        _5234 = _428.u_grid.w < 0.5;
    }
    else
    {
        _5234 = _5228;
    }
    if (_5234)
    {
        float3 param_37 = in.v_pos;
        c += dust(param_37, _428, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr, u_probes, u_probesSmplr, gl_FragCoord);
    }
    bool _5255;
    if (actor)
    {
        _5255 = fast::max(c.x, fast::max(c.y, c.z)) == 0.0;
    }
    else
    {
        _5255 = actor;
    }
    bool shadow = _5255;
    bool _5275;
    if (shadow)
    {
        bool _5261 = _428.u_shade.x > 0.5;
        bool _5274;
        if (!_5261)
        {
            float2 param_38 = gl_FragCoord.xy + _428.u_grid.xy;
            _5274 = bayer(param_38) > 0.60000002384185791015625;
        }
        else
        {
            _5274 = _5261;
        }
        _5275 = _5274;
    }
    else
    {
        _5275 = shadow;
    }
    if (_5275)
    {
        discard_fragment();
    }
    if (mirror)
    {
        if (shadow)
        {
            discard_fragment();
        }
        float _5288;
        if (actor)
        {
            _5288 = mix(1.0, 0.60000002384185791015625, smoothstep(0.300000011920928955078125, 2.400000095367431640625, high));
        }
        else
        {
            _5288 = mix(0.800000011920928955078125, 0.300000011920928955078125, smoothstep(0.300000011920928955078125, 5.0, high));
        }
        out.frag = float4(c, _5288);
        return out;
    }
    out.frag = float4(c, (material + 1.0) / 16.0);
    return out;
}

//@ cells.vert 403f10cf2ed63ef6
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
    float4 u_shade;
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

//@ cells.frag a34fa7686491a4d7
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
    float4 u_shade;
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
    float _233 = hash(param);
    float x = (bright * 16.0) + ((_233 - 0.5) * 3.0);
    float material = floor((c.w * 16.0) + 0.5) - 1.0;
    float row = ((24.0 + material) - float(material >= 7.0)) - float(material == 9.0);
    float2 in_cell = fract(at);
    float2 glyph = float2(in_cell.x, 1.0 - in_cell.y);
    float inside = 1.0;
    if (_88.u_turn.w > 0.0)
    {
        float size = 1.0 - ((_88.u_turn.w * 0.4000000059604644775390625) * (1.0 - bright));
        float2 param_1 = id + float2(7.0);
        float _298 = hash(param_1);
        glyph = (((glyph - float2(0.5)) / float2(size)) + float2(0.5)) + float2(0.0, ((_298 - 0.5) * 0.1599999964237213134765625) * _88.u_turn.w);
        bool _311 = all(glyph >= float2(0.0));
        bool _318;
        if (_311)
        {
            _318 = all(glyph <= float2(1.0));
        }
        else
        {
            _318 = _311;
        }
        inside = float(_318);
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
    float3 _465 = grade(param_2, param_3, param_4, _88);
    out.frag = float4(_465, glows);
    return out;
}

//@ letters.vert 076bc0f7d0f289d1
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
    float4 u_shade;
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

//@ letters.frag 324045df871843a5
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
    float4 u_shade;
};

constant spvUnsafeArray<float4, 5> _378 = spvUnsafeArray<float4, 5>({ float4(0.939999997615814208984375, 0.3400000035762786865234375, 0.89999997615814208984375, 0.699999988079071044921875), float4(0.2599999904632568359375, 0.9700000286102294921875, 2.2999999523162841796875, 1.2999999523162841796875), float4(-0.769999980926513671875, 0.63999998569488525390625, 3.400000095367431640625, 1.60000002384185791015625), float4(0.63999998569488525390625, -0.769999980926513671875, 4.599999904632568359375, 2.099999904632568359375), float4(-0.17000000178813934326171875, -0.980000019073486328125, 6.099999904632568359375, 2.400000095367431640625) });
constant spvUnsafeArray<float, 5> _387 = spvUnsafeArray<float, 5>({ 0.0500000007450580596923828125, 0.064999997615814208984375, 0.054999999701976776123046875, 0.04500000178813934326171875, 0.02999999932944774627685546875 });
constant spvUnsafeArray<float2, 6> _845 = spvUnsafeArray<float2, 6>({ float2(1.0, 0.0), float2(0.0, 1.0), float2(1.0), float2(-1.0, 1.0), float2(2.0, 0.0), float2(0.0, 2.0) });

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
        float4 w = _378[i];
        float2 param = (p * 0.449999988079071044921875) + float2(float(i) * 7.30000019073486328125);
        float bend = 1.60000002384185791015625 * _noise(param);
        slope += ((w.xy * _387[i]) * cos((((dot(w.xy, p) * w.z) - (w.w * t)) + bend) + (float(i) * 1.89999997615814208984375)));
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
    bool _494 = _195.u_open.w > 0.4000000059604644775390625;
    bool _505;
    if (_494)
    {
        float2 param = p;
        float param_1 = _195.u_open.w;
        _505 = puddles(param, param_1) > 0.20000000298023223876953125;
    }
    else
    {
        _505 = _494;
    }
    return _505;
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
        bool _546 = (behind < 0.0) || (behind > 1.60000002384185791015625);
        bool _561;
        if (!_546)
        {
            bool _552 = r.w < 0.0;
            bool _560;
            if (_552)
            {
                float2 param = r.xy;
                _560 = !splashes(param, _195);
            }
            else
            {
                _560 = _552;
            }
            _561 = _560;
        }
        else
        {
            _561 = _546;
        }
        if (_561)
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
    bool _728 = c.w > 0.0;
    bool _736;
    if (_728)
    {
        float3 param = c.xyz;
        _736 = peak(param) > 0.0;
    }
    else
    {
        _736 = _728;
    }
    return _736;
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
    float3 _1029 = grade(param, param_1, param_2, _195);
    frag = float4(_1029, (_195.u_grid.w > 0.5) ? 0.0 : glows);
}

static inline __attribute__((always_inline))
float beyond(thread const float2& cell, thread const float2& step_, thread const float& depth, constant Uniforms& _195, texture2d<float> tex1, sampler tex1Smplr, texture2d<float> tex3, sampler tex3Smplr)
{
    int2 p = int2(((cell + step_) + float2(0.5)) * float2(4.0, 6.0));
    int2 param = p;
    float _817;
    if (solid_at(param, tex1, tex1Smplr))
    {
        _817 = (tex3.read(uint2(p), 0).x - depth) / (0.0108000002801418304443359375 * _195.u_tall.z);
    }
    else
    {
        _817 = 9.0;
    }
    return _817;
}

static inline __attribute__((always_inline))
float3 relief(thread const float2& cell, thread const float& depth, constant Uniforms& _195, texture2d<float> tex1, sampler tex1Smplr, texture2d<float> tex3, sampler tex3Smplr)
{
    float shade = 0.0;
    float edge = 0.0;
    float sum = 0.0;
    float count = 0.0;
    float2 _906;
    float _922;
    for (int i = 0; i < 6; i++)
    {
        float2 param = cell;
        float2 param_1 = _845[i];
        float param_2 = depth;
        float a = beyond(param, param_1, param_2, _195, tex1, tex1Smplr, tex3, tex3Smplr);
        float2 param_3 = cell;
        float2 param_4 = -_845[i];
        float param_5 = depth;
        float b = beyond(param_3, param_4, param_5, _195, tex1, tex1Smplr, tex3, tex3Smplr);
        float reach = (i < 4) ? 1.0 : 0.60000002384185791015625;
        for (int side = 0; side < 2; side++)
        {
            float here = (side == 0) ? a : b;
            float there = (side == 0) ? b : a;
            if (side == 0)
            {
                _906 = _845[i];
            }
            else
            {
                _906 = -_845[i];
            }
            float2 to = _906;
            if (there < 8.0)
            {
                _922 = fast::clamp(-there, -0.119999997317790985107421875, 0.119999997317790985107421875);
            }
            else
            {
                _922 = 0.0;
            }
            float slope = _922;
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
        float3 _1129 = afloat(param, _195);
        float2 at_1 = _1129.xy;
        float2 param_1 = at_1;
        float param_2 = _195.u_mood.x;
        float2 param_3 = at_1;
        float2 param_4 = waves(param_1, param_2) + rings(param_3, _195).xy;
        float2 slope = unturned(param_4, _195);
        float2 swerve = float2(slope.x - slope.y, slope.x + slope.y);
        from += (((swerve * float2(0.550000011920928955078125, 0.3499999940395355224609375)) * _195.u_player.w) / _195.u_cell.xy);
        facing = smoothstep(-0.1599999964237213134765625, 0.0199999995529651641845703125, swerve.y);
        float2 param_5 = gl_FragCoord.xy;
        float3 _1178 = afloat(param_5, _195);
        float3 param_6 = _1178;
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
    float _1271 = nearest(param_9, param_10, tex1, tex1Smplr, tex3, tex3Smplr);
    float cover = param_10;
    float depth = _1271;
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
        bool _1301;
        if (!mirror)
        {
            _1301 = tex1.read(uint2(int2(at * float2(4.0, 6.0))), 0).w == 0.0;
        }
        else
        {
            _1301 = mirror;
        }
        if (_1301)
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
        float _1334;
        if (top < 0.5)
        {
            _1334 = 1.0;
        }
        else
        {
            _1334 = (top < 0.800000011920928955078125) ? 2.0 : 3.0;
        }
        steps = _1334;
    }
    float close_by = smoothstep(8.0, 11.0, _195.u_player.w / _195.u_cell.y);
    float3 _1351;
    if (drawing)
    {
        _1351 = float3(0.0);
    }
    else
    {
        float2 param_16 = from;
        float param_17 = depth;
        _1351 = relief(param_16, param_17, _195, tex1, tex1Smplr, tex3, tex3Smplr) * close_by;
    }
    float3 form = _1351;
    steps *= ((1.0 + (0.25 * fast::min(form.z, 0.0))) - (0.20000000298023223876953125 * form.x));
    int2 key = int2(0);
    for (int i_1 = 0; i_1 < 6; i_1++)
    {
        int level0 = int((steps * powr(v[i_1] / top, 1.60000002384185791015625)) + 0.5);
        int _1396 = i_1 / 3;
        key[_1396] += (level0 << (2 * (i_1 % 3)));
    }
    float2 param_18 = cell + _195.u_grid.xy;
    float _1420 = hash(param_18);
    float letter = floor((tex2.read(uint2(key), 0)[int(_1420 * 4.0) & 3] * 255.0) + 0.5);
    float2 in_cell = fract(at);
    float2 slot = float2(mod(letter, 16.0), floor(letter / 16.0));
    float2 px = ((slot + float2(in_cell.x, 0.0)) * float2(32.0, 52.0)) + float2(0.0, 0.0 + ((1.0 - in_cell.y) * 40.0));
    float lod = log2(fast::max(32.0 / _195.u_cell.x, 40.0 / _195.u_cell.y)) - 0.800000011920928955078125;
    float ink = tex0.sample(tex0Smplr, (px / float2(int2(tex0.get_width(), tex0.get_height()))), level(lod)).x;
    float _1481;
    if (top < 0.0500000007450580596923828125)
    {
        _1481 = 0.0;
    }
    else
    {
        _1481 = 0.25 + (0.949999988079071044921875 * top);
    }
    float lit = _1481;
    if (drawing)
    {
        lit = 0.07999999821186065673828125 + ((1.10000002384185791015625 * top) * top);
        lit *= mix(0.300000011920928955078125, 1.0, smoothstep(0.5, 0.949999988079071044921875, mean / fast::max(top, 0.001000000047497451305389404296875)));
    }
    float backing = drawing ? 0.2199999988079071044921875 : 0.300000011920928955078125;
    float _1512;
    if (drawing)
    {
        _1512 = 0.0;
    }
    else
    {
        _1512 = _195.u_turn.w;
    }
    float wash = _1512;
    float3 own = sum.xyz / float3(fast::max(cover, 0.5));
    if (wash > 0.0)
    {
        float4 texel = tex1.read(uint2(int2(from * float2(4.0, 6.0))), 0);
        bool _1540 = texel.w > 0.0;
        bool _1548;
        if (_1540)
        {
            float3 param_19 = texel.xyz;
            _1548 = peak(param_19) > 0.0;
        }
        else
        {
            _1548 = _1540;
        }
        bool there = _1548;
        if ((!there) && (ink < 0.3499999940395355224609375))
        {
            bool _1563;
            if (!mirror)
            {
                _1563 = texel.w == 0.0;
            }
            else
            {
                _1563 = mirror;
            }
            bool _1568;
            if (!_1563)
            {
                _1568 = on_water(_195, gl_FragCoord, tex4, tex4Smplr);
            }
            else
            {
                _1568 = _1563;
            }
            if (_1568)
            {
                discard_fragment();
            }
            float3 param_20 = float3(0.0);
            float param_21 = depth;
            float param_22 = 0.0;
            put(param_20, param_21, param_22, _195, out.gl_FragDepth, out.frag);
            return out;
        }
        float3 _1579;
        if (there)
        {
            _1579 = mix(sum.xyz / float3(cover), texel.xyz, float3(0.699999988079071044921875));
        }
        else
        {
            _1579 = sum.xyz / float3(cover);
        }
        own = _1579;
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
        out.gl_FragDepth = in_mirror(param_25, param_26);
        c_1 = fast::min(c_1, float3(0.800000011920928955078125)) * float3(0.660000026226043701171875, 0.7599999904632568359375, 1.0);
        float3 param_27 = c_1;
        float param_28 = ((sheet * 2.0) - 1.0) * _195.u_tall.y;
        float param_29 = 0.550000011920928955078125;
        float3 _1705 = grade(param_27, param_28, param_29, _195);
        float _1707;
        if (first)
        {
            _1707 = 0.0;
        }
        else
        {
            _1707 = best.w * mix(0.449999988079071044921875, 1.0, facing);
        }
        out.frag = float4(_1705, _1707);
        return out;
    }
    bool _1727 = best.w > 0.4199999868869781494140625;
    bool _1734;
    if (_1727)
    {
        _1734 = best.w < 0.4699999988079071044921875;
    }
    else
    {
        _1734 = _1727;
    }
    float3 param_30 = c_1;
    float param_31 = drawing ? 0.0 : depth;
    float param_32 = float(_1734);
    put(param_30, param_31, param_32, _195, out.gl_FragDepth, out.frag);
    return out;
}

//@ bright.vert b622af5c5c6611b4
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
    float4 u_shade;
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

//@ bright.frag c9a24926dde44799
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
    float4 u_shade;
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

//@ blur.vert 5a91cd8bdf0093a9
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
    float4 u_shade;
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

//@ blur.frag 654d68170c87359e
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
    float4 u_shade;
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

//@ compose.vert 403f10cf2ed63ef6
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
    float4 u_shade;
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

//@ compose.frag 610782e5e9521269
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
    float4 u_shade;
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
        float2 _104;
        if (dot(at, _82.u_grid.xy) > _82.u_grid.z)
        {
            _104 = _82.u_cell.xy;
        }
        else
        {
            _104 = -_82.u_cell.xy;
        }
        at -= _104;
    }
    float2 uv = at / _82.u_view.zw;
    float3 c = tex0.sample(tex0Smplr, uv).xyz;
    float3 glow = tex1.sample(tex1Smplr, uv).xyz;
    glow *= (((float3(1.0) - (c * 0.699999988079071044921875)) * (0.60000002384185791015625 / (1.0 + (1.5 * fast::max(glow.x, fast::max(glow.y, glow.z)))))) * _82.u_sky.w);
    float3 _174;
    if (all(glow == float3(0.0)))
    {
        _174 = float3(0.0);
    }
    else
    {
        float2 param = gl_FragCoord.xy;
        _174 = float3((bayer(param) - 0.5) / 255.0);
    }
    float3 grain = _174;
    out.frag = float4((c + glow) + grain, 1.0);
    return out;
}

//@ glyph.vert 8c080deb23f14aa9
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
    float4 u_shade;
};

constant spvUnsafeArray<float4, 5> _1509 = spvUnsafeArray<float4, 5>({ float4(0.939999997615814208984375, 0.3400000035762786865234375, 0.89999997615814208984375, 0.699999988079071044921875), float4(0.2599999904632568359375, 0.9700000286102294921875, 2.2999999523162841796875, 1.2999999523162841796875), float4(-0.769999980926513671875, 0.63999998569488525390625, 3.400000095367431640625, 1.60000002384185791015625), float4(0.63999998569488525390625, -0.769999980926513671875, 4.599999904632568359375, 2.099999904632568359375), float4(-0.17000000178813934326171875, -0.980000019073486328125, 6.099999904632568359375, 2.400000095367431640625) });
constant spvUnsafeArray<float, 5> _1517 = spvUnsafeArray<float, 5>({ 0.0500000007450580596923828125, 0.064999997615814208984375, 0.054999999701976776123046875, 0.04500000178813934326171875, 0.02999999932944774627685546875 });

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
    float _342 = hash(param);
    float2 param_1 = i + float2(1.0, 0.0);
    float _349 = hash(param_1);
    float2 param_2 = i + float2(0.0, 1.0);
    float _357 = hash(param_2);
    float2 param_3 = i + float2(1.0);
    float _362 = hash(param_3);
    return mix(mix(_342, _349, f.x), mix(_357, _362, f.x), f.y);
}

static inline __attribute__((always_inline))
float2 unturned(thread const float2& v, constant Uniforms& _381)
{
    return float2((v.x * _381.u_turn.x) + (v.y * _381.u_turn.y), (v.y * _381.u_turn.x) - (v.x * _381.u_turn.y));
}

static inline __attribute__((always_inline))
float gust(thread const float2& q)
{
    float2 param = q * 0.2199999988079071044921875;
    float2 param_1 = (q * 0.61000001430511474609375) + float2(7.0);
    return smoothstep(0.4199999868869781494140625, 0.800000011920928955078125, (_noise(param) * 0.800000011920928955078125) + (_noise(param_1) * 0.20000000298023223876953125));
}

static inline __attribute__((always_inline))
float3 leaning(thread const float2& at, thread const float& sway, thread const float& up, constant Uniforms& _381)
{
    float t = _381.u_mood.x;
    float blows = length(_381.u_plants.xy);
    float2 q = at - (_381.u_wind.zw * 1.60000002384185791015625);
    float2 back = ((_381.u_plants.xy * 1.60000002384185791015625) * 2.5) * (0.2199999988079071044921875 + (0.100000001490116119384765625 * fast::min(up, 5.0)));
    float2 param = q + back;
    float2 param_1 = q + (back * 3.0);
    float push = fast::max((1.4500000476837158203125 * gust(param)) - (0.449999988079071044921875 * gust(param_1)), -0.4000000059604644775390625);
    float2 lean = (_381.u_plants.xy * sway) * (0.5 + (3.2000000476837158203125 * push));
    lean += ((float2(sin(((t * 1.39999997615814208984375) + (at.x * 0.60000002384185791015625)) + (at.y * 0.4000000059604644775390625)), sin(((t * 1.10000002384185791015625) + (at.y * 0.5)) - (at.x * 0.300000011920928955078125))) * sway) * (0.300000011920928955078125 + (0.25 * blows)));
    return float3(lean / float2(1.0 + (0.4000000059604644775390625 * length(lean))), push * fast::min(blows, 1.0));
}

static inline __attribute__((always_inline))
float2 trodden(thread const float3& root, constant Uniforms& _381)
{
    float2 sum = float2(0.0);
    for (int i = 0; i < int(_381.u_plants.w); i++)
    {
        float2 off = root.xy - _381.u_treads[i].xy;
        float far = length(off);
        float near = fast::max(1.0 - (far / 0.800000011920928955078125), 0.0) * _381.u_treads[i].w;
        bool _3887 = near > 0.0;
        bool _3898;
        if (_3887)
        {
            _3898 = abs(root.z - _381.u_treads[i].z) < 0.699999988079071044921875;
        }
        else
        {
            _3898 = _3887;
        }
        if (_3898)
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
float4 probes(thread const float3& p, thread const float3& n, constant Uniforms& _381, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float inside = 1.0 - smoothstep(10.0, 11.5, length(p.xy - _381.u_fx.zw));
    float4 none = float4(0.0, 0.0, 0.0, 1.0);
    if (_381.u_tall.w < 0.5)
    {
        float4 _2044;
        if (inside <= 0.0)
        {
            _2044 = none;
        }
        else
        {
            float3 param = p;
            _2044 = mix(none, fine_probes(param, u_probes, u_probesSmplr), float4(inside));
        }
        return _2044;
    }
    inside *= (1.0 - smoothstep(2.5, 3.2999999523162841796875, p.z));
    float2 off = abs(p.xy - _381.u_fx.zw);
    float edge = 1.0 - smoothstep(26.0, 30.0, fast::max(off.x, off.y));
    float4 _2090;
    if ((inside < 1.0) && (edge > 0.0))
    {
        float3 param_1 = p + (n * 0.699999988079071044921875);
        _2090 = mix(none, deep_probes(param_1, u_probes, u_probesSmplr), float4(edge));
    }
    else
    {
        _2090 = none;
    }
    float4 far = _2090;
    float4 _2108;
    if (inside > 0.0)
    {
        float3 param_2 = p;
        _2108 = mix(far, fine_probes(param_2, u_probes, u_probesSmplr), float4(inside));
    }
    else
    {
        _2108 = far;
    }
    return _2108;
}

static inline __attribute__((always_inline))
float open_sky(thread const float3& p, thread const float3& n, constant Uniforms& _381, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float3 param = p + (n * 0.300000011920928955078125);
    float3 param_1 = n;
    return smoothstep(0.300000011920928955078125, 0.699999988079071044921875, probes(param, param_1, _381, u_probes, u_probesSmplr).w);
}

static inline __attribute__((always_inline))
float air_at(thread const int3& cell, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    int2 xy = int2(mod(float2(cell.xy), float2(96.0)));
    int k = int(mod(float(cell.z), 24.0));
    int2 tile = int2((k / 4) % 3, (k / 4) / 3) * int2(96);
    return u_lantern.read(uint2(((tile + xy) + int2(0, 2336))), 0)[k & 3];
}

static inline __attribute__((always_inline))
float unshut(thread const float3& p, thread const float3& n, constant Uniforms& _381, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float low = _381.u_shade.y;
    float top = low + 6.0;
    float inside = (1.0 - smoothstep(10.0, 11.5, length(p.xy - _381.u_fx.zw))) * (1.0 - smoothstep(top - 1.5, top - 0.5, p.z));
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
int asked(thread const int& of, constant Uniforms& _381)
{
    int _2160;
    if (_381.u_grid.z > 0.5)
    {
        _2160 = of / 2;
    }
    else
    {
        _2160 = of;
    }
    return _2160;
}

static inline __attribute__((always_inline))
float2 point_in(thread const int& i, thread const float& far)
{
    float turn = float(i) * 2.399962902069091796875;
    return float2(cos(turn), sin(turn)) * far;
}

static inline __attribute__((always_inline))
float4 cast_at(thread const int2& at, constant Uniforms& _381, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    if (any(abs(float2(at) - (_381.u_fx.zw / float2(0.0625))) > float2(254.0)))
    {
        return float4(0.0);
    }
    return u_lantern.read(uint2((int2(mod(float2(at), float2(512.0))) + int2(0, 1792))), 0);
}

static inline __attribute__((always_inline))
float sixteen(thread const float2& rg)
{
    return ((rg.x * 65280.0) + (rg.y * 255.0)) / 65535.0;
}

static inline __attribute__((always_inline))
int2 moon_size(constant Uniforms& _381, texture2d<float> u_moon, sampler u_moonSmplr)
{
    return int2(u_moon.get_width(), u_moon.get_height()) / int2(1, (_381.u_snow.z > 0.5) ? 2 : 1);
}

static inline __attribute__((always_inline))
int2 held(thread const int2& from, constant Uniforms& _381, texture2d<float> u_moon, sampler u_moonSmplr)
{
    return (from + int2(_381.u_window.zw)) % moon_size(_381, u_moon, u_moonSmplr);
}

static inline __attribute__((always_inline))
float low_at(thread const int2& at, thread const bool& figures, constant Uniforms& _381, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_moon, sampler u_moonSmplr)
{
    if (figures)
    {
        int2 param = at;
        float2 param_1 = cast_at(param, _381, u_lantern, u_lanternSmplr).xy;
        return (sixteen(param_1) * _381.u_tall.x) + (-2.0);
    }
    int2 i = at - int2(_381.u_window.xy);
    bool _2207 = any(i < int2(0));
    bool _2215;
    if (!_2207)
    {
        _2215 = any(i >= moon_size(_381, u_moon, u_moonSmplr));
    }
    else
    {
        _2215 = _2207;
    }
    if (_2215)
    {
        return -2.0;
    }
    int2 param_2 = i;
    float2 param_3 = u_moon.read(uint2(held(param_2, _381, u_moon, u_moonSmplr)), 0).xy;
    return (sixteen(param_3) * _381.u_tall.x) + (-2.0);
}

static inline __attribute__((always_inline))
float over(thread const int2& at, thread const float2& g, thread const float& z, thread const float2& tilt, thread const bool& figures, constant Uniforms& _381, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_moon, sampler u_moonSmplr)
{
    float2 off = ((float2(at) + float2(0.5)) * (figures ? 0.0625 : 0.125)) - g;
    int2 param = at;
    bool param_1 = figures;
    return (low_at(param, param_1, _381, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr) - z) - fast::clamp(dot(tilt, off), -1.0, 1.0);
}

static inline __attribute__((always_inline))
float sun_part(thread const float2& g, thread const float& z, thread const float2& tilt, thread const bool& figures, constant Uniforms& _381, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_moon, sampler u_moonSmplr)
{
    float texel = figures ? 0.0625 : 0.125;
    float sum = 0.0;
    float count = 0.0;
    int param = 12;
    int looks = asked(param, _381);
    int param_1 = 8;
    int taps = asked(param_1, _381);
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
        float gap = over(param_4, param_5, param_6, param_7, param_8, _381, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr);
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
    float wide = fast::clamp(((sum / count) / _381.u_toward.z) * 0.0599999986588954925537109375, texel, 1.10000002384185791015625);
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
        float4 gaps = float4(over(param_11, param_12, param_13, param_14, param_15, _381, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr), over(param_16, param_17, param_18, param_19, param_20, _381, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr), over(param_21, param_22, param_23, param_24, param_25, _381, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr), over(param_26, param_27, param_28, param_29, param_30, _381, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr));
        float4 clear = float4(1.0) - smoothstep(float4(0.039999999105930328369140625), float4(0.100000001490116119384765625), gaps);
        seen += mix(mix(clear.x, clear.y, f.x), mix(clear.z, clear.w, f.x), f.y);
    }
    return seen / float(taps);
}

static inline __attribute__((always_inline))
float past_smoke(thread const float4& texel, thread const float& z, constant Uniforms& _381)
{
    float high = (texel.w * _381.u_tall.x) + (-2.0);
    return 1.0 - (texel.z * smoothstep(0.300000011920928955078125, -0.300000011920928955078125, z - high));
}

static inline __attribute__((always_inline))
float sun_seen(thread float3& p, thread const float3& n, constant Uniforms& _381, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_moon, sampler u_moonSmplr)
{
    p += (n * 0.039999999105930328369140625);
    float2 slant = _381.u_toward.xy / float2(_381.u_toward.z);
    float2 g = p.xy - (slant * p.z);
    float2 tilt = (-n.xy) / float2(fast::max(dot(n, float3(slant, 1.0)), 0.1500000059604644775390625));
    float2 param = g;
    float param_1 = p.z;
    float2 param_2 = tilt;
    bool param_3 = false;
    float2 param_4 = g;
    float param_5 = p.z;
    float2 param_6 = tilt;
    bool param_7 = true;
    float seen = fast::min(sun_part(param, param_1, param_2, param_3, _381, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr), sun_part(param_4, param_5, param_6, param_7, _381, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr));
    int2 param_8 = int2(floor(g / float2(0.0625)));
    float4 param_9 = cast_at(param_8, _381, u_lantern, u_lanternSmplr);
    float param_10 = p.z;
    return seen * past_smoke(param_9, param_10, _381);
}

static inline __attribute__((always_inline))
float under_moon(thread const int2& at, thread const float& z, constant Uniforms& _381, texture2d<float> u_moon, sampler u_moonSmplr)
{
    int2 param = at;
    float2 param_1 = u_moon.read(uint2(held(param, _381, u_moon, u_moonSmplr)), 0).xy;
    float low = (sixteen(param_1) * _381.u_tall.x) + (-2.0);
    return smoothstep(-0.300000011920928955078125, -0.0599999986588954925537109375, z - low);
}

static inline __attribute__((always_inline))
float world_seen(thread const float3& p, constant Uniforms& _381, texture2d<float> u_moon, sampler u_moonSmplr)
{
    float2 at = ((p.xy - ((_381.u_toward.xy / float2(_381.u_toward.z)) * p.z)) / float2(0.125)) - float2(0.5);
    int2 i = int2(floor(at)) - int2(_381.u_window.xy);
    bool _1180 = any(i < int2(0));
    bool _1190;
    if (!_1180)
    {
        _1190 = any((i + int2(1)) >= moon_size(_381, u_moon, u_moonSmplr));
    }
    else
    {
        _1190 = _1180;
    }
    if (_1190)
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
    return mix(mix(under_moon(param, param_1, _381, u_moon, u_moonSmplr), under_moon(param_2, param_3, _381, u_moon, u_moonSmplr), f.x), mix(under_moon(param_4, param_5, _381, u_moon, u_moonSmplr), under_moon(param_6, param_7, _381, u_moon, u_moonSmplr), f.x), f.y);
}

static inline __attribute__((always_inline))
float moon_seen(thread const float3& p, constant Uniforms& _381, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_moon, sampler u_moonSmplr)
{
    float3 param = p;
    float seen = world_seen(param, _381, u_moon, u_moonSmplr);
    if ((_381.u_shade.x < 0.5) || (seen <= 0.0))
    {
        return seen;
    }
    int2 param_1 = int2(floor((p.xy - ((_381.u_toward.xy / float2(_381.u_toward.z)) * p.z)) / float2(0.0625)));
    float4 t = cast_at(param_1, _381, u_lantern, u_lanternSmplr);
    float2 param_2 = t.xy;
    float4 param_3 = t;
    float param_4 = p.z;
    return (seen * smoothstep(-0.20000000298023223876953125, -0.0500000007450580596923828125, (p.z - (sixteen(param_2) * _381.u_tall.x)) - (-2.0))) * past_smoke(param_3, param_4, _381);
}

static inline __attribute__((always_inline))
float cloud(thread const float2& p, constant Uniforms& _381)
{
    float2 q = (p - (float2(0.3499999940395355224609375, 0.20000000298023223876953125) * _381.u_mood.x)) - (_381.u_wind.zw * 0.60000002384185791015625);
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
float4 past_pane(thread const int2& at, thread const float& z, constant Uniforms& _381, texture2d<float> u_moon, sampler u_moonSmplr)
{
    int2 param = at;
    float4 t = u_moon.read(uint2((held(param, _381, u_moon, u_moonSmplr) + int2(0, moon_size(_381, u_moon, u_moonSmplr).y))), 0);
    float2 param_1 = t.xy;
    float pane = (sixteen(param_1) * _381.u_tall.x) + (-2.0);
    float below = 1.0 - smoothstep(-0.300000011920928955078125, -0.0599999986588954925537109375, z - pane);
    float2 param_2 = t.zw;
    return float4(mix(float3(1.0), dye(param_2), float3(below)), below);
}

static inline __attribute__((always_inline))
float4 moon_stained(thread const float3& p, constant Uniforms& _381, texture2d<float> u_moon, sampler u_moonSmplr)
{
    if (_381.u_snow.z < 0.5)
    {
        return float4(1.0, 1.0, 1.0, 0.0);
    }
    float2 at = ((p.xy - ((_381.u_toward.xy / float2(_381.u_toward.z)) * p.z)) / float2(0.125)) - float2(0.5);
    int2 i = int2(floor(at)) - int2(_381.u_window.xy);
    bool _1423 = any(i < int2(0));
    bool _1433;
    if (!_1423)
    {
        _1433 = any((i + int2(1)) >= moon_size(_381, u_moon, u_moonSmplr));
    }
    else
    {
        _1433 = _1423;
    }
    if (_1433)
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
    return mix(mix(past_pane(param, param_1, _381, u_moon, u_moonSmplr), past_pane(param_2, param_3, _381, u_moon, u_moonSmplr), float4(f.x)), mix(past_pane(param_4, param_5, _381, u_moon, u_moonSmplr), past_pane(param_6, param_7, _381, u_moon, u_moonSmplr), float4(f.x)), float4(f.y));
}

static inline __attribute__((always_inline))
float2 map_size(constant Uniforms& _381)
{
    return float2(256.0, 64.0) * ((_381.u_shade.x > 0.5) ? 2.0 : 1.0);
}

static inline __attribute__((always_inline))
float2 toward_at(thread const float3& dir, constant Uniforms& _381)
{
    return (float2(precise::atan2(dir.y, dir.x) / 6.283185482025146484375, 0.5 + ((0.5 * sign(dir.z)) * sqrt(abs(dir.z)))) * map_size(_381)) - float2(0.5);
}

static inline __attribute__((always_inline))
float4 map_at(thread const float2& at, thread const int& map, constant Uniforms& _381, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float2 size = map_size(_381);
    int2 p = int2(int(mod(at.x, size.x)), int(fast::clamp(at.y, 0.0, size.y - 1.0) + (float(map) * size.y)));
    return u_lantern.read(uint2(p), 0);
}

static inline __attribute__((always_inline))
float2 held_at(thread const float2& at, thread const int& map, thread const float& far, constant Uniforms& _381, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float2 param = at;
    int param_1 = map;
    float4 t = map_at(param, param_1, _381, u_lantern, u_lanternSmplr);
    float2 param_2 = t.xy;
    float2 param_3 = t.zw;
    return float2(sixteen(param_2), sixteen(param_3)) * far;
}

static inline __attribute__((always_inline))
float3 way_of(thread const float2& at, constant Uniforms& _381)
{
    float2 s = (at + float2(0.5)) / map_size(_381);
    float y = (s.y * 2.0) - 1.0;
    float z = y * abs(y);
    float turn = s.x * 6.283185482025146484375;
    return float3(float2(cos(turn), sin(turn)) * sqrt(fast::max(1.0 - (z * z), 0.0)), z);
}

static inline __attribute__((always_inline))
float behind(thread const float2& at, thread const float3& dir, thread const float& d, thread const float3& n, thread const int& map, thread const float& far, constant Uniforms& _381, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float faces = dot(n, dir);
    float2 param = at;
    float there = dot(n, way_of(param, _381));
    float _2588;
    if ((faces < (-0.02999999932944774627685546875)) && (there < (-0.00999999977648258209228515625)))
    {
        _2588 = fast::clamp((d * faces) / there, d * 0.60000002384185791015625, d * 1.7000000476837158203125);
    }
    else
    {
        _2588 = d;
    }
    float to = _2588;
    float2 param_1 = at;
    int param_2 = map;
    float param_3 = far;
    return to - held_at(param_1, param_2, param_3, _381, u_lantern, u_lanternSmplr).x;
}

static inline __attribute__((always_inline))
float lamp_soft(thread const float3& dir, thread const float& d, thread const float3& n, thread const int& map, thread const float& far, constant Uniforms& _381, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float3 param = dir;
    float2 param_1 = floor(toward_at(param, _381) + float2(0.5));
    int param_2 = map;
    float param_3 = far;
    float2 here = held_at(param_1, param_2, param_3, _381, u_lantern, u_lanternSmplr);
    bool _2634 = here.y < (far * 0.999000012874603271484375);
    bool _2642;
    if (_2634)
    {
        _2642 = d > (here.y + 0.0500000007450580596923828125);
    }
    else
    {
        _2642 = _2634;
    }
    float through = _2642 ? 0.4000000059604644775390625 : 1.0;
    float3 param_4 = dir;
    float2 at = (((toward_at(param_4, _381) + float2(0.5)) / map_size(_381)) * float2(64.0, 32.0)) - float2(0.5);
    float2 f = fract(at);
    for (int i = 0; i < 4; i++)
    {
        float2 c = float2(float(i & 1), float(i >> 1));
        float2 p = floor(at) + c;
        float2 w = mix(float2(1.0) - f, f, c);
        int2 q = int2(int(mod(p.x, 64.0)), int(fast::clamp(p.y, 0.0, 31.0)));
        float2 smoke = u_lantern.read(uint2((q + int2(map * 64, 2304))), 0).xy;
        through -= ((((through * w.x) * w.y) * smoke.x) * smoothstep(-0.300000011920928955078125, 0.300000011920928955078125, d - (smoke.y * far)));
    }
    float3 _2737;
    if (abs(dir.z) < 0.89999997615814208984375)
    {
        _2737 = cross(dir, float3(0.0, 0.0, 1.0));
    }
    else
    {
        _2737 = cross(dir, float3(1.0, 0.0, 0.0));
    }
    float3 u = fast::normalize(_2737);
    float3 v = cross(dir, u);
    float sum = 0.0;
    float count = 0.0;
    int param_5 = 12;
    int looks = asked(param_5, _381);
    int param_6 = 8;
    int taps = asked(param_6, _381);
    for (int i_1 = 0; i_1 < looks; i_1++)
    {
        int param_7 = i_1;
        float param_8 = (0.300000011920928955078125 * float(i_1)) / float(looks);
        float2 off = point_in(param_7, param_8);
        float3 param_9 = fast::normalize((dir + (u * off.x)) + (v * off.y));
        float2 at_1 = floor(toward_at(param_9, _381) + float2(0.5));
        float2 param_10 = at_1;
        float3 param_11 = dir;
        float param_12 = d;
        float3 param_13 = n;
        int param_14 = map;
        float param_15 = far;
        float gap = behind(param_10, param_11, param_12, param_13, param_14, param_15, _381, u_lantern, u_lanternSmplr);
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
    float wide = fast::clamp(0.1500000059604644775390625 * ((1.0 / b) - (1.0 / d)), 6.283185482025146484375 / map_size(_381).x, 0.300000011920928955078125);
    float seen = 0.0;
    for (int i_2 = 0; i_2 < taps; i_2++)
    {
        int param_16 = i_2;
        float param_17 = wide * sqrt((float(i_2) + 0.5) / float(taps));
        float2 off_1 = point_in(param_16, param_17);
        float3 param_18 = fast::normalize((dir + (u * off_1.x)) + (v * off_1.y));
        float2 at_2 = toward_at(param_18, _381);
        float2 p_1 = floor(at_2);
        float2 f_1 = at_2 - p_1;
        float2 param_19 = p_1;
        float3 param_20 = dir;
        float param_21 = d;
        float3 param_22 = n;
        int param_23 = map;
        float param_24 = far;
        float2 param_25 = p_1 + float2(1.0, 0.0);
        float3 param_26 = dir;
        float param_27 = d;
        float3 param_28 = n;
        int param_29 = map;
        float param_30 = far;
        float2 param_31 = p_1 + float2(0.0, 1.0);
        float3 param_32 = dir;
        float param_33 = d;
        float3 param_34 = n;
        int param_35 = map;
        float param_36 = far;
        float2 param_37 = p_1 + float2(1.0);
        float3 param_38 = dir;
        float param_39 = d;
        float3 param_40 = n;
        int param_41 = map;
        float param_42 = far;
        float4 gaps = float4(behind(param_19, param_20, param_21, param_22, param_23, param_24, _381, u_lantern, u_lanternSmplr), behind(param_25, param_26, param_27, param_28, param_29, param_30, _381, u_lantern, u_lanternSmplr), behind(param_31, param_32, param_33, param_34, param_35, param_36, _381, u_lantern, u_lanternSmplr), behind(param_37, param_38, param_39, param_40, param_41, param_42, _381, u_lantern, u_lanternSmplr));
        float4 clear = float4(1.0) - smoothstep(float4(0.0199999995529651641845703125), float4(0.100000001490116119384765625), gaps);
        seen += mix(mix(clear.x, clear.y, f_1.x), mix(clear.z, clear.w, f_1.x), f_1.y);
    }
    return (seen / float(taps)) * through;
}

static inline __attribute__((always_inline))
float past(thread const float2& at, thread const float& d, thread const int& map, thread const float& far, constant Uniforms& _381, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float2 param = at;
    int param_1 = map;
    float param_2 = far;
    float b = held_at(param, param_1, param_2, _381, u_lantern, u_lanternSmplr).x;
    return 1.0 - smoothstep(b + 0.0500000007450580596923828125, b + 0.300000011920928955078125, d);
}

static inline __attribute__((always_inline))
float map_seen(thread const float3& dir, thread const float& d, thread const int& map, thread const float& far, constant Uniforms& _381, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float3 param = dir;
    float2 at = toward_at(param, _381);
    float2 mid = floor(at + float2(0.5));
    float2 param_1 = mid;
    int param_2 = map;
    float param_3 = far;
    float2 here = held_at(param_1, param_2, param_3, _381, u_lantern, u_lanternSmplr);
    bool _700 = here.y < (far * 0.999000012874603271484375);
    bool _708;
    if (_700)
    {
        _708 = d > (here.y + 0.0500000007450580596923828125);
    }
    else
    {
        _708 = _700;
    }
    float through = _708 ? 0.4000000059604644775390625 : 1.0;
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
    float b = fast::min(here.x, fast::min(fast::min(held_at(param_4, param_5, param_6, _381, u_lantern, u_lanternSmplr).x, held_at(param_7, param_8, param_9, _381, u_lantern, u_lanternSmplr).x), fast::min(held_at(param_10, param_11, param_12, _381, u_lantern, u_lanternSmplr).x, held_at(param_13, param_14, param_15, _381, u_lantern, u_lanternSmplr).x)));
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
            seen += mix(mix(past(param_16, param_17, param_18, param_19, _381, u_lantern, u_lanternSmplr), past(param_20, param_21, param_22, param_23, _381, u_lantern, u_lanternSmplr), f.x), mix(past(param_24, param_25, param_26, param_27, _381, u_lantern, u_lanternSmplr), past(param_28, param_29, param_30, param_31, _381, u_lantern, u_lanternSmplr), f.x), f.y);
        }
    }
    return (seen / 9.0) * through;
}

static inline __attribute__((always_inline))
float lamp_seen(thread const float3& dir, thread const float& d, constant Uniforms& _381, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float3 param = dir;
    float param_1 = d;
    int param_2 = 0;
    float param_3 = 16.0;
    return map_seen(param, param_1, param_2, param_3, _381, u_lantern, u_lanternSmplr);
}

static inline __attribute__((always_inline))
float3 stained(thread const float3& dir, thread const float& d, thread const int& map, thread const float& far, constant Uniforms& _381, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    if (_381.u_snow.z < 0.5)
    {
        return float3(1.0);
    }
    float3 param = dir;
    float2 param_1 = floor(toward_at(param, _381) + float2(0.5));
    int param_2 = (map + 6) + 1;
    float4 t = map_at(param_1, param_2, _381, u_lantern, u_lanternSmplr);
    float2 param_3 = t.xy;
    float pane = sixteen(param_3);
    bool _937 = pane < 0.999000012874603271484375;
    bool _946;
    if (_937)
    {
        _946 = d > ((pane * far) + 0.0500000007450580596923828125);
    }
    else
    {
        _946 = _937;
    }
    float3 _947;
    if (_946)
    {
        float2 param_4 = t.zw;
        _947 = dye(param_4);
    }
    else
    {
        _947 = float3(1.0);
    }
    return _947;
}

static inline __attribute__((always_inline))
float3 lamps(thread const float3& p, thread const float3& n, thread bool& loose, constant Uniforms& _381, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float3 sum = float3(0.0);
    float _1027;
    for (int i = 0; i < int(_381.u_air.z); i++)
    {
        float4 at = _381.u_lamps[2 * i];
        float4 colour = _381.u_lamps[(2 * i) + 1];
        float3 to = at.xyz - p;
        float d = length(to);
        if (d >= at.w)
        {
            continue;
        }
        float3 toward = to / float3(fast::max(d, 0.001000000047497451305389404296875));
        float square = fast::max(dot(n, toward), 0.0);
        if ((_381.u_shade.x > 0.5) && (!loose))
        {
            float3 param = -toward;
            float param_1 = d;
            float3 param_2 = n;
            int param_3 = i + 1;
            float param_4 = colour.w;
            _1027 = lamp_soft(param, param_1, param_2, param_3, param_4, _381, u_lantern, u_lanternSmplr);
        }
        else
        {
            float3 param_5 = -toward;
            float param_6 = d - (0.20000000298023223876953125 * (1.0 - square));
            int param_7 = i + 1;
            float param_8 = colour.w;
            _1027 = map_seen(param_5, param_6, param_7, param_8, _381, u_lantern, u_lanternSmplr);
        }
        float seen = _1027;
        float3 param_9 = -toward;
        float param_10 = d;
        int param_11 = i + 1;
        float param_12 = colour.w;
        sum += ((((colour.xyz * powr(1.0 - (d / at.w), 1.7000000476837158203125)) * seen) * (0.3400000035762786865234375 + (0.660000026226043701171875 * square))) * stained(param_9, param_10, param_11, param_12, _381, u_lantern, u_lanternSmplr));
    }
    return sum;
}

static inline __attribute__((always_inline))
float3 lit(thread const float3& p, thread const float3& n, thread const float3& albedo, thread bool& loose, constant Uniforms& _381, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_moon, sampler u_moonSmplr, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float3 param = p + (n * 0.300000011920928955078125);
    float3 param_1 = n;
    float4 around = probes(param, param_1, _381, u_probes, u_probesSmplr);
    if (_381.u_shade.x > 0.5)
    {
        float3 param_2 = p;
        float3 param_3 = n;
        around *= unshut(param_2, param_3, _381, u_lantern, u_lanternSmplr);
    }
    float facing = fast::max(dot(n, _381.u_toward.xyz), 0.0);
    float _3216;
    if (facing > 0.0)
    {
        float _3225;
        if ((_381.u_shade.x > 0.5) && (!loose))
        {
            float3 param_4 = p;
            float3 param_5 = n;
            float _3232 = sun_seen(param_4, param_5, _381, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr);
            _3225 = _3232;
        }
        else
        {
            float3 param_6 = p;
            _3225 = moon_seen(param_6, _381, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr);
        }
        _3216 = _3225 * facing;
    }
    else
    {
        _3216 = 0.0;
    }
    float direct = _3216;
    if (_381.u_toward.w > 0.0)
    {
        float2 param_7 = p.xy;
        direct *= (1.0 - (_381.u_toward.w * cloud(param_7, _381)));
    }
    float3 param_8 = p;
    float3 moon = ((float3(0.300000011920928955078125, 0.4199999868869781494140625, 0.7200000286102294921875) * _381.u_mood.y) * ((_381.u_open.xyz * (0.4000000059604644775390625 * around.w)) + ((_381.u_direct.xyz * (0.60000002384185791015625 * direct)) * moon_stained(param_8, _381, u_moon, u_moonSmplr).xyz))) * _381.u_sky.xyz;
    float3 to = _381.u_light.xyz - p;
    float d = length(to);
    float reach = fast::max(1.0 - (d / fast::max(_381.u_light.w, 0.001000000047497451305389404296875)), 0.0);
    float3 lamp = float3(0.0);
    if (reach > 0.0)
    {
        float3 toward = to / float3(fast::max(d, 0.001000000047497451305389404296875));
        float square = fast::max(dot(n, toward), 0.0);
        float _3326;
        if ((_381.u_shade.x > 0.5) && (!loose))
        {
            float3 param_9 = -toward;
            float param_10 = d;
            float3 param_11 = n;
            int param_12 = 0;
            float param_13 = 16.0;
            _3326 = lamp_soft(param_9, param_10, param_11, param_12, param_13, _381, u_lantern, u_lanternSmplr);
        }
        else
        {
            float3 param_14 = -toward;
            float param_15 = d - (0.20000000298023223876953125 * (1.0 - square));
            _3326 = lamp_seen(param_14, param_15, _381, u_lantern, u_lanternSmplr);
        }
        float seen = _3326;
        float3 param_16 = -toward;
        float param_17 = d;
        int param_18 = 0;
        float param_19 = 16.0;
        lamp = ((((float3(2.2999999523162841796875, 1.37999999523162841796875, 0.60000002384185791015625) * _381.u_lamp.xyz) * powr(reach, 1.7000000476837158203125)) * ((0.119999997317790985107421875 * around.w) + (0.87999999523162841796875 * seen))) * (0.3400000035762786865234375 + (0.660000026226043701171875 * square))) * stained(param_16, param_17, param_18, param_19, _381, u_lantern, u_lanternSmplr);
    }
    float3 dread = float3(0.1599999964237213134765625, 0.0, 0.0) * _381.u_mood.z;
    float3 param_20 = p;
    float3 param_21 = n;
    return albedo * ((((moon + lamp) + lamps(param_20, param_21, loose, _381, u_lantern, u_lanternSmplr)) + dread) + (around.xyz * 1.7999999523162841796875));
}

static inline __attribute__((always_inline))
float3 iso(thread const float3& p, constant Uniforms& _381)
{
    float2 param = p.xy;
    float2 q = unturned(param, _381);
    float right = (q.x - q.y) * 0.707106769084930419921875;
    float away = (q.x + q.y) * 0.707106769084930419921875;
    float depth = ((((away * 0.865999996662139892578125) - (p.z * 0.5)) - _381.u_mood.w) / 40.0) * _381.u_tall.z;
    return float3(float2(right, (away * 0.5) + (p.z * 0.865999996662139892578125)) * _381.u_player.w, depth);
}

static inline __attribute__((always_inline))
float opened(thread const float3& p, constant Uniforms& _381)
{
    float within = 1.0 - smoothstep(_381.u_hole.z - fast::min(2.5, _381.u_hole.z * 0.4000000059604644775390625), _381.u_hole.z, length(p.xy - _381.u_hole.xy));
    return (_381.u_air.x * within) * smoothstep(_381.u_hole.w, _381.u_hole.w + 1.0, p.z);
}

static inline __attribute__((always_inline))
float damp(thread const float2& p, constant Uniforms& _381, texture2d<float> u_moon, sampler u_moonSmplr)
{
    int2 at = int2(floor(p / float2(0.125))) - int2(_381.u_window.xy);
    bool _1592 = any(at < int2(0));
    bool _1600;
    if (!_1592)
    {
        _1600 = any(at >= moon_size(_381, u_moon, u_moonSmplr));
    }
    else
    {
        _1600 = _1592;
    }
    if (_1600)
    {
        return 0.0;
    }
    int2 param = at;
    return u_moon.read(uint2(held(param, _381, u_moon, u_moonSmplr)), 0).w;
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
bool splashes(thread const float2& p, constant Uniforms& _381)
{
    bool _1653 = _381.u_open.w > 0.4000000059604644775390625;
    bool _1663;
    if (_1653)
    {
        float2 param = p;
        float param_1 = _381.u_open.w;
        _1663 = puddles(param, param_1) > 0.20000000298023223876953125;
    }
    else
    {
        _1663 = _1653;
    }
    return _1663;
}

static inline __attribute__((always_inline))
float bank(thread float2& p, constant Uniforms& _381)
{
    float t = _381.u_mood.x;
    p -= (_381.u_wind.zw * 0.4000000059604644775390625);
    float2 param = (p * 0.300000011920928955078125) + (float2(0.1599999964237213134765625, 0.0500000007450580596923828125) * t);
    float2 param_1 = (p * 0.949999988079071044921875) - (float2(0.0500000007450580596923828125, 0.10999999940395355224609375) * t);
    return smoothstep(0.4600000083446502685546875, 0.800000011920928955078125, (_noise(param) * 0.699999988079071044921875) + (_noise(param_1) * 0.300000011920928955078125));
}

static inline __attribute__((always_inline))
float3 mist(thread const float3& c, thread const float3& p, constant Uniforms& _381, texture2d<float> u_moon, sampler u_moonSmplr, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float t = _381.u_mood.x;
    float2 param = p.xy;
    float _3580 = bank(param, _381);
    float low = _3580 * (1.0 - smoothstep(0.1500000059604644775390625, 1.10000002384185791015625, p.z));
    float2 param_1 = ((((p.xy - (_381.u_wind.zw * 0.4000000059604644775390625)) + float2(p.z * 0.699999988079071044921875)) * 0.10999999940395355224609375) - (float2(0.04500000178813934326171875, 0.0199999995529651641845703125) * t)) + float2(31.0);
    float high = smoothstep(0.5, 0.89999997615814208984375, _noise(param_1)) * (1.0 - smoothstep(1.0, 3.5, p.z));
    float _3619;
    if (_381.u_tall.w > 0.5)
    {
        float3 param_2 = p + float3(0.0, 0.0, 0.300000011920928955078125);
        float3 param_3 = float3(0.0, 0.0, 1.0);
        _3619 = probes(param_2, param_3, _381, u_probes, u_probesSmplr).w;
    }
    else
    {
        _3619 = 1.0;
    }
    float under = _3619;
    float2 param_4 = p.xy;
    return c + ((((((float3(0.054999999701976776123046875, 0.085000000894069671630859375, 0.125) * _381.u_mood.y) * (low + (high * 0.550000011920928955078125))) * (1.0 + (1.60000002384185791015625 * damp(param_4, _381, u_moon, u_moonSmplr)))) * _381.u_sky.xyz) * _381.u_lamp.w) * under);
}

static inline __attribute__((always_inline))
float2 turned(thread const float2& v, constant Uniforms& _381)
{
    return float2((v.x * _381.u_turn.x) - (v.y * _381.u_turn.y), (v.x * _381.u_turn.y) + (v.y * _381.u_turn.x));
}

static inline __attribute__((always_inline))
float3 lamplit(thread const float3& c, thread const float3& p, constant Uniforms& _381, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_fog, sampler u_fogSmplr)
{
    if (_381.u_light.w <= 0.0)
    {
        return c;
    }
    float2 param = float2(1.22399997711181640625);
    float2 slant = turned(param, _381);
    float2 g = p.xy + (slant * p.z);
    float2 off = abs((g - _381.u_light.xy) - ((slant * 2.0) * 0.5));
    bool _3480 = fast::max(off.x, off.y) > 12.700000762939453125;
    bool _3487;
    if (!_3480)
    {
        _3487 = p.z >= 2.0;
    }
    else
    {
        _3487 = _3480;
    }
    if (_3487)
    {
        return c;
    }
    float4 at = u_fog.sample(u_fogSmplr, (g / float2(26.40000152587890625)), level(0.0));
    float h = (fast::max(p.z, 0.0) / 2.0) * 4.0;
    int i = int(h);
    float _3515;
    if (i < 3)
    {
        _3515 = at[i + 1];
    }
    else
    {
        _3515 = 0.0;
    }
    float s = mix(at[i], _3515, h - float(i));
    float3 from = p - _381.u_light.xyz;
    float d = fast::max(length(from), 0.001000000047497451305389404296875);
    float2 param_1 = g;
    float _3548 = bank(param_1, _381);
    float3 param_2 = from / float3(d);
    float param_3 = d;
    int param_4 = 0;
    float param_5 = 16.0;
    return c + (((((((float3(1.0, 0.699999988079071044921875, 0.4199999868869781494140625) * s) * s) * 1.10000002384185791015625) * (0.60000002384185791015625 + (0.800000011920928955078125 * _3548))) * _381.u_lamp.xyz) * _381.u_lamp.w) * stained(param_2, param_3, param_4, param_5, _381, u_lantern, u_lanternSmplr));
}

static inline __attribute__((always_inline))
float3 grade(thread float3& c, thread const float& depth, thread const float& fade, constant Uniforms& _381)
{
    float far = smoothstep(0.02999999932944774627685546875, 0.2599999904632568359375, depth);
    float near = smoothstep(0.0, -0.180000007152557373046875, depth);
    float grey = dot(c, float3(0.300000011920928955078125, 0.550000011920928955078125, 0.1500000059604644775390625));
    c = mix(c, (((float3(0.02999999932944774627685546875, 0.0579999983310699462890625, 0.100000001490116119384765625) * _381.u_mood.y) * _381.u_air.w) + (float3(0.300000011920928955078125, 0.4199999868869781494140625, 0.62000000476837158203125) * grey)) * _381.u_sky.xyz, float3(far * 0.64999997615814208984375));
    c = fast::max(mix(float3(grey), c, float3(1.0 + (near * 0.300000011920928955078125))), float3(0.0)) * (1.0 - (near * 0.119999997317790985107421875));
    float3 past_1 = float3(0.085000000894069671630859375, 0.085000000894069671630859375, 0.078000001609325408935546875) + (float3(0.980000019073486328125, 0.949999988079071044921875, 0.839999973773956298828125) * dot(c, float3(0.300000011920928955078125, 0.550000011920928955078125, 0.1500000059604644775390625)));
    return mix(c, past_1, float3(_381.u_fx.x * fade));
}

static inline __attribute__((always_inline))
float2 waves(thread const float2& p, thread const float& t)
{
    float2 slope = float2(0.0);
    for (int i = 0; i < 5; i++)
    {
        float4 w = _1509[i];
        float2 param = (p * 0.449999988079071044921875) + float2(float(i) * 7.30000019073486328125);
        float bend = 1.60000002384185791015625 * _noise(param);
        slope += ((w.xy * _1517[i]) * cos((((dot(w.xy, p) * w.z) - (w.w * t)) + bend) + (float(i) * 1.89999997615814208984375)));
    }
    return slope;
}

static inline __attribute__((always_inline))
float3 rings(thread const float2& p, constant Uniforms& _381)
{
    float3 sum = float3(0.0);
    for (int i = 0; i < int(_381.u_snow.w); i++)
    {
        float4 r = _381.u_rings[i];
        float2 off = p - r.xy;
        float d = length(off);
        float behind_1 = (r.z * 1.5) - d;
        bool _1702 = (behind_1 < 0.0) || (behind_1 > 1.60000002384185791015625);
        bool _1717;
        if (!_1702)
        {
            bool _1708 = r.w < 0.0;
            bool _1716;
            if (_1708)
            {
                float2 param = r.xy;
                _1716 = !splashes(param, _381);
            }
            else
            {
                _1716 = _1708;
            }
            _1717 = _1716;
        }
        else
        {
            _1717 = _1702;
        }
        if (_1717)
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
float3 afloat(thread float2& px, constant Uniforms& _381)
{
    px = (px + _381.u_view.xy) / float2(_381.u_player.w);
    float away = 2.0 * (px.y - (-0.17319999635219573974609375));
    float2 param = float2(away + px.x, away - px.x) * 0.707106769084930419921875;
    return float3(turned(param, _381), -0.20000000298023223876953125);
}

static inline __attribute__((always_inline))
float in_mirror(thread const float& sheet, thread const float& depth)
{
    return (sheet - 0.00150000001303851604461669921875) - (0.001000000047497451305389404296875 * (1.0 - fast::clamp(depth, 0.0, 1.0)));
}

static inline __attribute__((always_inline))
float4 to_clip(thread const float3& iso_px, constant Uniforms& _381)
{
    return float4((((iso_px.xy - _381.u_view.xy) / _381.u_view.zw) * 2.0) - float2(1.0), iso_px.z, 1.0);
}

vertex main0_out main0(main0_in in [[stage_in]], constant Uniforms& _381 [[buffer(0)]], texture2d<float> tex0 [[texture(0)]], texture2d<float> u_lantern [[texture(1)]], texture2d<float> u_moon [[texture(2)]], texture2d<float> u_probes [[texture(3)]], texture2d<float> u_fog [[texture(4)]], sampler tex0Smplr [[sampler(0)]], sampler u_lanternSmplr [[sampler(1)]], sampler u_moonSmplr [[sampler(2)]], sampler u_probesSmplr [[sampler(3)]], sampler u_fogSmplr [[sampler(4)]])
{
    main0_out out = {};
    bool loose = false;
    float2 cell = fast::clamp(float2(in.corner.x + 0.5, 1.0 - in.corner.y), float2(0.015625, 0.009615384973585605621337890625), float2(0.984375, 0.990384638309478759765625));
    float ch = mod(in.style.x, 1024.0);
    out.v_uv = ((float2(mod(ch, 16.0), floor(ch / 16.0) - 2.0) + cell) / float2(int2(tex0.get_width(), tex0.get_height()))) * float2(32.0, 52.0);
    float2 shape = float2((in.corner.x * 32.0) / 52.0, in.corner.y) * in.style.y;
    out.v_shown = 1.0;
    bool puff = _381.u_grid.w > 4.5;
    if (puff)
    {
        out.v_shown = mod(floor(in.style.x / 1024.0), 64.0) / 63.0;
        shape.y -= (in.style.y * 0.5);
    }
    float t = _381.u_mood.x;
    float wind = ((sin(((t * 1.39999997615814208984375) + (in.pos.x * 0.60000002384185791015625)) + (in.pos.y * 0.4000000059604644775390625)) * 0.60000002384185791015625) + (sin(((t * 3.099999904632568359375) + (in.pos.x * 1.89999997615814208984375)) - in.pos.y) * 0.25)) + (sin((t * 0.310000002384185791015625) + (in.pos.y * 0.12999999523162841796875)) * 0.699999988079071044921875);
    float angle = in.style.z;
    float tall = 1.0;
    float3 stands = in.pos;
    bool _4053 = _381.u_plants.z > 0.5;
    bool _4059;
    if (_4053)
    {
        _4059 = in.style.w > 0.0;
    }
    else
    {
        _4059 = _4053;
    }
    bool plant = _4059;
    if (!plant)
    {
        angle += (fast::max(in.style.w, 0.0) * wind);
    }
    bool _4072 = !plant;
    bool _4080;
    if (_4072)
    {
        _4080 = any(_381.u_wind.xy != float2(0.0));
    }
    else
    {
        _4080 = _4072;
    }
    bool _4086;
    if (_4080)
    {
        _4086 = in.style.w > 0.0;
    }
    else
    {
        _4086 = _4080;
    }
    if (_4086)
    {
        float2 param = (in.pos.xy - (_381.u_wind.zw * 1.60000002384185791015625)) * 0.2199999988079071044921875;
        float gust_1 = _noise(param);
        float2 param_1 = _381.u_wind.xy;
        float2 blows = unturned(param_1, _381);
        float across = ((blows.x - blows.y) * 0.707099974155426025390625) + ((0.25 * (blows.x + blows.y)) * 0.707099974155426025390625);
        angle += (in.style.w * ((wind * length(blows)) - (across * (0.60000002384185791015625 + ((4.0 * gust_1) * gust_1)))));
    }
    float2 off = in.pos.xy - _381.u_player.xy;
    float2 param_2 = off;
    float2 lies = unturned(param_2, _381);
    float near = fast::max(1.0 - (length(off) / 0.75), 0.0);
    bool _4157 = !plant;
    bool _4163;
    if (_4157)
    {
        _4163 = in.pos.z < 0.800000011920928955078125;
    }
    else
    {
        _4163 = _4157;
    }
    bool _4169;
    if (_4163)
    {
        _4169 = in.style.w > 0.0;
    }
    else
    {
        _4169 = _4163;
    }
    if (_4169)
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
        float3 lean = leaning(param_3, param_4, param_5, _381);
        float3 param_6 = float3(in.pos.xy, in.pos.z - up);
        float3 _4227 = lean;
        float2 _4229 = _4227.xy + (trodden(param_6, _381) * smoothstep(0.02999999932944774627685546875, 0.100000001490116119384765625, in.style.w));
        lean.x = _4229.x;
        lean.y = _4229.y;
        push = lean.z;
        stands += ((fast::normalize(float3(lean.xy * (1.0 + (0.100000001490116119384765625 * up)), 1.0)) - float3(0.0, 0.0, 1.0)) * up);
        float3 stem = fast::normalize(float3(lean.xy * (1.0 + (0.20000000298023223876953125 * up)), 1.0));
        float2 param_7 = stem.xy;
        float2 level0 = unturned(param_7, _381);
        float2 shown = float2((level0.x - level0.y) * 0.707099974155426025390625, ((level0.x + level0.y) * 0.3535499870777130126953125) + (stem.z * 0.865999996662139892578125));
        angle += precise::atan2(-shown.x, shown.y);
        if (leaf)
        {
            float2 param_8 = (in.pos.xy * 53.0) + float2(in.pos.z);
            float _4307 = hash(param_8);
            float own = _4307;
            float shake = fast::min(length(_381.u_plants.xy), 1.5) * (0.25 + fast::max(push, 0.0));
            angle += ((sin((t * (5.0 + (4.0 * own))) + (own * 40.0)) * 0.3499999940395355224609375) * shake);
            stands.z += ((sin((t * (5.0 + (4.0 * own))) + (own * 70.0)) * 0.02999999932944774627685546875) * shake);
        }
        else
        {
            tall = fast::clamp(length(shown) / 0.865999996662139892578125, 0.20000000298023223876953125, 1.25);
        }
    }
    bool _4358 = _381.u_grid.w < 0.5;
    bool _4364;
    if (_4358)
    {
        _4364 = _381.u_grid.z < 0.5;
    }
    else
    {
        _4364 = _4358;
    }
    bool _4370;
    if (_4364)
    {
        _4370 = _381.u_snow.x > 0.0;
    }
    else
    {
        _4370 = _4364;
    }
    bool _4376;
    if (_4370)
    {
        _4376 = in.style.w >= 0.0;
    }
    else
    {
        _4376 = _4370;
    }
    float _4377;
    if (_4376)
    {
        float3 param_9 = in.pos;
        float3 param_10 = float3(0.0, 0.0, 1.0);
        _4377 = _381.u_snow.x * open_sky(param_9, param_10, _381, u_probes, u_probesSmplr);
    }
    else
    {
        _4377 = 0.0;
    }
    float white = _4377;
    float2 param_11 = in.pos.xy * 53.0;
    float _4406 = hash(param_11);
    float snow = (white * mix(0.25, 1.0, fast::max(in.corner.y, smoothstep(0.20000000298023223876953125, 1.5, in.pos.z)))) * smoothstep(-0.20000000298023223876953125, 0.300000011920928955078125, (_381.u_snow.x * 1.2999999523162841796875) - _4406);
    float3 _4412;
    if (plant)
    {
        _4412 = in.color * (1.0 + (0.449999988079071044921875 * push));
    }
    else
    {
        _4412 = in.color;
    }
    float3 own_1 = mix(_4412, float3(0.62000000476837158203125, 0.680000007152557373046875, 0.7799999713897705078125), float3(fast::clamp(snow, 0.0, 1.0)));
    loose = true;
    float3 _4436;
    if (in.style.w < 0.0)
    {
        _4436 = in.color;
    }
    else
    {
        float3 param_12 = in.pos;
        float3 param_13 = float3(0.0, 0.0, 1.0);
        float3 param_14 = own_1;
        _4436 = lit(param_12, param_13, param_14, loose, _381, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr, u_probes, u_probesSmplr) * 1.5;
    }
    out.v_color = _4436;
    float3 param_15 = in.pos;
    float3 param_16 = _381.u_player.xyz + float3(0.0, 0.0, 0.89999997615814208984375);
    float2 from_player = (iso(param_15, _381).xy - iso(param_16, _381).xy) / float2(_381.u_player.w);
    float hole = 1.0 - smoothstep(2.0, 3.599999904632568359375, length(from_player * float2(0.85000002384185791015625, 1.0)) / fast::max(_381.u_fx.y, 1.0));
    bool _4482 = _381.u_fx.y > 0.5;
    bool _4488;
    if (_4482)
    {
        _4488 = in.style.w > (-2.0);
    }
    else
    {
        _4488 = _4482;
    }
    bool _4494;
    if (_4488)
    {
        _4494 = _381.u_grid.w < 2.5;
    }
    else
    {
        _4494 = _4488;
    }
    bool _4500;
    if (_4494)
    {
        _4500 = in.pos.z > 0.89999997615814208984375;
    }
    else
    {
        _4500 = _4494;
    }
    float _4501;
    if (_4500)
    {
        _4501 = 1.0 - smoothstep(0.300000011920928955078125, 0.699999988079071044921875, lies.x + lies.y);
    }
    else
    {
        _4501 = 0.0;
    }
    hole *= _4501;
    float peak = fast::max(out.v_color.x, fast::max(out.v_color.y, out.v_color.z));
    float2 param_17 = (in.pos.xy * 91.0) + float2(in.pos.z);
    float _4542 = hash(param_17);
    float size = smoothstep(0.01200000010430812835693359375, 0.02999999932944774627685546875, peak) * smoothstep((hole * 1.25) - 0.25, hole * 1.25, _4542);
    size *= (1.0 - _381.u_turn.z);
    bool _4552 = _381.u_air.x > 0.0;
    bool _4558;
    if (_4552)
    {
        _4558 = _381.u_grid.w < 0.5;
    }
    else
    {
        _4558 = _4552;
    }
    if (_4558)
    {
        float2 param_18 = (in.pos.xy * 57.0) + float2(in.pos.z);
        float _4570 = hash(param_18);
        float3 param_19 = in.pos;
        size *= smoothstep(-0.0500000007450580596923828125, 0.0500000007450580596923828125, _4570 - opened(param_19, _381));
    }
    if ((_381.u_grid.w > 3.5) && (!puff))
    {
        bool _4588 = in.pos.z < 0.60000002384185791015625;
        bool _4596;
        if (_4588)
        {
            float2 param_20 = in.pos.xy;
            _4596 = damp(param_20, _381, u_moon, u_moonSmplr) > 0.980000019073486328125;
        }
        else
        {
            _4596 = _4588;
        }
        bool _4604;
        if (!_4596)
        {
            float2 param_21 = in.pos.xy;
            _4604 = splashes(param_21, _381);
        }
        else
        {
            _4604 = _4596;
        }
        size *= float(_4604);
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
    bool _4630 = _381.u_grid.w > 2.5;
    bool _4637;
    if (_4630)
    {
        _4637 = in.style.x == 124.0;
    }
    else
    {
        _4637 = _4630;
    }
    if (_4637)
    {
        shape.x *= 0.550000011920928955078125;
    }
    bool _4646 = _381.u_cell.x > 0.0;
    bool _4652;
    if (_4646)
    {
        _4652 = in.style.w > 0.0;
    }
    else
    {
        _4652 = _4646;
    }
    if (_4652)
    {
        shape.x *= _381.u_cell.x;
    }
    bool _4663 = in.style.w > 0.0;
    bool _4669;
    if (_4663)
    {
        _4669 = in.pos.z < 0.89999997615814208984375;
    }
    else
    {
        _4669 = _4663;
    }
    if (_4669)
    {
        shape.y *= (1.0 - (0.3499999940395355224609375 * white));
    }
    bool _4681 = _381.u_fx.y > 0.5;
    bool _4687;
    if (_4681)
    {
        _4687 = in.style.w > 0.0;
    }
    else
    {
        _4687 = _4681;
    }
    bool _4693;
    if (_4687)
    {
        _4693 = in.pos.z < 0.89999997615814208984375;
    }
    else
    {
        _4693 = _4687;
    }
    if (_4693)
    {
        shape *= (1.0 - ((0.60000002384185791015625 * (1.0 - smoothstep(0.60000002384185791015625, 1.60000002384185791015625, length(off) / fast::max(_381.u_fx.y, 1.0)))) * smoothstep(0.0, 0.300000011920928955078125, -(lies.x + lies.y))));
    }
    float s = sin(angle);
    float c = cos(angle);
    float3 param_22 = in.pos;
    float3 at = iso(param_22, _381);
    if (plant)
    {
        float3 param_23 = stands;
        float2 _4732 = iso(param_23, _381).xy;
        at.x = _4732.x;
        at.y = _4732.y;
    }
    if (in.style.w >= 0.0)
    {
        float3 param_24 = out.v_color;
        float3 param_25 = in.pos;
        float3 param_26 = mist(param_24, param_25, _381, u_moon, u_moonSmplr, u_probes, u_probesSmplr);
        float3 param_27 = in.pos;
        out.v_color = lamplit(param_26, param_27, _381, u_lantern, u_lanternSmplr, u_fog, u_fogSmplr);
    }
    if (_381.u_grid.z > 1.5)
    {
        out.v_color *= float3(0.36000001430511474609375, 0.4199999868869781494140625, 0.550000011920928955078125);
    }
    float3 param_28 = out.v_color;
    float param_29 = at.z * _381.u_tall.y;
    float param_30 = 0.819999992847442626953125;
    float3 _4770 = grade(param_28, param_29, param_30, _381);
    out.v_color = _4770;
    float3 _4785 = at;
    float2 _4787 = _4785.xy + ((float2x2(float2(c, s), float2(-s, c)) * shape) * _381.u_player.w);
    at.x = _4787.x;
    at.y = _4787.y;
    if (_381.u_grid.z > 1.5)
    {
        float3 param_31 = float3(in.pos.xy, -0.20000000298023223876953125);
        float line = iso(param_31, _381).y;
        at.y = fast::min((2.0 * line) - at.y, line);
        float2 param_32 = in.pos.xy;
        float param_33 = _381.u_mood.x;
        float2 param_34 = in.pos.xy;
        float2 param_35 = waves(param_32, param_33) + rings(param_34, _381).xy;
        float2 slope = unturned(param_35, _381);
        at.x += ((((slope.x - slope.y) * 0.550000011920928955078125) * _381.u_player.w) * fast::min(((line - at.y) / _381.u_player.w) * 2.0, 1.0));
        float2 param_36 = at.xy - _381.u_view.xy;
        float3 _4861 = afloat(param_36, _381);
        float3 param_37 = _4861;
        float sheet = (iso(param_37, _381).z * 0.5) + 0.5;
        float3 param_38 = float3(in.pos.xy, (-0.4000000059604644775390625) - in.pos.z);
        float param_39 = sheet;
        float param_40 = (iso(param_38, _381).z * 0.5) + 0.5;
        at.z = (in_mirror(param_39, param_40) * 2.0) - 1.0;
    }
    float3 param_41 = at;
    out.gl_Position = to_clip(param_41, _381);
    out.gl_Position.z = (out.gl_Position.z + out.gl_Position.w) * 0.5;       // Adjust clip-space for Metal
    out.gl_Position.y = -(out.gl_Position.y);    // Invert Y-axis for Metal
    return out;
}

//@ glyph.frag 63214d59bef6c96b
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
    float4 u_shade;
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
    float _76;
    if (_35.u_grid.z > 3.5)
    {
        _76 = 0.0;
    }
    else
    {
        float _85;
        if (_35.u_grid.w > 2.5)
        {
            _85 = ink * 0.60000002384185791015625;
        }
        else
        {
            _85 = ink;
        }
        _76 = _85;
    }
    out.frag = float4(in.v_color, _76);
    return out;
}

//@ floating.vert efe7abd9e4a49091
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
    float4 u_shade;
};

constant spvUnsafeArray<float4, 5> _1166 = spvUnsafeArray<float4, 5>({ float4(0.939999997615814208984375, 0.3400000035762786865234375, 0.89999997615814208984375, 0.699999988079071044921875), float4(0.2599999904632568359375, 0.9700000286102294921875, 2.2999999523162841796875, 1.2999999523162841796875), float4(-0.769999980926513671875, 0.63999998569488525390625, 3.400000095367431640625, 1.60000002384185791015625), float4(0.63999998569488525390625, -0.769999980926513671875, 4.599999904632568359375, 2.099999904632568359375), float4(-0.17000000178813934326171875, -0.980000019073486328125, 6.099999904632568359375, 2.400000095367431640625) });
constant spvUnsafeArray<float, 5> _1174 = spvUnsafeArray<float, 5>({ 0.0500000007450580596923828125, 0.064999997615814208984375, 0.054999999701976776123046875, 0.04500000178813934326171875, 0.02999999932944774627685546875 });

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
    float _239 = hash(param);
    float2 param_1 = i + float2(1.0, 0.0);
    float _246 = hash(param_1);
    float2 param_2 = i + float2(0.0, 1.0);
    float _254 = hash(param_2);
    float2 param_3 = i + float2(1.0);
    float _259 = hash(param_3);
    return mix(mix(_239, _246, f.x), mix(_254, _259, f.x), f.y);
}

static inline __attribute__((always_inline))
float2 waves(thread const float2& p, thread const float& t)
{
    float2 slope = float2(0.0);
    for (int i = 0; i < 5; i++)
    {
        float4 w = _1166[i];
        float2 param = (p * 0.449999988079071044921875) + float2(float(i) * 7.30000019073486328125);
        float bend = 1.60000002384185791015625 * _noise(param);
        slope += ((w.xy * _1174[i]) * cos((((dot(w.xy, p) * w.z) - (w.w * t)) + bend) + (float(i) * 1.89999997615814208984375)));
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
bool splashes(thread const float2& p, constant Uniforms& _278)
{
    bool _1311 = _278.u_open.w > 0.4000000059604644775390625;
    bool _1322;
    if (_1311)
    {
        float2 param = p;
        float param_1 = _278.u_open.w;
        _1322 = puddles(param, param_1) > 0.20000000298023223876953125;
    }
    else
    {
        _1322 = _1311;
    }
    return _1322;
}

static inline __attribute__((always_inline))
float3 rings(thread const float2& p, constant Uniforms& _278)
{
    float3 sum = float3(0.0);
    for (int i = 0; i < int(_278.u_snow.w); i++)
    {
        float4 r = _278.u_rings[i];
        float2 off = p - r.xy;
        float d = length(off);
        float behind = (r.z * 1.5) - d;
        bool _1361 = (behind < 0.0) || (behind > 1.60000002384185791015625);
        bool _1376;
        if (!_1361)
        {
            bool _1367 = r.w < 0.0;
            bool _1375;
            if (_1367)
            {
                float2 param = r.xy;
                _1375 = !splashes(param, _278);
            }
            else
            {
                _1375 = _1367;
            }
            _1376 = _1375;
        }
        else
        {
            _1376 = _1361;
        }
        if (_1376)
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
float2 turned(thread const float2& v, constant Uniforms& _278)
{
    return float2((v.x * _278.u_turn.x) - (v.y * _278.u_turn.y), (v.x * _278.u_turn.y) + (v.y * _278.u_turn.x));
}

static inline __attribute__((always_inline))
float2 unturned(thread const float2& v, constant Uniforms& _278)
{
    return float2((v.x * _278.u_turn.x) + (v.y * _278.u_turn.y), (v.y * _278.u_turn.x) - (v.x * _278.u_turn.y));
}

static inline __attribute__((always_inline))
float moon_face(thread const float2& q)
{
    float2 param = (q * 1.25) + float2(5.30000019073486328125, 1.89999997615814208984375);
    float seas = smoothstep(0.449999988079071044921875, 0.60000002384185791015625, _noise(param));
    return smoothstep(1.2999999523162841796875, 1.16999995708465576171875, length(q)) * (1.0 - (0.62000000476837158203125 * seas));
}

static inline __attribute__((always_inline))
int2 moon_size(constant Uniforms& _278, texture2d<float> u_moon, sampler u_moonSmplr)
{
    return int2(u_moon.get_width(), u_moon.get_height()) / int2(1, (_278.u_snow.z > 0.5) ? 2 : 1);
}

static inline __attribute__((always_inline))
int2 held(thread const int2& from, constant Uniforms& _278, texture2d<float> u_moon, sampler u_moonSmplr)
{
    return (from + int2(_278.u_window.zw)) % moon_size(_278, u_moon, u_moonSmplr);
}

static inline __attribute__((always_inline))
float tree_at(thread const int2& p, constant Uniforms& _278, texture2d<float> u_moon, sampler u_moonSmplr)
{
    int2 param = clamp(p - int2(_278.u_window.xy), int2(0), moon_size(_278, u_moon, u_moonSmplr) - int2(1));
    return u_moon.read(uint2(held(param, _278, u_moon, u_moonSmplr)), 0).z;
}

static inline __attribute__((always_inline))
float mirrored(thread const float2& q, constant Uniforms& _278, texture2d<float> u_moon, sampler u_moonSmplr)
{
    float2 at = (q / float2(0.125)) - float2(0.5);
    int2 i = int2(floor(at));
    float2 f = at - floor(at);
    int2 param = i;
    int2 param_1 = i + int2(1, 0);
    int2 param_2 = i + int2(0, 1);
    int2 param_3 = i + int2(1);
    return mix(mix(tree_at(param, _278, u_moon, u_moonSmplr), tree_at(param_1, _278, u_moon, u_moonSmplr), f.x), mix(tree_at(param_2, _278, u_moon, u_moonSmplr), tree_at(param_3, _278, u_moon, u_moonSmplr), f.x), f.y);
}

static inline __attribute__((always_inline))
float sixteen(thread const float2& rg)
{
    return ((rg.x * 65280.0) + (rg.y * 255.0)) / 65535.0;
}

static inline __attribute__((always_inline))
float under_moon(thread const int2& at, thread const float& z, constant Uniforms& _278, texture2d<float> u_moon, sampler u_moonSmplr)
{
    int2 param = at;
    float2 param_1 = u_moon.read(uint2(held(param, _278, u_moon, u_moonSmplr)), 0).xy;
    float low = (sixteen(param_1) * _278.u_tall.x) + (-2.0);
    return smoothstep(-0.300000011920928955078125, -0.0599999986588954925537109375, z - low);
}

static inline __attribute__((always_inline))
float world_seen(thread const float3& p, constant Uniforms& _278, texture2d<float> u_moon, sampler u_moonSmplr)
{
    float2 at = ((p.xy - ((_278.u_toward.xy / float2(_278.u_toward.z)) * p.z)) / float2(0.125)) - float2(0.5);
    int2 i = int2(floor(at)) - int2(_278.u_window.xy);
    bool _911 = any(i < int2(0));
    bool _921;
    if (!_911)
    {
        _921 = any((i + int2(1)) >= moon_size(_278, u_moon, u_moonSmplr));
    }
    else
    {
        _921 = _911;
    }
    if (_921)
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
    return mix(mix(under_moon(param, param_1, _278, u_moon, u_moonSmplr), under_moon(param_2, param_3, _278, u_moon, u_moonSmplr), f.x), mix(under_moon(param_4, param_5, _278, u_moon, u_moonSmplr), under_moon(param_6, param_7, _278, u_moon, u_moonSmplr), f.x), f.y);
}

static inline __attribute__((always_inline))
float4 cast_at(thread const int2& at, constant Uniforms& _278, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    if (any(abs(float2(at) - (_278.u_fx.zw / float2(0.0625))) > float2(254.0)))
    {
        return float4(0.0);
    }
    return u_lantern.read(uint2((int2(mod(float2(at), float2(512.0))) + int2(0, 1792))), 0);
}

static inline __attribute__((always_inline))
float past_smoke(thread const float4& texel, thread const float& z, constant Uniforms& _278)
{
    float high = (texel.w * _278.u_tall.x) + (-2.0);
    return 1.0 - (texel.z * smoothstep(0.300000011920928955078125, -0.300000011920928955078125, z - high));
}

static inline __attribute__((always_inline))
float moon_seen(thread const float3& p, constant Uniforms& _278, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_moon, sampler u_moonSmplr)
{
    float3 param = p;
    float seen = world_seen(param, _278, u_moon, u_moonSmplr);
    if ((_278.u_shade.x < 0.5) || (seen <= 0.0))
    {
        return seen;
    }
    int2 param_1 = int2(floor((p.xy - ((_278.u_toward.xy / float2(_278.u_toward.z)) * p.z)) / float2(0.0625)));
    float4 t = cast_at(param_1, _278, u_lantern, u_lanternSmplr);
    float2 param_2 = t.xy;
    float4 param_3 = t;
    float param_4 = p.z;
    return (seen * smoothstep(-0.20000000298023223876953125, -0.0500000007450580596923828125, (p.z - (sixteen(param_2) * _278.u_tall.x)) - (-2.0))) * past_smoke(param_3, param_4, _278);
}

static inline __attribute__((always_inline))
float2 map_size(constant Uniforms& _278)
{
    return float2(256.0, 64.0) * ((_278.u_shade.x > 0.5) ? 2.0 : 1.0);
}

static inline __attribute__((always_inline))
float2 toward_at(thread const float3& dir, constant Uniforms& _278)
{
    return (float2(precise::atan2(dir.y, dir.x) / 6.283185482025146484375, 0.5 + ((0.5 * sign(dir.z)) * sqrt(abs(dir.z)))) * map_size(_278)) - float2(0.5);
}

static inline __attribute__((always_inline))
float4 map_at(thread const float2& at, thread const int& map, constant Uniforms& _278, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float2 size = map_size(_278);
    int2 p = int2(int(mod(at.x, size.x)), int(fast::clamp(at.y, 0.0, size.y - 1.0) + (float(map) * size.y)));
    return u_lantern.read(uint2(p), 0);
}

static inline __attribute__((always_inline))
float2 held_at(thread const float2& at, thread const int& map, thread const float& far, constant Uniforms& _278, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float2 param = at;
    int param_1 = map;
    float4 t = map_at(param, param_1, _278, u_lantern, u_lanternSmplr);
    float2 param_2 = t.xy;
    float2 param_3 = t.zw;
    return float2(sixteen(param_2), sixteen(param_3)) * far;
}

static inline __attribute__((always_inline))
float past(thread const float2& at, thread const float& d, thread const int& map, thread const float& far, constant Uniforms& _278, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float2 param = at;
    int param_1 = map;
    float param_2 = far;
    float b = held_at(param, param_1, param_2, _278, u_lantern, u_lanternSmplr).x;
    return 1.0 - smoothstep(b + 0.0500000007450580596923828125, b + 0.300000011920928955078125, d);
}

static inline __attribute__((always_inline))
float map_seen(thread const float3& dir, thread const float& d, thread const int& map, thread const float& far, constant Uniforms& _278, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float3 param = dir;
    float2 at = toward_at(param, _278);
    float2 mid = floor(at + float2(0.5));
    float2 param_1 = mid;
    int param_2 = map;
    float param_3 = far;
    float2 here = held_at(param_1, param_2, param_3, _278, u_lantern, u_lanternSmplr);
    bool _553 = here.y < (far * 0.999000012874603271484375);
    bool _561;
    if (_553)
    {
        _561 = d > (here.y + 0.0500000007450580596923828125);
    }
    else
    {
        _561 = _553;
    }
    float through = _561 ? 0.4000000059604644775390625 : 1.0;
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
    float b = fast::min(here.x, fast::min(fast::min(held_at(param_4, param_5, param_6, _278, u_lantern, u_lanternSmplr).x, held_at(param_7, param_8, param_9, _278, u_lantern, u_lanternSmplr).x), fast::min(held_at(param_10, param_11, param_12, _278, u_lantern, u_lanternSmplr).x, held_at(param_13, param_14, param_15, _278, u_lantern, u_lanternSmplr).x)));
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
            seen += mix(mix(past(param_16, param_17, param_18, param_19, _278, u_lantern, u_lanternSmplr), past(param_20, param_21, param_22, param_23, _278, u_lantern, u_lanternSmplr), f.x), mix(past(param_24, param_25, param_26, param_27, _278, u_lantern, u_lanternSmplr), past(param_28, param_29, param_30, param_31, _278, u_lantern, u_lanternSmplr), f.x), f.y);
        }
    }
    return (seen / 9.0) * through;
}

static inline __attribute__((always_inline))
float lamp_seen(thread const float3& dir, thread const float& d, constant Uniforms& _278, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float3 param = dir;
    float param_1 = d;
    int param_2 = 0;
    float param_3 = 16.0;
    return map_seen(param, param_1, param_2, param_3, _278, u_lantern, u_lanternSmplr);
}

static inline __attribute__((always_inline))
float3 glints(thread const float3& p, thread const float3& n, thread const float3& view, thread const float& sharp, constant Uniforms& _278, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float3 sum = float3(0.0);
    for (int i = 0; i < int(_278.u_air.z); i++)
    {
        float4 at = _278.u_lamps[2 * i];
        float4 colour = _278.u_lamps[(2 * i) + 1];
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
            float2 param_1 = toward_at(param, _278);
            float param_2 = d;
            int param_3 = i + 1;
            float param_4 = colour.w;
            sum += ((colour.xyz * shine) * past(param_1, param_2, param_3, param_4, _278, u_lantern, u_lanternSmplr));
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
float4 probes(thread const float3& p, thread const float3& n, constant Uniforms& _278, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float inside = 1.0 - smoothstep(10.0, 11.5, length(p.xy - _278.u_fx.zw));
    float4 none = float4(0.0, 0.0, 0.0, 1.0);
    if (_278.u_tall.w < 0.5)
    {
        float4 _1724;
        if (inside <= 0.0)
        {
            _1724 = none;
        }
        else
        {
            float3 param = p;
            _1724 = mix(none, fine_probes(param, u_probes, u_probesSmplr), float4(inside));
        }
        return _1724;
    }
    inside *= (1.0 - smoothstep(2.5, 3.2999999523162841796875, p.z));
    float2 off = abs(p.xy - _278.u_fx.zw);
    float edge = 1.0 - smoothstep(26.0, 30.0, fast::max(off.x, off.y));
    float4 _1770;
    if ((inside < 1.0) && (edge > 0.0))
    {
        float3 param_1 = p + (n * 0.699999988079071044921875);
        _1770 = mix(none, deep_probes(param_1, u_probes, u_probesSmplr), float4(edge));
    }
    else
    {
        _1770 = none;
    }
    float4 far = _1770;
    float4 _1788;
    if (inside > 0.0)
    {
        float3 param_2 = p;
        _1788 = mix(far, fine_probes(param_2, u_probes, u_probesSmplr), float4(inside));
    }
    else
    {
        _1788 = far;
    }
    return _1788;
}

static inline __attribute__((always_inline))
float open_sky(thread const float3& p, thread const float3& n, constant Uniforms& _278, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float3 param = p + (n * 0.300000011920928955078125);
    float3 param_1 = n;
    return smoothstep(0.300000011920928955078125, 0.699999988079071044921875, probes(param, param_1, _278, u_probes, u_probesSmplr).w);
}

static inline __attribute__((always_inline))
float bank(thread float2& p, constant Uniforms& _278)
{
    float t = _278.u_mood.x;
    p -= (_278.u_wind.zw * 0.4000000059604644775390625);
    float2 param = (p * 0.300000011920928955078125) + (float2(0.1599999964237213134765625, 0.0500000007450580596923828125) * t);
    float2 param_1 = (p * 0.949999988079071044921875) - (float2(0.0500000007450580596923828125, 0.10999999940395355224609375) * t);
    return smoothstep(0.4600000083446502685546875, 0.800000011920928955078125, (_noise(param) * 0.699999988079071044921875) + (_noise(param_1) * 0.300000011920928955078125));
}

static inline __attribute__((always_inline))
float damp(thread const float2& p, constant Uniforms& _278, texture2d<float> u_moon, sampler u_moonSmplr)
{
    int2 at = int2(floor(p / float2(0.125))) - int2(_278.u_window.xy);
    bool _1250 = any(at < int2(0));
    bool _1258;
    if (!_1250)
    {
        _1258 = any(at >= moon_size(_278, u_moon, u_moonSmplr));
    }
    else
    {
        _1258 = _1250;
    }
    if (_1258)
    {
        return 0.0;
    }
    int2 param = at;
    return u_moon.read(uint2(held(param, _278, u_moon, u_moonSmplr)), 0).w;
}

static inline __attribute__((always_inline))
float3 mist(thread const float3& c, thread const float3& p, constant Uniforms& _278, texture2d<float> u_moon, sampler u_moonSmplr, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float t = _278.u_mood.x;
    float2 param = p.xy;
    float _1858 = bank(param, _278);
    float low = _1858 * (1.0 - smoothstep(0.1500000059604644775390625, 1.10000002384185791015625, p.z));
    float2 param_1 = ((((p.xy - (_278.u_wind.zw * 0.4000000059604644775390625)) + float2(p.z * 0.699999988079071044921875)) * 0.10999999940395355224609375) - (float2(0.04500000178813934326171875, 0.0199999995529651641845703125) * t)) + float2(31.0);
    float high = smoothstep(0.5, 0.89999997615814208984375, _noise(param_1)) * (1.0 - smoothstep(1.0, 3.5, p.z));
    float _1900;
    if (_278.u_tall.w > 0.5)
    {
        float3 param_2 = p + float3(0.0, 0.0, 0.300000011920928955078125);
        float3 param_3 = float3(0.0, 0.0, 1.0);
        _1900 = probes(param_2, param_3, _278, u_probes, u_probesSmplr).w;
    }
    else
    {
        _1900 = 1.0;
    }
    float under = _1900;
    float2 param_4 = p.xy;
    return c + ((((((float3(0.054999999701976776123046875, 0.085000000894069671630859375, 0.125) * _278.u_mood.y) * (low + (high * 0.550000011920928955078125))) * (1.0 + (1.60000002384185791015625 * damp(param_4, _278, u_moon, u_moonSmplr)))) * _278.u_sky.xyz) * _278.u_lamp.w) * under);
}

static inline __attribute__((always_inline))
float3 iso(thread const float3& p, constant Uniforms& _278)
{
    float2 param = p.xy;
    float2 q = unturned(param, _278);
    float right = (q.x - q.y) * 0.707106769084930419921875;
    float away = (q.x + q.y) * 0.707106769084930419921875;
    float depth = ((((away * 0.865999996662139892578125) - (p.z * 0.5)) - _278.u_mood.w) / 40.0) * _278.u_tall.z;
    return float3(float2(right, (away * 0.5) + (p.z * 0.865999996662139892578125)) * _278.u_player.w, depth);
}

static inline __attribute__((always_inline))
float3 grade(thread float3& c, thread const float& depth, thread const float& fade, constant Uniforms& _278)
{
    float far = smoothstep(0.02999999932944774627685546875, 0.2599999904632568359375, depth);
    float near = smoothstep(0.0, -0.180000007152557373046875, depth);
    float grey = dot(c, float3(0.300000011920928955078125, 0.550000011920928955078125, 0.1500000059604644775390625));
    c = mix(c, (((float3(0.02999999932944774627685546875, 0.0579999983310699462890625, 0.100000001490116119384765625) * _278.u_mood.y) * _278.u_air.w) + (float3(0.300000011920928955078125, 0.4199999868869781494140625, 0.62000000476837158203125) * grey)) * _278.u_sky.xyz, float3(far * 0.64999997615814208984375));
    c = fast::max(mix(float3(grey), c, float3(1.0 + (near * 0.300000011920928955078125))), float3(0.0)) * (1.0 - (near * 0.119999997317790985107421875));
    float3 past_1 = float3(0.085000000894069671630859375, 0.085000000894069671630859375, 0.078000001609325408935546875) + (float3(0.980000019073486328125, 0.949999988079071044921875, 0.839999973773956298828125) * dot(c, float3(0.300000011920928955078125, 0.550000011920928955078125, 0.1500000059604644775390625)));
    return mix(c, past_1, float3(_278.u_fx.x * fade));
}

static inline __attribute__((always_inline))
float4 to_clip(thread const float3& iso_px, constant Uniforms& _278)
{
    return float4((((iso_px.xy - _278.u_view.xy) / _278.u_view.zw) * 2.0) - float2(1.0), iso_px.z, 1.0);
}

vertex main0_out main0(main0_in in [[stage_in]], constant Uniforms& _278 [[buffer(0)]], texture2d<float> tex0 [[texture(0)]], texture2d<float> u_lantern [[texture(1)]], texture2d<float> u_moon [[texture(2)]], texture2d<float> u_probes [[texture(3)]], sampler tex0Smplr [[sampler(0)]], sampler u_lanternSmplr [[sampler(1)]], sampler u_moonSmplr [[sampler(2)]], sampler u_probesSmplr [[sampler(3)]])
{
    main0_out out = {};
    bool loose = false;
    float2 cell = fast::clamp(float2(in.corner.x + 0.5, 1.0 - in.corner.y), float2(0.015625, 0.009615384973585605621337890625), float2(0.984375, 0.990384638309478759765625));
    float ch = mod(in.style.x, 1024.0);
    out.v_uv = ((float2(mod(ch, 16.0), floor(ch / 16.0) - 2.0) + cell) / float2(int2(tex0.get_width(), tex0.get_height()))) * float2(32.0, 52.0);
    float2 shape = float2((in.corner.x * 32.0) / 52.0, in.corner.y) * in.style.y;
    float t = _278.u_mood.x;
    float run = (-2.0) - in.style.w;
    float2 param = in.pos.xy * 37.0;
    float _2086 = hash(param);
    float own = _2086;
    float3 p = in.pos;
    float size = in.style.y;
    float2 way = float2(cos(in.style.z), sin(in.style.z));
    if (run > 0.0)
    {
        float s = fract(((t * run) / 1.2999999523162841796875) + own);
        float3 _2117 = p;
        float2 _2119 = _2117.xy + ((way * (s - 0.5)) * 1.2999999523162841796875);
        p.x = _2119.x;
        p.y = _2119.y;
        size *= (smoothstep(0.0, 0.25, s) * smoothstep(1.0, 0.75, s));
    }
    float2 _2134;
    if (run > 0.0)
    {
        float2 param_1 = (p.xy - ((way * t) * run)) * 1.89999997615814208984375;
        float param_2 = t * 1.2999999523162841796875;
        _2134 = waves(param_1, param_2) * 1.25;
    }
    else
    {
        float2 param_3 = p.xy;
        float param_4 = t;
        _2134 = waves(param_3, param_4);
    }
    float2 slope = _2134;
    float2 param_5 = p.xy;
    float3 ring = rings(param_5, _278);
    slope += ring.xy;
    float3 normal = fast::normalize(float3(-slope, 1.0));
    float2 param_6 = float2(-0.611999988555908203125);
    float3 view = float3(turned(param_6, _278), 0.5);
    float3 ray = reflect(-view, normal);
    float2 param_7 = float2(0.611999988555908203125);
    float3 still = float3(turned(param_7, _278), 0.5);
    float2 param_8 = (ray - still).xy;
    float2 moved = unturned(param_8, _278);
    float2 swerve = float2(dot(moved, float2(0.707099974155426025390625, -0.707099974155426025390625)), dot(moved, float2(0.707099974155426025390625)));
    float2 param_9 = in.color.xy;
    float2 off_moon = unturned(param_9, _278);
    float2 from_moon = float2(off_moon.x - off_moon.y, (off_moon.x + off_moon.y) * 0.5) * 0.707099974155426025390625;
    float2 param_10 = from_moon + (swerve * float2(0.25, 0.4000000059604644775390625));
    float disc = moon_face(param_10);
    float below = (-from_moon.y) - 1.25;
    float spark = ((smoothstep(1.0, 0.5, abs(from_moon.x + (swerve.x * 1.5)) / fast::max(1.0 - (0.25 * below), 0.20000000298023223876953125)) * smoothstep(0.0, 0.20000000298023223876953125, below)) * smoothstep(2.400000095367431640625, 0.800000011920928955078125, below)) * smoothstep(-0.119999997317790985107421875, 0.039999999105930328369140625, swerve.y);
    float2 param_11 = p.xy + (swerve * 0.699999988079071044921875);
    float tree = mirrored(param_11, _278, u_moon, u_moonSmplr);
    float moon = (fast::max(disc, spark) * in.color.z) * _278.u_direct.w;
    if (moon > 0.0)
    {
        float3 param_12 = p;
        moon *= ((moon_seen(param_12, _278, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr) * (1.0 - tree)) * fast::min(0.4000000059604644775390625 + _278.u_mood.y, 1.0));
    }
    float lamp = 0.0;
    float3 to = _278.u_light.xyz - p;
    float far = length(to);
    float reach = fast::max(1.0 - (far / fast::max(_278.u_light.w, 0.001000000047497451305389404296875)), 0.0);
    if (reach > 0.0)
    {
        float3 toward = to / float3(far);
        float toward_it = fast::max(dot(reflect(-view, fast::normalize(float3((-slope) * 1.60000002384185791015625, 1.0))), toward), 0.0);
        float3 param_13 = -toward;
        float param_14 = far;
        lamp = ((((powr(toward_it, 90.0) + (0.2199999988079071044921875 * powr(toward_it, 8.0))) + ((0.699999988079071044921875 * reach) * reach)) * fast::min(reach * 2.0, 1.0)) * lamp_seen(param_13, param_14, _278, u_lantern, u_lanternSmplr)) * fast::min(in.color.z * 2.0, 1.0);
    }
    float3 param_15 = p;
    float3 param_16 = fast::normalize(float3((-slope) * 1.60000002384185791015625, 1.0));
    float3 param_17 = view;
    float param_18 = 60.0;
    float3 others = glints(param_15, param_16, param_17, param_18, _278, u_lantern, u_lanternSmplr) * fast::min(in.color.z * 2.0, 1.0);
    float slant = 1.0 - fast::max(dot(normal, view), 0.0);
    float3 sky = (((((float3(0.12999999523162841796875, 0.25, 0.4099999964237213134765625) * (0.4000000059604644775390625 + (0.60000002384185791015625 * _278.u_mood.y))) * (0.25 + ((2.599999904632568359375 * slant) * slant))) * (1.0 - (0.85000002384185791015625 * tree))) * fast::min(in.color.z * 2.0, 1.0)) * ((run > 0.0) ? 1.35000002384185791015625 : 1.0)) * _278.u_sky.xyz;
    if (_278.u_tall.w > 0.5)
    {
        float3 param_19 = p;
        float3 param_20 = float3(0.0, 0.0, 1.0);
        sky *= (0.07999999821186065673828125 + (0.920000016689300537109375 * open_sky(param_19, param_20, _278, u_probes, u_probesSmplr)));
    }
    float3 glint = ((float3(0.5, 0.62000000476837158203125, 0.7799999713897705078125) * _278.u_sky.xyz) * moon) + (((float3(1.0, 0.62000000476837158203125, 0.2700000107288360595703125) * _278.u_lamp.xyz) * fast::min(lamp, 1.0)) * (1.0 - (0.800000011920928955078125 * disc)));
    out.v_color = (sky * (1.0 - fast::min(moon + lamp, 1.0))) + glint;
    float3 param_21 = p + float3(0.0, 0.0, 0.300000011920928955078125);
    float3 param_22 = float3(0.0, 0.0, 1.0);
    out.v_color += ((probes(param_21, param_22, _278, u_probes, u_probesSmplr).xyz * 0.1500000059604644775390625) + (others * 0.4000000059604644775390625));
    out.v_color *= (1.0 + (3.0 * fast::max(ring.z, -0.25)));
    float3 param_23 = out.v_color;
    float3 param_24 = p;
    float3 param_25 = p;
    float3 param_26 = mist(param_23, param_24, _278, u_moon, u_moonSmplr, u_probes, u_probesSmplr);
    float param_27 = iso(param_25, _278).z * _278.u_tall.y;
    float param_28 = 0.819999992847442626953125;
    float3 _2526 = grade(param_26, param_27, param_28, _278);
    out.v_color = _2526;
    out.v_glow = smoothstep(0.300000011920928955078125, 0.89999997615814208984375, fast::max(moon * 0.60000002384185791015625, lamp)) * 0.14000000059604644775390625;
    size *= (0.819999992847442626953125 + (0.3400000035762786865234375 * fast::min(moon + lamp, 1.0)));
    float3 lean = fast::normalize(float3((-slope) * 4.5, 1.0));
    float spin = (-0.785399973392486572265625) + (0.800000011920928955078125 * sin((t * (0.25 + (0.5 * own))) + (own * 40.0)));
    float2 param_29 = float2(cos(spin), sin(spin));
    float3 side = float3(turned(param_29, _278), 0.0);
    float3 u = fast::normalize(side - (lean * dot(side, lean)));
    float3 v = cross(lean, u);
    float2 param_30 = u.xy;
    float2 us = unturned(param_30, _278);
    float2 param_31 = v.xy;
    float2 vs = unturned(param_31, _278);
    float2 across = float2(dot(us, float2(0.707099974155426025390625, -0.707099974155426025390625)), (dot(us, float2(0.707099974155426025390625)) * 0.5) + (u.z * 0.865999996662139892578125));
    float2 up = float2(dot(vs, float2(0.707099974155426025390625, -0.707099974155426025390625)), (dot(vs, float2(0.707099974155426025390625)) * 0.5) + (v.z * 0.865999996662139892578125));
    up.y = sqrt((up.y * up.y) + 0.0500000007450580596923828125);
    size *= (1.0 - _278.u_turn.z);
    float3 param_32 = p;
    float3 at = iso(param_32, _278);
    float3 _2664 = at;
    float2 _2666 = _2664.xy + ((((across * shape.x) + ((up * (shape.y - (size * 0.5))) * (size / in.style.y))) * _278.u_player.w) * (size / in.style.y));
    at.x = _2666.x;
    at.y = _2666.y;
    at.z -= 0.007000000216066837310791015625;
    float3 param_33 = at;
    out.gl_Position = to_clip(param_33, _278);
    out.gl_Position.z = (out.gl_Position.z + out.gl_Position.w) * 0.5;       // Adjust clip-space for Metal
    out.gl_Position.y = -(out.gl_Position.y);    // Invert Y-axis for Metal
    return out;
}

//@ floating.frag cac7cd7d56b72e93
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
    float4 u_shade;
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

//@ ui.vert f4f30a36aae8bba5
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
    float4 u_shade;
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

vertex main0_out main0(main0_in in [[stage_in]], constant Uniforms& _130 [[buffer(0)]], texture2d<float> tex0 [[texture(0)]], sampler tex0Smplr [[sampler(0)]])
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
    out.gl_Position = float4((((in.pos.xy + (float2x2(float2(c, s), float2(-s, c)) * shape)) / _130.u_view.zw) * 2.0) - float2(1.0), in.pos.z, 1.0);
    out.gl_Position.z = (out.gl_Position.z + out.gl_Position.w) * 0.5;       // Adjust clip-space for Metal
    out.gl_Position.y = -(out.gl_Position.y);    // Invert Y-axis for Metal
    return out;
}

//@ ui.frag 4ef3ca1e387a95b7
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
    float4 u_shade;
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
    float _76;
    if (_35.u_grid.z > 3.5)
    {
        _76 = 0.0;
    }
    else
    {
        float _85;
        if (_35.u_grid.w > 2.5)
        {
            _85 = ink * 0.60000002384185791015625;
        }
        else
        {
            _85 = ink;
        }
        _76 = _85;
    }
    out.frag = float4(in.v_color, _76);
    return out;
}

//@ maps.vert 64084a14d4f30e8c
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
    float4 u_shade;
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

//@ maps.frag 413b5c886e0fdba8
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
    float4 u_shade;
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
    bool _280;
    if (b)
    {
        _280 = (!a) || (tr < tl);
    }
    else
    {
        _280 = b;
    }
    at = l + int(_280);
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
void tree(texture2d<float> s, sampler sSmplr, thread const int& nodes, thread const int& leaf, thread const int& tris, thread const int& count, thread const float3& from, thread const float3& dir, thread const float3& inv, thread const float& near, thread float& far, thread bool& met, thread float3& colour)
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
                bool _396 = (u >= 0.0) && (v >= 0.0);
                bool _403;
                if (_396)
                {
                    _403 = (u + v) <= 1.0;
                }
                else
                {
                    _403 = _396;
                }
                if ((_403 && (d > near)) && (d < far))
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
void world(thread const int& mask, thread const float3& from, thread const float3& dir, thread const float3& inv, thread const float& near, thread float& far, thread bool& met, thread float3& colour, constant Uniforms& _470, texture2d<float> u_moving, sampler u_movingSmplr, texture2d<float> u_world, sampler u_worldSmplr)
{
    int4 top = int4(_470.u_rings[0]);
    bool _478 = top.w == 0;
    bool _496;
    if (!_478)
    {
        int param = top.x;
        float3 param_1 = from;
        float3 param_2 = inv;
        float param_3 = near;
        float param_4 = far;
        _496 = enter(u_moving, u_movingSmplr, param, param_1, param_2, param_3, param_4) == 1000000015047466219876688855040.0;
    }
    else
    {
        _496 = _478;
    }
    if (_496)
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
                    float param_21 = far;
                    bool param_22 = met;
                    float3 param_23 = colour;
                    tree(u_world, u_worldSmplr, param_13, param_14, param_15, param_16, param_17, param_18, param_19, param_20, param_21, param_22, param_23);
                    far = param_21;
                    met = param_22;
                    colour = param_23;
                }
            }
        }
        else
        {
            int param_24 = top.x;
            int param_25 = at;
            uint param_26 = left;
            float3 param_27 = from;
            float3 param_28 = inv;
            float param_29 = near;
            float param_30 = far;
            bool _642 = down(u_moving, u_movingSmplr, param_24, param_25, param_26, param_27, param_28, param_29, param_30);
            at = param_25;
            left = param_26;
            if (_642)
            {
                continue;
            }
        }
        int param_31 = at;
        uint param_32 = left;
        bool _652 = back(param_31, param_32);
        at = param_31;
        left = param_32;
        if (!_652)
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

fragment main0_out main0(constant Uniforms& _470 [[buffer(0)]], texture2d<float> u_world [[texture(0)]], texture2d<float> u_moving [[texture(1)]], sampler u_worldSmplr [[sampler(0)]], sampler u_movingSmplr [[sampler(1)]], float4 gl_FragCoord [[position]])
{
    main0_out out = {};
    bool loose = false;
    int2 at = int2(gl_FragCoord.xy - _470.u_view.xy);
    float2 size = _470.u_cell.xy;
    float s = (((float(at.y) + 0.5) / size.y) * 2.0) - 1.0;
    float z = s * abs(s);
    float turn = ((float(at.x) + 0.5) / size.x) * 6.283185482025146484375;
    float3 dir = float3(float2(cos(turn), sin(turn)) * sqrt(1.0 - (z * z)), z);
    float3 inv = float3(1.0) / select(dir, float3(9.999999717180685365747194737196e-10), abs(dir) < float3(9.999999717180685365747194737196e-10));
    float3 from = _470.u_rings[2].xyz;
    float scale = _470.u_rings[3].x;
    float _778;
    if (z < 0.0)
    {
        _778 = fast::min(_470.u_rings[2].w, (from.z + 0.300000011920928955078125) / (-z));
    }
    else
    {
        _778 = _470.u_rings[2].w;
    }
    float far = _778;
    bool met = false;
    float3 colour = float3(0.0);
    if (_470.u_rings[3].z > 0.5)
    {
        int param = 16;
        float3 param_1 = from;
        float3 param_2 = dir;
        float3 param_3 = inv;
        float param_4 = 0.0500000007450580596923828125;
        float param_5 = far;
        bool param_6 = met;
        float3 param_7 = colour;
        world(param, param_1, param_2, param_3, param_4, param_5, param_6, param_7, _470, u_moving, u_movingSmplr, u_world, u_worldSmplr);
        far = param_5;
        met = param_6;
        colour = param_7;
        float4 _825;
        if (met)
        {
            float param_8 = far / scale;
            float3 param_9 = colour;
            _825 = float4(bytes(param_8), dyed(param_9));
        }
        else
        {
            _825 = float4(1.0);
        }
        out.frag = _825;
        return out;
    }
    float paper = far;
    int param_10 = 1;
    float3 param_11 = from;
    float3 param_12 = dir;
    float3 param_13 = inv;
    float param_14 = _470.u_rings[3].y;
    float param_15 = far;
    bool param_16 = met;
    float3 param_17 = colour;
    world(param_10, param_11, param_12, param_13, param_14, param_15, param_16, param_17, _470, u_moving, u_movingSmplr, u_world, u_worldSmplr);
    far = param_15;
    met = param_16;
    colour = param_17;
    int4 figures = int4(_470.u_rings[1]);
    bool _873 = figures.w > 0;
    bool _889;
    if (_873)
    {
        int param_18 = figures.x;
        float3 param_19 = from;
        float3 param_20 = inv;
        float param_21 = 0.699999988079071044921875;
        float param_22 = far;
        _889 = enter(u_moving, u_movingSmplr, param_18, param_19, param_20, param_21, param_22) < 1000000015047466219876688855040.0;
    }
    else
    {
        _889 = _873;
    }
    if (_889)
    {
        int param_23 = figures.x;
        int param_24 = figures.y;
        int param_25 = figures.z;
        int param_26 = figures.w;
        float3 param_27 = from;
        float3 param_28 = dir;
        float3 param_29 = inv;
        float param_30 = 0.699999988079071044921875;
        float param_31 = far;
        bool param_32 = met;
        float3 param_33 = colour;
        tree(u_moving, u_movingSmplr, param_23, param_24, param_25, param_26, param_27, param_28, param_29, param_30, param_31, param_32, param_33);
        far = param_31;
        met = param_32;
        colour = param_33;
    }
    bool thin = false;
    int param_34 = 8;
    float3 param_35 = from;
    float3 param_36 = dir;
    float3 param_37 = inv;
    float param_38 = 0.0500000007450580596923828125;
    float param_39 = paper;
    bool param_40 = thin;
    float3 param_41 = colour;
    world(param_34, param_35, param_36, param_37, param_38, param_39, param_40, param_41, _470, u_moving, u_movingSmplr, u_world, u_worldSmplr);
    paper = param_39;
    thin = param_40;
    colour = param_41;
    float2 _941;
    if (met)
    {
        float param_42 = far / scale;
        _941 = bytes(param_42);
    }
    else
    {
        _941 = float2(1.0);
    }
    float2 _953;
    if (thin)
    {
        float param_43 = paper / scale;
        _953 = bytes(param_43);
    }
    else
    {
        _953 = float2(1.0);
    }
    out.frag = float4(_941, _953);
    return out;
}

//@ heights.vert 785d9f2b6eac7088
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
    float4 u_shade;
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

//@ heights.frag 21e9f79d2ab90bcc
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
    float4 u_shade;
};

struct main0_out
{
    float4 frag [[color(0)]];
};

static inline __attribute__((always_inline))
int2 wrapped(thread const int2& a, thread const int2& n)
{
    int2 m = abs(a) % n;
    bool _712 = a.x < 0;
    bool _718;
    if (_712)
    {
        _718 = m.x > 0;
    }
    else
    {
        _718 = _712;
    }
    int _719;
    if (_718)
    {
        _719 = n.x - m.x;
    }
    else
    {
        _719 = m.x;
    }
    bool _733 = a.y < 0;
    bool _739;
    if (_733)
    {
        _739 = m.y > 0;
    }
    else
    {
        _739 = _733;
    }
    int _740;
    if (_739)
    {
        _740 = n.y - m.y;
    }
    else
    {
        _740 = m.y;
    }
    return int2(_719, _740);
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
    bool _286;
    if (b)
    {
        _286 = (!a) || (tr < tl);
    }
    else
    {
        _286 = b;
    }
    at = l + int(_286);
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
void tree(texture2d<float> s, sampler sSmplr, thread const int& nodes, thread const int& leaf, thread const int& tris, thread const int& count, thread const float3& from, thread const float3& dir, thread const float3& inv, thread const float& near, thread float& far, thread bool& met, thread float3& colour)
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
                bool _402 = (u >= 0.0) && (v >= 0.0);
                bool _409;
                if (_402)
                {
                    _409 = (u + v) <= 1.0;
                }
                else
                {
                    _409 = _402;
                }
                if ((_409 && (d > near)) && (d < far))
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
            bool _446 = down(s, sSmplr, param_3, param_4, param_5, param_6, param_7, param_8, param_9);
            at = param_4;
            left = param_5;
            if (_446)
            {
                continue;
            }
        }
        int param_10 = at;
        uint param_11 = left;
        bool _456 = back(param_10, param_11);
        at = param_10;
        left = param_11;
        if (!_456)
        {
            return;
        }
    }
}

static inline __attribute__((always_inline))
void world(thread const int& mask, thread const float3& from, thread const float3& dir, thread const float3& inv, thread const float& near, thread float& far, thread bool& met, thread float3& colour, constant Uniforms& _476, texture2d<float> u_moving, sampler u_movingSmplr, texture2d<float> u_world, sampler u_worldSmplr)
{
    int4 top = int4(_476.u_rings[0]);
    bool _484 = top.w == 0;
    bool _502;
    if (!_484)
    {
        int param = top.x;
        float3 param_1 = from;
        float3 param_2 = inv;
        float param_3 = near;
        float param_4 = far;
        _502 = enter(u_moving, u_movingSmplr, param, param_1, param_2, param_3, param_4) == 1000000015047466219876688855040.0;
    }
    else
    {
        _502 = _484;
    }
    if (_502)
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
                    float param_21 = far;
                    bool param_22 = met;
                    float3 param_23 = colour;
                    tree(u_world, u_worldSmplr, param_13, param_14, param_15, param_16, param_17, param_18, param_19, param_20, param_21, param_22, param_23);
                    far = param_21;
                    met = param_22;
                    colour = param_23;
                }
            }
        }
        else
        {
            int param_24 = top.x;
            int param_25 = at;
            uint param_26 = left;
            float3 param_27 = from;
            float3 param_28 = inv;
            float param_29 = near;
            float param_30 = far;
            bool _648 = down(u_moving, u_movingSmplr, param_24, param_25, param_26, param_27, param_28, param_29, param_30);
            at = param_25;
            left = param_26;
            if (_648)
            {
                continue;
            }
        }
        int param_31 = at;
        uint param_32 = left;
        bool _658 = back(param_31, param_32);
        at = param_31;
        left = param_32;
        if (!_658)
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

fragment main0_out main0(constant Uniforms& _476 [[buffer(0)]], texture2d<float> u_world [[texture(0)]], texture2d<float> u_moving [[texture(1)]], sampler u_worldSmplr [[sampler(0)]], sampler u_movingSmplr [[sampler(1)]], float4 gl_FragCoord [[position]])
{
    main0_out out = {};
    bool loose = false;
    int2 first = int2(_476.u_rings[2].zw);
    int2 param = (int2(gl_FragCoord.xy) - int2(_476.u_rings[2].xy)) - first;
    int2 param_1 = int2(_476.u_rings[3].xy);
    int2 at = first + wrapped(param, param_1);
    float3 to = fast::normalize(_476.u_toward.xyz);
    float top = _476.u_rings[3].w;
    float3 from = float3((float2(at) + float2(0.5)) * _476.u_rings[3].z, 0.0) + ((to / float3(to.z)) * top);
    float3 dir = -to;
    float3 inv = float3(1.0) / select(dir, float3(9.999999717180685365747194737196e-10), abs(dir) < float3(9.999999717180685365747194737196e-10));
    float far = (top - (-2.0)) / to.z;
    bool met = false;
    float3 colour = float3(0.0);
    int mask = int(_476.u_rings[4].y);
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
        world(param_2, param_3, param_4, param_5, param_6, param_7, param_8, param_9, _476, u_moving, u_movingSmplr, u_world, u_worldSmplr);
        far = param_7;
        met = param_8;
        colour = param_9;
    }
    int4 figures = int4(_476.u_rings[1]);
    bool _866 = _476.u_rings[4].z > 0.5;
    bool _881;
    if (_866)
    {
        int param_10 = figures.x;
        float3 param_11 = from;
        float3 param_12 = inv;
        float param_13 = 0.0;
        float param_14 = far;
        _881 = enter(u_moving, u_movingSmplr, param_10, param_11, param_12, param_13, param_14) < 1000000015047466219876688855040.0;
    }
    else
    {
        _881 = _866;
    }
    if (_881)
    {
        int param_15 = figures.x;
        int param_16 = figures.y;
        int param_17 = figures.z;
        int param_18 = figures.w;
        float3 param_19 = from;
        float3 param_20 = dir;
        float3 param_21 = inv;
        float param_22 = 0.0;
        float param_23 = far;
        bool param_24 = met;
        float3 param_25 = colour;
        tree(u_moving, u_movingSmplr, param_15, param_16, param_17, param_18, param_19, param_20, param_21, param_22, param_23, param_24, param_25);
        far = param_23;
        met = param_24;
        colour = param_25;
    }
    float param_26 = ((top - (far * to.z)) - (-2.0)) / _476.u_rings[4].x;
    float2 low = bytes(param_26);
    if (_476.u_rings[4].w > 0.5)
    {
        float4 _935;
        if (met)
        {
            float3 param_27 = colour;
            _935 = float4(low, dyed(param_27));
        }
        else
        {
            _935 = float4(0.0);
        }
        out.frag = _935;
    }
    else
    {
        out.frag = float4(low, 0.0, 0.0);
    }
    return out;
}

//@ shine.vert 90ae9fe4b7f3110c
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
    float4 u_shade;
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

//@ shine.frag 9683c7ecab5e0812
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
    float4 u_shade;
};

struct main0_out
{
    float4 frag [[color(0)]];
};

static inline __attribute__((always_inline))
int3 standing(thread int2& origin, constant Uniforms& _458, thread float4& gl_FragCoord)
{
    int2 at = int2(gl_FragCoord.xy - _458.u_view.xy);
    int side = int(_458.u_rings[5].x);
    int2 block = at / int2(side);
    origin = int2(_458.u_view.xy) + (block * int2(side));
    return int3(at - (block * int2(side)), block.x + (block.y * int(_458.u_rings[5].z)));
}

static inline __attribute__((always_inline))
int2 wrapped(thread const int2& a, thread const int2& n)
{
    int2 m = abs(a) % n;
    bool _656 = a.x < 0;
    bool _662;
    if (_656)
    {
        _662 = m.x > 0;
    }
    else
    {
        _662 = _656;
    }
    int _663;
    if (_662)
    {
        _663 = n.x - m.x;
    }
    else
    {
        _663 = m.x;
    }
    bool _677 = a.y < 0;
    bool _683;
    if (_677)
    {
        _683 = m.y > 0;
    }
    else
    {
        _683 = _677;
    }
    int _684;
    if (_683)
    {
        _684 = n.y - m.y;
    }
    else
    {
        _684 = m.y;
    }
    return int2(_663, _684);
}

static inline __attribute__((always_inline))
int2 ray_at(thread const int2& slot, thread const int& k, thread const int& i, constant Uniforms& _458)
{
    int base = (_458.u_rings[6].y > 0.5) ? 288 : 0;
    return int2(((slot.x * 16) + i) * 3, (base + (slot.y * int(_458.u_rings[5].y))) + k);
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
    bool _267;
    if (b)
    {
        _267 = (!a) || (tr < tl);
    }
    else
    {
        _267 = b;
    }
    at = l + int(_267);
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
void tree(texture2d<float> s, sampler sSmplr, thread const int& nodes, thread const int& leaf, thread const int& tris, thread const int& count, thread const float3& from, thread const float3& dir, thread const float3& inv, thread const float& near, thread float& far, thread bool& met, thread float3& colour)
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
                bool _384 = (u >= 0.0) && (v >= 0.0);
                bool _391;
                if (_384)
                {
                    _391 = (u + v) <= 1.0;
                }
                else
                {
                    _391 = _384;
                }
                if ((_391 && (d > near)) && (d < far))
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
            bool _428 = down(s, sSmplr, param_3, param_4, param_5, param_6, param_7, param_8, param_9);
            at = param_4;
            left = param_5;
            if (_428)
            {
                continue;
            }
        }
        int param_10 = at;
        uint param_11 = left;
        bool _438 = back(param_10, param_11);
        at = param_10;
        left = param_11;
        if (!_438)
        {
            return;
        }
    }
}

static inline __attribute__((always_inline))
void world(thread const int& mask, thread const float3& from, thread const float3& dir, thread const float3& inv, thread const float& near, thread float& far, thread bool& met, thread float3& colour, constant Uniforms& _458, texture2d<float> u_moving, sampler u_movingSmplr, texture2d<float> u_world, sampler u_worldSmplr)
{
    int4 top = int4(_458.u_rings[0]);
    bool _466 = top.w == 0;
    bool _484;
    if (!_466)
    {
        int param = top.x;
        float3 param_1 = from;
        float3 param_2 = inv;
        float param_3 = near;
        float param_4 = far;
        _484 = enter(u_moving, u_movingSmplr, param, param_1, param_2, param_3, param_4) == 1000000015047466219876688855040.0;
    }
    else
    {
        _484 = _466;
    }
    if (_484)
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
                    float param_21 = far;
                    bool param_22 = met;
                    float3 param_23 = colour;
                    tree(u_world, u_worldSmplr, param_13, param_14, param_15, param_16, param_17, param_18, param_19, param_20, param_21, param_22, param_23);
                    far = param_21;
                    met = param_22;
                    colour = param_23;
                }
            }
        }
        else
        {
            int param_24 = top.x;
            int param_25 = at;
            uint param_26 = left;
            float3 param_27 = from;
            float3 param_28 = inv;
            float param_29 = near;
            float param_30 = far;
            bool _630 = down(u_moving, u_movingSmplr, param_24, param_25, param_26, param_27, param_28, param_29, param_30);
            at = param_25;
            left = param_26;
            if (_630)
            {
                continue;
            }
        }
        int param_31 = at;
        uint param_32 = left;
        bool _640 = back(param_31, param_32);
        at = param_31;
        left = param_32;
        if (!_640)
        {
            return;
        }
    }
}

fragment main0_out main0(constant Uniforms& _458 [[buffer(0)]], texture2d<float> u_world [[texture(0)]], texture2d<float> u_moving [[texture(1)]], texture2d<float> u_previous [[texture(2)]], texture2d<float> u_hits [[texture(3)]], sampler u_worldSmplr [[sampler(0)]], sampler u_movingSmplr [[sampler(1)]], sampler u_previousSmplr [[sampler(2)]], sampler u_hitsSmplr [[sampler(3)]], float4 gl_FragCoord [[position]])
{
    main0_out out = {};
    bool loose = false;
    int2 param;
    int3 _782 = standing(param, _458, gl_FragCoord);
    int2 origin = param;
    int3 probe = _782;
    int side = int(_458.u_rings[5].x);
    int2 param_1 = probe.xy - int2(_458.u_rings[4].xy);
    int2 param_2 = int2(side);
    int2 cell = int2(_458.u_rings[4].xy) + wrapped(param_1, param_2);
    int2 tile = int2(floor(float2(cell) / float2(_458.u_rings[2].x))) - int2(_458.u_rings[1].yz);
    int across = int(_458.u_rings[1].w);
    float ease = _458.u_rings[2].w;
    int2 param_3 = probe.xy;
    int param_4 = probe.z;
    int param_5 = 2;
    bool born = (u_hits.read(uint2((ray_at(param_3, param_4, param_5, _458) + int2(1, 0))), 0).w == _458.u_rings[4].w) || (ease >= 1.0);
    out.frag = u_previous.read(uint2(int2(gl_FragCoord.xy)), 0);
    bool _862 = any(tile < int2(0));
    bool _871;
    if (!_862)
    {
        _871 = any(tile >= int2(across));
    }
    else
    {
        _871 = _862;
    }
    if (_871)
    {
        return out;
    }
    int param_6 = (int(_458.u_rings[1].x) + (tile.y * across)) + tile.x;
    int4 list = int4(texel(u_moving, u_movingSmplr, param_6));
    bool _891 = !born;
    bool _915;
    if (_891)
    {
        bool _896 = list.z == 0;
        bool _914;
        if (!_896)
        {
            _914 = (((probe.x + probe.y) + int(_458.u_rings[4].w)) % int(_458.u_rings[2].z)) != 0;
        }
        else
        {
            _914 = _896;
        }
        _915 = _914;
    }
    else
    {
        _915 = _891;
    }
    if (_915)
    {
        return out;
    }
    float3 p = float3((float2(cell) + float2(0.5)) * _458.u_rings[5].w, (float(probe.z) + 0.5) * _458.u_rings[2].y);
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
            world(param_9, param_10, param_11, param_12, param_13, param_14, param_15, param_16, _458, u_moving, u_movingSmplr, u_world, u_worldSmplr);
            far = param_14;
            met = param_15;
            colour = param_16;
            if (met)
            {
                continue;
            }
        }
        float fade = 1.0 - ((d2 / reach2) * (d2 / reach2));
        sum += (b.xyz * (((a.w / (d2 + a.w)) * fade) * fade));
    }
    float3 _1067;
    if (born)
    {
        _1067 = sum;
    }
    else
    {
        _1067 = mix(out.frag.xyz, sum, float3(ease));
    }
    out.frag = float4(_1067, 0.0);
    return out;
}

//@ turned.vert a6ea765ab9011aa2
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
    float4 u_shade;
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

//@ turned.frag 940007b1db143817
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
    float4 u_shade;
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

//@ mist.vert f78ad4f331d62431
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
    float4 u_shade;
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

//@ mist.frag 20916cb942e1116c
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
    float4 u_shade;
};

struct main0_out
{
    float4 frag [[color(0)]];
};

static inline __attribute__((always_inline))
int2 wrapped(thread const int2& a, thread const int2& n)
{
    int2 m = abs(a) % n;
    bool _198 = a.x < 0;
    bool _204;
    if (_198)
    {
        _204 = m.x > 0;
    }
    else
    {
        _204 = _198;
    }
    int _205;
    if (_204)
    {
        _205 = n.x - m.x;
    }
    else
    {
        _205 = m.x;
    }
    bool _219 = a.y < 0;
    bool _225;
    if (_219)
    {
        _225 = m.y > 0;
    }
    else
    {
        _225 = _219;
    }
    int _226;
    if (_225)
    {
        _226 = n.y - m.y;
    }
    else
    {
        _226 = m.y;
    }
    return int2(_205, _226);
}

static inline __attribute__((always_inline))
float2 map_size(constant Uniforms& _91)
{
    return float2(256.0, 64.0) * ((_91.u_shade.x > 0.5) ? 2.0 : 1.0);
}

static inline __attribute__((always_inline))
float2 toward_at(thread const float3& dir, constant Uniforms& _91)
{
    return (float2(precise::atan2(dir.y, dir.x) / 6.283185482025146484375, 0.5 + ((0.5 * sign(dir.z)) * sqrt(abs(dir.z)))) * map_size(_91)) - float2(0.5);
}

static inline __attribute__((always_inline))
float4 map_at(thread const float2& at, thread const int& map, constant Uniforms& _91, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float2 size = map_size(_91);
    int2 p = int2(int(mod(at.x, size.x)), int(fast::clamp(at.y, 0.0, size.y - 1.0) + (float(map) * size.y)));
    return u_lantern.read(uint2(p), 0);
}

static inline __attribute__((always_inline))
float sixteen(thread const float2& rg)
{
    return ((rg.x * 65280.0) + (rg.y * 255.0)) / 65535.0;
}

static inline __attribute__((always_inline))
float seen_once(thread const float3& dir, thread const float& d, thread const int& map, thread const float& far, constant Uniforms& _91, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float3 param = dir;
    float2 param_1 = floor(toward_at(param, _91) + float2(0.5));
    int param_2 = map;
    float4 t = map_at(param_1, param_2, _91, u_lantern, u_lanternSmplr);
    float2 param_3 = t.xy;
    float blocker = sixteen(param_3) * far;
    float2 param_4 = t.zw;
    float paper = sixteen(param_4);
    bool _267 = paper < 1.0;
    bool _277;
    if (_267)
    {
        _277 = d > ((paper * far) + 0.0500000007450580596923828125);
    }
    else
    {
        _277 = _267;
    }
    float through = _277 ? 0.4000000059604644775390625 : 1.0;
    return (1.0 - fast::clamp(((d - blocker) - 0.0500000007450580596923828125) / 0.25, 0.0, 1.0)) * through;
}

static inline __attribute__((always_inline))
int2 moon_size(constant Uniforms& _91, texture2d<float> u_moon, sampler u_moonSmplr)
{
    return int2(u_moon.get_width(), u_moon.get_height()) / int2(1, (_91.u_snow.z > 0.5) ? 2 : 1);
}

static inline __attribute__((always_inline))
bool mapped(thread const float2& p, thread int2& from, constant Uniforms& _91, texture2d<float> u_moon, sampler u_moonSmplr)
{
    from = int2(floor(p / float2(0.125))) - int2(_91.u_window.xy);
    bool _307 = all(from >= int2(0));
    bool _314;
    if (_307)
    {
        _314 = all(from < moon_size(_91, u_moon, u_moonSmplr));
    }
    else
    {
        _314 = _307;
    }
    return _314;
}

static inline __attribute__((always_inline))
int2 held(thread const int2& from, constant Uniforms& _91, texture2d<float> u_moon, sampler u_moonSmplr)
{
    return (from + int2(_91.u_window.zw)) % moon_size(_91, u_moon, u_moonSmplr);
}

static inline __attribute__((always_inline))
float damp_at(thread const float2& p, constant Uniforms& _91, texture2d<float> u_moon, sampler u_moonSmplr)
{
    float2 param = p;
    int2 param_1;
    bool _321 = mapped(param, param_1, _91, u_moon, u_moonSmplr);
    int2 from = param_1;
    float _323;
    if (_321)
    {
        int2 param_2 = from;
        _323 = u_moon.read(uint2(held(param_2, _91, u_moon, u_moonSmplr)), 0).w;
    }
    else
    {
        _323 = 0.0;
    }
    return _323;
}

fragment main0_out main0(constant Uniforms& _91 [[buffer(0)]], texture2d<float> u_lantern [[texture(0)]], texture2d<float> u_moon [[texture(1)]], texture2d<float> u_previous [[texture(2)]], sampler u_lanternSmplr [[sampler(0)]], sampler u_moonSmplr [[sampler(1)]], sampler u_previousSmplr [[sampler(2)]], float4 gl_FragCoord [[position]])
{
    main0_out out = {};
    bool loose = false;
    int2 slot = int2(gl_FragCoord.xy);
    int2 first = int2(_91.u_rings[3].xy);
    int2 param = slot - first;
    int2 param_1 = int2(88);
    int2 cell = first + wrapped(param, param_1);
    float2 ground = (float2(cell) + float2(0.5)) * 0.300000011920928955078125;
    float2 slant = _91.u_rings[3].zw;
    float3 from = _91.u_rings[2].xyz;
    float radius = _91.u_rings[2].w;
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
            float3 to = float3(p, z) - from;
            float d = fast::max(length(to), 0.00999999977648258209228515625);
            float3 param_2 = to / float3(d);
            float param_3 = d;
            int param_4 = 0;
            float param_5 = 16.0;
            float lit = powr(fast::max(1.0 - (d / radius), 0.0), 1.7000000476837158203125) * seen_once(param_2, param_3, param_4, param_5, _91, u_lantern, u_lanternSmplr);
            float2 param_6 = p;
            sum += ((((lit * (1.0 - (z / 2.0))) * (1.0 + (1.39999997615814208984375 * damp_at(param_6, _91, u_moon, u_moonSmplr)))) * rise) * 2.0);
        }
        if ((k % 2) == 0)
        {
            kept[k / 2] = sum;
        }
    }
    float ease = _91.u_rings[4].x;
    float4 _488;
    if (ease < 1.0)
    {
        _488 = mix(u_previous.read(uint2(slot), 0), kept, float4(ease));
    }
    else
    {
        _488 = kept;
    }
    out.frag = _488;
    return out;
}

//@ mist_out.vert 10be8a65de89ef97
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
    float4 u_shade;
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

//@ mist_out.frag b42e77abd8dbb5d2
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
    float4 u_shade;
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

//@ relit.vert a25cf1804f1cf28e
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
    float4 u_shade;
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

//@ relit.frag 9b3facbd34156b66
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
    float4 u_shade;
};

struct main0_out
{
    float4 frag [[color(0)]];
};

static inline __attribute__((always_inline))
int3 standing(thread int2& origin, constant Uniforms& _123, thread float4& gl_FragCoord)
{
    int2 at = int2(gl_FragCoord.xy - _123.u_view.xy);
    int side = int(_123.u_rings[5].x);
    int2 block = at / int2(side);
    origin = int2(_123.u_view.xy) + (block * int2(side));
    return int3(at - (block * int2(side)), block.x + (block.y * int(_123.u_rings[5].z)));
}

static inline __attribute__((always_inline))
int2 wrapped(thread const int2& a, thread const int2& n)
{
    int2 m = abs(a) % n;
    bool _317 = a.x < 0;
    bool _323;
    if (_317)
    {
        _323 = m.x > 0;
    }
    else
    {
        _323 = _317;
    }
    int _324;
    if (_323)
    {
        _324 = n.x - m.x;
    }
    else
    {
        _324 = m.x;
    }
    bool _338 = a.y < 0;
    bool _344;
    if (_338)
    {
        _344 = m.y > 0;
    }
    else
    {
        _344 = _338;
    }
    int _345;
    if (_344)
    {
        _345 = n.y - m.y;
    }
    else
    {
        _345 = m.y;
    }
    return int2(_324, _345);
}

static inline __attribute__((always_inline))
int2 ray_at(thread const int2& slot, thread const int& k, thread const int& i, constant Uniforms& _123)
{
    int base = (_123.u_rings[6].y > 0.5) ? 288 : 0;
    return int2(((slot.x * 16) + i) * 3, (base + (slot.y * int(_123.u_rings[5].y))) + k);
}

static inline __attribute__((always_inline))
float2 map_size(constant Uniforms& _123)
{
    return float2(256.0, 64.0) * ((_123.u_shade.x > 0.5) ? 2.0 : 1.0);
}

static inline __attribute__((always_inline))
float2 toward_at(thread const float3& dir, constant Uniforms& _123)
{
    return (float2(precise::atan2(dir.y, dir.x) / 6.283185482025146484375, 0.5 + ((0.5 * sign(dir.z)) * sqrt(abs(dir.z)))) * map_size(_123)) - float2(0.5);
}

static inline __attribute__((always_inline))
float4 map_at(thread const float2& at, thread const int& map, constant Uniforms& _123, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float2 size = map_size(_123);
    int2 p = int2(int(mod(at.x, size.x)), int(fast::clamp(at.y, 0.0, size.y - 1.0) + (float(map) * size.y)));
    return u_lantern.read(uint2(p), 0);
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
float3 stained(thread const float3& dir, thread const float& d, thread const int& map, thread const float& far, constant Uniforms& _123, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    if (_123.u_snow.z < 0.5)
    {
        return float3(1.0);
    }
    float3 param = dir;
    float2 param_1 = floor(toward_at(param, _123) + float2(0.5));
    int param_2 = (map + 6) + 1;
    float4 t = map_at(param_1, param_2, _123, u_lantern, u_lanternSmplr);
    float2 param_3 = t.xy;
    float pane = sixteen(param_3);
    bool _263 = pane < 0.999000012874603271484375;
    bool _273;
    if (_263)
    {
        _273 = d > ((pane * far) + 0.0500000007450580596923828125);
    }
    else
    {
        _273 = _263;
    }
    float3 _274;
    if (_273)
    {
        float2 param_4 = t.zw;
        _274 = dye(param_4);
    }
    else
    {
        _274 = float3(1.0);
    }
    return _274;
}

static inline __attribute__((always_inline))
float seen_once(thread const float3& dir, thread const float& d, thread const int& map, thread const float& far, constant Uniforms& _123, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float3 param = dir;
    float2 param_1 = floor(toward_at(param, _123) + float2(0.5));
    int param_2 = map;
    float4 t = map_at(param_1, param_2, _123, u_lantern, u_lanternSmplr);
    float2 param_3 = t.xy;
    float blocker = sixteen(param_3) * far;
    float2 param_4 = t.zw;
    float paper = sixteen(param_4);
    bool _385 = paper < 1.0;
    bool _394;
    if (_385)
    {
        _394 = d > ((paper * far) + 0.0500000007450580596923828125);
    }
    else
    {
        _394 = _385;
    }
    float through = _394 ? 0.4000000059604644775390625 : 1.0;
    return (1.0 - fast::clamp(((d - blocker) - 0.0500000007450580596923828125) / 0.25, 0.0, 1.0)) * through;
}

static inline __attribute__((always_inline))
float3 given(thread const float3& p, thread const float3& n, thread const float3& at, thread const float& radius, thread const int& map, thread const float& far, constant Uniforms& _123, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float3 to = at - p;
    float square = dot(n, to);
    float d2 = dot(to, to);
    bool _523 = square <= 0.0;
    bool _532;
    if (!_523)
    {
        _532 = d2 >= (radius * radius);
    }
    else
    {
        _532 = _523;
    }
    if (_532)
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
    return stained(param, param_1, param_2, param_3, _123, u_lantern, u_lanternSmplr) * (((seen_once(param_4, param_5, param_6, param_7, _123, u_lantern, u_lanternSmplr) * powr(1.0 - (d / radius), 1.7000000476837158203125)) * square) / fast::max(d, 0.001000000047497451305389404296875));
}

static inline __attribute__((always_inline))
int2 moon_size(constant Uniforms& _123, texture2d<float> u_moon, sampler u_moonSmplr)
{
    return int2(u_moon.get_width(), u_moon.get_height()) / int2(1, (_123.u_snow.z > 0.5) ? 2 : 1);
}

static inline __attribute__((always_inline))
bool mapped(thread const float2& p, thread int2& from, constant Uniforms& _123, texture2d<float> u_moon, sampler u_moonSmplr)
{
    from = int2(floor(p / float2(0.125))) - int2(_123.u_window.xy);
    bool _424 = all(from >= int2(0));
    bool _431;
    if (_424)
    {
        _431 = all(from < moon_size(_123, u_moon, u_moonSmplr));
    }
    else
    {
        _431 = _424;
    }
    return _431;
}

static inline __attribute__((always_inline))
int2 held(thread const int2& from, constant Uniforms& _123, texture2d<float> u_moon, sampler u_moonSmplr)
{
    return (from + int2(_123.u_window.zw)) % moon_size(_123, u_moon, u_moonSmplr);
}

static inline __attribute__((always_inline))
float3 sunned(thread const float3& p, constant Uniforms& _123, texture2d<float> u_moon, sampler u_moonSmplr)
{
    float2 param = p.xy - ((_123.u_toward.xy / float2(_123.u_toward.z)) * p.z);
    int2 param_1;
    bool _597 = mapped(param, param_1, _123, u_moon, u_moonSmplr);
    int2 from = param_1;
    if (!_597)
    {
        return float3(1.0);
    }
    int2 param_2 = from;
    int2 at = held(param_2, _123, u_moon, u_moonSmplr);
    float2 param_3 = u_moon.read(uint2(at), 0).xy;
    float low = (sixteen(param_3) * _123.u_tall.x) + (-2.0);
    float3 sun = float3(fast::clamp(((p.z - low) + 0.300000011920928955078125) / 0.23999999463558197021484375, 0.0, 1.0));
    if (_123.u_snow.z > 0.5)
    {
        float4 t = u_moon.read(uint2((at + int2(0, moon_size(_123, u_moon, u_moonSmplr).y))), 0);
        float2 param_4 = t.xy;
        if (p.z < (((sixteen(param_4) * _123.u_tall.x) + (-2.0)) - 0.180000007152557373046875))
        {
            float2 param_5 = t.zw;
            sun *= dye(param_5);
        }
    }
    return sun;
}

fragment main0_out main0(constant Uniforms& _123 [[buffer(0)]], texture2d<float> u_hits [[texture(0)]], texture2d<float> u_previous [[texture(1)]], texture2d<float> u_lantern [[texture(2)]], texture2d<float> u_moon [[texture(3)]], sampler u_hitsSmplr [[sampler(0)]], sampler u_previousSmplr [[sampler(1)]], sampler u_lanternSmplr [[sampler(2)]], sampler u_moonSmplr [[sampler(3)]], float4 gl_FragCoord [[position]])
{
    main0_out out = {};
    bool loose = false;
    int2 param;
    int3 _673 = standing(param, _123, gl_FragCoord);
    int2 origin = param;
    int3 probe = _673;
    int side = int(_123.u_rings[5].x);
    int2 first = int2(_123.u_rings[4].xy);
    int2 param_1 = probe.xy - first;
    int2 param_2 = int2(side);
    float2 column = (float2(first + wrapped(param_1, param_2)) + float2(0.5)) * _123.u_rings[5].w;
    float3 from = _123.u_rings[2].xyz;
    float radius = _123.u_rings[2].w;
    bool _714 = radius > 0.0;
    bool _726;
    if (_714)
    {
        _726 = distance(column, from.xy) < (radius + _123.u_rings[6].x);
    }
    else
    {
        _726 = _714;
    }
    bool near = _726;
    float3 back_light = float3(0.0);
    float3 other = float3(0.0);
    for (int i = 0; i < 16; i++)
    {
        int2 param_3 = probe.xy;
        int param_4 = probe.z;
        int param_5 = i;
        int2 q = ray_at(param_3, param_4, param_5, _123);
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
            back_light += (albedo * given(param_6, param_7, param_8, param_9, param_10, param_11, _123, u_lantern, u_lanternSmplr));
        }
        float3 got = float3(0.0);
        for (int l = 0; l < int(_123.u_air.z); l++)
        {
            float4 at = _123.u_lamps[2 * l];
            float4 colour = _123.u_lamps[(2 * l) + 1];
            float3 param_12 = hit.xyz;
            float3 param_13 = n;
            float3 param_14 = at.xyz;
            float param_15 = at.w;
            int param_16 = l + 1;
            float param_17 = colour.w;
            got += (colour.xyz * given(param_12, param_13, param_14, param_15, param_16, param_17, _123, u_lantern, u_lanternSmplr));
        }
        float facing = fast::max(dot(n, fast::normalize(_123.u_toward.xyz)), 0.0);
        if ((_123.u_rings[7].w > 0.5) && (facing > 0.0))
        {
            float3 param_18 = hit.xyz;
            got += ((_123.u_rings[7].xyz * facing) * sunned(param_18, _123, u_moon, u_moonSmplr));
        }
        other += (albedo * got);
    }
    int2 param_19 = probe.xy;
    int param_20 = probe.z;
    int param_21 = 0;
    float open = u_hits.read(uint2((ray_at(param_19, param_20, param_21, _123) + int2(1, 0))), 0).w;
    float4 now = float4(((back_light * _123.u_rings[3].xyz) + other) / float3(16.0), open);
    int2 param_22 = probe.xy;
    int param_23 = probe.z;
    int param_24 = 2;
    float stamp = u_hits.read(uint2((ray_at(param_22, param_23, param_24, _123) + int2(1, 0))), 0).w;
    float ease = _123.u_rings[4].z;
    bool _930 = ease < 1.0;
    bool _937;
    if (_930)
    {
        _937 = stamp != _123.u_rings[4].w;
    }
    else
    {
        _937 = _930;
    }
    float4 _938;
    if (_937)
    {
        _938 = mix(u_previous.read(uint2(int2(gl_FragCoord.xy)), 0), now, float4(ease));
    }
    else
    {
        _938 = now;
    }
    out.frag = _938;
    return out;
}

//@ relit_out.vert 4b52cb10f31fb796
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
    float4 u_shade;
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

//@ relit_out.frag 162b3daf1f75116c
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
    float4 u_shade;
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
        float4 _209 = light;
        float3 _211 = _209.xyz + u_shine.read(uint2(at), 0).xyz;
        light.x = _211.x;
        light.y = _211.y;
        light.z = _211.z;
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
    int3 _244 = standing(param, gl_FragCoord, _109);
    int2 origin = param;
    int3 probe = _244;
    int side = int(_109.u_rings[5].x);
    int2 param_1 = int2(gl_FragCoord.xy);
    float4 light = lit(param_1, _109, u_previous, u_previousSmplr, u_shine, u_shineSmplr);
    int2 param_2 = probe.xy;
    int param_3 = probe.z;
    if (buried(param_2, param_3, _109, u_hits, u_hitsSmplr))
    {
        float4 sum = float4(0.0);
        float clear = 0.0;
        int2 _282;
        for (int i = 0; i < 4; i++)
        {
            if (i < 2)
            {
                _282 = int2((i * 2) - 1, 0);
            }
            else
            {
                _282 = int2(0, (i * 2) - 5);
            }
            int2 _step = _282;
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

