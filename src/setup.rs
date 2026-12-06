// Instalación y desinstalación solo para el usuario actual (HKCU, sin administrador).
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};

use windows::core::{Error, Result, HRESULT, HSTRING, PCWSTR};
use windows::Win32::Foundation::{E_FAIL, ERROR_FILE_NOT_FOUND, ERROR_SUCCESS};
use windows::Win32::System::Registry::{
    RegDeleteTreeW, RegGetValueW, RegSetKeyValueW, HKEY_CURRENT_USER, REG_DWORD, REG_SZ, RRF_RT_REG_SZ,
};
use windows::Win32::UI::Shell::{SHChangeNotify, SHCNE_ASSOCCHANGED, SHCNF_IDLIST};

const FOLDER: &str = "CopiarRuta";
const EXE_NAME: &str = "CopiarRuta.exe";
const VERSION: &str = env!("CARGO_PKG_VERSION");
const VERB: &str = "iValueTool.CopiarRuta";
const MENU_ITEM: &str = "Copiar ruta";
const MENU_BACKGROUND: &str = "Copiar ruta de esta carpeta";
const UNINSTALL_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\CopiarRuta";
const SELECTION_CLASSES: [&str; 2] = ["AllFilesystemObjects", "Drive"];
const BACKGROUND_CLASS: &str = r"Directory\Background";
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn clsid_key() -> String {
    format!(r"Software\Classes\CLSID\{{{:?}}}", crate::server::CLSID)
}

fn clsid_text() -> String {
    format!("{{{:?}}}", crate::server::CLSID)
}

fn verb_key(class: &str) -> String {
    format!(r"Software\Classes\{class}\shell\{VERB}")
}

fn install_dir() -> Result<PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA")
        .ok_or_else(|| Error::new(E_FAIL, "No se encontró la carpeta LOCALAPPDATA."))?;
    Ok(PathBuf::from(base).join("Programs").join(FOLDER))
}

fn io_error(context: &str, error: std::io::Error) -> Error {
    Error::new(E_FAIL, format!("{context}: {error}"))
}

pub fn is_installed() -> bool {
    let key = HSTRING::from(UNINSTALL_KEY);
    let name = HSTRING::from("DisplayName");
    let status = unsafe {
        RegGetValueW(HKEY_CURRENT_USER, &key, &name, RRF_RT_REG_SZ, None, None, None)
    };
    status == ERROR_SUCCESS
}

pub fn install() -> Result<()> {
    let dir = install_dir()?;
    let target = dir.join(EXE_NAME);
    let source = std::env::current_exe().map_err(|e| io_error("No se pudo localizar el programa", e))?;
    let same = same_file(&source, &target);
    std::fs::create_dir_all(&dir).map_err(|e| io_error("No se pudo crear la carpeta", e))?;
    if !same {
        std::fs::copy(&source, &target).map_err(|e| io_error("No se pudo copiar el programa", e))?;
    }
    let size = std::fs::metadata(&target).map(|m| m.len()).unwrap_or(0);
    let size_kb = (size / 1024) as u32;
    let exe = target.display().to_string();
    let quoted = format!("\"{exe}\"");
    let icon = format!("{quoted},0");

    set_text(&format!(r"{}\LocalServer32", clsid_key()), "", &quoted)?;
    set_text(&clsid_key(), "", "Copiar Ruta")?;

    for class in SELECTION_CLASSES {
        let key = verb_key(class);
        set_text(&key, "MUIVerb", MENU_ITEM)?;
        set_text(&key, "Icon", &icon)?;
        // "Player" permite seleccionar más de 15 elementos.
        set_text(&key, "MultiSelectModel", "Player")?;
        set_text(&format!(r"{key}\DropTarget"), "CLSID", &clsid_text())?;
    }

    let background = verb_key(BACKGROUND_CLASS);
    set_text(&background, "MUIVerb", MENU_BACKGROUND)?;
    set_text(&background, "Icon", &icon)?;
    set_text(&format!(r"{background}\command"), "", &format!("{quoted} --copiar \"%V\""))?;

    set_text(UNINSTALL_KEY, "DisplayName", "Copiar Ruta")?;
    set_text(UNINSTALL_KEY, "DisplayVersion", VERSION)?;
    set_text(UNINSTALL_KEY, "Publisher", "iValueTool")?;
    set_text(UNINSTALL_KEY, "URLInfoAbout", "https://ruta.ivaluetool.com/")?;
    set_text(UNINSTALL_KEY, "InstallLocation", &dir.display().to_string())?;
    set_text(UNINSTALL_KEY, "DisplayIcon", &icon)?;
    set_text(UNINSTALL_KEY, "UninstallString", &format!("{quoted} --quitar"))?;
    set_text(UNINSTALL_KEY, "QuietUninstallString", &format!("{quoted} --quitar --silencio"))?;
    set_number(UNINSTALL_KEY, "EstimatedSize", size_kb)?;
    set_number(UNINSTALL_KEY, "NoModify", 1)?;
    set_number(UNINSTALL_KEY, "NoRepair", 1)?;

    refresh_shell();
    Ok(())
}

pub fn remove() -> Result<()> {
    let dir = install_dir()?;
    let target = dir.join(EXE_NAME);
    let current = std::env::current_exe().map_err(|e| io_error("No se pudo localizar el programa", e))?;
    let running_installed = same_file(&current, &target);
    let exists = target.exists();

    for class in SELECTION_CLASSES.iter().chain([BACKGROUND_CLASS].iter()) {
        delete_tree(&verb_key(class))?;
    }
    delete_tree(&clsid_key())?;
    delete_tree(UNINSTALL_KEY)?;
    refresh_shell();

    if running_installed {
        delete_after_exit(&target, &dir)?;
    } else if exists {
        std::fs::remove_file(&target).map_err(|e| io_error("No se pudo borrar el programa", e))?;
        // Solo se borra si quedó vacía.
        let _ = std::fs::remove_dir(&dir);
    }
    Ok(())
}

fn same_file(a: &Path, b: &Path) -> bool {
    let left = std::fs::canonicalize(a).ok();
    let right = std::fs::canonicalize(b).ok();
    left.is_some() && left == right
}

/// Un programa no puede borrarse mientras corre: se deja encargado a cmd unos segundos después.
fn delete_after_exit(exe: &Path, dir: &Path) -> Result<()> {
    let script = format!(
        "/d /c \"ping -n 4 127.0.0.1 >nul & del /f /q \"{}\" & rmdir \"{}\"\"",
        exe.display(),
        dir.display()
    );
    let temp = std::env::temp_dir();
    std::process::Command::new("cmd.exe")
        .raw_arg(script)
        .current_dir(temp)
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map_err(|e| io_error("No se pudo programar el borrado", e))?;
    Ok(())
}

fn set_value(key: &str, name: &str, kind: u32, data: *const u8, length: u32) -> Result<()> {
    let key = HSTRING::from(key);
    let name = HSTRING::from(name);
    let value_name = if name.is_empty() { PCWSTR::null() } else { PCWSTR(name.as_ptr()) };
    let status = unsafe {
        RegSetKeyValueW(HKEY_CURRENT_USER, &key, value_name, kind, Some(data.cast()), length)
    };
    status.ok()
}

fn set_text(key: &str, name: &str, value: &str) -> Result<()> {
    let wide: Vec<u16> = value.encode_utf16().chain(std::iter::once(0)).collect();
    let length = std::mem::size_of_val(wide.as_slice()) as u32;
    set_value(key, name, REG_SZ.0, wide.as_ptr().cast(), length)
}

fn set_number(key: &str, name: &str, value: u32) -> Result<()> {
    let bytes = value.to_le_bytes();
    set_value(key, name, REG_DWORD.0, bytes.as_ptr(), bytes.len() as u32)
}

fn delete_tree(key: &str) -> Result<()> {
    let path = HSTRING::from(key);
    let status = unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, &path) };
    if status == ERROR_SUCCESS || status == ERROR_FILE_NOT_FOUND {
        return Ok(());
    }
    Err(Error::from(HRESULT::from_win32(status.0)))
}

fn refresh_shell() {
    unsafe { SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, None, None) };
}
