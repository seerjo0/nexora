# Assina um binário Windows com Authenticode (SHA-256 + timestamp).
# Chamado pelo Tauri Bundler via `bundle.windows.signCommand` (%1 = caminho do arquivo)
# somente quando os secrets WINDOWS_CERT_PFX e WINDOWS_CERT_PASSWORD estão configurados.
param(
  [Parameter(Mandatory = $true, Position = 0)]
  [string]$File
)

$ErrorActionPreference = "Stop"

if (-not $env:WINDOWS_CERT_PFX -or -not $env:WINDOWS_CERT_PASSWORD) {
  throw "Certificado de assinatura não configurado (WINDOWS_CERT_PFX / WINDOWS_CERT_PASSWORD)."
}

$pfx = Join-Path $env:RUNNER_TEMP "nexora-code-signing.pfx"
[IO.File]::WriteAllBytes($pfx, [Convert]::FromBase64String($env:WINDOWS_CERT_PFX))

$timestamp = if ($env:WINDOWS_TIMESTAMP_URL) {
  $env:WINDOWS_TIMESTAMP_URL
} else {
  "http://timestamp.digicert.com"
}

try {
  & signtool.exe sign `
    /f $pfx `
    /p $env:WINDOWS_CERT_PASSWORD `
    /fd SHA256 `
    /tr $timestamp `
    /td SHA256 `
    $File
  if ($LASTEXITCODE -ne 0) {
    throw "signtool falhou para $File (código $LASTEXITCODE)"
  }
  & signtool.exe verify /pa $File
  if ($LASTEXITCODE -ne 0) {
    throw "Verificação de assinatura falhou para $File"
  }
} finally {
  Remove-Item -Force $pfx -ErrorAction SilentlyContinue
}
