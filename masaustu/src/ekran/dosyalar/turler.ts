// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only
// Dosya ekranının dışarıyla konuştuğu tek yüzey. Kasa, kuyruk ve bildirimler Uygulama'dadır;
// seçim, pencereler ve sürükleme ekranın kendisindedir.

import type { CopOgesi, KasaBilgisi, Tercihler } from "../../api";
import type { KasaDizini, Siralama } from "./dizin";

export interface Bildirim { ileti: string; eylem?: { etiket: string; yap: () => void } }

export interface KuyrukSatiri { id: string; ad: string; tur: "ekle" | "aktar"; yuzde: number }

export interface Gorunus {
  izgara: boolean;
  resimBoyu: number;
  siralama: Siralama;
  /** Ayrıntı paneli; null iken pencere genişse açık, darsa kapalıdır. */
  ayrinti: boolean | null;
}

/** Kimliği hiç değişmeyen eylemler; ekran saniyelik kilit sayacıyla yeniden çizilmez. */
export interface DosyaEylemleri {
  git: (klasor: string) => void;
  geri: () => void;
  ileri: () => void;
  copuGoster: () => void;
  aramayiTemizle: () => void;
  gorunusSec: (g: Partial<Gorunus>) => void;
  ekle: (klasor: boolean) => void;
  eklemeyiIptalEt: () => void;
  disaAktar: (yollar: string[]) => void;
  aktarmaKlasoruSec: () => void;
  /** Kasayı yeniden okur; işlem başarısız olsa da çağrılır. */
  yenile: () => Promise<void>;
  bildir: (b: Bildirim) => void;
  /** Medya oynarken otomatik kilit sayacı durur. */
  oynatma: (suruyor: boolean) => void;
  tamDenetim: () => void;
}

export interface DosyaEkraniOzellikleri {
  dizin: KasaDizini;
  klasor: string;
  geriVar: boolean;
  ileriVar: boolean;
  arama: string;
  copte: boolean;
  cop: CopOgesi[];
  bilgi: KasaBilgisi | null;
  tercihler: Tercihler | null;
  /** Yarım kalmış işlem sayısı (açılış özetinden). */
  yarim: number;
  gorunus: Gorunus;
  /** Dışarıdan dosya pencerenin üzerinde. */
  disaridan: boolean;
  kuyruk: KuyrukSatiri[];
  ekleniyor: boolean;
  iptalEdiliyor: boolean;
  aktarmaKlasoru: string;
  eylem: DosyaEylemleri;
}
