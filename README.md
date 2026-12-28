# PDF a imagen
Aplicación de escritorio para convertir páginas PDF a PNG o JPG.

## Requisitos y compilación
Rust estable y Cargo. En Windows 10/11 x64 instala Rust desde rustup y ejecuta `cargo build --release` (MSVC toolchain y Visual Studio Build Tools C++ requeridos por dependencias gráficas). PDFium se carga dinámicamente desde `pdfium.dll`; la aplicación no es autónoma hasta distribuir esa DLL compatible junto al ejecutable. Consigue una compilación PDFium de confianza, coloca `pdfium.dll` junto a `pdf-a-imagen.exe`. No se instala Poppler ni Ghostscript.

## Uso
Selecciona PDF, páginas (`todas`, `1-3,5`), DPI (36–600), formato/calidad JPG, carpeta y pulsa Convertir. Nombres: `documento_pagina_001.png`. Las salidas existentes nunca se reemplazan; se informa el primer conflicto. Los PDF cifrados requieren contraseña, función aún no implementada.

## Pruebas
`cargo test`

## Distribución
GitHub Actions compila Windows x64 y empaqueta EXE más `pdfium.dll` (debe configurarse el secreto/recurso `PDFIUM_DLL_BASE64` con DLL x64 compatible) en ZIP. Sin esa DLL, el ejecutable no arranca la conversión. No se declara portable/autónomo. Desinstalación: elimina la carpeta extraída.

## Solución de problemas
Si falta PDFium, instala `pdfium.dll` junto al EXE. PDFs protegidos, dañados o con páginas fuera del rango muestran error legible.

MIT. Ver LICENSE.
