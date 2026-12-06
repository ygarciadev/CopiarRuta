// Escritura de texto Unicode en el portapapeles.
use windows::core::{w, Result};
use windows::Win32::Foundation::{GlobalFree, HANDLE, HWND};
use windows::Win32::System::DataExchange::{CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData};
use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows::Win32::System::Ole::CF_UNICODETEXT;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, HWND_MESSAGE, WINDOW_EX_STYLE, WINDOW_STYLE,
};

const OPEN_TRIES: u32 = 20;
const OPEN_WAIT_MS: u64 = 25;

pub fn copy(text: &str) -> Result<()> {
    let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
    // El portapapeles necesita una ventana dueña; basta una invisible de solo mensajes.
    let owner: HWND = unsafe {
        CreateWindowExW(
            WINDOW_EX_STYLE(0), w!("STATIC"), w!(""), WINDOW_STYLE(0),
            0, 0, 0, 0, Some(HWND_MESSAGE), None, None, None,
        )?
    };
    let result = open(owner).and_then(|_| {
        let written = write(&wide);
        let closed = unsafe { CloseClipboard() };
        written.and(closed)
    });
    unsafe {
        let _ = DestroyWindow(owner);
    }
    result
}

/// Otro programa puede tener el portapapeles abierto un instante: se reintenta.
fn open(owner: HWND) -> Result<()> {
    let mut last = unsafe { OpenClipboard(Some(owner)) };
    let mut tries = 1;
    while last.is_err() && tries < OPEN_TRIES {
        std::thread::sleep(std::time::Duration::from_millis(OPEN_WAIT_MS));
        last = unsafe { OpenClipboard(Some(owner)) };
        tries += 1;
    }
    last
}

fn write(wide: &[u16]) -> Result<()> {
    let bytes = std::mem::size_of_val(wide);
    unsafe {
        EmptyClipboard()?;
        let memory = GlobalAlloc(GMEM_MOVEABLE, bytes)?;
        let target = GlobalLock(memory) as *mut u16;
        if target.is_null() {
            let error = windows::core::Error::from_win32();
            let _ = GlobalFree(Some(memory));
            return Err(error);
        }
        std::ptr::copy_nonoverlapping(wide.as_ptr(), target, wide.len());
        let _ = GlobalUnlock(memory);
        // Si se entrega bien, la memoria pasa a ser del sistema.
        let delivered = SetClipboardData(CF_UNICODETEXT.0 as u32, Some(HANDLE(memory.0)));
        if let Err(e) = delivered {
            let _ = GlobalFree(Some(memory));
            return Err(e);
        }
    }
    Ok(())
}
