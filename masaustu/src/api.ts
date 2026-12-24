// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only
// Rust komutlarının türlü sarmalayıcıları. Şifreleme JavaScript'te yapılmaz; burada yalnızca
// komut çağrılır. Şifreler Rust'a gider ve orada kilitli bellekte işlenir.

import { convertFileSrc, invoke } from "@tauri-apps/api/core";

export type Seviye = "standart" | "yuksek" | "cokyuksek";
export type Sistem = "windows" | "linux";

export interface Hata { kod: string; mesaj: string; kalan_sn?: number }
export interface Durum { kasa_yolu: string | null; kasa_var: boolean; acik: boolean; yanlis: number; bekleme_sn: number | null; esik: number; surum: string }
export interface Surucu { ad: string; yol: string; dosya_sistemi: string; toplam: number; bos: number; cikarilabilir: boolean; fat32: boolean; kasa_var: boolean }
export interface ProgramDurumu { sistem: Sistem; uygulama: boolean; komut_satiri: boolean }
export interface SeviyeTahmini { seviye: Seviye; bellek_mib: number; tur: number; saniye: number }
export interface SifreGucu { puan: number; bit: number; sure: string }
export interface KurIstegi { usb: string | null; klasor: string | null; sistemler: Sistem[]; sifre: string; kurtarma: boolean; boyut_gizleme: boolean; seviye: Seviye }
export interface KurSonucu { kasa_yolu: string; kurtarma: string[] }
export interface AcilisOzeti { duzeltilen: number; sahipsiz: number; bozuk: string[]; yenileme_yarim: boolean; onceki_yanlis: number }
export interface Oge { yol: string; ad: string; klasor: boolean; boyut: number; degistirilme: number }
export interface KasaBilgisi { kasa_yolu: string; kimlik: string; kdf_bellek_mib: number; kdf_tur: number; seviye: Seviye; kurtarma: boolean; boyut_gizleme: boolean; disk: number; surucu_toplam: number; surucu_bos: number }
export interface Etkinlik { zaman: number; tur: string; ileti: string; sistem: string }
export interface Tercihler { otomatik_kilit_dk: number; uykuda_kilitle: boolean; uzanti_goster: boolean; aktarma_uyarisi: boolean; tema: string; sifre_tarihi: number | null; kurtarma_tarihi: number | null; son_tarama: number | null; son_tam_tarama: number | null }
export interface Ilerleme { dosya: string; sira: number; adet: number; yapilan: number; toplam: number }
export interface EklemeSonucu { eklenen: string[]; atlanan: string[]; hatali: [string, string][]; iptal?: boolean }
/** Aynı adda dosya varken eklemenin davranışı; "ikisi" yeni dosyaya "ad (2)" adını verir. */
export type Cakisma = "atla" | "degistir" | "ikisi";
/** Toplu işlem tek hatada durmaz; yapılanlar ve yapılamayanlar (yol, neden) ayrı döner. */
export interface KismiSonuc { tamam: string[]; hatali: [string, string][] }
export interface CopOgesi { id: string; ad: string; eski_yol: string; klasor: boolean; boyut: number; silinme: number }
export interface AcikMedya { jeton: string; mime: string; boyut: number }
export interface TaramaSonucu { tam: boolean; dogrulanan: number; bozuk: [string, string][]; cift: string[]; geri_eklenen: string[] }

/** Komut hatasını her zaman `Hata` biçimine getirir. */
export function hataYap(e: unknown): Hata {
  if (e && typeof e === "object" && "kod" in e && "mesaj" in e) return e as Hata;
  return { kod: "diger", mesaj: String(e) };
}

export const api = {
  durum: () => invoke<Durum>("durum"),
  suruculer: () => invoke<Surucu[]>("suruculer"),
  programlar: () => invoke<ProgramDurumu[]>("programlar"),
  seviyeler: () => invoke<SeviyeTahmini[]>("seviyeler"),
  sifreGucu: (sifre: string) => invoke<SifreGucu>("sifre_gucu", { sifre }),
  kasaSec: (klasor: string) => invoke<Durum>("kasa_sec", { klasor }),
  kur: (istek: KurIstegi) => invoke<KurSonucu>("kur", { istek }),
  ac: (sifre: string) => invoke<AcilisOzeti>("ac", { sifre }),
  kurtarmaIleAc: (anahtar: string, yeniSifre: string) => invoke<AcilisOzeti>("kurtarma_ile_ac", { anahtar, yeniSifre }),
  kilitle: () => invoke<void>("kilitle"),
  agac: () => invoke<Oge[]>("agac"),
  onizle: (yol: string) => invoke<ArrayBuffer>("onizle", { yol }),
  bilgi: () => invoke<KasaBilgisi>("bilgi"),
  gunluk: () => invoke<Etkinlik[]>("gunluk"),
  tercihler: () => invoke<Tercihler>("tercihler"),
  tercihleriAyarla: (tercihler: Tercihler) => invoke<Tercihler>("tercihleri_ayarla", { tercihler }),
  ekle: (hedef: string, kaynaklar: string[], cakisma: Cakisma) => invoke<EklemeSonucu>("ekle", { hedef, kaynaklar, cakisma }),
  eklemeIptal: () => invoke<void>("ekleme_iptal"),
  disaAktar: (yollar: string[], hedef: string) => invoke<string[]>("disa_aktar", { yollar, hedef }),
  klasorOlustur: (ust: string, ad: string) => invoke<string>("klasor_olustur", { ust, ad }),
  yenidenAdlandir: (yol: string, ad: string) => invoke<string>("yeniden_adlandir", { yol, ad }),
  tasi: (yollar: string[], hedef: string) => invoke<KismiSonuc>("tasi", { yollar, hedef }),
  /** Kalıcı siler; çöp kutusuna atmak için `copeAt`. */
  sil: (yollar: string[]) => invoke<KismiSonuc>("sil", { yollar }),
  copeAt: (yollar: string[]) => invoke<KismiSonuc>("cope_at", { yollar }),
  copListesi: () => invoke<CopOgesi[]>("cop_listesi"),
  coptenGeriAl: (idler: string[]) => invoke<KismiSonuc>("copten_geri_al", { idler }),
  coptenSil: (idler: string[]) => invoke<void>("copten_sil", { idler }),
  copuBosalt: () => invoke<number>("copu_bosalt"),
  kucukResim: (yol: string, kenar: number) => invoke<ArrayBuffer>("kucuk_resim", { yol, kenar }),
  medyaAc: (yol: string) => invoke<AcikMedya>("medya_ac", { yol }),
  medyaOku: (jeton: string, bas: number, uzunluk: number) => invoke<ArrayBuffer>("medya_oku", { jeton, bas, uzunluk }),
  medyaKapat: (jeton: string) => invoke<void>("medya_kapat", { jeton }),
  /** Çözülmüş medyayı parça parça veren özel protokolün adresi; ağa çıkmaz. */
  medyaAdresi: (jeton: string) => convertFileSrc(jeton, "emanet-medya"),
  butunluk: (tam: boolean) => invoke<TaramaSonucu>("butunluk", { tam }),
  sifreDegistir: (eski: string, yeni: string) => invoke<void>("sifre_degistir", { eski, yeni }),
  seviyeDegistir: (sifre: string, seviye: Seviye) => invoke<void>("seviye_degistir", { sifre, seviye }),
  kurtarmaOlustur: () => invoke<string[]>("kurtarma_olustur"),
  kurtarmaKaldir: () => invoke<void>("kurtarma_kaldir"),
  anahtariYenile: (sifre: string) => invoke<string[]>("anahtari_yenile", { sifre }),
  yenilemeyiIptalEt: () => invoke<void>("yenilemeyi_iptal_et"),
  kurtarmaKaydet: (hedef: string) => invoke<void>("kurtarma_kaydet", { hedef }),
  kurtarmaUnut: () => invoke<void>("kurtarma_unut"),
  programEkle: (sistem: Sistem) => invoke<ProgramDurumu[]>("program_ekle", { sistem }),
  sistem: () => invoke<string>("sistem"),
};
