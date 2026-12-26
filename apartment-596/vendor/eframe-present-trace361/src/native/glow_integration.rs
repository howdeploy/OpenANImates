//! Note that this file contains code very similar to [`super::wgpu_integration`].
//! When making changes to one you often also want to apply it to the other.
//!
//! This is also very complex code, and not very pretty.
//! There is a bunch of improvements we could do,
//! like removing a bunch of `unwraps`.

#![allow(clippy::undocumented_unsafe_blocks)]

use std::{cell::RefCell, num::NonZeroU32, rc::Rc, sync::Arc, time::Instant};

use egui_winit::ActionRequested;
use glow::HasContext as _;
use glutin::{
    config::GlConfig,
    context::NotCurrentGlContext,
    display::GetGlDisplay,
    prelude::{GlDisplay, PossiblyCurrentGlContext},
    surface::GlSurface,
};
use raw_window_handle::HasWindowHandle;
use winit::{
    event_loop::{ActiveEventLoop, EventLoop, EventLoopProxy},
    window::{Window, WindowId},
};

use ahash::{HashMap, HashSet};
use egui::{
    DeferredViewportUiCallback, ImmediateViewport, ViewportBuilder, ViewportClass, ViewportId,
    ViewportIdMap, ViewportIdPair, ViewportInfo, ViewportOutput,
};
#[cfg(feature = "accesskit")]
use egui_winit::accesskit_winit;

use crate::{
    native::epi_integration::EpiIntegration, App, AppCreator, CreationContext, NativeOptions,
    Result, Storage,
};

use super::{
    epi_integration, event_loop_context,
    winit_integration::{create_egui_context, EventResult, UserEvent, WinitApp},
};

// ----------------------------------------------------------------------------
// Types:

pub struct GlowWinitApp<'app> {
    repaint_proxy: Arc<egui::mutex::Mutex<EventLoopProxy<UserEvent>>>,
    app_name: String,
    native_options: NativeOptions,
    running: Option<GlowWinitRunning<'app>>,

    // Note that since this `AppCreator` is FnOnce we are currently unable to support
    // re-initializing the `GlowWinitRunning` state on Android if the application
    // suspends and resumes.
    app_creator: Option<AppCreator<'app>>,
}

/// State that is initialized when the application is first starts running via
/// a Resumed event. On Android this ensures that any graphics state is only
/// initialized once the application has an associated `SurfaceView`.
struct GlowWinitRunning<'app> {
    integration: EpiIntegration,
    app: Box<dyn 'app + App>,

    // These needs to be shared with the immediate viewport renderer, hence the Rc/Arc/RefCells:
    glutin: Rc<RefCell<GlutinWindowContext>>,

    // NOTE: one painter shared by all viewports.
    painter: Rc<RefCell<egui_glow::Painter>>,
    startup_fence377: Option<StartupFence377>,
}

/// This struct will contain both persistent and temporary glutin state.
///
/// Platform Quirks:
/// * Microsoft Windows: requires that we create a window before opengl context.
/// * Android: window and surface should be destroyed when we receive a suspend event. recreate on resume event.
///
/// winit guarantees that we will get a Resumed event on startup on all platforms.
/// * Before Resumed event: `gl_config`, `gl_context` can be created at any time. on windows, a window must be created to get `gl_context`.
/// * Resumed: `gl_surface` will be created here. `window` will be re-created here for android.
/// * Suspended: on android, we drop window + surface.  on other platforms, we don't get Suspended event.
///
/// The setup is divided between the `new` fn and `on_resume` fn. we can just assume that `on_resume` is a continuation of
/// `new` fn on all platforms. only on android, do we get multiple resumed events because app can be suspended.
struct StartupFence377 {
    sync:glow::Fence,
    window_id:WindowId,
    size:[u32;2],
    token:[u64;3],
    armed:Instant,
    retries:u32,
}

/// Narrow private MAIN478 warm-fence eligibility. The renderer separately
/// validates the immutable profile contents/SHA and only then emits a real
/// submitted-frame token; this vendor gate never supplies or fabricates one.
fn ordinary478_fence_slot()->bool{
    #[cfg(not(target_os="windows"))]
    {return false;}
    #[cfg(target_os="windows")]
    {
        use std::{fs,path::{Path,PathBuf},os::windows::fs::MetadataExt};
        fn plain(p:&Path,dir:bool)->bool{
            fs::symlink_metadata(p).ok().is_some_and(|m|!m.file_type().is_symlink()&&m.file_attributes()&0x400==0&&if dir{m.is_dir()}else{m.is_file()})
        }
        fn adjacent(raw:&Path,slot:&Path,name:&str,dir:bool)->Option<()>{
            if !raw.is_absolute()||raw.file_name()?.to_str()?!=name||!plain(raw,dir)||!plain(raw.parent()?,true){return None;}
            if raw.parent()?.canonicalize().ok()?!=slot{return None;}
            (raw.canonicalize().ok()?==slot.join(name)).then_some(())
        }
        let check=||->Option<()>{
            let mode=std::env::var("OPENANI_PERF_MAIN478").ok()?;
            let manual508=mode=="manual";
    let rebase551=match std::env::var("OPENANI_PERF_REBASE551").as_deref(){
        Err(std::env::VarError::NotPresent)=>false,
        Ok("native-both") if manual508&&std::env::var("OPENANI_ROOM_ONLY547").as_deref()==Ok("1")&&std::env::var_os("OPENANIMATES_AVATAR").is_none()=>true,
        _=>return None,
    };
    // Match the app's separate noactor admission; vendor only authorizes
    // a real frame fence, and never admits graphics or creates an ack.
    if rebase551&&["OPENANI_PERF_GARMENT532","OPENANI_PERF_RESIDENT531","OPENANI_PERF_RESIDENT526","OPENANI_PERF_DOMAIN521","OPENANI_PERF_RESIDENT510","OPENANI_PERF_RADICAL501","OPENANI_PERF_GPU_RESIDENT502","OPENANI_PERF_PACK494","OPENANI_PERF_NEAREST496","OPENANI_PERF_GARMENT495","OPENANI_PERF_MAIN478_SCRIPT","OPENANI_PERF_MAIN486_TIMING","OPENANI_PERF_MAIN478_PROOF","OPENANI_PERF_MAIN478_PROOF_SHA"].iter().any(|k|std::env::var_os(k).is_some()){return None;}
            let resident502=matches!(std::env::var("OPENANI_PERF_GPU_RESIDENT502").as_deref(),Ok("proof"|"manual"));
            if manual508&&!rebase551&&(std::env::var("OPENANI_PERF_GPU_RESIDENT502").as_deref()!=Ok("manual")||std::env::var("OPENANI_PERF_RADICAL501").as_deref()!=Ok("legacy257")){return None;}
            let pack=if rebase551||resident502&&std::env::var_os("OPENANI_PERF_PACK494").is_none(){String::from("none")}else{std::env::var("OPENANI_PERF_PACK494").ok()?};
            let nearest=if rebase551{String::from("off")}else{std::env::var("OPENANI_PERF_NEAREST496").ok()?};
            if !rebase551&&std::env::var("OPENANI_PERF_GARMENT495").as_deref()!=Ok("off"){return None;}
            let script=std::env::var("OPENANI_PERF_MAIN478_SCRIPT");
            let timing=std::env::var("OPENANI_PERF_MAIN486_TIMING");
            match (mode.as_str(),pack.as_str(),nearest.as_str()){
                ("manual","none","off") if (resident502||rebase551)&&matches!(script,Err(std::env::VarError::NotPresent))&&matches!(timing,Err(std::env::VarError::NotPresent))=>{},
                ("proof","none","off") if resident502&&script.as_deref()==Ok("1")&&matches!(timing,Err(std::env::VarError::NotPresent))=>{},
                ("proof","proof","proof") if !resident502&&script.as_deref()==Ok("1")&&matches!(timing,Err(std::env::VarError::NotPresent))=>{},
                ("off","off","off")|("on","off","off")|("on","on","on")
                    if matches!(script,Err(std::env::VarError::NotPresent))&&timing.as_deref()==Ok(mode.as_str())=>{
                    let sha=std::env::var("OPENANI_PERF_MAIN478_PROOF_SHA").ok()?;
                    if sha.len()!=64||!sha.bytes().all(|b|b.is_ascii_hexdigit())||std::env::var_os("OPENANI_PERF_MAIN478_PROOF").is_none(){return None;}
                },
                _=>return None,
            }
            match std::env::var("OPENANI_PERF_RESIDENT510").as_deref(){
                Err(std::env::VarError::NotPresent)=>{},
                Ok("manual") if manual508&&resident502&&pack=="none"&&nearest=="off"=>{},
                _=>return None,
            }
            // Match the application's explicit manual Domain521 scope; this
            // authorizes only the existing startup fence, not native quality.
            match std::env::var("OPENANI_PERF_DOMAIN521").as_deref(){
                Err(std::env::VarError::NotPresent)=>{},
                Ok("manual") if manual508&&resident502&&pack=="none"&&nearest=="off"
                    &&std::env::var("OPENANI_PERF_RADICAL501").as_deref()==Ok("legacy257")
                    &&std::env::var_os("OPENANI_PERF_MAIN478_SCRIPT").is_none()
                    &&std::env::var_os("OPENANI_PERF_MAIN486_TIMING").is_none()=>{},
                _=>return None,
            }
            match std::env::var("OPENANI_PERF_RESIDENT526").as_deref(){
                Err(std::env::VarError::NotPresent)=>{},
                Ok("manual") if manual508&&resident502&&pack=="none"&&nearest=="off"
                    &&std::env::var("OPENANI_PERF_RESIDENT510").as_deref()==Ok("manual")
                    &&std::env::var("OPENANI_PERF_DOMAIN521").as_deref()==Ok("manual")=>{},
                _=>return None,
            }
            match std::env::var("OPENANI_PERF_RESIDENT531").as_deref(){
                Err(std::env::VarError::NotPresent)=>{},
                Ok("manual") if manual508&&resident502&&pack=="none"&&nearest=="off"
                    &&std::env::var("OPENANI_PERF_RESIDENT526").as_deref()==Ok("manual")=>{},
                _=>return None,
            }
            match std::env::var("OPENANI_PERF_GARMENT532").as_deref(){
                Err(std::env::VarError::NotPresent)=>{},
                Ok("manual") if manual508&&resident502&&pack=="none"&&nearest=="off"
                    &&std::env::var("OPENANI_PERF_RESIDENT531").as_deref()==Ok("manual")
                    &&std::env::var("OPENANI_PERF_RESIDENT526").as_deref()==Ok("manual")=>{},
                _=>return None,
            }
            const KNOBS:&[(&str,&str)]=&[
                ("OPENANI_PERF_STATIC_PREWARM382","1"),("OPENANI_PERF_STATIC_PREWARM382_PLAY","1"),("OPENANI_PERF_EFRAME_VIEWPORT369","1"),
                ("OPENANI_PERF_NORMAL_WC391","on"),("OPENANI_PERF_ATLAS_RGB8_TRANSPORT384","on"),("OPENANI_PERF_PARALLEL_ASSETS377","3"),
                ("OPENANI_PERF_FACE_EMIT386","fast"),("OPENANI_PERF_FACE_EMIT386_PROMOTE","1"),("OPENANI_LARGE_DEPTH","1"),
                ("OPENANI_SOLID_SHADER","1"),("OPENANI_MATERIAL_SHADER","1"),("OPENANI_PERF_BATH425","on"),("OPENANI_PERF_CANDIDATE329","1"),
                ("OPENANI_PERF_FLIGHT338","1"),("OPENANI_QA_AVATAR_REUSE271","1"),("OPENANI_ROOM_DEPTH_PREPASS","audited271"),
                ("OPENANI_PERF_STARTUP356","1"),("OPENANI_PERF_SCENE_PREP357","1"),("OPENANI_PERF_ASYNC_SPECIALISTS357","1"),
                ("OPENANI_PERF_ASYNC_CACHE358","1"),("OPENANI_PERF_MATERIAL_PREVIEW359","control"),("OPENANI_PERF_DEPTH442","on"),
                ("OPENANIMATES_OPAQUE_ROOM","1")
            ];
            // main.rs may insert these two values before or after vendor
            // initialization. If present they must still match the trial.
            const MAIN_DEFAULTS:&[(&str,&str)]=&[("OPENANIMATES_START_IN_ROOM","1"),("OPENANI_ROOM_TEXTURE_QUALITY","100")];
            const VARS:&[&str]=&["OPENANI_PERF_GARMENT532","OPENANI_PERF_RESIDENT531","OPENANI_PERF_RESIDENT526","OPENANI_PERF_DOMAIN521","OPENANI_PERF_RESIDENT510","OPENANI_PERF_RADICAL501","OPENANI_PERF_GPU_RESIDENT502","OPENANI_PERF_MAIN478","OPENANI_PERF_MAIN478_PROOF","OPENANI_PERF_MAIN478_PROOF_SHA","OPENANI_PERF_MAIN478_SCRIPT","OPENANI_PERF_MAIN486_TIMING","OPENANI_PERF_PACK494","OPENANI_PERF_NEAREST496","OPENANI_PERF_GARMENT495",
                "OPENANI_PERF_COVERAGE466C_PROFILE_SHA","OPENANI_PERF_PREVIEW_CACHE356","OPENANIMATES_PROFILE",
                "OPENANIMATES_ROOM_DIR","OPENANIMATES_AVATAR","OPENANIMATES_ELECTRON","OPENANIMATES_PHONE_DATA_DIR","OPENANI_ROOM_ONLY547","OPENANI_PERF_REBASE551"];
            // The application has independently pinned the private manual
            // room-only intent. This vendor admission authorizes only the real
            // submitted-frame fence/ack, never graphics or readiness itself.
            let room_only=match std::env::var("OPENANI_ROOM_ONLY547").as_deref(){
                Err(std::env::VarError::NotPresent)=>false,
                Ok("1") if manual508&&(resident502||rebase551)&&pack=="none"&&nearest=="off"
                    &&std::env::var_os("OPENANIMATES_AVATAR").is_none()=>true,
                _=>return None,
            };
            for &(key,want) in KNOBS{let want=if rebase551{match key{"OPENANI_PERF_MATERIAL_PREVIEW359"=>"both","OPENANI_PERF_NORMAL_WC391"|"OPENANI_PERF_DEPTH442"=>"off",_=>want}}else{want};if std::env::var(key).ok().as_deref()!=Some(want){return None;}}
            for &(key,want) in MAIN_DEFAULTS{if std::env::var_os(key).is_some()&&std::env::var(key).ok().as_deref()!=Some(want){return None;}}
            if std::env::vars_os().any(|(k,_)|{
                let n=k.to_string_lossy();let name:&str=n.as_ref();name.to_ascii_uppercase().starts_with("OPENANI")&&
                    !KNOBS.iter().chain(MAIN_DEFAULTS).any(|(key,_)|*key==name)&&!VARS.contains(&name)
            }){return None;}
            match std::env::var("OPENANI_PERF_GPU_RESIDENT502").as_deref(){
                Err(std::env::VarError::NotPresent)=>{},
                Ok("manual") if manual508&&std::env::var_os("OPENANI_PERF_MAIN478_SCRIPT").is_none()
                    &&std::env::var_os("OPENANI_PERF_MAIN486_TIMING").is_none()&&std::env::var_os("OPENANI_PERF_PACK494").is_none()
                    &&std::env::var("OPENANI_PERF_NEAREST496").as_deref()==Ok("off")
                    &&std::env::var("OPENANI_PERF_GARMENT495").as_deref()==Ok("off")=>{},
                Ok("proof") if mode=="proof"&&std::env::var("OPENANI_PERF_MAIN478_SCRIPT").as_deref()==Ok("1")
                    &&std::env::var_os("OPENANI_PERF_PACK494").is_none()
                    &&matches!(std::env::var("OPENANI_PERF_NEAREST496").as_deref(),Ok("off")|Err(std::env::VarError::NotPresent))
                    &&matches!(std::env::var("OPENANI_PERF_GARMENT495").as_deref(),Ok("off")|Err(std::env::VarError::NotPresent))=>{},
                _=>return None,
            }
            match std::env::var("OPENANI_PERF_RADICAL501").as_deref(){
                Err(std::env::VarError::NotPresent)=>{},
                Ok("legacy257") if manual508&&resident502=>{},
                Ok("legacy257") if resident502&&mode=="proof"&&std::env::var("OPENANI_PERF_MAIN478_SCRIPT").as_deref()==Ok("1")
                    &&std::env::var_os("OPENANI_PERF_MAIN486_TIMING").is_none()&&std::env::var_os("OPENANI_PERF_PACK494").is_none()
                    &&std::env::var("OPENANI_PERF_NEAREST496").as_deref()==Ok("off")
                    &&std::env::var("OPENANI_PERF_GARMENT495").as_deref()==Ok("off")=>{},
                _=>return None,
            }
            if mode!="on"&&std::env::var("OPENANI_PERF_MAIN486_TIMING").as_deref()!=Ok("off")&&["OPENANI_PERF_MAIN478_PROOF","OPENANI_PERF_MAIN478_PROOF_SHA"].iter().any(|k|std::env::var_os(k).is_some()){return None;}
            let raw_exe=std::env::current_exe().ok()?;
            let raw_slot=raw_exe.parent()?;
            let run=raw_slot.parent()?;
            let tag=run.file_name()?.to_str()?.strip_prefix("Ordinary478-")?;
            let parent=run.parent()?;
            let root=Path::new(r"X:\OfflineQA\Performance280-Lab\Proof");
            if tag.len()!=32||!tag.bytes().all(|x|x.is_ascii_hexdigit())||raw_slot.file_name()?.to_str()?!="Preview356"||
                !raw_slot.is_absolute()||![root,parent,run,raw_slot].iter().all(|p|plain(p,true))||
                parent.canonicalize().ok()?!=root.canonicalize().ok()?{return None;}
            let slot=raw_slot.canonicalize().ok()?;
            if slot.parent()?!=run.canonicalize().ok()?{return None;}
            adjacent(&raw_exe,&slot,"OpenANImates-dev356.exe",false)?;
            for (key,name,dir) in [
                ("OPENANIMATES_PROFILE","openanimates-profile.json",false),("OPENANI_PERF_PREVIEW_CACHE356","PreviewProgramCache356",true),
                ("OPENANIMATES_PHONE_DATA_DIR","PhoneData",true),("TEMP","Temp",true),("TMP","Temp",true)
            ]{adjacent(&PathBuf::from(std::env::var_os(key)?),&slot,name,dir)?;}
            adjacent(&raw_slot.join("coverage466c-profile-pin.json"),&slot,"coverage466c-profile-pin.json",false)?;
            let sha=std::env::var("OPENANI_PERF_COVERAGE466C_PROFILE_SHA").ok()?;
            if sha.len()!=64||!sha.bytes().all(|b|b.is_ascii_hexdigit()){return None;}
            if rebase551{
    if !sha.eq_ignore_ascii_case("B31DB03791830A37F1F052B4AA45E6E9298B907B984C79C07848BE50BE0C46E1"){return None;}
    adjacent(&raw_slot.join("launch-intent.json"),&slot,"launch-intent.json",false)?;
    eprintln!("FENCE382 rebase551 gate=true manual=true avatar_env_absent=true material_both=true actual_submission_required=true");
}
if room_only{eprintln!("FENCE382 room_only547 gate=true manual=true avatar_env_absent=true actual_submission_required=true");}
            Some(())
        };
        check().is_some()
    }
}
fn static_warm382_play_enabled()->bool{
    static ON:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
    *ON.get_or_init(||cfg!(target_os="windows")
        && std::env::var("OPENANI_PERF_STATIC_PREWARM382_PLAY").as_deref()==Ok("1")
        && std::env::var("OPENANI_PERF_STATIC_PREWARM382").as_deref()==Ok("1")
        && std::env::var("OPENANI_PERF_CANDIDATE329").as_deref()==Ok("1")
        && std::env::var("OPENANI_PERF_STARTUP356").as_deref()==Ok("1")
        && std::env::var("OPENANI_PERF_ASYNC_SPECIALISTS357").as_deref()==Ok("1")
        && std::env::var("OPENANI_SOLID_SHADER").as_deref()==Ok("1")
        && (std::env::var("OPENANI_PERF_MATERIAL_PREVIEW359").as_deref()==Ok("control")||(std::env::var("OPENANI_PERF_MATERIAL_PREVIEW359").as_deref()==Ok("both")&&std::env::var("OPENANI_PERF_REBASE551").as_deref()==Ok("native-both")&&ordinary478_fence_slot()))
        && std::env::var_os("OPENANIMATES_OPAQUE_ROOM").is_some()
        && std::env::args_os().any(|a|a=="--game-room")
        && ["OPENANI_VISUAL_QA_OUT","OPENANI_PERF_PREVIEW_PASSIVE359","OPENANI_PERF_PREVIEW_NO_ACTIVATE356",
            "OPENANI_PERF_STATIC_PREWARM382_POSTDOOR","OPENANI_PERF_DOOR_FREEZE380"].iter().all(|k|std::env::var_os(k).is_none())
        && (ordinary478_fence_slot() || std::env::current_exe().ok().and_then(|p|p.canonicalize().ok()).is_some_and(|actual|
            std::path::Path::new("X:\\OfflineQA\\Performance280-Lab\\Preview356\\OpenANImates-dev356.exe")
                .canonicalize().ok()==Some(actual))))
}

fn startup_fence377_enabled()->bool{
    static ON:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
    *ON.get_or_init(||static_warm382_play_enabled() || (viewport369_enabled()
        && std::env::var("OPENANI_PERF_STATIC_PREWARM382").as_deref()==Ok("1")
        && std::env::var("OPENANI_PERF_PREVIEW_PASSIVE359").as_deref()==Ok("1")
        && std::env::var("OPENANI_PERF_MATERIAL_PREVIEW359").as_deref()==Ok("control")
        && std::env::var("OPENANI_PERF_STARTUP356").as_deref()==Ok("1")))
}
struct GlutinWindowContext {
    egui_ctx: egui::Context,

    swap_interval: glutin::surface::SwapInterval,
    gl_config: glutin::config::Config,

    max_texture_side: Option<usize>,

    current_gl_context: Option<glutin::context::PossiblyCurrentContext>,
    active_viewport369: Option<ViewportId>,
    not_current_gl_context: Option<glutin::context::NotCurrentContext>,

    viewports: ViewportIdMap<Viewport>,
    viewport_from_window: HashMap<WindowId, ViewportId>,
    window_from_viewport: ViewportIdMap<WindowId>,

    focused_viewport: Option<ViewportId>,
}

struct Viewport {
    ids: ViewportIdPair,
    class: ViewportClass,
    builder: ViewportBuilder,
    deferred_commands: Vec<egui::viewport::ViewportCommand>,
    info: ViewportInfo,
    actions_requested: HashSet<egui_winit::ActionRequested>,

    /// The user-callback that shows the ui.
    /// None for immediate viewports.
    viewport_ui_cb: Option<Arc<DeferredViewportUiCallback>>,

    // These three live and die together.
    // TODO(emilk): clump them together into one struct!
    gl_surface: Option<glutin::surface::Surface<glutin::surface::WindowSurface>>,
    window: Option<Arc<Window>>,
    egui_winit: Option<egui_winit::State>,
}

// ----------------------------------------------------------------------------

impl<'app> GlowWinitApp<'app> {
    pub fn new(
        event_loop: &EventLoop<UserEvent>,
        app_name: &str,
        native_options: NativeOptions,
        app_creator: AppCreator<'app>,
    ) -> Self {
        profiling::function_scope!();
        Self {
            repaint_proxy: Arc::new(egui::mutex::Mutex::new(event_loop.create_proxy())),
            app_name: app_name.to_owned(),
            native_options,
            running: None,
            app_creator: Some(app_creator),
        }
    }

    #[allow(unsafe_code)]
    fn create_glutin_windowed_context(
        egui_ctx: &egui::Context,
        event_loop: &ActiveEventLoop,
        storage: Option<&dyn Storage>,
        native_options: &mut NativeOptions,
    ) -> Result<(GlutinWindowContext, egui_glow::Painter)> {
        profiling::function_scope!();
        let window_settings = epi_integration::load_window_settings(storage);

        let winit_window_builder = epi_integration::viewport_builder(
            egui_ctx.zoom_factor(),
            event_loop,
            native_options,
            window_settings,
        )
        .with_visible(false); // Start hidden until we render the first frame to fix white flash on startup (https://github.com/emilk/egui/pull/3631)

        let mut glutin_window_context = unsafe {
            GlutinWindowContext::new(egui_ctx, winit_window_builder, native_options, event_loop)?
        };

        // Creates the window - must come before we create our glow context
        glutin_window_context.initialize_window(ViewportId::ROOT, event_loop)?;

        {
            let viewport = &glutin_window_context.viewports[&ViewportId::ROOT];
            let window = viewport.window.as_ref().unwrap(); // Can't fail - we just called `initialize_all_viewports`
            epi_integration::apply_window_settings(window, window_settings);
        }

        let gl = unsafe {
            profiling::scope!("glow::Context::from_loader_function");
            Arc::new(glow::Context::from_loader_function(|s| {
                let s = std::ffi::CString::new(s)
                    .expect("failed to construct C string from string for gl proc address");

                glutin_window_context.get_proc_address(&s)
            }))
        };

        let painter = egui_glow::Painter::new(
            gl,
            "",
            native_options.shader_version,
            native_options.dithering,
        )?;

        Ok((glutin_window_context, painter))
    }

    fn init_run_state(
        &mut self,
        event_loop: &ActiveEventLoop,
    ) -> Result<&mut GlowWinitRunning<'app>> {
        profiling::function_scope!();

        let storage = if let Some(file) = &self.native_options.persistence_path {
            epi_integration::create_storage_with_file(file)
        } else {
            epi_integration::create_storage(
                self.native_options
                    .viewport
                    .app_id
                    .as_ref()
                    .unwrap_or(&self.app_name),
            )
        };

        let egui_ctx = create_egui_context(storage.as_deref());

        let (mut glutin, painter) = Self::create_glutin_windowed_context(
            &egui_ctx,
            event_loop,
            storage.as_deref(),
            &mut self.native_options,
        )?;
        let gl = painter.gl().clone();

        let max_texture_side = painter.max_texture_side();
        glutin.max_texture_side = Some(max_texture_side);
        for viewport in glutin.viewports.values_mut() {
            if let Some(egui_winit) = viewport.egui_winit.as_mut() {
                egui_winit.set_max_texture_side(max_texture_side);
            }
        }

        let painter = Rc::new(RefCell::new(painter));

        let integration = EpiIntegration::new(
            egui_ctx,
            &glutin.window(ViewportId::ROOT),
            &self.app_name,
            &self.native_options,
            storage,
            Some(gl.clone()),
            Some(Box::new({
                let painter = painter.clone();
                move |native| painter.borrow_mut().register_native_texture(native)
            })),
            #[cfg(feature = "wgpu")]
            None,
        );

        {
            let event_loop_proxy = self.repaint_proxy.clone();
            integration
                .egui_ctx
                .set_request_repaint_callback(move |info| {
                    log::trace!("request_repaint_callback: {info:?}");
                    let when = Instant::now() + info.delay;
                    let cumulative_pass_nr = info.current_cumulative_pass_nr;
                    event_loop_proxy
                        .lock()
                        .send_event(UserEvent::RequestRepaint {
                            viewport_id: info.viewport_id,
                            when,
                            cumulative_pass_nr,
                        })
                        .ok();
                });
        }

        #[cfg(feature = "accesskit")]
        {
            let event_loop_proxy = self.repaint_proxy.lock().clone();
            let viewport = glutin.viewports.get_mut(&ViewportId::ROOT).unwrap(); // we always have a root
            if let Viewport {
                window: Some(window),
                egui_winit: Some(egui_winit),
                ..
            } = viewport
            {
                egui_winit.init_accesskit(window, event_loop_proxy);
            }
        }

        if self
            .native_options
            .viewport
            .mouse_passthrough
            .unwrap_or(false)
        {
            if let Err(err) = glutin.window(ViewportId::ROOT).set_cursor_hittest(false) {
                log::warn!("set_cursor_hittest(false) failed: {err}");
            }
        }

        let app_creator = std::mem::take(&mut self.app_creator)
            .expect("Single-use AppCreator has unexpectedly already been taken");

        let app: Box<dyn 'app + App> = {
            // Use latest raw_window_handle for eframe compatibility
            use raw_window_handle::{HasDisplayHandle as _, HasWindowHandle as _};

            let get_proc_address = |addr: &_| glutin.get_proc_address(addr);
            let window = glutin.window(ViewportId::ROOT);
            let cc = CreationContext {
                egui_ctx: integration.egui_ctx.clone(),
                integration_info: integration.frame.info().clone(),
                storage: integration.frame.storage(),
                gl: Some(gl),
                get_proc_address: Some(&get_proc_address),
                #[cfg(feature = "wgpu")]
                wgpu_render_state: None,
                raw_display_handle: window.display_handle().map(|h| h.as_raw()),
                raw_window_handle: window.window_handle().map(|h| h.as_raw()),
            };
            profiling::scope!("app_creator");
            app_creator(&cc).map_err(crate::Error::AppCreation)?
        };

        let glutin = Rc::new(RefCell::new(glutin));

        {
            // Create weak pointers so that we don't keep
            // state alive for too long.
            let glutin = Rc::downgrade(&glutin);
            let painter = Rc::downgrade(&painter);
            let beginning = integration.beginning;

            egui::Context::set_immediate_viewport_renderer(move |egui_ctx, immediate_viewport| {
                if let (Some(glutin), Some(painter)) = (glutin.upgrade(), painter.upgrade()) {
                    render_immediate_viewport(
                        egui_ctx,
                        &glutin,
                        &painter,
                        beginning,
                        immediate_viewport,
                    );
                } else {
                    log::warn!("render_sync_callback called after window closed");
                }
            });
        }

        Ok(self.running.insert(GlowWinitRunning {
            glutin,
            painter,
            integration,
            app,
            startup_fence377:None,
        }))
    }
}

impl WinitApp for GlowWinitApp<'_> {
    fn egui_ctx(&self) -> Option<&egui::Context> {
        self.running.as_ref().map(|r| &r.integration.egui_ctx)
    }

    fn window(&self, window_id: WindowId) -> Option<Arc<Window>> {
        let running = self.running.as_ref()?;
        let glutin = running.glutin.borrow();
        let viewport_id = *glutin.viewport_from_window.get(&window_id)?;
        if let Some(viewport) = glutin.viewports.get(&viewport_id) {
            viewport.window.clone()
        } else {
            None
        }
    }

    fn window_id_from_viewport_id(&self, id: ViewportId) -> Option<WindowId> {
        self.running
            .as_ref()
            .and_then(|r| r.glutin.borrow().window_from_viewport.get(&id).copied())
    }

    fn save(&mut self) {
        log::debug!("WinitApp::save called");
        if let Some(running) = self.running.as_mut() {
            profiling::function_scope!();

            // This is used because of the "save on suspend" logic on Android. Once the application is suspended, there is no window associated to it, which was causing panics when `.window().expect()` was used.
            let window_opt = running.glutin.borrow().window_opt(ViewportId::ROOT);

            running
                .integration
                .save(running.app.as_mut(), window_opt.as_deref());
        }
    }

    fn save_and_destroy(&mut self) {
        if let Some(mut running) = self.running.take() {
            profiling::function_scope!();

            running.integration.save(
                running.app.as_mut(),
                Some(&running.glutin.borrow().window(ViewportId::ROOT)),
            );
            if let Some(pending)=running.startup_fence377.take(){
                let ctx=running.glutin.borrow();
                let valid=ctx.active_viewport369==Some(ViewportId::ROOT)
                    && ctx.viewports.get(&ViewportId::ROOT).is_some_and(|v|v.window.as_ref().is_some_and(|w|w.id()==pending.window_id)
                        && v.gl_surface.as_ref().zip(ctx.current_gl_context.as_ref()).is_some_and(|(s,c)|s.is_current(c)));
                if valid{
                    // SAFETY: pending sync is uniquely taken from this running state;
                    // owning root window/surface and current context were checked above.
                    #[allow(unsafe_code)]
                    let ()=unsafe{running.painter.borrow().gl().delete_sync(pending.sync);};
                }
                eprintln!("FENCE382 shutdown pending=true delete_owned={valid}");
            }
            running.app.on_exit(Some(running.painter.borrow().gl()));
            running.painter.borrow_mut().destroy();
        }
    }

    fn run_ui_and_paint(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
    ) -> Result<EventResult> {
        if let Some(running) = &mut self.running {
            running.run_ui_and_paint(event_loop, window_id)
        } else {
            Ok(EventResult::Wait)
        }
    }

    fn resumed(&mut self, event_loop: &ActiveEventLoop) -> crate::Result<EventResult> {
        log::debug!("Event::Resumed");

        let running = if let Some(running) = &mut self.running {
            // Not the first resume event. Create all outstanding windows.
            running
                .glutin
                .borrow_mut()
                .initialize_all_windows(event_loop);
            running
        } else {
            // First resume event. Create our root window etc.
            self.init_run_state(event_loop)?
        };
        let window_id = running.glutin.borrow().window_from_viewport[&ViewportId::ROOT];
        Ok(EventResult::RepaintNow(window_id))
    }

    fn suspended(&mut self, _: &ActiveEventLoop) -> crate::Result<EventResult> {
        if let Some(running) = &mut self.running {
            if static_warm382_play_enabled() && running.startup_fence377.is_some(){running.cancel_play_warm382("suspend");}
            running.glutin.borrow_mut().on_suspend()?;
        }
        Ok(EventResult::Save)
    }

    fn device_event(
        &mut self,
        _: &ActiveEventLoop,
        _: winit::event::DeviceId,
        event: winit::event::DeviceEvent,
    ) -> crate::Result<EventResult> {
        if let winit::event::DeviceEvent::MouseMotion { delta } = event {
            if let Some(running) = &mut self.running {
                if play_warm382_blocked(&running.integration.egui_ctx){return Ok(EventResult::Wait);}
                let mut glutin = running.glutin.borrow_mut();
                if let Some(viewport) = glutin
                    .focused_viewport
                    .and_then(|viewport| glutin.viewports.get_mut(&viewport))
                {
                    if let Some(egui_winit) = viewport.egui_winit.as_mut() {
                        egui_winit.on_mouse_motion(delta);
                    }

                    if let Some(window) = viewport.window.as_ref() {
                        return Ok(EventResult::RepaintNext(window.id()));
                    }
                }
            }
        }

        Ok(EventResult::Wait)
    }

    fn window_event(
        &mut self,
        _: &ActiveEventLoop,
        window_id: WindowId,
        event: winit::event::WindowEvent,
    ) -> Result<EventResult> {
        if let Some(running) = &mut self.running {
            Ok(running.on_window_event(window_id, &event))
        } else {
            Ok(EventResult::Wait)
        }
    }

    #[cfg(feature = "accesskit")]
    fn on_accesskit_event(&mut self, event: accesskit_winit::Event) -> crate::Result<EventResult> {
        use super::winit_integration;

        if let Some(running) = &self.running {
            let mut glutin = running.glutin.borrow_mut();
            if let Some(viewport_id) = glutin.viewport_from_window.get(&event.window_id).copied() {
                if let Some(viewport) = glutin.viewports.get_mut(&viewport_id) {
                    if let Some(egui_winit) = &mut viewport.egui_winit {
                        return Ok(winit_integration::on_accesskit_window_event(
                            egui_winit,
                            event.window_id,
                            &event.window_event,
                        ));
                    }
                }
            }
        }

        Ok(EventResult::Wait)
    }
}

// MAIN488: aggregate actual native callback/swap wall times for an explicit
// private timing trial only. No scheduling/present/GL behavior is changed.
fn pacing488_enabled()->bool{
    static ON:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
    *ON.get_or_init(||matches!(std::env::var("OPENANI_PERF_MAIN486_TIMING").as_deref(),Ok("off"|"on"))&&ordinary478_fence_slot())
}
fn pacing488_mark(t:&mut [Option<Instant>;8],n:usize){if t[0].is_some(){t[n]=Some(Instant::now());}}
struct Pace488{leg:u64,mode:u64,prev:Option<[Instant;2]>,rows:Vec<[f64;12]>}
thread_local!{static PACE488:std::cell::RefCell<Option<Pace488>>=const{std::cell::RefCell::new(None)};}
fn pacing488_record(token:[u64;3],t:[Option<Instant>;8],context:[f64;2]){
    let [leg,seq,mode]=token;
    if leg>=3||seq>=320||!matches!(mode,1|2)||t.iter().any(Option::is_none){eprintln!("MAIN488 PACE REJECT malformed callback token");return;}
    let time=t.map(Option::unwrap);
    let ms=|a:Instant,b:Instant|b.saturating_duration_since(a).as_secs_f64()*1000.;
    PACE488.with(|state|{
        let mut state=state.borrow_mut();
        if seq==0{*state=Some(Pace488{leg,mode,prev:None,rows:Vec::with_capacity(320)});}
        let Some(batch)=state.as_mut()else{eprintln!("MAIN488 PACE REJECT missing first token");return;};
        if batch.leg!=leg||batch.mode!=mode||batch.rows.len()!=seq as usize{eprintln!("MAIN488 PACE REJECT sequence");*state=None;return;}
        let mut row=[0.;12];
        for i in 0..7{row[i]=ms(time[i],time[i+1]);}
        row[7]=ms(time[0],time[7]);
        if let Some([before,end])=batch.prev{row[8]=ms(before,time[0]);row[9]=ms(end,time[0]);}
        row[10]=context[0];row[11]=context[1];
        batch.prev=Some([time[0],time[7]]);batch.rows.push(row);
        if seq==319{
            let batch=state.take().unwrap();
            let percentile=|i:usize,p:f64|{let start=usize::from(i==8||i==9);let mut v:Vec<f64>=batch.rows[start..].iter().map(|r|r[i]).collect();v.sort_by(f64::total_cmp);v[((v.len()-1) as f64*p).round() as usize]};
            let p50:[f64;12]=std::array::from_fn(|i|percentile(i,0.5));let p90:[f64;12]=std::array::from_fn(|i|percentile(i,0.9));let p99:[f64;12]=std::array::from_fn(|i|percentile(i,0.99));
            eprintln!("MAIN488 PACE leg={leg} mode={mode} samples=320 intervals=319 viewport_skip_enabled={} labels=[pre_ui,ui,prepaint,painter,postpaint,swap,tail,total,start_interval,callback_gap,context_pre,context_post] p50={p50:?} p90={p90:?} p99={p99:?}",viewport369_enabled());
        }
    });
}
// Per-App-update spans are accumulated across all egui passes and associated
// with the same actual measured camera token as the 488 pacing result.
struct Ui489{leg:u64,mode:u64,rows:Vec<[f64;16]>,counts:[u64;7],recomputed:Vec<f64>,cached:Vec<f64>}
thread_local!{static UI489:std::cell::RefCell<Option<Ui489>>=const{std::cell::RefCell::new(None)};}
fn ui489_record(token:[u64;3],app:Option<[u64;22]>,time:[Option<Instant>;8]){
    let [leg,seq,mode]=token;
    let Some(app)=app else{eprintln!("MAIN489 UI REJECT missing App::update spans");return;};
    let (Some(before),Some(after))=(time[1],time[2])else{eprintln!("MAIN489 UI REJECT missing integration interval");return;};
    if leg>=3||seq>=320||!matches!(mode,1|2)||app[1]==0||app[18]==0||app[16]>app[18]||app[17]>app[18]||app[19]>app[17]||app[20]>app[21]{eprintln!("MAIN489 UI REJECT invalid actual counters");return;}
    let ms=|u:u64|u as f64/1000.;
    let mut row=[0.;16];row[0]=ms(app[0]);row[1]=(after.saturating_duration_since(before).as_secs_f64()*1000.-row[0]).max(0.);
    for i in 0..14{row[2+i]=ms(app[2+i]);}
    UI489.with(|state|{
        let mut state=state.borrow_mut();
        if seq==0{*state=Some(Ui489{leg,mode,rows:Vec::with_capacity(320),counts:[0;7],recomputed:Vec::with_capacity(320),cached:Vec::with_capacity(320)});}
        let Some(batch)=state.as_mut()else{eprintln!("MAIN489 UI REJECT missing first token");return;};
        if batch.leg!=leg||batch.mode!=mode||batch.rows.len()!=seq as usize{eprintln!("MAIN489 UI REJECT sequence");*state=None;return;}
        batch.rows.push(row);batch.counts[0]+=app[1];
        for i in 0..6{batch.counts[i+1]+=app[16+i];}
        if app[17]>0{batch.recomputed.push(row[0]);}else{batch.cached.push(row[0]);}
        if seq==319{
            let batch=state.take().unwrap();
            let percentile=|i:usize,p:f64|{let mut v:Vec<f64>=batch.rows.iter().map(|r|r[i]).collect();v.sort_by(f64::total_cmp);v[((v.len()-1) as f64*p).round() as usize]};
            let p50:[f64;16]=std::array::from_fn(|i|percentile(i,0.5));let p90:[f64;16]=std::array::from_fn(|i|percentile(i,0.9));let p99:[f64;16]=std::array::from_fn(|i|percentile(i,0.99));
            let class=|mut v:Vec<f64>|{v.sort_by(f64::total_cmp);let n=v.len();(n,if n==0{None}else{Some(v[((n-1) as f64*0.5).round() as usize])},if n==0{None}else{Some(v[((n-1) as f64*0.9).round() as usize])})};
            let (recomputed,recompute_p50,recompute_p90)=class(batch.recomputed);let (cached,cached_p50,cached_p90)=class(batch.cached);
            eprintln!("MAIN489 UI leg={leg} mode={mode} samples=320 count_labels=[app_passes,pose_early,pose_recomputed,pose_calls,pose_recomputed_early,geometry_recomputed,geometry_calls] counts={:?} recomputed_callbacks={recomputed} cached_callbacks={cached} recomputed_app_p50={recompute_p50:?} recomputed_app_p90={recompute_p90:?} cached_app_p50={cached_p50:?} cached_app_p90={cached_p90:?} labels=[app_total,egui_other,reload_scan,profile_capture,profile_save,room_touch,plan,resident,prepare_view,pose,room_show,desktop_tick,native_input,room_budget,rig_pose_nested,geometry_nested] p50={p50:?} p90={p90:?} p99={p99:?}",batch.counts);
        }
    });
}
// Actual rig and geometry work from all App::update passes in this native
// callback. Capacity bytes and explicit reserve counts are not allocator
// event counters. Nested phase timers are inclusive, not additive.
struct RigPack491{leg:u64,mode:u64,rows:Vec<[f64;34]>,counts:[u64;22],rig:Vec<[f64;24]>,pack:Vec<[f64;10]>}
thread_local!{static RIG_PACK491:std::cell::RefCell<Option<RigPack491>>=const{std::cell::RefCell::new(None)};}
fn rig_pack491_record(token:[u64;3],data:Option<([u64;24],[u64;10],[u64;22])>,app:Option<[u64;22]>){
    let [leg,seq,mode]=token;
    let (Some((rig,pack,counts)),Some(app))=(data,app)else{eprintln!("MAIN491 RIG_PACK REJECT missing actual App data");return;};
    // Fixed-size tuple transport: all three arrays implement Default for egui.
    if leg>=3||seq>=320||!matches!(mode,1|2)||counts[0]<app[17]||counts[10]<app[20]||counts[10]!=counts[11]+counts[12]||counts[21]!=2*counts[12]{
        eprintln!("MAIN491 RIG_PACK REJECT actual work counts");return;
    }
    if (counts[0]==0&&rig.iter().any(|&x|x!=0))||(counts[10]==0&&pack.iter().any(|&x|x!=0)){
        eprintln!("MAIN491 RIG_PACK REJECT zero-work nonzero phase");return;
    }
    let row:[f64;34]=std::array::from_fn(|i|if i<24{rig[i] as f64/1000.}else{pack[i-24] as f64/1000.});
    RIG_PACK491.with(|state|{
        let mut state=state.borrow_mut();
        if seq==0{*state=Some(RigPack491{leg,mode,rows:Vec::with_capacity(320),counts:[0;22],rig:Vec::with_capacity(320),pack:Vec::with_capacity(320)});}
        let Some(batch)=state.as_mut()else{eprintln!("MAIN491 RIG_PACK REJECT missing first token");return;};
        if batch.leg!=leg||batch.mode!=mode||batch.rows.len()!=seq as usize{eprintln!("MAIN491 RIG_PACK REJECT sequence");*state=None;return;}
        batch.rows.push(row);for i in 0..22{batch.counts[i]+=counts[i];}
        if counts[0]>0{batch.rig.push(std::array::from_fn(|i|row[i]));}
        if counts[10]>0{batch.pack.push(std::array::from_fn(|i|row[24+i]));}
        if seq==319{
            let batch=state.take().unwrap();
            if batch.rig.is_empty()||batch.pack.is_empty(){eprintln!("MAIN491 RIG_PACK REJECT no actual rig/pack work");return;}
            fn quant<const N:usize>(rows:&[[f64;N]],p:f64)->[f64;N]{
                std::array::from_fn(|i|{let mut v:Vec<f64>=rows.iter().map(|r|r[i]).collect();v.sort_by(f64::total_cmp);v[((v.len()-1) as f64*p).round() as usize]})
            }
            let p50=quant(&batch.rows,0.5);let p90=quant(&batch.rows,0.9);let p99=quant(&batch.rows,0.99);
            let rig50=quant(&batch.rig,0.5);let rig90=quant(&batch.rig,0.9);let rig99=quant(&batch.rig,0.99);
            let pack50=quant(&batch.pack,0.5);let pack90=quant(&batch.pack,0.9);let pack99=quant(&batch.pack,0.99);
            eprintln!("MAIN491 RIG_PACK leg={leg} mode={mode} samples=320 rig_active={} pack_active={} count_labels=[rig_calls,cpu_faces,gpu_faces,unique_points,rig_parts,input_faces,output_faces,skin_calls,face_capacity_bytes,fragment_capacity_bytes,pack_calls,pack_reused,pack_fresh,vertex_floats,index_count,solid_ranges,blend_ranges,fresh_vertex_capacity_bytes,fresh_index_capacity_bytes,rotated_unique,bounds_points,fresh_vertex_index_reserves] counts={:?} rig_labels=[skeletal,chains,model_meta,mesh_setup_other,base_cloth,garment_nylon,normal_wait,rotation_normals,part_misc,face_emit,final,cert_before,cert_after,gpu_plan,torso_prepare,mesh_setup_total,pose_sum,ordinary_face_emit,simple_face_emit,probe_scan,skin_nested,cloth_nested,garment_nested,nylon_nested] pack_labels=[setup_light,rotate_unique,bounds_classify,pack_setup,sort_alloc,solid_pack,blend_pack,packet_build,shadow_finalize,total] p50={p50:?} p90={p90:?} p99={p99:?} rig_active_p50={rig50:?} rig_active_p90={rig90:?} rig_active_p99={rig99:?} pack_active_p50={pack50:?} pack_active_p90={pack90:?} pack_active_p99={pack99:?}",batch.rig.len(),batch.pack.len(),batch.counts);
        }
    });
}
struct Pack494Batch{leg:u64,arm:u8,world_mode:u64,frames:u64,counts:[u64;8]}
thread_local!{static PACK494_BATCH:std::cell::RefCell<Option<Pack494Batch>>=const{std::cell::RefCell::new(None)};}
fn pack494_record(token:[u64;3],data:Option<[u64;8]>,rig:Option<([u64;24],[u64;10],[u64;22])>){
    let arm=match std::env::var("OPENANI_PERF_PACK494").as_deref(){Ok("off")=>2,Ok("on")=>3,_=>return,};
    let [leg,seq,world_mode]=token;
    let (Some(data),Some((_,_,rig_counts)))=(data,rig)else{eprintln!("PACK494 TIMING REJECT missing actual pack data");return;};
    if leg>=3||seq>=320||(!matches!(world_mode,1|2)||(arm==3&&world_mode!=2))||data[0]!=rig_counts[10]||data[1]>data[0]||data[6]>data[0]||data[7]!=0||
        (arm==2&&data[1..].iter().any(|&x|x!=0)){eprintln!("PACK494 TIMING REJECT actual counts/world mode");return;}
    PACK494_BATCH.with(|state|{
        let mut state=state.borrow_mut();
        if seq==0{*state=Some(Pack494Batch{leg,arm,world_mode,frames:0,counts:[0;8]});}
        let Some(batch)=state.as_mut()else{eprintln!("PACK494 TIMING REJECT missing first token");return;};
        if batch.leg!=leg||batch.arm!=arm||batch.world_mode!=world_mode||batch.frames!=seq{eprintln!("PACK494 TIMING REJECT sequence");*state=None;return;}
        batch.frames+=1;for i in 0..8{batch.counts[i]+=data[i];}
        if seq==319{
            let c=state.take().unwrap().counts;
            eprintln!("PACK494 TIMING leg={leg} arm={} samples=320 calls={} candidate_calls={} planned_faces={} hits={} built={} planned_vertices={} no_plan_calls={} proof_compares={} world_mode={world_mode} world_stock={}",if arm==2{"off"}else{"on"},c[0],c[1],c[2],c[3],c[4],c[5],c[6],c[7],world_mode==1);
        }
    });
}
#[cfg(target_os="windows")] mod doortrace565 { include!("doortrace565.rs"); }
fn present_trace361_frame(viewport: ViewportId) -> Option<u32> {
    if viewport != ViewportId::ROOT { return None; }
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    static FRAME: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    if !*ON.get_or_init(|| cfg!(target_os = "windows")
        && std::env::var("OPENANI_PERF_EFRAME_PRESENT_TRACE361").as_deref() == Ok("1")
        && std::env::var("OPENANI_PERF_PREVIEW_PASSIVE359").as_deref() == Ok("1")
        && std::env::var("OPENANI_PERF_PREVIEW_NO_ACTIVATE356").as_deref() == Ok("1")
        && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_none()
        && std::env::args_os().any(|a| a == "--game-room")
        && std::env::current_exe().ok().is_some_and(|e| e.parent()
            .and_then(|p| p.file_name()).is_some_and(|n| n == "Preview356")))
    { return None; }
    let frame = FRAME.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
    (frame <= 1024).then_some(frame)
}
fn present_trace361_done(frame: Option<u32>, start: Option<std::time::Instant>, op: &str) {
    if let (Some(frame), Some(start)) = (frame,start) {
        let ms = start.elapsed().as_secs_f64() * 1000.0;
        if op == "swap_buffers" || frame <= 8 || ms >= 2.0 {
            eprintln!("PRESENT361 end frame={frame} op={op} wall_ms={ms:.3}");
        }
    }
}

fn play_warm382_blocked(ctx:&egui::Context)->bool{
    static_warm382_play_enabled() && !ctx.data(|d|d.get_temp::<bool>(egui::Id::new("openani.static_prewarm382.play_done")).unwrap_or(false))
}
fn play_warm382_abort(ctx:&egui::Context,reason:&str){
    ctx.data_mut(|d|{
        d.remove_temp::<[u64;3]>(egui::Id::new("openani.static_prewarm382.actual_submission"));
        d.remove_temp::<[u64;3]>(egui::Id::new("openani.static_prewarm382.completed_submission"));
        d.insert_temp(egui::Id::new("openani.static_prewarm382.play_abort"),true);
    });
    ctx.request_repaint();
    eprintln!("FENCE382 interactive cancel reason={reason} original_view_fallback=true");
}

impl GlowWinitRunning<'_> {

    fn cancel_play_warm382(&mut self,reason:&str){
        if let Some(pending)=self.startup_fence377.take(){
            let ctx=self.glutin.borrow();
            let valid=ctx.active_viewport369==Some(ViewportId::ROOT)
                && ctx.viewports.get(&ViewportId::ROOT).is_some_and(|v|v.window.as_ref().is_some_and(|w|w.id()==pending.window_id)
                    && v.gl_surface.as_ref().zip(ctx.current_gl_context.as_ref()).is_some_and(|(s,c)|s.is_current(c)));
            if valid {
                // SAFETY: sync is uniquely owned and its exact root GL context is current.
                #[allow(unsafe_code)]
                let ()=unsafe{self.painter.borrow().gl().delete_sync(pending.sync);};
            }
            // An invalid context is never touched; bounded one sync is reclaimed at context teardown.
            eprintln!("FENCE382 interactive pending cleanup delete_owned={valid}");
        }
        play_warm382_abort(&self.integration.egui_ctx,reason);
    }

    fn run_ui_and_paint(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
    ) -> Result<EventResult> {
        profiling::function_scope!();

        let Some(viewport_id) = self
            .glutin
            .borrow()
            .viewport_from_window
            .get(&window_id)
            .copied()
        else {
            return Ok(EventResult::Wait);
        };

        if let Some(pending)=self.startup_fence377.as_mut(){
            // Diagnostic only: no new GL work, raw input consumption, clear, switch or swap while pending.
            let check=Instant::now();
            let valid={
                let ctx=self.glutin.borrow();
                viewport_id==ViewportId::ROOT && ctx.viewports.len()==1 && pending.window_id==window_id
                    && ctx.active_viewport369==Some(viewport_id)
                    && ctx.viewports.get(&viewport_id).is_some_and(|v|
                        v.window.as_ref().is_some_and(|w|w.id()==window_id && {let size:[u32;2]=w.inner_size().into();size==pending.size})
                        && v.gl_surface.as_ref().zip(ctx.current_gl_context.as_ref()).is_some_and(|(s,c)|s.is_current(c)))
            };
            let check_us=check.elapsed().as_micros();
            if !valid{if static_warm382_play_enabled(){self.cancel_play_warm382("context-or-size");return Ok(EventResult::RepaintAt(window_id,Instant::now()+std::time::Duration::from_millis(16)));}eprintln!("FENCE382 rejected pending context/window changed check_us={check_us}");return Ok(EventResult::Exit);}
            let start=Instant::now();
            // SAFETY: pending sync belongs to the verified current root surface/context;
            // this event-thread poll uses flags=0 and timeout=0, without changing GL state.
            #[allow(unsafe_code)]
            let result=unsafe{self.painter.borrow().gl().client_wait_sync(pending.sync,0,0)};
            let poll_us=start.elapsed().as_micros();
            pending.retries+=1;
            let elapsed=pending.armed.elapsed();
            match result {
                glow::ALREADY_SIGNALED|glow::CONDITION_SATISFIED=>{
                    let done=self.startup_fence377.take().unwrap();
                    let start=Instant::now();
                    // SAFETY: this exact sync just signaled on the verified owning context;
                    // taken from the Option so it cannot be deleted twice.
                    #[allow(unsafe_code)]
                    let ()=unsafe{self.painter.borrow().gl().delete_sync(done.sync);};
                    let id=egui::Id::new("openani.static_prewarm382.completed_submission");
                    let acknowledged=self.integration.egui_ctx.data_mut(|d|if d.get_temp::<[u64;3]>(id).is_none(){d.insert_temp(id,done.token);true}else{false});
                    if !acknowledged{if static_warm382_play_enabled(){self.cancel_play_warm382("duplicate-ack");return Ok(EventResult::RepaintAt(window_id,Instant::now()+std::time::Duration::from_millis(16)));}eprintln!("FENCE382 rejected duplicate completion ACK");return Ok(EventResult::Exit);}
                    eprintln!("FENCE382 signal generation={} stage_token={} actual_routes={} polls={} elapsed_us={} poll_us={poll_us} check_us={check_us} delete_us={}",done.token[0],done.token[1],done.token[2],done.retries,elapsed.as_micros(),start.elapsed().as_micros());
                }
                glow::TIMEOUT_EXPIRED=>{
                    if pending.retries==1||pending.retries%60==0||poll_us>30000{eprintln!("FENCE382 pending generation={} stage_token={} actual_routes={} polls={} elapsed_us={} poll_us={poll_us} check_us={check_us}",pending.token[0],pending.token[1],pending.token[2],pending.retries,elapsed.as_micros());}
                    if elapsed>std::time::Duration::from_secs(120){if static_warm382_play_enabled(){self.cancel_play_warm382("fence-timeout");return Ok(EventResult::RepaintAt(window_id,Instant::now()+std::time::Duration::from_millis(16)));}eprintln!("FENCE382 rejected fence timeout");return Ok(EventResult::Exit);}
                    return Ok(EventResult::RepaintAt(window_id,Instant::now()+std::time::Duration::from_millis(16)));
                }
                _=>{if static_warm382_play_enabled(){self.cancel_play_warm382("client-wait-error");return Ok(EventResult::RepaintAt(window_id,Instant::now()+std::time::Duration::from_millis(16)));}eprintln!("FENCE382 rejected client_wait_sync result={result} poll_us={poll_us}");return Ok(EventResult::Exit);}
            }
        }
        profiling::finish_frame!();

        let mut pace488=[None;8];let mut context488=[0.;2];
        if viewport_id==ViewportId::ROOT&&pacing488_enabled(){pace488[0]=Some(Instant::now());}
        let trace361 = present_trace361_frame(viewport_id);
        let trace368 = trace361.filter(|_| prelude368_enabled());
        let op368 = |op, start| prelude368_end(trace368, op, start);
        let tick368 = || trace368.map(|_| std::time::Instant::now());
        let render_start361 = trace361.map(|_| std::time::Instant::now());
        let mut frame_timer = crate::stopwatch::Stopwatch::new();
        frame_timer.start();

        {
            let glutin = self.glutin.borrow();
            let viewport = &glutin.viewports[&viewport_id];
            let is_immediate = viewport.viewport_ui_cb.is_none();
            if is_immediate && viewport_id != ViewportId::ROOT {
                // This will only happen if this is an immediate viewport.
                // That means that the viewport cannot be rendered by itself and needs his parent to be rendered.
                if let Some(parent_viewport) = glutin.viewports.get(&viewport.ids.parent) {
                    if let Some(window) = parent_viewport.window.as_ref() {
                        return Ok(EventResult::RepaintNext(window.id()));
                    }
                }
                return Ok(EventResult::Wait);
            }
        }

        let raw368=tick368();
        let (raw_input, viewport_ui_cb) = {
            let mut glutin = self.glutin.borrow_mut();
            let egui_ctx = glutin.egui_ctx.clone();
            let Some(viewport) = glutin.viewports.get_mut(&viewport_id) else {
                return Ok(EventResult::Wait);
            };
            let Some(window) = viewport.window.as_ref() else {
                return Ok(EventResult::Wait);
            };
            let viewport368=tick368();
            egui_winit::update_viewport_info(&mut viewport.info, &egui_ctx, window, false);
            op368("viewport_info", viewport368);

            let Some(egui_winit) = viewport.egui_winit.as_mut() else {
                return Ok(EventResult::Wait);
            };
            let take368=tick368();
            let mut raw_input = egui_winit.take_egui_input(window);
            op368("take_raw_input", take368);
            let viewport_ui_cb = viewport.viewport_ui_cb.clone();

            let pre368=tick368();
            self.integration.pre_update();
            op368("integration_pre_update", pre368);

            raw_input.time = Some(self.integration.beginning.elapsed().as_secs_f64());
            raw_input.viewports = glutin
                .viewports
                .iter()
                .map(|(id, viewport)| (*id, viewport.info.clone()))
                .collect();

            (raw_input, viewport_ui_cb)
        };

        op368("raw_input_total", raw368);
        let color368=tick368();
        let clear_color = self
            .app
            .clear_color(&self.integration.egui_ctx.style().visuals);

        op368("clear_color", color368);
        let has_many_viewports = self.glutin.borrow().viewports.len() > 1;
        let clear_before_update = !has_many_viewports; // HACK: for some reason, an early clear doesn't "take" on Mac with multiple viewports.

        if clear_before_update {
            // clear before we call update, so users can paint between clear-color and egui windows:

            let mut glutin = self.glutin.borrow_mut();
            let GlutinWindowContext {
                viewports,
                current_gl_context,
                not_current_gl_context,
                active_viewport369,
                ..
            } = &mut *glutin;
            let viewport = &viewports[&viewport_id];
            let Some(window) = viewport.window.as_ref() else {
                return Ok(EventResult::Wait);
            };
            let Some(gl_surface) = viewport.gl_surface.as_ref() else {
                return Ok(EventResult::Wait);
            };

            let size368=tick368();
            let screen_size_in_pixels: [u32; 2] = window.inner_size().into();
            op368("pre_window_inner_size", size368);

            {
                frame_timer.pause();
                let ctx488=pace488[0].map(|_|Instant::now());
                change_gl_context368(current_gl_context, not_current_gl_context, active_viewport369, viewport_id, gl_surface, trace368, "pre");
                if let Some(t)=ctx488{context488[0]=t.elapsed().as_secs_f64()*1000.;}
                frame_timer.resume();
            }

            let clear368=tick368();
            self.painter
                .borrow()
                .clear(screen_size_in_pixels, clear_color);
            op368("pre_painter_clear", clear368);
        }

        // ------------------------------------------------------------
        // The update function, which could call immediate viewports,
        // so make sure we don't hold any locks here required by the immediate viewports rendeer.

        let update368=tick368();
        op368("before_integration_update", render_start361.filter(|_|trace368.is_some()));
        let app489_id=egui::Id::new("openani.timing489.app_spans");
        let rig491_id=egui::Id::new("openani.timing491.rig_pack");
        let pack494_id=egui::Id::new("openani.timing494.pack");
        if pace488[0].is_some(){self.integration.egui_ctx.data_mut(|d|{d.remove_temp::<[u64;22]>(app489_id);d.remove_temp::<([u64;24],[u64;10],[u64;22])>(rig491_id);d.remove_temp::<[u64;8]>(pack494_id);});}
        pacing488_mark(&mut pace488,1);
        #[cfg(target_os="windows")] if viewport_id==ViewportId::ROOT{doortrace565::event("doortrace565-native.tsv","app_begin",[self.integration.egui_ctx.cumulative_pass_nr() as u64,0,0,0,0,0,0,0]);}
        let full_output =
            self.integration
                .update_traced368(self.app.as_mut(), viewport_ui_cb.as_deref(), raw_input, trace368);
        #[cfg(target_os="windows")] if viewport_id==ViewportId::ROOT{doortrace565::event("doortrace565-native.tsv","app_end",[self.integration.egui_ctx.cumulative_pass_nr() as u64,0,0,0,0,0,0,0]);}
        op368("integration_update_total", update368);
        pacing488_mark(&mut pace488,2);
        let app489=if pace488[0].is_some(){self.integration.egui_ctx.data_mut(|d|d.remove_temp::<[u64;22]>(app489_id))}else{None};
        let rig491=if pace488[0].is_some(){self.integration.egui_ctx.data_mut(|d|d.remove_temp::<([u64;24],[u64;10],[u64;22])>(rig491_id))}else{None};
        let pack494=if pace488[0].is_some(){self.integration.egui_ctx.data_mut(|d|d.remove_temp::<[u64;8]>(pack494_id))}else{None};

        // ------------------------------------------------------------

        let Self {
            integration,
            app,
            glutin,
            painter,
            startup_fence377,
            ..
        } = self;

        let mut glutin = glutin.borrow_mut();
        let mut painter = painter.borrow_mut();

        let egui::FullOutput {
            platform_output,
            textures_delta,
            shapes,
            pixels_per_point,
            viewport_output,
        } = full_output;

        glutin.remove_viewports_not_in(&viewport_output);
        let fence_single377=viewport_id==ViewportId::ROOT && glutin.viewports.len()==1;

        let GlutinWindowContext {
            viewports,
            current_gl_context,
            not_current_gl_context,
            active_viewport369,
            ..
        } = &mut *glutin;

        let Some(viewport) = viewports.get_mut(&viewport_id) else {
            return Ok(EventResult::Wait);
        };

        viewport.info.events.clear(); // they should have been processed
        let window = viewport.window.clone().unwrap();
        let gl_surface = viewport.gl_surface.as_ref().unwrap();
        let egui_winit = viewport.egui_winit.as_mut().unwrap();

        egui_winit.handle_platform_output(&window, platform_output);

        let clipped_primitives = integration.egui_ctx.tessellate(shapes, pixels_per_point);

        {
            // We may need to switch contexts again, because of immediate viewports:
            frame_timer.pause();
            let ctx488=pace488[0].map(|_|Instant::now());
            change_gl_context368(current_gl_context, not_current_gl_context, active_viewport369, viewport_id, gl_surface, trace368, "post");
            if let Some(t)=ctx488{context488[1]=t.elapsed().as_secs_f64()*1000.;}
            frame_timer.resume();
        }

        let screen_size_in_pixels: [u32; 2] = window.inner_size().into();

        if !clear_before_update {
            painter.clear(screen_size_in_pixels, clear_color);
        }

        pacing488_mark(&mut pace488,3);
        let direct563_frame_id=egui::Id::new("openani.direct563.root_frame");
        let direct563_fault_id=egui::Id::new("openani.direct563.fault");
        let direct563_stale=integration.egui_ctx.data_mut(|d|{
            let a=d.remove_temp::<u64>(direct563_frame_id).is_some();
            let b=d.remove_temp::<u64>(direct563_fault_id).is_some();a||b
        });
        static DIRECT563_BRIDGE:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
        let direct563_bridge=*DIRECT563_BRIDGE.get_or_init(||ordinary478_fence_slot()
            &&std::env::current_exe().ok().and_then(|e|e.parent().map(|p|p.join("launch-intent.json"))).and_then(|p|std::fs::read_to_string(p).ok()).is_some_and(|s|s.chars().filter(|c|!c.is_ascii_whitespace()).collect::<String>().contains("\"direct563_vendor_skip_swap\":true")));
        let direct563_root=if !direct563_stale&&fence_single377&&direct563_bridge
            &&screen_size_in_pixels==[1920,1080]&&*active_viewport369==Some(viewport_id)
            &&current_gl_context.as_ref().is_some_and(|c|gl_surface.is_current(c))
            &&startup_fence377.is_none(){
            static GENERATION:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(1);
            let n=GENERATION.fetch_add(1,std::sync::atomic::Ordering::Relaxed);
            integration.egui_ctx.data_mut(|d|d.insert_temp(direct563_frame_id,n));Some(n)
        }else{None};
        #[cfg(target_os="windows")] if viewport_id==ViewportId::ROOT{doortrace565::event("doortrace565-native.tsv","paint_begin",[integration.egui_ctx.cumulative_pass_nr() as u64,direct563_root.unwrap_or(0),window.has_focus() as u64,doortrace565::tri(window.is_minimized()),doortrace565::tri(window.is_visible()),0,0,0]);}
        let paint361 = trace361.map(|_| std::time::Instant::now());
        painter.paint_and_update_textures(
            screen_size_in_pixels,
            pixels_per_point,
            &clipped_primitives,
            &textures_delta,
        );
        #[cfg(target_os="windows")] if viewport_id==ViewportId::ROOT{doortrace565::event("doortrace565-native.tsv","paint_end",[integration.egui_ctx.cumulative_pass_nr() as u64,direct563_root.unwrap_or(0),window.has_focus() as u64,doortrace565::tri(window.is_minimized()),doortrace565::tri(window.is_visible()),0,0,0]);}
        present_trace361_done(trace361, paint361, "egui_painter_and_textures");
        pacing488_mark(&mut pace488,4);
        let (direct563_echo,direct563_fault)=integration.egui_ctx.data_mut(|d|(
            d.remove_temp::<u64>(direct563_frame_id),d.remove_temp::<u64>(direct563_fault_id)));
        let direct563_skip=direct563_stale||direct563_echo!=direct563_root||direct563_fault.is_some();
        if direct563_skip{
            #[cfg(target_os="windows")] if viewport_id==ViewportId::ROOT{doortrace565::event("doortrace565-native.tsv","swap_suppressed",[integration.egui_ctx.cumulative_pass_nr() as u64,direct563_root.unwrap_or(0),window.has_focus() as u64,doortrace565::tri(window.is_minimized()),doortrace565::tri(window.is_visible()),0,0,0]);}
            eprintln!("DIRECT563 SWAP_SUPPRESSED generation={direct563_root:?} fault={direct563_fault:?} echoed={direct563_echo:?} no_present=true");
        }
        if !direct563_skip&&startup_fence377_enabled(){
            let token=integration.egui_ctx.data_mut(|d|d.remove_temp::<[u64;3]>(egui::Id::new("openani.static_prewarm382.actual_submission")));
            if let Some(token)=token {
                if token[0]==0 || !fence_single377 || startup_fence377.is_some()
                    || *active_viewport369!=Some(viewport_id)
                    || !current_gl_context.as_ref().is_some_and(|c|gl_surface.is_current(c)){
                    if static_warm382_play_enabled(){play_warm382_abort(&integration.egui_ctx,"invalid-arm");}else{eprintln!("FENCE382 rejected arm invalid root/context/token");return Ok(EventResult::Exit);}
                }else{
                let start=Instant::now();
                // SAFETY: single owned root surface/current context and a fresh actual
                // submitted-frame token were checked immediately above, after real paint.
                #[allow(unsafe_code)]
                let sync=match unsafe{painter.gl().fence_sync(glow::SYNC_GPU_COMMANDS_COMPLETE,0)}{
                    Ok(s)=>Some(s),Err(err)=>{if static_warm382_play_enabled(){play_warm382_abort(&integration.egui_ctx,"fence-create");None}else{eprintln!("FENCE382 rejected create {err}");return Ok(EventResult::Exit);}}
                };
                if let Some(sync)=sync{
                let issue_us=start.elapsed().as_micros();
                let start=Instant::now();
                // SAFETY: same verified context is still current on this event thread;
                // the preceding fence was successfully created and no context change occurred.
                #[allow(unsafe_code)]
                let ()=unsafe{painter.gl().flush();};
                let flush_us=start.elapsed().as_micros();
                *startup_fence377=Some(StartupFence377{sync,window_id,size:screen_size_in_pixels,token,armed:Instant::now(),retries:0});
                eprintln!("FENCE382 arm generation={} stage_token={} actual_routes={} issue_us={issue_us} flush_us={flush_us}",token[0],token[1],token[2]);
                }
                }
            }
        }
        let tail361 = trace361.map(|_| std::time::Instant::now());
        if !direct563_skip {
            for action in viewport.actions_requested.drain() {
                match action {
                    ActionRequested::Screenshot(user_data) => {
                        let screenshot = painter.read_screen_rgba(screen_size_in_pixels);
                        egui_winit
                            .egui_input_mut()
                            .events
                            .push(egui::Event::Screenshot {
                                viewport_id,
                                user_data,
                                image: screenshot.into(),
                            });
                    }
                    ActionRequested::Cut => {
                        egui_winit.egui_input_mut().events.push(egui::Event::Cut);
                    }
                    ActionRequested::Copy => {
                        egui_winit.egui_input_mut().events.push(egui::Event::Copy);
                    }
                    ActionRequested::Paste => {
                        if let Some(contents) = egui_winit.clipboard_text() {
                            let contents = contents.replace("\r\n", "\n");
                            if !contents.is_empty() {
                                egui_winit
                                    .egui_input_mut()
                                    .events
                                    .push(egui::Event::Paste(contents));
                            }
                        }
                    }
                }
            }

            let post361 = trace361.map(|_| std::time::Instant::now());
            integration.post_rendering(&window);
            present_trace361_done(trace361, post361, "post_rendering_window");
        }
        present_trace361_done(trace361, tail361, "post_painter_actions_and_window");
        if !direct563_skip {
            // vsync - don't count as frame-time:
            frame_timer.pause();
            profiling::scope!("swap_buffers");
            let context = current_gl_context
                .as_ref()
                .ok_or(egui_glow::PainterError::from(
                    "failed to get current context to swap buffers".to_owned(),
                ))?;

            if let Some(frame)=trace361{eprintln!("PRESENT361 begin frame={frame} op=swap_buffers");}
            let swap361=trace361.map(|_| std::time::Instant::now());
            pacing488_mark(&mut pace488,5);
            #[cfg(target_os="windows")] if viewport_id==ViewportId::ROOT{doortrace565::event("doortrace565-native.tsv","swap_begin",[integration.egui_ctx.cumulative_pass_nr() as u64,direct563_root.unwrap_or(0),window.has_focus() as u64,doortrace565::tri(window.is_minimized()),doortrace565::tri(window.is_visible()),0,0,0]);}
            let result361=gl_surface.swap_buffers(context);
            #[cfg(target_os="windows")] if viewport_id==ViewportId::ROOT{doortrace565::event("doortrace565-native.tsv","swap_end",[integration.egui_ctx.cumulative_pass_nr() as u64,direct563_root.unwrap_or(0),window.has_focus() as u64,doortrace565::tri(window.is_minimized()),doortrace565::tri(window.is_visible()),result361.is_ok() as u64,0,0]);}
            pacing488_mark(&mut pace488,6);
            present_trace361_done(trace361, swap361, "swap_buffers");
            result361?;
            frame_timer.resume();
        }

        // give it time to settle:
        #[cfg(feature = "__screenshot")]
        if !direct563_skip && integration.egui_ctx.cumulative_pass_nr() == 2 {
            if let Ok(path) = std::env::var("EFRAME_SCREENSHOT_TO") {
                save_screenshot_and_exit(&path, &painter, screen_size_in_pixels);
            }
        }

        let output361=trace361.map(|_| std::time::Instant::now());
        glutin.handle_viewport_output(event_loop, &integration.egui_ctx, &viewport_output);
        present_trace361_done(trace361, output361, "viewport_output");
        integration.report_frame_time(frame_timer.total_time_sec()); // don't count auto-save time as part of regular frame time
        let save361=trace361.map(|_| std::time::Instant::now());
        integration.maybe_autosave(app.as_mut(), Some(&window));
        present_trace361_done(trace361, save361, "autosave");
        present_trace361_done(trace361, render_start361, "root_frame_total");
        pacing488_mark(&mut pace488,7);
        if pace488[0].is_some(){
            let id=egui::Id::new("openani.timing488.actual_callback");
            if let Some(token)=integration.egui_ctx.data_mut(|d|d.remove_temp::<[u64;3]>(id)){pack494_record(token,pack494,rig491);rig_pack491_record(token,rig491,app489);ui489_record(token,app489,pace488);pacing488_record(token,pace488,context488);}
        }

        if window.is_minimized() == Some(true) {
            // On Mac, a minimized Window uses up all CPU:
            // https://github.com/emilk/egui/issues/325
            profiling::scope!("minimized_sleep");
            std::thread::sleep(std::time::Duration::from_millis(10));
        }

        if direct563_skip || integration.should_close() {
            Ok(EventResult::Exit)
        } else {
            Ok(EventResult::Wait)
        }
    }

    fn on_window_event(
        &mut self,
        window_id: WindowId,
        event: &winit::event::WindowEvent,
    ) -> EventResult {
        if static_warm382_play_enabled(){
            if let Some(pending)=self.startup_fence377.as_ref(){
                let cancel=if window_id!=pending.window_id{true}else{match event{
                    winit::event::WindowEvent::Resized(size)=>[size.width,size.height]!=pending.size,
                    winit::event::WindowEvent::ScaleFactorChanged{..}|winit::event::WindowEvent::CloseRequested|
                    winit::event::WindowEvent::Destroyed=>true,
                    _=>false,
                }};
                if cancel {self.cancel_play_warm382("native-window-change");}
                else if matches!(event,winit::event::WindowEvent::Resized(_)){
                    return EventResult::RepaintAt(window_id,Instant::now()+std::time::Duration::from_millis(16));
                }
            }
            // No gameplay keyboard/pointer queue while the actual loading overlay is held.
            // Native titlebar close, resize, scale, focus and OS window events continue normally.
            if play_warm382_blocked(&self.integration.egui_ctx) && matches!(event,
                winit::event::WindowEvent::KeyboardInput{..}|winit::event::WindowEvent::MouseInput{..}|
                winit::event::WindowEvent::MouseWheel{..}|winit::event::WindowEvent::CursorMoved{..}|
                winit::event::WindowEvent::Touch(_)|winit::event::WindowEvent::Ime(_)){
                return EventResult::RepaintAt(window_id,Instant::now()+std::time::Duration::from_millis(16));
            }
        }else if let Some(pending)=self.startup_fence377.as_ref(){
            if window_id!=pending.window_id{
                eprintln!("FENCE382 rejected unrelated window event while pending");return EventResult::Exit;
            }
            match event{
                winit::event::WindowEvent::Resized(size)=>{
                    if [size.width,size.height]!=pending.size{
                        eprintln!("FENCE382 rejected resize during pending");return EventResult::Exit;
                    }
                    // A redundant exact-size event must not call glutin.resize while pending.
                    return EventResult::RepaintAt(window_id,Instant::now()+std::time::Duration::from_millis(16));
                }
                winit::event::WindowEvent::ScaleFactorChanged{..}|winit::event::WindowEvent::Focused(true)=>{
                    eprintln!("FENCE382 rejected scale/focus changed during pending");return EventResult::Exit;
                }
                winit::event::WindowEvent::CloseRequested=>{
                    eprintln!("FENCE382 rejected close while pending");return EventResult::Exit;
                }
                _=>{}
            }
        }
        let mut glutin = self.glutin.borrow_mut();
        let viewport_id = glutin.viewport_from_window.get(&window_id).copied();

        // On Windows, if a window is resized by the user, it should repaint synchronously, inside the
        // event handler.
        //
        // If this is not done, the compositor will assume that the window does not want to redraw,
        // and continue ahead.
        //
        // In eframe's case, that causes the window to rapidly flicker, as it struggles to deliver
        // new frames to the compositor in time.
        //
        // The flickering is technically glutin or glow's fault, but we should be responding properly
        // to resizes anyway, as doing so avoids dropping frames.
        //
        // See: https://github.com/emilk/egui/issues/903
        let mut repaint_asap = false;

        match event {
            winit::event::WindowEvent::Focused(new_focused) => {
                glutin.focused_viewport = new_focused.then(|| viewport_id).flatten();
            }

            winit::event::WindowEvent::Resized(physical_size) => {
                // Resize with 0 width and height is used by winit to signal a minimize event on Windows.
                // See: https://github.com/rust-windowing/winit/issues/208
                // This solves an issue where the app would panic when minimizing on Windows.
                if 0 < physical_size.width && 0 < physical_size.height {
                    if let Some(viewport_id) = viewport_id {
                        repaint_asap = true;
                        glutin.resize(viewport_id, *physical_size);
                    }
                }
            }

            winit::event::WindowEvent::CloseRequested => {
                if viewport_id == Some(ViewportId::ROOT) && self.integration.should_close() {
                    log::debug!(
                        "Received WindowEvent::CloseRequested for main viewport - shutting down."
                    );
                    return EventResult::Exit;
                }

                log::debug!("Received WindowEvent::CloseRequested for viewport {viewport_id:?}");

                if let Some(viewport_id) = viewport_id {
                    if let Some(viewport) = glutin.viewports.get_mut(&viewport_id) {
                        // Tell viewport it should close:
                        viewport.info.events.push(egui::ViewportEvent::Close);

                        // We may need to repaint both us and our parent to close the window,
                        // and perhaps twice (once to notice the close-event, once again to enforce it).
                        // `request_repaint_of` does a double-repaint though:
                        self.integration.egui_ctx.request_repaint_of(viewport_id);
                        self.integration
                            .egui_ctx
                            .request_repaint_of(viewport.ids.parent);
                    }
                }
            }

            winit::event::WindowEvent::Destroyed => {
                log::debug!(
                    "Received WindowEvent::Destroyed for viewport {:?}",
                    viewport_id
                );
                if viewport_id == Some(ViewportId::ROOT) {
                    return EventResult::Exit;
                } else {
                    return EventResult::Wait;
                }
            }

            _ => {}
        }

        if self.integration.should_close() {
            return EventResult::Exit;
        }

        let mut event_response = egui_winit::EventResponse {
            consumed: false,
            repaint: false,
        };
        if let Some(viewport_id) = viewport_id {
            if let Some(viewport) = glutin.viewports.get_mut(&viewport_id) {
                if let (Some(window), Some(egui_winit)) =
                    (&viewport.window, &mut viewport.egui_winit)
                {
                    event_response = self.integration.on_window_event(window, egui_winit, event);
                }
            } else {
                log::trace!("Ignoring event: no viewport for {viewport_id:?}");
            }
        } else {
            log::trace!("Ignoring event: no viewport_id");
        }

        if event_response.repaint {
            if repaint_asap {
                EventResult::RepaintNow(window_id)
            } else {
                EventResult::RepaintNext(window_id)
            }
        } else {
            EventResult::Wait
        }
    }
}

fn prelude368_enabled() -> bool {
    static ON:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("OPENANI_PERF_EFRAME_PRELUDE368").as_deref()==Ok("1"))
}
fn prelude368_end(frame:Option<u32>, op:&str, start:Option<std::time::Instant>){
    super::epi_integration::prelude368_end(frame,op,start);
}
fn viewport369_enabled()->bool {
    static ON:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
    *ON.get_or_init(|| (static_warm382_play_enabled() && std::env::var("OPENANI_PERF_EFRAME_VIEWPORT369_PLAY").as_deref()==Ok("1")) || (cfg!(target_os="windows")
        && std::env::var("OPENANI_PERF_EFRAME_VIEWPORT369").as_deref()==Ok("1")
        && std::env::var("OPENANI_PERF_PREVIEW_NO_ACTIVATE356").as_deref()==Ok("1")
        && std::env::var("OPENANI_PERF_EFRAME_PRELUDE368").as_deref()==Ok("1")
        && std::env::var("OPENANI_PERF_EFRAME_PRESENT_TRACE361").as_deref()==Ok("1")))
}
fn report_viewport369(stage:&str,viewport:ViewportId,skip:bool){
    static SKIP:std::sync::atomic::AtomicU32=std::sync::atomic::AtomicU32::new(0);
    static SWITCH:std::sync::atomic::AtomicU32=std::sync::atomic::AtomicU32::new(0);
    if !viewport369_enabled(){return}
    let count=if skip {SKIP.fetch_add(1,std::sync::atomic::Ordering::Relaxed)}else{SWITCH.fetch_add(1,std::sync::atomic::Ordering::Relaxed)};
    if count<8 {eprintln!("VIEWPORT369 stage={stage} viewport={viewport:?} skip={skip} count={}",count+1);}
}
fn change_gl_context(
    current_gl_context: &mut Option<glutin::context::PossiblyCurrentContext>,
    not_current_gl_context: &mut Option<glutin::context::NotCurrentContext>,
    active_viewport369: &mut Option<ViewportId>,
    viewport_id: ViewportId,
    gl_surface: &glutin::surface::Surface<glutin::surface::WindowSurface>,
) {
    change_gl_context368(current_gl_context,not_current_gl_context,active_viewport369,viewport_id,gl_surface,None,"other");
}
fn change_gl_context368(
    current_gl_context: &mut Option<glutin::context::PossiblyCurrentContext>,
    not_current_gl_context: &mut Option<glutin::context::NotCurrentContext>,
    active_viewport369: &mut Option<ViewportId>,
    viewport_id: ViewportId,
    gl_surface: &glutin::surface::Surface<glutin::surface::WindowSurface>,
    trace368: Option<u32>,
    stage368: &str,
) {
    profiling::function_scope!();

    if viewport369_enabled() && *active_viewport369==Some(viewport_id) {
        if let Some(bound)=current_gl_context.as_ref() {
            if gl_surface.is_current(bound) {
                report_viewport369(stage368,viewport_id,true);
                return;
            }
        }
    }
    // Off: retain pinned behavior. On non-Windows, unchanged platform early-out.
    if !cfg!(target_os = "windows") {
        // According to https://github.com/emilk/egui/issues/4289
        // we cannot do this early-out on Windows.
        // TODO(emilk): optimize context switching on Windows too.
        // See https://github.com/emilk/egui/issues/4173

        if let Some(current_gl_context) = current_gl_context {
            profiling::scope!("is_current");
            if gl_surface.is_current(current_gl_context) {
                return; // Early-out to save a lot of time.
            }
        }
    }

    *active_viewport369=None;
    report_viewport369(stage368,viewport_id,false);
    let not_current = if let Some(not_current_context) = not_current_gl_context.take() {
        not_current_context
    } else {
        profiling::scope!("make_not_current");
        let unbind368=trace368.map(|_|std::time::Instant::now());
        let context368=current_gl_context
            .take()
            .unwrap()
            .make_not_current()
            .unwrap();
        prelude368_end(trace368,if stage368=="pre"{"pre_make_not_current"}else{"post_make_not_current"},unbind368);
        context368
    };

    profiling::scope!("make_current");
    let bind368=trace368.map(|_|std::time::Instant::now());
    *current_gl_context = Some(not_current.make_current(gl_surface).unwrap());
    *active_viewport369=Some(viewport_id);
    prelude368_end(trace368,if stage368=="pre"{"pre_make_current"}else{"post_make_current"},bind368);
}

impl GlutinWindowContext {
    #[allow(unsafe_code)]
    unsafe fn new(
        egui_ctx: &egui::Context,
        viewport_builder: ViewportBuilder,
        native_options: &NativeOptions,
        event_loop: &ActiveEventLoop,
    ) -> Result<Self> {
        profiling::function_scope!();

        // There is a lot of complexity with opengl creation,
        // so prefer extensive logging to get all the help we can to debug issues.

        use glutin::prelude::*;
        // convert native options to glutin options
        let hardware_acceleration = match native_options.hardware_acceleration {
            crate::HardwareAcceleration::Required => Some(true),
            crate::HardwareAcceleration::Preferred => None,
            crate::HardwareAcceleration::Off => Some(false),
        };
        let swap_interval = if native_options.vsync {
            glutin::surface::SwapInterval::Wait(NonZeroU32::MIN)
        } else {
            glutin::surface::SwapInterval::DontWait
        };
        /*  opengl setup flow goes like this:
            1. we create a configuration for opengl "Display" / "Config" creation
            2. choose between special extensions like glx or egl or wgl and use them to create config/display
            3. opengl context configuration
            4. opengl context creation
        */
        // start building config for gl display
        let config_template_builder = glutin::config::ConfigTemplateBuilder::new()
            .prefer_hardware_accelerated(hardware_acceleration)
            .with_depth_size(native_options.depth_buffer)
            .with_stencil_size(native_options.stencil_buffer)
            .with_transparency(native_options.viewport.transparent.unwrap_or(false));
        // we don't know if multi sampling option is set. so, check if its more than 0.
        let config_template_builder = if native_options.multisampling > 0 {
            config_template_builder.with_multisampling(
                native_options
                    .multisampling
                    .try_into()
                    .expect("failed to fit multisamples option of native_options into u8"),
            )
        } else {
            config_template_builder
        };

        log::debug!("trying to create glutin Display with config: {config_template_builder:?}");

        // Create GL display. This may probably create a window too on most platforms. Definitely on `MS windows`. Never on Android.
        let display_builder = glutin_winit::DisplayBuilder::new()
            // we might want to expose this option to users in the future. maybe using an env var or using native_options.
            //
            // The justification for FallbackEgl over PreferEgl is at https://github.com/emilk/egui/pull/2526#issuecomment-1400229576 .
            .with_preference(glutin_winit::ApiPreference::FallbackEgl)
            .with_window_attributes(Some(egui_winit::create_winit_window_attributes(
                egui_ctx,
                event_loop,
                viewport_builder.clone(),
            )));

        let (window, gl_config) = {
            profiling::scope!("DisplayBuilder::build");

            display_builder
                .build(
                    event_loop,
                    config_template_builder.clone(),
                    |mut config_iterator| {
                        let config = config_iterator.next().expect(
                            "failed to find a matching configuration for creating glutin config",
                        );
                        log::debug!(
                            "using the first config from config picker closure. config: {config:?}"
                        );
                        config
                    },
                )
                .map_err(|e| crate::Error::NoGlutinConfigs(config_template_builder.build(), e))?
        };
        if let Some(window) = &window {
            egui_winit::apply_viewport_builder_to_window(egui_ctx, window, &viewport_builder);
        }

        let gl_display = gl_config.display();
        log::debug!(
            "successfully created GL Display with version: {} and supported features: {:?}",
            gl_display.version_string(),
            gl_display.supported_features()
        );
        let glutin_raw_window_handle = window.as_ref().map(|w| {
            w.window_handle()
                .expect("Failed to get window handle")
                .as_raw()
        });
        log::debug!("creating gl context using raw window handle: {glutin_raw_window_handle:?}");

        // create gl context. if core context cannot be created, try gl es context as fallback.
        let context_attributes =
            glutin::context::ContextAttributesBuilder::new().build(glutin_raw_window_handle);
        let fallback_context_attributes = glutin::context::ContextAttributesBuilder::new()
            .with_context_api(glutin::context::ContextApi::Gles(None))
            .build(glutin_raw_window_handle);

        let gl_context_result = unsafe {
            profiling::scope!("create_context");
            gl_config
                .display()
                .create_context(&gl_config, &context_attributes)
        };

        let gl_context = match gl_context_result {
            Ok(it) => it,
            Err(err) => {
                log::warn!("Failed to create context using default context attributes {context_attributes:?} due to error: {err}");
                log::debug!(
                    "Retrying with fallback context attributes: {fallback_context_attributes:?}"
                );
                unsafe {
                    gl_config
                        .display()
                        .create_context(&gl_config, &fallback_context_attributes)?
                }
            }
        };
        let not_current_gl_context = Some(gl_context);

        let mut viewport_from_window = HashMap::default();
        let mut window_from_viewport = ViewportIdMap::default();
        let mut info = ViewportInfo::default();
        if let Some(window) = &window {
            viewport_from_window.insert(window.id(), ViewportId::ROOT);
            window_from_viewport.insert(ViewportId::ROOT, window.id());
            egui_winit::update_viewport_info(&mut info, egui_ctx, window, true);
        }

        let mut viewports = ViewportIdMap::default();
        viewports.insert(
            ViewportId::ROOT,
            Viewport {
                ids: ViewportIdPair::ROOT,
                class: ViewportClass::Root,
                builder: viewport_builder,
                deferred_commands: vec![],
                info,
                actions_requested: Default::default(),
                viewport_ui_cb: None,
                gl_surface: None,
                window: window.map(Arc::new),
                egui_winit: None,
            },
        );

        // the fun part with opengl gl is that we never know whether there is an error. the context creation might have failed, but
        // it could keep working until we try to make surface current or swap buffers or something else. future glutin improvements might
        // help us start from scratch again if we fail context creation and go back to preferEgl or try with different config etc..
        // https://github.com/emilk/egui/pull/2541#issuecomment-1370767582

        let mut slf = Self {
            egui_ctx: egui_ctx.clone(),
            swap_interval,
            gl_config,
            current_gl_context: None,
            active_viewport369: None,
            not_current_gl_context,
            viewports,
            viewport_from_window,
            max_texture_side: None,
            window_from_viewport,
            focused_viewport: Some(ViewportId::ROOT),
        };

        slf.initialize_window(ViewportId::ROOT, event_loop)?;

        Ok(slf)
    }

    /// Create a surface, window, and winit integration for all viewports lacking any of that.
    ///
    /// Errors will be logged.
    fn initialize_all_windows(&mut self, event_loop: &ActiveEventLoop) {
        profiling::function_scope!();

        let viewports: Vec<ViewportId> = self.viewports.keys().copied().collect();

        for viewport_id in viewports {
            if let Err(err) = self.initialize_window(viewport_id, event_loop) {
                log::error!("Failed to initialize a window for viewport {viewport_id:?}: {err}");
            }
        }
    }

    /// Create a surface, window, and winit integration for the viewport, if missing.
    #[allow(unsafe_code)]
    pub(crate) fn initialize_window(
        &mut self,
        viewport_id: ViewportId,
        event_loop: &ActiveEventLoop,
    ) -> Result {
        profiling::function_scope!();

        let viewport = self
            .viewports
            .get_mut(&viewport_id)
            .expect("viewport doesn't exist");

        let window = if let Some(window) = &mut viewport.window {
            window
        } else {
            log::debug!("Creating a window for viewport {viewport_id:?}");
            let window_attributes = egui_winit::create_winit_window_attributes(
                &self.egui_ctx,
                event_loop,
                viewport.builder.clone(),
            );
            if window_attributes.transparent()
                && self.gl_config.supports_transparency() == Some(false)
            {
                log::error!("Cannot create transparent window: the GL config does not support it");
            }
            let window =
                glutin_winit::finalize_window(event_loop, window_attributes, &self.gl_config)?;
            egui_winit::apply_viewport_builder_to_window(
                &self.egui_ctx,
                &window,
                &viewport.builder,
            );

            egui_winit::update_viewport_info(&mut viewport.info, &self.egui_ctx, &window, true);
            viewport.window.insert(Arc::new(window))
        };

        viewport.egui_winit.get_or_insert_with(|| {
            log::debug!("Initializing egui_winit for viewport {viewport_id:?}");
            egui_winit::State::new(
                self.egui_ctx.clone(),
                viewport_id,
                event_loop,
                Some(window.scale_factor() as f32),
                event_loop.system_theme(),
                self.max_texture_side,
            )
        });

        if viewport.gl_surface.is_none() {
            log::debug!("Creating a gl_surface for viewport {viewport_id:?}");

            // surface attributes
            let (width_px, height_px): (u32, u32) = window.inner_size().into();
            let width_px = NonZeroU32::new(width_px).unwrap_or(NonZeroU32::MIN);
            let height_px = NonZeroU32::new(height_px).unwrap_or(NonZeroU32::MIN);
            let surface_attributes = {
                glutin::surface::SurfaceAttributesBuilder::<glutin::surface::WindowSurface>::new()
                    .build(
                        window
                            .window_handle()
                            .expect("Failed to get display handle")
                            .as_raw(),
                        width_px,
                        height_px,
                    )
            };

            log::trace!("creating surface with attributes: {surface_attributes:?}");
            let gl_surface = unsafe {
                self.gl_config
                    .display()
                    .create_window_surface(&self.gl_config, &surface_attributes)?
            };

            log::trace!("surface created successfully: {gl_surface:?}. making context current");

            self.active_viewport369=None;
            let not_current_gl_context =
                if let Some(not_current_context) = self.not_current_gl_context.take() {
                    not_current_context
                } else {
                    self.current_gl_context
                        .take()
                        .unwrap()
                        .make_not_current()
                        .unwrap()
                };
            let current_gl_context = not_current_gl_context.make_current(&gl_surface)?;

            // try setting swap interval. but its not absolutely necessary, so don't panic on failure.
            log::trace!("made context current. setting swap interval for surface");
            let swap_result488=gl_surface.set_swap_interval(&current_gl_context, self.swap_interval);
            if pacing488_enabled(){eprintln!("MAIN488 SWAP_CONFIG vsync_wait={} accepted={}",matches!(self.swap_interval,glutin::surface::SwapInterval::Wait(_)),swap_result488.is_ok());}
            if let Err(err) = swap_result488
            {
                log::warn!("Failed to set swap interval due to error: {err}");
            }

            // we will reach this point only once in most platforms except android.
            // create window/surface/make context current once and just use them forever.

            viewport.gl_surface = Some(gl_surface);

            self.current_gl_context = Some(current_gl_context);
            self.active_viewport369=Some(viewport_id);
        }

        self.viewport_from_window.insert(window.id(), viewport_id);
        self.window_from_viewport.insert(viewport_id, window.id());

        Ok(())
    }

    /// only applies for android. but we basically drop surface + window and make context not current
    fn on_suspend(&mut self) -> Result {
        log::debug!("received suspend event. dropping window and surface");
        for viewport in self.viewports.values_mut() {
            viewport.gl_surface = None;
            viewport.window = None;
        }
        self.active_viewport369=None;
        if let Some(current) = self.current_gl_context.take() {
            log::debug!("context is current, so making it non-current");
            self.not_current_gl_context = Some(current.make_not_current()?);
        } else {
            log::debug!("context is already not current??? could be duplicate suspend event");
        }
        Ok(())
    }

    fn viewport(&self, viewport_id: ViewportId) -> &Viewport {
        self.viewports
            .get(&viewport_id)
            .expect("viewport doesn't exist")
    }

    fn window_opt(&self, viewport_id: ViewportId) -> Option<Arc<Window>> {
        self.viewport(viewport_id).window.clone()
    }

    fn window(&self, viewport_id: ViewportId) -> Arc<Window> {
        self.window_opt(viewport_id)
            .expect("winit window doesn't exist")
    }

    fn resize(&mut self, viewport_id: ViewportId, physical_size: winit::dpi::PhysicalSize<u32>) {
        let width_px = NonZeroU32::new(physical_size.width).unwrap_or(NonZeroU32::MIN);
        let height_px = NonZeroU32::new(physical_size.height).unwrap_or(NonZeroU32::MIN);

        if let Some(viewport) = self.viewports.get(&viewport_id) {
            if let Some(gl_surface) = &viewport.gl_surface {
                change_gl_context(
                    &mut self.current_gl_context,
                    &mut self.not_current_gl_context,
                    &mut self.active_viewport369,
                    viewport_id,
                    gl_surface,
                );
                gl_surface.resize(
                    self.current_gl_context
                        .as_ref()
                        .expect("failed to get current context to resize surface"),
                    width_px,
                    height_px,
                );
            }
        }
    }

    fn get_proc_address(&self, addr: &std::ffi::CStr) -> *const std::ffi::c_void {
        self.gl_config.display().get_proc_address(addr)
    }

    pub(crate) fn remove_viewports_not_in(
        &mut self,
        viewport_output: &ViewportIdMap<ViewportOutput>,
    ) {
        // GC old viewports; invalidate before any possibly reused viewport/window.
        if self.active_viewport369.is_some_and(|id|!viewport_output.contains_key(&id)){self.active_viewport369=None;}
        self.viewports
            .retain(|id, _| viewport_output.contains_key(id));
        self.viewport_from_window
            .retain(|_, id| viewport_output.contains_key(id));
        self.window_from_viewport
            .retain(|id, _| viewport_output.contains_key(id));
    }

    fn handle_viewport_output(
        &mut self,
        event_loop: &ActiveEventLoop,
        egui_ctx: &egui::Context,
        viewport_output: &ViewportIdMap<ViewportOutput>,
    ) {
        profiling::function_scope!();

        for (
            viewport_id,
            ViewportOutput {
                parent,
                class,
                builder,
                viewport_ui_cb,
                mut commands,
                repaint_delay: _, // ignored - we listened to the repaint callback instead
            },
        ) in viewport_output.clone()
        {
            let ids = ViewportIdPair::from_self_and_parent(viewport_id, parent);

            let viewport = initialize_or_update_viewport(
                &mut self.viewports,
                &mut self.active_viewport369,
                ids,
                class,
                builder,
                viewport_ui_cb,
            );

            if let Some(window) = &viewport.window {
                let old_inner_size = window.inner_size();

                viewport.deferred_commands.append(&mut commands);

                egui_winit::process_viewport_commands(
                    egui_ctx,
                    &mut viewport.info,
                    std::mem::take(&mut viewport.deferred_commands),
                    window,
                    &mut viewport.actions_requested,
                );

                // For Wayland : https://github.com/emilk/egui/issues/4196
                if cfg!(target_os = "linux") {
                    let new_inner_size = window.inner_size();
                    if new_inner_size != old_inner_size {
                        self.resize(viewport_id, new_inner_size);
                    }
                }
            }
        }

        // Create windows for any new viewports:
        self.initialize_all_windows(event_loop);

        self.remove_viewports_not_in(viewport_output);
    }
}

fn initialize_or_update_viewport<'a>(
    viewports: &'a mut ViewportIdMap<Viewport>,
    active_viewport369: &mut Option<ViewportId>,
    ids: ViewportIdPair,
    class: ViewportClass,
    mut builder: ViewportBuilder,
    viewport_ui_cb: Option<Arc<dyn Fn(&egui::Context) + Send + Sync>>,
) -> &'a mut Viewport {
    profiling::function_scope!();

    if builder.icon.is_none() {
        // Inherit icon from parent
        builder.icon = viewports
            .get_mut(&ids.parent)
            .and_then(|vp| vp.builder.icon.clone());
    }

    match viewports.entry(ids.this) {
        std::collections::hash_map::Entry::Vacant(entry) => {
            // New viewport:
            log::debug!("Creating new viewport {:?} ({:?})", ids.this, builder.title);
            entry.insert(Viewport {
                ids,
                class,
                builder,
                deferred_commands: vec![],
                info: Default::default(),
                actions_requested: Default::default(),
                viewport_ui_cb,
                window: None,
                egui_winit: None,
                gl_surface: None,
            })
        }

        std::collections::hash_map::Entry::Occupied(mut entry) => {
            // Patch an existing viewport:
            let viewport = entry.get_mut();

            viewport.ids.parent = ids.parent;
            viewport.class = class;
            viewport.viewport_ui_cb = viewport_ui_cb;

            let (mut delta_commands, recreate) = viewport.builder.patch(builder);

            if recreate {
                log::debug!(
                    "Recreating window for viewport {:?} ({:?})",
                    ids.this,
                    viewport.builder.title
                );
                viewport.window = None;
                viewport.egui_winit = None;
                viewport.gl_surface = None;
                if *active_viewport369==Some(ids.this){*active_viewport369=None;}
            }

            viewport.deferred_commands.append(&mut delta_commands);

            entry.into_mut()
        }
    }
}

/// This is called (via a callback) by user code to render immediate viewports,
/// i.e. viewport that are directly nested inside a parent viewport.
fn render_immediate_viewport(
    egui_ctx: &egui::Context,
    glutin: &RefCell<GlutinWindowContext>,
    painter: &RefCell<egui_glow::Painter>,
    beginning: Instant,
    immediate_viewport: ImmediateViewport<'_>,
) {
    profiling::function_scope!();

    let ImmediateViewport {
        ids,
        builder,
        mut viewport_ui_cb,
    } = immediate_viewport;

    let viewport_id = ids.this;

    {
        let mut glutin = glutin.borrow_mut();

        let GlutinWindowContext{viewports,active_viewport369,..}=&mut *glutin;
        initialize_or_update_viewport(
            viewports,
            active_viewport369,
            ids,
            ViewportClass::Immediate,
            builder,
            None,
        );

        let ret = event_loop_context::with_current_event_loop(|event_loop| {
            glutin.initialize_window(viewport_id, event_loop)
        });

        if let Some(Err(err)) = ret {
            log::error!(
                "Failed to initialize a window for immediate viewport {viewport_id:?}: {err}"
            );
            return;
        }
    }

    let input = {
        let mut glutin = glutin.borrow_mut();

        let Some(viewport) = glutin.viewports.get_mut(&viewport_id) else {
            return;
        };
        let (Some(egui_winit), Some(window)) = (&mut viewport.egui_winit, &viewport.window) else {
            return;
        };
        egui_winit::update_viewport_info(&mut viewport.info, egui_ctx, window, false);

        let mut raw_input = egui_winit.take_egui_input(window);
        raw_input.viewports = glutin
            .viewports
            .iter()
            .map(|(id, viewport)| (*id, viewport.info.clone()))
            .collect();
        raw_input.time = Some(beginning.elapsed().as_secs_f64());
        raw_input
    };

    // ---------------------------------------------------
    // Call the user ui-code, which could re-entrantly call this function again!
    // No locks may be hold while calling this function.

    let egui::FullOutput {
        platform_output,
        textures_delta,
        shapes,
        pixels_per_point,
        viewport_output,
    } = egui_ctx.run(input, |ctx| {
        viewport_ui_cb(ctx);
    });

    // ---------------------------------------------------

    let clipped_primitives = egui_ctx.tessellate(shapes, pixels_per_point);

    let mut glutin = glutin.borrow_mut();

    let GlutinWindowContext {
        current_gl_context,
        not_current_gl_context,
        active_viewport369,
        viewports,
        ..
    } = &mut *glutin;

    let Some(viewport) = viewports.get_mut(&viewport_id) else {
        return;
    };

    viewport.info.events.clear(); // they should have been processed

    let (Some(egui_winit), Some(window), Some(gl_surface)) = (
        &mut viewport.egui_winit,
        &viewport.window,
        &viewport.gl_surface,
    ) else {
        return;
    };

    let screen_size_in_pixels: [u32; 2] = window.inner_size().into();

    change_gl_context(current_gl_context, not_current_gl_context, active_viewport369, viewport_id, gl_surface);

    let current_gl_context = current_gl_context.as_ref().unwrap();

    if !gl_surface.is_current(current_gl_context) {
        log::error!(
            "egui::show_viewport_immediate: viewport {:?} ({:?}) was not created on main thread.",
            viewport.ids.this,
            viewport.builder.title
        );
    }

    egui_glow::painter::clear(
        painter.borrow().gl(),
        screen_size_in_pixels,
        [0.0, 0.0, 0.0, 0.0],
    );

    painter.borrow_mut().paint_and_update_textures(
        screen_size_in_pixels,
        pixels_per_point,
        &clipped_primitives,
        &textures_delta,
    );

    {
        profiling::scope!("swap_buffers");
        if let Err(err) = gl_surface.swap_buffers(current_gl_context) {
            log::error!("swap_buffers failed: {err}");
        }
    }

    egui_winit.handle_platform_output(window, platform_output);

    event_loop_context::with_current_event_loop(|event_loop| {
        glutin.handle_viewport_output(event_loop, egui_ctx, &viewport_output);
    });
}

#[cfg(feature = "__screenshot")]
fn save_screenshot_and_exit(
    path: &str,
    painter: &egui_glow::Painter,
    screen_size_in_pixels: [u32; 2],
) {
    assert!(
        path.ends_with(".png"),
        "Expected EFRAME_SCREENSHOT_TO to end with '.png', got {path:?}"
    );
    let screenshot = painter.read_screen_rgba(screen_size_in_pixels);
    image::save_buffer(
        path,
        screenshot.as_raw(),
        screenshot.width() as u32,
        screenshot.height() as u32,
        image::ColorType::Rgba8,
    )
    .unwrap_or_else(|err| {
        panic!("Failed to save screenshot to {path:?}: {err}");
    });
    log::info!("Screenshot saved to {path:?}.");

    #[allow(clippy::exit)]
    std::process::exit(0);
}
