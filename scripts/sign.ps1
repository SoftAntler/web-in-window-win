param(
    [string]$ExePath = "target\release\web-in-window.exe",
    [string]$Subject = "CN=SoftAntler Dev, O=SoftAntler",
    [string]$CertExportPath = "dist\SoftAntler-Dev.cer"
)

$ErrorActionPreference = "Stop"

if (-not (Test-Path $ExePath)) {
    throw "Executable not found: $ExePath"
}

$signtool = Get-Command signtool.exe -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Source
if (-not $signtool) {
    $kitRoot = "C:\Program Files (x86)\Windows Kits\10\bin"
    if (Test-Path $kitRoot) {
        $signtool = Get-ChildItem -Path $kitRoot -Filter "signtool.exe" -Recurse -ErrorAction SilentlyContinue |
            Where-Object { $_.FullName -match '\\x64\\' } |
            Sort-Object FullName -Descending |
            Select-Object -First 1 -ExpandProperty FullName
    }
}

$cert = Get-ChildItem -Path Cert:\CurrentUser\My -CodeSigningCert -ErrorAction SilentlyContinue |
    Where-Object { $_.Subject -eq $Subject -and $_.NotAfter -gt (Get-Date) } |
    Sort-Object NotAfter -Descending |
    Select-Object -First 1

if (-not $cert) {
    $cert = New-SelfSignedCertificate `
        -Type CodeSigningCert `
        -Subject $Subject `
        -CertStoreLocation "Cert:\CurrentUser\My" `
        -KeyAlgorithm RSA `
        -KeyLength 2048 `
        -HashAlgorithm SHA256 `
        -NotAfter (Get-Date).AddYears(3)
}

$exportDir = Split-Path -Path $CertExportPath -Parent
if ($exportDir -and -not (Test-Path $exportDir)) {
    New-Item -ItemType Directory -Path $exportDir -Force | Out-Null
}
Export-Certificate -Cert $cert -FilePath $CertExportPath -Force | Out-Null

if ($signtool) {
    & $signtool sign /sha1 $cert.Thumbprint /fd SHA256 /tr "http://timestamp.digicert.com" /td SHA256 /d "Web in Window" /du "https://github.com/SoftAntler/web-in-window-win" $ExePath
    if ($LASTEXITCODE -ne 0) {
        & $signtool sign /sha1 $cert.Thumbprint /fd SHA256 /d "Web in Window" /du "https://github.com/SoftAntler/web-in-window-win" $ExePath
        if ($LASTEXITCODE -ne 0) {
            throw "signtool failed with exit code $LASTEXITCODE"
        }
    }
} else {
    $result = Set-AuthenticodeSignature -FilePath $ExePath -Certificate $cert -HashAlgorithm SHA256
    if ($result.Status -eq "HashMismatch" -or $result.Status -eq "NotSigned") {
        throw "Set-AuthenticodeSignature failed: $($result.Status)"
    }
}

$sig = Get-AuthenticodeSignature -FilePath $ExePath
Write-Host "Signer: $($sig.SignerCertificate.Subject)"
Write-Host "Thumbprint: $($sig.SignerCertificate.Thumbprint)"
Write-Host "Status: $($sig.Status)"
Write-Host "Public cert exported to: $CertExportPath"
