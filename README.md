# Copiar Ruta

Añade «Copiar ruta» al menú del clic derecho de Windows. Publicado en https://ruta.ivaluetool.com

- Compilar y montar la web: `powershell -ExecutionPolicy Bypass -File build.ps1`
- Desplegar: `cd web` y `npx wrangler deploy`
- Pruebas: `cargo test --release`
- Cambiar la versión: solo en `Cargo.toml`.
- Icono: `assets\make_icon.ps1`

## Cómo funciona

- Archivos, carpetas y unidades: Explorer arranca el exe como servidor COM (`-Embedding`) y le entrega toda la selección de una vez.
- Fondo de una carpeta o del escritorio: `--copiar "%V"`.
- Instalación solo en el usuario actual (`%LOCALAPPDATA%\Programs\CopiarRuta` y claves en HKCU).
- `--instalar` / `--quitar` admiten `--silencio`.

Licencia MIT (ver LICENSE). El ejecutable se compila en GitHub Actions (.github/workflows/build.yml).

El ejecutable no está firmado. Cuando se firme, quitar el aviso de la sección «Antes de abrirlo» de la web.

## Firma de código

Solicitud en trámite: Free code signing provided by [SignPath.io](https://signpath.io), certificate by [SignPath Foundation](https://signpath.org). Este texto se actualizará cuando la solicitud sea aprobada.
