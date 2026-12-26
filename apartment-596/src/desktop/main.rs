#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]

#[cfg(target_os = "macos")]
#[used]
#[link_section = "__TEXT,__info_plist"]
static APP_INFO: [u8; include_bytes!("Info.plist").len()] = *include_bytes!("Info.plist");

#[cfg(target_os = "windows")]
#[no_mangle]
#[used]
pub static NvOptimusEnablement: u32 = 1;

#[cfg(target_os = "windows")]
#[no_mangle]
#[used]
pub static AmdPowerXpressRequestHighPerformance: u32 = 1;

// Isolated nonactivating integrated route QA; never enabled for ordinary launches.
// Only explicitly staged material/full-state small QA windows, never ordinary or normal preview.
fn qa_passive361()->bool{
    #[cfg(all(feature="room-dev",target_os="windows"))]
    {
        use std::{path::{Path,PathBuf},os::windows::fs::MetadataExt};
        if std::env::var("OPENANI_QA_PASSIVE361").as_deref()!=Ok("1")
            || std::env::var("OPENANI_QA_SMALL346").as_deref()!=Ok("1")
            || std::env::var("OPENANI_QA_NO_ACTIVATE154").as_deref()!=Ok("1")
            || std::env::var("OPENANI_REGRESS_FULL_SIZE272").as_deref()!=Ok("1920x1080")
            || std::env::var_os("OPENANIMATES_OPAQUE_ROOM").is_none()
            || !std::env::args_os().any(|a|a=="--game-room")
            || ["OPENANI_QA_ROUTE115","OPENANI_QA_ROUTE_PASSIVE360","OPENANI_QA_BATH_WALK2","OPENANI_FLOW152","OPENANI_ACCEPT_ANIM","OPENANI_QA_TOWEL_LIVE210"]
                .iter().any(|k|std::env::var_os(k).is_some()){return false;}
        let real=|p:&Path,dir:bool|std::fs::symlink_metadata(p).ok()
            .is_some_and(|m|(if dir{m.is_dir()}else{m.is_file()}) && !m.file_type().is_symlink() && m.file_attributes()&0x400==0);
        let Some(exe)=std::env::current_exe().ok()else{return false;};
        let Some(slot)=exe.parent()else{return false;};
        let Some(group)=slot.parent()else{return false;};
        let Some(parent)=group.parent()else{return false;};
        if exe.file_name().is_none_or(|n|n!="OpenANImates-59.exe")
            || !real(&exe,false) || !real(slot,true) || !real(group,true) || !real(parent,true){return false;}
        let proof=Path::new(r"X:\OfflineQA\Performance280-Lab\Proof");
        let Some(proof_real)=std::fs::canonicalize(proof).ok().filter(|_|real(proof,true))else{return false;};
        let Some(parent_real)=std::fs::canonicalize(parent).ok()else{return false;};
        let Some(group_name)=group.file_name().and_then(|n|n.to_str())else{return false;};
        let Some(slot_name)=slot.file_name().and_then(|n|n.to_str())else{return false;};
        let marker_matches=|file:&str,expected:&str|{
            let p=slot.join(file);
            real(&p,false) && std::fs::read_to_string(p).ok().as_deref()==Some(expected)
        };
        let material=parent_real==proof_real
            && matches!(group_name,"Next-AB"|"KindMask351-AB"|"Idle353-AB")
            && matches!(slot_name,"preview-a"|"preview-b")
            && marker_matches(".qa-slot","native62-v1");
        let materials=proof.join("Materials");
        let fullstate=if real(&materials,true) && std::fs::canonicalize(&materials).ok()==Some(parent_real){
            let tail=group_name.strip_prefix("state359-control-").or_else(||group_name.strip_prefix("state359-both-"));
            let group_valid=tail.is_some_and(|tail|{
                let fields:Vec<_>=tail.split('-').collect();
                fields.len()==3 && fields[0].len()==8 && fields[0].bytes().all(|c|c.is_ascii_digit())
                    && fields[1].len()==6 && fields[1].bytes().all(|c|c.is_ascii_digit())
                    && fields[2].len()==6 && fields[2].bytes().all(|c|c.is_ascii_hexdigit())
            });
            let case_valid=!slot_name.is_empty() && slot_name.len()<=64
                && slot_name.bytes().all(|c|c.is_ascii_lowercase() || c.is_ascii_digit() || c==b'-');
            group_valid && case_valid && marker_matches(".qa-passive361","state359-passive361-v1")
        }else{false};
        if !material && !fullstate{return false;}
        let profile=slot.join("openanimates-profile.json");let scene=slot.join("scene");
        let same=|env:&str,expected:&Path|std::env::var_os(env).map(PathBuf::from)
            .and_then(|p|std::fs::canonicalize(p).ok()).is_some_and(|p|std::fs::canonicalize(expected).ok()==Some(p));
        real(&profile,false) && real(&scene,true)
            && same("OPENANIMATES_PROFILE",&profile) && same("OPENANIMATES_ROOM_DIR",&scene)
            && same("OPENANI_VISUAL_QA_OUT",slot)
    }
    #[cfg(not(all(feature="room-dev",target_os="windows")))]
    {false}
}

fn route_passive360()->bool{
    #[cfg(all(feature="room-dev",target_os="windows"))]
    {
        use std::{path::{Path,PathBuf},os::windows::fs::MetadataExt};
        if std::env::var("OPENANI_QA_ROUTE_PASSIVE360").as_deref()!=Ok("1")
            || std::env::var("OPENANI_QA_ROUTE115").as_deref()!=Ok("1")
            || std::env::var("OPENANI_QA_SMALL346").as_deref()!=Ok("1")
            || std::env::var("OPENANI_QA_NO_ACTIVATE154").as_deref()!=Ok("1")
            || std::env::var("OPENANI_REGRESS_FULL_SIZE272").as_deref()!=Ok("1920x1080")
            || std::env::var("OPENANI_PERF_CANDIDATE329").as_deref()!=Ok("1")
            || std::env::var_os("OPENANIMATES_OPAQUE_ROOM").is_none()
            || !std::env::args_os().any(|a|a=="--game-room"){return false;}
        let Some(lighting)=std::env::var("OPENANI_QA_ROUTE_HEAVY281").ok().filter(|s|matches!(s.as_str(),"day"|"night"))else{return false;};
        let real=|p:&Path,dir:bool|std::fs::symlink_metadata(p).ok()
            .is_some_and(|m|(if dir {m.is_dir()}else{m.is_file()}) && !m.file_type().is_symlink() && m.file_attributes()&0x400==0);
        let Some(exe)=std::env::current_exe().ok()else{return false;};
        let Some(slot)=exe.parent()else{return false;};
        let Some(run)=slot.parent()else{return false;};
        let Some(runs)=run.parent()else{return false;};
        if exe.file_name().is_none_or(|n|n!="OpenANImates-59.exe")
            || !real(&exe,false) || !real(slot,true) || !real(run,true) || !real(runs,true){return false;}
        let root=Path::new(r"X:\OfflineQA\RouteBenchmarkWork\runs");
        let Some(root_real)=std::fs::canonicalize(root).ok().filter(|_|real(root,true))else{return false;};
        if std::fs::canonicalize(runs).ok()!=Some(root_real){return false;}
        let Some(run_name)=run.file_name().and_then(|n|n.to_str())else{return false;};
        let prefix=format!("integrated359-{lighting}-");
        let Some(tag)=run_name.strip_prefix(&prefix)else{return false;};
        if tag.len()!=32 || !tag.bytes().all(|c|c.is_ascii_hexdigit()){return false;}
        let Some(slot_name)=slot.file_name().and_then(|n|n.to_str())else{return false;};
        let Some((pair,arm))=slot_name.split_once('-')else{return false;};
        if !matches!(pair,"0"|"1"|"2") || !matches!(arm,"a"|"b"){return false;}
        let expected_profile=slot.join("openanimates-profile.json");
        let expected_scene=slot.join("scene");
        let same=|env:&str,expected:&Path|std::env::var_os(env).map(PathBuf::from)
            .and_then(|p|std::fs::canonicalize(p).ok()).is_some_and(|p|std::fs::canonicalize(expected).ok()==Some(p));
        real(&expected_profile,false) && real(&expected_scene,true)
            && same("OPENANIMATES_PROFILE",&expected_profile)
            && same("OPENANIMATES_ROOM_DIR",&expected_scene)
            && same("OPENANI_VISUAL_QA_OUT",slot)
    }
    #[cfg(not(all(feature="room-dev",target_os="windows")))]
    {false}
}

#[cfg(target_os = "linux")]
fn linux_room_profile(config: Option<std::path::PathBuf>, executable: Option<std::path::PathBuf>) -> Option<std::path::PathBuf> {
    config.map(|dir| dir.join("OpenANImates").join("apartment-596").join("profile.json"))
        .or_else(|| executable.and_then(|exe| exe.parent().map(|dir| dir.join("apartment-596-profile.json"))))
}

#[cfg(all(test, target_os = "linux"))]
#[test]
fn linux_room_profile_is_separate_from_companion_profile() {
    use std::path::PathBuf;
    let config=PathBuf::from("/tmp/ani-test-config");
    let exe=PathBuf::from("/tmp/ani-test-bin/openanimates-room-noclip");
    assert_eq!(linux_room_profile(Some(config.clone()),Some(exe.clone())),
        Some(config.join("OpenANImates/apartment-596/profile.json")));
    assert_eq!(linux_room_profile(None,Some(exe)),Some(PathBuf::from("/tmp/ani-test-bin/apartment-596-profile.json")));
    assert_eq!(linux_room_profile(None,None),None);
}

fn main() -> eframe::Result {
    #[cfg(target_os = "windows")]
    if std::env::args_os().skip(1).any(|arg| arg == "--game-room") {
        std::env::set_var("OPENANIMATES_OPAQUE_ROOM", "1");
        std::env::set_var("OPENANIMATES_START_IN_ROOM", "1");
        if let Some(profile) = std::env::current_exe().ok().and_then(|exe| {
            exe.parent().map(|dir| dir.join("openanimates-profile.json"))
        }) {
            // Profile fixtures are isolated alongside the native screenshot output.
            #[cfg(feature="room-dev")]
            let profile=if let (Some(out),Some(slot))=(std::env::var_os("OPENANI_VISUAL_QA_OUT"),
                std::env::var_os("OPENANI_QA_PROFILE_FILE114")) {
                let dir=std::path::PathBuf::from(out);
                if dir.join("openanimates-profile.json")==profile && slot=="profile114-fixture.json" {
                    dir.join(slot)
                }else{profile}
            }else{profile};
            std::env::set_var("OPENANIMATES_PROFILE", profile);
        }
    }
    #[cfg(target_os = "linux")]
    if std::env::args_os().skip(1).any(|arg| arg == "--game-room")
        || std::env::var_os("OPENANIMATES_OPAQUE_ROOM").is_some() {
        std::env::set_var("OPENANIMATES_OPAQUE_ROOM", "1");
        std::env::set_var("OPENANIMATES_START_IN_ROOM", "1");
        // The standalone apartment must not load or overwrite the companion's profile.
        // Respect an explicitly supplied review profile.
        if std::env::var_os("OPENANIMATES_PROFILE").is_none() {
            if let Some(profile)=linux_room_profile(dirs::config_dir(),std::env::current_exe().ok()) {
                std::env::set_var("OPENANIMATES_PROFILE",profile);
            }
        }
    }
    #[cfg(target_os = "linux")]
    let app_id = if std::env::var_os("OPENANIMATES_OPAQUE_ROOM").is_some() {
        "OpenANImatesApartment596"
    } else if openanimates::ui::shoji_input_enabled() { "AnimatesDesktop" } else { "OpenANImates" };
    #[cfg(not(target_os = "linux"))]
    let app_id = "OpenANImates";
    let room_window = cfg!(any(target_os = "windows",target_os = "linux")) && std::env::var_os("OPENANIMATES_OPAQUE_ROOM").is_some();
    let viewport = eframe::egui::ViewportBuilder::default()

            .with_app_id(app_id)
            .with_inner_size([440., 610.])
            .with_min_inner_size([260., 300.])
            .with_title("OpenANImates")
            .with_decorations(room_window)
            .with_transparent(!room_window)
            ;
    // A standalone Linux room is a normal application window, not a utility overlay.
    let viewport = if cfg!(target_os = "linux") && room_window { viewport }
        else { viewport.with_window_type(eframe::egui::X11WindowType::Utility) };
    let viewport = if room_window { viewport.with_inner_size([1100., 710.]) } else { viewport.with_always_on_top() };
    let preview_no_activate356=cfg!(all(target_os="windows",feature="room-dev"))
        && std::env::var("OPENANI_PERF_PREVIEW_NO_ACTIVATE356").as_deref()==Ok("1")
        && std::env::var("OPENANI_PERF_CANDIDATE329").as_deref()==Ok("1")
        && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_none()
        && std::env::var_os("OPENANIMATES_OPAQUE_ROOM").is_some()
        && std::env::args_os().any(|a|a=="--game-room")
        && std::env::current_exe().ok().is_some_and(|exe|
            exe.file_name().is_some_and(|n|n=="OpenANImates-dev356.exe")
                && exe.parent().and_then(|p|p.file_name()).is_some_and(|n|n=="Preview356"));
    let preview_passive359=qa_passive361() || route_passive360() || cfg!(all(feature="room-dev",target_os="windows"))
        && std::env::var("OPENANI_PERF_PREVIEW_PASSIVE359").as_deref()==Ok("1")
        && std::env::var("OPENANI_PERF_PREVIEW_NO_ACTIVATE356").as_deref()==Ok("1")
        && std::env::var("OPENANI_PERF_CANDIDATE329").as_deref()==Ok("1")
        && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_none()
        && std::env::var_os("OPENANIMATES_OPAQUE_ROOM").is_some()
        && std::env::args_os().any(|a|a=="--game-room")
        && std::env::current_exe().ok().is_some_and(|e|
            e.file_name().is_some_and(|n|n=="OpenANImates-dev356.exe") &&
            e.parent().and_then(|p|p.file_name()).is_some_and(|n|n=="Preview356"));
    let viewport=if preview_no_activate356{
        viewport.with_active(false).with_fullscreen(false).with_maximized(false)
    }else{viewport};
    // Guard the initial HWND before it is shown. Its own app creator will
    // show it at the bottom without activating it, after checking ownership.
    let viewport=if preview_passive359{
        viewport.with_visible(false).with_active(false).with_mouse_passthrough(true)
    }else{viewport};
    // An opt-in screenshot run must not take over the user's Windows session.
    #[cfg(feature="room-dev")]
    let viewport = if (std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some() || std::env::var_os("OPENANI_QA_TOWEL_LIVE210").is_some())
        && std::env::var_os("OPENANI_QA_NO_ACTIVATE154").is_some() {
        viewport.with_active(false).with_title("OpenANImates QA 154")
    } else { viewport };
    let full_size276=cfg!(all(feature="room-dev",target_os="windows")) && room_window
        && std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
        && std::env::var_os("OPENANI_QA_NO_ACTIVATE154").is_some()
        && std::env::var("OPENANI_REGRESS_FULL_SIZE272").as_deref()==Ok("1920x1080");
    let viewport=if full_size276 && std::env::var("OPENANI_QA_SMALL346").as_deref()==Ok("1"){
        viewport.with_inner_size([640.,360.]).with_decorations(true).with_maximized(false)
            .with_fullscreen(false).with_active(false).with_position([40.,48.])
    }else if full_size276{
        // Do not restore another launch's decorated geometry or activate the
        // actual user's window. The first frame has the real DPI.
        viewport.with_decorations(false).with_maximized(false).with_position([0.,0.])
    }else{viewport};
    let room_profile = if room_window {std::env::var_os("OPENANIMATES_PROFILE")
        .and_then(|p|std::fs::read(p).ok()).and_then(|b|serde_json::from_slice::<serde_json::Value>(&b).ok())} else {None};
    if room_window {
        let texture=room_profile.as_ref().and_then(|v|v.get("room_texture_quality")).and_then(|v|v.as_u64()).unwrap_or(100);
        std::env::set_var("OPENANI_ROOM_TEXTURE_QUALITY", if matches!(texture,25|50|100) {texture.to_string()} else {"100".into()});
    }
    let options = eframe::NativeOptions {
        vsync: room_profile.as_ref().and_then(|v|v.get("room_vsync")).and_then(|v|v.as_bool()).unwrap_or(true),
        viewport,
        persist_window: !full_size276 && !preview_no_activate356,
        persistence_path: if preview_no_activate356{
            std::env::current_exe().ok().and_then(|e|e.parent().map(|p|p.join("egui-preview356.ron")))
        }else if full_size276{
            std::env::var_os("OPENANI_VISUAL_QA_OUT").map(std::path::PathBuf::from)
                .map(|p|p.join("egui-perf276.ron"))
        }else{None},
        depth_buffer: 24,
        multisampling: if room_window {
            let chosen=std::env::var("OPENANIMATES_ROOM_MSAA").ok().and_then(|s|s.parse::<u16>().ok())
                .or_else(|| std::env::var_os("OPENANIMATES_PROFILE")
                    .and_then(|p|std::fs::read(p).ok())
                    .and_then(|b|serde_json::from_slice::<serde_json::Value>(&b).ok())
                    .and_then(|v|v.get("room_msaa").and_then(|n|n.as_u64()))
                    .and_then(|n|u16::try_from(n).ok())).unwrap_or(2);
            if matches!(chosen,0|2|4) {chosen} else {2}
        } else { 0 },
        #[cfg(target_os="linux")]
        event_loop_builder: Some(Box::new(|builder|{
            use winit::platform::{wayland::EventLoopBuilderExtWayland,x11::EventLoopBuilderExtX11};
            let requested=std::env::var("OPENANIMATES_WINDOW_BACKEND").unwrap_or_default();
            let shoji=std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default()
                .split(':').any(|name|name.eq_ignore_ascii_case("ShojiWM"));
            if requested=="wayland" || (requested.is_empty() && (shoji || openanimates::ui::shoji_input_enabled()) && std::env::var_os("WAYLAND_DISPLAY").is_some()){
                builder.with_wayland();
            }else if requested=="x11" || (requested.is_empty() && std::env::var_os("DISPLAY").is_some()){
                builder.with_x11();
            }
        })),
        ..Default::default()
    };
    openanimates::ui::launch(options)
}
