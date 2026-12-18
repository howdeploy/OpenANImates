// Build from a Visual Studio developer shell: cl /EHsc /std:c++17 test-crop.cpp
#include <algorithm>
#include <cassert>
#include <cmath>
#include <cstdio>
#include <random>
using namespace std;
using u = unsigned;
struct Draw {
  float params[12];
};
struct Frame {
  u w, h, nd;
  float data[48][4];
  Draw *draws;
};
#include "crop.h"
int main() {
  mt19937 gen(731);
  auto rnd = [&](float lo, float hi) {
    return uniform_real_distribution<float>(lo, hi)(gen);
  };
  Crop box;
  int samples = 0, shadows = 0;
  for (int k = 0; k < 2000; k++) {
    Frame f{};
    f.w = k % 3 ? 4920 : 1920;
    f.h = k % 3 ? 2160 : 1080;
    auto &c = f.data;
    c[4][0] = float(f.w) / f.h;
    c[4][1] = 1;
    c[7][0] = float(f.w);
    c[7][1] = float(f.h);
    float x = rnd(-2, 2), y = rnd(-1, 1), w = rnd(.01, 1.8), h = rnd(.01, 1.4);
    c[47][0] = x - w;
    c[47][1] = y - h;
    c[47][2] = x + w;
    c[47][3] = y + h;
    float angle = rnd(-3.14f, 3.14f), v = rnd(.001f, 1.57f);
    c[28][0] = cos(angle) / w;
    c[30][0] = sin(angle) / w;
    c[29][1] = 1 / h;
    c[28][2] = -sin(angle);
    c[30][2] = cos(angle);
    for (int j = 0; j < 3; j++)
      c[31][j] = -x * c[28][j] - y * c[29][j];
    c[41][1] = 1;
    c[41][2] = .5f / w;
    c[41][3] = .5f / h;
    c[42][1] = sin(v);
    c[42][2] = -cos(v);
    c[42][3] = rnd(-1, 2);
    c[43][1] = cos(v);
    c[43][2] = sin(v);
    c[43][3] = rnd(-1, 1);
    c[44][1] = k % 5 ? 1.f : 0.f;
    box.fit(f, false);
    assert(box.x + box.w <= f.w && box.y + box.h <= f.h);
    for (int i = 0; i < 1200; i++) {
      u px = gen() % f.w, py = gen() % f.h;
      double a = ((px + .5) * 2 / f.w - 1) * c[4][0],
             b = 1 - (py + .5) * 2 / f.h;
      bool visible = abs(a - x) <= w && abs(b - y) <= h;
      if (c[44][1])
        for (int j = 42; j <= 43; j++) {
          auto p = c[j], other = c[85 - j];
          double z = (p[3] - p[1] * b) / p[2];
          if ((other[1] * b + other[2] * z - other[3]) * (j == 42 ? 1 : -1) < 0)
            continue;
          auto d = [&](int n) {
            return c[28][n] * a + c[29][n] * b + c[30][n] * z + c[31][n];
          };
          if (abs(d(0)) <= 1 + .17 * c[41][2] &&
              abs(d(1)) <= 1 + .17 * c[41][3] && d(2) > -1) {
            shadows++;
            visible = true;
          }
        }
      if (visible) {
        samples++;
        assert(px - box.x < box.w && py - box.y < box.h);
      }
    }
  }
  printf("2000 cases, %d visible points, %d shadow points covered\n", samples,
         shadows);
}
