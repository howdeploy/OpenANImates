# Optional DirectX 12 renderer for Windows x64

The standard desktop build uses OpenGL. Existing profiles keep using OpenGL.
To include the DirectX 12 option, build from the repository root in an x64
Visual Studio developer prompt with the C++ tools, Windows SDK, Rust MSVC
toolchain, Git and Python 3 installed.

```bat
python tools\build-windows-dx12.py --test
cargo test --locked --release --features desktop --lib
```

Ship openanimates-desktop.exe, openanimates-dx12.exe and ani_direct12.dll
from target/release together with the normal Windows runtime and resources.
The Python build helper stages a copy under target/windows-dx12 and patches
only that copy of eframe 0.31.1. Review the adapter patch when upgrading
eframe. The original OpenGL build has no D3D12 DLL dependency.

## Choosing the renderer

In the engine settings, open Rendering and select the Windows renderer.
Close the app and reopen openanimates-desktop.exe. The launcher waits for
the DX12 sibling and starts the OpenGL app if the files are missing or
the child exits unsuccessfully. For recovery set OPENANIMATES_RENDERER
to opengl for one launch. The other override is dx12.

The profile stores lighting.directx12 (default false) and
lighting.render_quality (0 high, 1 medium, 2 low). High requests 1.5x
supersampling and 4x MSAA, medium 4x MSAA, low 2x MSAA.

## Implementation and checks

The DirectComposition path draws the avatar and egui via D3D12. It uses
compute skinning and morphs, cached mesh data, partial uploads, cropped
render targets, mipmaps, antialiasing, glow and contact shadows. Animation
inputs, avatar files, voices and dialogue are shared with the original app.
The renderer does not require alternative motion libraries.

The build helper's test flag runs the native randomized crop check and DX12
library tests. For a runtime check use the same animated VRM in transparent
and framed modes. Inspect hair edges, materials, foot contact, cast shadows,
dragging, resizing, settings and click-through. Switch back to OpenGL and
verify the active renderer after restart. ANI_DX_VERIFY=1 enables diagnostic
output including a frame capture in the working directory. Hardware support,
driver behavior and performance should be checked on the target machine.
