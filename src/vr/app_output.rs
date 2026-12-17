//! Windows per-application audio preference. No global endpoint changes.
//! The WinRT factory is not a stable SDK contract. Bind only the known 21H2
//! interface (also used by EarTrumpet). Unsupported hosts keep normal playback.
use std::ffi::c_void;
use windows::{
    core::{IInspectable_Vtbl, IUnknown, Interface, GUID, HRESULT, HSTRING},
    Win32::System::WinRT::RoGetActivationFactory,
};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
type Raw = *mut c_void;
#[repr(C)]
struct PolicyVtable {
    base: IInspectable_Vtbl,
    reserved: [usize; 19],
    set: unsafe extern "system" fn(Raw, u32, i32, i32, Raw) -> HRESULT,
    get: unsafe extern "system" fn(Raw, u32, i32, i32, *mut Raw) -> HRESULT,
}
#[repr(transparent)]
#[derive(Clone)]
struct Policy(IUnknown);
unsafe impl Interface for Policy {
    type Vtable = PolicyVtable;
    const IID: GUID = GUID::from_u128(0xab3d4648_e242_459f_b02f_541c70306324);
}
impl Policy {
    fn open() -> windows::core::Result<Self> {
        unsafe {
            RoGetActivationFactory(&HSTRING::from("Windows.Media.Internal.AudioPolicyConfig"))
        }
    }
    fn get(&self, pid: u32, role: i32) -> windows::core::Result<HSTRING> {
        let mut value = HSTRING::new();
        unsafe {
            (self.vtable().get)(
                self.as_raw(),
                pid,
                0,
                role,
                (&mut value as *mut HSTRING).cast(),
            )
            .ok()?;
        }
        Ok(value)
    }
    fn set(&self, pid: u32, role: i32, value: &HSTRING) -> windows::core::Result<()> {
        unsafe {
            (self.vtable().set)(self.as_raw(), pid, 0, role, std::mem::transmute_copy(value)).ok()
        }
    }
}
pub(super) fn endpoint(name: &str) -> Result<HSTRING> {
    let devices =
        wasapi::DeviceEnumerator::new()?.get_device_collection(wasapi::Direction::Render)?;
    for i in 0..devices.get_nbr_devices()? {
        let d = devices.get_device_at_index(i)?;
        if d.get_friendlyname().ok().as_deref() == Some(name) {
            return Ok(HSTRING::from(format!(
                r"\\?\SWD#MMDEVAPI#{}#{{e6327cad-dcec-4949-ae8a-991e976a79d2}}",
                d.get_id()?
            )));
        }
    }
    Err("Headset endpoint missing".into())
}

pub(super) struct Override {
    policy: Policy,
    pid: u32,
    old: [HSTRING; 2],
    target: HSTRING,
}
impl Override {
    pub(super) fn apply(pid: u32, name: &str) -> Result<Self> {
        let policy = Policy::open()?;
        let target = endpoint(name)?;
        let old = [policy.get(pid, 0)?, policy.get(pid, 1)?];
        let guard = Self {
            policy,
            pid,
            old,
            target,
        };
        for role in 0..2 {
            guard.policy.set(pid, role, &guard.target)?;
        }
        Ok(guard)
    }
}
impl Drop for Override {
    fn drop(&mut self) {
        for role in 0..2 {
            if self
                .policy
                .get(self.pid, role)
                .is_ok_and(|s| s == self.target)
            {
                if let Err(e) = self.policy.set(self.pid, role, &self.old[role as usize]) {
                    eprintln!("TV audio restore failed: {e}");
                }
            }
        }
    }
}

use std::collections::HashSet;
use windows::Win32::{
    Foundation::CloseHandle,
    Media::Audio::*,
    System::{Com::*, Diagnostics::ToolHelp::*},
};
fn process_tree(root: u32) -> Result<HashSet<u32>> {
    let mut ids = HashSet::from([root]);
    let mut parents = Vec::new();
    unsafe {
        let handle = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0)?;
        let mut entry = PROCESSENTRY32W {
            dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        if Process32FirstW(handle, &mut entry).is_ok() {
            loop {
                parents.push((entry.th32ProcessID, entry.th32ParentProcessID));
                if Process32NextW(handle, &mut entry).is_err() {
                    break;
                }
            }
        }
        let _ = CloseHandle(handle);
    }
    loop {
        let n = ids.len();
        for &(child, parent) in &parents {
            if ids.contains(&parent) && child != std::process::id() {
                ids.insert(child);
            }
        }
        if n == ids.len() {
            return Ok(ids);
        }
    }
}

pub(super) fn session_pid(root: u32) -> Result<Option<u32>> {
    let ids = process_tree(root)?;
    unsafe {
        let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let device = devices.GetDefaultAudioEndpoint(eRender, eMultimedia)?;
        let sessions: IAudioSessionManager2 = device.Activate(CLSCTX_ALL, None)?;
        let list = sessions.GetSessionEnumerator()?;
        for i in 0..list.GetCount()? {
            let Ok(s) = list.GetSession(i) else { continue };
            let Ok(info) = s.cast::<IAudioSessionControl2>() else {
                continue;
            };
            let pid = info.GetProcessId().unwrap_or(0);
            if info.GetState() == Ok(AudioSessionStateActive) && pid != 0 && ids.contains(&pid) {
                return Ok(Some(pid));
            }
        }
    }
    Ok(None)
}
