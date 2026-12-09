#!/usr/bin/env pwsh
# Empaqueta visor-dlis para Windows en un .zip verificable.
#
# Uso:
#   scripts/empaquetar-windows.ps1 -Binario <ruta.exe> -Arch <x86|x86_64|arm64> [-Salida <dir>]
#
# El paquete es para uso interno: no hay LICENSE elegida y no se concede
# permiso de redistribución. No sobrescribe paquetes existentes.

[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)][string]$Binario,
    [Parameter(Mandatory = $true)][ValidateSet("x86", "x86_64", "arm64")][string]$Arch,
    [string]$Salida = "",
    [string]$Version = ""
)

$ErrorActionPreference = "Stop"

$raiz = Split-Path -Parent $PSScriptRoot
if (-not $Salida) { $Salida = Join-Path $raiz "dist" }
if (-not $Version) {
    $texto = Get-Content (Join-Path $raiz "Cargo.toml") -Raw
    if ($texto -match '(?m)^version\s*=\s*"([^"]+)"') {
        $Version = $Matches[1]
    } else {
        throw "No se pudo leer la versión en Cargo.toml"
    }
}

if (-not (Test-Path -LiteralPath $Binario -PathType Leaf)) {
    throw "No existe el binario: $Binario"
}
New-Item -ItemType Directory -Force -Path $Salida | Out-Null
$Salida = (Resolve-Path -LiteralPath $Salida).Path

$nombre = "visor-dlis-$Version-windows-$Arch"
$zip = Join-Path $Salida "$nombre.zip"
$checksum = "$zip.sha256"
if ((Test-Path -LiteralPath $zip) -or (Test-Path -LiteralPath $checksum)) {
    throw "El paquete ya existe y no se sobrescribe: $zip"
}

$temporal = Join-Path ([IO.Path]::GetTempPath()) ("visor-dlis-paquete-" + [guid]::NewGuid().ToString("N"))
$stage = Join-Path $temporal $nombre
New-Item -ItemType Directory -Force -Path $stage | Out-Null
$utf8 = New-Object System.Text.UTF8Encoding($false)

try {
    Copy-Item -LiteralPath $Binario -Destination (Join-Path $stage "visor-dlis.exe")
    Copy-Item -LiteralPath (Join-Path $raiz "README.md") -Destination (Join-Path $stage "README.md")
    New-Item -ItemType Directory -Force -Path (Join-Path $stage "docs") | Out-Null
    foreach ($documento in @("distribucion.md", "sbom.md", "memo-seguridad.md", "glosario.md")) {
        Copy-Item -LiteralPath (Join-Path (Join-Path $raiz "docs") $documento) `
            -Destination (Join-Path (Join-Path $stage "docs") $documento)
    }

    $licencia = $null
    foreach ($candidato in @("LICENSE", "LICENSE.md", "LICENSE.txt", "COPYING", "COPYING.md")) {
        $ruta = Join-Path $raiz $candidato
        if (Test-Path -LiteralPath $ruta -PathType Leaf) {
            Copy-Item -LiteralPath $ruta -Destination (Join-Path $stage $candidato)
            $licencia = $candidato
            break
        }
    }
    if ($licencia) {
        $licenciaLinea = "Licencia: ver $licencia."
    } else {
        $nota = @"
NOTA SOBRE LA LICENCIA

Este paquete NO incluye una licencia de software.

El proyecto visor-dlis todavía no ha elegido una licencia de distribución.
La ausencia de LICENSE no concede ningún permiso: no se autoriza la
redistribución, la modificación ni el uso comercial del binario o de sus
documentos.

El corpus DLIS usado durante el desarrollo tampoco se incluye en este paquete.
Cada usuario debe aportar sus propios archivos con permiso para usarlos.

Esta nota es informativa y no sustituye a una licencia.
"@
        [IO.File]::WriteAllText((Join-Path $stage "NOTA-LICENCIA.txt"), $nota, $utf8)
        $licenciaLinea = "Licencia: pendiente. No se concede permiso de redistribución; ver NOTA-LICENCIA.txt."
    }

    if ($Arch -eq "x86") {
        $limite = "Compilación de 32 bits: archivos DLIS de hasta 128 MiB. Los archivos mayores requieren la versión de 64 bits."
    } else {
        $limite = "Compilación de 64 bits: archivos DLIS de hasta 512 MiB."
    }

    $fecha = (Get-Date).ToUniversalTime().ToString("yyyy-MM-ddTHH:mm:ssZ")
    $leeme = @"
VISOR DLIS $Version - Windows $Arch
Generado: $fecha

CONTENIDO
  visor-dlis.exe          Binario de la aplicación
  README.md               Guía de uso y alcance
  LEEME.txt               Este archivo
  SHA256SUMS              SHA-256 de cada archivo del paquete
  docs/                   Documentos seleccionados
  $licenciaLinea

REQUISITOS
  Windows 10/11 ($Arch). Servidor gráfico nativo y OpenGL 3.3 o superior.
  Si la compilación usa la CRT dinámica, instala el redistribuible de
  Visual C++ 2015-2022.

CÓMO EJECUTAR
  Descomprime el ZIP y ejecuta:
    visor-dlis.exe
  Para abrir un DLIS directamente:
    visor-dlis.exe C:\ruta\al\archivo.dlis

VERIFICAR LA INTEGRIDAD
  En PowerShell, dentro del directorio descomprimido:
    Get-FileHash visor-dlis.exe -Algorithm SHA256
  Compara con la línea correspondiente de SHA256SUMS.

LÍMITES
  - $limite
  - No se ha probado en una máquina limpia.
  - No hay instalador ni firma de código; SmartScreen puede advertir.
  - El corpus DLIS no se incluye.
  - $licenciaLinea
  - El binario no incorpora un SBOM; el informe se publica aparte.
"@
    [IO.File]::WriteAllText((Join-Path $stage "LEEME.txt"), $leeme, $utf8)

    $archivos = Get-ChildItem -LiteralPath $stage -Recurse -File |
        Where-Object { $_.Name -ne "SHA256SUMS" } |
        Sort-Object FullName
    $lineas = foreach ($archivo in $archivos) {
        $relativo = $archivo.FullName.Substring($stage.Length + 1).Replace('\', '/')
        $hash = (Get-FileHash -LiteralPath $archivo.FullName -Algorithm SHA256).Hash.ToLower()
        "$hash  $relativo"
    }
    [IO.File]::WriteAllLines((Join-Path $stage "SHA256SUMS"), $lineas, $utf8)

    Compress-Archive -Path $stage -DestinationPath $zip -CompressionLevel Optimal
    $hashZip = (Get-FileHash -LiteralPath $zip -Algorithm SHA256).Hash.ToLower()
    "$hashZip  $nombre.zip" | Out-File -FilePath $checksum -Encoding ascii

    # Verificación: el ZIP se puede expandir, el ejecutable existe y cada
    # archivo coincide con SHA256SUMS.
    $verificar = Join-Path $temporal "verificar"
    Expand-Archive -LiteralPath $zip -DestinationPath $verificar
    $extraido = Join-Path $verificar $nombre
    if (-not (Test-Path -LiteralPath $extraido -PathType Container)) {
        # Compress-Archive puede incluir solo el contenido según la versión.
        $extraido = $verificar
    }
    if (-not (Test-Path -LiteralPath (Join-Path $extraido "visor-dlis.exe"))) {
        throw "Falta visor-dlis.exe dentro del ZIP"
    }
    $shaLeido = (Get-Content -LiteralPath $checksum -Raw).Split(" ")[0]
    if ($shaLeido -ne $hashZip) { throw "El SHA-256 externo no coincide" }
    $lineasLeidas = Get-Content -LiteralPath (Join-Path $extraido "SHA256SUMS")
    foreach ($linea in $lineasLeidas) {
        if ($linea -notmatch '^([0-9a-f]{64})  (.+)$') {
            throw "Línea inválida en SHA256SUMS: $linea"
        }
        $esperado = $Matches[1]
        $relativo = $Matches[2]
        $archivo = Join-Path $extraido ($relativo.Replace('/', '\'))
        if (-not (Test-Path -LiteralPath $archivo -PathType Leaf)) {
            throw "Falta en el ZIP: $relativo"
        }
        $actual = (Get-FileHash -LiteralPath $archivo -Algorithm SHA256).Hash.ToLower()
        if ($actual -ne $esperado) { throw "SHA-256 no coincide: $relativo" }
    }

    $tamano = (Get-Item -LiteralPath $zip).Length
    Write-Host ""
    Write-Host "Paquete Windows creado y verificado:"
    Write-Host "  archivo:  $zip"
    Write-Host "  tamaño:   $tamano bytes"
    Write-Host "  sha256:   $hashZip"
    Write-Host "  arch:     $Arch"
    Write-Host "  licencia: $licenciaLinea"
} finally {
    if (Test-Path -LiteralPath $temporal) {
        Remove-Item -LiteralPath $temporal -Recurse -Force -ErrorAction SilentlyContinue
    }
}
