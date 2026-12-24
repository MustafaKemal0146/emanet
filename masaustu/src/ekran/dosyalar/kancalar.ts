// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only
import { useLayoutEffect, useRef, useState, useSyncExternalStore, type RefObject } from "react";

/** Kutunun iç ölçüsü ve kaydırma konumu; kaydırma kare başına en çok bir çizim yaptırır. */
export function useKaydirma(ref: RefObject<HTMLElement | null>): { en: number; boy: number; ust: number } {
  const [o, setO] = useState({ en: 0, boy: 0, ust: 0 });
  useLayoutEffect(() => {
    const el = ref.current!;
    const olc = () => setO((e) => {
      const y = { en: el.clientWidth, boy: el.clientHeight, ust: el.scrollTop };
      return e.en === y.en && e.boy === y.boy && e.ust === y.ust ? e : y;
    });
    olc();
    const g = new ResizeObserver(olc);
    g.observe(el);
    let kare = 0;
    const kay = () => { cancelAnimationFrame(kare); kare = requestAnimationFrame(olc); };
    el.addEventListener("scroll", kay, { passive: true });
    return () => { g.disconnect(); cancelAnimationFrame(kare); el.removeEventListener("scroll", kay); };
  }, [ref]);
  return o;
}

/** Değişen işlevi sabit bir kimlikle çağırır; belleklenmiş çocuklar boşuna çizilmez. */
export function useSabit<A extends unknown[], R>(f: (...a: A) => R): (...a: A) => R {
  const son = useRef(f);
  useLayoutEffect(() => { son.current = f; });
  const [sabit] = useState(() => (...a: A) => son.current(...a));
  return sabit;
}


const GENIS = typeof window === "undefined" ? undefined : window.matchMedia?.("(min-width: 1240px)");

/** Pencere üç sütunu rahat taşıyacak kadar geniş mi? */
export function useGenis(): boolean {
  return useSyncExternalStore((f) => {
    GENIS?.addEventListener("change", f);
    return () => GENIS?.removeEventListener("change", f);
  }, () => GENIS?.matches ?? true);
}
