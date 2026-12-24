// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only
import { useEffect, useLayoutEffect, useRef, useState, type KeyboardEvent } from "react";
import { Simge } from "../ortak/Simge";

export type MenuOgesi = { ad: string; simge: string; yap: () => void; kapali?: boolean; kirmizi?: boolean; tus?: string } | "ayrac";

/** Sağ tık menüsü: pencereye sığacak yere açılır, oklarla gezilir, dışına basınca kapanır. */
export function SagTikMenusu({ x, y, baslik, ogeler, kapat }: { x: number; y: number; baslik: string; ogeler: MenuOgesi[]; kapat: () => void }) {
  const kutu = useRef<HTMLDivElement>(null);
  const [yer, setYer] = useState({ left: x, top: y });

  useLayoutEffect(() => {
    const r = kutu.current!.getBoundingClientRect();
    setYer({ left: Math.max(8, Math.min(x, window.innerWidth - r.width - 8)), top: Math.max(8, Math.min(y, window.innerHeight - r.height - 8)) });
  }, [x, y]);
  useEffect(() => {
    const once = document.activeElement as HTMLElement | null;
    kutu.current!.focus({ preventScroll: true });
    const dis = (e: Event) => { if (!kutu.current?.contains(e.target as Node)) kapat(); };
    window.addEventListener("pointerdown", dis, true);
    window.addEventListener("blur", kapat);
    window.addEventListener("resize", kapat);
    return () => {
      window.removeEventListener("pointerdown", dis, true);
      window.removeEventListener("blur", kapat);
      window.removeEventListener("resize", kapat);
      if (once?.isConnected && (!document.activeElement || document.activeElement === document.body)) once.focus({ preventScroll: true });
    };
  }, [kapat]);

  const tus = (e: KeyboardEvent) => {
    const l = [...kutu.current!.querySelectorAll<HTMLButtonElement>("button:not(:disabled)")];
    const i = l.indexOf(document.activeElement as HTMLButtonElement);
    const git = (n: number) => { e.preventDefault(); l[(n + l.length) % l.length]?.focus(); };
    if (e.key === "ArrowDown") git(i + 1);
    else if (e.key === "ArrowUp") git(i < 0 ? -1 : i - 1);
    else if (e.key === "Home") git(0);
    else if (e.key === "End") git(-1);
    else if (e.key === "Escape" || e.key === "Tab") { e.preventDefault(); kapat(); }
  };

  return (
    <div ref={kutu} role="menu" tabIndex={-1} aria-label="Dosya işlemleri" className="pop menu" style={yer} onKeyDown={tus} onContextMenu={(e) => e.preventDefault()}>
      <div className="menuBaslik kirp">{baslik}</div>
      {ogeler.map((o, i) => o === "ayrac" ? <div key={i} role="separator" className="menuAyrac" /> : (
        <button key={i} role="menuitem" className={"mi" + (o.kirmizi ? " mid kirmizi" : "")} disabled={o.kapali} onClick={() => { kapat(); o.yap(); }}>
          <Simge ad={o.simge} /><span className="esnek">{o.ad}</span>{o.tus && <kbd>{o.tus}</kbd>}
        </button>
      ))}
    </div>
  );
}
