#pragma once
// Orthographic camera. All positions are in the same space as the posed
// vertices. Do not assume a humanoid height, root, idle pose or facing.
struct Crop {
  u x = 0, y = 0, w = 0, h = 0, desktopW = 0, desktopH = 0, age = 0;
  struct Pt {
    double x, y;
  };
  static u extent(u need, u old, u limit, bool shrink) {
    u rounded = min(limit, (need + 159u) & ~127u);
    return old >= need && old <= limit && (!shrink || old <= rounded + 256)
               ? old
               : rounded;
  }
  void fit(const Frame &f, bool disabled) {
    const auto &c = f.data;
    const bool reset = f.w != desktopW || f.h != desktopH;
    desktopW = f.w;
    desktopH = f.h;
    auto full = [&]() {
      x = y = age = 0;
      w = f.w;
      h = f.h;
    };
    double l = c[47][0], b = c[47][1], r = c[47][2], t = c[47][3];
    if (disabled || c[7][2] > 0 ||
        !(l < r && b < t && c[4][0] > 0 && c[4][1] > 0))
      return full();
    double cx = c[5][0], cy = c[5][1], sx = c[4][0], sy = c[4][1];
    // Clip the visible rectangle on each receiver against the light frustum
    // and the OTHER receiver. Avoid dividing by the light's grazing angle.
    // 0.085 m covers the widest PCSS filter in thrownShadow().
    if (c[44][1] > 0)
      for (int plane = 42; plane <= 43; ++plane) {
        auto p = c[plane], other = c[85 - plane];
        if (plane == 42 ? p[2] >= -1.e-4 : p[2] <= 1.e-4)
          continue;
        Pt a[20] = {{cx - sx, cy - sy},
                    {cx + sx, cy - sy},
                    {cx + sx, cy + sy},
                    {cx - sx, cy + sy}},
           out[20];
        int n = 4;
        auto z = [&](Pt v) { return (p[3] - p[0] * v.x - p[1] * v.y) / p[2]; };
        auto clip = [&](auto distance) {
          int count = 0;
          for (int i = 0; i < n; ++i) {
            Pt v = a[i], u0 = a[(i + 1) % n];
            double from = distance(v) + 1e-5, to = distance(u0) + 1e-5;
            if (from >= 0)
              out[count++] = v;
            if ((from >= 0) != (to >= 0)) {
              double k = from / (from - to);
              out[count++] = {v.x + k * (u0.x - v.x), v.y + k * (u0.y - v.y)};
            }
          }
          n = count;
          copy_n(out, n, a);
        };
        clip([&](Pt v) {
          return (plane == 42 ? 1. : -1.) *
                 (other[0] * v.x + other[1] * v.y + other[2] * z(v) - other[3]);
        });
        for (int axis = 0; axis < 3; ++axis) {
          auto light = [&](Pt v) {
            return c[28][axis] * v.x + c[29][axis] * v.y + c[30][axis] * z(v) +
                   c[31][axis];
          };
          double margin =
              axis == 2 ? 1. : 1. + .17 * c[41][1] * c[41][2 + axis];
          clip([&](Pt v) { return margin + light(v); });
          // Receivers beyond the far plane still receive shadow.
          if (axis != 2)
            clip([&](Pt v) { return margin - light(v); });
        }
        for (int i = 0; i < n; ++i) {
          l = min(l, a[i].x);
          r = max(r, a[i].x);
          b = min(b, a[i].y);
          t = max(t, a[i].y);
        }
      }
    double outline = 0;
    for (u i = 0; i < f.nd; i++)
      outline = max(outline, double(f.draws[i].params[3]));
    // Bloom is composited only where source alpha is nonzero. Keep the
    // blur support and outline away from the clamped texture border.
    double blur = c[39][2] > 0 ? c[39][3] : 0;
    double pad =
        16 + 4 * (blur * 2 + blur * (blur - 1) * .5 + blur) +
        outline * max(f.w / max(1.f, c[7][0]), f.h / max(1.f, c[7][1]));
    double left = (.5 + .5 * (l - cx) / sx) * f.w - pad,
           right = (.5 + .5 * (r - cx) / sx) * f.w + pad;
    double top = (.5 - .5 * (t - cy) / sy) * f.h - pad,
           bottom = (.5 - .5 * (b - cy) / sy) * f.h + pad;
    if (!isfinite(left + right + top + bottom))
      return full();
    auto edge = [](double v, u limit) {
      return u(clamp(v, 0., double(limit)));
    };
    u x0 = edge(floor(left), f.w) & ~3u, x1 = edge(ceil(right), f.w);
    u y0 = edge(floor(top), f.h) & ~3u, y1 = edge(ceil(bottom), f.h);
    // Keep resources stable through breathing, drag, and clipping at a screen
    // edge.
    if (w <= x1 - x0 + 384 && h <= y1 - y0 + 384)
      age = 0;
    bool shrink = reset || age >= 360;
    u nextW = extent(x1 - x0, reset ? 0 : w, f.w, shrink);
    u nextH = extent(y1 - y0, reset ? 0 : h, f.h, shrink);
    age = nextW != w || nextH != h || shrink ? 0 : age + 1;
    w = nextW;
    h = nextH;
    auto origin = [](u lo, u hi, u span, u limit) {
      u start = lo >= (span - (hi - lo)) / 2 ? lo - (span - (hi - lo)) / 2 : 0;
      return min(limit - span, max((hi > span ? hi - span : 0), start & ~3u));
    };
    x = origin(x0, x1, w, f.w);
    y = origin(y0, y1, h, f.h);
  }
};
