#!/usr/bin/env pwsh
# Descarga y verifica el DLIS público de IODP en Windows.
# El archivo es CC0 y no se versiona en el repositorio.
$ErrorActionPreference = "Stop"

$raiz = Split-Path -Parent $PSScriptRoot
$url = "https://mlp.ldeo.columbia.edu/data/iodp-usio/exp390/U1557D/dlis/original/390-U1557D_TripleCombo_011PUP.DLIS"
$sha = "32fee639a4ec0f7fb4edb0ab56f3aee023f71cf33791f1a2dc23e5aa7e8a3a3e"
$dir = Join-Path (Join-Path $raiz "archivos_dlis") "iodp-exp390-u1557d"
$file = Join-Path $dir "390-U1557D_TripleCombo_011PUP.DLIS"

New-Item -ItemType Directory -Force -Path $dir | Out-Null

if (Test-Path -LiteralPath $file -PathType Leaf) {
    $actual = (Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash.ToLower()
    if ($actual -eq $sha) {
        Write-Host "IODP ya descargado y verificado: $file"
        exit 0
    }
}

$temporal = "$file.tmp." + [guid]::NewGuid().ToString("N")
try {
    Write-Host "Descargando $url"
    $curl = Get-Command curl.exe -ErrorAction SilentlyContinue
    if (-not $curl) {
        $curl = Get-Command curl -ErrorAction SilentlyContinue
    }
    if ($curl) {
        & $curl.Source --location --fail --show-error --retry 3 --retry-delay 2 `
            --connect-timeout 20 --output $temporal $url
        if ($LASTEXITCODE -ne 0) {
            throw "curl falló con código $LASTEXITCODE al descargar el DLIS de IODP."
        }
    } else {
        Invoke-WebRequest -Uri $url -OutFile $temporal -UseBasicParsing
    }
    $actual = (Get-FileHash -LiteralPath $temporal -Algorithm SHA256).Hash.ToLower()
    if ($actual -ne $sha) {
        throw "El SHA-256 del DLIS de IODP no coincide."
    }
    Move-Item -LiteralPath $temporal -Destination $file -Force
    Write-Host "IODP descargado y verificado: $file"
} finally {
    if (Test-Path -LiteralPath $temporal) {
        Remove-Item -LiteralPath $temporal -Force -ErrorAction SilentlyContinue
    }
}
