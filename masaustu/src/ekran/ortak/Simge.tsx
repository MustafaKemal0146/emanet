// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only
import type { CSSProperties } from "react";
import { IC } from "../simgeler";

/** Çizgi simge; ekran okuyucudan gizlidir, anlamı düğmenin adı taşır. */
export function Simge({ ad, sinif = "ic16", stil }: { ad: string; sinif?: string; stil?: CSSProperties }) {
  return <svg className={"ic " + sinif} viewBox="0 0 24 24" aria-hidden="true" style={stil}><path d={IC[ad] || IC.file} /></svg>;
}
