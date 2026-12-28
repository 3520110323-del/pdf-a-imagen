param(
    [string]$AppVersion
)

$ErrorActionPreference = "Stop"
$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
$target = "x86_64-pc-windows-msvc"
$pdfiumVersion = "chromium/8230"
$pdfiumArchiveUrl = "https://github.com/bblanchon/pdfium-binaries/releases/download/chromium/8230/pdfium-win-x64.tgz"
$pdfiumArchiveSha256 = "87e9e231c61305fb571cd18e2fa19f9d95a2f3604bd2214a82153da9bfaebdfa"
$distDir = Join-Path $repoRoot "dist"
$workDir = Join-Path ([System.IO.Path]::GetTempPath()) "pdf-a-imagen-$([guid]::NewGuid().ToString('N'))"

Push-Location $repoRoot
try {
    if ([string]::IsNullOrWhiteSpace($AppVersion)) {
        if ($env:GITHUB_REF_TYPE -eq "tag" -and $env:GITHUB_REF_NAME -match "^v(.+)$") {
            $AppVersion = $Matches[1]
        }
        else {
            $metadataJson = & cargo metadata --no-deps --format-version 1
            if ($LASTEXITCODE -ne 0) {
                throw "No se pudo leer la versión del paquete con cargo metadata."
            }
            $metadata = $metadataJson | ConvertFrom-Json
            $AppVersion = ($metadata.packages | Where-Object { $_.name -eq "pdf-a-imagen" } | Select-Object -First 1).version
        }
    }

    if ($AppVersion -notmatch "^\d+\.\d+\.\d+([-.][0-9A-Za-z.-]+)?$") {
        throw "Versión no válida para el instalador: $AppVersion"
    }

    New-Item -ItemType Directory -Force -Path $workDir, $distDir | Out-Null

    & cargo test --locked --target $target
    if ($LASTEXITCODE -ne 0) {
        throw "Fallaron las pruebas de Rust."
    }

    & cargo build --locked --release --target $target
    if ($LASTEXITCODE -ne 0) {
        throw "Falló la compilación para Windows x64."
    }

    $pdfiumArchive = Join-Path $workDir "pdfium-win-x64.tgz"
    Invoke-WebRequest -Uri $pdfiumArchiveUrl -OutFile $pdfiumArchive
    $actualHash = (Get-FileHash -LiteralPath $pdfiumArchive -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($actualHash -ne $pdfiumArchiveSha256) {
        throw "La suma SHA-256 de PDFium no coincide; se cancela el empaquetado."
    }

    & tar.exe -xzf $pdfiumArchive -C $workDir
    if ($LASTEXITCODE -ne 0) {
        throw "No se pudo extraer el paquete de PDFium."
    }

    Copy-Item -LiteralPath (Join-Path $repoRoot "target\$target\release\pdf-a-imagen.exe") -Destination $distDir -Force
    Copy-Item -LiteralPath (Join-Path $workDir "bin\pdfium.dll") -Destination $distDir -Force
    Copy-Item -LiteralPath (Join-Path $workDir "LICENSE") -Destination (Join-Path $distDir "LICENSE-PDFIUM.txt") -Force

    $licensesDir = Join-Path $distDir "licenses"
    if (Test-Path -LiteralPath $licensesDir) {
        Remove-Item -LiteralPath $licensesDir -Recurse -Force
    }
    Copy-Item -LiteralPath (Join-Path $workDir "licenses") -Destination $licensesDir -Recurse

    $iscc = Get-Command "ISCC.exe" -ErrorAction SilentlyContinue
    if ($null -eq $iscc) {
        $innoPaths = @(
            (Join-Path ${env:ProgramFiles(x86)} "Inno Setup 6\ISCC.exe"),
            (Join-Path $env:ProgramFiles "Inno Setup 6\ISCC.exe")
        )
        $isccPath = $innoPaths | Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1
    }
    else {
        $isccPath = $iscc.Source
    }
    if (-not $isccPath) {
        throw "No se encontró ISCC.exe. Instala Inno Setup 6 y vuelve a ejecutar el script."
    }

    $setupPath = Join-Path $distDir "pdf-a-imagen-setup-x64.exe"
    if (Test-Path -LiteralPath $setupPath) {
        Remove-Item -LiteralPath $setupPath -Force
    }
    & $isccPath "/DAppVersion=$AppVersion" "installer\setup.iss"
    if ($LASTEXITCODE -ne 0) {
        throw "Inno Setup no pudo generar el instalador."
    }

    $zipPath = Join-Path $distDir "pdf-a-imagen-windows-x64.zip"
    if (Test-Path -LiteralPath $zipPath) {
        Remove-Item -LiteralPath $zipPath -Force
    }
    Push-Location $distDir
    try {
        Compress-Archive -Path "pdf-a-imagen.exe", "pdfium.dll", "LICENSE-PDFIUM.txt", "licenses" -DestinationPath $zipPath
    }
    finally {
        Pop-Location
    }

    Write-Host "Instalador: $setupPath"
    Write-Host "ZIP de Windows: $zipPath"
    Write-Host "PDFium incluido: $pdfiumVersion"
}
finally {
    Pop-Location
    if (Test-Path -LiteralPath $workDir) {
        Remove-Item -LiteralPath $workDir -Recurse -Force
    }
}
