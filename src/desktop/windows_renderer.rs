//! Select the native window backend before eframe creates its event loop.
//! The normal executable has no D3D12 imports and remains the recovery path.
use crate::profile::LightingSettings;
use std::path::PathBuf;
#[cfg(not(ani_dx12))]
use std::{path::Path, process::Command};

fn dx12_executable() -> Option<PathBuf> {
    let dir = std::env::current_exe().ok()?.parent()?.to_owned();
    let exe = dir.join("openanimates-dx12.exe");
    (exe.is_file() && dir.join("ani_direct12.dll").is_file()).then_some(exe)
}

#[cfg(not(ani_dx12))]
pub(super) fn launch_if_requested(user: Option<&Path>) -> bool {
    let Some(exe) = dx12_executable() else {
        return false;
    };
    if std::env::current_exe().is_ok_and(|p| p.as_os_str().eq_ignore_ascii_case(exe.as_os_str())) {
        return false;
    }
    let portable = exe.with_file_name("openanimates-profile.json");
    let requested = match std::env::var("OPENANIMATES_RENDERER").as_deref() {
        Ok("opengl") => false,
        Ok("dx12") => true,
        _ => crate::profile::Profile::layers(Some(&portable), user, None)
            .is_ok_and(|p| p.lighting.directx12),
    };
    if !requested {
        return false;
    }
    match Command::new(exe).args(std::env::args_os().skip(1)).status() {
        Ok(status) if status.success() => true,
        result => {
            eprintln!("DirectX 12 unavailable ({result:?}), falling back to OpenGL");
            false
        }
    }
}

pub(super) fn settings(ui: &mut eframe::egui::Ui, light: &mut LightingSettings) -> bool {
    if !cfg!(ani_dx12) && !light.directx12 && dx12_executable().is_none() {
        super::theme::note(ui, "Активен OpenGL. Компоненты DirectX 12 не установлены.");
        return false;
    }
    let previous = *light;
    super::theme::card(ui, |ui| {
        super::theme::choices(
            ui,
            "Рендерер Windows",
            &mut light.directx12,
            &[(false, "OpenGL"), (true, "DirectX 12")],
        );
        if light.directx12 || cfg!(ani_dx12) {
            super::theme::choices(
                ui,
                "Качество DirectX 12",
                &mut light.render_quality,
                &[
                    (0, "Высокое · 1,5× MSAA 4×"),
                    (1, "Среднее · MSAA 4×"),
                    (2, "Низкое · MSAA 2×"),
                ],
            );
        }
        super::theme::note(
            ui,
            if cfg!(ani_dx12) {
                "Активен DirectX 12"
            } else {
                "Активен OpenGL"
            },
        );
        if light.directx12 != cfg!(ani_dx12) {
            super::theme::note(ui, "Смена рендерера вступит в силу после перезапуска.");
        }
    });
    previous != *light
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_profile_uses_opengl_and_new_choice_survives_reload() {
        let mut light: LightingSettings = serde_json::from_str("{}").unwrap();
        assert!(!light.directx12);
        assert_eq!(light.render_quality, 1);
        light.directx12 = true;
        light.render_quality = 2;
        let saved = serde_json::to_string(&light).unwrap();
        assert_eq!(
            serde_json::from_str::<LightingSettings>(&saved)
                .unwrap()
                .normalized(),
            light
        );
        light.render_quality = 255;
        assert_eq!(light.normalized().render_quality, 1);
    }
}
