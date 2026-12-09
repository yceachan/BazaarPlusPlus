#pragma once

static constexpr char kReplayNv12Shader[] = R"HLSL(
Texture2D<float4> source : register(t0);
SamplerState linearSampler : register(s0);
RWByteAddressBuffer nv12 : register(u0);

cbuffer Capture : register(b0)
{
    uint2 outputSize;
    uint2 offset;
    uint2 scaledSize;
    uint2 padding;
};

float3 ReadRgb(uint2 pixel)
{
    if (any(pixel < offset) || any(pixel >= offset + scaledSize))
        return 0;
    return source.SampleLevel(linearSampler, (float2(pixel - offset) + 0.5) / scaledSize, 0).rgb;
}

float Luma(float3 rgb)
{
    return dot(rgb, float3(0.2126, 0.7152, 0.0722));
}

uint Y(float3 rgb)
{
    return (uint)round(16 + 219 * Luma(rgb));
}

uint UV(float3 rgb)
{
    float y = Luma(rgb);
    uint u = (uint)round(128 + 224 * (rgb.b - y) / 1.8556);
    uint v = (uint)round(128 + 224 * (rgb.r - y) / 1.5748);
    return u | (v << 8);
}

uint Ys(float3 a, float3 b, float3 c, float3 d)
{
    return Y(a) | (Y(b) << 8) | (Y(c) << 16) | (Y(d) << 24);
}

[numthreads(16, 8, 1)]
void Convert(uint3 dispatchId : SV_DispatchThreadID)
{
    uint2 p = dispatchId.xy * uint2(4, 2);
    if (any(p >= outputSize))
        return;

    float3 a = ReadRgb(p);
    float3 b = ReadRgb(p + uint2(1, 0));
    float3 c = ReadRgb(p + uint2(2, 0));
    float3 d = ReadRgb(p + uint2(3, 0));
    float3 e = ReadRgb(p + uint2(0, 1));
    float3 f = ReadRgb(p + uint2(1, 1));
    float3 g = ReadRgb(p + uint2(2, 1));
    float3 h = ReadRgb(p + uint2(3, 1));

    uint yOffset = p.y * outputSize.x + p.x;
    nv12.Store(yOffset, Ys(a, b, c, d));
    nv12.Store(yOffset + outputSize.x, Ys(e, f, g, h));
    uint uvOffset = (outputSize.y + p.y / 2) * outputSize.x + p.x;
    nv12.Store(uvOffset, UV((a + b + e + f) * 0.25) | (UV((c + d + g + h) * 0.25) << 16));
}
)HLSL";
