import { createSignal } from "solid-js";
import { imod, type i32 } from "@pocketjs/framework/solid/std";

export interface BenchProps {
  scene: i32;
  sceneName: string;
  tick: i32;
}

export const [cols11, setCols11] = createSignal<i32[]>([0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10]);
export const [rows21, setRows21] = createSignal<i32[]>([
  0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
]);

export const [items9, setItems9] = createSignal<i32[]>([0, 1, 2, 3, 4, 5, 6, 7, 8]);

export const [items66, setItems66] = createSignal<i32[]>([
  0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10,
  11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21,
  22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32,
  33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43,
  44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54,
  55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65,
]);

export const [items28, setItems28] = createSignal<i32[]>([
  0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13,
  14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27,
]);

export const [items80, setItems80] = createSignal<i32[]>([
  0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15,
  16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31,
  32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47,
  48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63,
  64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79,
]);

export const [items30, setItems30] = createSignal<i32[]>([
  0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14,
  15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29,
]);

export const [items48, setItems48] = createSignal<i32[]>([
  0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11,
  12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23,
  24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35,
  36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47,
]);

export const [items16, setItems16] = createSignal<i32[]>([
  0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15,
]);

export const [items8, setItems8] = createSignal<i32[]>([0, 1, 2, 3, 4, 5, 6, 7]);

export function pingPong(v: i32, span: i32): i32 {
  if (span <= 0) {
    return 0;
  }
  const period = span * 2;
  const m = imod(v, period);
  const p = m < 0 ? m + period : m;
  return p < span ? p : period - p;
}
