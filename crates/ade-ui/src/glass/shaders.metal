#include <metal_stdlib>
using namespace metal;

struct Taps {
  uint count;
  uint turn;
  uint2 shown;
};

kernel void across(texture2d<float, access::read> src [[texture(0)]],
                   texture2d<float, access::write> dst [[texture(1)]],
                   constant Taps &taps [[buffer(0)]],
                   constant int *first [[buffer(1)]],
                   constant float *weights [[buffer(2)]],
                   uint2 at [[thread_position_in_grid]]) {
  int last = int(src.get_width()) - 1;
  float4 sum = 0.0;
  for (uint tap = 0; tap < taps.count; tap++) {
    int x = clamp(first[at.x] + int(tap), 0, last);
    sum += src.read(uint2(x, at.y)) * weights[at.x * taps.count + tap];
  }
  dst.write(sum, at);
}

static uint2 upright(uint2 at, constant Taps &taps) {
  uint2 end = taps.shown - 1;
  switch (taps.turn) {
    case 1: return uint2(end.x - at.y, at.x);
    case 2: return end - at;
    case 3: return uint2(at.y, end.y - at.x);
    default: return at;
  }
}

static float luma(float3 c) { return dot(c, float3(0.299, 0.587, 0.114)); }

static float2 chroma(float3 c, float y) {
  return float2((c.b - y) / 1.772, (c.r - y) / 1.402) + 0.5;
}

kernel void down(texture2d<float, access::read> src [[texture(0)]],
                 texture2d<float, access::write> bright [[texture(1)]],
                 texture2d<float, access::write> tint [[texture(2)]],
                 constant Taps &taps [[buffer(0)]],
                 constant int *first [[buffer(1)]],
                 constant float *weights [[buffer(2)]],
                 uint2 at [[thread_position_in_grid]]) {
  int last = int(src.get_height()) - 1;
  float4 sum = 0.0;
  for (uint tap = 0; tap < taps.count; tap++) {
    int y = clamp(first[at.y] + int(tap), 0, last);
    sum += src.read(uint2(at.x, y)) * weights[at.y * taps.count + tap];
  }
  float3 color = saturate(sum.rgb);
  float y = luma(color);
  uint2 to = upright(at, taps);
  bright.write(y, to * 2);
  bright.write(y, to * 2 + uint2(1, 0));
  bright.write(y, to * 2 + uint2(0, 1));
  bright.write(y, to * 2 + uint2(1, 1));
  tint.write(float4(chroma(color, y), 0.0, 0.0), to);
}
