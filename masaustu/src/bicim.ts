// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only
// Arayüzde gösterilen sayı, tarih ve dosya türü biçimleri.

export const AYLAR = ["Oca", "Şub", "Mar", "Nis", "May", "Haz", "Tem", "Ağu", "Eyl", "Eki", "Kas", "Ara"];

/** Bayt → "3,4 MB" (Türkçe ondalık virgül). */
export function boyut(b: number): string {
  if (!Number.isFinite(b) || b < 0) b = 0;
  if (b < 1024) return Math.round(b) + " B";
  if (b < 1048576) return Math.round(b / 1024) + " KB";
  if (b < 1073741824) return (b / 1048576).toFixed(1).replace(".", ",") + " MB";
  return (b / 1073741824).toFixed(1).replace(".", ",") + " GB";
}

function gunBasi(d: Date): number {
  return new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime();
}

/** Unix saniyesi → "Bugün", "Dün" ya da "9 Ara 2026". */
export function gun(sn: number, simdi: Date = new Date()): string {
  if (!sn) return "";
  const d = new Date(sn * 1000);
  const fark = Math.round((gunBasi(simdi) - gunBasi(d)) / 86400000);
  if (fark === 0) return "Bugün";
  if (fark === 1) return "Dün";
  return d.getDate() + " " + AYLAR[d.getMonth()] + " " + d.getFullYear();
}

/** Unix saniyesi → "Bugün 08:12", "Dün 22:40", "10 Ara 19:30". */
export function zaman(sn: number, simdi: Date = new Date()): string {
  if (!sn) return "";
  const d = new Date(sn * 1000);
  const saat = String(d.getHours()).padStart(2, "0") + ":" + String(d.getMinutes()).padStart(2, "0");
  const fark = Math.round((gunBasi(simdi) - gunBasi(d)) / 86400000);
  if (fark === 0) return "Bugün " + saat;
  if (fark === 1) return "Dün " + saat;
  const yil = d.getFullYear() === simdi.getFullYear() ? "" : " " + d.getFullYear();
  return d.getDate() + " " + AYLAR[d.getMonth()] + yil + " " + saat;
}

/** Saniye → "4 dk 12 sn" / "12 sn". */
export function sure(sn: number): string {
  sn = Math.max(0, Math.round(sn));
  if (sn >= 60) return Math.floor(sn / 60) + " dk " + (sn % 60) + " sn";
  return sn + " sn";
}

/** Saniye → "~0,4 sn". */
export function kisaSure(sn: number): string {
  if (sn < 10) return "~" + sn.toFixed(1).replace(".", ",") + " sn";
  return "~" + Math.round(sn) + " sn";
}

export const TUR: Record<string, string> = {
  klasor: "Klasör", pdf: "PDF", txt: "Metin", md: "Metin", csv: "Metin", log: "Metin", json: "Metin",
  doc: "Word", docx: "Word", odt: "Belge", xls: "Excel", xlsx: "Excel", ods: "Tablo",
  ppt: "Sunum", pptx: "Sunum", png: "Resim", jpg: "Resim", gif: "Resim", webp: "Resim", bmp: "Resim",
  zip: "Arşiv", rar: "Arşiv", "7z": "Arşiv", tar: "Arşiv", gz: "Arşiv",
  mp4: "Video", m4v: "Video", mkv: "Video", mov: "Video", avi: "Video", webm: "Video", ogv: "Video",
  mp3: "Ses", wav: "Ses", flac: "Ses", ogg: "Ses", m4a: "Ses", opus: "Ses", aac: "Ses", bin: "Dosya",
};
export const SIMGE: Record<string, string> = {
  klasor: "folder", pdf: "file", txt: "ftext", md: "ftext", csv: "sheet", log: "ftext", json: "ftext",
  doc: "ftext", docx: "ftext", odt: "ftext", xls: "sheet", xlsx: "sheet", ods: "sheet", ppt: "file", pptx: "file",
  png: "image", jpg: "image", gif: "image", webp: "image", bmp: "image",
  zip: "archive", rar: "archive", "7z": "archive", tar: "archive", gz: "archive",
  mp4: "video", m4v: "video", mkv: "video", mov: "video", avi: "video", webm: "video", ogv: "video",
  mp3: "note", wav: "note", flac: "note", ogg: "note", m4a: "note", opus: "note", aac: "note", bin: "file",
};
export const CINS: Record<string, string> = {
  pdf: "belge", txt: "belge", md: "belge", csv: "belge", log: "belge", json: "belge", doc: "belge", docx: "belge",
  odt: "belge", xls: "belge", xlsx: "belge", ods: "belge", ppt: "belge", pptx: "belge",
  png: "resim", jpg: "resim", gif: "resim", webp: "resim", bmp: "resim",
  mp4: "video", m4v: "video", mkv: "video", mov: "video", avi: "video", webm: "video", ogv: "video",
  zip: "arsiv", rar: "arsiv", "7z": "arsiv", tar: "arsiv", gz: "arsiv",
  mp3: "ses", wav: "ses", flac: "ses", ogg: "ses", m4a: "ses", opus: "ses", aac: "ses", bin: "diger",
};
/** Uygulama içinde (bellekte) açılabilen türler. */
export type IcTur = "metin" | "pdf" | "resim" | "video" | "ses";
export const ICERIDE: Record<string, IcTur> = {
  txt: "metin", md: "metin", csv: "metin", log: "metin", json: "metin", pdf: "pdf",
  png: "resim", jpg: "resim", gif: "resim", webp: "resim", bmp: "resim",
  mp4: "video", m4v: "video", webm: "video", mkv: "video", mov: "video", avi: "video", ogv: "video",
  mp3: "ses", wav: "ses", flac: "ses", ogg: "ses", m4a: "ses", opus: "ses", aac: "ses",
};
export const MIME: Record<string, string> = {
  png: "image/png", jpg: "image/jpeg", gif: "image/gif", webp: "image/webp", bmp: "image/bmp",
};

/** Oynatma süresi: 75 → "1:15", 3661 → "1:01:01"; bilinmiyorsa "–:––". */
export function oynatmaSuresi(sn: number): string {
  if (!Number.isFinite(sn) || sn < 0) return "–:––";
  const t = Math.floor(sn), s = Math.floor(t / 3600), d = Math.floor((t % 3600) / 60);
  const iki = (n: number) => String(n).padStart(2, "0");
  return s ? s + ":" + iki(d) + ":" + iki(t % 60) : d + ":" + iki(t % 60);
}

/**
 * Dosya adından tür anahtarı ("jpeg" → "jpg", bilinmeyen → "bin"). Uzantı Türkçe kuralla
 * küçültülmez: "GIF" o kuralla "gıf" olur ve tanınmaz.
 */
export function turu(ad: string): string {
  const i = ad.lastIndexOf(".");
  let e = i > 0 ? ad.slice(i + 1).toLowerCase() : "";
  if (e === "jpeg") e = "jpg";
  if (e === "markdown") e = "md";
  return TUR[e] && e !== "klasor" ? e : "bin";
}

/** Arama için küçültme. I, ı, İ ve i bir sayılır: "img" araması "IMG_1.jpg" dosyasını da bulur. */
export function kucuk(s: string): string {
  return String(s).toLocaleLowerCase("tr").replace(/ı/g, "i");
}

/** Kasa içi yolun üst klasörü: "/a/b" → "/a", "/a" → "/". */
export function ust(yol: string): string {
  const i = yol.lastIndexOf("/");
  return i <= 0 ? "/" : yol.slice(0, i);
}

/** Kurtarma anahtarı girişindeki harf ve rakamlar (tire ve boşluk önemsiz). */
export function anahtarTemiz(s: string): string {
  return s.replace(/[^0-9A-Za-z]/g, "");
}
