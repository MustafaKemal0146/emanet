// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only
import { expect, test } from "vitest";
import { siyahMi } from "./medya";

test("siyah kare anlaşılır", () => {
  expect(siyahMi(new Uint8ClampedArray([0, 0, 0, 255, 16, 16, 16, 255]))).toBe(true);
  expect(siyahMi(new Uint8ClampedArray([0, 0, 0, 255, 200, 0, 0, 255]))).toBe(false);
  expect(siyahMi(new Uint8ClampedArray([255, 255, 255, 0]))).toBe(true); // saydam: henüz çizilmemiş
});
