// Included inside DX, after Surface and queue helpers. Candidate only.
struct PendingSurface {
  ComPtr<IDXGISwapChain3> swap;
  Res back[2];
};

// Programmatic geometry edge only; ordinary native dragging intentionally moves
// the image with the HWND. Old and new origin are physical client pixels.
bool preserveVisual(HWND hwnd,LONG oldX,LONG oldY) {
  if (!atomicHandoff) return true;
  auto it=surfaces.find(hwnd);
  if (it==surfaces.end() || !it->second.visual || !it->second.composition) return true;
  Surface &s=it->second;
  POINT after{};
  if (!ClientToScreen(hwnd,&after)) return false;
  const auto nx=int64_t(s.offsetX)+oldX-after.x, ny=int64_t(s.offsetY)+oldY-after.y;
  if (nx<LONG_MIN || nx>LONG_MAX || ny<LONG_MIN || ny>LONG_MAX) return false;
  if (nx==s.offsetX && ny==s.offsetY) return true;
  HRESULT hr=s.visual->SetOffsetX(float(nx));
  if (SUCCEEDED(hr)) hr=s.visual->SetOffsetY(float(ny));
  if (SUCCEEDED(hr)) hr=s.composition->Commit();
  if (FAILED(hr)) {
    s.visual->SetOffsetX(float(s.offsetX));
    s.visual->SetOffsetY(float(s.offsetY));
    s.composition->Commit();
    note("epoch-atomic compensation failed HRESULT=%08x",hr);
    return false;
  }
  s.offsetX=LONG(nx); s.offsetY=LONG(ny); s.compensated=true;

  return true;
}

bool handoffBudget(u w,u h,const Surface &s) {
  const UINT64 pixels=UINT64(w)*h, old=UINT64(s.clientW)*s.clientH;
  constexpr UINT64 mib=1024ull*1024;
  if (!w || !h || w>8192 || h>8192 || pixels>24000000ull ||
      old>24000000ull || (pixels+old)*8>384ull*mib) return false;
  ComPtr<IDXGIFactory4> factory;
  ComPtr<IDXGIAdapter3> adapter;
  DXGI_QUERY_VIDEO_MEMORY_INFO info{};
  if (FAILED(CreateDXGIFactory1(IID_PPV_ARGS(&factory))) ||
      FAILED(factory->EnumAdapterByLuid(d->GetAdapterLuid(),IID_PPV_ARGS(&adapter))) ||
      FAILED(adapter->QueryVideoMemoryInfo(0,DXGI_MEMORY_SEGMENT_GROUP_LOCAL,&info))) return false;
  // At most one extra pair, leave 128 MiB of local budget as a hard floor.
  return info.Budget>info.CurrentUsage && info.Budget-info.CurrentUsage>=pixels*8+128*mib;
}

bool prepareChain(u w,u h,PendingSurface &p) {
  ComPtr<IDXGIFactory4> factory;
  ComPtr<IDXGISwapChain1> chain;
  DXGI_SWAP_CHAIN_DESC1 desc{};
  desc.Width=w;desc.Height=h;
  desc.Format=DXGI_FORMAT_R8G8B8A8_UNORM;
  desc.SampleDesc.Count=1;
  desc.BufferUsage=DXGI_USAGE_RENDER_TARGET_OUTPUT;
  desc.BufferCount=2;
  desc.SwapEffect=DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL;
  desc.Scaling=DXGI_SCALING_STRETCH;
  desc.AlphaMode=DXGI_ALPHA_MODE_PREMULTIPLIED;
  HRESULT hr=CreateDXGIFactory1(IID_PPV_ARGS(&factory));
  if (SUCCEEDED(hr)) hr=factory->CreateSwapChainForComposition(q.Get(),&desc,nullptr,&chain);
  if (SUCCEEDED(hr)) hr=chain.As(&p.swap);
  if (SUCCEEDED(hr)) hr=p.swap->GetBuffer(0,IID_PPV_ARGS(&p.back[0]));
  if (SUCCEEDED(hr)) hr=p.swap->GetBuffer(1,IID_PPV_ARGS(&p.back[1]));
  if (FAILED(hr)) note("epoch-atomic prepare failed HRESULT=%08x; old visual retained",hr);
  return SUCCEEDED(hr);
}

// Invoke only after the new swap has a complete rendered + presented buffer
// and its GPU fence is retired. Content and final transform enter the same
// DComp transaction. The old chain stays strongly referenced until commit.
bool commitChain(HWND hwnd,Surface &s,PendingSurface &p,u w,u h,LONG x,LONG y) {
  HRESULT hr=s.visual->SetContent(p.swap.Get());
  if (SUCCEEDED(hr)) hr=s.visual->SetOffsetX(float(x));
  if (SUCCEEDED(hr)) hr=s.visual->SetOffsetY(float(y));
  if (SUCCEEDED(hr)) hr=s.composition->Commit();
  if (FAILED(hr)) {
    s.visual->SetContent(s.swap.Get());
    s.visual->SetOffsetX(float(s.offsetX));
    s.visual->SetOffsetY(float(s.offsetY));
    s.composition->Commit();
    note("epoch-atomic commit failed HRESULT=%08x; old visual retained",hr);
    return false;
  }
  s.swap=std::move(p.swap);
  for(u k=0;k<2;k++) s.back[k]=std::move(p.back[k]);
  s.clientW=w;s.clientH=h;
  s.offsetX=x;s.offsetY=y;
  note("DXGI DirectComposition %ux%u ex=%lx viewport=%s atomic=1",w,h,
       GetWindowLongW(hwnd,GWL_EXSTYLE),uiOnly?"ui":"avatar");
  return true;
}
