// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only
// Kip penceresi: odağı içinde tutar, Esc ile kapanır, kapanınca odağı eski yerine verir.

import { useEffect, useLayoutEffect, useRef, type ReactNode } from "react";
import { createPortal } from "react-dom";

const ODAKLANIR = "button:not(:disabled),input:not(:disabled),select:not(:disabled),textarea:not(:disabled),video,[tabindex='0']";

/** Şablondaki pencereler dahil, ekranda açık bir kip penceresi var mı? */
export function pencereAcik(): boolean { return !!document.querySelector('[aria-modal="true"]'); }

/** React ve DOM klavye olaylarının ortak kısmı. */
export type PencereTusu = Pick<KeyboardEvent, "key" | "shiftKey" | "ctrlKey" | "altKey" | "metaKey" | "target" | "defaultPrevented" | "preventDefault">;

interface Ozellik {
  etiketId: string;
  genislik: number;
  kapat: () => void;
  children: ReactNode;
  sinif?: string;
  /** Pencerenin kendi tuşları; `preventDefault` çağrılırsa Esc işlenmez. */
  tus?: (e: PencereTusu) => void;
}

export function Pencere({ etiketId, genislik, kapat, children, sinif = "", tus }: Ozellik) {
  const kutu = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const once = document.activeElement as HTMLElement | null;
    const k = kutu.current!;
    if (!k.contains(document.activeElement)) (k.querySelector<HTMLElement>("[data-ilk]") ?? k).focus();
    return () => { if (once?.isConnected) once.focus({ preventScroll: true }); };
  }, []);

  const tuslar = (e: PencereTusu) => {
    tus?.(e);
    if (e.defaultPrevented) return;
    if (e.key === "Escape") { e.preventDefault(); kapat(); return; }
    if (e.key !== "Tab") return;
    const l = [...kutu.current!.querySelectorAll<HTMLElement>(ODAKLANIR)].filter((x) => x.tabIndex >= 0 && x.offsetParent !== null);
    if (!l.length) { e.preventDefault(); return; }
    const ilk = l[0], son = l[l.length - 1], su = document.activeElement;
    if (e.shiftKey && (su === ilk || su === kutu.current)) { e.preventDefault(); son.focus(); }
    else if (!e.shiftKey && su === son) { e.preventDefault(); ilk.focus(); }
  };

  // Odaktaki düğme kapanınca ya da tam ekrana geçince odak gövdeye düşer; tuşlar yine pencerenindir.
  const son = useRef(tuslar);
  useLayoutEffect(() => { son.current = tuslar; });
  useEffect(() => {
    const govdeden = (e: KeyboardEvent) => { if (e.target === document.body) son.current(e); };
    window.addEventListener("keydown", govdeden);
    return () => window.removeEventListener("keydown", govdeden);
  }, []);

  return createPortal(
    <div className="fd perde" onMouseDown={(e) => { if (e.target === e.currentTarget) e.preventDefault(); }}>
      <div ref={kutu} role="dialog" aria-modal="true" aria-labelledby={etiketId} tabIndex={-1} className={"pop pencere " + sinif} style={{ width: genislik }} onKeyDown={tuslar}>
        {children}
      </div>
    </div>,
    document.body,
  );
}
