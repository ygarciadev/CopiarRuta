// Copiar Ruta: añade "Copiar ruta" al menú del clic derecho del Explorador de Windows.
//
// - Sin argumentos: ventana para instalar o quitar.
// - --instalar / --quitar [--silencio]: lo mismo sin preguntar.
// - --copiar "<ruta>": copia una ruta (clic derecho sobre el fondo de una carpeta).
// - -Embedding: lo usa Explorer sobre archivos, carpetas y unidades. Entrega TODA la selección
//   de una sola vez (COM IDropTarget), así copiar 200 archivos abre un solo proceso.
#![windows_subsystem = "windows"]

mod clipboard;
mod server;
mod setup;

use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::UI::Controls::{
    TaskDialogIndirect, TASKDIALOGCONFIG, TASKDIALOGCONFIG_0, TASKDIALOG_BUTTON,
    TDF_ALLOW_DIALOG_CANCELLATION, TDF_USE_COMMAND_LINKS,
};
use windows::Win32::UI::WindowsAndMessaging::{
    LoadIconW, MessageBoxW, MB_ICONERROR, MB_ICONINFORMATION, MB_OK,
};

const TITLE: PCWSTR = w!("Copiar Ruta");
const BTN_INSTALL: i32 = 101;
const BTN_REMOVE: i32 = 102;

const MSG_INSTALLED: &str = "Listo.\n\nHaz clic derecho sobre un archivo, una carpeta o una unidad y elige «Copiar ruta».\n\nEn Windows 11 la opción está dentro de «Mostrar más opciones» (o con Mayús + F10).";
const MSG_REMOVED: &str = "Copiar Ruta se quitó de este equipo.";

fn main() {
    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    let first = args.first().map(|a| a.to_ascii_lowercase()).unwrap_or_default();
    let silent = args.iter().any(|a| a.eq_ignore_ascii_case("--silencio"));

    match first.as_str() {
        "-embedding" | "/embedding" => report(server::run(), silent),
        "--copiar" => {
            let path = args.get(1).map(|p| fix_root(p)).unwrap_or_default();
            if !path.is_empty() {
                report(clipboard::copy(&path), silent);
            }
        }
        "--instalar" => finish(setup::install(), MSG_INSTALLED, silent),
        "--quitar" => finish(setup::remove(), MSG_REMOVED, silent),
        _ => interactive(),
    }
}

/// Explorer pasa la raíz de una unidad como "C:\" y la barra final escapa la comilla: llega C:"
fn fix_root(path: &str) -> String {
    match path.trim_end().strip_suffix('"') {
        Some(rest) => format!("{rest}\\"),
        None => path.to_string(),
    }
}

fn report(result: windows::core::Result<()>, silent: bool) {
    if let Err(e) = result {
        if !silent {
            message(&format!("No se pudo completar la operación.\n\n{}", e.message()), true);
        }
        std::process::exit(1);
    }
}

fn finish(result: windows::core::Result<()>, ok_text: &str, silent: bool) {
    let ok = result.is_ok();
    report(result, silent);
    if ok && !silent {
        message(ok_text, false);
    }
}

fn message(text: &str, error: bool) {
    let body = HSTRING::from(text);
    let icon = if error { MB_ICONERROR } else { MB_ICONINFORMATION };
    unsafe {
        MessageBoxW(None, &body, TITLE, MB_OK | icon);
    }
}

fn interactive() {
    let installed = setup::is_installed();
    let mut pressed = 0;
    let install_text = if installed {
        w!("Reinstalar o actualizar\nVuelve a registrar la opción del menú")
    } else {
        w!("Instalar\nSolo para tu usuario, sin permisos de administrador")
    };
    let mut buttons = vec![TASKDIALOG_BUTTON { nButtonID: BTN_INSTALL, pszButtonText: install_text }];
    if installed {
        buttons.push(TASKDIALOG_BUTTON {
            nButtonID: BTN_REMOVE,
            pszButtonText: w!("Quitar\nElimina la opción del menú y el programa"),
        });
    }
    let heading = if installed {
        w!("Copiar Ruta está instalado")
    } else {
        w!("Añade «Copiar ruta» al clic derecho")
    };
    let instance = unsafe {
        windows::Win32::System::LibraryLoader::GetModuleHandleW(None).unwrap_or_default()
    };
    // El icono incrustado por winresource tiene el identificador 1.
    let icon = unsafe { LoadIconW(Some(instance.into()), PCWSTR(1 as *const u16)).unwrap_or_default() };
    let config = TASKDIALOGCONFIG {
        cbSize: std::mem::size_of::<TASKDIALOGCONFIG>() as u32,
        dwFlags: TDF_USE_COMMAND_LINKS | TDF_ALLOW_DIALOG_CANCELLATION
            | windows::Win32::UI::Controls::TDF_USE_HICON_MAIN,
        pszWindowTitle: TITLE,
        Anonymous1: TASKDIALOGCONFIG_0 { hMainIcon: icon },
        pszMainInstruction: heading,
        pszContent: w!("Copia la ruta completa de archivos, carpetas y unidades, sin comillas. Si seleccionas varios, copia una ruta por línea."),
        pszFooter: w!("Gratis · ivaluetool.com"),
        cButtons: buttons.len() as u32,
        pButtons: buttons.as_ptr(),
        nDefaultButton: BTN_INSTALL,
        ..Default::default()
    };
    let shown = unsafe { TaskDialogIndirect(&config, Some(&mut pressed), None, None) };
    if shown.is_err() {
        report(shown, false);
    }
    match pressed {
        BTN_INSTALL => finish(setup::install(), MSG_INSTALLED, false),
        BTN_REMOVE => finish(setup::remove(), MSG_REMOVED, false),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::fix_root;

    #[test]
    fn raiz_de_unidad() {
        assert_eq!(fix_root("C:\""), "C:\\");
        assert_eq!(fix_root("C:\" "), "C:\\");
        assert_eq!(fix_root("C:\\Datos"), "C:\\Datos");
    }
}
