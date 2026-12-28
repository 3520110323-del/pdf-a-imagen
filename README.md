# PDF a imagen
Aplicación de escritorio para convertir páginas PDF a PNG o JPG.

## Generar el instalador de Windows
En Windows 10/11 x64 instala la toolchain MSVC de Rust estable (`rustup toolchain install stable-x86_64-pc-windows-msvc`), Visual Studio Build Tools con C++ y [Inno Setup 6](https://jrsoftware.org/isinfo.php). Desde la raíz del repositorio ejecuta en PowerShell:

```powershell
.\scripts\build-windows.ps1
```

El script ejecuta las pruebas y compila la aplicación, descarga PDFium x64 desde una versión fijada de [pdfium-binaries](https://github.com/bblanchon/pdfium-binaries/releases/tag/chromium/8230), verifica su SHA-256 y genera `dist\pdf-a-imagen-setup-x64.exe` y `dist\pdf-a-imagen-windows-x64.zip`. El instalador incluye `pdfium.dll` y los avisos de licencia de PDFium; no requiere configurar secretos ni instalar Poppler o Ghostscript. En una compilación local se usa la versión de `Cargo.toml`; al crear una etiqueta `vX.Y.Z`, se utiliza esa versión.

## Uso
Al abrir un PDF se muestra su cantidad de páginas. Selecciona páginas (`todas`, `1-3,5`), DPI (36–600), formato/calidad JPG y carpeta; la conversión muestra progreso sin bloquear la interfaz. Nombres: `documento_pagina_001.png`. Las salidas existentes nunca se reemplazan; se informa el primer conflicto. Los PDF cifrados requieren contraseña, función aún no implementada.

## Pruebas
`cargo test`

## Distribución
GitHub Actions ejecuta el mismo script en `workflow_dispatch` y al publicar una etiqueta `v*`. El flujo deja disponibles como artefactos el instalador y el ZIP; en etiquetas, adjunta ambos a la publicación de GitHub. El instalador crea accesos directos y se desinstala desde la configuración de Aplicaciones de Windows. El ZIP incluye el ejecutable, PDFium y sus avisos de licencia. No se afirma que el paquete sea autónomo o portable sin verificarlo en Windows limpio.

## Solución de problemas
Si Windows bloquea la descarga del instalador, comprueba sus propiedades y permite la ejecución solo si procede de una publicación oficial del repositorio. PDFs protegidos, dañados o con páginas fuera del rango muestran un error legible.

MIT. Ver LICENSE.
