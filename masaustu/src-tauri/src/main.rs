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
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use emanet_uygulama::medya::MedyaBilgisi;
use emanet_uygulama::usb::{self, ProgramDurumu, Sistem};
use emanet_uygulama::{
    surucu, AcilisOzeti, Cakisma, CopOgesi, Durum, EklemeSonucu, Etkinlik, Hizmet, Ilerleme,
    KasaBilgisi, KismiSonuc, KurIstegi, KurSonucu, Oge, Seviye, SeviyeTahmini, SifreGucu, Sonuc,
    TaramaSonucu, Tercihler, Uygulama, UygulamaHatasi,
};
use tauri::{AppHandle, Emitter, Manager, State};

/// Medya protokolünün adı (`convertFileSrc(jeton, "emanet-medya")`).
const MEDYA_PROTOKOLU: &str = "emanet-medya";
/// Pencere kapanırken süren işin durması için beklenen en uzun süre.
const KAPANIS_SURESI: Duration = Duration::from_secs(5);

/// Uygulama durumu: tek kasa, tek kilit.
struct Kabuk {
    hizmet: Arc<Hizmet>,
    /// Programın çalıştığı klasör (USB'de `Emanet/<sistem>`).
    kaynak: Option<PathBuf>,
    /// Kapanış başladı mı?
    kapaniyor: AtomicBool,
}

/// İşi arka planda çalıştırır. Kasa kilidini bekleyebilecek **her** komut buradan geçer:
/// eşzamanlı komutlar ana iş parçacığında çalışır ve beklerken pencereyi dondurur.
async fn hizmette<T, F>(k: &State<'_, Kabuk>, f: F) -> Sonuc<T>
where
    T: Send + 'static,
    F: FnOnce(&Hizmet) -> Sonuc<T> + Send + 'static,
{
    let hizmet = Arc::clone(&k.hizmet);
    tauri::async_runtime::spawn_blocking(move || f(&hizmet))
        .await
        .map_err(|e| UygulamaHatasi::yeni("diger", format!("iş parçacığı hatası: {e}")))?
}

/// [`hizmette`]; iş süresince kasa kilidi tutulur.
async fn arkada<T, F>(k: &State<'_, Kabuk>, f: F) -> Sonuc<T>
where
    T: Send + 'static,
    F: FnOnce(&mut Uygulama) -> Sonuc<T> + Send + 'static,
{
    hizmette(k, move |h| h.ile(f)).await
}

// ---- Durum ve kurulum ----

#[tauri::command]
async fn durum(k: State<'_, Kabuk>) -> Sonuc<Durum> {
    arkada(&k, |u| Ok(u.durum())).await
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
async fn kasa_sec(k: State<'_, Kabuk>, klasor: String) -> Sonuc<Durum> {
    hizmette(&k, move |h| Ok(h.kasa_sec(PathBuf::from(klasor)))).await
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

/// Süren eklemeyi durdurur, medya jetonlarını ve küçük resimleri siler, kasayı kilitler.
#[tauri::command]
async fn kilitle(k: State<'_, Kabuk>) -> Sonuc<()> {
    hizmette(&k, |h| {
        h.kilitle();
        Ok(())
    })
    .await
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
async fn gunluk(k: State<'_, Kabuk>) -> Sonuc<Vec<Etkinlik>> {
    arkada(&k, |u| u.gunluk()).await
}

#[tauri::command]
async fn tercihler(k: State<'_, Kabuk>) -> Sonuc<Tercihler> {
    arkada(&k, |u| Ok(u.tercihler())).await
}

#[tauri::command]
async fn tercihleri_ayarla(k: State<'_, Kabuk>, tercihler: Tercihler) -> Sonuc<Tercihler> {
    arkada(&k, move |u| u.tercihleri_ayarla(tercihler)).await
}

/// Resmin küçültülmüş hâli (JPEG ya da PNG); yalnızca bellekte üretilir ve saklanır.
#[tauri::command]
async fn kucuk_resim(k: State<'_, Kabuk>, yol: String, kenar: u32) -> Sonuc<tauri::ipc::Response> {
    hizmette(&k, move |h| {
        h.kucuk_resim(&yol, kenar).map(tauri::ipc::Response::new)
    })
    .await
}

#[tauri::command]
async fn medya_ac(k: State<'_, Kabuk>, yol: String) -> Sonuc<MedyaBilgisi> {
    hizmette(&k, move |h| h.medya_ac(&yol)).await
}

#[tauri::command]
async fn medya_oku(
    k: State<'_, Kabuk>,
    jeton: String,
    bas: u64,
    uzunluk: u64,
) -> Sonuc<tauri::ipc::Response> {
    hizmette(&k, move |h| {
        h.medya_oku(&jeton, bas, uzunluk)
            .map(tauri::ipc::Response::new)
    })
    .await
}

#[tauri::command]
async fn medya_kapat(k: State<'_, Kabuk>, jeton: String) -> Sonuc<()> {
    hizmette(&k, move |h| {
        h.medya_kapat(&jeton);
        Ok(())
    })
    .await
}

// ---- Yazma ----

#[tauri::command]
async fn ekle(
    uygulama: AppHandle,
    k: State<'_, Kabuk>,
    hedef: String,
    kaynaklar: Vec<String>,
    cakisma: Cakisma,
) -> Sonuc<EklemeSonucu> {
    let kaynaklar: Vec<PathBuf> = kaynaklar.into_iter().map(PathBuf::from).collect();
    hizmette(&k, move |h| {
        h.ekle(&hedef, &kaynaklar, cakisma, &mut |i: &Ilerleme| {
            let _ = uygulama.emit("ekleme-ilerleme", i);
        })
    })
    .await
}

/// Süren eklemeyi durdurur; o ana kadar eklenenler kalır. Yalnızca bir bayrak yazar.
#[tauri::command]
fn ekleme_iptal(k: State<'_, Kabuk>) {
    k.hizmet.ekleme_iptal();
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
async fn tasi(k: State<'_, Kabuk>, yollar: Vec<String>, hedef: String) -> Sonuc<KismiSonuc> {
    arkada(&k, move |u| u.tasi(&yollar, &hedef)).await
}

/// Kalıcı silme.
#[tauri::command]
async fn sil(k: State<'_, Kabuk>, yollar: Vec<String>) -> Sonuc<KismiSonuc> {
    arkada(&k, move |u| u.sil(&yollar)).await
}

// ---- Çöp kutusu ----

#[tauri::command]
async fn cope_at(k: State<'_, Kabuk>, yollar: Vec<String>) -> Sonuc<KismiSonuc> {
    arkada(&k, move |u| u.cope_at(&yollar)).await
}

#[tauri::command]
async fn cop_listesi(k: State<'_, Kabuk>) -> Sonuc<Vec<CopOgesi>> {
    arkada(&k, |u| u.cop_listesi()).await
}

#[tauri::command]
async fn copten_geri_al(k: State<'_, Kabuk>, idler: Vec<String>) -> Sonuc<KismiSonuc> {
    arkada(&k, move |u| u.copten_geri_al(&idler)).await
}

#[tauri::command]
async fn copten_sil(k: State<'_, Kabuk>, idler: Vec<String>) -> Sonuc<()> {
    arkada(&k, move |u| u.copten_sil(&idler)).await
}

#[tauri::command]
async fn copu_bosalt(k: State<'_, Kabuk>) -> Sonuc<usize> {
    arkada(&k, |u| u.copu_bosalt()).await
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
async fn kurtarma_unut(k: State<'_, Kabuk>) -> Sonuc<()> {
    arkada(&k, |u| {
        u.kurtarma_unut();
        Ok(())
    })
    .await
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

/// USB çekilirse kasayı hemen kilitler (anahtarlar, medya okuyucuları ve küçük resimler
/// bellekten silinir) ve arayüze haber verir.
fn usb_bekcisi(uygulama: AppHandle, hizmet: Arc<Hizmet>) {
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_millis(800));
        if hizmet.usb_denetle() {
            let _ = uygulama.emit("kasa-cikarildi", ());
        }
    });
}

/// `emanet-medya` protokolü: istek ana iş parçacığında gelir, okuma arka planda yapılır.
fn medya_istegi(
    hizmet: Arc<Hizmet>,
    istek: tauri::http::Request<Vec<u8>>,
    yanitlayici: tauri::UriSchemeResponder,
) {
    tauri::async_runtime::spawn_blocking(move || {
        let aralik = istek
            .headers()
            .get(tauri::http::header::RANGE)
            .and_then(|b| b.to_str().ok());
        let y = hizmet.medya_yaniti(istek.method().as_str(), istek.uri().path(), aralik);
        let mut kurucu = tauri::http::Response::builder().status(y.durum);
        for (ad, deger) in &y.basliklar {
            kurucu = kurucu.header(*ad, deger);
        }
        // Başlıkların hepsi sabit metin ya da sayıdır; kurulamazsa boş yanıt gider.
        yanitlayici.respond(kurucu.body(y.govde).unwrap_or_default());
    });
}

/// Pencere kapanırken: pencere hemen gizlenir, süren iş durdurulur, anahtarlar silinir, program
/// biter. İş sürede durmazsa da program sonlandırılır: anahtarlar süreçle birlikte gider, kasa
/// işlemleri kesintiye dayanıklıdır (yarım kalan bir sonraki açılışta çözülür).
fn kapanisi_baslat(pencere: &tauri::Window) {
    let k = pencere.state::<Kabuk>();
    if k.kapaniyor.swap(true, Ordering::SeqCst) {
        return;
    }
    let _ = pencere.hide();
    let hizmet = Arc::clone(&k.hizmet);
    let uygulama = pencere.app_handle().clone();
    std::thread::spawn(move || {
        if hizmet.kapat(KAPANIS_SURESI) {
            uygulama.exit(0);
        } else {
            std::process::exit(0);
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
    let hizmet = Arc::new(Hizmet::yeni(uyg));
    let medya_hizmeti = Arc::clone(&hizmet);

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(Kabuk {
            hizmet: Arc::clone(&hizmet),
            kaynak,
            kapaniyor: AtomicBool::new(false),
        })
        .register_asynchronous_uri_scheme_protocol(MEDYA_PROTOKOLU, move |_, istek, yanitlayici| {
            medya_istegi(Arc::clone(&medya_hizmeti), istek, yanitlayici);
        })
        .setup(move |app| {
            usb_bekcisi(app.handle().clone(), Arc::clone(&hizmet));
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
            kucuk_resim,
            medya_ac,
            medya_oku,
            medya_kapat,
            bilgi,
            gunluk,
            tercihler,
            tercihleri_ayarla,
            ekle,
            ekleme_iptal,
            disa_aktar,
            klasor_olustur,
            yeniden_adlandir,
            tasi,
            sil,
            cope_at,
            cop_listesi,
            copten_geri_al,
            copten_sil,
            copu_bosalt,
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
        .on_window_event(|pencere, olay| match olay {
            tauri::WindowEvent::CloseRequested { api, .. } => {
                api.prevent_close();
                kapanisi_baslat(pencere);
            }
            tauri::WindowEvent::Destroyed => {
                // Pencere istek gelmeden yok edildiyse program zaten bitiyor.
                if let Some(k) = pencere.try_state::<Kabuk>() {
                    k.hizmet.kapat(Duration::from_secs(2));
                }
            }
            _ => {}
        })
        .run(tauri::generate_context!())
        .expect("Emanet başlatılamadı");
}
