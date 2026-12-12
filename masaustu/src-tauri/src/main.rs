// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only

//! Emanet masaüstü uygulaması: Tauri kabuğu.
//!
//! Bu dosya yalnızca köprüdür. Şifreleme ve kasa işlemleri `emanet-uygulama` (ve onun altındaki
//! `emanet-vault`, `emanet-core`) içinde, Rust tarafında yapılır. Arayüze hiçbir anahtar gitmez;
//! arayüz yalnızca dosya adlarını, boyutları ve kullanıcının açtığı dosyanın içeriğini (bellekte) görür.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![forbid(unsafe_code)]

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use emanet_uygulama::usb::{self, ProgramDurumu, Sistem};
use emanet_uygulama::{
    surucu, AcilisOzeti, Durum, EklemeSonucu, Etkinlik, Ilerleme, KasaBilgisi, KurIstegi,
    KurSonucu, Oge, Seviye, SeviyeTahmini, SifreGucu, Sonuc, TaramaSonucu, Tercihler, Uygulama,
    UygulamaHatasi,
};
use tauri::{AppHandle, Emitter, Manager, State};

/// Uygulama durumu: tek kasa, tek kilit.
struct Kabuk {
    uyg: Arc<Mutex<Uygulama>>,
    /// Programın çalıştığı klasör (USB'de `Emanet/<sistem>`).
    kaynak: Option<PathBuf>,
}

fn kilit(u: &Mutex<Uygulama>) -> MutexGuard<'_, Uygulama> {
    // Bir iş parçacığı panik yaptıysa bile kasa durumu tutarlıdır (işlemler kasa katmanında
    // atomiktir); kilidi geri alıp devam ederiz.
    u.lock().unwrap_or_else(|e| e.into_inner())
}

/// Uzun işleri (Argon2id, şifreleme) arayüzü dondurmadan arka planda çalıştırır.
async fn arkada<T, F>(k: &State<'_, Kabuk>, f: F) -> Sonuc<T>
where
    T: Send + 'static,
    F: FnOnce(&mut Uygulama) -> Sonuc<T> + Send + 'static,
{
    let uyg = Arc::clone(&k.uyg);
    tauri::async_runtime::spawn_blocking(move || f(&mut kilit(&uyg)))
        .await
        .map_err(|e| UygulamaHatasi::yeni("diger", format!("iş parçacığı hatası: {e}")))?
}

// ---- Durum ve kurulum ----

#[tauri::command]
fn durum(k: State<'_, Kabuk>) -> Durum {
    kilit(&k.uyg).durum()
}

#[tauri::command]
async fn suruculer() -> Vec<surucu::Surucu> {
    tauri::async_runtime::spawn_blocking(surucu::listele)
        .await
        .unwrap_or_default()
}

#[tauri::command]
fn programlar(k: State<'_, Kabuk>) -> Vec<ProgramDurumu> {
    match &k.kaynak {
        Some(kaynak) => usb::programlar(kaynak),
        None => Vec::new(),
    }
}

#[tauri::command]
async fn seviyeler() -> Sonuc<Vec<SeviyeTahmini>> {
    tauri::async_runtime::spawn_blocking(emanet_uygulama::seviyeleri_olc)
        .await
        .map_err(|e| UygulamaHatasi::yeni("diger", e.to_string()))?
}

#[tauri::command]
fn sifre_gucu(sifre: String) -> SifreGucu {
    emanet_uygulama::sifre_gucu(&sifre)
}

#[tauri::command]
fn kasa_sec(k: State<'_, Kabuk>, klasor: String) -> Durum {
    kilit(&k.uyg).kasa_sec(PathBuf::from(klasor))
}

#[tauri::command]
async fn kur(k: State<'_, Kabuk>, istek: KurIstegi) -> Sonuc<KurSonucu> {
    let kaynak = k.kaynak.clone();
    arkada(&k, move |u| u.kur(istek, kaynak.as_deref())).await
}

#[tauri::command]
async fn ac(k: State<'_, Kabuk>, sifre: String) -> Sonuc<AcilisOzeti> {
    arkada(&k, move |u| u.ac(&sifre)).await
}

#[tauri::command]
async fn kurtarma_ile_ac(
    k: State<'_, Kabuk>,
    anahtar: String,
    yeni_sifre: String,
) -> Sonuc<AcilisOzeti> {
    arkada(&k, move |u| u.kurtarma_ile_ac(&anahtar, &yeni_sifre)).await
}

#[tauri::command]
fn kilitle(k: State<'_, Kabuk>) {
    kilit(&k.uyg).kilitle();
}

// ---- Okuma ----

#[tauri::command]
async fn agac(k: State<'_, Kabuk>) -> Sonuc<Vec<Oge>> {
    arkada(&k, |u| u.agac()).await
}

/// Dosya içeriği ham bayt olarak (JSON'a çevrilmeden) arayüze gider; diske yazılmaz.
#[tauri::command]
async fn onizle(k: State<'_, Kabuk>, yol: String) -> Sonuc<tauri::ipc::Response> {
    arkada(&k, move |u| {
        let mut icerik = u.onizle(&yol)?;
        // Kopyalamadan taşı: Zeroizing boş vektörü siler, içerik IPC'ye geçer.
        Ok(tauri::ipc::Response::new(std::mem::take(&mut *icerik)))
    })
    .await
}

#[tauri::command]
async fn bilgi(k: State<'_, Kabuk>) -> Sonuc<KasaBilgisi> {
    arkada(&k, |u| u.bilgi()).await
}

#[tauri::command]
fn gunluk(k: State<'_, Kabuk>) -> Sonuc<Vec<Etkinlik>> {
    kilit(&k.uyg).gunluk()
}

#[tauri::command]
fn tercihler(k: State<'_, Kabuk>) -> Tercihler {
    kilit(&k.uyg).tercihler()
}

#[tauri::command]
async fn tercihleri_ayarla(k: State<'_, Kabuk>, tercihler: Tercihler) -> Sonuc<Tercihler> {
    arkada(&k, move |u| u.tercihleri_ayarla(tercihler)).await
}

// ---- Yazma ----

#[tauri::command]
async fn ekle(
    uygulama: AppHandle,
    k: State<'_, Kabuk>,
    hedef: String,
    kaynaklar: Vec<String>,
    ustune_yaz: bool,
) -> Sonuc<EklemeSonucu> {
    let kaynaklar: Vec<PathBuf> = kaynaklar.into_iter().map(PathBuf::from).collect();
    arkada(&k, move |u| {
        u.ekle(&hedef, &kaynaklar, ustune_yaz, &mut |i: &Ilerleme| {
            let _ = uygulama.emit("ekleme-ilerleme", i);
        })
    })
    .await
}

#[tauri::command]
async fn disa_aktar(k: State<'_, Kabuk>, yollar: Vec<String>, hedef: String) -> Sonuc<Vec<String>> {
    arkada(&k, move |u| u.disa_aktar(&yollar, Path::new(&hedef))).await
}

#[tauri::command]
async fn klasor_olustur(k: State<'_, Kabuk>, ust: String, ad: String) -> Sonuc<String> {
    arkada(&k, move |u| u.klasor_olustur(&ust, &ad)).await
}

#[tauri::command]
async fn yeniden_adlandir(k: State<'_, Kabuk>, yol: String, ad: String) -> Sonuc<String> {
    arkada(&k, move |u| u.yeniden_adlandir(&yol, &ad)).await
}

#[tauri::command]
async fn tasi(k: State<'_, Kabuk>, yollar: Vec<String>, hedef: String) -> Sonuc<Vec<String>> {
    arkada(&k, move |u| u.tasi(&yollar, &hedef)).await
}

#[tauri::command]
async fn sil(k: State<'_, Kabuk>, yollar: Vec<String>) -> Sonuc<usize> {
    arkada(&k, move |u| u.sil(&yollar)).await
}

// ---- Bakım ve güvenlik ----

#[tauri::command]
async fn butunluk(k: State<'_, Kabuk>, tam: bool) -> Sonuc<TaramaSonucu> {
    arkada(&k, move |u| u.butunluk(tam)).await
}

#[tauri::command]
async fn sifre_degistir(k: State<'_, Kabuk>, eski: String, yeni: String) -> Sonuc<()> {
    arkada(&k, move |u| u.sifre_degistir(&eski, &yeni)).await
}

#[tauri::command]
async fn seviye_degistir(k: State<'_, Kabuk>, sifre: String, seviye: Seviye) -> Sonuc<()> {
    arkada(&k, move |u| u.seviye_degistir(&sifre, seviye)).await
}

#[tauri::command]
async fn kurtarma_olustur(k: State<'_, Kabuk>) -> Sonuc<Vec<String>> {
    arkada(&k, |u| u.kurtarma_olustur()).await
}

#[tauri::command]
async fn kurtarma_kaldir(k: State<'_, Kabuk>) -> Sonuc<()> {
    arkada(&k, |u| u.kurtarma_kaldir()).await
}

#[tauri::command]
async fn anahtari_yenile(k: State<'_, Kabuk>, sifre: String) -> Sonuc<Vec<String>> {
    arkada(&k, move |u| u.anahtari_yenile(&sifre)).await
}

#[tauri::command]
async fn yenilemeyi_iptal_et(k: State<'_, Kabuk>) -> Sonuc<()> {
    arkada(&k, |u| u.yenilemeyi_iptal_et()).await
}

/// Bekleyen kurtarma anahtarını kullanıcının kaydetme penceresinde seçtiği dosyaya yazar.
/// Anahtar arayüzden geri gelmez; Rust'taki kopyası yazılır.
#[tauri::command]
async fn kurtarma_kaydet(k: State<'_, Kabuk>, hedef: String) -> Sonuc<()> {
    arkada(&k, move |u| u.kurtarma_kaydet(Path::new(&hedef))).await
}

#[tauri::command]
fn kurtarma_unut(k: State<'_, Kabuk>) {
    kilit(&k.uyg).kurtarma_unut();
}

/// Eksik sistemin programlarını USB'ye kopyalar (bu paket o sistemin programlarını taşıyorsa).
#[tauri::command]
async fn program_ekle(k: State<'_, Kabuk>, sistem: Sistem) -> Sonuc<Vec<ProgramDurumu>> {
    let kaynak = k
        .kaynak
        .clone()
        .ok_or_else(|| UygulamaHatasi::yeni("gecersiz", "programın klasörü bulunamadı"))?;
    arkada(&k, move |u| {
        let kasa = u
            .kasa_yolu()
            .map(Path::to_path_buf)
            .ok_or_else(|| UygulamaHatasi::yeni("kasa_yok", "kasa seçilmedi"))?;
        // Kasa `USB/Emanet/kasa`: USB kökü iki üst klasör.
        let usb_kok = kasa
            .parent()
            .and_then(Path::parent)
            .ok_or_else(|| UygulamaHatasi::yeni("gecersiz", "kasa USB düzeninde değil"))?
            .to_path_buf();
        let var = usb::programlar(&kaynak)
            .into_iter()
            .any(|p| p.sistem == sistem && (p.uygulama || p.komut_satiri));
        if !var {
            return Err(UygulamaHatasi::yeni(
                "bulunamadi",
                "bu pakette o sistemin programı yok; Releases sayfasından birleşik paketi indir",
            ));
        }
        usb::hazirla(&usb_kok, &kaynak, &[sistem])?;
        Ok(usb::programlar(
            &usb_kok.join("Emanet").join(sistem.klasor()),
        ))
    })
    .await
}

#[tauri::command]
fn sistem() -> &'static str {
    emanet_uygulama::sistem_adi()
}

/// USB çekilirse kasayı hemen kilitler (anahtarlar bellekten silinir) ve arayüze haber verir.
fn usb_bekcisi(uygulama: AppHandle, uyg: Arc<Mutex<Uygulama>>) {
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_millis(800));
        // Uzun bir işlem kilidi tutuyorsa beklemeyiz: o işlem USB yoksa zaten hata verir.
        let Ok(mut u) = uyg.try_lock() else { continue };
        if u.acik() && !u.kasa_erisilebilir() {
            u.zorla_kilitle();
            drop(u);
            let _ = uygulama.emit("kasa-cikarildi", ());
        }
    });
}

/// Windows: USB'deki sabit WebView2 çalışma zamanı varsa onu kullan (bilgisayara kurulum gerekmez).
fn webview2_ayarla(kaynak: Option<&Path>) {
    if !cfg!(windows) {
        return;
    }
    if std::env::var_os("WEBVIEW2_BROWSER_EXECUTABLE_FOLDER").is_some() {
        return;
    }
    if let Some(k) = kaynak {
        let klasor = k.join("webview2");
        if klasor.join("msedgewebview2.exe").is_file() {
            std::env::set_var("WEBVIEW2_BROWSER_EXECUTABLE_FOLDER", klasor);
        }
    }
}

fn main() {
    // Şifre sorulmadan önce: çekirdek dökümü kapatılır, anahtar belleği kilitlenir.
    let _ = emanet_platform::sureci_sertlestir();

    let kaynak = usb::kaynak_klasoru();
    webview2_ayarla(kaynak.as_deref());

    let mut uyg = Uygulama::default();
    // Geliştirme ve test için: EMANET_KASA ile kasa klasörü elle verilebilir.
    let kasa = std::env::var_os("EMANET_KASA")
        .map(PathBuf::from)
        .or_else(|| kaynak.as_deref().and_then(usb::varsayilan_kasa));
    if let Some(k) = kasa {
        uyg.kasa_sec(k);
    }
    let uyg = Arc::new(Mutex::new(uyg));

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(Kabuk {
            uyg: Arc::clone(&uyg),
            kaynak,
        })
        .setup(move |app| {
            usb_bekcisi(app.handle().clone(), Arc::clone(&uyg));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            durum,
            suruculer,
            programlar,
            seviyeler,
            sifre_gucu,
            kasa_sec,
            kur,
            ac,
            kurtarma_ile_ac,
            kilitle,
            agac,
            onizle,
            bilgi,
            gunluk,
            tercihler,
            tercihleri_ayarla,
            ekle,
            disa_aktar,
            klasor_olustur,
            yeniden_adlandir,
            tasi,
            sil,
            butunluk,
            sifre_degistir,
            seviye_degistir,
            kurtarma_olustur,
            kurtarma_kaldir,
            anahtari_yenile,
            yenilemeyi_iptal_et,
            kurtarma_kaydet,
            kurtarma_unut,
            program_ekle,
            sistem,
        ])
        .on_window_event(|pencere, olay| {
            if let tauri::WindowEvent::CloseRequested { .. } | tauri::WindowEvent::Destroyed = olay
            {
                // Pencere kapanırken anahtarlar bellekten silinir.
                if let Some(k) = pencere.try_state::<Kabuk>() {
                    if let Ok(mut u) = k.uyg.try_lock() {
                        u.kilitle();
                    }
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("Emanet başlatılamadı");
}
