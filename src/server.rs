// Servidor COM local: Explorer lo arranca y le entrega la selección completa como un "soltar".
use std::ffi::c_void;

use windows::core::{implement, IUnknown, Interface, Ref, Result, BOOL, GUID};
use windows::Win32::Foundation::{CLASS_E_NOAGGREGATION, E_POINTER, POINTL};
use windows::Win32::System::Com::{
    CoInitializeEx, CoRegisterClassObject, CoRevokeClassObject, CoUninitialize, IClassFactory,
    IClassFactory_Impl, IDataObject, CLSCTX_LOCAL_SERVER, COINIT_APARTMENTTHREADED, DVASPECT_CONTENT,
    FORMATETC, REGCLS_SINGLEUSE, TYMED_HGLOBAL,
};
use windows::Win32::System::Ole::{
    IDropTarget, IDropTarget_Impl, ReleaseStgMedium, CF_HDROP, DROPEFFECT, DROPEFFECT_COPY,
};
use windows::Win32::System::SystemServices::MODIFIERKEYS_FLAGS;
use windows::Win32::UI::Shell::{DragQueryFileW, HDROP};
use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, GetMessageW, PostQuitMessage, SetTimer, MSG, WM_TIMER,
};

pub const CLSID: GUID = GUID::from_u128(0x7b1f4c2e_93a8_4d5b_a0e6_2c8d51f7b934);

/// Si Explorer nunca llega a entregar nada, el proceso no se queda colgado.
const IDLE_LIMIT_MS: u32 = 60_000;

// Sin "Agile = false" windows-rs entrega las llamadas en hilos de RPC y PostQuitMessage no cierra el proceso.
#[implement(IDropTarget, Agile = false)]
struct PathCopier;

impl IDropTarget_Impl for PathCopier_Impl {
    fn DragEnter(&self, _data: Ref<'_, IDataObject>, _keys: MODIFIERKEYS_FLAGS, _pt: &POINTL, effect: *mut DROPEFFECT) -> Result<()> {
        set_effect(effect)
    }

    fn DragOver(&self, _keys: MODIFIERKEYS_FLAGS, _pt: &POINTL, effect: *mut DROPEFFECT) -> Result<()> {
        set_effect(effect)
    }

    fn DragLeave(&self) -> Result<()> {
        Ok(())
    }

    fn Drop(&self, data: Ref<'_, IDataObject>, _keys: MODIFIERKEYS_FLAGS, _pt: &POINTL, effect: *mut DROPEFFECT) -> Result<()> {
        let result = data
            .ok()
            .and_then(selected_paths)
            .and_then(|paths| crate::clipboard::copy(&paths.join("\r\n")));
        unsafe { PostQuitMessage(0) };
        set_effect(effect)?;
        result
    }
}

fn set_effect(effect: *mut DROPEFFECT) -> Result<()> {
    if effect.is_null() {
        return Err(E_POINTER.into());
    }
    unsafe { *effect = DROPEFFECT_COPY };
    Ok(())
}

fn selected_paths(data: &IDataObject) -> Result<Vec<String>> {
    let format = FORMATETC {
        cfFormat: CF_HDROP.0,
        ptd: std::ptr::null_mut(),
        dwAspect: DVASPECT_CONTENT.0,
        lindex: -1,
        tymed: TYMED_HGLOBAL.0 as u32,
    };
    let mut paths = Vec::new();
    unsafe {
        let mut medium = data.GetData(&format)?;
        let drop = HDROP(medium.u.hGlobal.0);
        let count = DragQueryFileW(drop, u32::MAX, None);
        for index in 0..count {
            let length = DragQueryFileW(drop, index, None) as usize;
            let mut buffer = vec![0u16; length + 1];
            let written = DragQueryFileW(drop, index, Some(&mut buffer)) as usize;
            paths.push(String::from_utf16_lossy(&buffer[..written]));
        }
        ReleaseStgMedium(&mut medium);
    }
    Ok(paths)
}

#[implement(IClassFactory, Agile = false)]
struct Factory;

impl IClassFactory_Impl for Factory_Impl {
    fn CreateInstance(&self, outer: Ref<'_, IUnknown>, iid: *const GUID, object: *mut *mut c_void) -> Result<()> {
        if !outer.is_null() {
            return Err(CLASS_E_NOAGGREGATION.into());
        }
        let target: IDropTarget = PathCopier.into();
        unsafe { target.query(iid, object).ok() }
    }

    fn LockServer(&self, _lock: BOOL) -> Result<()> {
        Ok(())
    }
}

pub fn run() -> Result<()> {
    let mut message = MSG::default();
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        let factory: IClassFactory = Factory.into();
        let cookie = CoRegisterClassObject(&CLSID, &factory, CLSCTX_LOCAL_SERVER, REGCLS_SINGLEUSE)?;
        SetTimer(None, 0, IDLE_LIMIT_MS, None);
        while GetMessageW(&mut message, None, 0, 0).as_bool() {
            if message.message == WM_TIMER && message.hwnd.is_invalid() {
                break;
            }
            DispatchMessageW(&message);
        }
        CoRevokeClassObject(cookie)?;
        CoUninitialize();
    }
    Ok(())
}
