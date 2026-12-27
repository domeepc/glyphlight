//@ solid.vert 6be7c9c0db0a5a1e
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
float2 unturned(thread const float2& v, constant Uniforms& _31)
{
    return float2((v.x * _31.u_turn.x) + (v.y * _31.u_turn.y), (v.y * _31.u_turn.x) - (v.x * _31.u_turn.y));
}

static inline __attribute__((always_inline))
float3 iso(thread const float3& p, constant Uniforms& _31)
{
    float2 param = p.xy;
    float2 q = unturned(param, _31);
    float right = (q.x - q.y) * 0.707106769084930419921875;
    float away = (q.x + q.y) * 0.707106769084930419921875;
    float depth = (((away * 0.865999996662139892578125) - (p.z * 0.5)) - _31.u_mood.w) / 40.0;
    return float3(float2(right, (away * 0.5) + (p.z * 0.865999996662139892578125)) * _31.u_player.w, depth);
}

static inline __attribute__((always_inline))
float4 to_clip(thread const float3& iso_px, constant Uniforms& _31)
{
    return float4((((iso_px.xy - _31.u_view.xy) / _31.u_view.zw) * 2.0) - float2(1.0), iso_px.z, 1.0);
}

vertex main0_out main0(main0_in in [[stage_in]], constant Uniforms& _31 [[buffer(0)]])
{
    main0_out out = {};
    out.v_pos = in.pos;
    out.v_normal = in.normal;
    out.v_color = in.color;
    float3 _161;
    if (_31.u_grid.z > 1.5)
    {
        _161 = float3(in.pos.xy, (-0.4000000059604644775390625) - in.pos.z);
    }
    else
    {
        _161 = in.pos;
    }
    float3 param = _161;
    float3 param_1 = iso(param, _31);
    out.gl_Position = to_clip(param_1, _31);
    bool _184 = _31.u_grid.w > 1.5;
    bool _191;
    if (_184)
    {
        _191 = in.color.w < 16.0;
    }
    else
    {
        _191 = _184;
    }
    if (_191)
    {
        out.gl_Position = float4(2.0, 2.0, 2.0, 1.0);
    }
    out.gl_Position.z = (out.gl_Position.z + out.gl_Position.w) * 0.5;       // Adjust clip-space for Metal
    out.gl_Position.y = -(out.gl_Position.y);    // Invert Y-axis for Metal
    return out;
}

//@ solid.frag 48d918972462a4ed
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
};

constant spvUnsafeArray<int, 16> _178 = spvUnsafeArray<int, 16>({ 0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5 });
constant spvUnsafeArray<float4, 5> _733 = spvUnsafeArray<float4, 5>({ float4(0.939999997615814208984375, 0.3400000035762786865234375, 0.89999997615814208984375, 0.699999988079071044921875), float4(0.2599999904632568359375, 0.9700000286102294921875, 2.2999999523162841796875, 1.2999999523162841796875), float4(-0.769999980926513671875, 0.63999998569488525390625, 3.400000095367431640625, 1.60000002384185791015625), float4(0.63999998569488525390625, -0.769999980926513671875, 4.599999904632568359375, 2.099999904632568359375), float4(-0.17000000178813934326171875, -0.980000019073486328125, 6.099999904632568359375, 2.400000095367431640625) });
constant spvUnsafeArray<float, 5> _741 = spvUnsafeArray<float, 5>({ 0.0500000007450580596923828125, 0.064999997615814208984375, 0.054999999701976776123046875, 0.04500000178813934326171875, 0.02999999932944774627685546875 });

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
    bool _1146 = any(at < int2(0));
    bool _1156;
    if (!_1146)
    {
        _1156 = any(at >= int2(u_moon.get_width(), u_moon.get_height()));
    }
    else
    {
        _1156 = _1146;
    }
    if (_1156)
    {
        return 0.0;
    }
    return u_moon.read(uint2(at), 0).w;
}

static inline __attribute__((always_inline))
float bayer(thread const float2& at)
{
    int2 p = int2(mod(at, float2(4.0)));
    int i = p.x + (p.y * 4);
    return (float(_178[i]) + 0.5) / 16.0;
}

static inline __attribute__((always_inline))
float2 unturned(thread const float2& v, constant Uniforms& _240)
{
    return float2((v.x * _240.u_turn.x) + (v.y * _240.u_turn.y), (v.y * _240.u_turn.x) - (v.x * _240.u_turn.y));
}

static inline __attribute__((always_inline))
float3 iso(thread const float3& p, constant Uniforms& _240)
{
    float2 param = p.xy;
    float2 q = unturned(param, _240);
    float right = (q.x - q.y) * 0.707106769084930419921875;
    float away = (q.x + q.y) * 0.707106769084930419921875;
    float depth = (((away * 0.865999996662139892578125) - (p.z * 0.5)) - _240.u_mood.w) / 40.0;
    return float3(float2(right, (away * 0.5) + (p.z * 0.865999996662139892578125)) * _240.u_player.w, depth);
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
    float _207 = hash(param);
    float2 param_1 = i + float2(1.0, 0.0);
    float _214 = hash(param_1);
    float2 param_2 = i + float2(0.0, 1.0);
    float _222 = hash(param_2);
    float2 param_3 = i + float2(1.0);
    float _227 = hash(param_3);
    return mix(mix(_207, _214, f.x), mix(_222, _227, f.x), f.y);
}

static inline __attribute__((always_inline))
float2 waves(thread const float2& p, thread const float& t)
{
    float2 slope = float2(0.0);
    for (int i = 0; i < 5; i++)
    {
        float4 w = _733[i];
        float2 param = (p * 0.449999988079071044921875) + float2(float(i) * 7.30000019073486328125);
        float bend = 1.60000002384185791015625 * _noise(param);
        slope += ((w.xy * _741[i]) * cos((((dot(w.xy, p) * w.z) - (w.w * t)) + bend) + (float(i) * 1.89999997615814208984375)));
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
float4 probes(thread const float3& p, constant Uniforms& _240, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float inside = 1.0 - smoothstep(10.0, 11.5, length(p.xy - _240.u_fx.zw));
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
    bool _590 = any(i < int2(0));
    bool _602;
    if (!_590)
    {
        _602 = any((i + int2(1)) >= int2(u_moon.get_width(), u_moon.get_height()));
    }
    else
    {
        _602 = _590;
    }
    if (_602)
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
float3 lit(thread const float3& p, thread const float3& n, thread const float3& albedo, constant Uniforms& _240, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_moon, sampler u_moonSmplr, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float3 param = p + (n * 0.300000011920928955078125);
    float4 around = probes(param, _240, u_probes, u_probesSmplr);
    float facing = fast::max(dot(n, float3(-0.7599999904632568359375, 0.07999999821186065673828125, 0.63999998569488525390625)), 0.0);
    float _989;
    if (facing > 0.0)
    {
        float3 param_1 = p;
        _989 = moon_seen(param_1, u_moon, u_moonSmplr) * facing;
    }
    else
    {
        _989 = 0.0;
    }
    float direct = _989;
    float3 moon = ((float3(0.300000011920928955078125, 0.4199999868869781494140625, 0.7200000286102294921875) * _240.u_mood.y) * ((0.4000000059604644775390625 * around.w) + (0.60000002384185791015625 * direct))) * _240.u_sky.xyz;
    float3 to = _240.u_light.xyz - p;
    float d = length(to);
    float reach = fast::max(1.0 - (d / fast::max(_240.u_light.w, 0.001000000047497451305389404296875)), 0.0);
    float3 lamp = float3(0.0);
    if (reach > 0.0)
    {
        float3 toward = to / float3(fast::max(d, 0.001000000047497451305389404296875));
        float square = fast::max(dot(n, toward), 0.0);
        float3 param_2 = -toward;
        float param_3 = d - (0.20000000298023223876953125 * (1.0 - square));
        float seen = lamp_seen(param_2, param_3, u_lantern, u_lanternSmplr);
        lamp = (((float3(2.2999999523162841796875, 1.37999999523162841796875, 0.60000002384185791015625) * _240.u_lamp.xyz) * powr(reach, 1.7000000476837158203125)) * ((0.119999997317790985107421875 * around.w) + (0.87999999523162841796875 * seen))) * (0.3400000035762786865234375 + (0.660000026226043701171875 * square));
    }
    float3 dread = float3(0.1599999964237213134765625, 0.0, 0.0) * _240.u_mood.z;
    return albedo * (((moon + lamp) + dread) + (around.xyz * 1.7999999523162841796875));
}

static inline __attribute__((always_inline))
float3 water(thread const float2& local, constant Uniforms& _240, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_moon, sampler u_moonSmplr, texture2d<float> u_probes, sampler u_probesSmplr, thread float3& v_pos)
{
    float t = _240.u_mood.x;
    float2 param = v_pos.xy;
    float param_1 = t;
    float2 slope = waves(param, param_1);
    float2 param_2 = local;
    float2 lies = unturned(param_2, _240);
    float2 param_3 = slope;
    float2 ripple = unturned(param_3, _240);
    float2 view = float2(lies.x - lies.y, (lies.x + lies.y) * 0.5) * 0.707099974155426025390625;
    float2 param_4 = (view + (float2(0.300000011920928955078125, -0.300000011920928955078125) * ripple.x)) + (float2(-0.20000000298023223876953125, 0.4000000059604644775390625) * ripple.y);
    float moon = 1.7999999523162841796875 * moon_face(param_4);
    float2 param_5 = v_pos.xy + (slope * 2.0);
    float tree = mirrored(param_5, u_moon, u_moonSmplr);
    float3 sky = ((float3(0.04500000178813934326171875, 0.085000000894069671630859375, 0.1500000059604644775390625) * (0.4000000059604644775390625 + (0.60000002384185791015625 * _240.u_mood.y))) * (1.0 + (2.0 * dot(ripple, float2(0.699999988079071044921875))))) * _240.u_sky.xyz;
    float3 glow = (((float3(0.12999999523162841796875, 0.180000007152557373046875, 0.2599999904632568359375) * moon) * (0.4000000059604644775390625 + _240.u_mood.y)) * (1.0 - tree)) * _240.u_sky.xyz;
    float3 param_6 = v_pos;
    float3 param_7 = float3(0.0, 0.0, 1.0);
    float3 param_8 = float3(0.5);
    return (mix(sky, float3(0.008000000379979610443115234375, 0.01600000075995922088623046875, 0.0240000002086162567138671875), float3(tree)) + glow) + (lit(param_6, param_7, param_8, _240, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr, u_probes, u_probesSmplr) * 0.070000000298023223876953125);
}

static inline __attribute__((always_inline))
float2 turned(thread const float2& v, constant Uniforms& _240)
{
    return float2((v.x * _240.u_turn.x) - (v.y * _240.u_turn.y), (v.x * _240.u_turn.y) + (v.y * _240.u_turn.x));
}

static inline __attribute__((always_inline))
float bank(thread const float2& p, constant Uniforms& _240)
{
    float t = _240.u_mood.x;
    float2 param = (p * 0.300000011920928955078125) + (float2(0.1599999964237213134765625, 0.0500000007450580596923828125) * t);
    float2 param_1 = (p * 0.949999988079071044921875) - (float2(0.0500000007450580596923828125, 0.10999999940395355224609375) * t);
    return smoothstep(0.4600000083446502685546875, 0.800000011920928955078125, (_noise(param) * 0.699999988079071044921875) + (_noise(param_1) * 0.300000011920928955078125));
}

static inline __attribute__((always_inline))
float3 mist(thread const float3& c, thread const float3& p, constant Uniforms& _240, texture2d<float> u_moon, sampler u_moonSmplr)
{
    float t = _240.u_mood.x;
    float2 param = p.xy;
    float low = bank(param, _240) * (1.0 - smoothstep(0.1500000059604644775390625, 1.10000002384185791015625, p.z));
    float2 param_1 = (((p.xy + float2(p.z * 0.699999988079071044921875)) * 0.10999999940395355224609375) - (float2(0.04500000178813934326171875, 0.0199999995529651641845703125) * t)) + float2(31.0);
    float high = smoothstep(0.5, 0.89999997615814208984375, _noise(param_1)) * (1.0 - smoothstep(1.0, 3.5, p.z));
    float2 param_2 = p.xy;
    return c + (((((float3(0.054999999701976776123046875, 0.085000000894069671630859375, 0.125) * _240.u_mood.y) * (low + (high * 0.550000011920928955078125))) * (1.0 + (1.60000002384185791015625 * damp(param_2, u_moon, u_moonSmplr)))) * _240.u_sky.xyz) * _240.u_lamp.w);
}

static inline __attribute__((always_inline))
float3 lamplit(thread const float3& c, thread const float3& p, constant Uniforms& _240, texture2d<float> u_fog, sampler u_fogSmplr)
{
    if (_240.u_light.w <= 0.0)
    {
        return c;
    }
    float2 param = float2(1.22399997711181640625);
    float2 slant = turned(param, _240);
    float2 g = p.xy + (slant * p.z);
    float2 off = abs((g - _240.u_light.xy) - ((slant * 2.0) * 0.5));
    bool _1204 = fast::max(off.x, off.y) > 12.700000762939453125;
    bool _1211;
    if (!_1204)
    {
        _1211 = p.z >= 2.0;
    }
    else
    {
        _1211 = _1204;
    }
    if (_1211)
    {
        return c;
    }
    float4 at = u_fog.sample(u_fogSmplr, (g / float2(26.40000152587890625)), level(0.0));
    float h = (fast::max(p.z, 0.0) / 2.0) * 4.0;
    int i = int(h);
    float _1239;
    if (i < 3)
    {
        _1239 = at[i + 1];
    }
    else
    {
        _1239 = 0.0;
    }
    float s = mix(at[i], _1239, h - float(i));
    float2 param_1 = g;
    return c + ((((((float3(1.0, 0.699999988079071044921875, 0.4199999868869781494140625) * s) * s) * 1.10000002384185791015625) * (0.60000002384185791015625 + (0.800000011920928955078125 * bank(param_1, _240)))) * _240.u_lamp.xyz) * _240.u_lamp.w);
}

fragment main0_out main0(main0_in in [[stage_in]], constant Uniforms& _240 [[buffer(0)]], texture2d<float> u_lantern [[texture(0)]], texture2d<float> u_moon [[texture(1)]], texture2d<float> u_probes [[texture(2)]], texture2d<float> u_fog [[texture(3)]], sampler u_lanternSmplr [[sampler(0)]], sampler u_moonSmplr [[sampler(1)]], sampler u_probesSmplr [[sampler(2)]], sampler u_fogSmplr [[sampler(3)]], float4 gl_FragCoord [[position]])
{
    main0_out out = {};
    float material = floor(in.v_color.w + 0.5);
    bool mirror = _240.u_grid.z > 1.5;
    bool _1478 = _240.u_grid.z > 0.5;
    bool _1485;
    if (_1478)
    {
        _1485 = _240.u_grid.z < 2.5;
    }
    else
    {
        _1485 = _1478;
    }
    bool actor = _1485;
    float high = in.v_pos.z - (-0.20000000298023223876953125);
    bool fine = material >= 16.0;
    bool placed = _240.u_grid.w > 1.5;
    if (fine)
    {
        material -= 16.0;
    }
    bool _1508;
    if (fine)
    {
        _1508 = _240.u_grid.z < 0.5;
    }
    else
    {
        _1508 = fine;
    }
    bool _1514;
    if (_1508)
    {
        _1514 = _240.u_grid.w < 0.5;
    }
    else
    {
        _1514 = _1508;
    }
    if (_1514)
    {
        discard_fragment();
    }
    bool _1529;
    if (mirror)
    {
        _1529 = ((high < 0.0) || (material == 3.0)) || (material == 2.0);
    }
    else
    {
        _1529 = mirror;
    }
    if (_1529)
    {
        discard_fragment();
    }
    bool _1534 = material == 2.0;
    bool _1542;
    if (_1534)
    {
        float2 param = in.v_pos.xy;
        _1542 = damp(param, u_moon, u_moonSmplr) < 0.5;
    }
    else
    {
        _1542 = _1534;
    }
    if (_1542)
    {
        discard_fragment();
    }
    bool _1548 = _240.u_turn.z > 0.0;
    bool _1563;
    if (_1548)
    {
        float2 param_1 = gl_FragCoord.xy + _240.u_grid.xy;
        _1563 = bayer(param_1) < _240.u_turn.z;
    }
    else
    {
        _1563 = _1548;
    }
    if (_1563)
    {
        discard_fragment();
    }
    bool _1573 = ((!actor) || placed) && (!mirror);
    bool _1579;
    if (_1573)
    {
        _1579 = _240.u_fx.y > 0.5;
    }
    else
    {
        _1579 = _1573;
    }
    bool _1585 = (_1579 && (material != 3.0)) && (material != 2.0);
    bool _1592;
    if (_1585)
    {
        _1592 = in.v_pos.z > 0.25;
    }
    else
    {
        _1592 = _1585;
    }
    if (_1592)
    {
        float3 param_2 = in.v_pos;
        float3 here = iso(param_2, _240);
        float3 param_3 = _240.u_player.xyz + float3(0.0, 0.0, 0.800000011920928955078125);
        float3 him = iso(param_3, _240);
        float2 off = (here.xy - him.xy) / float2(_240.u_player.w);
        float hole = 1.0 - smoothstep(1.2000000476837158203125, 2.2999999523162841796875, length(off * float2(0.85000002384185791015625, 0.800000011920928955078125)) / _240.u_fx.y);
        bool _1635 = here.z < (him.z - 0.01200000010430812835693359375);
        bool _1649;
        if (_1635)
        {
            float2 param_4 = gl_FragCoord.xy + _240.u_grid.xy;
            _1649 = bayer(param_4) < (hole * 1.60000002384185791015625);
        }
        else
        {
            _1649 = _1635;
        }
        if (_1649)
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
            float2 param_5 = in.v_color.xy;
            c = water(param_5, _240, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr, u_probes, u_probesSmplr, in.v_pos);
        }
        else
        {
            if (placed)
            {
                float3 param_6 = in.v_pos;
                float3 param_7 = fast::normalize(in.v_normal);
                float3 param_8 = in.v_color.xyz * 1.7000000476837158203125;
                c = lit(param_6, param_7, param_8, _240, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr, u_probes, u_probesSmplr);
            }
            else
            {
                if (actor)
                {
                    float3 n = fast::normalize(in.v_normal);
                    float2 param_9 = float2(-0.61000001430511474609375);
                    float3 view = float3(turned(param_9, _240), 0.5);
                    float2 param_10 = n.xy;
                    float3 seen = float3(unturned(param_10, _240), n.z);
                    float3 param_11 = in.v_pos;
                    float3 param_12 = n;
                    float3 param_13 = float3(1.2999999523162841796875);
                    float3 light = lit(param_11, param_12, param_13, _240, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr, u_probes, u_probesSmplr) + (float3(0.75, 0.85000002384185791015625, 1.0) * (0.14000000059604644775390625 + (0.23999999463558197021484375 * fast::max(dot(n, view), 0.0))));
                    float e = fast::max(light.x, fast::max(light.y, light.z));
                    float level0 = 0.3400000035762786865234375 + (0.17000000178813934326171875 * (((smoothstep(0.25, 0.449999988079071044921875, e) + smoothstep(0.449999988079071044921875, 0.699999988079071044921875, e)) + smoothstep(0.699999988079071044921875, 1.0499999523162841796875, e)) + smoothstep(1.0499999523162841796875, 1.60000002384185791015625, e)));
                    level0 *= (0.579999983310699462890625 + (0.560000002384185791015625 * smoothstep(-0.300000011920928955078125, 0.949999988079071044921875, dot(seen, float3(-0.7200000286102294921875, 0.119999997317790985107421875, 0.680000007152557373046875)))));
                    c = ((in.v_color.xyz * light) / float3(e)) * level0;
                    float rim = smoothstep(0.550000011920928955078125, 0.25, dot(n, view)) * smoothstep(0.20000000298023223876953125, 0.5, dot(seen, float3(-0.60000002384185791015625, 0.60000002384185791015625, 0.5)));
                    c += ((float3(0.07999999821186065673828125, 0.12999999523162841796875, 0.2199999988079071044921875) * rim) * _240.u_sky.xyz);
                    c += float3(0.006000000052154064178466796875);
                }
                else
                {
                    float _1808;
                    if (material == 3.0)
                    {
                        float2 param_14 = in.v_pos.xy * 2.2999999523162841796875;
                        float2 param_15 = (in.v_pos.xy * 7.0) + float2(9.0);
                        _1808 = 0.3499999940395355224609375 + ((1.5 * _noise(param_14)) * _noise(param_15));
                    }
                    else
                    {
                        float2 param_16 = (in.v_pos.xy * 6.0) + float2(in.v_pos.z * 1.7000000476837158203125, in.v_pos.z * 5.0);
                        _1808 = 1.10000002384185791015625 + (1.0 * _noise(param_16));
                    }
                    float grain = _1808;
                    float3 param_17 = in.v_pos;
                    float3 param_18 = fast::normalize(in.v_normal);
                    float3 param_19 = in.v_color.xyz * grain;
                    c = lit(param_17, param_18, param_19, _240, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr, u_probes, u_probesSmplr);
                }
            }
        }
    }
    if ((!actor) || placed)
    {
        float3 param_20 = c;
        float3 param_21 = in.v_pos;
        c = mist(param_20, param_21, _240, u_moon, u_moonSmplr);
    }
    if (((!actor) || placed) && (material != 6.0))
    {
        float3 param_22 = c;
        float3 param_23 = in.v_pos;
        c = lamplit(param_22, param_23, _240, u_fog, u_fogSmplr);
    }
    bool _1894;
    if (actor)
    {
        _1894 = fast::max(c.x, fast::max(c.y, c.z)) == 0.0;
    }
    else
    {
        _1894 = actor;
    }
    bool shadow = _1894;
    bool _1907;
    if (shadow)
    {
        float2 param_24 = gl_FragCoord.xy + _240.u_grid.xy;
        _1907 = bayer(param_24) > 0.60000002384185791015625;
    }
    else
    {
        _1907 = shadow;
    }
    if (_1907)
    {
        discard_fragment();
    }
    if (mirror)
    {
        if (shadow)
        {
            discard_fragment();
        }
        float _1922;
        if (actor)
        {
            _1922 = mix(1.0, 0.60000002384185791015625, smoothstep(0.300000011920928955078125, 2.400000095367431640625, high));
        }
        else
        {
            _1922 = mix(0.800000011920928955078125, 0.300000011920928955078125, smoothstep(0.300000011920928955078125, 5.0, high));
        }
        out.frag = float4(c, _1922);
        return out;
    }
    out.frag = float4(c, (material + 1.0) / 16.0);
    return out;
}

//@ cells.vert e00aec7ad340f066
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

//@ cells.frag 79ac692a65ca7a43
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
    float inside = 1.0;
    if (_78.u_turn.w > 0.0)
    {
        float size = 1.0 - ((_78.u_turn.w * 0.4000000059604644775390625) * (1.0 - bright));
        float2 param_1 = id + float2(7.0);
        float _274 = hash(param_1);
        glyph = (((glyph - float2(0.5)) / float2(size)) + float2(0.5)) + float2(0.0, ((_274 - 0.5) * 0.1599999964237213134765625) * _78.u_turn.w);
        bool _287 = all(glyph >= float2(0.0));
        bool _294;
        if (_287)
        {
            _294 = all(glyph <= float2(1.0));
        }
        else
        {
            _294 = _287;
        }
        inside = float(_294);
    }
    float2 to_uv = float2(32.0, 52.0) / float2(int2(tex0.get_width(), tex0.get_height()));
    float lod = log2(fast::max(32.0 / _78.u_cell.x, 52.0 / _78.u_cell.y));
    float2 levels = fast::clamp(float2(floor(x)) + float2(0.0, 1.0), float2(0.0), float2(15.0));
    float ink = mix(tex0.sample(tex0Smplr, ((float2(levels.x, row) + glyph) * to_uv), level(lod)).x, tex0.sample(tex0Smplr, ((float2(levels.y, row) + glyph) * to_uv), level(lod)).x, smoothstep(0.75, 1.0, fract(x)));
    ink *= inside;
    float material = floor((c.w * 16.0) + 0.5) - 1.0;
    if (material == 2.0)
    {
        ink *= 0.449999988079071044921875;
    }
    float3 color = (fast::min(c.xyz, float3(1.0)) * 0.2199999988079071044921875) + (((c.xyz / float3(peak)) * bright) * ink);
    float wash = _78.u_turn.w;
    if (wash > 0.0)
    {
        color = ((fast::min(c.xyz, float3(1.0)) * mix(0.2199999988079071044921875, 0.699999988079071044921875, wash)) + ((((c.xyz / float3(peak)) * bright) * ink) * (1.0 - (0.64999997615814208984375 * wash)))) + ((float3(0.00999999977648258209228515625, 0.01600000075995922088623046875, 0.0280000008642673492431640625) * wash) * _78.u_sky.xyz);
    }
    float glows = float(material == 6.0);
    float3 param_2 = color;
    float param_3 = (out.gl_FragDepth * 2.0) - 1.0;
    float param_4 = 0.819999992847442626953125;
    float3 _444 = grade(param_2, param_3, param_4, _78);
    out.frag = float4(_444, glows);
    return out;
}

//@ letters.vert 38d0c78a07daf7a1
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

//@ letters.frag b4be2fc6ecb890b7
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
};

constant spvUnsafeArray<float4, 5> _338 = spvUnsafeArray<float4, 5>({ float4(0.939999997615814208984375, 0.3400000035762786865234375, 0.89999997615814208984375, 0.699999988079071044921875), float4(0.2599999904632568359375, 0.9700000286102294921875, 2.2999999523162841796875, 1.2999999523162841796875), float4(-0.769999980926513671875, 0.63999998569488525390625, 3.400000095367431640625, 1.60000002384185791015625), float4(0.63999998569488525390625, -0.769999980926513671875, 4.599999904632568359375, 2.099999904632568359375), float4(-0.17000000178813934326171875, -0.980000019073486328125, 6.099999904632568359375, 2.400000095367431640625) });
constant spvUnsafeArray<float, 5> _347 = spvUnsafeArray<float, 5>({ 0.0500000007450580596923828125, 0.064999997615814208984375, 0.054999999701976776123046875, 0.04500000178813934326171875, 0.02999999932944774627685546875 });
constant spvUnsafeArray<float2, 6> _633 = spvUnsafeArray<float2, 6>({ float2(1.0, 0.0), float2(0.0, 1.0), float2(1.0), float2(-1.0, 1.0), float2(2.0, 0.0), float2(0.0, 2.0) });

struct main0_out
{
    float4 frag [[color(0)]];
    float gl_FragDepth [[depth(any)]];
};

static inline __attribute__((always_inline))
bool on_water(constant Uniforms& _170, thread float4& gl_FragCoord, texture2d<float> tex4, sampler tex4Smplr)
{
    float2 size = round((float2(6.0, 10.0) * _170.u_view.w) / float2(720.0)) * _170.u_view.z;
    int2 at = int2((gl_FragCoord.xy + mod(_170.u_view.xy, size)) / size);
    return (floor((tex4.read(uint2(at), 0).w * 16.0) + 0.5) - 1.0) == 2.0;
}

static inline __attribute__((always_inline))
float2 turned(thread const float2& v, constant Uniforms& _170)
{
    return float2((v.x * _170.u_turn.x) - (v.y * _170.u_turn.y), (v.x * _170.u_turn.y) + (v.y * _170.u_turn.x));
}

static inline __attribute__((always_inline))
float3 afloat(thread float2& px, constant Uniforms& _170)
{
    px = (px + _170.u_view.xy) / float2(_170.u_player.w);
    float away = 2.0 * (px.y - (-0.17319999635219573974609375));
    float2 param = float2(away + px.x, away - px.x) * 0.707106769084930419921875;
    return float3(turned(param, _170), -0.20000000298023223876953125);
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
    float _137 = hash(param);
    float2 param_1 = i + float2(1.0, 0.0);
    float _144 = hash(param_1);
    float2 param_2 = i + float2(0.0, 1.0);
    float _152 = hash(param_2);
    float2 param_3 = i + float2(1.0);
    float _157 = hash(param_3);
    return mix(mix(_137, _144, f.x), mix(_152, _157, f.x), f.y);
}

static inline __attribute__((always_inline))
float2 waves(thread const float2& p, thread const float& t)
{
    float2 slope = float2(0.0);
    for (int i = 0; i < 5; i++)
    {
        float4 w = _338[i];
        float2 param = (p * 0.449999988079071044921875) + float2(float(i) * 7.30000019073486328125);
        float bend = 1.60000002384185791015625 * _noise(param);
        slope += ((w.xy * _347[i]) * cos((((dot(w.xy, p) * w.z) - (w.w * t)) + bend) + (float(i) * 1.89999997615814208984375)));
    }
    return slope;
}

static inline __attribute__((always_inline))
float2 unturned(thread const float2& v, constant Uniforms& _170)
{
    return float2((v.x * _170.u_turn.x) + (v.y * _170.u_turn.y), (v.y * _170.u_turn.x) - (v.x * _170.u_turn.y));
}

static inline __attribute__((always_inline))
float3 iso(thread const float3& p, constant Uniforms& _170)
{
    float2 param = p.xy;
    float2 q = unturned(param, _170);
    float right = (q.x - q.y) * 0.707106769084930419921875;
    float away = (q.x + q.y) * 0.707106769084930419921875;
    float depth = (((away * 0.865999996662139892578125) - (p.z * 0.5)) - _170.u_mood.w) / 40.0;
    return float3(float2(right, (away * 0.5) + (p.z * 0.865999996662139892578125)) * _170.u_player.w, depth);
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
    bool _519 = c.w > 0.0;
    bool _527;
    if (_519)
    {
        float3 param = c.xyz;
        _527 = peak(param) > 0.0;
    }
    else
    {
        _527 = _519;
    }
    return _527;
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
float3 grade(thread float3& c, thread const float& depth, thread const float& fade, constant Uniforms& _170)
{
    float far = smoothstep(0.02999999932944774627685546875, 0.2599999904632568359375, depth);
    float near = smoothstep(0.0, -0.180000007152557373046875, depth);
    float grey = dot(c, float3(0.300000011920928955078125, 0.550000011920928955078125, 0.1500000059604644775390625));
    c = mix(c, ((float3(0.02999999932944774627685546875, 0.0579999983310699462890625, 0.100000001490116119384765625) * _170.u_mood.y) + (float3(0.300000011920928955078125, 0.4199999868869781494140625, 0.62000000476837158203125) * grey)) * _170.u_sky.xyz, float3(far * 0.64999997615814208984375));
    c = fast::max(mix(float3(grey), c, float3(1.0 + (near * 0.300000011920928955078125))), float3(0.0)) * (1.0 - (near * 0.119999997317790985107421875));
    float3 past = float3(0.085000000894069671630859375, 0.085000000894069671630859375, 0.078000001609325408935546875) + (float3(0.980000019073486328125, 0.949999988079071044921875, 0.839999973773956298828125) * dot(c, float3(0.300000011920928955078125, 0.550000011920928955078125, 0.1500000059604644775390625)));
    return mix(c, past, float3(_170.u_fx.x * fade));
}

static inline __attribute__((always_inline))
void put(thread const float3& c, thread const float& depth, thread const float& glows, constant Uniforms& _170, thread float& gl_FragDepth, thread float4& frag)
{
    gl_FragDepth = (_170.u_grid.w > 0.5) ? 0.0 : depth;
    float3 param = c;
    float param_1 = (gl_FragDepth * 2.0) - 1.0;
    float param_2 = (_170.u_grid.w > 0.5) ? 0.4099999964237213134765625 : 0.550000011920928955078125;
    float3 _815 = grade(param, param_1, param_2, _170);
    frag = float4(_815, (_170.u_grid.w > 0.5) ? 0.0 : glows);
}

static inline __attribute__((always_inline))
float beyond(thread const float2& cell, thread const float2& step_, thread const float& depth, texture2d<float> tex1, sampler tex1Smplr, texture2d<float> tex3, sampler tex3Smplr)
{
    int2 p = int2(((cell + step_) + float2(0.5)) * float2(4.0, 6.0));
    int2 param = p;
    float _608;
    if (solid_at(param, tex1, tex1Smplr))
    {
        _608 = (tex3.read(uint2(p), 0).x - depth) / 0.0108000002801418304443359375;
    }
    else
    {
        _608 = 9.0;
    }
    return _608;
}

static inline __attribute__((always_inline))
float3 relief(thread const float2& cell, thread const float& depth, texture2d<float> tex1, sampler tex1Smplr, texture2d<float> tex3, sampler tex3Smplr)
{
    float shade = 0.0;
    float edge = 0.0;
    float sum = 0.0;
    float count = 0.0;
    float2 _695;
    float _711;
    for (int i = 0; i < 6; i++)
    {
        float2 param = cell;
        float2 param_1 = _633[i];
        float param_2 = depth;
        float a = beyond(param, param_1, param_2, tex1, tex1Smplr, tex3, tex3Smplr);
        float2 param_3 = cell;
        float2 param_4 = -_633[i];
        float param_5 = depth;
        float b = beyond(param_3, param_4, param_5, tex1, tex1Smplr, tex3, tex3Smplr);
        float reach = (i < 4) ? 1.0 : 0.60000002384185791015625;
        for (int side = 0; side < 2; side++)
        {
            float here = (side == 0) ? a : b;
            float there = (side == 0) ? b : a;
            if (side == 0)
            {
                _695 = _633[i];
            }
            else
            {
                _695 = -_633[i];
            }
            float2 to = _695;
            if (there < 8.0)
            {
                _711 = fast::clamp(-there, -0.119999997317790985107421875, 0.119999997317790985107421875);
            }
            else
            {
                _711 = 0.0;
            }
            float slope = _711;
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

fragment main0_out main0(constant Uniforms& _170 [[buffer(0)]], texture2d<float> tex0 [[texture(0)]], texture2d<float> tex1 [[texture(1)]], texture2d<float> tex2 [[texture(2)]], texture2d<float> tex3 [[texture(3)]], texture2d<float> tex4 [[texture(4)]], sampler tex0Smplr [[sampler(0)]], sampler tex1Smplr [[sampler(1)]], sampler tex2Smplr [[sampler(2)]], sampler tex3Smplr [[sampler(3)]], sampler tex4Smplr [[sampler(4)]], float4 gl_FragCoord [[position]])
{
    main0_out out = {};
    float2 at = (gl_FragCoord.xy + _170.u_cell.zw) / _170.u_cell.xy;
    float2 cell = floor(at);
    float2 from = cell;
    bool mirror = _170.u_grid.z > 1.5;
    float sheet = 0.0;
    float facing = 1.0;
    if (mirror)
    {
        if (!on_water(_170, gl_FragCoord, tex4, tex4Smplr))
        {
            discard_fragment();
        }
        float2 param = ((cell + float2(0.5)) * _170.u_cell.xy) - _170.u_cell.zw;
        float3 _911 = afloat(param, _170);
        float2 param_1 = _911.xy;
        float param_2 = _170.u_mood.x;
        float2 param_3 = waves(param_1, param_2);
        float2 slope = unturned(param_3, _170);
        float2 swerve = float2(slope.x - slope.y, slope.x + slope.y);
        from += (((swerve * float2(0.550000011920928955078125, 0.3499999940395355224609375)) * _170.u_player.w) / _170.u_cell.xy);
        facing = smoothstep(-0.1599999964237213134765625, 0.0199999995529651641845703125, swerve.y);
        float2 param_4 = gl_FragCoord.xy;
        float3 _953 = afloat(param_4, _170);
        float3 param_5 = _953;
        sheet = ((iso(param_5, _170).z * 0.5) + 0.5) - 0.00200000009499490261077880859375;
    }
    float4 sum = float4(0.0);
    float4 best = float4(0.0);
    float top = 0.0;
    float low = 1.0;
    float mean = 0.0;
    spvUnsafeArray<float, 6> v;
    for (int i = 0; i < 6; i++)
    {
        float2 param_6 = ((from * float2(4.0, 6.0)) + (float2(float(i % 2), float(2 - (i / 2))) * 2.0)) + float2(1.0);
        float4 c = tap(param_6, tex1, tex1Smplr);
        sum += (c / float4(6.0));
        float3 param_7 = c.xyz;
        v[i] = powr(fast::min(peak(param_7), 1.0), 0.60000002384185791015625);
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
    float2 param_8 = from;
    float param_9;
    float _1045 = nearest(param_8, param_9, tex1, tex1Smplr, tex3, tex3Smplr);
    float cover = param_9;
    float depth = _1045;
    if (cover == 0.0)
    {
        bool _1063;
        if (!mirror)
        {
            _1063 = tex1.read(uint2(int2(at * float2(4.0, 6.0))), 0).w == 0.0;
        }
        else
        {
            _1063 = mirror;
        }
        if (_1063)
        {
            discard_fragment();
        }
        if (on_water(_170, gl_FragCoord, tex4, tex4Smplr))
        {
            discard_fragment();
        }
        float3 param_10 = float3(0.0);
        float param_11 = depth;
        float param_12 = 0.0;
        put(param_10, param_11, param_12, _170, out.gl_FragDepth, out.frag);
        return out;
    }
    bool drawing = _170.u_grid.w > 0.5;
    bool even = low > (0.800000011920928955078125 * top);
    float steps = even ? 2.0 : 3.0;
    if (drawing && even)
    {
        float _1097;
        if (top < 0.5)
        {
            _1097 = 1.0;
        }
        else
        {
            _1097 = (top < 0.800000011920928955078125) ? 2.0 : 3.0;
        }
        steps = _1097;
    }
    float close_by = smoothstep(8.0, 11.0, _170.u_player.w / _170.u_cell.y);
    float3 _1115;
    if (drawing)
    {
        _1115 = float3(0.0);
    }
    else
    {
        float2 param_13 = from;
        float param_14 = depth;
        _1115 = relief(param_13, param_14, tex1, tex1Smplr, tex3, tex3Smplr) * close_by;
    }
    float3 form = _1115;
    steps *= ((1.0 + (0.25 * fast::min(form.z, 0.0))) - (0.20000000298023223876953125 * form.x));
    int2 key = int2(0);
    for (int i_1 = 0; i_1 < 6; i_1++)
    {
        int level0 = int((steps * powr(v[i_1] / top, 1.60000002384185791015625)) + 0.5);
        int _1162 = i_1 / 3;
        key[_1162] += (level0 << (2 * (i_1 % 3)));
    }
    float2 param_15 = cell + _170.u_grid.xy;
    float _1186 = hash(param_15);
    float letter = floor((tex2.read(uint2(key), 0)[int(_1186 * 4.0) & 3] * 255.0) + 0.5);
    float2 in_cell = fract(at);
    float2 slot = float2(mod(letter, 16.0), floor(letter / 16.0));
    float2 px = ((slot + float2(in_cell.x, 0.0)) * float2(32.0, 52.0)) + float2(0.0, 0.0 + ((1.0 - in_cell.y) * 40.0));
    float lod = log2(fast::max(32.0 / _170.u_cell.x, 40.0 / _170.u_cell.y)) - 0.800000011920928955078125;
    float ink = tex0.sample(tex0Smplr, (px / float2(int2(tex0.get_width(), tex0.get_height()))), level(lod)).x;
    float _1247;
    if (top < 0.0500000007450580596923828125)
    {
        _1247 = 0.0;
    }
    else
    {
        _1247 = 0.25 + (0.949999988079071044921875 * top);
    }
    float lit = _1247;
    if (drawing)
    {
        lit = 0.07999999821186065673828125 + ((1.10000002384185791015625 * top) * top);
        lit *= mix(0.300000011920928955078125, 1.0, smoothstep(0.5, 0.949999988079071044921875, mean / fast::max(top, 0.001000000047497451305389404296875)));
    }
    float backing = drawing ? 0.2199999988079071044921875 : 0.300000011920928955078125;
    float _1279;
    if (drawing)
    {
        _1279 = 0.0;
    }
    else
    {
        _1279 = _170.u_turn.w;
    }
    float wash = _1279;
    float3 own = sum.xyz / float3(fast::max(cover, 0.5));
    if (wash > 0.0)
    {
        float4 texel = tex1.read(uint2(int2(from * float2(4.0, 6.0))), 0);
        bool _1307 = texel.w > 0.0;
        bool _1315;
        if (_1307)
        {
            float3 param_16 = texel.xyz;
            _1315 = peak(param_16) > 0.0;
        }
        else
        {
            _1315 = _1307;
        }
        bool there = _1315;
        if ((!there) && (ink < 0.3499999940395355224609375))
        {
            bool _1330;
            if (!mirror)
            {
                _1330 = texel.w == 0.0;
            }
            else
            {
                _1330 = mirror;
            }
            bool _1335;
            if (!_1330)
            {
                _1335 = on_water(_170, gl_FragCoord, tex4, tex4Smplr);
            }
            else
            {
                _1335 = _1330;
            }
            if (_1335)
            {
                discard_fragment();
            }
            float3 param_17 = float3(0.0);
            float param_18 = depth;
            float param_19 = 0.0;
            put(param_17, param_18, param_19, _170, out.gl_FragDepth, out.frag);
            return out;
        }
        float3 _1346;
        if (there)
        {
            _1346 = mix(sum.xyz / float3(cover), texel.xyz, float3(0.699999988079071044921875));
        }
        else
        {
            _1346 = sum.xyz / float3(cover);
        }
        own = _1346;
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
    float3 param_20 = best.xyz;
    float3 c_1 = (own * backing) + (((best.xyz / float3(fast::max(peak(param_20), 0.0040000001899898052215576171875))) * lit) * ink);
    float3 param_21 = c_1;
    c_1 = mix(c_1, (((c_1 * c_1) / float3(fast::max(peak(param_21), 0.0040000001899898052215576171875))) * 0.3499999940395355224609375) + (c_1 * 0.119999997317790985107421875), float3(form.x * 0.949999988079071044921875));
    c_1 *= ((1.0 + (0.20000000298023223876953125 * form.z)) + (0.300000011920928955078125 * form.y));
    c_1 += (((float3(0.0199999995529651641845703125, 0.0320000015199184417724609375, 0.0599999986588954925537109375) * _170.u_sky.xyz) * form.y) * (0.4000000059604644775390625 + ink));
    if (mirror)
    {
        out.gl_FragDepth = sheet;
        c_1 = fast::min(c_1, float3(0.800000011920928955078125)) * float3(0.660000026226043701171875, 0.7599999904632568359375, 1.0);
        float3 param_22 = c_1;
        float param_23 = (sheet * 2.0) - 1.0;
        float param_24 = 0.550000011920928955078125;
        float3 _1466 = grade(param_22, param_23, param_24, _170);
        out.frag = float4(_1466, best.w * mix(0.449999988079071044921875, 1.0, facing));
        return out;
    }
    bool _1482 = best.w > 0.4199999868869781494140625;
    bool _1489;
    if (_1482)
    {
        _1489 = best.w < 0.4699999988079071044921875;
    }
    else
    {
        _1489 = _1482;
    }
    float3 param_25 = c_1;
    float param_26 = drawing ? 0.0 : depth;
    float param_27 = float(_1489);
    put(param_25, param_26, param_27, _170, out.gl_FragDepth, out.frag);
    return out;
}

//@ bright.vert 31b059bd5bcb6fa4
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

//@ bright.frag b87dd056056a7769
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

//@ blur.vert 13806aea0f821799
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

//@ blur.frag 2c866544282999ae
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

//@ compose.vert e00aec7ad340f066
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

//@ compose.frag c193b5ecc3fb7c59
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
    float2 at = gl_FragCoord.xy;
    if (any(_72.u_cell.xy != float2(0.0)))
    {
        float2 _95;
        if (dot(at, _72.u_grid.xy) > _72.u_grid.z)
        {
            _95 = _72.u_cell.xy;
        }
        else
        {
            _95 = -_72.u_cell.xy;
        }
        at -= _95;
    }
    float2 uv = at / _72.u_view.zw;
    float3 c = tex0.sample(tex0Smplr, uv).xyz;
    float3 glow = tex1.sample(tex1Smplr, uv).xyz;
    glow *= (((float3(1.0) - (c * 0.699999988079071044921875)) * (0.60000002384185791015625 / (1.0 + (1.5 * fast::max(glow.x, fast::max(glow.y, glow.z)))))) * _72.u_sky.w);
    float3 _165;
    if (all(glow == float3(0.0)))
    {
        _165 = float3(0.0);
    }
    else
    {
        float2 param = gl_FragCoord.xy;
        _165 = float3((bayer(param) - 0.5) / 255.0);
    }
    float3 grain = _165;
    out.frag = float4((c + glow) + grain, 1.0);
    return out;
}

//@ glyph.vert fbb1565ab0f15ddc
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
};

constant spvUnsafeArray<float4, 5> _693 = spvUnsafeArray<float4, 5>({ float4(0.939999997615814208984375, 0.3400000035762786865234375, 0.89999997615814208984375, 0.699999988079071044921875), float4(0.2599999904632568359375, 0.9700000286102294921875, 2.2999999523162841796875, 1.2999999523162841796875), float4(-0.769999980926513671875, 0.63999998569488525390625, 3.400000095367431640625, 1.60000002384185791015625), float4(0.63999998569488525390625, -0.769999980926513671875, 4.599999904632568359375, 2.099999904632568359375), float4(-0.17000000178813934326171875, -0.980000019073486328125, 6.099999904632568359375, 2.400000095367431640625) });
constant spvUnsafeArray<float, 5> _701 = spvUnsafeArray<float, 5>({ 0.0500000007450580596923828125, 0.064999997615814208984375, 0.054999999701976776123046875, 0.04500000178813934326171875, 0.02999999932944774627685546875 });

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
float2 unturned(thread const float2& v, constant Uniforms& _191)
{
    return float2((v.x * _191.u_turn.x) + (v.y * _191.u_turn.y), (v.y * _191.u_turn.x) - (v.x * _191.u_turn.y));
}

static inline __attribute__((always_inline))
float4 probe(thread const int3& at, texture2d<float> u_probes, sampler u_probesSmplr)
{
    int2 xy = int2(mod(float2(at.xy), float2(48.0)));
    float4 t = u_probes.read(uint2(int2(xy.x + (48 * clamp(at.z, 0, 5)), xy.y)), 0);
    return float4(t.xyz * t.xyz, t.w);
}

static inline __attribute__((always_inline))
float4 probes(thread const float3& p, constant Uniforms& _191, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float inside = 1.0 - smoothstep(10.0, 11.5, length(p.xy - _191.u_fx.zw));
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
    bool _604 = any(i < int2(0));
    bool _616;
    if (!_604)
    {
        _616 = any((i + int2(1)) >= int2(u_moon.get_width(), u_moon.get_height()));
    }
    else
    {
        _616 = _604;
    }
    if (_616)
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
float3 lit(thread const float3& p, thread const float3& n, thread const float3& albedo, constant Uniforms& _191, texture2d<float> u_lantern, sampler u_lanternSmplr, texture2d<float> u_moon, sampler u_moonSmplr, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float3 param = p + (n * 0.300000011920928955078125);
    float4 around = probes(param, _191, u_probes, u_probesSmplr);
    float facing = fast::max(dot(n, float3(-0.7599999904632568359375, 0.07999999821186065673828125, 0.63999998569488525390625)), 0.0);
    float _929;
    if (facing > 0.0)
    {
        float3 param_1 = p;
        _929 = moon_seen(param_1, u_moon, u_moonSmplr) * facing;
    }
    else
    {
        _929 = 0.0;
    }
    float direct = _929;
    float3 moon = ((float3(0.300000011920928955078125, 0.4199999868869781494140625, 0.7200000286102294921875) * _191.u_mood.y) * ((0.4000000059604644775390625 * around.w) + (0.60000002384185791015625 * direct))) * _191.u_sky.xyz;
    float3 to = _191.u_light.xyz - p;
    float d = length(to);
    float reach = fast::max(1.0 - (d / fast::max(_191.u_light.w, 0.001000000047497451305389404296875)), 0.0);
    float3 lamp = float3(0.0);
    if (reach > 0.0)
    {
        float3 toward = to / float3(fast::max(d, 0.001000000047497451305389404296875));
        float square = fast::max(dot(n, toward), 0.0);
        float3 param_2 = -toward;
        float param_3 = d - (0.20000000298023223876953125 * (1.0 - square));
        float seen = lamp_seen(param_2, param_3, u_lantern, u_lanternSmplr);
        lamp = (((float3(2.2999999523162841796875, 1.37999999523162841796875, 0.60000002384185791015625) * _191.u_lamp.xyz) * powr(reach, 1.7000000476837158203125)) * ((0.119999997317790985107421875 * around.w) + (0.87999999523162841796875 * seen))) * (0.3400000035762786865234375 + (0.660000026226043701171875 * square));
    }
    float3 dread = float3(0.1599999964237213134765625, 0.0, 0.0) * _191.u_mood.z;
    return albedo * (((moon + lamp) + dread) + (around.xyz * 1.7999999523162841796875));
}

static inline __attribute__((always_inline))
float3 iso(thread const float3& p, constant Uniforms& _191)
{
    float2 param = p.xy;
    float2 q = unturned(param, _191);
    float right = (q.x - q.y) * 0.707106769084930419921875;
    float away = (q.x + q.y) * 0.707106769084930419921875;
    float depth = (((away * 0.865999996662139892578125) - (p.z * 0.5)) - _191.u_mood.w) / 40.0;
    return float3(float2(right, (away * 0.5) + (p.z * 0.865999996662139892578125)) * _191.u_player.w, depth);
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
    float _158 = hash(param);
    float2 param_1 = i + float2(1.0, 0.0);
    float _165 = hash(param_1);
    float2 param_2 = i + float2(0.0, 1.0);
    float _173 = hash(param_2);
    float2 param_3 = i + float2(1.0);
    float _178 = hash(param_3);
    return mix(mix(_158, _165, f.x), mix(_173, _178, f.x), f.y);
}

static inline __attribute__((always_inline))
float bank(thread const float2& p, constant Uniforms& _191)
{
    float t = _191.u_mood.x;
    float2 param = (p * 0.300000011920928955078125) + (float2(0.1599999964237213134765625, 0.0500000007450580596923828125) * t);
    float2 param_1 = (p * 0.949999988079071044921875) - (float2(0.0500000007450580596923828125, 0.10999999940395355224609375) * t);
    return smoothstep(0.4600000083446502685546875, 0.800000011920928955078125, (_noise(param) * 0.699999988079071044921875) + (_noise(param_1) * 0.300000011920928955078125));
}

static inline __attribute__((always_inline))
float damp(thread const float2& p, texture2d<float> u_moon, sampler u_moonSmplr)
{
    int2 at = int2(floor(p / float2(0.125)));
    bool _1088 = any(at < int2(0));
    bool _1098;
    if (!_1088)
    {
        _1098 = any(at >= int2(u_moon.get_width(), u_moon.get_height()));
    }
    else
    {
        _1098 = _1088;
    }
    if (_1098)
    {
        return 0.0;
    }
    return u_moon.read(uint2(at), 0).w;
}

static inline __attribute__((always_inline))
float3 mist(thread const float3& c, thread const float3& p, constant Uniforms& _191, texture2d<float> u_moon, sampler u_moonSmplr)
{
    float t = _191.u_mood.x;
    float2 param = p.xy;
    float low = bank(param, _191) * (1.0 - smoothstep(0.1500000059604644775390625, 1.10000002384185791015625, p.z));
    float2 param_1 = (((p.xy + float2(p.z * 0.699999988079071044921875)) * 0.10999999940395355224609375) - (float2(0.04500000178813934326171875, 0.0199999995529651641845703125) * t)) + float2(31.0);
    float high = smoothstep(0.5, 0.89999997615814208984375, _noise(param_1)) * (1.0 - smoothstep(1.0, 3.5, p.z));
    float2 param_2 = p.xy;
    return c + (((((float3(0.054999999701976776123046875, 0.085000000894069671630859375, 0.125) * _191.u_mood.y) * (low + (high * 0.550000011920928955078125))) * (1.0 + (1.60000002384185791015625 * damp(param_2, u_moon, u_moonSmplr)))) * _191.u_sky.xyz) * _191.u_lamp.w);
}

static inline __attribute__((always_inline))
float2 turned(thread const float2& v, constant Uniforms& _191)
{
    return float2((v.x * _191.u_turn.x) - (v.y * _191.u_turn.y), (v.x * _191.u_turn.y) + (v.y * _191.u_turn.x));
}

static inline __attribute__((always_inline))
float3 lamplit(thread const float3& c, thread const float3& p, constant Uniforms& _191, texture2d<float> u_fog, sampler u_fogSmplr)
{
    if (_191.u_light.w <= 0.0)
    {
        return c;
    }
    float2 param = float2(1.22399997711181640625);
    float2 slant = turned(param, _191);
    float2 g = p.xy + (slant * p.z);
    float2 off = abs((g - _191.u_light.xy) - ((slant * 2.0) * 0.5));
    bool _1146 = fast::max(off.x, off.y) > 12.700000762939453125;
    bool _1153;
    if (!_1146)
    {
        _1153 = p.z >= 2.0;
    }
    else
    {
        _1153 = _1146;
    }
    if (_1153)
    {
        return c;
    }
    float4 at = u_fog.sample(u_fogSmplr, (g / float2(26.40000152587890625)), level(0.0));
    float h = (fast::max(p.z, 0.0) / 2.0) * 4.0;
    int i = int(h);
    float _1181;
    if (i < 3)
    {
        _1181 = at[i + 1];
    }
    else
    {
        _1181 = 0.0;
    }
    float s = mix(at[i], _1181, h - float(i));
    float2 param_1 = g;
    return c + ((((((float3(1.0, 0.699999988079071044921875, 0.4199999868869781494140625) * s) * s) * 1.10000002384185791015625) * (0.60000002384185791015625 + (0.800000011920928955078125 * bank(param_1, _191)))) * _191.u_lamp.xyz) * _191.u_lamp.w);
}

static inline __attribute__((always_inline))
float3 grade(thread float3& c, thread const float& depth, thread const float& fade, constant Uniforms& _191)
{
    float far = smoothstep(0.02999999932944774627685546875, 0.2599999904632568359375, depth);
    float near = smoothstep(0.0, -0.180000007152557373046875, depth);
    float grey = dot(c, float3(0.300000011920928955078125, 0.550000011920928955078125, 0.1500000059604644775390625));
    c = mix(c, ((float3(0.02999999932944774627685546875, 0.0579999983310699462890625, 0.100000001490116119384765625) * _191.u_mood.y) + (float3(0.300000011920928955078125, 0.4199999868869781494140625, 0.62000000476837158203125) * grey)) * _191.u_sky.xyz, float3(far * 0.64999997615814208984375));
    c = fast::max(mix(float3(grey), c, float3(1.0 + (near * 0.300000011920928955078125))), float3(0.0)) * (1.0 - (near * 0.119999997317790985107421875));
    float3 past_1 = float3(0.085000000894069671630859375, 0.085000000894069671630859375, 0.078000001609325408935546875) + (float3(0.980000019073486328125, 0.949999988079071044921875, 0.839999973773956298828125) * dot(c, float3(0.300000011920928955078125, 0.550000011920928955078125, 0.1500000059604644775390625)));
    return mix(c, past_1, float3(_191.u_fx.x * fade));
}

static inline __attribute__((always_inline))
float2 waves(thread const float2& p, thread const float& t)
{
    float2 slope = float2(0.0);
    for (int i = 0; i < 5; i++)
    {
        float4 w = _693[i];
        float2 param = (p * 0.449999988079071044921875) + float2(float(i) * 7.30000019073486328125);
        float bend = 1.60000002384185791015625 * _noise(param);
        slope += ((w.xy * _701[i]) * cos((((dot(w.xy, p) * w.z) - (w.w * t)) + bend) + (float(i) * 1.89999997615814208984375)));
    }
    return slope;
}

static inline __attribute__((always_inline))
float3 afloat(thread float2& px, constant Uniforms& _191)
{
    px = (px + _191.u_view.xy) / float2(_191.u_player.w);
    float away = 2.0 * (px.y - (-0.17319999635219573974609375));
    float2 param = float2(away + px.x, away - px.x) * 0.707106769084930419921875;
    return float3(turned(param, _191), -0.20000000298023223876953125);
}

static inline __attribute__((always_inline))
float4 to_clip(thread const float3& iso_px, constant Uniforms& _191)
{
    return float4((((iso_px.xy - _191.u_view.xy) / _191.u_view.zw) * 2.0) - float2(1.0), iso_px.z, 1.0);
}

vertex main0_out main0(main0_in in [[stage_in]], constant Uniforms& _191 [[buffer(0)]], texture2d<float> tex0 [[texture(0)]], texture2d<float> u_lantern [[texture(1)]], texture2d<float> u_moon [[texture(2)]], texture2d<float> u_probes [[texture(3)]], texture2d<float> u_fog [[texture(4)]], sampler tex0Smplr [[sampler(0)]], sampler u_lanternSmplr [[sampler(1)]], sampler u_moonSmplr [[sampler(2)]], sampler u_probesSmplr [[sampler(3)]], sampler u_fogSmplr [[sampler(4)]])
{
    main0_out out = {};
    float2 cell = fast::clamp(float2(in.corner.x + 0.5, 1.0 - in.corner.y), float2(0.015625, 0.009615384973585605621337890625), float2(0.984375, 0.990384638309478759765625));
    out.v_uv = ((float2(mod(in.style.x, 16.0), floor(in.style.x / 16.0) - 2.0) + cell) / float2(int2(tex0.get_width(), tex0.get_height()))) * float2(32.0, 52.0);
    float2 shape = float2((in.corner.x * 32.0) / 52.0, in.corner.y) * in.style.y;
    float t = _191.u_mood.x;
    float wind = ((sin(((t * 1.39999997615814208984375) + (in.pos.x * 0.60000002384185791015625)) + (in.pos.y * 0.4000000059604644775390625)) * 0.60000002384185791015625) + (sin(((t * 3.099999904632568359375) + (in.pos.x * 1.89999997615814208984375)) - in.pos.y) * 0.25)) + (sin((t * 0.310000002384185791015625) + (in.pos.y * 0.12999999523162841796875)) * 0.699999988079071044921875);
    float angle = in.style.z + (fast::max(in.style.w, 0.0) * wind);
    float2 off = in.pos.xy - _191.u_player.xy;
    float2 param = off;
    float2 lies = unturned(param, _191);
    float near = fast::max(1.0 - (length(off) / 0.75), 0.0);
    bool _1479 = in.pos.z < 0.800000011920928955078125;
    bool _1485;
    if (_1479)
    {
        _1485 = in.style.w > 0.0;
    }
    else
    {
        _1485 = _1479;
    }
    if (_1485)
    {
        angle -= ((fast::clamp((lies.x - lies.y) * 6.0, -1.0, 1.0) * near) * 1.10000002384185791015625);
    }
    float3 _1507;
    if (in.style.w < 0.0)
    {
        _1507 = in.color;
    }
    else
    {
        float3 param_1 = in.pos;
        float3 param_2 = float3(0.0, 0.0, 1.0);
        float3 param_3 = in.color;
        _1507 = lit(param_1, param_2, param_3, _191, u_lantern, u_lanternSmplr, u_moon, u_moonSmplr, u_probes, u_probesSmplr) * 1.5;
    }
    out.v_color = _1507;
    float3 param_4 = in.pos;
    float3 param_5 = _191.u_player.xyz + float3(0.0, 0.0, 0.89999997615814208984375);
    float2 from_player = (iso(param_4, _191).xy - iso(param_5, _191).xy) / float2(_191.u_player.w);
    float hole = 1.0 - smoothstep(2.0, 3.599999904632568359375, length(from_player * float2(0.85000002384185791015625, 1.0)) / fast::max(_191.u_fx.y, 1.0));
    bool _1556 = _191.u_fx.y > 0.5;
    bool _1562;
    if (_1556)
    {
        _1562 = in.style.w > (-2.0);
    }
    else
    {
        _1562 = _1556;
    }
    bool _1568;
    if (_1562)
    {
        _1568 = in.pos.z > 0.89999997615814208984375;
    }
    else
    {
        _1568 = _1562;
    }
    float _1569;
    if (_1568)
    {
        _1569 = 1.0 - smoothstep(0.300000011920928955078125, 0.699999988079071044921875, lies.x + lies.y);
    }
    else
    {
        _1569 = 0.0;
    }
    hole *= _1569;
    float peak = fast::max(out.v_color.x, fast::max(out.v_color.y, out.v_color.z));
    float2 param_6 = (in.pos.xy * 91.0) + float2(in.pos.z);
    float _1612 = hash(param_6);
    float size = smoothstep(0.01200000010430812835693359375, 0.02999999932944774627685546875, peak) * smoothstep((hole * 1.25) - 0.25, hole * 1.25, _1612);
    size *= (1.0 - _191.u_turn.z);
    if (size <= 0.0)
    {
        out.gl_Position = float4(2.0, 2.0, 2.0, 1.0);
        out.gl_Position.z = (out.gl_Position.z + out.gl_Position.w) * 0.5;       // Adjust clip-space for Metal
        out.gl_Position.y = -(out.gl_Position.y);    // Invert Y-axis for Metal
        return out;
    }
    shape *= size;
    bool _1638 = _191.u_cell.x > 0.0;
    bool _1644;
    if (_1638)
    {
        _1644 = in.style.w > 0.0;
    }
    else
    {
        _1644 = _1638;
    }
    if (_1644)
    {
        shape.x *= _191.u_cell.x;
    }
    bool _1655 = _191.u_fx.y > 0.5;
    bool _1661;
    if (_1655)
    {
        _1661 = in.style.w > 0.0;
    }
    else
    {
        _1661 = _1655;
    }
    bool _1667;
    if (_1661)
    {
        _1667 = in.pos.z < 0.89999997615814208984375;
    }
    else
    {
        _1667 = _1661;
    }
    if (_1667)
    {
        shape *= (1.0 - ((0.60000002384185791015625 * (1.0 - smoothstep(0.60000002384185791015625, 1.60000002384185791015625, length(off) / fast::max(_191.u_fx.y, 1.0)))) * smoothstep(0.0, 0.300000011920928955078125, -(lies.x + lies.y))));
    }
    float s = sin(angle);
    float c = cos(angle);
    float3 param_7 = in.pos;
    float3 at = iso(param_7, _191);
    if (in.style.w >= 0.0)
    {
        float3 param_8 = out.v_color;
        float3 param_9 = in.pos;
        float3 param_10 = mist(param_8, param_9, _191, u_moon, u_moonSmplr);
        float3 param_11 = in.pos;
        out.v_color = lamplit(param_10, param_11, _191, u_fog, u_fogSmplr);
    }
    if (_191.u_grid.z > 1.5)
    {
        out.v_color *= float3(0.36000001430511474609375, 0.4199999868869781494140625, 0.550000011920928955078125);
    }
    float3 param_12 = out.v_color;
    float param_13 = at.z;
    float param_14 = 0.819999992847442626953125;
    float3 _1730 = grade(param_12, param_13, param_14, _191);
    out.v_color = _1730;
    float3 _1745 = at;
    float2 _1747 = _1745.xy + ((float2x2(float2(c, s), float2(-s, c)) * shape) * _191.u_player.w);
    at.x = _1747.x;
    at.y = _1747.y;
    if (_191.u_grid.z > 1.5)
    {
        float3 param_15 = float3(in.pos.xy, -0.20000000298023223876953125);
        float line = iso(param_15, _191).y;
        at.y = fast::min((2.0 * line) - at.y, line);
        float2 param_16 = in.pos.xy;
        float param_17 = _191.u_mood.x;
        float2 param_18 = waves(param_16, param_17);
        float2 slope = unturned(param_18, _191);
        at.x += ((((slope.x - slope.y) * 0.550000011920928955078125) * _191.u_player.w) * fast::min(((line - at.y) / _191.u_player.w) * 2.0, 1.0));
        float2 param_19 = at.xy - _191.u_view.xy;
        float3 _1814 = afloat(param_19, _191);
        float3 param_20 = _1814;
        at.z = iso(param_20, _191).z - 0.0030000000260770320892333984375;
    }
    float3 param_21 = at;
    out.gl_Position = to_clip(param_21, _191);
    out.gl_Position.z = (out.gl_Position.z + out.gl_Position.w) * 0.5;       // Adjust clip-space for Metal
    out.gl_Position.y = -(out.gl_Position.y);    // Invert Y-axis for Metal
    return out;
}

//@ glyph.frag a48264ee0908391b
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

//@ floating.vert 34ed64a2282c5b08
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
};

constant spvUnsafeArray<float4, 5> _710 = spvUnsafeArray<float4, 5>({ float4(0.939999997615814208984375, 0.3400000035762786865234375, 0.89999997615814208984375, 0.699999988079071044921875), float4(0.2599999904632568359375, 0.9700000286102294921875, 2.2999999523162841796875, 1.2999999523162841796875), float4(-0.769999980926513671875, 0.63999998569488525390625, 3.400000095367431640625, 1.60000002384185791015625), float4(0.63999998569488525390625, -0.769999980926513671875, 4.599999904632568359375, 2.099999904632568359375), float4(-0.17000000178813934326171875, -0.980000019073486328125, 6.099999904632568359375, 2.400000095367431640625) });
constant spvUnsafeArray<float, 5> _718 = spvUnsafeArray<float, 5>({ 0.0500000007450580596923828125, 0.064999997615814208984375, 0.054999999701976776123046875, 0.04500000178813934326171875, 0.02999999932944774627685546875 });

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
    float _154 = hash(param);
    float2 param_1 = i + float2(1.0, 0.0);
    float _161 = hash(param_1);
    float2 param_2 = i + float2(0.0, 1.0);
    float _169 = hash(param_2);
    float2 param_3 = i + float2(1.0);
    float _174 = hash(param_3);
    return mix(mix(_154, _161, f.x), mix(_169, _174, f.x), f.y);
}

static inline __attribute__((always_inline))
float2 waves(thread const float2& p, thread const float& t)
{
    float2 slope = float2(0.0);
    for (int i = 0; i < 5; i++)
    {
        float4 w = _710[i];
        float2 param = (p * 0.449999988079071044921875) + float2(float(i) * 7.30000019073486328125);
        float bend = 1.60000002384185791015625 * _noise(param);
        slope += ((w.xy * _718[i]) * cos((((dot(w.xy, p) * w.z) - (w.w * t)) + bend) + (float(i) * 1.89999997615814208984375)));
    }
    return slope;
}

static inline __attribute__((always_inline))
float2 turned(thread const float2& v, constant Uniforms& _187)
{
    return float2((v.x * _187.u_turn.x) - (v.y * _187.u_turn.y), (v.x * _187.u_turn.y) + (v.y * _187.u_turn.x));
}

static inline __attribute__((always_inline))
float2 unturned(thread const float2& v, constant Uniforms& _187)
{
    return float2((v.x * _187.u_turn.x) + (v.y * _187.u_turn.y), (v.y * _187.u_turn.x) - (v.x * _187.u_turn.y));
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
    bool _567 = any(i < int2(0));
    bool _579;
    if (!_567)
    {
        _579 = any((i + int2(1)) >= int2(u_moon.get_width(), u_moon.get_height()));
    }
    else
    {
        _579 = _567;
    }
    if (_579)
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
float4 probes(thread const float3& p, constant Uniforms& _187, texture2d<float> u_probes, sampler u_probesSmplr)
{
    float inside = 1.0 - smoothstep(10.0, 11.5, length(p.xy - _187.u_fx.zw));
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
float bank(thread const float2& p, constant Uniforms& _187)
{
    float t = _187.u_mood.x;
    float2 param = (p * 0.300000011920928955078125) + (float2(0.1599999964237213134765625, 0.0500000007450580596923828125) * t);
    float2 param_1 = (p * 0.949999988079071044921875) - (float2(0.0500000007450580596923828125, 0.10999999940395355224609375) * t);
    return smoothstep(0.4600000083446502685546875, 0.800000011920928955078125, (_noise(param) * 0.699999988079071044921875) + (_noise(param_1) * 0.300000011920928955078125));
}

static inline __attribute__((always_inline))
float damp(thread const float2& p, texture2d<float> u_moon, sampler u_moonSmplr)
{
    int2 at = int2(floor(p / float2(0.125)));
    bool _988 = any(at < int2(0));
    bool _998;
    if (!_988)
    {
        _998 = any(at >= int2(u_moon.get_width(), u_moon.get_height()));
    }
    else
    {
        _998 = _988;
    }
    if (_998)
    {
        return 0.0;
    }
    return u_moon.read(uint2(at), 0).w;
}

static inline __attribute__((always_inline))
float3 mist(thread const float3& c, thread const float3& p, constant Uniforms& _187, texture2d<float> u_moon, sampler u_moonSmplr)
{
    float t = _187.u_mood.x;
    float2 param = p.xy;
    float low = bank(param, _187) * (1.0 - smoothstep(0.1500000059604644775390625, 1.10000002384185791015625, p.z));
    float2 param_1 = (((p.xy + float2(p.z * 0.699999988079071044921875)) * 0.10999999940395355224609375) - (float2(0.04500000178813934326171875, 0.0199999995529651641845703125) * t)) + float2(31.0);
    float high = smoothstep(0.5, 0.89999997615814208984375, _noise(param_1)) * (1.0 - smoothstep(1.0, 3.5, p.z));
    float2 param_2 = p.xy;
    return c + (((((float3(0.054999999701976776123046875, 0.085000000894069671630859375, 0.125) * _187.u_mood.y) * (low + (high * 0.550000011920928955078125))) * (1.0 + (1.60000002384185791015625 * damp(param_2, u_moon, u_moonSmplr)))) * _187.u_sky.xyz) * _187.u_lamp.w);
}

static inline __attribute__((always_inline))
float3 iso(thread const float3& p, constant Uniforms& _187)
{
    float2 param = p.xy;
    float2 q = unturned(param, _187);
    float right = (q.x - q.y) * 0.707106769084930419921875;
    float away = (q.x + q.y) * 0.707106769084930419921875;
    float depth = (((away * 0.865999996662139892578125) - (p.z * 0.5)) - _187.u_mood.w) / 40.0;
    return float3(float2(right, (away * 0.5) + (p.z * 0.865999996662139892578125)) * _187.u_player.w, depth);
}

static inline __attribute__((always_inline))
float3 grade(thread float3& c, thread const float& depth, thread const float& fade, constant Uniforms& _187)
{
    float far = smoothstep(0.02999999932944774627685546875, 0.2599999904632568359375, depth);
    float near = smoothstep(0.0, -0.180000007152557373046875, depth);
    float grey = dot(c, float3(0.300000011920928955078125, 0.550000011920928955078125, 0.1500000059604644775390625));
    c = mix(c, ((float3(0.02999999932944774627685546875, 0.0579999983310699462890625, 0.100000001490116119384765625) * _187.u_mood.y) + (float3(0.300000011920928955078125, 0.4199999868869781494140625, 0.62000000476837158203125) * grey)) * _187.u_sky.xyz, float3(far * 0.64999997615814208984375));
    c = fast::max(mix(float3(grey), c, float3(1.0 + (near * 0.300000011920928955078125))), float3(0.0)) * (1.0 - (near * 0.119999997317790985107421875));
    float3 past_1 = float3(0.085000000894069671630859375, 0.085000000894069671630859375, 0.078000001609325408935546875) + (float3(0.980000019073486328125, 0.949999988079071044921875, 0.839999973773956298828125) * dot(c, float3(0.300000011920928955078125, 0.550000011920928955078125, 0.1500000059604644775390625)));
    return mix(c, past_1, float3(_187.u_fx.x * fade));
}

static inline __attribute__((always_inline))
float4 to_clip(thread const float3& iso_px, constant Uniforms& _187)
{
    return float4((((iso_px.xy - _187.u_view.xy) / _187.u_view.zw) * 2.0) - float2(1.0), iso_px.z, 1.0);
}

vertex main0_out main0(main0_in in [[stage_in]], constant Uniforms& _187 [[buffer(0)]], texture2d<float> tex0 [[texture(0)]], texture2d<float> u_lantern [[texture(1)]], texture2d<float> u_moon [[texture(2)]], texture2d<float> u_probes [[texture(3)]], sampler tex0Smplr [[sampler(0)]], sampler u_lanternSmplr [[sampler(1)]], sampler u_moonSmplr [[sampler(2)]], sampler u_probesSmplr [[sampler(3)]])
{
    main0_out out = {};
    float2 cell = fast::clamp(float2(in.corner.x + 0.5, 1.0 - in.corner.y), float2(0.015625, 0.009615384973585605621337890625), float2(0.984375, 0.990384638309478759765625));
    out.v_uv = ((float2(mod(in.style.x, 16.0), floor(in.style.x / 16.0) - 2.0) + cell) / float2(int2(tex0.get_width(), tex0.get_height()))) * float2(32.0, 52.0);
    float2 shape = float2((in.corner.x * 32.0) / 52.0, in.corner.y) * in.style.y;
    float t = _187.u_mood.x;
    float run = (-2.0) - in.style.w;
    float2 param = in.pos.xy * 37.0;
    float _1216 = hash(param);
    float own = _1216;
    float3 p = in.pos;
    float size = in.style.y;
    float2 way = float2(cos(in.style.z), sin(in.style.z));
    if (run > 0.0)
    {
        float s = fract(((t * run) / 1.2999999523162841796875) + own);
        float3 _1247 = p;
        float2 _1249 = _1247.xy + ((way * (s - 0.5)) * 1.2999999523162841796875);
        p.x = _1249.x;
        p.y = _1249.y;
        size *= (smoothstep(0.0, 0.25, s) * smoothstep(1.0, 0.75, s));
    }
    float2 _1265;
    if (run > 0.0)
    {
        float2 param_1 = (p.xy - ((way * t) * run)) * 1.89999997615814208984375;
        float param_2 = t * 1.2999999523162841796875;
        _1265 = waves(param_1, param_2) * 1.25;
    }
    else
    {
        float2 param_3 = p.xy;
        float param_4 = t;
        _1265 = waves(param_3, param_4);
    }
    float2 slope = _1265;
    float3 normal = fast::normalize(float3(-slope, 1.0));
    float2 param_5 = float2(-0.611999988555908203125);
    float3 view = float3(turned(param_5, _187), 0.5);
    float3 ray = reflect(-view, normal);
    float2 param_6 = float2(0.611999988555908203125);
    float3 still = float3(turned(param_6, _187), 0.5);
    float2 param_7 = (ray - still).xy;
    float2 moved = unturned(param_7, _187);
    float2 swerve = float2(dot(moved, float2(0.707099974155426025390625, -0.707099974155426025390625)), dot(moved, float2(0.707099974155426025390625)));
    float2 param_8 = in.color.xy;
    float2 off_moon = unturned(param_8, _187);
    float2 from_moon = float2(off_moon.x - off_moon.y, (off_moon.x + off_moon.y) * 0.5) * 0.707099974155426025390625;
    float2 param_9 = from_moon + (swerve * float2(0.25, 0.4000000059604644775390625));
    float disc = moon_face(param_9);
    float below = (-from_moon.y) - 1.25;
    float spark = ((smoothstep(1.0, 0.5, abs(from_moon.x + (swerve.x * 1.5)) / fast::max(1.0 - (0.25 * below), 0.20000000298023223876953125)) * smoothstep(0.0, 0.20000000298023223876953125, below)) * smoothstep(2.400000095367431640625, 0.800000011920928955078125, below)) * smoothstep(-0.119999997317790985107421875, 0.039999999105930328369140625, swerve.y);
    float2 param_10 = p.xy + (swerve * 0.699999988079071044921875);
    float tree = mirrored(param_10, u_moon, u_moonSmplr);
    float moon = fast::max(disc, spark) * in.color.z;
    if (moon > 0.0)
    {
        float3 param_11 = p;
        moon *= ((moon_seen(param_11, u_moon, u_moonSmplr) * (1.0 - tree)) * fast::min(0.4000000059604644775390625 + _187.u_mood.y, 1.0));
    }
    float lamp = 0.0;
    float3 to = _187.u_light.xyz - p;
    float far = length(to);
    float reach = fast::max(1.0 - (far / fast::max(_187.u_light.w, 0.001000000047497451305389404296875)), 0.0);
    if (reach > 0.0)
    {
        float3 toward = to / float3(far);
        float toward_it = fast::max(dot(reflect(-view, fast::normalize(float3((-slope) * 1.60000002384185791015625, 1.0))), toward), 0.0);
        float3 param_12 = -toward;
        float param_13 = far;
        lamp = ((((powr(toward_it, 90.0) + (0.2199999988079071044921875 * powr(toward_it, 8.0))) + ((0.699999988079071044921875 * reach) * reach)) * fast::min(reach * 2.0, 1.0)) * lamp_seen(param_12, param_13, u_lantern, u_lanternSmplr)) * fast::min(in.color.z * 2.0, 1.0);
    }
    float slant = 1.0 - fast::max(dot(normal, view), 0.0);
    float3 sky = (((((float3(0.12999999523162841796875, 0.25, 0.4099999964237213134765625) * (0.4000000059604644775390625 + (0.60000002384185791015625 * _187.u_mood.y))) * (0.25 + ((2.599999904632568359375 * slant) * slant))) * (1.0 - (0.85000002384185791015625 * tree))) * fast::min(in.color.z * 2.0, 1.0)) * ((run > 0.0) ? 1.35000002384185791015625 : 1.0)) * _187.u_sky.xyz;
    float3 glint = ((float3(0.5, 0.62000000476837158203125, 0.7799999713897705078125) * _187.u_sky.xyz) * moon) + (((float3(1.0, 0.62000000476837158203125, 0.2700000107288360595703125) * _187.u_lamp.xyz) * fast::min(lamp, 1.0)) * (1.0 - (0.800000011920928955078125 * disc)));
    out.v_color = (sky * (1.0 - fast::min(moon + lamp, 1.0))) + glint;
    float3 param_14 = p + float3(0.0, 0.0, 0.300000011920928955078125);
    out.v_color += (probes(param_14, _187, u_probes, u_probesSmplr).xyz * 0.1500000059604644775390625);
    float3 param_15 = out.v_color;
    float3 param_16 = p;
    float3 param_17 = p;
    float3 param_18 = mist(param_15, param_16, _187, u_moon, u_moonSmplr);
    float param_19 = iso(param_17, _187).z;
    float param_20 = 0.819999992847442626953125;
    float3 _1599 = grade(param_18, param_19, param_20, _187);
    out.v_color = _1599;
    out.v_glow = smoothstep(0.300000011920928955078125, 0.89999997615814208984375, fast::max(moon * 0.60000002384185791015625, lamp)) * 0.14000000059604644775390625;
    size *= (0.819999992847442626953125 + (0.3400000035762786865234375 * fast::min(moon + lamp, 1.0)));
    float3 lean = fast::normalize(float3((-slope) * 4.5, 1.0));
    float spin = (-0.785399973392486572265625) + (0.800000011920928955078125 * sin((t * (0.25 + (0.5 * own))) + (own * 40.0)));
    float2 param_21 = float2(cos(spin), sin(spin));
    float3 side = float3(turned(param_21, _187), 0.0);
    float3 u = fast::normalize(side - (lean * dot(side, lean)));
    float3 v = cross(lean, u);
    float2 param_22 = u.xy;
    float2 us = unturned(param_22, _187);
    float2 param_23 = v.xy;
    float2 vs = unturned(param_23, _187);
    float2 across = float2(dot(us, float2(0.707099974155426025390625, -0.707099974155426025390625)), (dot(us, float2(0.707099974155426025390625)) * 0.5) + (u.z * 0.865999996662139892578125));
    float2 up = float2(dot(vs, float2(0.707099974155426025390625, -0.707099974155426025390625)), (dot(vs, float2(0.707099974155426025390625)) * 0.5) + (v.z * 0.865999996662139892578125));
    up.y = sqrt((up.y * up.y) + 0.0500000007450580596923828125);
    size *= (1.0 - _187.u_turn.z);
    float3 param_24 = p;
    float3 at = iso(param_24, _187);
    float3 _1737 = at;
    float2 _1739 = _1737.xy + ((((across * shape.x) + ((up * (shape.y - (size * 0.5))) * (size / in.style.y))) * _187.u_player.w) * (size / in.style.y));
    at.x = _1739.x;
    at.y = _1739.y;
    at.z -= 0.007000000216066837310791015625;
    float3 param_25 = at;
    out.gl_Position = to_clip(param_25, _187);
    out.gl_Position.z = (out.gl_Position.z + out.gl_Position.w) * 0.5;       // Adjust clip-space for Metal
    out.gl_Position.y = -(out.gl_Position.y);    // Invert Y-axis for Metal
    return out;
}

//@ floating.frag d7f2d365fae651bf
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

//@ ui.vert 762b0b22b69850c4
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

//@ ui.frag 33857748b5bc0223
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

