// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only
import { createRoot } from "react-dom/client";
import "@fontsource/inter/400.css";
import "@fontsource/inter/500.css";
import "@fontsource/inter/600.css";
import "@fontsource/jetbrains-mono/400.css";
import "@fontsource/jetbrains-mono/500.css";
import "./ekran/maket.css";
import "./ekran/ek.css";
import { Uygulama } from "./ekran/Uygulama";

createRoot(document.getElementById("kok")!).render(<Uygulama />);
