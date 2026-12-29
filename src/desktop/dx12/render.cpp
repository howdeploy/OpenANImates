#define NOMINMAX
#include <algorithm>
#include <cassert>
#include <chrono>
#include <climits>
#include <cstdint>
#include <cstdio>
#include <d3d12.h>
#include <d3dcompiler.h>
#include <dcomp.h>
#include <dxgi1_6.h>
#include <string>
#include <thread>
#include <vector>
#include <windows.h>
#include <wrl/client.h>
using namespace std;
using Microsoft::WRL::ComPtr;
using u = unsigned;
using b = unsigned char;
using Clock = chrono::steady_clock;

#include "avatar.inc"
#include <cmath>
#include <cstdarg>
#include <map>
#include <memory>
#include <stdexcept>
void note(const char *fmt, ...) {
  FILE *log = fopen("dx12.log", "a");
  if (!log)
    return;
  va_list args;
  va_start(args, fmt);
  vfprintf(log, fmt, args);
  va_end(args);
  fputs("\n", log);
  fclose(log);
}
#define ok(expr)                                                               \
  do {                                                                         \
    HRESULT hr_ = (expr);                                                      \
    if (FAILED(hr_)) {                                                         \
      note("HRESULT %08x at %d", hr_, __LINE__);                               \
      throw runtime_error(#expr);                                              \
    }                                                                          \
  } while (0)
#define check(expr)                                                            \
  do {                                                                         \
    if (!(expr))                                                               \
      throw runtime_error(#expr);                                              \
  } while (0)
struct Image {
  const b *pixels;
  u width, height, sampler;
};
struct Draw {
  u first, count, image, two;
  float params[12];
};
struct Frame {
  const float *vertices;
  const u *indices;
  const Draw *draws;
  const float *fixed;
  const float *dynamic;
  u nv, ni, ns, nd, nfixed, ndynamic, w, h;
  float data[48][4];
  const float *materials;
  const Image *masks;
  u count;
};
static_assert(sizeof(Image) == 24 && sizeof(Frame) == 864 &&
              sizeof(Draw) == 64 && offsetof(Frame, data) == 72);

struct GuiVertex {
  float xy[2], uv[2];
  u rgba;
};
struct GuiBatch {
  UINT64 tex;
  LONG rect[4];
  u first, count;
};
static_assert(sizeof(GuiVertex) == 20 && sizeof(GuiBatch) == 32);

using Res = ComPtr<ID3D12Resource>;
#include "crop.h"
#include "sampler_layout.h"
struct DX {
  const bool uiOnly;
  static bool handoffEnabled() {
    const char *value = getenv("ANI_ATOMIC_HANDOFF");
    return !value || strcmp(value,"0") != 0;
  }
  const bool atomicHandoff = !uiOnly && handoffEnabled();
  Crop crop;
  vector<bool> hairSeam;
  static bool crossesHairSeam(const Image &im) {
    // Legacy hair card: UV U runs from .7399653 to 1.7399653, crossing
    // the opaque edge of the previous tile. Identify its alpha atlas only.
    if (im.width != 512 || im.height != 1024 || im.sampler % 3 != 1)
      return false;
    UINT64 signature = 14695981039346656037ULL;
    for (u i = 0; i < im.width * im.height; i++)
      signature = (signature ^ im.pixels[i * 4 + 3]) * 1099511628211ULL;
    return signature == 0x4038b1b636fb20faULL;
  }
  ComPtr<ID3D12PipelineState> variants[3][6];
  u ms = 4, allocated = 0, percent = 150;
  double actual = 0;
  bool fullScene = getenv("ANI_FULL_SCENE") != nullptr;
  ComPtr<ID3D12Device> d;
  ComPtr<ID3D12CommandQueue> q;
  ComPtr<ID3D12CommandAllocator> a;
  ComPtr<ID3D12GraphicsCommandList> cmd;
  ComPtr<ID3D12Fence> f;
  UINT64 value = 0;
  HANDLE event = CreateEvent(0, 0, 0, 0);
  ComPtr<ID3D12RootSignature> root;
  ComPtr<ID3D12PipelineState> ps[10], cs, post[2];
  ComPtr<ID3D12DescriptorHeap> rtv, dsv, srv;
  std::vector<ComPtr<ID3D12DescriptorHeap>> samplerPages;
  ani::SamplerLayout samplerLayout;
  Res scene, resolved, camera, bloom[2];
  vector<Res> damage;
  vector<vector<b>> lastMask;
  u rw = 0, rh = 0, bw = 0, bh = 0, samplerStep = 0;
  static constexpr auto hdr = DXGI_FORMAT_R16G16B16A16_FLOAT;
  static constexpr auto read = D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE;
  static constexpr auto target = D3D12_RESOURCE_STATE_RENDER_TARGET;
  auto dest(u i) {
    auto h = rtv->GetCPUDescriptorHandleForHeapStart();
    h.ptr +=
        i * d->GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_RTV);
    return h;
  }
  auto zbuf(u i) {
    auto h = dsv->GetCPUDescriptorHandleForHeapStart();
    h.ptr +=
        i * d->GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_DSV);
    return h;
  }
  auto cpu(u i) {
    auto h = srv->GetCPUDescriptorHandleForHeapStart();
    h.ptr += i * step;
    return h;
  }
  auto gpu(u i) {
    auto h = srv->GetGPUDescriptorHandleForHeapStart();
    h.ptr += i * step;
    return h;
  }
  auto extra(u i) { return gpu(u(textures.size()) + i); }

  Res shadow, color, depth, geo, staging, rig, output;
  vector<Res> textures;
  u W = 0, H = 0, step = 0, frames = 0;
  bool validated = false, failed = false;

  struct UiTex {
    Res data;
    u slot;
  };
  map<UINT64, UiTex> atlas;
  ComPtr<ID3D12DescriptorHeap> guiHeap;
  ComPtr<ID3D12PipelineState> guiPipeline;
  struct Surface {
    ComPtr<IDXGISwapChain3> swap;
    ComPtr<IDCompositionDesktopDevice> composition;
    ComPtr<IDCompositionTarget> targetWindow;
    ComPtr<IDCompositionVisual2> visual;
    Res back[2];
    HWND window = nullptr;
    u clientW = 0, clientH = 0;
    LONG offsetX = 0, offsetY = 0;
    bool compensated = false;
  };
  map<HWND, Surface> surfaces;
  Res uiStream;
  u presents = 0;
  u lastLayout = 0, lastVo = 0, lastIo = 0;
  // Test only. Alternate render and swap-chain size without changing the OS
  // display mode.
  bool resizeProbe = getenv("ANI_RESIZE_PROBE") != nullptr;
  bool fullUpload = getenv("ANI_FORCE_FULL_UPLOAD") != nullptr;
  ComPtr<ID3D12QueryHeap> times;
  Res counters;
  UINT64 freq = 0;
  double elapsed[5] = {};
  u samples = 0;
  bool stamped = false;
  void stamp(u i) {
    if (times)
      cmd->EndQuery(times.Get(), D3D12_QUERY_TYPE_TIMESTAMP, i);
  }
  void collect() {
    if (!stamped)
      return;
    UINT64 *v;
    ok(counters->Map(0, nullptr, (void **)&v));
    for (u i = 0; i < 5; i++)
      elapsed[i] += double(v[i + 1] - v[i]) * 1e6 / freq;
    counters->Unmap(0, nullptr);
    stamped = false;
    if (++samples == 120) {
      note("GPU us upload+deform %.1f depth %.1f scene %.1f bloom %.1f "
           "composite %.1f",
           elapsed[0] / 120, elapsed[1] / 120, elapsed[2] / 120,
           elapsed[3] / 120, elapsed[4] / 120);
      samples = 0;
      for (auto &v : elapsed)
        v = 0;
    }
  }
  bool recordingScene = false;
  bool serial = getenv("ANI_DX_SERIAL") != nullptr;
  UINT64 pending = 0;
  void retire() {
    if (!pending)
      return;
    if (f->GetCompletedValue() < pending) {
      ok(f->SetEventOnCompletion(pending, event));
      check(WaitForSingleObject(event, 8000) == WAIT_OBJECT_0);
    }
    pending = 0;
    ok(d->GetDeviceRemovedReason());
  }
  void finishScene() {
    if (recordingScene) {
      submit();
      sync();
      recordingScene = false;
    }
  }
  void uiImage(UINT64 id, const b *pixels, u width, u height) {
    retire();
    finishScene();
    u slot = 1;
    if (atlas.count(id))
      slot = atlas[id].slot;
    else {
      vector<bool> slots(2048);
      for (auto &entry : atlas)
        slots[entry.second.slot] = true;
      while (slot < slots.size() && slots[slot])
        ++slot;
      check(slot < slots.size());
    }
    auto tex = uploadTexture({pixels, width, height, 0}, 4);
    auto h = guiHeap->GetCPUDescriptorHandleForHeapStart();
    h.ptr += slot * step;
    d->CreateShaderResourceView(tex.Get(), nullptr, h);
    atlas[id] = {tex, slot};
  }
  void releaseSurface(HWND hwnd) {
    auto it = surfaces.find(hwnd);
    if (it != surfaces.end()) {
      retire();
      surfaces.erase(it);
    }
  }
  void attach(HWND hwnd, u w, u h, Surface &surface) {
    auto &[swap, composition, targetWindow, visual, back, window, clientW,
           clientH, ox, oy, compensated] = surface;
    if (window == hwnd && clientW == w && clientH == h)
      return;
    sync();
    if (window != hwnd) {
      targetWindow.Reset();
      visual.Reset();
      composition.Reset();
      swap.Reset();
      window = nullptr;
      ComPtr<IDXGIFactory4> factory;
      ok(CreateDXGIFactory1(IID_PPV_ARGS(&factory)));
      DXGI_SWAP_CHAIN_DESC1 desc{};
      desc.Width = w;
      desc.Height = h;
      desc.Format = DXGI_FORMAT_R8G8B8A8_UNORM;
      desc.SampleDesc.Count = 1;
      desc.BufferUsage = DXGI_USAGE_RENDER_TARGET_OUTPUT;
      desc.BufferCount = 2;
      desc.SwapEffect = DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL;
      desc.Scaling = DXGI_SCALING_STRETCH;
      desc.AlphaMode = DXGI_ALPHA_MODE_PREMULTIPLIED;
      ComPtr<IDXGISwapChain1> chain;
      ok(factory->CreateSwapChainForComposition(q.Get(), &desc, nullptr,
                                                &chain));
      ok(chain.As(&swap));
      ok(DCompositionCreateDevice2(nullptr, IID_PPV_ARGS(&composition)));
      ok(composition->CreateTargetForHwnd(hwnd, TRUE, &targetWindow));
      ok(composition->CreateVisual(&visual));
      ok(visual->SetContent(swap.Get()));
      ok(targetWindow->SetRoot(visual.Get()));
      ok(composition->Commit());
      window = hwnd;
    } else {
      back[0].Reset();
      back[1].Reset();
      ok(swap->ResizeBuffers(2, w, h, DXGI_FORMAT_R8G8B8A8_UNORM, 0));
    }
    for (u k = 0; k < 2; k++) {
      back[k].Reset();
      ok(swap->GetBuffer(k, IID_PPV_ARGS(&back[k])));
      d->CreateRenderTargetView(back[k].Get(), nullptr, dest(4 + k));
    }
    clientW = w;
    clientH = h;
    note("DXGI DirectComposition %ux%u ex=%lx viewport=%s", w, h,
         GetWindowLongW(hwnd, GWL_EXSTYLE), uiOnly ? "ui" : "avatar");
  }

#include "surface_handoff.h"
  // 1 = fresh frame queued; 2 = old complete visual retained; 0 = failure.
  int present(HWND hwnd, u outerW, u outerH, const GuiVertex *v, u nv,
               const u *i, u ni, const GuiBatch *batches, u nb, b *readPixels) {
    u w = outerW, h = outerH;
    LONG x = 0, y = 0;
    // Limit oversized input HWNDs to the actual desktop render rectangle.
    // Leave the HWND itself stationary and preserve client-space hit testing.
    if (!getenv("ANI_DIRECT_FULL")) {
      for (u k = 0; k < nb; k++)
        if (batches[k].tex == UINT64_MAX) {
          const auto &batch = batches[k];
          if (batch.count < 3)
            break;
          auto lo = v[i[batch.first]], hi = v[i[batch.first + 2]];
          if (lo.xy[0] >= 0 && lo.xy[1] >= 0 && hi.xy[0] <= outerW &&
              hi.xy[1] <= outerH && hi.xy[0] - lo.xy[0] == crop.desktopW &&
              hi.xy[1] - lo.xy[1] == crop.desktopH &&
              crop.desktopW == GetSystemMetrics(SM_CXVIRTUALSCREEN) &&
              crop.desktopH == GetSystemMetrics(SM_CYVIRTUALSCREEN)) {
            w = crop.desktopW;
            h = crop.desktopH;
            x = LONG(lo.xy[0]);
            y = LONG(lo.xy[1]);
          }
          break;
        }
    }
    retire();
    for (auto it = surfaces.begin(); it != surfaces.end();)
      if (!IsWindow(it->first))
        it = surfaces.erase(it);
      else
        ++it;
    const bool probe =
        resizeProbe && nb == 1 && batches[0].tex == UINT64_MAX && !readPixels;
    if (probe) {
      w = W;
      h = H;
    }
    auto &surface = surfaces[hwnd];
    auto &[swap, composition, targetWindow, visual, back, window, clientW,
           clientH, offsetX, offsetY, compensated] = surface;
    bool changed = hwnd != window;
    const bool replacing = atomicHandoff && !changed && !probe &&
        (w != clientW || h != clientH || (compensated && (x != offsetX || y != offsetY)));
    const bool detached = replacing && handoffBudget(w,h,surface);
    PendingSurface next;
    if (detached) {
      // Old back buffers and old visual deliberately remain attached.
      if (!prepareChain(w,h,next)) {
        finishScene();
        return 2;
      }
    } else {
      if (replacing)
        note("epoch-atomic budget fallback %ux%u -> %ux%u",clientW,clientH,w,h);
      attach(hwnd,w,h,surface);
    }
    if (!detached && (changed || x != offsetX || y != offsetY)) {
      ok(visual->SetOffsetX(float(x)));
      ok(visual->SetOffsetY(float(y)));
      ok(composition->Commit());
      offsetX = x;
      offsetY = y;
    }
    // Append egui to the scene list unless an intervening upload flushed it.
    if (!recordingScene)
      begin();
    recordingScene = false;
    auto &renderSwap = detached ? next.swap : swap;
    u index = renderSwap->GetCurrentBackBufferIndex();
    auto &bb = detached ? next.back[index] : back[index];
    transition(bb, D3D12_RESOURCE_STATE_PRESENT, target);
    auto r = dest(4 + index);
    d->CreateRenderTargetView(bb.Get(), nullptr, r);
    float clear[4] = {};
    cmd->ClearRenderTargetView(r, clear, 0, nullptr);
    cmd->OMSetRenderTargets(1, &r, 0, nullptr);
    D3D12_VIEWPORT viewport{0, 0, float(w), float(h), 0, 1};
    cmd->RSSetViewports(1, &viewport);
    if (nv && ni) {
      const u vertexBytes = nv * sizeof(GuiVertex),
              bytes = vertexBytes + ni * 4;
      if (!uiStream || uiStream->GetDesc().Width < bytes)
        uiStream = buf(bytes + 65536, D3D12_HEAP_TYPE_UPLOAD,
                       D3D12_RESOURCE_STATE_GENERIC_READ);
      void *dst;
      ok(uiStream->Map(0, nullptr, &dst));
      memcpy(dst, v, vertexBytes);
      // Keep input HWND, swap chain and all other egui batches in desktop
      // coordinates.
      if (crop.w != crop.desktopW || crop.h != crop.desktopH)
        for (u k = 0; k < nb; ++k) {
          if (batches[k].tex != UINT64_MAX)
            continue;
          for (u j = 0; j < batches[k].count; j++) {
            u id = i[batches[k].first + j];
            auto quad = v[id];
            quad.xy[0] += float(crop.x) - quad.uv[0] * (crop.desktopW - crop.w);
            quad.xy[1] += float(crop.y) - quad.uv[1] * (crop.desktopH - crop.h);
            static_cast<GuiVertex *>(dst)[id] = quad;
          }
        }
      memcpy((b *)dst + vertexBytes, i, ni * 4);
      uiStream->Unmap(0, nullptr);
      ID3D12DescriptorHeap *heaps[] = {guiHeap.Get()};
      cmd->SetDescriptorHeaps(1, heaps);
      cmd->SetGraphicsRootSignature(root.Get());
      cmd->SetPipelineState(guiPipeline.Get());
      D3D12_VERTEX_BUFFER_VIEW vb{uiStream->GetGPUVirtualAddress(), vertexBytes,
                                  sizeof(GuiVertex)};
      D3D12_INDEX_BUFFER_VIEW ib{vb.BufferLocation + vertexBytes, ni * 4,
                                 DXGI_FORMAT_R32_UINT};
      cmd->IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
      cmd->IASetVertexBuffers(0, 1, &vb);
      cmd->IASetIndexBuffer(&ib);
      float size[] = {float(w), float(h), float(x), float(y)};
      if (probe) {
        const auto lo = v[i[batches[0].first]], hi = v[i[batches[0].first + 2]];
        size[0] = hi.xy[0] - lo.xy[0];
        size[1] = hi.xy[1] - lo.xy[1];
        size[2] = lo.xy[0];
        size[3] = lo.xy[1];
      }
      cmd->SetGraphicsRoot32BitConstants(7, 4, size, 0);
      for (u k = 0; k < nb; k++) {
        const auto &batch = batches[k];
        u slot = 0;
        if (batch.tex != UINT64_MAX) {
          auto it = atlas.find(batch.tex);
          if (it == atlas.end())
            continue;
          slot = it->second.slot;
        }
        auto handle = guiHeap->GetGPUDescriptorHandleForHeapStart();
        handle.ptr += step * slot;
        D3D12_RECT clip{max(0L, batch.rect[0] - x), max(0L, batch.rect[1] - y),
                        min(LONG(w), batch.rect[2] - x),
                        min(LONG(h), batch.rect[3] - y)};
        if (probe)
          clip = {0, 0, LONG(w), LONG(h)};
        if (clip.left >= clip.right || clip.top >= clip.bottom)
          continue;
        cmd->RSSetScissorRects(1, &clip);
        cmd->SetGraphicsRootDescriptorTable(11, handle);
        cmd->DrawIndexedInstanced(batch.count, 1, batch.first, 0, 0);
      }
    }
    Res readback;
    u pitch = (w * 4 + 255) & ~255u;
    if (readPixels || probe) {
      transition(bb, target, D3D12_RESOURCE_STATE_COPY_SOURCE);
      readback = buf(pitch * h, D3D12_HEAP_TYPE_READBACK,
                     D3D12_RESOURCE_STATE_COPY_DEST);
      D3D12_TEXTURE_COPY_LOCATION src{}, dst{};
      src.pResource = bb.Get();
      dst.pResource = readback.Get();
      dst.Type = D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT;
      dst.PlacedFootprint = {0, {DXGI_FORMAT_R8G8B8A8_UNORM, w, h, 1, pitch}};
      cmd->CopyTextureRegion(&dst, 0, 0, 0, &src, nullptr);
      transition(bb, D3D12_RESOURCE_STATE_COPY_SOURCE,
                 D3D12_RESOURCE_STATE_PRESENT);
    } else
      transition(bb, target, D3D12_RESOURCE_STATE_PRESENT);
    submit();
    const HRESULT presentResult = renderSwap->Present(0, 0);
    if (FAILED(presentResult) && !detached)
      ok(presentResult);
    // Overlap simulation with presentation. Retire before reusing allocator,
    // descriptors, geometry buffers or the font atlas.
    ok(q->Signal(f.Get(), ++value));
    pending = value;
    if (serial || readPixels || probe || detached)
      retire();
    if (detached) {
      if (FAILED(presentResult)) {
        note("epoch-atomic present failed HRESULT=%08x; old visual retained",presentResult);
        return 2;
      }
      if (!commitChain(hwnd,surface,next,w,h,x,y))
        return 2;
    }
    compensated=false;
    if (readPixels || probe) {
      void *m;
      ok(readback->Map(0, nullptr, &m));
      if (probe) {
        u opaque = 0, pink = 0, magenta = 0;
        for (u row = 0; row < h; row += 2) {
          auto pixel = (const b *)m + pitch * row;
          for (u col = 0; col < w; col += 2, pixel += 8) {
            if (pixel[3] < 220)
              continue;
            opaque++;
            if (pixel[0] > 180 && pixel[0] > pixel[1] + 35 &&
                pixel[2] > pixel[1] + 10)
              pink++;
            if (pixel[0] > 200 && pixel[2] > 200 && pixel[1] < 80)
              magenta++;
          }
        }
        note("probe frame=%u width=%u opaque=%u pink=%u magenta=%u", frames, w,
             opaque, pink, magenta);
      } else
        for (u row = 0; row < h; row++)
          memcpy(readPixels + (outerW * (row + y) + x) * 4,
                 (b *)m + pitch * row, w * 4);
      readback->Unmap(0, nullptr);
    }
    if (++presents % 180 == 1)
      note("DXGI present %u UI batches=%u atlas=%zu", presents, nb,
           atlas.size());
    return 1;
  }

  ~DX() {
    try {
      retire();
    } catch (...) {
      note("device lost at shutdown");
    }
    if (event)
      CloseHandle(event);
  }
  Res resource(D3D12_RESOURCE_DESC desc, D3D12_HEAP_TYPE type,
               D3D12_RESOURCE_STATES state,
               D3D12_HEAP_FLAGS flags = D3D12_HEAP_FLAG_NONE) {
    D3D12_HEAP_PROPERTIES heap{};
    heap.Type = type;
    heap.CreationNodeMask = heap.VisibleNodeMask = 1;
    Res r;
    ok(d->CreateCommittedResource(&heap, flags, &desc, state, nullptr,
                                  IID_PPV_ARGS(&r)));
    return r;
  }
  Res buf(u bytes, D3D12_HEAP_TYPE type, D3D12_RESOURCE_STATES state) {
    D3D12_RESOURCE_DESC desc{};
    desc.Dimension = D3D12_RESOURCE_DIMENSION_BUFFER;
    desc.Width = bytes;
    desc.Height = desc.DepthOrArraySize = desc.MipLevels =
        desc.SampleDesc.Count = 1;
    desc.Layout = D3D12_TEXTURE_LAYOUT_ROW_MAJOR;
    if (state == D3D12_RESOURCE_STATE_UNORDERED_ACCESS)
      desc.Flags = D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS;
    return resource(desc, type, state);
  }
  void transition(Res &r, D3D12_RESOURCE_STATES from,
                  D3D12_RESOURCE_STATES to) {
    D3D12_RESOURCE_BARRIER x{};
    x.Transition = {r.Get(), D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES, from, to};
    cmd->ResourceBarrier(1, &x);
  }
  void submit() {
    ok(cmd->Close());
    execute();
  }
  void execute() {
    ID3D12CommandList *ls[] = {cmd.Get()};
    q->ExecuteCommandLists(1, ls);
  }
  void begin() {
    ok(a->Reset());
    ok(cmd->Reset(a.Get(), nullptr));
  }
  void sync() {
    ok(q->Signal(f.Get(), ++value));
    ok(f->SetEventOnCompletion(value, event));
    check(WaitForSingleObject(event, 8000) == WAIT_OBJECT_0);
    ok(d->GetDeviceRemovedReason());
  }
  DX(u count, bool onlyUi = false) : uiOnly(onlyUi) {
    ComPtr<IDXGIFactory6> factory;
    ok(CreateDXGIFactory1(IID_PPV_ARGS(&factory)));
    ComPtr<IDXGIAdapter1> adapter;
    ok(factory->EnumAdapterByGpuPreference(
        0, DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE, IID_PPV_ARGS(&adapter)));
    DXGI_ADAPTER_DESC1 ad{};
    adapter->GetDesc1(&ad);
    note("DX12 %ls", ad.Description);
    check(!(ad.Flags & DXGI_ADAPTER_FLAG_SOFTWARE));
    ok(D3D12CreateDevice(adapter.Get(), D3D_FEATURE_LEVEL_11_0,
                         IID_PPV_ARGS(&d)));
    D3D12_COMMAND_QUEUE_DESC desc{};
    ok(d->CreateCommandQueue(&desc, IID_PPV_ARGS(&q)));
    ok(d->CreateFence(0, D3D12_FENCE_FLAG_NONE, IID_PPV_ARGS(&f)));
    ok(d->CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT,
                                 IID_PPV_ARGS(&a)));
    ok(d->CreateCommandList(0, D3D12_COMMAND_LIST_TYPE_DIRECT, a.Get(), 0,
                            IID_PPV_ARGS(&cmd)));
    auto heap = [&](D3D12_DESCRIPTOR_HEAP_TYPE type, auto &dst) {
      D3D12_DESCRIPTOR_HEAP_DESC h{
          type, type ? (type == D3D12_DESCRIPTOR_HEAP_TYPE_DSV ? 3u : 6u)
                     : count + 5};
      if (!type)
        h.Flags = D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE;
      ok(d->CreateDescriptorHeap(&h, IID_PPV_ARGS(&dst)));
    };
    heap(D3D12_DESCRIPTOR_HEAP_TYPE_RTV, rtv);
    heap(D3D12_DESCRIPTOR_HEAP_TYPE_DSV, dsv);
    heap(D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV, srv);

    step = d->GetDescriptorHandleIncrementSize(
        D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV);
    samplerStep =
        d->GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER);
    D3D12_DESCRIPTOR_RANGE dr{D3D12_DESCRIPTOR_RANGE_TYPE_SRV, 14, 4};
    D3D12_ROOT_PARAMETER rp[13]{};
    rp[0].ParameterType = D3D12_ROOT_PARAMETER_TYPE_CBV;
    for (u i = 1; i <= 3; i++) {
      rp[i].ParameterType = D3D12_ROOT_PARAMETER_TYPE_SRV;
      rp[i].Descriptor.ShaderRegister = i - 1;
    }
    rp[4].ParameterType = D3D12_ROOT_PARAMETER_TYPE_UAV;
    rp[5].ParameterType = D3D12_ROOT_PARAMETER_TYPE_SRV;
    rp[5].Descriptor.ShaderRegister = 3;
    rp[6].ParameterType = D3D12_ROOT_PARAMETER_TYPE_DESCRIPTOR_TABLE;
    rp[6].DescriptorTable = {1, &dr};
    D3D12_DESCRIPTOR_RANGE shadowRange{D3D12_DESCRIPTOR_RANGE_TYPE_SRV, 2, 18};
    rp[8].ParameterType = D3D12_ROOT_PARAMETER_TYPE_DESCRIPTOR_TABLE;
    rp[8].DescriptorTable = {1, &shadowRange};
    rp[7].ParameterType = D3D12_ROOT_PARAMETER_TYPE_32BIT_CONSTANTS;
    rp[7].Constants = {1, 0, 13};
    rp[9].ParameterType = D3D12_ROOT_PARAMETER_TYPE_CBV;
    rp[9].Descriptor.ShaderRegister = 2;
    D3D12_DESCRIPTOR_RANGE filters{D3D12_DESCRIPTOR_RANGE_TYPE_SAMPLER, 14, 0},
        input{D3D12_DESCRIPTOR_RANGE_TYPE_SRV, 1, 20},
        glow{D3D12_DESCRIPTOR_RANGE_TYPE_SRV, 1, 21};
    for (int i = 10; i <= 12; i++) {
      rp[i].ParameterType = D3D12_ROOT_PARAMETER_TYPE_DESCRIPTOR_TABLE;
      rp[i].DescriptorTable = {1, i == 10   ? &filters
                                  : i == 11 ? &input
                                            : &glow};
    }
    D3D12_STATIC_SAMPLER_DESC samp{};
    samp.Filter = D3D12_FILTER_MIN_MAG_MIP_LINEAR;
    samp.AddressU = samp.AddressV = samp.AddressW =
        D3D12_TEXTURE_ADDRESS_MODE_CLAMP;
    samp.MaxAnisotropy = 1;
    samp.ComparisonFunc = D3D12_COMPARISON_FUNC_ALWAYS;
    samp.MaxLOD = 10;
    D3D12_STATIC_SAMPLER_DESC fixed[] = {samp, samp};
    fixed[0].ShaderRegister = 14;
    fixed[0].Filter = D3D12_FILTER_MIN_MAG_MIP_POINT;
    fixed[1].ShaderRegister = 15;
    D3D12_ROOT_SIGNATURE_DESC rs{
        13, rp, 2, fixed,
        D3D12_ROOT_SIGNATURE_FLAG_ALLOW_INPUT_ASSEMBLER_INPUT_LAYOUT};
    ComPtr<ID3DBlob> blob, err;
    ok(D3D12SerializeRootSignature(&rs, D3D_ROOT_SIGNATURE_VERSION_1, &blob,
                                   &err));
    ok(d->CreateRootSignature(0, blob->GetBufferPointer(),
                              blob->GetBufferSize(), IID_PPV_ARGS(&root)));

    auto compile = [&](const char *entry, const char *target) {
      ComPtr<ID3DBlob> out, msg;
      HRESULT hr = D3DCompile(src, strlen(src), 0, 0, 0, entry, target,
                              D3DCOMPILE_OPTIMIZATION_LEVEL3, 0, &out, &msg);
      if (msg)
        note("%s", (char *)msg->GetBufferPointer());
      ok(hr);
      return out;
    };
    if (!uiOnly) {
    auto vs = compile("vs", "vs_5_0"), pixel = compile("ps", "ps_5_0"),
         comp = compile("deform", "cs_5_0");
    D3D12_COMPUTE_PIPELINE_STATE_DESC pipeline{};
    pipeline.pRootSignature = root.Get();
    pipeline.CS = {comp->GetBufferPointer(), comp->GetBufferSize()};
    ok(d->CreateComputePipelineState(&pipeline, IID_PPV_ARGS(&cs)));
    D3D12_GRAPHICS_PIPELINE_STATE_DESC pipe{};
    pipe.pRootSignature = root.Get();
    pipe.VS = {vs->GetBufferPointer(), vs->GetBufferSize()};
    pipe.PS = {pixel->GetBufferPointer(), pixel->GetBufferSize()};
    pipe.NumRenderTargets = 1;
    pipe.RTVFormats[0] = hdr;
    pipe.DSVFormat = DXGI_FORMAT_D32_FLOAT;
    pipe.SampleDesc.Count = 4;
    pipe.RasterizerState.MultisampleEnable = TRUE;
    pipe.SampleMask = UINT_MAX;
    pipe.PrimitiveTopologyType = D3D12_PRIMITIVE_TOPOLOGY_TYPE_TRIANGLE;
    pipe.RasterizerState.FillMode = D3D12_FILL_MODE_SOLID;
    pipe.RasterizerState.DepthClipEnable = TRUE;
    pipe.RasterizerState.FrontCounterClockwise = TRUE;
    auto &ds = pipe.DepthStencilState;
    ds.DepthEnable = 1;
    ds.DepthFunc = D3D12_COMPARISON_FUNC_LESS_EQUAL;
    auto &rt = pipe.BlendState.RenderTarget[0];
    rt.RenderTargetWriteMask = 15;
    rt.SrcBlend = rt.SrcBlendAlpha = D3D12_BLEND_ONE;
    rt.DestBlend = rt.DestBlendAlpha = D3D12_BLEND_INV_SRC_ALPHA;
    rt.BlendOp = rt.BlendOpAlpha = D3D12_BLEND_OP_ADD;
    rt.LogicOp = D3D12_LOGIC_OP_NOOP;
    for (int variant = 0; variant < 3; variant++) {
      pipe.SampleDesc.Count = 1u << variant;
      pipe.RasterizerState.MultisampleEnable = variant != 0;
      for (int i = 0; i < 6; i++) {
        pipe.RasterizerState.CullMode = i % 3 == 0   ? D3D12_CULL_MODE_FRONT
                                        : i % 3 == 1 ? D3D12_CULL_MODE_BACK
                                                     : D3D12_CULL_MODE_NONE;
        rt.BlendEnable = i >= 3;
        ds.DepthWriteMask =
            i >= 3 ? D3D12_DEPTH_WRITE_MASK_ZERO : D3D12_DEPTH_WRITE_MASK_ALL;
        ok(d->CreateGraphicsPipelineState(&pipe,
                                          IID_PPV_ARGS(&variants[variant][i])));
      }
    }
    pipe.SampleDesc.Count = 1;
    pipe.RasterizerState.MultisampleEnable = FALSE;
    auto caster = compile("depthOnly", "ps_5_0");
    pipe.PS = {caster->GetBufferPointer(), caster->GetBufferSize()};
    pipe.NumRenderTargets = 0;
    pipe.RTVFormats[0] = DXGI_FORMAT_UNKNOWN;
    rt.BlendEnable = FALSE;
    ds.DepthWriteMask = D3D12_DEPTH_WRITE_MASK_ALL;
    pipe.RasterizerState.DepthBias = 2;
    pipe.RasterizerState.SlopeScaledDepthBias = 2;
    for (u i = 6; i < 10; i++) {
      if (i >= 8) {
        pipe.RasterizerState.DepthBias = 0;
        pipe.RasterizerState.SlopeScaledDepthBias = 0;
      }
      pipe.RasterizerState.CullMode = i == 6   ? D3D12_CULL_MODE_FRONT
                                      : i == 8 ? D3D12_CULL_MODE_BACK
                                               : D3D12_CULL_MODE_NONE;
      ok(d->CreateGraphicsPipelineState(&pipe, IID_PPV_ARGS(&ps[i])));
    }
    auto full = compile("fullVS", "vs_5_0"),
         finalPS = compile("postPS", "ps_5_0");
    pipe.VS = {full->GetBufferPointer(), full->GetBufferSize()};
    pipe.PS = {finalPS->GetBufferPointer(), finalPS->GetBufferSize()};
    pipe.NumRenderTargets = 1;
    pipe.DSVFormat = DXGI_FORMAT_UNKNOWN;
    ds.DepthEnable = FALSE;
    ds.DepthWriteMask = D3D12_DEPTH_WRITE_MASK_ZERO;
    for (u i = 0; i < 2; i++) {
      pipe.RTVFormats[0] = i ? DXGI_FORMAT_R8G8B8A8_UNORM : hdr;
      ok(d->CreateGraphicsPipelineState(&pipe, IID_PPV_ARGS(&post[i])));
    }
    D3D12_RESOURCE_DESC t{};
    t.Dimension = D3D12_RESOURCE_DIMENSION_TEXTURE2D;
    t.Width = t.Height = 1024;
    t.DepthOrArraySize = t.MipLevels = t.SampleDesc.Count = 1;
    t.Format = DXGI_FORMAT_R32_TYPELESS;
    t.Flags = D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL;
    shadow = resource(t, D3D12_HEAP_TYPE_DEFAULT,
                      D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE);
    D3D12_DEPTH_STENCIL_VIEW_DESC zv{};
    zv.Format = DXGI_FORMAT_D32_FLOAT;
    zv.ViewDimension = D3D12_DSV_DIMENSION_TEXTURE2D;
    auto zh = dsv->GetCPUDescriptorHandleForHeapStart();
    zh.ptr +=
        d->GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_DSV);
    d->CreateDepthStencilView(shadow.Get(), &zv, zh);
    D3D12_SHADER_RESOURCE_VIEW_DESC view{};
    view.Format = DXGI_FORMAT_R32_FLOAT;
    view.ViewDimension = D3D12_SRV_DIMENSION_TEXTURE2D;
    view.Shader4ComponentMapping = D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING;
    view.Texture2D.MipLevels = 1;
    auto sh = srv->GetCPUDescriptorHandleForHeapStart();
    sh.ptr += count * step;
    d->CreateShaderResourceView(shadow.Get(), &view, sh);
    }
    // A settings window has only egui meshes. It never needs an avatar shader,
    // a shadow map, scene targets or geometry buffers. Keep its renderer alive
    // while the root avatar renderer is replaced transactionally.
    auto gv = compile("guiVS", "vs_5_0"), gp = compile("guiPS", "ps_5_0");
    D3D12_GRAPHICS_PIPELINE_STATE_DESC gui{};
    gui.pRootSignature = root.Get();
    gui.NumRenderTargets = 1;
    gui.RTVFormats[0] = DXGI_FORMAT_R8G8B8A8_UNORM;
    gui.DSVFormat = DXGI_FORMAT_UNKNOWN;
    gui.SampleDesc.Count = 1;
    gui.SampleMask = UINT_MAX;
    gui.PrimitiveTopologyType = D3D12_PRIMITIVE_TOPOLOGY_TYPE_TRIANGLE;
    gui.RasterizerState.FillMode = D3D12_FILL_MODE_SOLID;
    gui.RasterizerState.CullMode = D3D12_CULL_MODE_NONE;
    gui.RasterizerState.FrontCounterClockwise = TRUE;
    gui.RasterizerState.DepthClipEnable = TRUE;
    gui.DepthStencilState.DepthEnable = FALSE;
    gui.DepthStencilState.DepthWriteMask = D3D12_DEPTH_WRITE_MASK_ZERO;
    gui.DepthStencilState.DepthFunc = D3D12_COMPARISON_FUNC_LESS_EQUAL;
    auto &grt = gui.BlendState.RenderTarget[0];
    grt.RenderTargetWriteMask = 15;
    grt.SrcBlend = grt.SrcBlendAlpha = D3D12_BLEND_ONE;
    grt.DestBlend = grt.DestBlendAlpha = D3D12_BLEND_INV_SRC_ALPHA;
    grt.BlendOp = grt.BlendOpAlpha = D3D12_BLEND_OP_ADD;
    grt.LogicOp = D3D12_LOGIC_OP_NOOP;
    grt.BlendEnable = TRUE;
    D3D12_INPUT_ELEMENT_DESC uiLayout[] = {
        {"POSITION", 0, DXGI_FORMAT_R32G32_FLOAT, 0, 0},
        {"TEXCOORD", 0, DXGI_FORMAT_R32G32_FLOAT, 0, 8},
        {"COLOR", 0, DXGI_FORMAT_R8G8B8A8_UNORM, 0, 16}};
    gui.InputLayout = {uiLayout, 3};
    gui.VS = {gv->GetBufferPointer(), gv->GetBufferSize()};
    gui.PS = {gp->GetBufferPointer(), gp->GetBufferSize()};
    ok(d->CreateGraphicsPipelineState(&gui, IID_PPV_ARGS(&guiPipeline)));
    D3D12_DESCRIPTOR_HEAP_DESC gd{D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV, 2048,
                                  D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE};
    ok(d->CreateDescriptorHeap(&gd, IID_PPV_ARGS(&guiHeap)));
    ok(cmd->Close());
  }

  // Private offscreen shoe renderer. The immutable device objects, original
  // full-resolution mipmapped textures and sampler tables have shared COM
  // ownership. Render targets, descriptor heaps, streams, depth/history and
  // command queue are independent; live composition/geometry is untouched.
  std::unique_ptr<DX> props;
  DX(DX &shared) : uiOnly(false), d(shared.d), root(shared.root), cs(shared.cs),
      samplerPages(shared.samplerPages), samplerLayout(shared.samplerLayout),
      samplerStep(shared.samplerStep), textures(shared.textures),
      step(shared.step) {
    fullScene = true;
    resizeProbe = false;
    verifyCrop = false;
    fullUpload = true;
    serial = false;
    hairSeam = shared.hairSeam;
    for (u i=0;i<3;i++) for(u j=0;j<6;j++) variants[i][j]=shared.variants[i][j];
    for(u i=6;i<10;i++) ps[i]=shared.ps[i];
    for(u i=0;i<2;i++) post[i]=shared.post[i];
    D3D12_COMMAND_QUEUE_DESC desc{};
    ok(d->CreateCommandQueue(&desc,IID_PPV_ARGS(&q)));
    ok(d->CreateFence(0,D3D12_FENCE_FLAG_NONE,IID_PPV_ARGS(&f)));
    ok(d->CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT,IID_PPV_ARGS(&a)));
    ok(d->CreateCommandList(0,D3D12_COMMAND_LIST_TYPE_DIRECT,a.Get(),0,IID_PPV_ARGS(&cmd)));
    ok(cmd->Close());
    auto heap=[&](D3D12_DESCRIPTOR_HEAP_TYPE type,u count,bool visible,auto &out){
      D3D12_DESCRIPTOR_HEAP_DESC desc{type,count};
      if(visible)desc.Flags=D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE;
      ok(d->CreateDescriptorHeap(&desc,IID_PPV_ARGS(&out)));
    };
    heap(D3D12_DESCRIPTOR_HEAP_TYPE_RTV,6,false,rtv);
    heap(D3D12_DESCRIPTOR_HEAP_TYPE_DSV,3,false,dsv);
    heap(D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV,u(textures.size())+5,true,srv);
    // resize() uses slot zero for compositing. No swapchain, HWND or GUI is
    // created in this context.
    heap(D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV,1,true,guiHeap);
    for(u i=0;i<textures.size();i++)
      d->CreateShaderResourceView(textures[i].Get(),nullptr,cpu(i));
    damage.resize(textures.size()/14);
    lastMask.resize(textures.size()/14);
    D3D12_RESOURCE_DESC t{};
    t.Dimension=D3D12_RESOURCE_DIMENSION_TEXTURE2D;t.Width=t.Height=1024;
    t.DepthOrArraySize=t.MipLevels=t.SampleDesc.Count=1;
    t.Format=DXGI_FORMAT_R32_TYPELESS;t.Flags=D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL;
    shadow=resource(t,D3D12_HEAP_TYPE_DEFAULT,read);
    D3D12_DEPTH_STENCIL_VIEW_DESC zv{};
    zv.Format=DXGI_FORMAT_D32_FLOAT;zv.ViewDimension=D3D12_DSV_DIMENSION_TEXTURE2D;
    d->CreateDepthStencilView(shadow.Get(),&zv,zbuf(1));
    D3D12_SHADER_RESOURCE_VIEW_DESC view{};
    view.Format=DXGI_FORMAT_R32_FLOAT;view.ViewDimension=D3D12_SRV_DIMENSION_TEXTURE2D;
    view.Shader4ComponentMapping=D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING;
    view.Texture2D.MipLevels=1;
    d->CreateShaderResourceView(shadow.Get(),&view,cpu(u(textures.size())));
  }
  // Render exactly the isolated model's shader passes, never capture the
  // desktop or the avatar HWND. One bounded readback per click/docking frame.
  // Cache the small targets between frames, and keep the live renderer resident.
  vector<b> propPixels(const Frame &x,bool reference){
    check(x.w && x.h && x.w<=1024 && x.h<=1024 && x.nv && !x.nfixed);
    DX *ctx=this;
    if(!reference){
      if(!props)props=make_unique<DX>(*this);
      ctx=props.get();
    }
    const bool saved=ctx->fullScene;
    ctx->fullScene=true;
    try{
      ctx->frame(x);
      auto out=ctx->snapshot(!reference);
      ctx->fullScene=saved;
      check(out.size()==size_t(x.w)*x.h*4);
      // The post shader writes premultiplied RGBA. Layered Win32 windows want BGRA.
      for(size_t i=0;i<out.size();i+=4){
        swap(out[i],out[i+2]);
        // HDR bloom may exceed straight colour=1 at a translucent edge;
        // UpdateLayeredWindow requires RGB <= alpha in its premultiplied bitmap.
        for(int k=0;k<3;k++)out[i+k]=min(out[i+k],out[i+3]);
      }
      return out;
    }catch(...){ctx->fullScene=saved;throw;}
  }
  // Build the complete mip chain once per distinct source image, including
  // alpha.
  Res uploadTexture(const Image &im, u channels) {
    u w = im.width, h = im.height;
    check(w && h && w <= 16384 && h <= 16384);
    u levels = 1;
    if (channels == 4)
      for (u side = max(w, h); side > 1; side /= 2)
        levels++;
    D3D12_RESOURCE_DESC t{};
    t.Dimension = D3D12_RESOURCE_DIMENSION_TEXTURE2D;
    t.Width = w;
    t.Height = h;
    t.DepthOrArraySize = t.SampleDesc.Count = 1;
    t.MipLevels = UINT16(levels);
    t.Format =
        channels == 4 ? DXGI_FORMAT_R8G8B8A8_UNORM : DXGI_FORMAT_R8G8_UNORM;
    auto tex =
        resource(t, D3D12_HEAP_TYPE_DEFAULT, D3D12_RESOURCE_STATE_COPY_DEST);
    vector<D3D12_PLACED_SUBRESOURCE_FOOTPRINT> footprints(levels);
    UINT64 bytes;
    d->GetCopyableFootprints(&t, 0, levels, 0, footprints.data(), nullptr,
                             nullptr, &bytes);
    check(bytes < UINT_MAX);
    auto upload = buf(u(bytes), D3D12_HEAP_TYPE_UPLOAD,
                      D3D12_RESOURCE_STATE_GENERIC_READ);
    b *m;
    ok(upload->Map(0, nullptr, (void **)&m));
    begin();
    const b *in = im.pixels;
    vector<b> prior;
    for (u k = 0; k < levels; k++) {
      const auto &fp = footprints[k];
      for (u y = 0; y < h; y++)
        memcpy(m + fp.Offset + y * fp.Footprint.RowPitch, in + w * channels * y,
               w * channels);
      D3D12_TEXTURE_COPY_LOCATION src{}, dst{};
      src.pResource = upload.Get();
      src.Type = D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT;
      src.PlacedFootprint = fp;
      dst.pResource = tex.Get();
      dst.SubresourceIndex = k;
      cmd->CopyTextureRegion(&dst, 0, 0, 0, &src, nullptr);
      if (k + 1 < levels) {
        u nw = max(1u, w / 2), nh = max(1u, h / 2);
        vector<b> next(nw * nh * 4);
        for (u y = 0; y < nh; y++)
          for (u x = 0; x < nw; x++) {
            const u xEnd = x + 1 == nw ? w : x * 2 + 2;
            const u yEnd = y + 1 == nh ? h : y * 2 + 2;
            const u samples = (xEnd - x * 2) * (yEnd - y * 2);
            for (u j = 0; j < 4; j++) {
              u sum = 0;
              for (u yy = y * 2; yy < yEnd; ++yy)
                for (u xx = x * 2; xx < xEnd; ++xx)
                  sum += in[4 * (yy * w + xx) + j];
              next[4 * (y * nw + x) + j] = b((sum + samples / 2) / samples);
            }
          }
        prior.swap(next);
        in = prior.data();
        w = nw;
        h = nh;
      }
    }
    upload->Unmap(0, nullptr);
    transition(tex, D3D12_RESOURCE_STATE_COPY_DEST, read);
    submit();
    sync();
    return tex;
  }
  void install(const Image *images, u count) {
    check(count >= 14 && count % 14 == 0);
    samplerLayout = ani::samplerLayout(count / 14, [&](u i) { return images[i].sampler; });
    samplerPages.resize(samplerLayout.pages());
    for (u page = 0; page < samplerPages.size(); ++page) {
      D3D12_DESCRIPTOR_HEAP_DESC sd{D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER,
          samplerLayout.descriptors(page), D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE};
      ok(d->CreateDescriptorHeap(&sd, IID_PPV_ARGS(&samplerPages[page])));
    }
    note("DX12 sampler tables: materials=%u unique=%zu pages=%zu", count / 14 - 1,
         samplerLayout.patterns.size(), samplerPages.size());
    map<const b *, Res> cache;
    for (u id = 0; id < count; id++) {
      auto &im = images[id];
      if (id % 14 == 0) {
        hairSeam.push_back(crossesHairSeam(im));
        if (hairSeam.back())
          note("Hair UV seam material=%u", id / 14);
      }
      auto &tex = cache[im.pixels];
      if (!tex)
        tex = uploadTexture(im, 4);
      d->CreateShaderResourceView(tex.Get(), nullptr, cpu(id));
      textures.push_back(tex);
    }
    for (u id = 0; id < samplerLayout.patterns.size() * 14; ++id) {
      u code = samplerLayout.patterns[id / 14][id % 14];
      D3D12_TEXTURE_ADDRESS_MODE wrap[] = {D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
                                           D3D12_TEXTURE_ADDRESS_MODE_WRAP,
                                           D3D12_TEXTURE_ADDRESS_MODE_MIRROR};
      D3D12_SAMPLER_DESC samp{};
      const u family = code / 9;
      // 0/1 keep the existing policy; 2..5 are authored no-mip filters
      // (even/odd: mag linear/nearest; 2/3: min linear, 4/5: min nearest).
      const D3D12_FILTER filters[] = {
        D3D12_FILTER_ANISOTROPIC, D3D12_FILTER_MIN_MAG_MIP_POINT,
        D3D12_FILTER_MIN_MAG_LINEAR_MIP_POINT, D3D12_FILTER_MIN_LINEAR_MAG_MIP_POINT,
        D3D12_FILTER_MIN_POINT_MAG_LINEAR_MIP_POINT, D3D12_FILTER_MIN_MAG_MIP_POINT
      };
      samp.Filter = filters[family];
      samp.MaxAnisotropy = family == 0 ? 8 : 1;
      samp.AddressU = wrap[code % 3];
      samp.AddressV = wrap[(code / 3) % 3];
      samp.AddressW = wrap[0];
      samp.MaxLOD = family < 2 ? 16.0f : 0.0f;
      samp.ComparisonFunc = D3D12_COMPARISON_FUNC_ALWAYS;
      const u pg = ani::SamplerLayout::page(id / 14);
      auto handle = samplerPages[pg]->GetCPUDescriptorHandleForHeapStart();
      handle.ptr += (ani::SamplerLayout::offset(id / 14) + id % 14) * samplerStep;
      d->CreateSampler(&samp, handle);
    }
    damage.resize(count / 14);
    lastMask.resize(count / 14);
    note("FX mipmapped textures=%zu materials=%u", cache.size(),
         count / 14 - 1);
  }
  void masks(const Frame &x) {
    check(x.count == damage.size());
    for (u i = 0; i < x.count; i++) {
      auto &m = x.masks[i];
      u slot = i * 14 + 13;
      if (!m.pixels) {
        if (damage[i]) {
          damage[i].Reset();
          lastMask[i].clear();
          d->CreateShaderResourceView(textures[slot].Get(), nullptr, cpu(slot));
        }
        continue;
      }
      auto &old = lastMask[i];
      size_t n = size_t(m.width) * m.height * 2;
      if (old.size() == n && damage[i] &&
          damage[i]->GetDesc().Width == m.width &&
          !memcmp(old.data(), m.pixels, n))
        continue;
      damage[i] = uploadTexture(m, 2);
      old.assign(m.pixels, m.pixels + n);
      d->CreateShaderResourceView(damage[i].Get(), nullptr, cpu(slot));
    }
  }
  void resize(u w, u h, u sw, u sh) {
    if (w == W && h == H && sw == rw && sh == rh && ms == allocated)
      return;
    allocated = ms;
    for (int i = 0; i < 6; i++)
      ps[i] = variants[ms == 4 ? 2 : ms == 2 ? 1 : 0][i];
    scene.Reset();
    depth.Reset();
    resolved.Reset();
    W = w;
    H = h;
    rw = sw;
    rh = sh;
    bw = max(1u, W / 4);
    bh = max(1u, H / 4);
    D3D12_RESOURCE_DESC t{};
    t.Dimension = D3D12_RESOURCE_DIMENSION_TEXTURE2D;
    t.Width = w;
    t.Height = h;
    t.DepthOrArraySize = t.MipLevels = t.SampleDesc.Count = 1;
    t.Format = DXGI_FORMAT_R8G8B8A8_UNORM;
    t.Flags = D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET;
    color = resource(t, D3D12_HEAP_TYPE_DEFAULT, read);
    d->CreateRenderTargetView(color.Get(), nullptr, dest(0));
    d->CreateShaderResourceView(color.Get(), nullptr,
                                guiHeap->GetCPUDescriptorHandleForHeapStart());
    u index = u(textures.size());
    t.Width = rw;
    t.Height = rh;
    t.Format = hdr;
    if (ms > 1) {
      t.Flags = D3D12_RESOURCE_FLAG_NONE;
      resolved = resource(t, D3D12_HEAP_TYPE_DEFAULT, read);
    }
    t.SampleDesc.Count = ms;
    t.Flags = D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET;
    scene = resource(t, D3D12_HEAP_TYPE_DEFAULT, ms == 1 ? read : target);
    if (ms == 1)
      resolved = scene;
    d->CreateShaderResourceView(resolved.Get(), nullptr, cpu(index + 2));
    d->CreateRenderTargetView(scene.Get(), nullptr, dest(1));
    t.Format = DXGI_FORMAT_D32_FLOAT;
    t.Flags = D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL;
    depth =
        resource(t, D3D12_HEAP_TYPE_DEFAULT, D3D12_RESOURCE_STATE_DEPTH_WRITE);
    d->CreateDepthStencilView(depth.Get(), nullptr, zbuf(0));
    t.SampleDesc.Count = 1;
    t.Format = DXGI_FORMAT_R32_TYPELESS;
    t.Width = W;
    t.Height = H;
    camera = resource(t, D3D12_HEAP_TYPE_DEFAULT, read);
    D3D12_DEPTH_STENCIL_VIEW_DESC zv{};
    zv.Format = DXGI_FORMAT_D32_FLOAT;
    zv.ViewDimension = D3D12_DSV_DIMENSION_TEXTURE2D;
    d->CreateDepthStencilView(camera.Get(), &zv, zbuf(2));
    D3D12_SHADER_RESOURCE_VIEW_DESC view{};
    view.Format = DXGI_FORMAT_R32_FLOAT;
    view.ViewDimension = D3D12_SRV_DIMENSION_TEXTURE2D;
    view.Shader4ComponentMapping = D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING;
    view.Texture2D.MipLevels = 1;
    d->CreateShaderResourceView(camera.Get(), &view, cpu(index + 1));
    t.Width = bw;
    t.Height = bh;
    t.Format = hdr;
    t.Flags = D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET;
    for (u i = 0; i < 2; i++) {
      bloom[i] = resource(t, D3D12_HEAP_TYPE_DEFAULT, read);
      d->CreateShaderResourceView(bloom[i].Get(), nullptr, cpu(index + 3 + i));
      d->CreateRenderTargetView(bloom[i].Get(), nullptr, dest(2 + i));
    }
    note("FX AA=%u MSAA=%u scale=%.4f scene=%ux%u bloom=%ux%u", percent, ms,
         actual, rw, rh, bw, bh);
  }

  // Optional comparison of two renders of the identical pose. Never read
  // pixels back in normal operation. Compare pre-egui premultiplied RGBA.
  Res propReadback;
  vector<b> snapshot(bool append=false) {
    retire();
    if(!append || !recordingScene){finishScene();begin();}
    u pitch = (4 * W + 255) & ~255u;
    Res buffer;
    if(append){
      if(!propReadback || propReadback->GetDesc().Width < pitch * H)
        propReadback=buf(pitch * H,D3D12_HEAP_TYPE_READBACK,D3D12_RESOURCE_STATE_COPY_DEST);
      buffer=propReadback;
    }else buffer=buf(pitch * H,D3D12_HEAP_TYPE_READBACK,D3D12_RESOURCE_STATE_COPY_DEST);
    D3D12_TEXTURE_COPY_LOCATION src{}, dst{};
    src.pResource = color.Get();
    dst.pResource = buffer.Get();
    dst.Type = D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT;
    dst.PlacedFootprint = {0, {DXGI_FORMAT_R8G8B8A8_UNORM, W, H, 1, pitch}};
    transition(color, read, D3D12_RESOURCE_STATE_COPY_SOURCE);
    cmd->CopyTextureRegion(&dst, 0, 0, 0, &src, nullptr);
    transition(color, D3D12_RESOURCE_STATE_COPY_SOURCE, read);
    submit();
    sync();
    recordingScene=false;
    b *pixels;
    ok(buffer->Map(0, nullptr, (void **)&pixels));
    vector<b> out(W * H * 4);
    for (u i = 0; i < H; i++)
      memcpy(out.data() + i * W * 4, pixels + pitch * i, W * 4);
    buffer->Unmap(0, nullptr);
    return out;
  }
  bool verifyCrop = getenv("ANI_VERIFY_CROP") != nullptr;
  int renderChecked(const Frame &f) {
    if (!verifyCrop || fullScene || resizeProbe || !f.ni || frames % 45 != 1)
      return frame(f);
    auto last = crop;
    fullScene = true;
    frame(f);
    auto reference = snapshot();
    fullScene = false;
    crop = last;
    auto result = frame(f);
    auto actual = snapshot();
    u outside = 0, visible = 0, maxErr = 0, delta = 0;
    for (u j = 0; j < f.h; j++)
      for (u i = 0; i < f.w; i++) {
        const b *p = reference.data() + 4 * (j * f.w + i);
        if (p[3])
          visible++;
        if (i - crop.x >= W || j - crop.y >= H) {
          if (p[0] || p[1] || p[2] || p[3])
            outside++;
          continue;
        }
        const b *v = actual.data() + 4 * ((j - crop.y) * W + i - crop.x);
        u err = 0;
        for (int k = 0; k < 4; k++)
          err = max(err, u(abs(int(p[k]) - int(v[k]))));
        maxErr = max(maxErr, err);
        if (err > 2)
          delta++;
      }
    note("ROI test %ux%u visible=%u outside=%u maxErr=%u delta=%u", W, H,
         visible, outside, maxErr, delta);
    check(!outside);
    return result;
  }
  int frame(const Frame &x) {
    retire();
    finishScene();
    collect();
    if (getenv("ANI_GPU_TIMES") && !times) {
      D3D12_QUERY_HEAP_DESC desc = {D3D12_QUERY_HEAP_TYPE_TIMESTAMP, 6, 0};
      ok(d->CreateQueryHeap(&desc, IID_PPV_ARGS(&times)));
      counters =
          buf(48, D3D12_HEAP_TYPE_READBACK, D3D12_RESOURCE_STATE_COPY_DEST);
      ok(q->GetTimestampFrequency(&freq));
    }
    if (!x.nv)
      return validated ? 1 : 2;

    ms = x.data[45][2] == 2.f ? 2 : 4;
    percent = (!getenv("ANI_DX_NATIVE") && x.data[45][3] >= 1.5f) ? 150 : 100;
    double scale = percent * .01;
    crop.fit(x, fullScene || resizeProbe);
    // Per-axis scale is based on the cropped scene. Cap temporary HDR/depth
    // allocations on extreme zoom, independently of the desktop pixel count.
    scale = min(scale, sqrt(16000000. / (double(crop.w) * crop.h)));
    actual = scale;
    const u fullRw = max(1u, u(x.w * scale)), fullRh = max(1u, u(x.h * scale));
    const double ratioX = double(fullRw) / x.w, ratioY = double(fullRh) / x.h;
    // Keep shader derivatives on the same 2x2 pixel quads while moving.
    const u sceneX = u(crop.x * ratioX) & ~1u,
            sceneY = u(crop.y * ratioY) & ~1u;
    if (resizeProbe && (frames / 6) % 2)
      resize(1920, 1080, 2880, 1620);
    else
      resize(crop.w, crop.h,
             crop.w == x.w ? fullRw : u(ceil(crop.w * ratioX)) + 2,
             crop.h == x.h ? fullRh : u(ceil(crop.h * ratioY)) + 2);
    if (frames % 360 == 5)
      note("crop %u,%u %ux%u desktop %ux%u", crop.x, crop.y, W, H, x.w, x.h);
    masks(x);
    begin();
    const bool validate = (!validated || getenv("ANI_VERIFY_NORMALS")) &&
                          !failed && x.nfixed && !x.ni;
    // The shader fetches attributes by SV_VertexID. An unindexed draw may
    // restart that ID at zero for each material. Give the validation and
    // fallback streams absolute vertex IDs too, preserving their CPU order.
    const u indexCount = x.ni ? x.ni : x.nv;
    u vo = 1024 + x.count * 512, io = vo + x.nv * 120,
      po = (io + indexCount * 4 + 255) & ~255u,
      bytes = po + max(16u, x.ndynamic * 16);
    stamp(0);
    if (!geo || geo->GetDesc().Width < bytes ||
        geo->GetDesc().Width > bytes * 2ull) {
      lastLayout = 0;
      staging =
          buf(bytes, D3D12_HEAP_TYPE_UPLOAD, D3D12_RESOURCE_STATE_GENERIC_READ);
      geo = buf(bytes, D3D12_HEAP_TYPE_DEFAULT, D3D12_RESOURCE_STATE_COPY_DEST);
    } else
      transition(geo, D3D12_RESOURCE_STATE_GENERIC_READ,
                 D3D12_RESOURCE_STATE_COPY_DEST);
    b *m;
    ok(staging->Map(0, nullptr, (void **)&m));
    memcpy(m, x.data, sizeof x.data);
    // Layout metadata is CPU-only. Reuse these constants for the pixel grid.
    float region[8] = {float(crop.w * ratioX / rw),
                       float(crop.h * ratioY / rh),
                       float((crop.x * ratioX - sceneX) / rw),
                       float((crop.y * ratioY - sceneY) / rh),
                       float(crop.w) / x.w,
                       float(crop.h) / x.h,
                       float(crop.x) / x.w,
                       float(crop.y) / x.h};
    if (resizeProbe) {
      region[0] = region[1] = 1;
    }
    memcpy(m + 46 * 16, region, sizeof region);
    float samples[2] = {float(ms), float(scale)};
    memcpy(m + 45 * 16 + 8, samples, sizeof samples);
    memcpy(m + 1024, x.materials, x.count * 512);
    u layout;
    memcpy(&layout, &x.data[46][0], 4);
    bool reuse = !fullUpload && layout && layout == lastLayout &&
                 vo == lastVo && io == lastIo;
    u first = reuse ? u(x.data[46][2]) : 0,
      end = reuse ? u(x.data[46][3]) : x.nv * 30;
    u solid = reuse ? u(x.data[46][1]) : 0;
    check(first <= end && end <= x.nv * 30 && solid <= x.ni);
    if (end > first)
      memcpy(m + vo + 4 * first, x.vertices + first, 4 * (end - first));
    if (!x.ni) {
      auto ids = reinterpret_cast<u *>(m + io);
      for (u i = 0; i < indexCount; ++i)
        ids[i] = i;
    } else if (x.ni > solid)
      memcpy(m + io + 4 * solid, x.indices + solid, 4 * (x.ni - solid));
    if (x.ndynamic)
      memcpy(m + po, x.dynamic, x.ndynamic * 16);
    staging->Unmap(0, nullptr);
    auto copy = [&](u offset, u size) {
      if (size)
        cmd->CopyBufferRegion(geo.Get(), offset, staging.Get(), offset, size);
    };
    if (reuse) {
      copy(0, vo);
      copy(vo + 4 * first, 4 * (end - first));
      copy(io + 4 * solid, bytes - io - 4 * solid);
    } else
      copy(0, bytes);
    lastLayout = layout;
    lastIo = io;
    lastVo = vo;
    if (frames % 180 == 5)
      note("stream bytes %u/%u CPU floats %u",
           vo + 4 * (end - first) + bytes - io - 4 * solid, bytes, end - first);
    transition(geo, D3D12_RESOURCE_STATE_COPY_DEST,
               D3D12_RESOURCE_STATE_GENERIC_READ);
    Res temp;
    if (!rig || rig->GetDesc().Width != max(16u, x.nfixed * 16)) {
      u len = max(16u, x.nfixed * 16);
      rig = buf(len, D3D12_HEAP_TYPE_DEFAULT, D3D12_RESOURCE_STATE_COPY_DEST);
      temp =
          buf(len, D3D12_HEAP_TYPE_UPLOAD, D3D12_RESOURCE_STATE_GENERIC_READ);
      ok(temp->Map(0, nullptr, (void **)&m));
      if (x.nfixed)
        memcpy(m, x.fixed, len);
      else
        memset(m, 0, len);
      temp->Unmap(0, nullptr);
      cmd->CopyResource(rig.Get(), temp.Get());
      transition(rig, D3D12_RESOURCE_STATE_COPY_DEST,
                 D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE);
    }
    if (!output || output->GetDesc().Width < x.nv * 32 ||
        output->GetDesc().Width > x.nv * 64ull)
      output = buf(x.nv * 32, D3D12_HEAP_TYPE_DEFAULT,
                   D3D12_RESOURCE_STATE_UNORDERED_ACCESS);
    else
      transition(output, D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE,
                 D3D12_RESOURCE_STATE_UNORDERED_ACCESS);
    auto base = geo->GetGPUVirtualAddress();
    cmd->SetComputeRootSignature(root.Get());
    cmd->SetPipelineState(cs.Get());
    cmd->SetComputeRootConstantBufferView(0, base);
    cmd->SetComputeRootShaderResourceView(1, base + vo);
    cmd->SetComputeRootShaderResourceView(2, rig->GetGPUVirtualAddress());
    cmd->SetComputeRootShaderResourceView(3, base + po);
    cmd->SetComputeRootUnorderedAccessView(4, output->GetGPUVirtualAddress());
    cmd->Dispatch((x.nv + 63) / 64, 1, 1);
    transition(output, D3D12_RESOURCE_STATE_UNORDERED_ACCESS,
               D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE);
    stamp(1);
    Res readback;
    if (validate) {
      readback = buf(x.nv * 32, D3D12_HEAP_TYPE_READBACK,
                     D3D12_RESOURCE_STATE_COPY_DEST);
      transition(output, D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE,
                 D3D12_RESOURCE_STATE_COPY_SOURCE);
      cmd->CopyBufferRegion(readback.Get(), 0, output.Get(), 0, x.nv * 32);
      transition(output, D3D12_RESOURCE_STATE_COPY_SOURCE,
                 D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE);
    }

    u activeSamplerPage = 0;
    ID3D12DescriptorHeap *heaps[] = {srv.Get(), samplerPages[0].Get()};
    cmd->SetDescriptorHeaps(2, heaps);
    cmd->SetGraphicsRootSignature(root.Get());
    cmd->SetGraphicsRootConstantBufferView(0, base);
    cmd->SetGraphicsRootShaderResourceView(1, base + vo);
    cmd->SetGraphicsRootShaderResourceView(5, output->GetGPUVirtualAddress());
    cmd->IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
    D3D12_INDEX_BUFFER_VIEW ib{base + io, indexCount * 4, DXGI_FORMAT_R32_UINT};
    cmd->IASetIndexBuffer(&ib);
    auto viewport = [&](u w, u h) {
      D3D12_VIEWPORT vp{0, 0, float(w), float(h), 0, 1};
      D3D12_RECT rect{0, 0, LONG(w), LONG(h)};
      cmd->RSSetViewports(1, &vp);
      cmd->RSSetScissorRects(1, &rect);
    };
    auto drawRanges = [&](u first, u last, u pass, u state) {
      cmd->SetGraphicsRoot32BitConstant(7, pass, 12);
      u prev = 99;
      for (u i = first; i < last; i++) {
        const auto &draw = x.draws[i];
        if (pass == 1 && draw.params[3] <= 0)
          continue;
        check(draw.image < x.count &&
              draw.first + draw.count <= (x.ni ? x.ni : x.nv));
        u pipeline = state + (pass == 1 ? 0 : draw.two);
        if (prev != pipeline) {
          cmd->SetPipelineState(ps[pipeline].Get());
          prev = pipeline;
        }
        // Texture and mask descriptors remain per primitive; only sampler states
        // are shared. Do not reorder draws (in particular translucent ranges).
        u pattern = samplerLayout.material[draw.image];
        u page = ani::SamplerLayout::page(pattern);
        if (page != activeSamplerPage) {
          activeSamplerPage = page;
          heaps[1] = samplerPages[page].Get();
          cmd->SetDescriptorHeaps(2, heaps);
          // SetDescriptorHeaps invalidates descriptor tables; the material
          // tables are rebound below and post passes set their own two tables.
          if (pass < 2)
            cmd->SetGraphicsRootDescriptorTable(8, extra(0));
        }
        auto sm = samplerPages[page]->GetGPUDescriptorHandleForHeapStart();
        sm.ptr += ani::SamplerLayout::offset(pattern) * samplerStep;
        cmd->SetGraphicsRootDescriptorTable(10, sm);
        cmd->SetGraphicsRootDescriptorTable(6, gpu(draw.image * 14));
        cmd->SetGraphicsRootConstantBufferView(9,
                                               base + 1024 + draw.image * 512);
        cmd->SetGraphicsRoot32BitConstants(7, 12, draw.params, 0);
        if (hairSeam[draw.image]) {
          // Check both ends of the seam. Other primitives can share the atlas.
          unsigned sides = 0;
          for (u j = draw.first; j < draw.first + draw.count; j++) {
            const u vertex = x.ni ? x.indices[j] : j;
            float coord = x.vertices[vertex * 30 + 10];
            if (abs(coord - .7399653f) < .00001f)
              sides |= 1;
            else if (abs(coord - 1.7399653f) < .00001f)
              sides |= 2;
            else {
              sides = 0;
              break;
            }
          }
          if (sides == 3)
            cmd->SetGraphicsRoot32BitConstant(7, 0x3f800000u, 1);
        }
        cmd->DrawIndexedInstanced(draw.count, 1, draw.first, 0, 0);
      }
    };
    for (int cam = 0; cam < 2; cam++) {
      auto &map = cam ? camera : shadow;
      transition(map, read, D3D12_RESOURCE_STATE_DEPTH_WRITE);
      auto zh = zbuf(1 + cam);
      cmd->ClearDepthStencilView(zh, D3D12_CLEAR_FLAG_DEPTH, 1, 0, 0, 0);
      cmd->OMSetRenderTargets(0, nullptr, 0, &zh);
      viewport(cam ? W : 1024, cam ? H : 1024);
      if (cam && !resizeProbe) {
        D3D12_VIEWPORT vp{
            -float(crop.x), -float(crop.y), float(x.w), float(x.h), 0, 1};
        cmd->RSSetViewports(1, &vp);
      }
      if (x.data[32][3] > 0)
        drawRanges(0, cam ? x.ns : x.nd, cam ? 4 : 2, cam ? 8 : 6);
      transition(map, D3D12_RESOURCE_STATE_DEPTH_WRITE, read);
    }
    cmd->SetGraphicsRootDescriptorTable(8, extra(0));
    stamp(2);
    if (ms == 1)
      transition(scene, read, target);
    auto r = dest(1), z = zbuf(0);
    FLOAT zero[4] = {};
    cmd->ClearRenderTargetView(r, zero, 0, 0);
    cmd->ClearDepthStencilView(z, D3D12_CLEAR_FLAG_DEPTH, 1, 0, 0, 0);
    cmd->OMSetRenderTargets(1, &r, 0, &z);
    viewport(rw, rh);
    if (!resizeProbe) {
      D3D12_VIEWPORT vp{
          -float(sceneX), -float(sceneY), float(fullRw), float(fullRh), 0, 1};
      cmd->RSSetViewports(1, &vp);
    }
    drawRanges(0, x.ns, 1, 0);
    drawRanges(0, x.ns, 0, 1);
    drawRanges(x.ns, x.nd, 1, 3);
    drawRanges(x.ns, x.nd, 0, 4);
    if (ms == 1)
      transition(scene, target, read);
    else {
      transition(scene, target, D3D12_RESOURCE_STATE_RESOLVE_SOURCE);
      transition(resolved, read, D3D12_RESOURCE_STATE_RESOLVE_DEST);
      cmd->ResolveSubresource(resolved.Get(), 0, scene.Get(), 0, hdr);
      transition(scene, D3D12_RESOURCE_STATE_RESOLVE_SOURCE, target);
      transition(resolved, D3D12_RESOURCE_STATE_RESOLVE_DEST, read);
    }
    auto filter = [&](u index, u input, u stage, float dx, float dy) {
      Res &out = stage == 2 ? color : bloom[index];
      auto initial = read;
      transition(out, initial, target);
      auto rt = dest(stage == 2 ? 0 : 2 + index);
      cmd->OMSetRenderTargets(1, &rt, 0, nullptr);
      cmd->SetPipelineState(post[stage == 2].Get());
      cmd->SetGraphicsRootDescriptorTable(11, extra(input));
      cmd->SetGraphicsRootDescriptorTable(12, extra(stage == 2 ? 3 : 2));
      float offsets[2] = {dx, dy};
      cmd->SetGraphicsRoot32BitConstants(7, 2, offsets, 4);
      cmd->SetGraphicsRoot32BitConstant(7, stage, 12);
      cmd->DrawInstanced(3, 1, 0, 0);
      transition(out, target, initial);
    };
    stamp(3);
    viewport(bw, bh);
    if (x.data[39][2] > 0 && x.data[39][3] >= 1)
      filter(0, 2, 0, 0, 0);
    if (x.data[39][2] > 0)
      for (u i = 0; i < u(x.data[39][3]); i++) {
        float rad = 1.f + .5f * i;
        filter(1, 3, 1, rad / bw, 0);
        filter(0, 4, 1, 0, rad / bh);
      }
    viewport(W, H);
    stamp(4);
    filter(0, 2, 2, 0, 0);
    if (times) {
      stamp(5);
      cmd->ResolveQueryData(times.Get(), D3D12_QUERY_TYPE_TIMESTAMP, 0, 6,
                            counters.Get(), 0);
      stamped = true;
    }
    if (!frames)
      note("FX glow=%g iterations=%g catcher=%g", x.data[39][2], x.data[39][3],
           x.data[44][1]);
    recordingScene = true;
    if (validate || temp || serial)
      finishScene();
    if (validate) {
      float *out;
      ok(readback->Map(0, nullptr, (void **)&out));
      float pe = 0, ne = 0;
      u checked = 0;
      for (u i = 0; i < x.nv; i++) {
        auto v = x.vertices + i * 30;
        if (v[22] < 0)
          continue;
        float p = 0, n = 0;
        for (int k = 0; k < 3; k++) {
          float dp = out[i * 8 + k] - (v[k] * x.data[4][k] + x.data[5][k]),
                dn = out[i * 8 + 4 + k] - v[3 + k];
          p += dp * dp;
          n += dn * dn;
        }
        check(isfinite(p) && isfinite(n));
        pe = max(pe, sqrtf(p));
        ne = max(ne, sqrtf(n));
        checked++;
      }
      readback->Unmap(0, nullptr);
      validated = checked && pe <= .0002f && ne <= .003f;
      failed = !validated;
      note("compute checked=%u max_position=%.8f max_normal=%.8f accepted=%d",
           checked, pe, ne, int(validated));
    }
    frames++;
    if (frames == 1 || frames == 2 || frames % 180 == 0)
      note("DX12 frame=%u vertices=%u indices=%u ranges=%u", frames,
           x.nv, x.ni, x.nd);
    return failed ? -1 : validated ? 1 : 2;
  }
};
static DX *renderer = nullptr;
static DX *uiRenderer = nullptr;
extern "C" __declspec(dllexport) int ani_preserve_visual(HWND hwnd,LONG oldX,LONG oldY) {
  try {
    return !renderer || renderer->preserveVisual(hwnd,oldX,oldY);
  } catch (const exception &e) {
    note("epoch-atomic preserve failure %s",e.what());
    return 0;
  }
}
extern "C" __declspec(dllexport) void ani_close() {
  // Avatar replacement/clear must not destroy the independent settings window.
  delete renderer;
  renderer = nullptr;
}
extern "C" __declspec(dllexport) void ani_close_ui() {
  delete uiRenderer;
  uiRenderer = nullptr;
}
extern "C" __declspec(dllexport) void ani_release_surface(u auxiliary, HWND hwnd) {
  DX *context = auxiliary ? uiRenderer : renderer;
  if (context)
    try {
      context->releaseSurface(hwnd);
    } catch (const exception &e) {
      note("surface release failure %s", e.what());
    }
}
extern "C" __declspec(dllexport) int ani_setup_fx(const Image *images,
                                                  u count) {
  try {
    note("--- ANI DX12 start ---");
    auto next = std::make_unique<DX>(count);
    next->install(images, count);
    ani_close();
    renderer = next.release();
    return 1;
  } catch (const exception &e) {
    note("setup failure %s", e.what());
    return 0;
  }
}
extern "C" __declspec(dllexport) int ani_frame(const Frame *x) {
  try {
    check(renderer);
    return renderer->renderChecked(*x);
  } catch (const exception &e) {
    note("frame failure %s", e.what());
    return 0;
  }
}
extern "C" __declspec(dllexport) int ani_capture_prop(const Frame *x,b *rgba,
    size_t bytes,u reference){
  try{
    check(renderer && x && rgba && x->w<=1024 && x->h<=1024 && bytes==size_t(x->w)*x->h*4);
    auto pixels=renderer->propPixels(*x,reference!=0);
    memcpy(rgba,pixels.data(),bytes);
    return 1;
  }catch(const exception &e){
    note("offscreen prop failure %s",e.what());return 0;
  }
}
static DX &ensure(u auxiliary) {
  DX *&context = auxiliary ? uiRenderer : renderer;
  if (!context)
    context = new DX(14, auxiliary != 0);
  return *context;
}
extern "C" __declspec(dllexport) int ani_upload(u auxiliary, UINT64 id,
                                                const b *data, u w, u h) {
  try {
    ensure(auxiliary).uiImage(id, data, w, h);
    return 1;
  } catch (const exception &e) {
    note("upload failure %s", e.what());
    return 0;
  }
}
extern "C" __declspec(dllexport) void ani_free(UINT64 id) {
  for (auto context : {renderer, uiRenderer})
    if (context)
      try {
        context->retire();
        context->atlas.erase(id);
      } catch (...) {
        note("texture release failed");
      }
}
extern "C" __declspec(dllexport) int
ani_present(u auxiliary, HWND hwnd, u w, u h, const GuiVertex *v, u nv,
            const u *i, u ni, const GuiBatch *batch, u n, b *readPixels) {
  try {
    if (auxiliary)
      for (u k = 0; k < n; ++k)
        check(batch[k].tex != UINT64_MAX);
    return ensure(auxiliary).present(hwnd, w, h, v, nv, i, ni, batch, n, readPixels);
  } catch (const exception &e) {
    note("present failure %s", e.what());
    return 0;
  }
}
