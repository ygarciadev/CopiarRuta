# Compila Copiar Ruta, deja el ejecutable en dist\ y monta la web (web\public).
# Después: cd web ; npx wrangler deploy
$ErrorActionPreference = 'Stop'
$root = $PSScriptRoot
$utf8 = New-Object System.Text.UTF8Encoding $false
$cargoToml = [System.IO.File]::ReadAllText((Join-Path $root 'Cargo.toml'), $utf8)
$ver = [regex]::Match($cargoToml, '(?m)^version = "([^"]+)"').Groups[1].Value
$name = "CopiarRuta-$ver.exe"
$dist = Join-Path $root 'dist'
$web = Join-Path $root 'web'
$downloads = Join-Path $web 'public\downloads'

Push-Location $root
cmd /c "cargo build --release 2>&1"
$exitCode = $LASTEXITCODE
Pop-Location
if ($exitCode -ne 0) { throw 'Falló la compilación.' }

New-Item -ItemType Directory -Force $dist, $downloads | Out-Null
$built = Join-Path $root 'target\release\CopiarRuta.exe'
Copy-Item $built (Join-Path $dist $name) -Force
Remove-Item (Join-Path $downloads 'CopiarRuta-*.exe') -Force
Copy-Item $built (Join-Path $downloads $name) -Force
Copy-Item (Join-Path $root 'assets\icon.ico') (Join-Path $web 'public\favicon.ico') -Force
Copy-Item (Join-Path $root 'assets\icon-256.png') (Join-Path $web 'public\icono.png') -Force

$size = (Get-Item $built).Length
$map = @{
    '{{VERSION}}' = $ver
    '{{KB}}'      = [string][math]::Round($size / 1KB)
    '{{SHA}}'     = (Get-FileHash $built -Algorithm SHA256).Hash.ToLower()
}
$html = [System.IO.File]::ReadAllText((Join-Path $web 'src\index.template.html'), $utf8)
foreach ($k in $map.Keys) { $html = $html.Replace($k, $map[$k]) }
[System.IO.File]::WriteAllText((Join-Path $web 'public\index.html'), $html, $utf8)
$map.GetEnumerator() | ForEach-Object { "{0} = {1}" -f $_.Key, $_.Value }
