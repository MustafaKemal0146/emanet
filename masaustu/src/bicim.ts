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
  mp4: "Video", mkv: "Video", mov: "Video", avi: "Video", webm: "Video",
  mp3: "Ses", wav: "Ses", flac: "Ses", ogg: "Ses", m4a: "Ses", bin: "Dosya",
};
export const SIMGE: Record<string, string> = {
  klasor: "folder", pdf: "file", txt: "ftext", md: "ftext", csv: "sheet", log: "ftext", json: "ftext",
  doc: "ftext", docx: "ftext", odt: "ftext", xls: "sheet", xlsx: "sheet", ods: "sheet", ppt: "file", pptx: "file",
  png: "image", jpg: "image", gif: "image", webp: "image", bmp: "image",
  zip: "archive", rar: "archive", "7z": "archive", tar: "archive", gz: "archive",
  mp4: "video", mkv: "video", mov: "video", avi: "video", webm: "video",
  mp3: "file", wav: "file", flac: "file", ogg: "file", m4a: "file", bin: "file",
};
export const CINS: Record<string, string> = {
  pdf: "belge", txt: "belge", md: "belge", csv: "belge", log: "belge", json: "belge", doc: "belge", docx: "belge",
  odt: "belge", xls: "belge", xlsx: "belge", ods: "belge", ppt: "belge", pptx: "belge",
  png: "resim", jpg: "resim", gif: "resim", webp: "resim", bmp: "resim",
  mp4: "video", mkv: "video", mov: "video", avi: "video", webm: "video",
  zip: "arsiv", rar: "arsiv", "7z": "arsiv", tar: "arsiv", gz: "arsiv",
  mp3: "arsiv", wav: "arsiv", flac: "arsiv", ogg: "arsiv", m4a: "arsiv", bin: "arsiv",
};
/** Uygulama içinde (bellekte) açılabilen türler. */
export const ICERIDE: Record<string, "metin" | "pdf" | "resim"> = {
  txt: "metin", md: "metin", csv: "metin", log: "metin", json: "metin", pdf: "pdf",
  png: "resim", jpg: "resim", gif: "resim", webp: "resim", bmp: "resim",
};
export const MIME: Record<string, string> = {
  png: "image/png", jpg: "image/jpeg", gif: "image/gif", webp: "image/webp", bmp: "image/bmp",
};

/** Dosya adından tür anahtarı ("jpeg" → "jpg", bilinmeyen → "bin"). */
export function turu(ad: string): string {
  const i = ad.lastIndexOf(".");
  let e = i > 0 ? ad.slice(i + 1).toLocaleLowerCase("tr") : "";
  if (e === "jpeg") e = "jpg";
  if (e === "markdown") e = "md";
  return TUR[e] && e !== "klasor" ? e : "bin";
}

export function kucuk(s: string): string {
  return String(s).toLocaleLowerCase("tr");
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
