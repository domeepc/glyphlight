//@ solid.vert 921d1cf58655b65d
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

//@ solid.frag f678509e07acd444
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
    float4 u_span;
};

constant spvUnsafeArray<int, 16> _368 = spvUnsafeArray<int, 16>({ 0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5 });
constant spvUnsafeArray<float4, 5> _1660 = spvUnsafeArray<float4, 5>({ float4(0.939999997615814208984375, 0.3400000035762786865234375, 0.89999997615814208984375, 0.699999988079071044921875), float4(0.2599999904632568359375, 0.9700000286102294921875, 2.2999999523162841796875, 1.2999999523162841796875), float4(-0.769999980926513671875, 0.63999998569488525390625, 3.400000095367431640625, 1.60000002384185791015625), float4(0.63999998569488525390625, -0.769999980926513671875, 4.599999904632568359375, 2.099999904632568359375), float4(-0.17000000178813934326171875, -0.980000019073486328125, 6.099999904632568359375, 2.400000095367431640625) });
constant spvUnsafeArray<float, 5> _1668 = spvUnsafeArray<float, 5>({ 0.0500000007450580596923828125, 0.064999997615814208984375, 0.054999999701976776123046875, 0.04500000178813934326171875, 0.02999999932944774627685546875 });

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
int2 moon_size(constant Uniforms& _436, texture2d<float> u_moon, sampler u_moonSmplr)
{
    return int2(u_moon.get_width(), u_moon.get_height()) / int2(1, (_436.u_snow.z > 0.5) ? 2 : 1);
}

static inline __attribute__((always_inline))
int2 held(thread const int2& from, constant Uniforms& _436, texture2d<float> u_moon, sampler u_moonSmplr)
{
    return (from + int2(_436.u_window.zw)) % moon_size(_436, u_moon, u_moonSmplr);
}

static inline __attribute__((always_inline))
float damp(thread const float2& p, constant Uniforms& _436, texture2d<float> u_moon, sampler u_moonSmplr)
{
    int2 at = int2(floor(p / float2(0.125))) - int2(_436.u_window.xy);
    bool _1743 = any(at < int2(0));
    bool _1751;
    if (!_1743)
    {
        _1751 = any(at >= moon_size(_436, u_moon, u_moonSmplr));
    }
    else
    {
        _1751 = _1743;
    }
    if (_1751)
    {
        return 0.0;
    }
    int2 param = at;
    return u_moon.read(uint2(held(param, _436, u_moon, u_moonSmplr)), 0).w;
}

static inline __attribute__((always_inline))
float bayer(thread const float2& at)
{
    int2 p = int2(mod(at, float2(4.0)));
    int i = p.x + (p.y * 4);
    return (float(_368[i]) + 0.5) / 16.0;
}

static inline __attribute__((always_inline))
float2 unturned(thread const float2& v, constant Uniforms& _436)
{
    return float2((v.x * _436.u_turn.x) + (v.y * _436.u_turn.y), (v.y * _436.u_turn.x) - (v.x * _436.u_turn.y));
}

static inline __attribute__((always_inline))
float3 iso(thread const float3& p, constant Uniforms& _436)
{
    float2 param = p.xy;
    float2 q = unturned(param, _436);
    float right = (q.x - q.y) * 0.707106769084930419921875;
    float away = (q.x + q.y) * 0.707106769084930419921875;
    float depth = ((((away * 0.865999996662139892578125) - (p.z * 0.5)) - _436.u_mood.w) / 40.0) * _436.u_tall.z;
    return float3(float2(right, (away * 0.5) + (p.z * 0.865999996662139892578125)) * _436.u_player.w, depth);
}

static inline __attribute__((always_inline))
float opened(thread const float3& p, constant Uniforms& _436)
{
    float within = 1.0 - smoothstep(_436.u_hole.z - fast::min(2.5, _436.u_hole.z * 0.4000000059604644775390625), _436.u_hole.z, length(p.xy - _436.u_hole.xy));
    return (_436.u_air.x * within) * smoothstep(_436.u_hole.w, _436.u_hole.w + 1.0, p.z);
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
    float _397 = hash(param);
    float2 param_1 = i + float2(1.0, 0.0);
    float _404 = hash(param_1);
    float2 param_2 = i + float2(0.0, 1.0);
    float _412 = hash(param_2);
    float2 param_3 = i + float2(1.0);
    float _417 = hash(param_3);
    return mix(mix(_397, _404, f.x), mix(_412, _417, f.x), f.y);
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
bool splashes(thread const float2& p, constant Uniforms& _436)
{
    bool _1803 = _436.u_open.w > 0.4000000059604644775390625;
    bool _1813;
    if (_1803)
    {
        float2 param = p;
        float param_1 = _436.u_open.w;
        _1813 = puddles(param, param_1) > 0.20000000298023223876953125;
    }
    else
    {
        _1813 = _1803;
    }
    return _1813;
}

static inline __attribute__((always_inline))
float3 rings(thread const float2& p, constant Uniforms& _436)
{
    float3 sum = float3(0.0);
    for (int i = 0; i < int(_436.u_snow.w); i++)
    {
        float4 r = _436.u_rings[i];
        float2 off = p - r.xy;
        float d = length(off);
        float behind = (r.z * 1.5) - d;
        bool _1852 = (behind < 0.0) || (behind > 1.60000002384185791015625);
        bool _1867;
        if (!_1852)
        {
            bool _1858 = r.w < 0.0;
            bool _1866;
            if (_1858)
            {
                float2 param = r.xy;
                _1866 = !splashes(param, _436);
            }
            else
            {
                _1866 = _1858;
            }
            _1867 = _1866;
        }
        else
        {
            _1867 = _1852;
        }
        if (_1867)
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
        float4 w = _1660[i];
        float2 param = (p * 0.449999988079071044921875) + float2(float(i) * 7.30000019073486328125);
        float bend = 1.60000002384185791015625 * _noise(param);
        slope += ((w.xy * _1668[i]) * cos((((dot(w.xy, p) * w.z) - (w.w * t)) + bend) + (float(i) * 1.89999997615814208984375)));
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
float tree_at(thread const int2& p, constant Uniforms& _436, texture2d<float> u_moon, sampler u_moonSmplr)
{
    int2 param = clamp(p - int2(_436.u_window.xy), int2(0), moon_size(_436, u_moon, u_moonSmplr) - int2(1));
    return u_moon.read(uint2(held(param, _436, u_moon, u_moonSmplr)), 0).z;
}

static inline __attribute__((always_inline))
float mirrored(thread const float2& q, constant Uniforms& _436, texture2d<float> u_moon, sampler u_moonSmplr)
{
    float2 at = (q / float2(0.125)) - float2(0.5);
    int2 i = int2(floor(at));
    float2 f = at - floor(at);
    int2 param = i;
    int2 param_1 = i + int2(1, 0);
    int2 param_2 = i + int2(0, 1);
    int2 param_3 = i + int2(1);
    return mix(mix(tree_at(param, _436, u_moon, u_moonSmplr), tree_at(param_1, _436, u_moon, u_moonSmplr), f.x), mix(tree_at(param_2, _436, u_moon, u_moonSmplr), tree_at(param_3, _436, u_moon, u_moonSmplr), f.x), f.y);
}

static inline __attribute__((always_inline))
float4 probe(thread const int3& at, texture2d<float> u_probes, sampler u_probesSmplr)
{
    int2 xy = int2(mod(float2(at.xy), float2(48.0)));
    float4 t = u_probes.read(uint2(int2(xy.x + (48 * clamp(at.z, 0, 5)), xy.y)), 0);
    return float4(t.xyz * t.xyz, t.w);
}

static inline __attribute__((always_inline))
float4 fine_probes(thread const float3& p, constant Uniforms& _436, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float3 at = ((p - float3(0.0, 0.0, _436.u_shade.z)) / float3(0.5, 0.5, 0.60000002384185791015625)) - float3(0.5);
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
float4 deep_probes(thread const float3& p, constant Uniforms& _436, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float3 at = ((p - float3(0.0, 0.0, _436.u_shade.w)) / float3(2.0)) - float3(0.5);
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
float4 probes(thread const float3& p, thread const float3& n, constant Uniforms& _436, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float inside = 1.0 - smoothstep(10.0, 11.5, length(p.xy - _436.u_fx.zw));
    float4 none = float4(0.0, 0.0, 0.0, 1.0);
    if (_436.u_tall.w < 0.5)
    {
        float4 _2223;
        if (inside <= 0.0)
        {
            _2223 = none;
        }
        else
        {
            float3 param = p;
            _2223 = mix(none, fine_probes(param, _436, u_probes, u_probesSmplr), float4(inside));
        }
        return _2223;
    }
    inside *= (1.0 - smoothstep(2.5, 3.2999999523162841796875, p.z - _436.u_shade.z));
    float2 off = abs(p.xy - _436.u_fx.zw);
    float edge = 1.0 - smoothstep(26.0, 30.0, fast::max(off.x, off.y));
    float4 _2272;
    if ((inside < 1.0) && (edge > 0.0))
    {
        float3 param_1 = p + (n * 0.699999988079071044921875);
        _2272 = mix(none, deep_probes(param_1, _436, u_probes, u_probesSmplr), float4(edge));
    }
    else
    {
        _2272 = none;
    }
    float4 far = _2272;
    float4 _2290;
    if (inside > 0.0)
    {
        float3 param_2 = p;
        _2290 = mix(far, fine_probes(param_2, _436, u_probes, u_probesSmplr), float4(inside));
    }
    else
    {
        _2290 = far;
    }
    return _2290;
}

static inline __attribute__((always_inline))
float open_sky(thread const float3& p, thread const float3& n, constant Uniforms& _436, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float3 param = p + (n * 0.300000011920928955078125);
    float3 param_1 = n;
    return smoothstep(0.300000011920928955078125, 0.699999988079071044921875, probes(param, param_1, _436, u_probes, u_probesSmplr).w);
}

static inline __attribute__((always_inline))
float2 turned(thread const float2& v, constant Uniforms& _436)
{
    return float2((v.x * _436.u_turn.x) - (v.y * _436.u_turn.y), (v.x * _436.u_turn.y) + (v.y * _436.u_turn.x));
}

static inline __attribute__((always_inline))
float2 map_size(constant Uniforms& _436)
{
    return float2(256.0, 64.0) * ((_436.u_shade.x > 0.5) ? 2.0 : 1.0);
}

static inline __attribute__((always_inline))
float2 toward_at(thread const float3& dir, constant Uniforms& _436)
{
    return (float2(precise::atan2(dir.y, dir.x) / 6.283185482025146484375, 0.5 + ((0.5 * sign(dir.z)) * sqrt(abs(dir.z)))) * map_size(_436)) - float2(0.5);
}

static inline __attribute__((always_inline))
int2 block(thread const int& map, constant Uniforms& _436, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    int across = int2(u_lantern.get_width(), u_lantern.get_height()).x / 512;
    return int2((map % across) * 512, int(_436.u_air.z) + ((map / across) * 288));
}

static inline __attribute__((always_inline))
float4 map_at(thread const float2& at, thread const int& map, thread const int& panes, constant Uniforms& _436, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float2 size = map_size(_436);
    int2 p = int2(int(mod(at.x, size.x)), int(fast::clamp(at.y, 0.0, size.y - 1.0)));
    int param = map;
    return u_lantern.read(uint2(((block(param, _436, u_lantern, u_lanternSmplr) + p) + int2(0, panes * 128))), 0);
}

static inline __attribute__((always_inline))
float sixteen(thread const float2& rg)
{
    return ((rg.x * 65280.0) + (rg.y * 255.0)) / 65535.0;
}

static inline __attribute__((always_inline))
float2 held_at(thread const float2& at, thread const int& map, thread const float& far, constant Uniforms& _436, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float2 param = at;
    int param_1 = map;
    int param_2 = 0;
    float4 t = map_at(param, param_1, param_2, _436, u_lantern, u_lanternSmplr);
    float2 param_3 = t.xy;
    float2 param_4 = t.zw;
    return float2(sixteen(param_3), sixteen(param_4)) * far;
}

static inline __attribute__((always_inline))
float past(thread const float2& at, thread const float& d, thread const int& map, thread const float& far, constant Uniforms& _436, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float2 param = at;
    int param_1 = map;
    float param_2 = far;
    float b = held_at(param, param_1, param_2, _436, u_lantern, u_lanternSmplr).x;
    return 1.0 - smoothstep(b + 0.0500000007450580596923828125, b + 0.300000011920928955078125, d);
}

static inline __attribute__((always_inline))
float3 glints(thread const float3& p, thread const float3& n, thread const float3& view, thread const float& sharp, constant Uniforms& _436, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float3 sum = float3(0.0);
    for (int i = 0; i < 6; i++)
    {
        float4 at = _436.u_lamps[2 * i];
        float4 colour = _436.u_lamps[(2 * i) + 1];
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
            float2 param_1 = toward_at(param, _436);
            float param_2 = d;
            int param_3 = i + 1;
            float param_4 = colour.w;
            sum += ((colour.xyz * shine) * past(param_1, param_2, param_3, param_4, _436, u_lantern, u_lanternSmplr));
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
float unshut(thread const float3& p, thread const float3& n, constant Uniforms& _436, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float low = _436.u_shade.y;
    float top = low + 6.0;
    float inside = (1.0 - smoothstep(10.0, 11.5, length(p.xy - _436.u_fx.zw))) * (1.0 - smoothstep(top - 1.5, top - 0.5, p.z));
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
float2 slanted(thread const float3& p, constant Uniforms& _436)
{
    return p.xy - ((_436.u_toward.xy / float2(_436.u_toward.z)) * (p.z - _436.u_span.y));
}

static inline __attribute__((always_inline))
int asked(thread const int& of, constant Uniforms& _436)
{
    int _2341;
    if (_436.u_grid.z > 0.5)
    {
        _2341 = of / 2;
    }
    else
    {
        _2341 = of;
    }
    return _2341;
}

static inline __attribute__((always_inline))
float2 point_in(thread const int& i, thread const float& far)
{
    float turn = float(i) * 2.399962902069091796875;
    return float2(cos(turn), sin(turn)) * far;
}

static inline __attribute__((always_inline))
float4 cast_at(thread const int2& at, constant Uniforms& _436, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float3 param = float3(_436.u_fx.zw, _436.u_span.w);
    float2 middle = slanted(param, _436);
    if (any(abs(float2(at) - (middle / float2(0.0625))) > float2(254.0)))
    {
        return float4(0.0);
    }
    return u_lantern.read(uint2(int2(mod(float2(at), float2(512.0)))), 0);
}

static inline __attribute__((always_inline))
float low_at(thread const int2& at, thread const bool& figures, constant Uniforms& _436, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_moon, sampler u_moonSmplr)
{
    if (figures)
    {
        int2 param = at;
        float2 param_1 = cast_at(param, _436, u_lantern, u_lanternSmplr).xy;
        return (sixteen(param_1) * _436.u_tall.x) + _436.u_span.x;
    }
    int2 i = at - int2(_436.u_window.xy);
    bool _2390 = any(i < int2(0));
    bool _2398;
    if (!_2390)
    {
        _2398 = any(i >= moon_size(_436, u_moon, u_moonSmplr));
    }
    else
    {
        _2398 = _2390;
    }
    if (_2398)
    {
        return _436.u_span.x;
    }
    int2 param_2 = i;
    float2 param_3 = u_moon.read(uint2(held(param_2, _436, u_moon, u_moonSmplr)), 0).xy;
    return (sixteen(param_3) * _436.u_tall.x) + _436.u_span.x;
}

static inline __attribute__((always_inline))
float over(thread const int2& at, thread const float2& g, thread const float& z, thread const float2& tilt, thread const bool& figures, constant Uniforms& _436, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_moon, sampler u_moonSmplr)
{
    float2 off = ((float2(at) + float2(0.5)) * (figures ? 0.0625 : 0.125)) - g;
    int2 param = at;
    bool param_1 = figures;
    return (low_at(param, param_1, _436, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr) - z) - fast::clamp(dot(tilt, off), -1.0, 1.0);
}

static inline __attribute__((always_inline))
float sun_part(thread const float2& g, thread const float& z, thread const float2& tilt, thread const bool& figures, constant Uniforms& _436, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_moon, sampler u_moonSmplr)
{
    float texel = figures ? 0.0625 : 0.125;
    float sum = 0.0;
    float count = 0.0;
    int param = 12;
    int looks = asked(param, _436);
    int param_1 = 8;
    int taps = asked(param_1, _436);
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
        float gap = over(param_4, param_5, param_6, param_7, param_8, _436, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr);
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
    float wide = fast::clamp(((sum / count) / _436.u_toward.z) * 0.0599999986588954925537109375, texel, 1.10000002384185791015625);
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
        float4 gaps = float4(over(param_11, param_12, param_13, param_14, param_15, _436, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr), over(param_16, param_17, param_18, param_19, param_20, _436, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr), over(param_21, param_22, param_23, param_24, param_25, _436, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr), over(param_26, param_27, param_28, param_29, param_30, _436, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr));
        float4 clear = float4(1.0) - smoothstep(float4(0.039999999105930328369140625), float4(0.100000001490116119384765625), gaps);
        seen += mix(mix(clear.x, clear.y, f.x), mix(clear.z, clear.w, f.x), f.y);
    }
    return seen / float(taps);
}

static inline __attribute__((always_inline))
float past_smoke(thread const float4& texel, thread const float& z, constant Uniforms& _436)
{
    float high = (texel.w * _436.u_tall.x) + _436.u_span.x;
    return 1.0 - (texel.z * smoothstep(0.300000011920928955078125, -0.300000011920928955078125, z - high));
}

static inline __attribute__((always_inline))
float sun_seen(thread float3& p, thread const float3& n, constant Uniforms& _436, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_moon, sampler u_moonSmplr)
{
    p += (n * 0.039999999105930328369140625);
    float2 slant = _436.u_toward.xy / float2(_436.u_toward.z);
    float3 param = p;
    float2 g = slanted(param, _436);
    float2 tilt = (-n.xy) / float2(fast::max(dot(n, float3(slant, 1.0)), 0.1500000059604644775390625));
    float2 param_1 = g;
    float param_2 = p.z;
    float2 param_3 = tilt;
    bool param_4 = false;
    float2 param_5 = g;
    float param_6 = p.z;
    float2 param_7 = tilt;
    bool param_8 = true;
    float seen = fast::min(sun_part(param_1, param_2, param_3, param_4, _436, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr), sun_part(param_5, param_6, param_7, param_8, _436, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr));
    int2 param_9 = int2(floor(g / float2(0.0625)));
    float4 param_10 = cast_at(param_9, _436, u_lantern, u_lanternSmplr);
    float param_11 = p.z;
    return seen * past_smoke(param_10, param_11, _436);
}

static inline __attribute__((always_inline))
float under_moon(thread const int2& at, thread const float& z, constant Uniforms& _436, texture2d<float> u_moon, sampler u_moonSmplr)
{
    int2 param = at;
    float2 param_1 = u_moon.read(uint2(held(param, _436, u_moon, u_moonSmplr)), 0).xy;
    float low = (sixteen(param_1) * _436.u_tall.x) + _436.u_span.x;
    return smoothstep(-0.300000011920928955078125, -0.0599999986588954925537109375, z - low);
}

static inline __attribute__((always_inline))
float world_seen(thread const float3& p, constant Uniforms& _436, texture2d<float> u_moon, sampler u_moonSmplr)
{
    float3 param = p;
    float2 at = (slanted(param, _436) / float2(0.125)) - float2(0.5);
    int2 i = int2(floor(at)) - int2(_436.u_window.xy);
    bool _1279 = any(i < int2(0));
    bool _1289;
    if (!_1279)
    {
        _1289 = any((i + int2(1)) >= moon_size(_436, u_moon, u_moonSmplr));
    }
    else
    {
        _1289 = _1279;
    }
    if (_1289)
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
    return mix(mix(under_moon(param_1, param_2, _436, u_moon, u_moonSmplr), under_moon(param_3, param_4, _436, u_moon, u_moonSmplr), f.x), mix(under_moon(param_5, param_6, _436, u_moon, u_moonSmplr), under_moon(param_7, param_8, _436, u_moon, u_moonSmplr), f.x), f.y);
}

static inline __attribute__((always_inline))
float moon_seen(thread const float3& p, constant Uniforms& _436, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_moon, sampler u_moonSmplr)
{
    float3 param = p;
    float seen = world_seen(param, _436, u_moon, u_moonSmplr);
    if ((_436.u_shade.x < 0.5) || (seen <= 0.0))
    {
        return seen;
    }
    float3 param_1 = p;
    int2 param_2 = int2(floor(slanted(param_1, _436) / float2(0.0625)));
    float4 t = cast_at(param_2, _436, u_lantern, u_lanternSmplr);
    float2 param_3 = t.xy;
    float4 param_4 = t;
    float param_5 = p.z;
    return (seen * smoothstep(-0.20000000298023223876953125, -0.0500000007450580596923828125, (p.z - (sixteen(param_3) * _436.u_tall.x)) - _436.u_span.x)) * past_smoke(param_4, param_5, _436);
}

static inline __attribute__((always_inline))
float cloud(thread const float2& p, constant Uniforms& _436)
{
    float2 q = (p - (float2(0.3499999940395355224609375, 0.20000000298023223876953125) * _436.u_mood.x)) - (_436.u_wind.zw * 0.60000002384185791015625);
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
float4 past_pane(thread const int2& at, thread const float& z, constant Uniforms& _436, texture2d<float> u_moon, sampler u_moonSmplr)
{
    int2 param = at;
    float4 t = u_moon.read(uint2((held(param, _436, u_moon, u_moonSmplr) + int2(0, moon_size(_436, u_moon, u_moonSmplr).y))), 0);
    float2 param_1 = t.xy;
    float pane = (sixteen(param_1) * _436.u_tall.x) + _436.u_span.x;
    float below = 1.0 - smoothstep(-0.300000011920928955078125, -0.0599999986588954925537109375, z - pane);
    float2 param_2 = t.zw;
    return float4(mix(float3(1.0), dye(param_2), float3(below)), below);
}

static inline __attribute__((always_inline))
float4 moon_stained(thread const float3& p, constant Uniforms& _436, texture2d<float> u_moon, sampler u_moonSmplr)
{
    if (_436.u_snow.z < 0.5)
    {
        return float4(1.0, 1.0, 1.0, 0.0);
    }
    float3 param = p;
    float2 at = (slanted(param, _436) / float2(0.125)) - float2(0.5);
    int2 i = int2(floor(at)) - int2(_436.u_window.xy);
    bool _1515 = any(i < int2(0));
    bool _1525;
    if (!_1515)
    {
        _1525 = any((i + int2(1)) >= moon_size(_436, u_moon, u_moonSmplr));
    }
    else
    {
        _1525 = _1515;
    }
    if (_1525)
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
    return mix(mix(past_pane(param_1, param_2, _436, u_moon, u_moonSmplr), past_pane(param_3, param_4, _436, u_moon, u_moonSmplr), float4(f.x)), mix(past_pane(param_5, param_6, _436, u_moon, u_moonSmplr), past_pane(param_7, param_8, _436, u_moon, u_moonSmplr), float4(f.x)), float4(f.y));
}

static inline __attribute__((always_inline))
float3 way_of(thread const float2& at, constant Uniforms& _436)
{
    float2 s = (at + float2(0.5)) / map_size(_436);
    float y = (s.y * 2.0) - 1.0;
    float z = y * abs(y);
    float turn = s.x * 6.283185482025146484375;
    return float3(float2(cos(turn), sin(turn)) * sqrt(fast::max(1.0 - (z * z), 0.0)), z);
}

static inline __attribute__((always_inline))
float behind(thread const float2& at, thread const float3& dir, thread const float& d, thread const float3& n, thread const int& map, thread const float& far, constant Uniforms& _436, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float faces = dot(n, dir);
    float2 param = at;
    float there = dot(n, way_of(param, _436));
    float _2770;
    if ((faces < (-0.02999999932944774627685546875)) && (there < (-0.00999999977648258209228515625)))
    {
        _2770 = fast::clamp((d * faces) / there, d * 0.60000002384185791015625, d * 1.7000000476837158203125);
    }
    else
    {
        _2770 = d;
    }
    float to = _2770;
    float2 param_1 = at;
    int param_2 = map;
    float param_3 = far;
    return to - held_at(param_1, param_2, param_3, _436, u_lantern, u_lanternSmplr).x;
}

static inline __attribute__((always_inline))
float lamp_soft(thread const float3& dir, thread const float& d, thread const float3& n, thread const int& map, thread const float& far, constant Uniforms& _436, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float3 param = dir;
    float2 param_1 = floor(toward_at(param, _436) + float2(0.5));
    int param_2 = map;
    float param_3 = far;
    float2 here = held_at(param_1, param_2, param_3, _436, u_lantern, u_lanternSmplr);
    bool _2816 = here.y < (far * 0.999000012874603271484375);
    bool _2824;
    if (_2816)
    {
        _2824 = d > (here.y + 0.0500000007450580596923828125);
    }
    else
    {
        _2824 = _2816;
    }
    float through = _2824 ? 0.4000000059604644775390625 : 1.0;
    float3 param_4 = dir;
    float2 at = (((toward_at(param_4, _436) + float2(0.5)) / map_size(_436)) * float2(64.0, 32.0)) - float2(0.5);
    float2 f = fract(at);
    for (int i = 0; i < 4; i++)
    {
        float2 c = float2(float(i & 1), float(i >> 1));
        float2 p = floor(at) + c;
        float2 w = mix(float2(1.0) - f, f, c);
        int2 q = int2(int(mod(p.x, 64.0)), int(fast::clamp(p.y, 0.0, 31.0)));
        int param_5 = map;
        float2 smoke = u_lantern.read(uint2(((block(param_5, _436, u_lantern, u_lanternSmplr) + q) + int2(0, 256))), 0).xy;
        through -= ((((through * w.x) * w.y) * smoke.x) * smoothstep(-0.300000011920928955078125, 0.300000011920928955078125, d - (smoke.y * far)));
    }
    float3 _2918;
    if (abs(dir.z) < 0.89999997615814208984375)
    {
        _2918 = cross(dir, float3(0.0, 0.0, 1.0));
    }
    else
    {
        _2918 = cross(dir, float3(1.0, 0.0, 0.0));
    }
    float3 u = fast::normalize(_2918);
    float3 v = cross(dir, u);
    float sum = 0.0;
    float count = 0.0;
    int param_6 = 12;
    int looks = asked(param_6, _436);
    int param_7 = 8;
    int taps = asked(param_7, _436);
    for (int i_1 = 0; i_1 < looks; i_1++)
    {
        int param_8 = i_1;
        float param_9 = (0.300000011920928955078125 * float(i_1)) / float(looks);
        float2 off = point_in(param_8, param_9);
        float3 param_10 = fast::normalize((dir + (u * off.x)) + (v * off.y));
        float2 at_1 = floor(toward_at(param_10, _436) + float2(0.5));
        float2 param_11 = at_1;
        float3 param_12 = dir;
        float param_13 = d;
        float3 param_14 = n;
        int param_15 = map;
        float param_16 = far;
        float gap = behind(param_11, param_12, param_13, param_14, param_15, param_16, _436, u_lantern, u_lanternSmplr);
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
    float wide = fast::clamp(0.1500000059604644775390625 * ((1.0 / b) - (1.0 / d)), 6.283185482025146484375 / map_size(_436).x, 0.300000011920928955078125);
    float seen = 0.0;
    for (int i_2 = 0; i_2 < taps; i_2++)
    {
        int param_17 = i_2;
        float param_18 = wide * sqrt((float(i_2) + 0.5) / float(taps));
        float2 off_1 = point_in(param_17, param_18);
        float3 param_19 = fast::normalize((dir + (u * off_1.x)) + (v * off_1.y));
        float2 at_2 = toward_at(param_19, _436);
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
        float4 gaps = float4(behind(param_20, param_21, param_22, param_23, param_24, param_25, _436, u_lantern, u_lanternSmplr), behind(param_26, param_27, param_28, param_29, param_30, param_31, _436, u_lantern, u_lanternSmplr), behind(param_32, param_33, param_34, param_35, param_36, param_37, _436, u_lantern, u_lanternSmplr), behind(param_38, param_39, param_40, param_41, param_42, param_43, _436, u_lantern, u_lanternSmplr));
        float4 clear = float4(1.0) - smoothstep(float4(0.0199999995529651641845703125), float4(0.100000001490116119384765625), gaps);
        seen += mix(mix(clear.x, clear.y, f_1.x), mix(clear.z, clear.w, f_1.x), f_1.y);
    }
    return (seen / float(taps)) * through;
}

static inline __attribute__((always_inline))
float map_seen(thread const float3& dir, thread const float& d, thread const int& map, thread const float& far, constant Uniforms& _436, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float3 param = dir;
    float2 at = toward_at(param, _436);
    float2 mid = floor(at + float2(0.5));
    float2 param_1 = mid;
    int param_2 = map;
    float param_3 = far;
    float2 here = held_at(param_1, param_2, param_3, _436, u_lantern, u_lanternSmplr);
    bool _733 = here.y < (far * 0.999000012874603271484375);
    bool _741;
    if (_733)
    {
        _741 = d > (here.y + 0.0500000007450580596923828125);
    }
    else
    {
        _741 = _733;
    }
    float through = _741 ? 0.4000000059604644775390625 : 1.0;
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
    float b = fast::min(here.x, fast::min(fast::min(held_at(param_4, param_5, param_6, _436, u_lantern, u_lanternSmplr).x, held_at(param_7, param_8, param_9, _436, u_lantern, u_lanternSmplr).x), fast::min(held_at(param_10, param_11, param_12, _436, u_lantern, u_lanternSmplr).x, held_at(param_13, param_14, param_15, _436, u_lantern, u_lanternSmplr).x)));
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
            seen += mix(mix(past(param_16, param_17, param_18, param_19, _436, u_lantern, u_lanternSmplr), past(param_20, param_21, param_22, param_23, _436, u_lantern, u_lanternSmplr), f.x), mix(past(param_24, param_25, param_26, param_27, _436, u_lantern, u_lanternSmplr), past(param_28, param_29, param_30, param_31, _436, u_lantern, u_lanternSmplr), f.x), f.y);
        }
    }
    return (seen / 9.0) * through;
}

static inline __attribute__((always_inline))
float lamp_seen(thread const float3& dir, thread const float& d, constant Uniforms& _436, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float3 param = dir;
    float param_1 = d;
    int param_2 = 0;
    float param_3 = 16.0;
    return map_seen(param, param_1, param_2, param_3, _436, u_lantern, u_lanternSmplr);
}

static inline __attribute__((always_inline))
float3 stained(thread const float3& dir, thread const float& d, thread const int& map, thread const float& far, constant Uniforms& _436, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    if (_436.u_snow.z < 0.5)
    {
        return float3(1.0);
    }
    float3 param = dir;
    float2 param_1 = floor(toward_at(param, _436) + float2(0.5));
    int param_2 = map;
    int param_3 = 1;
    float4 t = map_at(param_1, param_2, param_3, _436, u_lantern, u_lanternSmplr);
    float2 param_4 = t.xy;
    float pane = sixteen(param_4);
    bool _963 = pane < 0.999000012874603271484375;
    bool _972;
    if (_963)
    {
        _972 = d > ((pane * far) + 0.0500000007450580596923828125);
    }
    else
    {
        _972 = _963;
    }
    float3 _973;
    if (_972)
    {
        float2 param_5 = t.zw;
        _973 = dye(param_5);
    }
    else
    {
        _973 = float3(1.0);
    }
    return _973;
}

static inline __attribute__((always_inline))
float3 lamps(thread const float3& p, thread const float3& n, thread bool& loose, constant Uniforms& _436, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float3 sum = float3(0.0);
    float _1049;
    for (int i = 0; i < 6; i++)
    {
        float4 at = _436.u_lamps[2 * i];
        float4 colour = _436.u_lamps[(2 * i) + 1];
        float3 to = at.xyz - p;
        float d = length(to);
        if (d >= at.w)
        {
            continue;
        }
        float3 toward = to / float3(fast::max(d, 0.001000000047497451305389404296875));
        float square = fast::max(dot(n, toward), 0.0);
        if ((_436.u_shade.x > 0.5) && (!loose))
        {
            float3 param = -toward;
            float param_1 = d;
            float3 param_2 = n;
            int param_3 = i + 1;
            float param_4 = colour.w;
            _1049 = lamp_soft(param, param_1, param_2, param_3, param_4, _436, u_lantern, u_lanternSmplr);
        }
        else
        {
            float3 param_5 = -toward;
            float param_6 = d - (0.20000000298023223876953125 * (1.0 - square));
            int param_7 = i + 1;
            float param_8 = colour.w;
            _1049 = map_seen(param_5, param_6, param_7, param_8, _436, u_lantern, u_lanternSmplr);
        }
        float seen = _1049;
        float3 param_9 = -toward;
        float param_10 = d;
        int param_11 = i + 1;
        float param_12 = colour.w;
        sum += ((((colour.xyz * powr(1.0 - (d / at.w), 1.7000000476837158203125)) * seen) * (0.3400000035762786865234375 + (0.660000026226043701171875 * square))) * stained(param_9, param_10, param_11, param_12, _436, u_lantern, u_lanternSmplr));
    }
    return sum;
}

static inline __attribute__((always_inline))
float3 lit(thread const float3& p, thread const float3& n, thread const float3& albedo, thread bool& loose, constant Uniforms& _436, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_moon, sampler u_moonSmplr, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float3 param = p + (n * 0.300000011920928955078125);
    float3 param_1 = n;
    float4 around = probes(param, param_1, _436, u_probes, u_probesSmplr);
    if (_436.u_shade.x > 0.5)
    {
        float3 param_2 = p;
        float3 param_3 = n;
        around *= unshut(param_2, param_3, _436, u_lantern, u_lanternSmplr);
    }
    float facing = fast::max(dot(n, _436.u_toward.xyz), 0.0);
    float _3396;
    if (facing > 0.0)
    {
        float _3405;
        if ((_436.u_shade.x > 0.5) && (!loose))
        {
            float3 param_4 = p;
            float3 param_5 = n;
            float _3412 = sun_seen(param_4, param_5, _436, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr);
            _3405 = _3412;
        }
        else
        {
            float3 param_6 = p;
            _3405 = moon_seen(param_6, _436, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr);
        }
        _3396 = _3405 * facing;
    }
    else
    {
        _3396 = 0.0;
    }
    float direct = _3396;
    if (_436.u_toward.w > 0.0)
    {
        float2 param_7 = p.xy;
        direct *= (1.0 - (_436.u_toward.w * cloud(param_7, _436)));
    }
    float3 param_8 = p;
    float3 moon = ((float3(0.300000011920928955078125, 0.4199999868869781494140625, 0.7200000286102294921875) * _436.u_mood.y) * ((_436.u_open.xyz * (0.4000000059604644775390625 * around.w)) + ((_436.u_direct.xyz * (0.60000002384185791015625 * direct)) * moon_stained(param_8, _436, u_moon, u_moonSmplr).xyz))) * _436.u_sky.xyz;
    float3 to = _436.u_light.xyz - p;
    float d = length(to);
    float reach = fast::max(1.0 - (d / fast::max(_436.u_light.w, 0.001000000047497451305389404296875)), 0.0);
    float3 lamp = float3(0.0);
    if (reach > 0.0)
    {
        float3 toward = to / float3(fast::max(d, 0.001000000047497451305389404296875));
        float square = fast::max(dot(n, toward), 0.0);
        float _3506;
        if ((_436.u_shade.x > 0.5) && (!loose))
        {
            float3 param_9 = -toward;
            float param_10 = d;
            float3 param_11 = n;
            int param_12 = 0;
            float param_13 = 16.0;
            _3506 = lamp_soft(param_9, param_10, param_11, param_12, param_13, _436, u_lantern, u_lanternSmplr);
        }
        else
        {
            float3 param_14 = -toward;
            float param_15 = d - (0.20000000298023223876953125 * (1.0 - square));
            _3506 = lamp_seen(param_14, param_15, _436, u_lantern, u_lanternSmplr);
        }
        float seen = _3506;
        float3 param_16 = -toward;
        float param_17 = d;
        int param_18 = 0;
        float param_19 = 16.0;
        lamp = ((((float3(2.2999999523162841796875, 1.37999999523162841796875, 0.60000002384185791015625) * _436.u_lamp.xyz) * powr(reach, 1.7000000476837158203125)) * ((0.119999997317790985107421875 * around.w) + (0.87999999523162841796875 * seen))) * (0.3400000035762786865234375 + (0.660000026226043701171875 * square))) * stained(param_16, param_17, param_18, param_19, _436, u_lantern, u_lanternSmplr);
    }
    float3 dread = float3(0.1599999964237213134765625, 0.0, 0.0) * _436.u_mood.z;
    float3 param_20 = p;
    float3 param_21 = n;
    return albedo * ((((moon + lamp) + lamps(param_20, param_21, loose, _436, u_lantern, u_lanternSmplr)) + dread) + (around.xyz * 1.7999999523162841796875));
}

static inline __attribute__((always_inline))
float3 water(thread const float2& local, thread bool& loose, constant Uniforms& _436, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_moon, sampler u_moonSmplr, texture2d<float> u_probes, sampler u_probesSmplr, thread float3& v_pos)
{
    float t = _436.u_mood.x;
    float2 param = v_pos.xy;
    float3 ring = rings(param, _436);
    float2 param_1 = v_pos.xy;
    float param_2 = t;
    float2 slope = waves(param_1, param_2) + ring.xy;
    float2 param_3 = local;
    float2 lies = unturned(param_3, _436);
    float2 param_4 = slope;
    float2 ripple = unturned(param_4, _436);
    float2 view = float2(lies.x - lies.y, (lies.x + lies.y) * 0.5) * 0.707099974155426025390625;
    float2 param_5 = (view + (float2(0.300000011920928955078125, -0.300000011920928955078125) * ripple.x)) + (float2(-0.20000000298023223876953125, 0.4000000059604644775390625) * ripple.y);
    float moon = (1.7999999523162841796875 * moon_face(param_5)) * _436.u_direct.w;
    float2 param_6 = v_pos.xy + (slope * 2.0);
    float tree = mirrored(param_6, _436, u_moon, u_moonSmplr);
    float3 sky = ((float3(0.04500000178813934326171875, 0.085000000894069671630859375, 0.1500000059604644775390625) * (0.4000000059604644775390625 + (0.60000002384185791015625 * _436.u_mood.y))) * (1.0 + (2.0 * dot(ripple, float2(0.699999988079071044921875))))) * _436.u_sky.xyz;
    if (_436.u_tall.w > 0.5)
    {
        float3 param_7 = v_pos;
        float3 param_8 = float3(0.0, 0.0, 1.0);
        sky *= (0.07999999821186065673828125 + (0.920000016689300537109375 * open_sky(param_7, param_8, _436, u_probes, u_probesSmplr)));
    }
    float3 glow = (((float3(0.12999999523162841796875, 0.180000007152557373046875, 0.2599999904632568359375) * moon) * (0.4000000059604644775390625 + _436.u_mood.y)) * (1.0 - tree)) * _436.u_sky.xyz;
    float3 face = fast::normalize(float3(-slope, 1.0));
    float2 param_9 = float2(-0.611999988555908203125);
    float3 param_10 = v_pos;
    float3 param_11 = face;
    float3 param_12 = float3(turned(param_9, _436), 0.5);
    float param_13 = 50.0;
    float3 shone = glints(param_10, param_11, param_12, param_13, _436, u_lantern, u_lanternSmplr) * 0.119999997317790985107421875;
    float3 param_14 = v_pos;
    float3 param_15 = float3(0.0, 0.0, 1.0);
    float3 param_16 = float3(0.5);
    float3 light = lit(param_14, param_15, param_16, loose, _436, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr, u_probes, u_probesSmplr);
    return (((mix(sky, float3(0.008000000379979610443115234375, 0.01600000075995922088623046875, 0.0240000002086162567138671875), float3(tree)) + glow) + shone) + (light * 0.070000000298023223876953125)) + (((sky * 9.0) + (light * 1.2000000476837158203125)) * fast::max(ring.z, 0.0));
}

static inline __attribute__((always_inline))
float3 weathered(thread const float3& p, thread const float3& n, thread float3& albedo, thread const float& material, thread bool& loose, constant Uniforms& _436, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_moon, sampler u_moonSmplr, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float white = _436.u_snow.x;
    float wet = _436.u_open.w;
    if ((white <= 0.0) && (wet <= 0.0))
    {
        float3 param = p;
        float3 param_1 = n;
        float3 param_2 = albedo;
        return lit(param, param_1, param_2, loose, _436, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr, u_probes, u_probesSmplr);
    }
    float3 param_3 = p;
    float3 param_4 = n;
    float open = open_sky(param_3, param_4, _436, u_probes, u_probesSmplr);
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
    float3 c = lit(param_8, param_9, param_10, loose, _436, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr, u_probes, u_probesSmplr);
    float peak = fast::max(c.x, fast::max(c.y, c.z));
    float over_1 = fast::max(peak - 0.449999988079071044921875, 0.0);
    c *= mix(1.0, ((peak - over_1) + (over_1 / (1.0 + (1.60000002384185791015625 * over_1)))) / fast::max(peak, 0.001000000047497451305389404296875), snow);
    if ((wet * up) <= 0.0)
    {
        return c;
    }
    float _4163;
    if (material == 3.0)
    {
        float2 param_11 = p.xy;
        float param_12 = wet;
        _4163 = puddles(param_11, param_12);
    }
    else
    {
        _4163 = 0.0;
    }
    float puddle = _4163;
    float3 _4177;
    if (puddle > 0.0)
    {
        float2 param_13 = p.xy;
        _4177 = rings(param_13, _436) * puddle;
    }
    else
    {
        _4177 = float3(0.0);
    }
    float3 ring = _4177;
    float2 param_14 = float2(-0.611999988555908203125);
    float3 view = fast::normalize(float3(turned(param_14, _436), 0.5));
    float2 param_15 = p.xy * 6.0;
    float2 param_16 = (p.xy * 6.0) + float2(40.0);
    float3 rough = float3(_noise(param_15), _noise(param_16), 0.5) - float3(0.5);
    float3 face = fast::normalize((n + ((rough * 0.5) * (1.0 - puddle))) - float3(ring.xy, 0.0));
    float2 param_17 = (p.xy * 2.0) + (float2(0.300000011920928955078125, 0.20000000298023223876953125) * _436.u_mood.x);
    float2 param_18 = p.xy * 9.0;
    float shine = 0.02999999932944774627685546875 + (((0.0900000035762786865234375 * puddle) * _noise(param_17)) * (0.4000000059604644775390625 + (1.2000000476837158203125 * _noise(param_18))));
    float3 sheen = (((((float3(0.550000011920928955078125, 0.75, 1.10000002384185791015625) * shine) * _436.u_mood.y) * _436.u_sky.xyz) * _436.u_open.xyz) * wet) * up;
    float bright = fast::max(sheen.x, fast::max(sheen.y, sheen.z));
    c += (sheen / float3(1.0 + (bright * 7.0)));
    c += (((c * 4.0) + (((float3(0.2800000011920928955078125, 0.37999999523162841796875, 0.560000002384185791015625) * _436.u_mood.y) * _436.u_sky.xyz) * _436.u_open.xyz)) * fast::max(ring.z, 0.0));
    float3 param_19 = p;
    float3 param_20 = face;
    float3 param_21 = view;
    float param_22 = mix(12.0, 60.0, puddle);
    c += (((glints(param_19, param_20, param_21, param_22, _436, u_lantern, u_lanternSmplr) * (0.100000001490116119384765625 + (0.25 * puddle))) * wet) * up);
    float3 to = _436.u_light.xyz - p;
    float d = length(to);
    float reach = fast::max(1.0 - (d / fast::max(_436.u_light.w, 0.001000000047497451305389404296875)), 0.0);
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
        c += ((((((float3(2.2999999523162841796875, 1.37999999523162841796875, 0.60000002384185791015625) * _436.u_lamp.xyz) * glint) * lamp_seen(param_23, param_24, _436, u_lantern, u_lanternSmplr)) * wet) * up) * stained(param_25, param_26, param_27, param_28, _436, u_lantern, u_lanternSmplr));
    }
    return c;
}

static inline __attribute__((always_inline))
float bank(thread float2& p, constant Uniforms& _436)
{
    float t = _436.u_mood.x;
    p -= (_436.u_wind.zw * 0.4000000059604644775390625);
    float2 param = (p * 0.300000011920928955078125) + (float2(0.1599999964237213134765625, 0.0500000007450580596923828125) * t);
    float2 param_1 = (p * 0.949999988079071044921875) - (float2(0.0500000007450580596923828125, 0.10999999940395355224609375) * t);
    return smoothstep(0.4600000083446502685546875, 0.800000011920928955078125, (_noise(param) * 0.699999988079071044921875) + (_noise(param_1) * 0.300000011920928955078125));
}

static inline __attribute__((always_inline))
float3 mist(thread const float3& c, thread const float3& p, constant Uniforms& _436, texture2d<float> u_moon, sampler u_moonSmplr, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float t = _436.u_mood.x;
    float up = p.z - _436.u_span.w;
    float2 param = p.xy;
    float _3765 = bank(param, _436);
    float low = _3765 * (1.0 - smoothstep(0.1500000059604644775390625, 1.10000002384185791015625, up));
    float2 param_1 = ((((p.xy - (_436.u_wind.zw * 0.4000000059604644775390625)) + float2(up * 0.699999988079071044921875)) * 0.10999999940395355224609375) - (float2(0.04500000178813934326171875, 0.0199999995529651641845703125) * t)) + float2(31.0);
    float high = smoothstep(0.5, 0.89999997615814208984375, _noise(param_1)) * (1.0 - smoothstep(1.0, 3.5, up));
    float _3801;
    if (_436.u_tall.w > 0.5)
    {
        float3 param_2 = p + float3(0.0, 0.0, 0.300000011920928955078125);
        float3 param_3 = float3(0.0, 0.0, 1.0);
        _3801 = probes(param_2, param_3, _436, u_probes, u_probesSmplr).w;
    }
    else
    {
        _3801 = 1.0;
    }
    float under = _3801;
    float2 param_4 = p.xy;
    return c + ((((((float3(0.054999999701976776123046875, 0.085000000894069671630859375, 0.125) * _436.u_mood.y) * (low + (high * 0.550000011920928955078125))) * (1.0 + (1.60000002384185791015625 * damp(param_4, _436, u_moon, u_moonSmplr)))) * _436.u_sky.xyz) * _436.u_lamp.w) * under);
}

static inline __attribute__((always_inline))
float3 lamplit(thread const float3& c, thread const float3& p, constant Uniforms& _436, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_fog, sampler u_fogSmplr)
{
    if (_436.u_light.w <= 0.0)
    {
        return c;
    }
    float2 param = float2(1.22399997711181640625);
    float2 slant = turned(param, _436);
    float up = p.z - _436.u_span.w;
    float2 g = p.xy + (slant * up);
    float2 off = abs((g - _436.u_light.xy) - ((slant * 2.0) * 0.5));
    if ((fast::max(off.x, off.y) > 12.700000762939453125) || (up >= 2.0))
    {
        return c;
    }
    float4 at = u_fog.sample(u_fogSmplr, (g / float2(26.40000152587890625)), level(0.0));
    float h = (fast::max(up, 0.0) / 2.0) * 4.0;
    int i = int(h);
    float _3694;
    if (i < 3)
    {
        _3694 = at[i + 1];
    }
    else
    {
        _3694 = 0.0;
    }
    float s = mix(at[i], _3694, h - float(i));
    float3 from = p - _436.u_light.xyz;
    float d = fast::max(length(from), 0.001000000047497451305389404296875);
    float2 param_1 = g;
    float _3727 = bank(param_1, _436);
    float3 param_2 = from / float3(d);
    float param_3 = d;
    int param_4 = 0;
    float param_5 = 16.0;
    return c + (((((((float3(1.0, 0.699999988079071044921875, 0.4199999868869781494140625) * s) * s) * 1.10000002384185791015625) * (0.60000002384185791015625 + (0.800000011920928955078125 * _3727))) * _436.u_lamp.xyz) * _436.u_lamp.w) * stained(param_2, param_3, param_4, param_5, _436, u_lantern, u_lanternSmplr));
}

static inline __attribute__((always_inline))
float3 dust(thread const float3& p, constant Uniforms& _436, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_moon, sampler u_moonSmplr, texture2d<float> u_probes, sampler u_probesSmplr, thread float4& gl_FragCoord)
{
    float2 param = float2(-0.611999988555908203125);
    float3 view = fast::normalize(float3(turned(param, _436), 0.5));
    float2 param_1 = gl_FragCoord.xy + _436.u_grid.xy;
    float shift = bayer(param_1);
    int steps = (_436.u_snow.z > 0.5) ? 48 : 12;
    float far = 28.799999237060546875 / float(steps);
    float3 lit_air = float3(0.0);
    float _4491;
    for (int i = 0; i < steps; i++)
    {
        float3 q = p + ((view * (float(i) + shift)) * far);
        float thin = 1.0 - smoothstep(20.0, 32.0, q.z - _436.u_span.w);
        if (thin <= 0.0)
        {
            break;
        }
        float3 param_2 = q;
        float4 pane = moon_stained(param_2, _436, u_moon, u_moonSmplr);
        bool _4484 = _436.u_tall.w > 0.5;
        bool _4490;
        if (_4484)
        {
            _4490 = pane.w < 1.0;
        }
        else
        {
            _4490 = _4484;
        }
        if (_4490)
        {
            float3 param_3 = q;
            float3 param_4 = float3(0.0);
            _4491 = 1.0 - smoothstep(0.0500000007450580596923828125, 0.5, probes(param_3, param_4, _436, u_probes, u_probesSmplr).w);
        }
        else
        {
            _4491 = 1.0;
        }
        float under = _4491;
        under = mix(under, 6.0, pane.w);
        if (under > 0.0)
        {
            float3 param_5 = q;
            float2 param_6 = (q.xy * 0.449999988079071044921875) + (float2(0.300000011920928955078125, -0.20000000298023223876953125) * q.z);
            lit_air += (pane.xyz * (((moon_seen(param_5, _436, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr) * under) * thin) * (0.550000011920928955078125 + (0.89999997615814208984375 * _noise(param_6)))));
        }
    }
    if (_436.u_snow.z > 0.5)
    {
        lit_air *= (12.0 / float(steps));
    }
    float3 c = ((((float3(0.300000011920928955078125, 0.4199999868869781494140625, 0.7200000286102294921875) * _436.u_mood.y) * _436.u_direct.xyz) * _436.u_sky.xyz) * lit_air) * 0.0350000001490116119384765625;
    float _4623;
    for (int i_1 = 0; i_1 < 6; i_1++)
    {
        float4 at = _436.u_lamps[2 * i_1];
        float4 colour = _436.u_lamps[(2 * i_1) + 1];
        if (at.w <= 0.0)
        {
            continue;
        }
        float3 off = (p + (view * fast::max(dot(at.xyz - p, view), 0.0))) - at.xyz;
        float d = length(off);
        float glow = fast::max(1.0 - (d / (at.w * 0.449999988079071044921875)), 0.0);
        if (glow <= 0.0)
        {
            continue;
        }
        if (d < 0.300000011920928955078125)
        {
            _4623 = 1.0;
        }
        else
        {
            float3 param_7 = off / float3(d);
            float2 param_8 = toward_at(param_7, _436);
            float param_9 = d;
            int param_10 = i_1 + 1;
            float param_11 = colour.w;
            _4623 = past(param_8, param_9, param_10, param_11, _436, u_lantern, u_lanternSmplr);
        }
        float seen = _4623;
        float3 param_12 = off / float3(fast::max(d, 0.001000000047497451305389404296875));
        float param_13 = d;
        int param_14 = i_1 + 1;
        float param_15 = colour.w;
        c += (((((((colour.xyz * glow) * glow) * glow) * (0.20000000298023223876953125 + (0.800000011920928955078125 * seen))) * 0.0900000035762786865234375) * _436.u_lamp.w) * stained(param_12, param_13, param_14, param_15, _436, u_lantern, u_lanternSmplr));
    }
    c *= _436.u_air.y;
    return c / float3(1.0 + (fast::max(c.x, fast::max(c.y, c.z)) * 2.0));
}

fragment main0_out main0(main0_in in [[stage_in]], constant Uniforms& _436 [[buffer(0)]], texture2d<float> u_lantern [[texture(0)]], texture2d<float> u_moon [[texture(1)]], texture2d<float> u_probes [[texture(2)]], texture2d<float> u_fog [[texture(3)]], sampler u_lanternSmplr [[sampler(0)]], sampler u_moonSmplr [[sampler(1)]], sampler u_probesSmplr [[sampler(2)]], sampler u_fogSmplr [[sampler(3)]], float4 gl_FragCoord [[position]])
{
    main0_out out = {};
    bool loose = false;
    float material = floor(in.v_color.w + 0.5);
    bool mirror = _436.u_grid.z > 1.5;
    bool _4713 = _436.u_grid.z > 0.5;
    bool _4719;
    if (_4713)
    {
        _4719 = _436.u_grid.z < 2.5;
    }
    else
    {
        _4719 = _4713;
    }
    bool actor = _4719;
    float high = in.v_pos.z - (-0.20000000298023223876953125);
    bool fine = material >= 16.0;
    bool placed = _436.u_grid.w > 1.5;
    if (fine)
    {
        material -= 16.0;
    }
    bool _4742;
    if (fine)
    {
        _4742 = _436.u_grid.z < 0.5;
    }
    else
    {
        _4742 = fine;
    }
    bool _4748;
    if (_4742)
    {
        _4748 = _436.u_grid.w < 0.5;
    }
    else
    {
        _4748 = _4742;
    }
    if (_4748)
    {
        discard_fragment();
    }
    bool _4760;
    if (mirror)
    {
        _4760 = (high < 0.0) || (material == 2.0);
    }
    else
    {
        _4760 = mirror;
    }
    if (_4760)
    {
        discard_fragment();
    }
    if (mirror && (material == 3.0))
    {
        out.frag = float4(0.0);
        return out;
    }
    bool _4774 = material == 2.0;
    bool _4782;
    if (_4774)
    {
        float2 param = in.v_pos.xy;
        _4782 = damp(param, _436, u_moon, u_moonSmplr) < 0.5;
    }
    else
    {
        _4782 = _4774;
    }
    if (_4782)
    {
        discard_fragment();
    }
    bool _4788 = _436.u_turn.z > 0.0;
    bool _4802;
    if (_4788)
    {
        float2 param_1 = gl_FragCoord.xy + _436.u_grid.xy;
        _4802 = bayer(param_1) < _436.u_turn.z;
    }
    else
    {
        _4802 = _4788;
    }
    if (_4802)
    {
        discard_fragment();
    }
    bool _4812 = ((!actor) || placed) && (!mirror);
    bool _4818;
    if (_4812)
    {
        _4818 = _436.u_fx.y > 0.5;
    }
    else
    {
        _4818 = _4812;
    }
    bool _4824 = (_4818 && (material != 3.0)) && (material != 2.0);
    bool _4833;
    if (_4824)
    {
        _4833 = (in.v_pos.z - _436.u_span.w) > 0.25;
    }
    else
    {
        _4833 = _4824;
    }
    if (_4833)
    {
        float3 param_2 = in.v_pos;
        float3 here = iso(param_2, _436);
        float3 param_3 = _436.u_player.xyz + float3(0.0, 0.0, 0.800000011920928955078125);
        float3 him = iso(param_3, _436);
        float2 off = (here.xy - him.xy) / float2(_436.u_player.w);
        float hole = 1.0 - smoothstep(1.2000000476837158203125, 2.2999999523162841796875, length(off * float2(0.85000002384185791015625, 0.800000011920928955078125)) / _436.u_fx.y);
        bool _4878 = here.z < (him.z - (0.01200000010430812835693359375 * _436.u_tall.z));
        bool _4892;
        if (_4878)
        {
            float2 param_4 = gl_FragCoord.xy + _436.u_grid.xy;
            _4892 = bayer(param_4) < (hole * 1.60000002384185791015625);
        }
        else
        {
            _4892 = _4878;
        }
        if (_4892)
        {
            discard_fragment();
        }
    }
    bool _4898 = _436.u_air.x > 0.0;
    bool _4905;
    if (_4898)
    {
        _4905 = (!actor) || placed;
    }
    else
    {
        _4905 = _4898;
    }
    bool _4908 = _4905 && (material != 2.0);
    bool _4923;
    if (_4908)
    {
        float2 param_5 = gl_FragCoord.xy + _436.u_grid.xy;
        float3 param_6 = in.v_pos;
        _4923 = bayer(param_5) < opened(param_6, _436);
    }
    else
    {
        _4923 = _4908;
    }
    if (_4923)
    {
        discard_fragment();
    }
    bool _4928 = material == 9.0;
    bool _4940;
    if (_4928)
    {
        float2 param_7 = gl_FragCoord.xy + _436.u_grid.xy;
        _4940 = bayer(param_7) > 0.4000000059604644775390625;
    }
    else
    {
        _4940 = _4928;
    }
    if (_4940)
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
            c = water(param_8, loose, _436, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr, u_probes, u_probesSmplr, in.v_pos);
        }
        else
        {
            if (placed)
            {
                float3 param_9 = in.v_pos;
                float3 param_10 = fast::normalize(in.v_normal);
                float3 param_11 = in.v_color.xyz * 1.7000000476837158203125;
                float param_12 = material;
                float3 _4979 = weathered(param_9, param_10, param_11, param_12, loose, _436, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr, u_probes, u_probesSmplr);
                c = _4979;
            }
            else
            {
                if (actor)
                {
                    float3 n = fast::normalize(in.v_normal);
                    float2 param_13 = float2(-0.61000001430511474609375);
                    float3 view = float3(turned(param_13, _436), 0.5);
                    float2 param_14 = n.xy;
                    float3 seen = float3(unturned(param_14, _436), n.z);
                    float deep = _436.u_snow.y;
                    float3 param_15 = in.v_pos;
                    float3 param_16 = n;
                    float3 param_17 = float3(1.2999999523162841796875);
                    float3 light = lit(param_15, param_16, param_17, loose, _436, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr, u_probes, u_probesSmplr) + (float3(0.75, 0.85000002384185791015625, 1.0) * mix(0.14000000059604644775390625 + (0.23999999463558197021484375 * fast::max(dot(n, view), 0.0)), 0.0500000007450580596923828125 + (0.100000001490116119384765625 * fast::max(dot(n, view), 0.0)), deep));
                    float e = fast::max(light.x, fast::max(light.y, light.z));
                    float4 steps = float4(smoothstep(0.25, 0.449999988079071044921875, e), smoothstep(0.449999988079071044921875, 0.699999988079071044921875, e), smoothstep(0.699999988079071044921875, 1.0499999523162841796875, e), smoothstep(1.0499999523162841796875, 1.60000002384185791015625, e));
                    float level0 = mix(0.3400000035762786865234375 + (0.17000000178813934326171875 * dot(steps, float4(1.0))), 0.100000001490116119384765625 + dot(steps, float4(0.1599999964237213134765625, 0.2199999988079071044921875, 0.2599999904632568359375, 0.300000011920928955078125)), deep);
                    float facing = dot(seen, float3(-0.7200000286102294921875, 0.119999997317790985107421875, 0.680000007152557373046875));
                    level0 *= mix(0.579999983310699462890625 + (0.560000002384185791015625 * smoothstep(-0.300000011920928955078125, 0.949999988079071044921875, facing)), 0.1599999964237213134765625 + (1.2000000476837158203125 * smoothstep(0.0, 0.949999988079071044921875, facing)), deep);
                    c = ((in.v_color.xyz * light) / float3(e)) * level0;
                    float rim = smoothstep(0.550000011920928955078125, 0.25, dot(n, view)) * smoothstep(0.20000000298023223876953125, 0.5, dot(seen, float3(-0.60000002384185791015625, 0.60000002384185791015625, 0.5)));
                    c += (((float3(0.07999999821186065673828125, 0.12999999523162841796875, 0.2199999988079071044921875) * rim) * _436.u_sky.xyz) * (1.0 + (1.60000002384185791015625 * deep)));
                    c += float3(0.006000000052154064178466796875);
                }
                else
                {
                    float _5128;
                    if (material == 3.0)
                    {
                        float2 param_18 = in.v_pos.xy * 2.2999999523162841796875;
                        float2 param_19 = (in.v_pos.xy * 7.0) + float2(9.0);
                        _5128 = 0.3499999940395355224609375 + ((1.5 * _noise(param_18)) * _noise(param_19));
                    }
                    else
                    {
                        float2 param_20 = (in.v_pos.xy * 6.0) + float2(in.v_pos.z * 1.7000000476837158203125, in.v_pos.z * 5.0);
                        _5128 = 1.10000002384185791015625 + (1.0 * _noise(param_20));
                    }
                    float grain = _5128;
                    float3 n_1 = fast::normalize(in.v_normal);
                    if ((material == 8.0) || (material == 9.0))
                    {
                        float2 param_21 = float2(-0.61000001430511474609375);
                        if (dot(n_1, float3(turned(param_21, _436), 0.5)) < 0.0)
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
                        c = lit(param_23, param_24, param_25, loose, _436, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr, u_probes, u_probesSmplr) + lit(param_26, param_27, param_28, loose, _436, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr, u_probes, u_probesSmplr);
                        c /= float3(1.0 + (fast::max(c.x, fast::max(c.y, c.z)) * 0.89999997615814208984375));
                    }
                    else
                    {
                        float3 param_29 = in.v_pos;
                        float3 param_30 = n_1;
                        float3 param_31 = in.v_color.xyz * grain;
                        float param_32 = material;
                        float3 _5248 = weathered(param_29, param_30, param_31, param_32, loose, _436, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr, u_probes, u_probesSmplr);
                        c = _5248;
                    }
                }
            }
        }
    }
    if ((!actor) || placed)
    {
        float3 param_33 = c;
        float3 param_34 = in.v_pos;
        c = mist(param_33, param_34, _436, u_moon, u_moonSmplr, u_probes, u_probesSmplr);
    }
    if (((!actor) || placed) && (material != 6.0))
    {
        float3 param_35 = c;
        float3 param_36 = in.v_pos;
        c = lamplit(param_35, param_36, _436, u_lantern, u_lanternSmplr, u_fog, u_fogSmplr);
    }
    bool _5276 = _436.u_air.y > 0.0;
    bool _5282;
    if (_5276)
    {
        _5282 = _436.u_grid.z < 0.5;
    }
    else
    {
        _5282 = _5276;
    }
    bool _5288;
    if (_5282)
    {
        _5288 = _436.u_grid.w < 0.5;
    }
    else
    {
        _5288 = _5282;
    }
    if (_5288)
    {
        float3 param_37 = in.v_pos;
        c += dust(param_37, _436, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr, u_probes, u_probesSmplr, gl_FragCoord);
    }
    bool _5309;
    if (actor)
    {
        _5309 = fast::max(c.x, fast::max(c.y, c.z)) == 0.0;
    }
    else
    {
        _5309 = actor;
    }
    bool shadow = _5309;
    bool _5329;
    if (shadow)
    {
        bool _5315 = _436.u_shade.x > 0.5;
        bool _5328;
        if (!_5315)
        {
            float2 param_38 = gl_FragCoord.xy + _436.u_grid.xy;
            _5328 = bayer(param_38) > 0.60000002384185791015625;
        }
        else
        {
            _5328 = _5315;
        }
        _5329 = _5328;
    }
    else
    {
        _5329 = shadow;
    }
    if (_5329)
    {
        discard_fragment();
    }
    if (mirror)
    {
        if (shadow)
        {
            discard_fragment();
        }
        float _5342;
        if (actor)
        {
            _5342 = mix(1.0, 0.60000002384185791015625, smoothstep(0.300000011920928955078125, 2.400000095367431640625, high));
        }
        else
        {
            _5342 = mix(0.800000011920928955078125, 0.300000011920928955078125, smoothstep(0.300000011920928955078125, 5.0, high));
        }
        out.frag = float4(c, _5342);
        return out;
    }
    out.frag = float4(c, (material + 1.0) / 16.0);
    return out;
}

//@ cells.vert 997ebea2c3e68201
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

//@ cells.frag 30397945108ff9e4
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

//@ letters.vert b25600f935415ffa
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

//@ letters.frag fdfd8e97eaf20bb4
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
    float4 u_span;
};

constant spvUnsafeArray<float4, 5> _382 = spvUnsafeArray<float4, 5>({ float4(0.939999997615814208984375, 0.3400000035762786865234375, 0.89999997615814208984375, 0.699999988079071044921875), float4(0.2599999904632568359375, 0.9700000286102294921875, 2.2999999523162841796875, 1.2999999523162841796875), float4(-0.769999980926513671875, 0.63999998569488525390625, 3.400000095367431640625, 1.60000002384185791015625), float4(0.63999998569488525390625, -0.769999980926513671875, 4.599999904632568359375, 2.099999904632568359375), float4(-0.17000000178813934326171875, -0.980000019073486328125, 6.099999904632568359375, 2.400000095367431640625) });
constant spvUnsafeArray<float, 5> _391 = spvUnsafeArray<float, 5>({ 0.0500000007450580596923828125, 0.064999997615814208984375, 0.054999999701976776123046875, 0.04500000178813934326171875, 0.02999999932944774627685546875 });
constant spvUnsafeArray<float2, 6> _849 = spvUnsafeArray<float2, 6>({ float2(1.0, 0.0), float2(0.0, 1.0), float2(1.0), float2(-1.0, 1.0), float2(2.0, 0.0), float2(0.0, 2.0) });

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
        float4 w = _382[i];
        float2 param = (p * 0.449999988079071044921875) + float2(float(i) * 7.30000019073486328125);
        float bend = 1.60000002384185791015625 * _noise(param);
        slope += ((w.xy * _391[i]) * cos((((dot(w.xy, p) * w.z) - (w.w * t)) + bend) + (float(i) * 1.89999997615814208984375)));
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
    bool _498 = _195.u_open.w > 0.4000000059604644775390625;
    bool _509;
    if (_498)
    {
        float2 param = p;
        float param_1 = _195.u_open.w;
        _509 = puddles(param, param_1) > 0.20000000298023223876953125;
    }
    else
    {
        _509 = _498;
    }
    return _509;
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
        bool _550 = (behind < 0.0) || (behind > 1.60000002384185791015625);
        bool _565;
        if (!_550)
        {
            bool _556 = r.w < 0.0;
            bool _564;
            if (_556)
            {
                float2 param = r.xy;
                _564 = !splashes(param, _195);
            }
            else
            {
                _564 = _556;
            }
            _565 = _564;
        }
        else
        {
            _565 = _550;
        }
        if (_565)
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
    bool _732 = c.w > 0.0;
    bool _740;
    if (_732)
    {
        float3 param = c.xyz;
        _740 = peak(param) > 0.0;
    }
    else
    {
        _740 = _732;
    }
    return _740;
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
    float3 _1033 = grade(param, param_1, param_2, _195);
    frag = float4(_1033, (_195.u_grid.w > 0.5) ? 0.0 : glows);
}

static inline __attribute__((always_inline))
float beyond(thread const float2& cell, thread const float2& step_, thread const float& depth, constant Uniforms& _195, texture2d<float> tex1, sampler tex1Smplr, texture2d<float> tex3, sampler tex3Smplr)
{
    int2 p = int2(((cell + step_) + float2(0.5)) * float2(4.0, 6.0));
    int2 param = p;
    float _821;
    if (solid_at(param, tex1, tex1Smplr))
    {
        _821 = (tex3.read(uint2(p), 0).x - depth) / (0.0108000002801418304443359375 * _195.u_tall.z);
    }
    else
    {
        _821 = 9.0;
    }
    return _821;
}

static inline __attribute__((always_inline))
float3 relief(thread const float2& cell, thread const float& depth, constant Uniforms& _195, texture2d<float> tex1, sampler tex1Smplr, texture2d<float> tex3, sampler tex3Smplr)
{
    float shade = 0.0;
    float edge = 0.0;
    float sum = 0.0;
    float count = 0.0;
    float2 _910;
    float _926;
    for (int i = 0; i < 6; i++)
    {
        float2 param = cell;
        float2 param_1 = _849[i];
        float param_2 = depth;
        float a = beyond(param, param_1, param_2, _195, tex1, tex1Smplr, tex3, tex3Smplr);
        float2 param_3 = cell;
        float2 param_4 = -_849[i];
        float param_5 = depth;
        float b = beyond(param_3, param_4, param_5, _195, tex1, tex1Smplr, tex3, tex3Smplr);
        float reach = (i < 4) ? 1.0 : 0.60000002384185791015625;
        for (int side = 0; side < 2; side++)
        {
            float here = (side == 0) ? a : b;
            float there = (side == 0) ? b : a;
            if (side == 0)
            {
                _910 = _849[i];
            }
            else
            {
                _910 = -_849[i];
            }
            float2 to = _910;
            if (there < 8.0)
            {
                _926 = fast::clamp(-there, -0.119999997317790985107421875, 0.119999997317790985107421875);
            }
            else
            {
                _926 = 0.0;
            }
            float slope = _926;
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
        float3 _1133 = afloat(param, _195);
        float2 at_1 = _1133.xy;
        float2 param_1 = at_1;
        float param_2 = _195.u_mood.x;
        float2 param_3 = at_1;
        float2 param_4 = waves(param_1, param_2) + rings(param_3, _195).xy;
        float2 slope = unturned(param_4, _195);
        float2 swerve = float2(slope.x - slope.y, slope.x + slope.y);
        from += (((swerve * float2(0.550000011920928955078125, 0.3499999940395355224609375)) * _195.u_player.w) / _195.u_cell.xy);
        facing = smoothstep(-0.1599999964237213134765625, 0.0199999995529651641845703125, swerve.y);
        float2 param_5 = gl_FragCoord.xy;
        float3 _1182 = afloat(param_5, _195);
        float3 param_6 = _1182;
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
    float _1275 = nearest(param_9, param_10, tex1, tex1Smplr, tex3, tex3Smplr);
    float cover = param_10;
    float depth = _1275;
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
        bool _1305;
        if (!mirror)
        {
            _1305 = tex1.read(uint2(int2(at * float2(4.0, 6.0))), 0).w == 0.0;
        }
        else
        {
            _1305 = mirror;
        }
        if (_1305)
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
        float _1338;
        if (top < 0.5)
        {
            _1338 = 1.0;
        }
        else
        {
            _1338 = (top < 0.800000011920928955078125) ? 2.0 : 3.0;
        }
        steps = _1338;
    }
    float close_by = smoothstep(8.0, 11.0, _195.u_player.w / _195.u_cell.y);
    float3 _1355;
    if (drawing)
    {
        _1355 = float3(0.0);
    }
    else
    {
        float2 param_16 = from;
        float param_17 = depth;
        _1355 = relief(param_16, param_17, _195, tex1, tex1Smplr, tex3, tex3Smplr) * close_by;
    }
    float3 form = _1355;
    steps *= ((1.0 + (0.25 * fast::min(form.z, 0.0))) - (0.20000000298023223876953125 * form.x));
    int2 key = int2(0);
    for (int i_1 = 0; i_1 < 6; i_1++)
    {
        int level0 = int((steps * powr(v[i_1] / top, 1.60000002384185791015625)) + 0.5);
        int _1400 = i_1 / 3;
        key[_1400] += (level0 << (2 * (i_1 % 3)));
    }
    float2 param_18 = cell + _195.u_grid.xy;
    float _1424 = hash(param_18);
    float letter = floor((tex2.read(uint2(key), 0)[int(_1424 * 4.0) & 3] * 255.0) + 0.5);
    float2 in_cell = fract(at);
    float2 slot = float2(mod(letter, 16.0), floor(letter / 16.0));
    float2 px = ((slot + float2(in_cell.x, 0.0)) * float2(32.0, 52.0)) + float2(0.0, 0.0 + ((1.0 - in_cell.y) * 40.0));
    float lod = log2(fast::max(32.0 / _195.u_cell.x, 40.0 / _195.u_cell.y)) - 0.800000011920928955078125;
    float ink = tex0.sample(tex0Smplr, (px / float2(int2(tex0.get_width(), tex0.get_height()))), level(lod)).x;
    float _1485;
    if (top < 0.0500000007450580596923828125)
    {
        _1485 = 0.0;
    }
    else
    {
        _1485 = 0.25 + (0.949999988079071044921875 * top);
    }
    float lit = _1485;
    if (drawing)
    {
        lit = 0.07999999821186065673828125 + ((1.10000002384185791015625 * top) * top);
        lit *= mix(0.300000011920928955078125, 1.0, smoothstep(0.5, 0.949999988079071044921875, mean / fast::max(top, 0.001000000047497451305389404296875)));
    }
    float backing = drawing ? 0.2199999988079071044921875 : 0.300000011920928955078125;
    float _1516;
    if (drawing)
    {
        _1516 = 0.0;
    }
    else
    {
        _1516 = _195.u_turn.w;
    }
    float wash = _1516;
    float3 own = sum.xyz / float3(fast::max(cover, 0.5));
    if (wash > 0.0)
    {
        float4 texel = tex1.read(uint2(int2(from * float2(4.0, 6.0))), 0);
        bool _1544 = texel.w > 0.0;
        bool _1552;
        if (_1544)
        {
            float3 param_19 = texel.xyz;
            _1552 = peak(param_19) > 0.0;
        }
        else
        {
            _1552 = _1544;
        }
        bool there = _1552;
        if ((!there) && (ink < 0.3499999940395355224609375))
        {
            bool _1567;
            if (!mirror)
            {
                _1567 = texel.w == 0.0;
            }
            else
            {
                _1567 = mirror;
            }
            bool _1572;
            if (!_1567)
            {
                _1572 = on_water(_195, gl_FragCoord, tex4, tex4Smplr);
            }
            else
            {
                _1572 = _1567;
            }
            if (_1572)
            {
                discard_fragment();
            }
            float3 param_20 = float3(0.0);
            float param_21 = depth;
            float param_22 = 0.0;
            put(param_20, param_21, param_22, _195, out.gl_FragDepth, out.frag);
            return out;
        }
        float3 _1583;
        if (there)
        {
            _1583 = mix(sum.xyz / float3(cover), texel.xyz, float3(0.699999988079071044921875));
        }
        else
        {
            _1583 = sum.xyz / float3(cover);
        }
        own = _1583;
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
        float3 _1709 = grade(param_27, param_28, param_29, _195);
        float _1711;
        if (first)
        {
            _1711 = 0.0;
        }
        else
        {
            _1711 = best.w * mix(0.449999988079071044921875, 1.0, facing);
        }
        out.frag = float4(_1709, _1711);
        return out;
    }
    bool _1731 = best.w > 0.4199999868869781494140625;
    bool _1738;
    if (_1731)
    {
        _1738 = best.w < 0.4699999988079071044921875;
    }
    else
    {
        _1738 = _1731;
    }
    float3 param_30 = c_1;
    float param_31 = drawing ? 0.0 : depth;
    float param_32 = float(_1738);
    put(param_30, param_31, param_32, _195, out.gl_FragDepth, out.frag);
    return out;
}

//@ bright.vert 09e73a409d1d0bd3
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

//@ bright.frag 3e122eec651105f0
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

//@ blur.vert f6fbf9e043a3453a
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

//@ blur.frag 4cd16227682fd3f7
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

//@ compose.vert 997ebea2c3e68201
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

//@ compose.frag 10846104ca6704b0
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

//@ glyph.vert 49ae8e8a92ab3591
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
    float4 u_span;
};

constant spvUnsafeArray<float4, 5> _1545 = spvUnsafeArray<float4, 5>({ float4(0.939999997615814208984375, 0.3400000035762786865234375, 0.89999997615814208984375, 0.699999988079071044921875), float4(0.2599999904632568359375, 0.9700000286102294921875, 2.2999999523162841796875, 1.2999999523162841796875), float4(-0.769999980926513671875, 0.63999998569488525390625, 3.400000095367431640625, 1.60000002384185791015625), float4(0.63999998569488525390625, -0.769999980926513671875, 4.599999904632568359375, 2.099999904632568359375), float4(-0.17000000178813934326171875, -0.980000019073486328125, 6.099999904632568359375, 2.400000095367431640625) });
constant spvUnsafeArray<float, 5> _1553 = spvUnsafeArray<float, 5>({ 0.0500000007450580596923828125, 0.064999997615814208984375, 0.054999999701976776123046875, 0.04500000178813934326171875, 0.02999999932944774627685546875 });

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
    float _350 = hash(param);
    float2 param_1 = i + float2(1.0, 0.0);
    float _357 = hash(param_1);
    float2 param_2 = i + float2(0.0, 1.0);
    float _365 = hash(param_2);
    float2 param_3 = i + float2(1.0);
    float _370 = hash(param_3);
    return mix(mix(_350, _357, f.x), mix(_365, _370, f.x), f.y);
}

static inline __attribute__((always_inline))
float2 unturned(thread const float2& v, constant Uniforms& _389)
{
    return float2((v.x * _389.u_turn.x) + (v.y * _389.u_turn.y), (v.y * _389.u_turn.x) - (v.x * _389.u_turn.y));
}

static inline __attribute__((always_inline))
float gust(thread const float2& q)
{
    float2 param = q * 0.2199999988079071044921875;
    float2 param_1 = (q * 0.61000001430511474609375) + float2(7.0);
    return smoothstep(0.4199999868869781494140625, 0.800000011920928955078125, (_noise(param) * 0.800000011920928955078125) + (_noise(param_1) * 0.20000000298023223876953125));
}

static inline __attribute__((always_inline))
float3 leaning(thread const float2& at, thread const float& sway, thread const float& up, constant Uniforms& _389)
{
    float t = _389.u_mood.x;
    float blows = length(_389.u_plants.xy);
    float2 q = at - (_389.u_wind.zw * 1.60000002384185791015625);
    float2 back = ((_389.u_plants.xy * 1.60000002384185791015625) * 2.5) * (0.2199999988079071044921875 + (0.100000001490116119384765625 * fast::min(up, 5.0)));
    float2 param = q + back;
    float2 param_1 = q + (back * 3.0);
    float push = fast::max((1.4500000476837158203125 * gust(param)) - (0.449999988079071044921875 * gust(param_1)), -0.4000000059604644775390625);
    float2 lean = (_389.u_plants.xy * sway) * (0.5 + (3.2000000476837158203125 * push));
    lean += ((float2(sin(((t * 1.39999997615814208984375) + (at.x * 0.60000002384185791015625)) + (at.y * 0.4000000059604644775390625)), sin(((t * 1.10000002384185791015625) + (at.y * 0.5)) - (at.x * 0.300000011920928955078125))) * sway) * (0.300000011920928955078125 + (0.25 * blows)));
    return float3(lean / float2(1.0 + (0.4000000059604644775390625 * length(lean))), push * fast::min(blows, 1.0));
}

static inline __attribute__((always_inline))
float2 trodden(thread const float3& root, constant Uniforms& _389)
{
    float2 sum = float2(0.0);
    for (int i = 0; i < int(_389.u_plants.w); i++)
    {
        float2 off = root.xy - _389.u_treads[i].xy;
        float far = length(off);
        float near = fast::max(1.0 - (far / 0.800000011920928955078125), 0.0) * _389.u_treads[i].w;
        bool _3938 = near > 0.0;
        bool _3949;
        if (_3938)
        {
            _3949 = abs(root.z - _389.u_treads[i].z) < 0.699999988079071044921875;
        }
        else
        {
            _3949 = _3938;
        }
        if (_3949)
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
float4 fine_probes(thread const float3& p, constant Uniforms& _389, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float3 at = ((p - float3(0.0, 0.0, _389.u_shade.z)) / float3(0.5, 0.5, 0.60000002384185791015625)) - float3(0.5);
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
float4 deep_probes(thread const float3& p, constant Uniforms& _389, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float3 at = ((p - float3(0.0, 0.0, _389.u_shade.w)) / float3(2.0)) - float3(0.5);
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
float4 probes(thread const float3& p, thread const float3& n, constant Uniforms& _389, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float inside = 1.0 - smoothstep(10.0, 11.5, length(p.xy - _389.u_fx.zw));
    float4 none = float4(0.0, 0.0, 0.0, 1.0);
    if (_389.u_tall.w < 0.5)
    {
        float4 _2088;
        if (inside <= 0.0)
        {
            _2088 = none;
        }
        else
        {
            float3 param = p;
            _2088 = mix(none, fine_probes(param, _389, u_probes, u_probesSmplr), float4(inside));
        }
        return _2088;
    }
    inside *= (1.0 - smoothstep(2.5, 3.2999999523162841796875, p.z - _389.u_shade.z));
    float2 off = abs(p.xy - _389.u_fx.zw);
    float edge = 1.0 - smoothstep(26.0, 30.0, fast::max(off.x, off.y));
    float4 _2137;
    if ((inside < 1.0) && (edge > 0.0))
    {
        float3 param_1 = p + (n * 0.699999988079071044921875);
        _2137 = mix(none, deep_probes(param_1, _389, u_probes, u_probesSmplr), float4(edge));
    }
    else
    {
        _2137 = none;
    }
    float4 far = _2137;
    float4 _2155;
    if (inside > 0.0)
    {
        float3 param_2 = p;
        _2155 = mix(far, fine_probes(param_2, _389, u_probes, u_probesSmplr), float4(inside));
    }
    else
    {
        _2155 = far;
    }
    return _2155;
}

static inline __attribute__((always_inline))
float open_sky(thread const float3& p, thread const float3& n, constant Uniforms& _389, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float3 param = p + (n * 0.300000011920928955078125);
    float3 param_1 = n;
    return smoothstep(0.300000011920928955078125, 0.699999988079071044921875, probes(param, param_1, _389, u_probes, u_probesSmplr).w);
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
float unshut(thread const float3& p, thread const float3& n, constant Uniforms& _389, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float low = _389.u_shade.y;
    float top = low + 6.0;
    float inside = (1.0 - smoothstep(10.0, 11.5, length(p.xy - _389.u_fx.zw))) * (1.0 - smoothstep(top - 1.5, top - 0.5, p.z));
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
float2 slanted(thread const float3& p, constant Uniforms& _389)
{
    return p.xy - ((_389.u_toward.xy / float2(_389.u_toward.z)) * (p.z - _389.u_span.y));
}

static inline __attribute__((always_inline))
int asked(thread const int& of, constant Uniforms& _389)
{
    int _2207;
    if (_389.u_grid.z > 0.5)
    {
        _2207 = of / 2;
    }
    else
    {
        _2207 = of;
    }
    return _2207;
}

static inline __attribute__((always_inline))
float2 point_in(thread const int& i, thread const float& far)
{
    float turn = float(i) * 2.399962902069091796875;
    return float2(cos(turn), sin(turn)) * far;
}

static inline __attribute__((always_inline))
float4 cast_at(thread const int2& at, constant Uniforms& _389, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float3 param = float3(_389.u_fx.zw, _389.u_span.w);
    float2 middle = slanted(param, _389);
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
int2 moon_size(constant Uniforms& _389, texture2d<float> u_moon, sampler u_moonSmplr)
{
    return int2(u_moon.get_width(), u_moon.get_height()) / int2(1, (_389.u_snow.z > 0.5) ? 2 : 1);
}

static inline __attribute__((always_inline))
int2 held(thread const int2& from, constant Uniforms& _389, texture2d<float> u_moon, sampler u_moonSmplr)
{
    return (from + int2(_389.u_window.zw)) % moon_size(_389, u_moon, u_moonSmplr);
}

static inline __attribute__((always_inline))
float low_at(thread const int2& at, thread const bool& figures, constant Uniforms& _389, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_moon, sampler u_moonSmplr)
{
    if (figures)
    {
        int2 param = at;
        float2 param_1 = cast_at(param, _389, u_lantern, u_lanternSmplr).xy;
        return (sixteen(param_1) * _389.u_tall.x) + _389.u_span.x;
    }
    int2 i = at - int2(_389.u_window.xy);
    bool _2256 = any(i < int2(0));
    bool _2264;
    if (!_2256)
    {
        _2264 = any(i >= moon_size(_389, u_moon, u_moonSmplr));
    }
    else
    {
        _2264 = _2256;
    }
    if (_2264)
    {
        return _389.u_span.x;
    }
    int2 param_2 = i;
    float2 param_3 = u_moon.read(uint2(held(param_2, _389, u_moon, u_moonSmplr)), 0).xy;
    return (sixteen(param_3) * _389.u_tall.x) + _389.u_span.x;
}

static inline __attribute__((always_inline))
float over(thread const int2& at, thread const float2& g, thread const float& z, thread const float2& tilt, thread const bool& figures, constant Uniforms& _389, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_moon, sampler u_moonSmplr)
{
    float2 off = ((float2(at) + float2(0.5)) * (figures ? 0.0625 : 0.125)) - g;
    int2 param = at;
    bool param_1 = figures;
    return (low_at(param, param_1, _389, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr) - z) - fast::clamp(dot(tilt, off), -1.0, 1.0);
}

static inline __attribute__((always_inline))
float sun_part(thread const float2& g, thread const float& z, thread const float2& tilt, thread const bool& figures, constant Uniforms& _389, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_moon, sampler u_moonSmplr)
{
    float texel = figures ? 0.0625 : 0.125;
    float sum = 0.0;
    float count = 0.0;
    int param = 12;
    int looks = asked(param, _389);
    int param_1 = 8;
    int taps = asked(param_1, _389);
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
        float gap = over(param_4, param_5, param_6, param_7, param_8, _389, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr);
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
    float wide = fast::clamp(((sum / count) / _389.u_toward.z) * 0.0599999986588954925537109375, texel, 1.10000002384185791015625);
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
        float4 gaps = float4(over(param_11, param_12, param_13, param_14, param_15, _389, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr), over(param_16, param_17, param_18, param_19, param_20, _389, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr), over(param_21, param_22, param_23, param_24, param_25, _389, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr), over(param_26, param_27, param_28, param_29, param_30, _389, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr));
        float4 clear = float4(1.0) - smoothstep(float4(0.039999999105930328369140625), float4(0.100000001490116119384765625), gaps);
        seen += mix(mix(clear.x, clear.y, f.x), mix(clear.z, clear.w, f.x), f.y);
    }
    return seen / float(taps);
}

static inline __attribute__((always_inline))
float past_smoke(thread const float4& texel, thread const float& z, constant Uniforms& _389)
{
    float high = (texel.w * _389.u_tall.x) + _389.u_span.x;
    return 1.0 - (texel.z * smoothstep(0.300000011920928955078125, -0.300000011920928955078125, z - high));
}

static inline __attribute__((always_inline))
float sun_seen(thread float3& p, thread const float3& n, constant Uniforms& _389, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_moon, sampler u_moonSmplr)
{
    p += (n * 0.039999999105930328369140625);
    float2 slant = _389.u_toward.xy / float2(_389.u_toward.z);
    float3 param = p;
    float2 g = slanted(param, _389);
    float2 tilt = (-n.xy) / float2(fast::max(dot(n, float3(slant, 1.0)), 0.1500000059604644775390625));
    float2 param_1 = g;
    float param_2 = p.z;
    float2 param_3 = tilt;
    bool param_4 = false;
    float2 param_5 = g;
    float param_6 = p.z;
    float2 param_7 = tilt;
    bool param_8 = true;
    float seen = fast::min(sun_part(param_1, param_2, param_3, param_4, _389, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr), sun_part(param_5, param_6, param_7, param_8, _389, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr));
    int2 param_9 = int2(floor(g / float2(0.0625)));
    float4 param_10 = cast_at(param_9, _389, u_lantern, u_lanternSmplr);
    float param_11 = p.z;
    return seen * past_smoke(param_10, param_11, _389);
}

static inline __attribute__((always_inline))
float under_moon(thread const int2& at, thread const float& z, constant Uniforms& _389, texture2d<float> u_moon, sampler u_moonSmplr)
{
    int2 param = at;
    float2 param_1 = u_moon.read(uint2(held(param, _389, u_moon, u_moonSmplr)), 0).xy;
    float low = (sixteen(param_1) * _389.u_tall.x) + _389.u_span.x;
    return smoothstep(-0.300000011920928955078125, -0.0599999986588954925537109375, z - low);
}

static inline __attribute__((always_inline))
float world_seen(thread const float3& p, constant Uniforms& _389, texture2d<float> u_moon, sampler u_moonSmplr)
{
    float3 param = p;
    float2 at = (slanted(param, _389) / float2(0.125)) - float2(0.5);
    int2 i = int2(floor(at)) - int2(_389.u_window.xy);
    bool _1224 = any(i < int2(0));
    bool _1234;
    if (!_1224)
    {
        _1234 = any((i + int2(1)) >= moon_size(_389, u_moon, u_moonSmplr));
    }
    else
    {
        _1234 = _1224;
    }
    if (_1234)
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
    return mix(mix(under_moon(param_1, param_2, _389, u_moon, u_moonSmplr), under_moon(param_3, param_4, _389, u_moon, u_moonSmplr), f.x), mix(under_moon(param_5, param_6, _389, u_moon, u_moonSmplr), under_moon(param_7, param_8, _389, u_moon, u_moonSmplr), f.x), f.y);
}

static inline __attribute__((always_inline))
float moon_seen(thread const float3& p, constant Uniforms& _389, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_moon, sampler u_moonSmplr)
{
    float3 param = p;
    float seen = world_seen(param, _389, u_moon, u_moonSmplr);
    if ((_389.u_shade.x < 0.5) || (seen <= 0.0))
    {
        return seen;
    }
    float3 param_1 = p;
    int2 param_2 = int2(floor(slanted(param_1, _389) / float2(0.0625)));
    float4 t = cast_at(param_2, _389, u_lantern, u_lanternSmplr);
    float2 param_3 = t.xy;
    float4 param_4 = t;
    float param_5 = p.z;
    return (seen * smoothstep(-0.20000000298023223876953125, -0.0500000007450580596923828125, (p.z - (sixteen(param_3) * _389.u_tall.x)) - _389.u_span.x)) * past_smoke(param_4, param_5, _389);
}

static inline __attribute__((always_inline))
float cloud(thread const float2& p, constant Uniforms& _389)
{
    float2 q = (p - (float2(0.3499999940395355224609375, 0.20000000298023223876953125) * _389.u_mood.x)) - (_389.u_wind.zw * 0.60000002384185791015625);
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
float4 past_pane(thread const int2& at, thread const float& z, constant Uniforms& _389, texture2d<float> u_moon, sampler u_moonSmplr)
{
    int2 param = at;
    float4 t = u_moon.read(uint2((held(param, _389, u_moon, u_moonSmplr) + int2(0, moon_size(_389, u_moon, u_moonSmplr).y))), 0);
    float2 param_1 = t.xy;
    float pane = (sixteen(param_1) * _389.u_tall.x) + _389.u_span.x;
    float below = 1.0 - smoothstep(-0.300000011920928955078125, -0.0599999986588954925537109375, z - pane);
    float2 param_2 = t.zw;
    return float4(mix(float3(1.0), dye(param_2), float3(below)), below);
}

static inline __attribute__((always_inline))
float4 moon_stained(thread const float3& p, constant Uniforms& _389, texture2d<float> u_moon, sampler u_moonSmplr)
{
    if (_389.u_snow.z < 0.5)
    {
        return float4(1.0, 1.0, 1.0, 0.0);
    }
    float3 param = p;
    float2 at = (slanted(param, _389) / float2(0.125)) - float2(0.5);
    int2 i = int2(floor(at)) - int2(_389.u_window.xy);
    bool _1459 = any(i < int2(0));
    bool _1469;
    if (!_1459)
    {
        _1469 = any((i + int2(1)) >= moon_size(_389, u_moon, u_moonSmplr));
    }
    else
    {
        _1469 = _1459;
    }
    if (_1469)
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
    return mix(mix(past_pane(param_1, param_2, _389, u_moon, u_moonSmplr), past_pane(param_3, param_4, _389, u_moon, u_moonSmplr), float4(f.x)), mix(past_pane(param_5, param_6, _389, u_moon, u_moonSmplr), past_pane(param_7, param_8, _389, u_moon, u_moonSmplr), float4(f.x)), float4(f.y));
}

static inline __attribute__((always_inline))
float2 map_size(constant Uniforms& _389)
{
    return float2(256.0, 64.0) * ((_389.u_shade.x > 0.5) ? 2.0 : 1.0);
}

static inline __attribute__((always_inline))
float2 toward_at(thread const float3& dir, constant Uniforms& _389)
{
    return (float2(precise::atan2(dir.y, dir.x) / 6.283185482025146484375, 0.5 + ((0.5 * sign(dir.z)) * sqrt(abs(dir.z)))) * map_size(_389)) - float2(0.5);
}

static inline __attribute__((always_inline))
int2 block(thread const int& map, constant Uniforms& _389, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    int across = int2(u_lantern.get_width(), u_lantern.get_height()).x / 512;
    return int2((map % across) * 512, int(_389.u_air.z) + ((map / across) * 288));
}

static inline __attribute__((always_inline))
float4 map_at(thread const float2& at, thread const int& map, thread const int& panes, constant Uniforms& _389, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float2 size = map_size(_389);
    int2 p = int2(int(mod(at.x, size.x)), int(fast::clamp(at.y, 0.0, size.y - 1.0)));
    int param = map;
    return u_lantern.read(uint2(((block(param, _389, u_lantern, u_lanternSmplr) + p) + int2(0, panes * 128))), 0);
}

static inline __attribute__((always_inline))
float2 held_at(thread const float2& at, thread const int& map, thread const float& far, constant Uniforms& _389, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float2 param = at;
    int param_1 = map;
    int param_2 = 0;
    float4 t = map_at(param, param_1, param_2, _389, u_lantern, u_lanternSmplr);
    float2 param_3 = t.xy;
    float2 param_4 = t.zw;
    return float2(sixteen(param_3), sixteen(param_4)) * far;
}

static inline __attribute__((always_inline))
float3 way_of(thread const float2& at, constant Uniforms& _389)
{
    float2 s = (at + float2(0.5)) / map_size(_389);
    float y = (s.y * 2.0) - 1.0;
    float z = y * abs(y);
    float turn = s.x * 6.283185482025146484375;
    return float3(float2(cos(turn), sin(turn)) * sqrt(fast::max(1.0 - (z * z), 0.0)), z);
}

static inline __attribute__((always_inline))
float behind(thread const float2& at, thread const float3& dir, thread const float& d, thread const float3& n, thread const int& map, thread const float& far, constant Uniforms& _389, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float faces = dot(n, dir);
    float2 param = at;
    float there = dot(n, way_of(param, _389));
    float _2637;
    if ((faces < (-0.02999999932944774627685546875)) && (there < (-0.00999999977648258209228515625)))
    {
        _2637 = fast::clamp((d * faces) / there, d * 0.60000002384185791015625, d * 1.7000000476837158203125);
    }
    else
    {
        _2637 = d;
    }
    float to = _2637;
    float2 param_1 = at;
    int param_2 = map;
    float param_3 = far;
    return to - held_at(param_1, param_2, param_3, _389, u_lantern, u_lanternSmplr).x;
}

static inline __attribute__((always_inline))
float lamp_soft(thread const float3& dir, thread const float& d, thread const float3& n, thread const int& map, thread const float& far, constant Uniforms& _389, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float3 param = dir;
    float2 param_1 = floor(toward_at(param, _389) + float2(0.5));
    int param_2 = map;
    float param_3 = far;
    float2 here = held_at(param_1, param_2, param_3, _389, u_lantern, u_lanternSmplr);
    bool _2683 = here.y < (far * 0.999000012874603271484375);
    bool _2691;
    if (_2683)
    {
        _2691 = d > (here.y + 0.0500000007450580596923828125);
    }
    else
    {
        _2691 = _2683;
    }
    float through = _2691 ? 0.4000000059604644775390625 : 1.0;
    float3 param_4 = dir;
    float2 at = (((toward_at(param_4, _389) + float2(0.5)) / map_size(_389)) * float2(64.0, 32.0)) - float2(0.5);
    float2 f = fract(at);
    for (int i = 0; i < 4; i++)
    {
        float2 c = float2(float(i & 1), float(i >> 1));
        float2 p = floor(at) + c;
        float2 w = mix(float2(1.0) - f, f, c);
        int2 q = int2(int(mod(p.x, 64.0)), int(fast::clamp(p.y, 0.0, 31.0)));
        int param_5 = map;
        float2 smoke = u_lantern.read(uint2(((block(param_5, _389, u_lantern, u_lanternSmplr) + q) + int2(0, 256))), 0).xy;
        through -= ((((through * w.x) * w.y) * smoke.x) * smoothstep(-0.300000011920928955078125, 0.300000011920928955078125, d - (smoke.y * far)));
    }
    float3 _2786;
    if (abs(dir.z) < 0.89999997615814208984375)
    {
        _2786 = cross(dir, float3(0.0, 0.0, 1.0));
    }
    else
    {
        _2786 = cross(dir, float3(1.0, 0.0, 0.0));
    }
    float3 u = fast::normalize(_2786);
    float3 v = cross(dir, u);
    float sum = 0.0;
    float count = 0.0;
    int param_6 = 12;
    int looks = asked(param_6, _389);
    int param_7 = 8;
    int taps = asked(param_7, _389);
    for (int i_1 = 0; i_1 < looks; i_1++)
    {
        int param_8 = i_1;
        float param_9 = (0.300000011920928955078125 * float(i_1)) / float(looks);
        float2 off = point_in(param_8, param_9);
        float3 param_10 = fast::normalize((dir + (u * off.x)) + (v * off.y));
        float2 at_1 = floor(toward_at(param_10, _389) + float2(0.5));
        float2 param_11 = at_1;
        float3 param_12 = dir;
        float param_13 = d;
        float3 param_14 = n;
        int param_15 = map;
        float param_16 = far;
        float gap = behind(param_11, param_12, param_13, param_14, param_15, param_16, _389, u_lantern, u_lanternSmplr);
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
    float wide = fast::clamp(0.1500000059604644775390625 * ((1.0 / b) - (1.0 / d)), 6.283185482025146484375 / map_size(_389).x, 0.300000011920928955078125);
    float seen = 0.0;
    for (int i_2 = 0; i_2 < taps; i_2++)
    {
        int param_17 = i_2;
        float param_18 = wide * sqrt((float(i_2) + 0.5) / float(taps));
        float2 off_1 = point_in(param_17, param_18);
        float3 param_19 = fast::normalize((dir + (u * off_1.x)) + (v * off_1.y));
        float2 at_2 = toward_at(param_19, _389);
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
        float4 gaps = float4(behind(param_20, param_21, param_22, param_23, param_24, param_25, _389, u_lantern, u_lanternSmplr), behind(param_26, param_27, param_28, param_29, param_30, param_31, _389, u_lantern, u_lanternSmplr), behind(param_32, param_33, param_34, param_35, param_36, param_37, _389, u_lantern, u_lanternSmplr), behind(param_38, param_39, param_40, param_41, param_42, param_43, _389, u_lantern, u_lanternSmplr));
        float4 clear = float4(1.0) - smoothstep(float4(0.0199999995529651641845703125), float4(0.100000001490116119384765625), gaps);
        seen += mix(mix(clear.x, clear.y, f_1.x), mix(clear.z, clear.w, f_1.x), f_1.y);
    }
    return (seen / float(taps)) * through;
}

static inline __attribute__((always_inline))
float past(thread const float2& at, thread const float& d, thread const int& map, thread const float& far, constant Uniforms& _389, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float2 param = at;
    int param_1 = map;
    float param_2 = far;
    float b = held_at(param, param_1, param_2, _389, u_lantern, u_lanternSmplr).x;
    return 1.0 - smoothstep(b + 0.0500000007450580596923828125, b + 0.300000011920928955078125, d);
}

static inline __attribute__((always_inline))
float map_seen(thread const float3& dir, thread const float& d, thread const int& map, thread const float& far, constant Uniforms& _389, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float3 param = dir;
    float2 at = toward_at(param, _389);
    float2 mid = floor(at + float2(0.5));
    float2 param_1 = mid;
    int param_2 = map;
    float param_3 = far;
    float2 here = held_at(param_1, param_2, param_3, _389, u_lantern, u_lanternSmplr);
    bool _759 = here.y < (far * 0.999000012874603271484375);
    bool _767;
    if (_759)
    {
        _767 = d > (here.y + 0.0500000007450580596923828125);
    }
    else
    {
        _767 = _759;
    }
    float through = _767 ? 0.4000000059604644775390625 : 1.0;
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
    float b = fast::min(here.x, fast::min(fast::min(held_at(param_4, param_5, param_6, _389, u_lantern, u_lanternSmplr).x, held_at(param_7, param_8, param_9, _389, u_lantern, u_lanternSmplr).x), fast::min(held_at(param_10, param_11, param_12, _389, u_lantern, u_lanternSmplr).x, held_at(param_13, param_14, param_15, _389, u_lantern, u_lanternSmplr).x)));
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
            seen += mix(mix(past(param_16, param_17, param_18, param_19, _389, u_lantern, u_lanternSmplr), past(param_20, param_21, param_22, param_23, _389, u_lantern, u_lanternSmplr), f.x), mix(past(param_24, param_25, param_26, param_27, _389, u_lantern, u_lanternSmplr), past(param_28, param_29, param_30, param_31, _389, u_lantern, u_lanternSmplr), f.x), f.y);
        }
    }
    return (seen / 9.0) * through;
}

static inline __attribute__((always_inline))
float lamp_seen(thread const float3& dir, thread const float& d, constant Uniforms& _389, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float3 param = dir;
    float param_1 = d;
    int param_2 = 0;
    float param_3 = 16.0;
    return map_seen(param, param_1, param_2, param_3, _389, u_lantern, u_lanternSmplr);
}

static inline __attribute__((always_inline))
float3 stained(thread const float3& dir, thread const float& d, thread const int& map, thread const float& far, constant Uniforms& _389, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    if (_389.u_snow.z < 0.5)
    {
        return float3(1.0);
    }
    float3 param = dir;
    float2 param_1 = floor(toward_at(param, _389) + float2(0.5));
    int param_2 = map;
    int param_3 = 1;
    float4 t = map_at(param_1, param_2, param_3, _389, u_lantern, u_lanternSmplr);
    float2 param_4 = t.xy;
    float pane = sixteen(param_4);
    bool _994 = pane < 0.999000012874603271484375;
    bool _1003;
    if (_994)
    {
        _1003 = d > ((pane * far) + 0.0500000007450580596923828125);
    }
    else
    {
        _1003 = _994;
    }
    float3 _1004;
    if (_1003)
    {
        float2 param_5 = t.zw;
        _1004 = dye(param_5);
    }
    else
    {
        _1004 = float3(1.0);
    }
    return _1004;
}

static inline __attribute__((always_inline))
float3 lamps(thread const float3& p, thread const float3& n, thread bool& loose, constant Uniforms& _389, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float3 sum = float3(0.0);
    float _1081;
    for (int i = 0; i < 6; i++)
    {
        float4 at = _389.u_lamps[2 * i];
        float4 colour = _389.u_lamps[(2 * i) + 1];
        float3 to = at.xyz - p;
        float d = length(to);
        if (d >= at.w)
        {
            continue;
        }
        float3 toward = to / float3(fast::max(d, 0.001000000047497451305389404296875));
        float square = fast::max(dot(n, toward), 0.0);
        if ((_389.u_shade.x > 0.5) && (!loose))
        {
            float3 param = -toward;
            float param_1 = d;
            float3 param_2 = n;
            int param_3 = i + 1;
            float param_4 = colour.w;
            _1081 = lamp_soft(param, param_1, param_2, param_3, param_4, _389, u_lantern, u_lanternSmplr);
        }
        else
        {
            float3 param_5 = -toward;
            float param_6 = d - (0.20000000298023223876953125 * (1.0 - square));
            int param_7 = i + 1;
            float param_8 = colour.w;
            _1081 = map_seen(param_5, param_6, param_7, param_8, _389, u_lantern, u_lanternSmplr);
        }
        float seen = _1081;
        float3 param_9 = -toward;
        float param_10 = d;
        int param_11 = i + 1;
        float param_12 = colour.w;
        sum += ((((colour.xyz * powr(1.0 - (d / at.w), 1.7000000476837158203125)) * seen) * (0.3400000035762786865234375 + (0.660000026226043701171875 * square))) * stained(param_9, param_10, param_11, param_12, _389, u_lantern, u_lanternSmplr));
    }
    return sum;
}

static inline __attribute__((always_inline))
float3 lit(thread const float3& p, thread const float3& n, thread const float3& albedo, thread bool& loose, constant Uniforms& _389, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_moon, sampler u_moonSmplr, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float3 param = p + (n * 0.300000011920928955078125);
    float3 param_1 = n;
    float4 around = probes(param, param_1, _389, u_probes, u_probesSmplr);
    if (_389.u_shade.x > 0.5)
    {
        float3 param_2 = p;
        float3 param_3 = n;
        around *= unshut(param_2, param_3, _389, u_lantern, u_lanternSmplr);
    }
    float facing = fast::max(dot(n, _389.u_toward.xyz), 0.0);
    float _3264;
    if (facing > 0.0)
    {
        float _3273;
        if ((_389.u_shade.x > 0.5) && (!loose))
        {
            float3 param_4 = p;
            float3 param_5 = n;
            float _3280 = sun_seen(param_4, param_5, _389, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr);
            _3273 = _3280;
        }
        else
        {
            float3 param_6 = p;
            _3273 = moon_seen(param_6, _389, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr);
        }
        _3264 = _3273 * facing;
    }
    else
    {
        _3264 = 0.0;
    }
    float direct = _3264;
    if (_389.u_toward.w > 0.0)
    {
        float2 param_7 = p.xy;
        direct *= (1.0 - (_389.u_toward.w * cloud(param_7, _389)));
    }
    float3 param_8 = p;
    float3 moon = ((float3(0.300000011920928955078125, 0.4199999868869781494140625, 0.7200000286102294921875) * _389.u_mood.y) * ((_389.u_open.xyz * (0.4000000059604644775390625 * around.w)) + ((_389.u_direct.xyz * (0.60000002384185791015625 * direct)) * moon_stained(param_8, _389, u_moon, u_moonSmplr).xyz))) * _389.u_sky.xyz;
    float3 to = _389.u_light.xyz - p;
    float d = length(to);
    float reach = fast::max(1.0 - (d / fast::max(_389.u_light.w, 0.001000000047497451305389404296875)), 0.0);
    float3 lamp = float3(0.0);
    if (reach > 0.0)
    {
        float3 toward = to / float3(fast::max(d, 0.001000000047497451305389404296875));
        float square = fast::max(dot(n, toward), 0.0);
        float _3374;
        if ((_389.u_shade.x > 0.5) && (!loose))
        {
            float3 param_9 = -toward;
            float param_10 = d;
            float3 param_11 = n;
            int param_12 = 0;
            float param_13 = 16.0;
            _3374 = lamp_soft(param_9, param_10, param_11, param_12, param_13, _389, u_lantern, u_lanternSmplr);
        }
        else
        {
            float3 param_14 = -toward;
            float param_15 = d - (0.20000000298023223876953125 * (1.0 - square));
            _3374 = lamp_seen(param_14, param_15, _389, u_lantern, u_lanternSmplr);
        }
        float seen = _3374;
        float3 param_16 = -toward;
        float param_17 = d;
        int param_18 = 0;
        float param_19 = 16.0;
        lamp = ((((float3(2.2999999523162841796875, 1.37999999523162841796875, 0.60000002384185791015625) * _389.u_lamp.xyz) * powr(reach, 1.7000000476837158203125)) * ((0.119999997317790985107421875 * around.w) + (0.87999999523162841796875 * seen))) * (0.3400000035762786865234375 + (0.660000026226043701171875 * square))) * stained(param_16, param_17, param_18, param_19, _389, u_lantern, u_lanternSmplr);
    }
    float3 dread = float3(0.1599999964237213134765625, 0.0, 0.0) * _389.u_mood.z;
    float3 param_20 = p;
    float3 param_21 = n;
    return albedo * ((((moon + lamp) + lamps(param_20, param_21, loose, _389, u_lantern, u_lanternSmplr)) + dread) + (around.xyz * 1.7999999523162841796875));
}

static inline __attribute__((always_inline))
float3 iso(thread const float3& p, constant Uniforms& _389)
{
    float2 param = p.xy;
    float2 q = unturned(param, _389);
    float right = (q.x - q.y) * 0.707106769084930419921875;
    float away = (q.x + q.y) * 0.707106769084930419921875;
    float depth = ((((away * 0.865999996662139892578125) - (p.z * 0.5)) - _389.u_mood.w) / 40.0) * _389.u_tall.z;
    return float3(float2(right, (away * 0.5) + (p.z * 0.865999996662139892578125)) * _389.u_player.w, depth);
}

static inline __attribute__((always_inline))
float opened(thread const float3& p, constant Uniforms& _389)
{
    float within = 1.0 - smoothstep(_389.u_hole.z - fast::min(2.5, _389.u_hole.z * 0.4000000059604644775390625), _389.u_hole.z, length(p.xy - _389.u_hole.xy));
    return (_389.u_air.x * within) * smoothstep(_389.u_hole.w, _389.u_hole.w + 1.0, p.z);
}

static inline __attribute__((always_inline))
float damp(thread const float2& p, constant Uniforms& _389, texture2d<float> u_moon, sampler u_moonSmplr)
{
    int2 at = int2(floor(p / float2(0.125))) - int2(_389.u_window.xy);
    bool _1628 = any(at < int2(0));
    bool _1636;
    if (!_1628)
    {
        _1636 = any(at >= moon_size(_389, u_moon, u_moonSmplr));
    }
    else
    {
        _1636 = _1628;
    }
    if (_1636)
    {
        return 0.0;
    }
    int2 param = at;
    return u_moon.read(uint2(held(param, _389, u_moon, u_moonSmplr)), 0).w;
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
bool splashes(thread const float2& p, constant Uniforms& _389)
{
    bool _1689 = _389.u_open.w > 0.4000000059604644775390625;
    bool _1699;
    if (_1689)
    {
        float2 param = p;
        float param_1 = _389.u_open.w;
        _1699 = puddles(param, param_1) > 0.20000000298023223876953125;
    }
    else
    {
        _1699 = _1689;
    }
    return _1699;
}

static inline __attribute__((always_inline))
float bank(thread float2& p, constant Uniforms& _389)
{
    float t = _389.u_mood.x;
    p -= (_389.u_wind.zw * 0.4000000059604644775390625);
    float2 param = (p * 0.300000011920928955078125) + (float2(0.1599999964237213134765625, 0.0500000007450580596923828125) * t);
    float2 param_1 = (p * 0.949999988079071044921875) - (float2(0.0500000007450580596923828125, 0.10999999940395355224609375) * t);
    return smoothstep(0.4600000083446502685546875, 0.800000011920928955078125, (_noise(param) * 0.699999988079071044921875) + (_noise(param_1) * 0.300000011920928955078125));
}

static inline __attribute__((always_inline))
float3 mist(thread const float3& c, thread const float3& p, constant Uniforms& _389, texture2d<float> u_moon, sampler u_moonSmplr, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float t = _389.u_mood.x;
    float up = p.z - _389.u_span.w;
    float2 param = p.xy;
    float _3634 = bank(param, _389);
    float low = _3634 * (1.0 - smoothstep(0.1500000059604644775390625, 1.10000002384185791015625, up));
    float2 param_1 = ((((p.xy - (_389.u_wind.zw * 0.4000000059604644775390625)) + float2(up * 0.699999988079071044921875)) * 0.10999999940395355224609375) - (float2(0.04500000178813934326171875, 0.0199999995529651641845703125) * t)) + float2(31.0);
    float high = smoothstep(0.5, 0.89999997615814208984375, _noise(param_1)) * (1.0 - smoothstep(1.0, 3.5, up));
    float _3670;
    if (_389.u_tall.w > 0.5)
    {
        float3 param_2 = p + float3(0.0, 0.0, 0.300000011920928955078125);
        float3 param_3 = float3(0.0, 0.0, 1.0);
        _3670 = probes(param_2, param_3, _389, u_probes, u_probesSmplr).w;
    }
    else
    {
        _3670 = 1.0;
    }
    float under = _3670;
    float2 param_4 = p.xy;
    return c + ((((((float3(0.054999999701976776123046875, 0.085000000894069671630859375, 0.125) * _389.u_mood.y) * (low + (high * 0.550000011920928955078125))) * (1.0 + (1.60000002384185791015625 * damp(param_4, _389, u_moon, u_moonSmplr)))) * _389.u_sky.xyz) * _389.u_lamp.w) * under);
}

static inline __attribute__((always_inline))
float2 turned(thread const float2& v, constant Uniforms& _389)
{
    return float2((v.x * _389.u_turn.x) - (v.y * _389.u_turn.y), (v.x * _389.u_turn.y) + (v.y * _389.u_turn.x));
}

static inline __attribute__((always_inline))
float3 lamplit(thread const float3& c, thread const float3& p, constant Uniforms& _389, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_fog, sampler u_fogSmplr)
{
    if (_389.u_light.w <= 0.0)
    {
        return c;
    }
    float2 param = float2(1.22399997711181640625);
    float2 slant = turned(param, _389);
    float up = p.z - _389.u_span.w;
    float2 g = p.xy + (slant * up);
    float2 off = abs((g - _389.u_light.xy) - ((slant * 2.0) * 0.5));
    if ((fast::max(off.x, off.y) > 12.700000762939453125) || (up >= 2.0))
    {
        return c;
    }
    float4 at = u_fog.sample(u_fogSmplr, (g / float2(26.40000152587890625)), level(0.0));
    float h = (fast::max(up, 0.0) / 2.0) * 4.0;
    int i = int(h);
    float _3563;
    if (i < 3)
    {
        _3563 = at[i + 1];
    }
    else
    {
        _3563 = 0.0;
    }
    float s = mix(at[i], _3563, h - float(i));
    float3 from = p - _389.u_light.xyz;
    float d = fast::max(length(from), 0.001000000047497451305389404296875);
    float2 param_1 = g;
    float _3596 = bank(param_1, _389);
    float3 param_2 = from / float3(d);
    float param_3 = d;
    int param_4 = 0;
    float param_5 = 16.0;
    return c + (((((((float3(1.0, 0.699999988079071044921875, 0.4199999868869781494140625) * s) * s) * 1.10000002384185791015625) * (0.60000002384185791015625 + (0.800000011920928955078125 * _3596))) * _389.u_lamp.xyz) * _389.u_lamp.w) * stained(param_2, param_3, param_4, param_5, _389, u_lantern, u_lanternSmplr));
}

static inline __attribute__((always_inline))
float3 grade(thread float3& c, thread const float& depth, thread const float& fade, constant Uniforms& _389)
{
    float far = smoothstep(0.02999999932944774627685546875, 0.2599999904632568359375, depth);
    float near = smoothstep(0.0, -0.180000007152557373046875, depth);
    float grey = dot(c, float3(0.300000011920928955078125, 0.550000011920928955078125, 0.1500000059604644775390625));
    c = mix(c, (((float3(0.02999999932944774627685546875, 0.0579999983310699462890625, 0.100000001490116119384765625) * _389.u_mood.y) * _389.u_air.w) + (float3(0.300000011920928955078125, 0.4199999868869781494140625, 0.62000000476837158203125) * grey)) * _389.u_sky.xyz, float3(far * 0.64999997615814208984375));
    c = fast::max(mix(float3(grey), c, float3(1.0 + (near * 0.300000011920928955078125))), float3(0.0)) * (1.0 - (near * 0.119999997317790985107421875));
    float3 past_1 = float3(0.085000000894069671630859375, 0.085000000894069671630859375, 0.078000001609325408935546875) + (float3(0.980000019073486328125, 0.949999988079071044921875, 0.839999973773956298828125) * dot(c, float3(0.300000011920928955078125, 0.550000011920928955078125, 0.1500000059604644775390625)));
    return mix(c, past_1, float3(_389.u_fx.x * fade));
}

static inline __attribute__((always_inline))
float2 waves(thread const float2& p, thread const float& t)
{
    float2 slope = float2(0.0);
    for (int i = 0; i < 5; i++)
    {
        float4 w = _1545[i];
        float2 param = (p * 0.449999988079071044921875) + float2(float(i) * 7.30000019073486328125);
        float bend = 1.60000002384185791015625 * _noise(param);
        slope += ((w.xy * _1553[i]) * cos((((dot(w.xy, p) * w.z) - (w.w * t)) + bend) + (float(i) * 1.89999997615814208984375)));
    }
    return slope;
}

static inline __attribute__((always_inline))
float3 rings(thread const float2& p, constant Uniforms& _389)
{
    float3 sum = float3(0.0);
    for (int i = 0; i < int(_389.u_snow.w); i++)
    {
        float4 r = _389.u_rings[i];
        float2 off = p - r.xy;
        float d = length(off);
        float behind_1 = (r.z * 1.5) - d;
        bool _1738 = (behind_1 < 0.0) || (behind_1 > 1.60000002384185791015625);
        bool _1753;
        if (!_1738)
        {
            bool _1744 = r.w < 0.0;
            bool _1752;
            if (_1744)
            {
                float2 param = r.xy;
                _1752 = !splashes(param, _389);
            }
            else
            {
                _1752 = _1744;
            }
            _1753 = _1752;
        }
        else
        {
            _1753 = _1738;
        }
        if (_1753)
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
float3 afloat(thread float2& px, constant Uniforms& _389)
{
    px = (px + _389.u_view.xy) / float2(_389.u_player.w);
    float away = 2.0 * (px.y - (-0.17319999635219573974609375));
    float2 param = float2(away + px.x, away - px.x) * 0.707106769084930419921875;
    return float3(turned(param, _389), -0.20000000298023223876953125);
}

static inline __attribute__((always_inline))
float in_mirror(thread const float& sheet, thread const float& depth, constant Uniforms& _389)
{
    return sheet - ((0.00150000001303851604461669921875 + (0.001000000047497451305389404296875 * (1.0 - fast::clamp(depth, 0.0, 1.0)))) * _389.u_span.z);
}

static inline __attribute__((always_inline))
float4 to_clip(thread const float3& iso_px, constant Uniforms& _389)
{
    return float4((((iso_px.xy - _389.u_view.xy) / _389.u_view.zw) * 2.0) - float2(1.0), iso_px.z, 1.0);
}

vertex main0_out main0(main0_in in [[stage_in]], constant Uniforms& _389 [[buffer(0)]], texture2d<float> tex0 [[texture(0)]], texture2d<float> u_lantern [[texture(1)]], texture2d<float> u_moon [[texture(2)]], texture2d<float> u_probes [[texture(3)]], texture2d<float> u_fog [[texture(4)]], sampler tex0Smplr [[sampler(0)]], sampler u_lanternSmplr [[sampler(1)]], sampler u_moonSmplr [[sampler(2)]], sampler u_probesSmplr [[sampler(3)]], sampler u_fogSmplr [[sampler(4)]])
{
    main0_out out = {};
    bool loose = false;
    float2 cell = fast::clamp(float2(in.corner.x + 0.5, 1.0 - in.corner.y), float2(0.015625, 0.009615384973585605621337890625), float2(0.984375, 0.990384638309478759765625));
    float ch = mod(in.style.x, 1024.0);
    out.v_uv = ((float2(mod(ch, 16.0), floor(ch / 16.0) - 2.0) + cell) / float2(int2(tex0.get_width(), tex0.get_height()))) * float2(32.0, 52.0);
    float2 shape = float2((in.corner.x * 32.0) / 52.0, in.corner.y) * in.style.y;
    out.v_shown = 1.0;
    bool puff = _389.u_grid.w > 4.5;
    if (puff)
    {
        out.v_shown = mod(floor(in.style.x / 1024.0), 64.0) / 63.0;
        shape.y -= (in.style.y * 0.5);
    }
    float t = _389.u_mood.x;
    float wind = ((sin(((t * 1.39999997615814208984375) + (in.pos.x * 0.60000002384185791015625)) + (in.pos.y * 0.4000000059604644775390625)) * 0.60000002384185791015625) + (sin(((t * 3.099999904632568359375) + (in.pos.x * 1.89999997615814208984375)) - in.pos.y) * 0.25)) + (sin((t * 0.310000002384185791015625) + (in.pos.y * 0.12999999523162841796875)) * 0.699999988079071044921875);
    float angle = in.style.z;
    float tall = 1.0;
    float3 stands = in.pos;
    bool _4104 = _389.u_plants.z > 0.5;
    bool _4110;
    if (_4104)
    {
        _4110 = in.style.w > 0.0;
    }
    else
    {
        _4110 = _4104;
    }
    bool plant = _4110;
    if (!plant)
    {
        angle += (fast::max(in.style.w, 0.0) * wind);
    }
    bool _4123 = !plant;
    bool _4131;
    if (_4123)
    {
        _4131 = any(_389.u_wind.xy != float2(0.0));
    }
    else
    {
        _4131 = _4123;
    }
    bool _4137;
    if (_4131)
    {
        _4137 = in.style.w > 0.0;
    }
    else
    {
        _4137 = _4131;
    }
    if (_4137)
    {
        float2 param = (in.pos.xy - (_389.u_wind.zw * 1.60000002384185791015625)) * 0.2199999988079071044921875;
        float gust_1 = _noise(param);
        float2 param_1 = _389.u_wind.xy;
        float2 blows = unturned(param_1, _389);
        float across = ((blows.x - blows.y) * 0.707099974155426025390625) + ((0.25 * (blows.x + blows.y)) * 0.707099974155426025390625);
        angle += (in.style.w * ((wind * length(blows)) - (across * (0.60000002384185791015625 + ((4.0 * gust_1) * gust_1)))));
    }
    float2 off = in.pos.xy - _389.u_player.xy;
    float2 param_2 = off;
    float2 lies = unturned(param_2, _389);
    float near = fast::max(1.0 - (length(off) / 0.75), 0.0);
    float over_1 = in.pos.z - _389.u_span.w;
    bool _4217 = (!plant) && (over_1 < 0.800000011920928955078125);
    bool _4223;
    if (_4217)
    {
        _4223 = in.style.w > 0.0;
    }
    else
    {
        _4223 = _4217;
    }
    if (_4223)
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
        float3 lean = leaning(param_3, param_4, param_5, _389);
        float3 param_6 = float3(in.pos.xy, in.pos.z - up);
        float3 _4281 = lean;
        float2 _4283 = _4281.xy + (trodden(param_6, _389) * smoothstep(0.02999999932944774627685546875, 0.100000001490116119384765625, in.style.w));
        lean.x = _4283.x;
        lean.y = _4283.y;
        push = lean.z;
        stands += ((fast::normalize(float3(lean.xy * (1.0 + (0.100000001490116119384765625 * up)), 1.0)) - float3(0.0, 0.0, 1.0)) * up);
        float3 stem = fast::normalize(float3(lean.xy * (1.0 + (0.20000000298023223876953125 * up)), 1.0));
        float2 param_7 = stem.xy;
        float2 level0 = unturned(param_7, _389);
        float2 shown = float2((level0.x - level0.y) * 0.707099974155426025390625, ((level0.x + level0.y) * 0.3535499870777130126953125) + (stem.z * 0.865999996662139892578125));
        angle += precise::atan2(-shown.x, shown.y);
        if (leaf)
        {
            float2 param_8 = (in.pos.xy * 53.0) + float2(in.pos.z);
            float _4361 = hash(param_8);
            float own = _4361;
            float shake = fast::min(length(_389.u_plants.xy), 1.5) * (0.25 + fast::max(push, 0.0));
            angle += ((sin((t * (5.0 + (4.0 * own))) + (own * 40.0)) * 0.3499999940395355224609375) * shake);
            stands.z += ((sin((t * (5.0 + (4.0 * own))) + (own * 70.0)) * 0.02999999932944774627685546875) * shake);
        }
        else
        {
            tall = fast::clamp(length(shown) / 0.865999996662139892578125, 0.20000000298023223876953125, 1.25);
        }
    }
    bool _4412 = _389.u_grid.w < 0.5;
    bool _4418;
    if (_4412)
    {
        _4418 = _389.u_grid.z < 0.5;
    }
    else
    {
        _4418 = _4412;
    }
    bool _4424;
    if (_4418)
    {
        _4424 = _389.u_snow.x > 0.0;
    }
    else
    {
        _4424 = _4418;
    }
    bool _4430;
    if (_4424)
    {
        _4430 = in.style.w >= 0.0;
    }
    else
    {
        _4430 = _4424;
    }
    float _4431;
    if (_4430)
    {
        float3 param_9 = in.pos;
        float3 param_10 = float3(0.0, 0.0, 1.0);
        _4431 = _389.u_snow.x * open_sky(param_9, param_10, _389, u_probes, u_probesSmplr);
    }
    else
    {
        _4431 = 0.0;
    }
    float white = _4431;
    float2 param_11 = in.pos.xy * 53.0;
    float _4459 = hash(param_11);
    float snow = (white * mix(0.25, 1.0, fast::max(in.corner.y, smoothstep(0.20000000298023223876953125, 1.5, over_1)))) * smoothstep(-0.20000000298023223876953125, 0.300000011920928955078125, (_389.u_snow.x * 1.2999999523162841796875) - _4459);
    float3 _4465;
    if (plant)
    {
        _4465 = in.color * (1.0 + (0.449999988079071044921875 * push));
    }
    else
    {
        _4465 = in.color;
    }
    float3 own_1 = mix(_4465, float3(0.62000000476837158203125, 0.680000007152557373046875, 0.7799999713897705078125), float3(fast::clamp(snow, 0.0, 1.0)));
    loose = true;
    float3 _4489;
    if (in.style.w < 0.0)
    {
        _4489 = in.color;
    }
    else
    {
        float3 param_12 = in.pos;
        float3 param_13 = float3(0.0, 0.0, 1.0);
        float3 param_14 = own_1;
        _4489 = lit(param_12, param_13, param_14, loose, _389, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr, u_probes, u_probesSmplr) * 1.5;
    }
    out.v_color = _4489;
    float3 param_15 = in.pos;
    float3 param_16 = _389.u_player.xyz + float3(0.0, 0.0, 0.89999997615814208984375);
    float2 from_player = (iso(param_15, _389).xy - iso(param_16, _389).xy) / float2(_389.u_player.w);
    float hole = 1.0 - smoothstep(2.0, 3.599999904632568359375, length(from_player * float2(0.85000002384185791015625, 1.0)) / fast::max(_389.u_fx.y, 1.0));
    bool _4535 = _389.u_fx.y > 0.5;
    bool _4542;
    if (_4535)
    {
        _4542 = in.style.w > (-2.0);
    }
    else
    {
        _4542 = _4535;
    }
    bool _4548;
    if (_4542)
    {
        _4548 = _389.u_grid.w < 2.5;
    }
    else
    {
        _4548 = _4542;
    }
    float _4552;
    if (_4548 && (over_1 > 0.89999997615814208984375))
    {
        _4552 = 1.0 - smoothstep(0.300000011920928955078125, 0.699999988079071044921875, lies.x + lies.y);
    }
    else
    {
        _4552 = 0.0;
    }
    hole *= _4552;
    float peak = fast::max(out.v_color.x, fast::max(out.v_color.y, out.v_color.z));
    float2 param_17 = (in.pos.xy * 91.0) + float2(in.pos.z);
    float _4593 = hash(param_17);
    float size = smoothstep(0.01200000010430812835693359375, 0.02999999932944774627685546875, peak) * smoothstep((hole * 1.25) - 0.25, hole * 1.25, _4593);
    size *= (1.0 - _389.u_turn.z);
    bool _4603 = _389.u_air.x > 0.0;
    bool _4609;
    if (_4603)
    {
        _4609 = _389.u_grid.w < 0.5;
    }
    else
    {
        _4609 = _4603;
    }
    if (_4609)
    {
        float2 param_18 = (in.pos.xy * 57.0) + float2(in.pos.z);
        float _4621 = hash(param_18);
        float3 param_19 = in.pos;
        size *= smoothstep(-0.0500000007450580596923828125, 0.0500000007450580596923828125, _4621 - opened(param_19, _389));
    }
    if ((_389.u_grid.w > 3.5) && (!puff))
    {
        bool _4639 = in.pos.z < 0.60000002384185791015625;
        bool _4647;
        if (_4639)
        {
            float2 param_20 = in.pos.xy;
            _4647 = damp(param_20, _389, u_moon, u_moonSmplr) > 0.980000019073486328125;
        }
        else
        {
            _4647 = _4639;
        }
        bool _4655;
        if (!_4647)
        {
            float2 param_21 = in.pos.xy;
            _4655 = splashes(param_21, _389);
        }
        else
        {
            _4655 = _4647;
        }
        size *= float(_4655);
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
    bool _4681 = _389.u_grid.w > 2.5;
    bool _4688;
    if (_4681)
    {
        _4688 = in.style.x == 124.0;
    }
    else
    {
        _4688 = _4681;
    }
    if (_4688)
    {
        shape.x *= 0.550000011920928955078125;
    }
    bool _4697 = _389.u_cell.x > 0.0;
    bool _4703;
    if (_4697)
    {
        _4703 = in.style.w > 0.0;
    }
    else
    {
        _4703 = _4697;
    }
    if (_4703)
    {
        shape.x *= _389.u_cell.x;
    }
    if ((in.style.w > 0.0) && (over_1 < 0.89999997615814208984375))
    {
        shape.y *= (1.0 - (0.3499999940395355224609375 * white));
    }
    bool _4729 = _389.u_fx.y > 0.5;
    bool _4735;
    if (_4729)
    {
        _4735 = in.style.w > 0.0;
    }
    else
    {
        _4735 = _4729;
    }
    if (_4735 && (over_1 < 0.89999997615814208984375))
    {
        shape *= (1.0 - ((0.60000002384185791015625 * (1.0 - smoothstep(0.60000002384185791015625, 1.60000002384185791015625, length(off) / fast::max(_389.u_fx.y, 1.0)))) * smoothstep(0.0, 0.300000011920928955078125, -(lies.x + lies.y))));
    }
    float s = sin(angle);
    float c = cos(angle);
    float3 param_22 = in.pos;
    float3 at = iso(param_22, _389);
    if (plant)
    {
        float3 param_23 = stands;
        float2 _4777 = iso(param_23, _389).xy;
        at.x = _4777.x;
        at.y = _4777.y;
    }
    if (in.style.w >= 0.0)
    {
        float3 param_24 = out.v_color;
        float3 param_25 = in.pos;
        float3 param_26 = mist(param_24, param_25, _389, u_moon, u_moonSmplr, u_probes, u_probesSmplr);
        float3 param_27 = in.pos;
        out.v_color = lamplit(param_26, param_27, _389, u_lantern, u_lanternSmplr, u_fog, u_fogSmplr);
    }
    if (_389.u_grid.z > 1.5)
    {
        out.v_color *= float3(0.36000001430511474609375, 0.4199999868869781494140625, 0.550000011920928955078125);
    }
    float3 param_28 = out.v_color;
    float param_29 = at.z * _389.u_tall.y;
    float param_30 = 0.819999992847442626953125;
    float3 _4815 = grade(param_28, param_29, param_30, _389);
    out.v_color = _4815;
    float3 _4830 = at;
    float2 _4832 = _4830.xy + ((float2x2(float2(c, s), float2(-s, c)) * shape) * _389.u_player.w);
    at.x = _4832.x;
    at.y = _4832.y;
    if (_389.u_grid.z > 1.5)
    {
        float3 param_31 = float3(in.pos.xy, -0.20000000298023223876953125);
        float line = iso(param_31, _389).y;
        at.y = fast::min((2.0 * line) - at.y, line);
        float2 param_32 = in.pos.xy;
        float param_33 = _389.u_mood.x;
        float2 param_34 = in.pos.xy;
        float2 param_35 = waves(param_32, param_33) + rings(param_34, _389).xy;
        float2 slope = unturned(param_35, _389);
        at.x += ((((slope.x - slope.y) * 0.550000011920928955078125) * _389.u_player.w) * fast::min(((line - at.y) / _389.u_player.w) * 2.0, 1.0));
        float2 param_36 = at.xy - _389.u_view.xy;
        float3 _4906 = afloat(param_36, _389);
        float3 param_37 = _4906;
        float sheet = (iso(param_37, _389).z * 0.5) + 0.5;
        float3 param_38 = float3(in.pos.xy, (-0.4000000059604644775390625) - in.pos.z);
        float param_39 = sheet;
        float param_40 = (iso(param_38, _389).z * 0.5) + 0.5;
        at.z = (in_mirror(param_39, param_40, _389) * 2.0) - 1.0;
    }
    float3 param_41 = at;
    out.gl_Position = to_clip(param_41, _389);
    out.gl_Position.z = (out.gl_Position.z + out.gl_Position.w) * 0.5;       // Adjust clip-space for Metal
    out.gl_Position.y = -(out.gl_Position.y);    // Invert Y-axis for Metal
    return out;
}

//@ glyph.frag 763b1e57f62ddf4c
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

//@ floating.vert 7896014f89a34a9d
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
    float4 u_span;
};

constant spvUnsafeArray<float4, 5> _1208 = spvUnsafeArray<float4, 5>({ float4(0.939999997615814208984375, 0.3400000035762786865234375, 0.89999997615814208984375, 0.699999988079071044921875), float4(0.2599999904632568359375, 0.9700000286102294921875, 2.2999999523162841796875, 1.2999999523162841796875), float4(-0.769999980926513671875, 0.63999998569488525390625, 3.400000095367431640625, 1.60000002384185791015625), float4(0.63999998569488525390625, -0.769999980926513671875, 4.599999904632568359375, 2.099999904632568359375), float4(-0.17000000178813934326171875, -0.980000019073486328125, 6.099999904632568359375, 2.400000095367431640625) });
constant spvUnsafeArray<float, 5> _1216 = spvUnsafeArray<float, 5>({ 0.0500000007450580596923828125, 0.064999997615814208984375, 0.054999999701976776123046875, 0.04500000178813934326171875, 0.02999999932944774627685546875 });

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
    float _247 = hash(param);
    float2 param_1 = i + float2(1.0, 0.0);
    float _254 = hash(param_1);
    float2 param_2 = i + float2(0.0, 1.0);
    float _262 = hash(param_2);
    float2 param_3 = i + float2(1.0);
    float _267 = hash(param_3);
    return mix(mix(_247, _254, f.x), mix(_262, _267, f.x), f.y);
}

static inline __attribute__((always_inline))
float2 waves(thread const float2& p, thread const float& t)
{
    float2 slope = float2(0.0);
    for (int i = 0; i < 5; i++)
    {
        float4 w = _1208[i];
        float2 param = (p * 0.449999988079071044921875) + float2(float(i) * 7.30000019073486328125);
        float bend = 1.60000002384185791015625 * _noise(param);
        slope += ((w.xy * _1216[i]) * cos((((dot(w.xy, p) * w.z) - (w.w * t)) + bend) + (float(i) * 1.89999997615814208984375)));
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
bool splashes(thread const float2& p, constant Uniforms& _286)
{
    bool _1353 = _286.u_open.w > 0.4000000059604644775390625;
    bool _1364;
    if (_1353)
    {
        float2 param = p;
        float param_1 = _286.u_open.w;
        _1364 = puddles(param, param_1) > 0.20000000298023223876953125;
    }
    else
    {
        _1364 = _1353;
    }
    return _1364;
}

static inline __attribute__((always_inline))
float3 rings(thread const float2& p, constant Uniforms& _286)
{
    float3 sum = float3(0.0);
    for (int i = 0; i < int(_286.u_snow.w); i++)
    {
        float4 r = _286.u_rings[i];
        float2 off = p - r.xy;
        float d = length(off);
        float behind = (r.z * 1.5) - d;
        bool _1403 = (behind < 0.0) || (behind > 1.60000002384185791015625);
        bool _1418;
        if (!_1403)
        {
            bool _1409 = r.w < 0.0;
            bool _1417;
            if (_1409)
            {
                float2 param = r.xy;
                _1417 = !splashes(param, _286);
            }
            else
            {
                _1417 = _1409;
            }
            _1418 = _1417;
        }
        else
        {
            _1418 = _1403;
        }
        if (_1418)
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
float2 turned(thread const float2& v, constant Uniforms& _286)
{
    return float2((v.x * _286.u_turn.x) - (v.y * _286.u_turn.y), (v.x * _286.u_turn.y) + (v.y * _286.u_turn.x));
}

static inline __attribute__((always_inline))
float2 unturned(thread const float2& v, constant Uniforms& _286)
{
    return float2((v.x * _286.u_turn.x) + (v.y * _286.u_turn.y), (v.y * _286.u_turn.x) - (v.x * _286.u_turn.y));
}

static inline __attribute__((always_inline))
float moon_face(thread const float2& q)
{
    float2 param = (q * 1.25) + float2(5.30000019073486328125, 1.89999997615814208984375);
    float seas = smoothstep(0.449999988079071044921875, 0.60000002384185791015625, _noise(param));
    return smoothstep(1.2999999523162841796875, 1.16999995708465576171875, length(q)) * (1.0 - (0.62000000476837158203125 * seas));
}

static inline __attribute__((always_inline))
int2 moon_size(constant Uniforms& _286, texture2d<float> u_moon, sampler u_moonSmplr)
{
    return int2(u_moon.get_width(), u_moon.get_height()) / int2(1, (_286.u_snow.z > 0.5) ? 2 : 1);
}

static inline __attribute__((always_inline))
int2 held(thread const int2& from, constant Uniforms& _286, texture2d<float> u_moon, sampler u_moonSmplr)
{
    return (from + int2(_286.u_window.zw)) % moon_size(_286, u_moon, u_moonSmplr);
}

static inline __attribute__((always_inline))
float tree_at(thread const int2& p, constant Uniforms& _286, texture2d<float> u_moon, sampler u_moonSmplr)
{
    int2 param = clamp(p - int2(_286.u_window.xy), int2(0), moon_size(_286, u_moon, u_moonSmplr) - int2(1));
    return u_moon.read(uint2(held(param, _286, u_moon, u_moonSmplr)), 0).z;
}

static inline __attribute__((always_inline))
float mirrored(thread const float2& q, constant Uniforms& _286, texture2d<float> u_moon, sampler u_moonSmplr)
{
    float2 at = (q / float2(0.125)) - float2(0.5);
    int2 i = int2(floor(at));
    float2 f = at - floor(at);
    int2 param = i;
    int2 param_1 = i + int2(1, 0);
    int2 param_2 = i + int2(0, 1);
    int2 param_3 = i + int2(1);
    return mix(mix(tree_at(param, _286, u_moon, u_moonSmplr), tree_at(param_1, _286, u_moon, u_moonSmplr), f.x), mix(tree_at(param_2, _286, u_moon, u_moonSmplr), tree_at(param_3, _286, u_moon, u_moonSmplr), f.x), f.y);
}

static inline __attribute__((always_inline))
float2 slanted(thread const float3& p, constant Uniforms& _286)
{
    return p.xy - ((_286.u_toward.xy / float2(_286.u_toward.z)) * (p.z - _286.u_span.y));
}

static inline __attribute__((always_inline))
float sixteen(thread const float2& rg)
{
    return ((rg.x * 65280.0) + (rg.y * 255.0)) / 65535.0;
}

static inline __attribute__((always_inline))
float under_moon(thread const int2& at, thread const float& z, constant Uniforms& _286, texture2d<float> u_moon, sampler u_moonSmplr)
{
    int2 param = at;
    float2 param_1 = u_moon.read(uint2(held(param, _286, u_moon, u_moonSmplr)), 0).xy;
    float low = (sixteen(param_1) * _286.u_tall.x) + _286.u_span.x;
    return smoothstep(-0.300000011920928955078125, -0.0599999986588954925537109375, z - low);
}

static inline __attribute__((always_inline))
float world_seen(thread const float3& p, constant Uniforms& _286, texture2d<float> u_moon, sampler u_moonSmplr)
{
    float3 param = p;
    float2 at = (slanted(param, _286) / float2(0.125)) - float2(0.5);
    int2 i = int2(floor(at)) - int2(_286.u_window.xy);
    bool _954 = any(i < int2(0));
    bool _964;
    if (!_954)
    {
        _964 = any((i + int2(1)) >= moon_size(_286, u_moon, u_moonSmplr));
    }
    else
    {
        _964 = _954;
    }
    if (_964)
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
    return mix(mix(under_moon(param_1, param_2, _286, u_moon, u_moonSmplr), under_moon(param_3, param_4, _286, u_moon, u_moonSmplr), f.x), mix(under_moon(param_5, param_6, _286, u_moon, u_moonSmplr), under_moon(param_7, param_8, _286, u_moon, u_moonSmplr), f.x), f.y);
}

static inline __attribute__((always_inline))
float4 cast_at(thread const int2& at, constant Uniforms& _286, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float3 param = float3(_286.u_fx.zw, _286.u_span.w);
    float2 middle = slanted(param, _286);
    if (any(abs(float2(at) - (middle / float2(0.0625))) > float2(254.0)))
    {
        return float4(0.0);
    }
    return u_lantern.read(uint2(int2(mod(float2(at), float2(512.0)))), 0);
}

static inline __attribute__((always_inline))
float past_smoke(thread const float4& texel, thread const float& z, constant Uniforms& _286)
{
    float high = (texel.w * _286.u_tall.x) + _286.u_span.x;
    return 1.0 - (texel.z * smoothstep(0.300000011920928955078125, -0.300000011920928955078125, z - high));
}

static inline __attribute__((always_inline))
float moon_seen(thread const float3& p, constant Uniforms& _286, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_moon, sampler u_moonSmplr)
{
    float3 param = p;
    float seen = world_seen(param, _286, u_moon, u_moonSmplr);
    if ((_286.u_shade.x < 0.5) || (seen <= 0.0))
    {
        return seen;
    }
    float3 param_1 = p;
    int2 param_2 = int2(floor(slanted(param_1, _286) / float2(0.0625)));
    float4 t = cast_at(param_2, _286, u_lantern, u_lanternSmplr);
    float2 param_3 = t.xy;
    float4 param_4 = t;
    float param_5 = p.z;
    return (seen * smoothstep(-0.20000000298023223876953125, -0.0500000007450580596923828125, (p.z - (sixteen(param_3) * _286.u_tall.x)) - _286.u_span.x)) * past_smoke(param_4, param_5, _286);
}

static inline __attribute__((always_inline))
float2 map_size(constant Uniforms& _286)
{
    return float2(256.0, 64.0) * ((_286.u_shade.x > 0.5) ? 2.0 : 1.0);
}

static inline __attribute__((always_inline))
float2 toward_at(thread const float3& dir, constant Uniforms& _286)
{
    return (float2(precise::atan2(dir.y, dir.x) / 6.283185482025146484375, 0.5 + ((0.5 * sign(dir.z)) * sqrt(abs(dir.z)))) * map_size(_286)) - float2(0.5);
}

static inline __attribute__((always_inline))
int2 block(thread const int& map, constant Uniforms& _286, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    int across = int2(u_lantern.get_width(), u_lantern.get_height()).x / 512;
    return int2((map % across) * 512, int(_286.u_air.z) + ((map / across) * 288));
}

static inline __attribute__((always_inline))
float4 map_at(thread const float2& at, thread const int& map, thread const int& panes, constant Uniforms& _286, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float2 size = map_size(_286);
    int2 p = int2(int(mod(at.x, size.x)), int(fast::clamp(at.y, 0.0, size.y - 1.0)));
    int param = map;
    return u_lantern.read(uint2(((block(param, _286, u_lantern, u_lanternSmplr) + p) + int2(0, panes * 128))), 0);
}

static inline __attribute__((always_inline))
float2 held_at(thread const float2& at, thread const int& map, thread const float& far, constant Uniforms& _286, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float2 param = at;
    int param_1 = map;
    int param_2 = 0;
    float4 t = map_at(param, param_1, param_2, _286, u_lantern, u_lanternSmplr);
    float2 param_3 = t.xy;
    float2 param_4 = t.zw;
    return float2(sixteen(param_3), sixteen(param_4)) * far;
}

static inline __attribute__((always_inline))
float past(thread const float2& at, thread const float& d, thread const int& map, thread const float& far, constant Uniforms& _286, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float2 param = at;
    int param_1 = map;
    float param_2 = far;
    float b = held_at(param, param_1, param_2, _286, u_lantern, u_lanternSmplr).x;
    return 1.0 - smoothstep(b + 0.0500000007450580596923828125, b + 0.300000011920928955078125, d);
}

static inline __attribute__((always_inline))
float map_seen(thread const float3& dir, thread const float& d, thread const int& map, thread const float& far, constant Uniforms& _286, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float3 param = dir;
    float2 at = toward_at(param, _286);
    float2 mid = floor(at + float2(0.5));
    float2 param_1 = mid;
    int param_2 = map;
    float param_3 = far;
    float2 here = held_at(param_1, param_2, param_3, _286, u_lantern, u_lanternSmplr);
    bool _609 = here.y < (far * 0.999000012874603271484375);
    bool _617;
    if (_609)
    {
        _617 = d > (here.y + 0.0500000007450580596923828125);
    }
    else
    {
        _617 = _609;
    }
    float through = _617 ? 0.4000000059604644775390625 : 1.0;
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
    float b = fast::min(here.x, fast::min(fast::min(held_at(param_4, param_5, param_6, _286, u_lantern, u_lanternSmplr).x, held_at(param_7, param_8, param_9, _286, u_lantern, u_lanternSmplr).x), fast::min(held_at(param_10, param_11, param_12, _286, u_lantern, u_lanternSmplr).x, held_at(param_13, param_14, param_15, _286, u_lantern, u_lanternSmplr).x)));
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
            seen += mix(mix(past(param_16, param_17, param_18, param_19, _286, u_lantern, u_lanternSmplr), past(param_20, param_21, param_22, param_23, _286, u_lantern, u_lanternSmplr), f.x), mix(past(param_24, param_25, param_26, param_27, _286, u_lantern, u_lanternSmplr), past(param_28, param_29, param_30, param_31, _286, u_lantern, u_lanternSmplr), f.x), f.y);
        }
    }
    return (seen / 9.0) * through;
}

static inline __attribute__((always_inline))
float lamp_seen(thread const float3& dir, thread const float& d, constant Uniforms& _286, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float3 param = dir;
    float param_1 = d;
    int param_2 = 0;
    float param_3 = 16.0;
    return map_seen(param, param_1, param_2, param_3, _286, u_lantern, u_lanternSmplr);
}

static inline __attribute__((always_inline))
float3 glints(thread const float3& p, thread const float3& n, thread const float3& view, thread const float& sharp, constant Uniforms& _286, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float3 sum = float3(0.0);
    for (int i = 0; i < 6; i++)
    {
        float4 at = _286.u_lamps[2 * i];
        float4 colour = _286.u_lamps[(2 * i) + 1];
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
            float2 param_1 = toward_at(param, _286);
            float param_2 = d;
            int param_3 = i + 1;
            float param_4 = colour.w;
            sum += ((colour.xyz * shine) * past(param_1, param_2, param_3, param_4, _286, u_lantern, u_lanternSmplr));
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
float4 fine_probes(thread const float3& p, constant Uniforms& _286, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float3 at = ((p - float3(0.0, 0.0, _286.u_shade.z)) / float3(0.5, 0.5, 0.60000002384185791015625)) - float3(0.5);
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
float4 deep_probes(thread const float3& p, constant Uniforms& _286, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float3 at = ((p - float3(0.0, 0.0, _286.u_shade.w)) / float3(2.0)) - float3(0.5);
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
float4 probes(thread const float3& p, thread const float3& n, constant Uniforms& _286, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float inside = 1.0 - smoothstep(10.0, 11.5, length(p.xy - _286.u_fx.zw));
    float4 none = float4(0.0, 0.0, 0.0, 1.0);
    if (_286.u_tall.w < 0.5)
    {
        float4 _1774;
        if (inside <= 0.0)
        {
            _1774 = none;
        }
        else
        {
            float3 param = p;
            _1774 = mix(none, fine_probes(param, _286, u_probes, u_probesSmplr), float4(inside));
        }
        return _1774;
    }
    inside *= (1.0 - smoothstep(2.5, 3.2999999523162841796875, p.z - _286.u_shade.z));
    float2 off = abs(p.xy - _286.u_fx.zw);
    float edge = 1.0 - smoothstep(26.0, 30.0, fast::max(off.x, off.y));
    float4 _1823;
    if ((inside < 1.0) && (edge > 0.0))
    {
        float3 param_1 = p + (n * 0.699999988079071044921875);
        _1823 = mix(none, deep_probes(param_1, _286, u_probes, u_probesSmplr), float4(edge));
    }
    else
    {
        _1823 = none;
    }
    float4 far = _1823;
    float4 _1841;
    if (inside > 0.0)
    {
        float3 param_2 = p;
        _1841 = mix(far, fine_probes(param_2, _286, u_probes, u_probesSmplr), float4(inside));
    }
    else
    {
        _1841 = far;
    }
    return _1841;
}

static inline __attribute__((always_inline))
float open_sky(thread const float3& p, thread const float3& n, constant Uniforms& _286, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float3 param = p + (n * 0.300000011920928955078125);
    float3 param_1 = n;
    return smoothstep(0.300000011920928955078125, 0.699999988079071044921875, probes(param, param_1, _286, u_probes, u_probesSmplr).w);
}

static inline __attribute__((always_inline))
float bank(thread float2& p, constant Uniforms& _286)
{
    float t = _286.u_mood.x;
    p -= (_286.u_wind.zw * 0.4000000059604644775390625);
    float2 param = (p * 0.300000011920928955078125) + (float2(0.1599999964237213134765625, 0.0500000007450580596923828125) * t);
    float2 param_1 = (p * 0.949999988079071044921875) - (float2(0.0500000007450580596923828125, 0.10999999940395355224609375) * t);
    return smoothstep(0.4600000083446502685546875, 0.800000011920928955078125, (_noise(param) * 0.699999988079071044921875) + (_noise(param_1) * 0.300000011920928955078125));
}

static inline __attribute__((always_inline))
float damp(thread const float2& p, constant Uniforms& _286, texture2d<float> u_moon, sampler u_moonSmplr)
{
    int2 at = int2(floor(p / float2(0.125))) - int2(_286.u_window.xy);
    bool _1292 = any(at < int2(0));
    bool _1300;
    if (!_1292)
    {
        _1300 = any(at >= moon_size(_286, u_moon, u_moonSmplr));
    }
    else
    {
        _1300 = _1292;
    }
    if (_1300)
    {
        return 0.0;
    }
    int2 param = at;
    return u_moon.read(uint2(held(param, _286, u_moon, u_moonSmplr)), 0).w;
}

static inline __attribute__((always_inline))
float3 mist(thread const float3& c, thread const float3& p, constant Uniforms& _286, texture2d<float> u_moon, sampler u_moonSmplr, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float t = _286.u_mood.x;
    float up = p.z - _286.u_span.w;
    float2 param = p.xy;
    float _1917 = bank(param, _286);
    float low = _1917 * (1.0 - smoothstep(0.1500000059604644775390625, 1.10000002384185791015625, up));
    float2 param_1 = ((((p.xy - (_286.u_wind.zw * 0.4000000059604644775390625)) + float2(up * 0.699999988079071044921875)) * 0.10999999940395355224609375) - (float2(0.04500000178813934326171875, 0.0199999995529651641845703125) * t)) + float2(31.0);
    float high = smoothstep(0.5, 0.89999997615814208984375, _noise(param_1)) * (1.0 - smoothstep(1.0, 3.5, up));
    float _1956;
    if (_286.u_tall.w > 0.5)
    {
        float3 param_2 = p + float3(0.0, 0.0, 0.300000011920928955078125);
        float3 param_3 = float3(0.0, 0.0, 1.0);
        _1956 = probes(param_2, param_3, _286, u_probes, u_probesSmplr).w;
    }
    else
    {
        _1956 = 1.0;
    }
    float under = _1956;
    float2 param_4 = p.xy;
    return c + ((((((float3(0.054999999701976776123046875, 0.085000000894069671630859375, 0.125) * _286.u_mood.y) * (low + (high * 0.550000011920928955078125))) * (1.0 + (1.60000002384185791015625 * damp(param_4, _286, u_moon, u_moonSmplr)))) * _286.u_sky.xyz) * _286.u_lamp.w) * under);
}

static inline __attribute__((always_inline))
float3 iso(thread const float3& p, constant Uniforms& _286)
{
    float2 param = p.xy;
    float2 q = unturned(param, _286);
    float right = (q.x - q.y) * 0.707106769084930419921875;
    float away = (q.x + q.y) * 0.707106769084930419921875;
    float depth = ((((away * 0.865999996662139892578125) - (p.z * 0.5)) - _286.u_mood.w) / 40.0) * _286.u_tall.z;
    return float3(float2(right, (away * 0.5) + (p.z * 0.865999996662139892578125)) * _286.u_player.w, depth);
}

static inline __attribute__((always_inline))
float3 grade(thread float3& c, thread const float& depth, thread const float& fade, constant Uniforms& _286)
{
    float far = smoothstep(0.02999999932944774627685546875, 0.2599999904632568359375, depth);
    float near = smoothstep(0.0, -0.180000007152557373046875, depth);
    float grey = dot(c, float3(0.300000011920928955078125, 0.550000011920928955078125, 0.1500000059604644775390625));
    c = mix(c, (((float3(0.02999999932944774627685546875, 0.0579999983310699462890625, 0.100000001490116119384765625) * _286.u_mood.y) * _286.u_air.w) + (float3(0.300000011920928955078125, 0.4199999868869781494140625, 0.62000000476837158203125) * grey)) * _286.u_sky.xyz, float3(far * 0.64999997615814208984375));
    c = fast::max(mix(float3(grey), c, float3(1.0 + (near * 0.300000011920928955078125))), float3(0.0)) * (1.0 - (near * 0.119999997317790985107421875));
    float3 past_1 = float3(0.085000000894069671630859375, 0.085000000894069671630859375, 0.078000001609325408935546875) + (float3(0.980000019073486328125, 0.949999988079071044921875, 0.839999973773956298828125) * dot(c, float3(0.300000011920928955078125, 0.550000011920928955078125, 0.1500000059604644775390625)));
    return mix(c, past_1, float3(_286.u_fx.x * fade));
}

static inline __attribute__((always_inline))
float4 to_clip(thread const float3& iso_px, constant Uniforms& _286)
{
    return float4((((iso_px.xy - _286.u_view.xy) / _286.u_view.zw) * 2.0) - float2(1.0), iso_px.z, 1.0);
}

vertex main0_out main0(main0_in in [[stage_in]], constant Uniforms& _286 [[buffer(0)]], texture2d<float> tex0 [[texture(0)]], texture2d<float> u_lantern [[texture(1)]], texture2d<float> u_moon [[texture(2)]], texture2d<float> u_probes [[texture(3)]], sampler tex0Smplr [[sampler(0)]], sampler u_lanternSmplr [[sampler(1)]], sampler u_moonSmplr [[sampler(2)]], sampler u_probesSmplr [[sampler(3)]])
{
    main0_out out = {};
    bool loose = false;
    float2 cell = fast::clamp(float2(in.corner.x + 0.5, 1.0 - in.corner.y), float2(0.015625, 0.009615384973585605621337890625), float2(0.984375, 0.990384638309478759765625));
    float ch = mod(in.style.x, 1024.0);
    out.v_uv = ((float2(mod(ch, 16.0), floor(ch / 16.0) - 2.0) + cell) / float2(int2(tex0.get_width(), tex0.get_height()))) * float2(32.0, 52.0);
    float2 shape = float2((in.corner.x * 32.0) / 52.0, in.corner.y) * in.style.y;
    float t = _286.u_mood.x;
    float run = (-2.0) - in.style.w;
    float2 param = in.pos.xy * 37.0;
    float _2143 = hash(param);
    float own = _2143;
    float3 p = in.pos;
    float size = in.style.y;
    float2 way = float2(cos(in.style.z), sin(in.style.z));
    if (run > 0.0)
    {
        float s = fract(((t * run) / 1.2999999523162841796875) + own);
        float3 _2174 = p;
        float2 _2176 = _2174.xy + ((way * (s - 0.5)) * 1.2999999523162841796875);
        p.x = _2176.x;
        p.y = _2176.y;
        size *= (smoothstep(0.0, 0.25, s) * smoothstep(1.0, 0.75, s));
    }
    float2 _2191;
    if (run > 0.0)
    {
        float2 param_1 = (p.xy - ((way * t) * run)) * 1.89999997615814208984375;
        float param_2 = t * 1.2999999523162841796875;
        _2191 = waves(param_1, param_2) * 1.25;
    }
    else
    {
        float2 param_3 = p.xy;
        float param_4 = t;
        _2191 = waves(param_3, param_4);
    }
    float2 slope = _2191;
    float2 param_5 = p.xy;
    float3 ring = rings(param_5, _286);
    slope += ring.xy;
    float3 normal = fast::normalize(float3(-slope, 1.0));
    float2 param_6 = float2(-0.611999988555908203125);
    float3 view = float3(turned(param_6, _286), 0.5);
    float3 ray = reflect(-view, normal);
    float2 param_7 = float2(0.611999988555908203125);
    float3 still = float3(turned(param_7, _286), 0.5);
    float2 param_8 = (ray - still).xy;
    float2 moved = unturned(param_8, _286);
    float2 swerve = float2(dot(moved, float2(0.707099974155426025390625, -0.707099974155426025390625)), dot(moved, float2(0.707099974155426025390625)));
    float2 param_9 = in.color.xy;
    float2 off_moon = unturned(param_9, _286);
    float2 from_moon = float2(off_moon.x - off_moon.y, (off_moon.x + off_moon.y) * 0.5) * 0.707099974155426025390625;
    float2 param_10 = from_moon + (swerve * float2(0.25, 0.4000000059604644775390625));
    float disc = moon_face(param_10);
    float below = (-from_moon.y) - 1.25;
    float spark = ((smoothstep(1.0, 0.5, abs(from_moon.x + (swerve.x * 1.5)) / fast::max(1.0 - (0.25 * below), 0.20000000298023223876953125)) * smoothstep(0.0, 0.20000000298023223876953125, below)) * smoothstep(2.400000095367431640625, 0.800000011920928955078125, below)) * smoothstep(-0.119999997317790985107421875, 0.039999999105930328369140625, swerve.y);
    float2 param_11 = p.xy + (swerve * 0.699999988079071044921875);
    float tree = mirrored(param_11, _286, u_moon, u_moonSmplr);
    float moon = (fast::max(disc, spark) * in.color.z) * _286.u_direct.w;
    if (moon > 0.0)
    {
        float3 param_12 = p;
        moon *= ((moon_seen(param_12, _286, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr) * (1.0 - tree)) * fast::min(0.4000000059604644775390625 + _286.u_mood.y, 1.0));
    }
    float lamp = 0.0;
    float3 to = _286.u_light.xyz - p;
    float far = length(to);
    float reach = fast::max(1.0 - (far / fast::max(_286.u_light.w, 0.001000000047497451305389404296875)), 0.0);
    if (reach > 0.0)
    {
        float3 toward = to / float3(far);
        float toward_it = fast::max(dot(reflect(-view, fast::normalize(float3((-slope) * 1.60000002384185791015625, 1.0))), toward), 0.0);
        float3 param_13 = -toward;
        float param_14 = far;
        lamp = ((((powr(toward_it, 90.0) + (0.2199999988079071044921875 * powr(toward_it, 8.0))) + ((0.699999988079071044921875 * reach) * reach)) * fast::min(reach * 2.0, 1.0)) * lamp_seen(param_13, param_14, _286, u_lantern, u_lanternSmplr)) * fast::min(in.color.z * 2.0, 1.0);
    }
    float3 param_15 = p;
    float3 param_16 = fast::normalize(float3((-slope) * 1.60000002384185791015625, 1.0));
    float3 param_17 = view;
    float param_18 = 60.0;
    float3 others = glints(param_15, param_16, param_17, param_18, _286, u_lantern, u_lanternSmplr) * fast::min(in.color.z * 2.0, 1.0);
    float slant = 1.0 - fast::max(dot(normal, view), 0.0);
    float3 sky = (((((float3(0.12999999523162841796875, 0.25, 0.4099999964237213134765625) * (0.4000000059604644775390625 + (0.60000002384185791015625 * _286.u_mood.y))) * (0.25 + ((2.599999904632568359375 * slant) * slant))) * (1.0 - (0.85000002384185791015625 * tree))) * fast::min(in.color.z * 2.0, 1.0)) * ((run > 0.0) ? 1.35000002384185791015625 : 1.0)) * _286.u_sky.xyz;
    if (_286.u_tall.w > 0.5)
    {
        float3 param_19 = p;
        float3 param_20 = float3(0.0, 0.0, 1.0);
        sky *= (0.07999999821186065673828125 + (0.920000016689300537109375 * open_sky(param_19, param_20, _286, u_probes, u_probesSmplr)));
    }
    float3 glint = ((float3(0.5, 0.62000000476837158203125, 0.7799999713897705078125) * _286.u_sky.xyz) * moon) + (((float3(1.0, 0.62000000476837158203125, 0.2700000107288360595703125) * _286.u_lamp.xyz) * fast::min(lamp, 1.0)) * (1.0 - (0.800000011920928955078125 * disc)));
    out.v_color = (sky * (1.0 - fast::min(moon + lamp, 1.0))) + glint;
    float3 param_21 = p + float3(0.0, 0.0, 0.300000011920928955078125);
    float3 param_22 = float3(0.0, 0.0, 1.0);
    out.v_color += ((probes(param_21, param_22, _286, u_probes, u_probesSmplr).xyz * 0.1500000059604644775390625) + (others * 0.4000000059604644775390625));
    out.v_color *= (1.0 + (3.0 * fast::max(ring.z, -0.25)));
    float3 param_23 = out.v_color;
    float3 param_24 = p;
    float3 param_25 = p;
    float3 param_26 = mist(param_23, param_24, _286, u_moon, u_moonSmplr, u_probes, u_probesSmplr);
    float param_27 = iso(param_25, _286).z * _286.u_tall.y;
    float param_28 = 0.819999992847442626953125;
    float3 _2583 = grade(param_26, param_27, param_28, _286);
    out.v_color = _2583;
    out.v_glow = smoothstep(0.300000011920928955078125, 0.89999997615814208984375, fast::max(moon * 0.60000002384185791015625, lamp)) * 0.14000000059604644775390625;
    size *= (0.819999992847442626953125 + (0.3400000035762786865234375 * fast::min(moon + lamp, 1.0)));
    float3 lean = fast::normalize(float3((-slope) * 4.5, 1.0));
    float spin = (-0.785399973392486572265625) + (0.800000011920928955078125 * sin((t * (0.25 + (0.5 * own))) + (own * 40.0)));
    float2 param_29 = float2(cos(spin), sin(spin));
    float3 side = float3(turned(param_29, _286), 0.0);
    float3 u = fast::normalize(side - (lean * dot(side, lean)));
    float3 v = cross(lean, u);
    float2 param_30 = u.xy;
    float2 us = unturned(param_30, _286);
    float2 param_31 = v.xy;
    float2 vs = unturned(param_31, _286);
    float2 across = float2(dot(us, float2(0.707099974155426025390625, -0.707099974155426025390625)), (dot(us, float2(0.707099974155426025390625)) * 0.5) + (u.z * 0.865999996662139892578125));
    float2 up = float2(dot(vs, float2(0.707099974155426025390625, -0.707099974155426025390625)), (dot(vs, float2(0.707099974155426025390625)) * 0.5) + (v.z * 0.865999996662139892578125));
    up.y = sqrt((up.y * up.y) + 0.0500000007450580596923828125);
    size *= (1.0 - _286.u_turn.z);
    float3 param_32 = p;
    float3 at = iso(param_32, _286);
    float3 _2721 = at;
    float2 _2723 = _2721.xy + ((((across * shape.x) + ((up * (shape.y - (size * 0.5))) * (size / in.style.y))) * _286.u_player.w) * (size / in.style.y));
    at.x = _2723.x;
    at.y = _2723.y;
    at.z -= (0.007000000216066837310791015625 * _286.u_span.z);
    float3 param_33 = at;
    out.gl_Position = to_clip(param_33, _286);
    out.gl_Position.z = (out.gl_Position.z + out.gl_Position.w) * 0.5;       // Adjust clip-space for Metal
    out.gl_Position.y = -(out.gl_Position.y);    // Invert Y-axis for Metal
    return out;
}

//@ floating.frag f12afa61b177acb0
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

//@ ui.vert a0925cce442230a5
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

//@ ui.frag 48ade8708396d328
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

//@ maps.vert 802accc7a32aa381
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

//@ maps.frag e715d8d747656d82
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
    bool _777 = z < 0.0;
    bool _783;
    if (_777)
    {
        _783 = _470.u_rings[3].w < 0.5;
    }
    else
    {
        _783 = _777;
    }
    float _784;
    if (_783)
    {
        _784 = fast::min(_470.u_rings[2].w, (from.z + 0.300000011920928955078125) / (-z));
    }
    else
    {
        _784 = _470.u_rings[2].w;
    }
    float far = _784;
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
        float4 _831;
        if (met)
        {
            float param_8 = far / scale;
            float3 param_9 = colour;
            _831 = float4(bytes(param_8), dyed(param_9));
        }
        else
        {
            _831 = float4(1.0);
        }
        out.frag = _831;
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
    bool _879 = figures.w > 0;
    bool _895;
    if (_879)
    {
        int param_18 = figures.x;
        float3 param_19 = from;
        float3 param_20 = inv;
        float param_21 = 0.699999988079071044921875;
        float param_22 = far;
        _895 = enter(u_moving, u_movingSmplr, param_18, param_19, param_20, param_21, param_22) < 1000000015047466219876688855040.0;
    }
    else
    {
        _895 = _879;
    }
    if (_895)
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
    float2 _947;
    if (met)
    {
        float param_42 = far / scale;
        _947 = bytes(param_42);
    }
    else
    {
        _947 = float2(1.0);
    }
    float2 _959;
    if (thin)
    {
        float param_43 = paper / scale;
        _959 = bytes(param_43);
    }
    else
    {
        _959 = float2(1.0);
    }
    out.frag = float4(_947, _959);
    return out;
}

//@ heights.vert 4a5b9abf732efec9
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

//@ heights.frag 9d0847898140780a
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
    float3 from = float3((float2(at) + float2(0.5)) * _476.u_rings[3].z, _476.u_span.y) + ((to / float3(to.z)) * (top - _476.u_span.y));
    float3 dir = -to;
    float3 inv = float3(1.0) / select(dir, float3(9.999999717180685365747194737196e-10), abs(dir) < float3(9.999999717180685365747194737196e-10));
    float far = (top - _476.u_span.x) / to.z;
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
    bool _873 = _476.u_rings[4].z > 0.5;
    bool _888;
    if (_873)
    {
        int param_10 = figures.x;
        float3 param_11 = from;
        float3 param_12 = inv;
        float param_13 = 0.0;
        float param_14 = far;
        _888 = enter(u_moving, u_movingSmplr, param_10, param_11, param_12, param_13, param_14) < 1000000015047466219876688855040.0;
    }
    else
    {
        _888 = _873;
    }
    if (_888)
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
    float param_26 = ((top - (far * to.z)) - _476.u_span.x) / _476.u_rings[4].x;
    float2 low = bytes(param_26);
    if (_476.u_rings[4].w > 0.5)
    {
        float4 _944;
        if (met)
        {
            float3 param_27 = colour;
            _944 = float4(low, dyed(param_27));
        }
        else
        {
            _944 = float4(0.0);
        }
        out.frag = _944;
    }
    else
    {
        out.frag = float4(low, 0.0, 0.0);
    }
    return out;
}

//@ shine.vert d3b1a6ac63a465d9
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

//@ shine.frag 16f385281804ea2a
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
    float4 u_span;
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
    float _923;
    if (_458.u_rings[6].y > 0.5)
    {
        _923 = _458.u_shade.w;
    }
    else
    {
        _923 = _458.u_shade.z;
    }
    float floor_ = _923;
    float3 p = float3((float2(cell) + float2(0.5)) * _458.u_rings[5].w, floor_ + ((float(probe.z) + 0.5) * _458.u_rings[2].y));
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
    float3 _1083;
    if (born)
    {
        _1083 = sum;
    }
    else
    {
        _1083 = mix(out.frag.xyz, sum, float3(ease));
    }
    out.frag = float4(_1083, 0.0);
    return out;
}

//@ turned.vert 545bdb302231bc91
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

//@ turned.frag a64b985c1c731587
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

//@ mist.vert 6a142ef932c35a34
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

//@ mist.frag e210c6fa7275ae6c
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
    bool _230 = a.x < 0;
    bool _236;
    if (_230)
    {
        _236 = m.x > 0;
    }
    else
    {
        _236 = _230;
    }
    int _237;
    if (_236)
    {
        _237 = n.x - m.x;
    }
    else
    {
        _237 = m.x;
    }
    bool _251 = a.y < 0;
    bool _257;
    if (_251)
    {
        _257 = m.y > 0;
    }
    else
    {
        _257 = _251;
    }
    int _258;
    if (_257)
    {
        _258 = n.y - m.y;
    }
    else
    {
        _258 = m.y;
    }
    return int2(_237, _258);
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
    bool _300 = paper < 1.0;
    bool _310;
    if (_300)
    {
        _310 = d > ((paper * far) + 0.0500000007450580596923828125);
    }
    else
    {
        _310 = _300;
    }
    float through = _310 ? 0.4000000059604644775390625 : 1.0;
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
    bool _340 = all(from >= int2(0));
    bool _347;
    if (_340)
    {
        _347 = all(from < moon_size(_96, u_moon, u_moonSmplr));
    }
    else
    {
        _347 = _340;
    }
    return _347;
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
    bool _354 = mapped(param, param_1, _96, u_moon, u_moonSmplr);
    int2 from = param_1;
    float _356;
    if (_354)
    {
        int2 param_2 = from;
        _356 = u_moon.read(uint2(held(param_2, _96, u_moon, u_moonSmplr)), 0).w;
    }
    else
    {
        _356 = 0.0;
    }
    return _356;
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
    float4 _525;
    if (ease < 1.0)
    {
        _525 = mix(u_previous.read(uint2(slot), 0), kept, float4(ease));
    }
    else
    {
        _525 = kept;
    }
    out.frag = _525;
    return out;
}

//@ mist_out.vert 2bb1d9b6be56ab5a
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

//@ mist_out.frag 47a5693796d7e9aa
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

//@ relit.vert 7afcc9b3d0eb7d47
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

//@ relit.frag bf9504dae4ac8602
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
    float4 u_span;
};

struct main0_out
{
    float4 frag [[color(0)]];
};

static inline __attribute__((always_inline))
int3 standing(thread int2& origin, constant Uniforms& _115, thread float4& gl_FragCoord)
{
    int2 at = int2(gl_FragCoord.xy - _115.u_view.xy);
    int side = int(_115.u_rings[5].x);
    int2 block = at / int2(side);
    origin = int2(_115.u_view.xy) + (block * int2(side));
    return int3(at - (block * int2(side)), block.x + (block.y * int(_115.u_rings[5].z)));
}

static inline __attribute__((always_inline))
int2 wrapped(thread const int2& a, thread const int2& n)
{
    int2 m = abs(a) % n;
    bool _370 = a.x < 0;
    bool _376;
    if (_370)
    {
        _376 = m.x > 0;
    }
    else
    {
        _376 = _370;
    }
    int _377;
    if (_376)
    {
        _377 = n.x - m.x;
    }
    else
    {
        _377 = m.x;
    }
    bool _391 = a.y < 0;
    bool _397;
    if (_391)
    {
        _397 = m.y > 0;
    }
    else
    {
        _397 = _391;
    }
    int _398;
    if (_397)
    {
        _398 = n.y - m.y;
    }
    else
    {
        _398 = m.y;
    }
    return int2(_377, _398);
}

static inline __attribute__((always_inline))
int2 ray_at(thread const int2& slot, thread const int& k, thread const int& i, constant Uniforms& _115)
{
    int base = (_115.u_rings[6].y > 0.5) ? 288 : 0;
    return int2(((slot.x * 16) + i) * 3, (base + (slot.y * int(_115.u_rings[5].y))) + k);
}

static inline __attribute__((always_inline))
float2 map_size(constant Uniforms& _115)
{
    return float2(256.0, 64.0) * ((_115.u_shade.x > 0.5) ? 2.0 : 1.0);
}

static inline __attribute__((always_inline))
float2 toward_at(thread const float3& dir, constant Uniforms& _115)
{
    return (float2(precise::atan2(dir.y, dir.x) / 6.283185482025146484375, 0.5 + ((0.5 * sign(dir.z)) * sqrt(abs(dir.z)))) * map_size(_115)) - float2(0.5);
}

static inline __attribute__((always_inline))
int2 block(thread const int& map, constant Uniforms& _115, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    int across = int2(u_lantern.get_width(), u_lantern.get_height()).x / 512;
    return int2((map % across) * 512, int(_115.u_air.z) + ((map / across) * 288));
}

static inline __attribute__((always_inline))
float4 map_at(thread const float2& at, thread const int& map, thread const int& panes, constant Uniforms& _115, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float2 size = map_size(_115);
    int2 p = int2(int(mod(at.x, size.x)), int(fast::clamp(at.y, 0.0, size.y - 1.0)));
    int param = map;
    return u_lantern.read(uint2(((block(param, _115, u_lantern, u_lanternSmplr) + p) + int2(0, panes * 128))), 0);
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
float3 stained(thread const float3& dir, thread const float& d, thread const int& map, thread const float& far, constant Uniforms& _115, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    if (_115.u_snow.z < 0.5)
    {
        return float3(1.0);
    }
    float3 param = dir;
    float2 param_1 = floor(toward_at(param, _115) + float2(0.5));
    int param_2 = map;
    int param_3 = 1;
    float4 t = map_at(param_1, param_2, param_3, _115, u_lantern, u_lanternSmplr);
    float2 param_4 = t.xy;
    float pane = sixteen(param_4);
    bool _317 = pane < 0.999000012874603271484375;
    bool _327;
    if (_317)
    {
        _327 = d > ((pane * far) + 0.0500000007450580596923828125);
    }
    else
    {
        _327 = _317;
    }
    float3 _328;
    if (_327)
    {
        float2 param_5 = t.zw;
        _328 = dye(param_5);
    }
    else
    {
        _328 = float3(1.0);
    }
    return _328;
}

static inline __attribute__((always_inline))
float seen_once(thread const float3& dir, thread const float& d, thread const int& map, thread const float& far, constant Uniforms& _115, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float3 param = dir;
    float2 param_1 = floor(toward_at(param, _115) + float2(0.5));
    int param_2 = map;
    int param_3 = 0;
    float4 t = map_at(param_1, param_2, param_3, _115, u_lantern, u_lanternSmplr);
    float2 param_4 = t.xy;
    float blocker = sixteen(param_4) * far;
    float2 param_5 = t.zw;
    float paper = sixteen(param_5);
    bool _439 = paper < 1.0;
    bool _448;
    if (_439)
    {
        _448 = d > ((paper * far) + 0.0500000007450580596923828125);
    }
    else
    {
        _448 = _439;
    }
    float through = _448 ? 0.4000000059604644775390625 : 1.0;
    return (1.0 - fast::clamp(((d - blocker) - 0.0500000007450580596923828125) / 0.25, 0.0, 1.0)) * through;
}

static inline __attribute__((always_inline))
float3 given(thread const float3& p, thread const float3& n, thread const float3& at, thread const float& radius, thread const int& map, thread const float& far, constant Uniforms& _115, texture2d<float> u_lantern, sampler u_lanternSmplr)
{
    float3 to = at - p;
    float square = dot(n, to);
    float d2 = dot(to, to);
    bool _577 = square <= 0.0;
    bool _586;
    if (!_577)
    {
        _586 = d2 >= (radius * radius);
    }
    else
    {
        _586 = _577;
    }
    if (_586)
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
    return stained(param, param_1, param_2, param_3, _115, u_lantern, u_lanternSmplr) * (((seen_once(param_4, param_5, param_6, param_7, _115, u_lantern, u_lanternSmplr) * powr(1.0 - (d / radius), 1.7000000476837158203125)) * square) / fast::max(d, 0.001000000047497451305389404296875));
}

static inline __attribute__((always_inline))
float2 slanted(thread const float3& p, constant Uniforms& _115)
{
    return p.xy - ((_115.u_toward.xy / float2(_115.u_toward.z)) * (p.z - _115.u_span.y));
}

static inline __attribute__((always_inline))
int2 moon_size(constant Uniforms& _115, texture2d<float> u_moon, sampler u_moonSmplr)
{
    return int2(u_moon.get_width(), u_moon.get_height()) / int2(1, (_115.u_snow.z > 0.5) ? 2 : 1);
}

static inline __attribute__((always_inline))
bool mapped(thread const float2& p, thread int2& from, constant Uniforms& _115, texture2d<float> u_moon, sampler u_moonSmplr)
{
    from = int2(floor(p / float2(0.125))) - int2(_115.u_window.xy);
    bool _478 = all(from >= int2(0));
    bool _485;
    if (_478)
    {
        _485 = all(from < moon_size(_115, u_moon, u_moonSmplr));
    }
    else
    {
        _485 = _478;
    }
    return _485;
}

static inline __attribute__((always_inline))
int2 held(thread const int2& from, constant Uniforms& _115, texture2d<float> u_moon, sampler u_moonSmplr)
{
    return (from + int2(_115.u_window.zw)) % moon_size(_115, u_moon, u_moonSmplr);
}

static inline __attribute__((always_inline))
float3 sunned(thread const float3& p, constant Uniforms& _115, texture2d<float> u_moon, sampler u_moonSmplr)
{
    float3 param = p;
    float2 param_1 = slanted(param, _115);
    int2 param_2;
    bool _640 = mapped(param_1, param_2, _115, u_moon, u_moonSmplr);
    int2 from = param_2;
    if (!_640)
    {
        return float3(1.0);
    }
    int2 param_3 = from;
    int2 at = held(param_3, _115, u_moon, u_moonSmplr);
    float2 param_4 = u_moon.read(uint2(at), 0).xy;
    float low = (sixteen(param_4) * _115.u_tall.x) + _115.u_span.x;
    float3 sun = float3(fast::clamp(((p.z - low) + 0.300000011920928955078125) / 0.23999999463558197021484375, 0.0, 1.0));
    if (_115.u_snow.z > 0.5)
    {
        float4 t = u_moon.read(uint2((at + int2(0, moon_size(_115, u_moon, u_moonSmplr).y))), 0);
        float2 param_5 = t.xy;
        if (p.z < (((sixteen(param_5) * _115.u_tall.x) + _115.u_span.x) - 0.180000007152557373046875))
        {
            float2 param_6 = t.zw;
            sun *= dye(param_6);
        }
    }
    return sun;
}

fragment main0_out main0(constant Uniforms& _115 [[buffer(0)]], texture2d<float> u_hits [[texture(0)]], texture2d<float> u_previous [[texture(1)]], texture2d<float> u_lantern [[texture(2)]], texture2d<float> u_moon [[texture(3)]], sampler u_hitsSmplr [[sampler(0)]], sampler u_previousSmplr [[sampler(1)]], sampler u_lanternSmplr [[sampler(2)]], sampler u_moonSmplr [[sampler(3)]], float4 gl_FragCoord [[position]])
{
    main0_out out = {};
    bool loose = false;
    int2 param;
    int3 _719 = standing(param, _115, gl_FragCoord);
    int2 origin = param;
    int3 probe = _719;
    int side = int(_115.u_rings[5].x);
    int2 first = int2(_115.u_rings[4].xy);
    int2 param_1 = probe.xy - first;
    int2 param_2 = int2(side);
    float2 column = (float2(first + wrapped(param_1, param_2)) + float2(0.5)) * _115.u_rings[5].w;
    float3 from = _115.u_rings[2].xyz;
    float radius = _115.u_rings[2].w;
    bool _760 = radius > 0.0;
    bool _772;
    if (_760)
    {
        _772 = distance(column, from.xy) < (radius + _115.u_rings[6].x);
    }
    else
    {
        _772 = _760;
    }
    bool near = _772;
    float3 back_light = float3(0.0);
    float3 other = float3(0.0);
    for (int i = 0; i < 16; i++)
    {
        int2 param_3 = probe.xy;
        int param_4 = probe.z;
        int param_5 = i;
        int2 q = ray_at(param_3, param_4, param_5, _115);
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
            back_light += (albedo * given(param_6, param_7, param_8, param_9, param_10, param_11, _115, u_lantern, u_lanternSmplr));
        }
        float3 got = float3(0.0);
        for (int l = 0; l < 6; l++)
        {
            float4 at = _115.u_lamps[2 * l];
            float4 colour = _115.u_lamps[(2 * l) + 1];
            float3 param_12 = hit.xyz;
            float3 param_13 = n;
            float3 param_14 = at.xyz;
            float param_15 = at.w;
            int param_16 = l + 1;
            float param_17 = colour.w;
            got += (colour.xyz * given(param_12, param_13, param_14, param_15, param_16, param_17, _115, u_lantern, u_lanternSmplr));
        }
        float facing = fast::max(dot(n, fast::normalize(_115.u_toward.xyz)), 0.0);
        if ((_115.u_rings[7].w > 0.5) && (facing > 0.0))
        {
            float3 param_18 = hit.xyz;
            got += ((_115.u_rings[7].xyz * facing) * sunned(param_18, _115, u_moon, u_moonSmplr));
        }
        other += (albedo * got);
    }
    int2 param_19 = probe.xy;
    int param_20 = probe.z;
    int param_21 = 0;
    float open = u_hits.read(uint2((ray_at(param_19, param_20, param_21, _115) + int2(1, 0))), 0).w;
    float4 now = float4(((back_light * _115.u_rings[3].xyz) + other) / float3(16.0), open);
    int2 param_22 = probe.xy;
    int param_23 = probe.z;
    int param_24 = 2;
    float stamp = u_hits.read(uint2((ray_at(param_22, param_23, param_24, _115) + int2(1, 0))), 0).w;
    float ease = _115.u_rings[4].z;
    bool _972 = ease < 1.0;
    bool _979;
    if (_972)
    {
        _979 = stamp != _115.u_rings[4].w;
    }
    else
    {
        _979 = _972;
    }
    float4 _980;
    if (_979)
    {
        _980 = mix(u_previous.read(uint2(int2(gl_FragCoord.xy)), 0), now, float4(ease));
    }
    else
    {
        _980 = now;
    }
    out.frag = _980;
    return out;
}

//@ relit_out.vert 8850401527e6fe05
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

//@ relit_out.frag c38e5b133cecea50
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

