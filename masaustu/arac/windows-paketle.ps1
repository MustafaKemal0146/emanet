# Copyright © 2026 Mustafa Kemal Çıngıl
# SPDX-License-Identifier: AGPL-3.0-only
#
# Windows paketini derler: emanet.exe (komut satırı) + EmanetKasa.exe (masaüstü uygulaması).
# Çıktı: cikti\Emanet\windows\ (içinde SHA256SUMS.txt), depo kökünde.
#
#   powershell -ExecutionPolicy Bypass -File masaustu\arac\windows-paketle.ps1
#
# İsteğe bağlı sabit sürüm WebView2 (indirilmiş .cab dosyası ve SHA-256 özeti):
#   powershell -ExecutionPolicy Bypass -File masaustu\arac\windows-paketle.ps1 `
#     -WebView2Cab C:\indirilenler\webview2.cab -WebView2Sha256 <özet>
# Verilmezse webview2\ klasörü eklenmez; uygulama Windows'ta kurulu WebView2'yi kullanır
# (Windows 11'de hazır gelir, güncel Windows 10'da da Windows Update ile gelir).
#
# Windows PowerShell 5.1 ile uyumludur. Dosya UTF-8 BOM ile kaydedilmiştir; BOM'u silmeyin,
# yoksa 5.1 Türkçe karakterleri yanlış okur.

param(
    [string]$WebView2Cab = "",
    [string]$WebView2Sha256 = ""
)

$ErrorActionPreference = "Stop"
$Kok = (Resolve-Path (Join-Path $PSScriptRoot "..\..")).Path
$Cikti = Join-Path $Kok "cikti"

function Calistir([string]$Ne, [scriptblock]$Is) {
    Write-Host ""
    Write-Host "==> $Ne" -ForegroundColor Cyan
    # Cargo/npm ilerlemeyi stderr'e yazar. 5.1'de çıktı yönlendirilince bu satırlar hata kaydına
    # dönüşüp betiği durdurabilir; o yüzden stderr düz metne çevrilip ekrana basılır.
    $onceki = $ErrorActionPreference
    $ErrorActionPreference = "Continue"
    try { & $Is 2>&1 | ForEach-Object { "$_" } }
    finally { $ErrorActionPreference = $onceki }
    if ($LASTEXITCODE -ne 0) { throw "$Ne başarısız oldu (çıkış kodu $LASTEXITCODE)." }
}

foreach ($arac in @("cargo", "npm.cmd")) {
    if (-not (Get-Command $arac -ErrorAction SilentlyContinue)) {
        throw "$arac bulunamadı. Kurulumdan sonra terminali kapatıp yeniden açtınız mı?"
    }
}

Push-Location $Kok
try {
    Calistir "Komut satırı (emanet.exe)" { cargo build --release --locked -p emanet-cli }

    Set-Location (Join-Path $Kok "masaustu")
    Calistir "npm paketleri" { npm.cmd ci }
    Calistir "Arayüz (dist)" { npm.cmd run build }

    # Masaüstü uygulaması doğrudan cargo ile derlenir. `tauri build --no-bundle` de tam olarak
    # bunu yapar (beforeBuildCommand + cargo build --release --features tauri/custom-protocol),
    # ama Node -> Tauri aracı -> cargo zincirinde Windows'ta bağlayıcı SDK kütüphanesini
    # (dbghelp.lib, LNK1181) bulamadı; aynı derleme doğrudan cargo ile sorunsuz geçti.
    # Doğrudan çağrı ayrıca --locked ile komut satırıyla aynı tekrarlanabilirliği sağlar.
    Set-Location (Join-Path $Kok "masaustu\src-tauri")
    Calistir "Masaüstü uygulaması (EmanetKasa.exe)" { cargo build --release --locked --features tauri/custom-protocol }
    Set-Location $Kok

    Write-Host ""
    Write-Host "==> Çıktı toplanıyor" -ForegroundColor Cyan
    $Hedef = Join-Path $Cikti "Emanet\windows"
    if (Test-Path $Hedef) { Remove-Item -Recurse -Force $Hedef }
    New-Item -ItemType Directory -Force $Hedef | Out-Null
    Copy-Item (Join-Path $Kok "target\release\emanet.exe") $Hedef
    Copy-Item (Join-Path $Kok "masaustu\src-tauri\target\release\EmanetKasa.exe") $Hedef

    if ($WebView2Cab) {
        if (-not $WebView2Sha256) { throw "-WebView2Cab verildiyse -WebView2Sha256 de verilmeli." }
        $ozet = (Get-FileHash $WebView2Cab -Algorithm SHA256).Hash.ToLower()
        if ($ozet -ne $WebView2Sha256.ToLower()) { throw "WebView2 .cab özeti tutmadı: $ozet" }
        $gecici = Join-Path $env:TEMP ("emanet-wv2-" + [guid]::NewGuid())
        New-Item -ItemType Directory -Force $gecici | Out-Null
        & expand.exe $WebView2Cab "-F:*" $gecici | Out-Null
        if ($LASTEXITCODE -ne 0) { throw "WebView2 .cab açılamadı." }
        $ic = Get-ChildItem $gecici -Directory | Select-Object -First 1
        Move-Item $ic.FullName (Join-Path $Hedef "webview2")
        Remove-Item -Recurse -Force $gecici
        if (-not (Test-Path (Join-Path $Hedef "webview2\msedgewebview2.exe"))) { throw "webview2 klasörü eksik." }
        Write-Host "Sabit sürüm WebView2 eklendi."
    } else {
        Write-Host "Not: webview2 klasörü eklenmedi; uygulama Windows'ta kurulu WebView2'yi kullanacak."
    }

    # Kurulum USB'ye kopyalarken bu özetle karşılaştırır. Yollar klasöre göreli ve "/" ile
    # (webview2 alt klasörü dahil); satır sonu LF, BOM yok: Linux'taki sha256sum -c de okur.
    $ozetDosyasi = Join-Path $Hedef "SHA256SUMS.txt"
    $kok = (Resolve-Path $Hedef).Path.TrimEnd('\') + '\'
    $satirlar = @(Get-ChildItem $Hedef -File -Recurse | Where-Object { $_.Name -ne "SHA256SUMS.txt" } | Sort-Object FullName | ForEach-Object {
        $h = (Get-FileHash $_.FullName -Algorithm SHA256).Hash.ToLower()
        $goreli = $_.FullName.Substring($kok.Length).Replace('\', '/')
        "$h  $goreli"
    })
    [System.IO.File]::WriteAllText($ozetDosyasi, (($satirlar -join "`n") + "`n"), (New-Object System.Text.UTF8Encoding $false))

    Write-Host ""
    Write-Host "Hazır: $Hedef" -ForegroundColor Green
    Get-ChildItem $Hedef | Format-Table Name, @{ Name = "MB"; Expression = { [math]::Round($_.Length / 1MB, 1) } } -AutoSize
    Get-Content $ozetDosyasi | Select-Object -First 4
    if ($satirlar.Count -gt 4) { Write-Host "... (toplam $($satirlar.Count) dosya)" }
}
finally {
    Pop-Location
}
