// Workloads inspired by LVGL v9's benchmark demo. See README.md for the scene mapping.
import { Match, Switch } from "solid-js";
import { For, Image, Text, View } from "@pocketjs/framework/solid/components";
import { idiv, imod } from "@pocketjs/framework/solid/std";
import {
  cols11,
  items16,
  items28,
  items30,
  items48,
  items66,
  items8,
  items80,
  items9,
  pingPong,
  rows21,
  type BenchProps,
} from "./app";

export default function App(props: BenchProps) {
  return (
    <View debugName="BenchRoot" class="w-full h-full flex-col bg-slate-200">
      {/* Fixed header so metrics collection does not change the workload. */}
      <View class="w-[540] h-[24] flex-row items-center justify-between px-2 bg-white">
        <Text class="text-xs text-slate-900 font-bold">
          {props.scene + 1}/16  {props.sceneName}
        </Text>
        <Text class="text-xs text-blue-700 font-bold">
          PocketJS · Inspired by LVGL v9
        </Text>
      </View>

      {/* Main Stage (540 x 936 logical = 1080 x 1872 physical) */}
      <View class="relative w-[540] h-[936] overflow-hidden contain-strict">
        <Switch fallback={<View class="w-full h-full bg-slate-200" />}>
          {/* Scene 0: Empty screen (100% full-screen color change every frame) */}
          <Match when={props.scene === 0}>
            <View
              class={
                imod(props.tick, 8) === 0
                  ? "w-full h-full bg-red-500"
                  : imod(props.tick, 8) === 1
                    ? "w-full h-full bg-amber-500"
                    : imod(props.tick, 8) === 2
                      ? "w-full h-full bg-emerald-500"
                      : imod(props.tick, 8) === 3
                        ? "w-full h-full bg-cyan-500"
                        : imod(props.tick, 8) === 4
                          ? "w-full h-full bg-blue-500"
                          : imod(props.tick, 8) === 5
                            ? "w-full h-full bg-indigo-500"
                            : imod(props.tick, 8) === 6
                              ? "w-full h-full bg-violet-500"
                              : "w-full h-full bg-rose-500"
              }
            />
          </Match>

          {/* Scene 1: Moving wallpaper (tiled 100x100 opaque tiles, scrolling vertically) */}
          <Match when={props.scene === 1}>
            <View class="relative w-full h-full bg-slate-200">
              <View
                class="absolute top-0 left-0 flex-col w-[550] h-[1050]"
                style={{ translateY: -pingPong(props.tick * 4, 114) }}
              >
                <For each={rows21()} by={(r) => r}>
                  {(_row) => (
                    <View class="flex-row w-[550] h-[50]">
                      <For each={cols11()} by={(c) => c}>
                        {(_col) => <Image class="w-[50] h-[50]" src="tile.png" />}
                      </For>
                    </View>
                  )}
                </For>
              </View>
            </View>
          </Match>

          {/* Scene 2: Single rectangle (centered 30%x30% = 162x288 logical, color change every frame) */}
          <Match when={props.scene === 2}>
            <View class="w-full h-full items-center justify-center bg-slate-200">
              <View
                class={
                  imod(props.tick, 8) === 0
                    ? "w-[162] h-[288] bg-red-500"
                    : imod(props.tick, 8) === 1
                      ? "w-[162] h-[288] bg-amber-500"
                      : imod(props.tick, 8) === 2
                        ? "w-[162] h-[288] bg-emerald-500"
                        : imod(props.tick, 8) === 3
                          ? "w-[162] h-[288] bg-cyan-500"
                          : imod(props.tick, 8) === 4
                            ? "w-[162] h-[288] bg-blue-500"
                            : imod(props.tick, 8) === 5
                              ? "w-[162] h-[288] bg-indigo-500"
                              : imod(props.tick, 8) === 6
                                ? "w-[162] h-[288] bg-violet-500"
                                : "w-[162] h-[288] bg-rose-500"
                }
              />
            </View>
          </Match>

          {/* Scene 3: Multiple rectangles (9 rects 3x3, each 25%x25% = 135x233 logical, color change) */}
          <Match when={props.scene === 3}>
            <View class="relative w-full h-full bg-slate-200">
              <For each={items9()} by={(i) => i}>
                {(idx) => (
                  <View
                    class={
                      imod(props.tick + idx(), 8) === 0
                        ? "absolute top-0 left-0 w-[135] h-[233] bg-red-500"
                        : imod(props.tick + idx(), 8) === 1
                          ? "absolute top-0 left-0 w-[135] h-[233] bg-amber-500"
                          : imod(props.tick + idx(), 8) === 2
                            ? "absolute top-0 left-0 w-[135] h-[233] bg-emerald-500"
                            : imod(props.tick + idx(), 8) === 3
                              ? "absolute top-0 left-0 w-[135] h-[233] bg-cyan-500"
                              : imod(props.tick + idx(), 8) === 4
                                ? "absolute top-0 left-0 w-[135] h-[233] bg-blue-500"
                                : imod(props.tick + idx(), 8) === 5
                                  ? "absolute top-0 left-0 w-[135] h-[233] bg-indigo-500"
                                  : imod(props.tick + idx(), 8) === 6
                                    ? "absolute top-0 left-0 w-[135] h-[233] bg-violet-500"
                                    : "absolute top-0 left-0 w-[135] h-[233] bg-rose-500"
                    }
                    style={{
                      translateX: 33 + imod(idx(), 3) * 169,
                      translateY: 59 + idiv(idx(), 3) * 292,
                    }}
                  />
                )}
              </For>
            </View>
          </Match>

          {/* Scene 4: Multiple RGB images (6x11 = 66 opaque 100x100 phys opaque tiles, vertical motion 80px) */}
          <Match when={props.scene === 4}>
            <View class="relative w-full h-full bg-slate-200">
              <For each={items66()} by={(i) => i}>
                {(idx) => (
                  <View
                    class="absolute top-0 left-0 w-[50] h-[50]"
                    style={{
                      translateX: 20 + imod(idx(), 6) * 86,
                      translateY: 8 + idiv(idx(), 6) * 78 + pingPong(props.tick * (1 + imod(idx(), 3)) + idx() * 11, 40),
                    }}
                  >
                    <Image class="w-[50] h-[50]" src="tile.png" />
                  </View>
                )}
              </For>
            </View>
          </Match>

          {/* Scene 5: Multiple ARGB images (6x11 = 66 100x100 phys transparent kites, vertical motion 80px) */}
          <Match when={props.scene === 5}>
            <View class="relative w-full h-full bg-slate-200">
              <For each={items66()} by={(i) => i}>
                {(idx) => (
                  <View
                    class="absolute top-0 left-0 w-[50] h-[50]"
                    style={{
                      translateX: 20 + imod(idx(), 6) * 86,
                      translateY: 8 + idiv(idx(), 6) * 78 + pingPong(props.tick * (1 + imod(idx(), 3)) + idx() * 11, 40),
                    }}
                  >
                    <Image class="w-[50] h-[50]" src="kite.png" />
                  </View>
                )}
              </For>
            </View>
          </Match>

          {/* Scene 6: Rotated ARGB images (4x7 = 28 rotated 100x100 phys transparent kites, BILINEAR FLAG_LINEAR, vertical motion 80px) */}
          <Match when={props.scene === 6}>
            <View class="relative w-full h-full bg-slate-200">
              <For each={items28()} by={(i) => i}>
                {(idx) => (
                  <View
                    class="absolute top-0 left-0 w-[50] h-[50]"
                    style={{
                      translateX: 42 + imod(idx(), 4) * 130,
                      translateY: 16 + idiv(idx(), 4) * 124 + pingPong(props.tick * (1 + imod(idx(), 3)) + idx() * 13, 40),
                      rotate: 10 + imod(idx() * 47, 340),
                    }}
                  >
                    <Image class="w-[50] h-[50]" src="kite-linear.png" />
                  </View>
                )}
              </For>
            </View>
          </Match>

          {/* Scene 7: Multiple labels (4x20 = 80 "North Pier" labels, 26-28px phys, color change) */}
          <Match when={props.scene === 7}>
            <View class="relative w-full h-full bg-slate-200">
              <For each={items80()} by={(i) => i}>
                {(idx) => (
                  <View
                    class="absolute top-0 left-0"
                    style={{
                      translateX: 16 + imod(idx(), 4) * 132,
                      translateY: 10 + idiv(idx(), 4) * 46,
                    }}
                  >
                    <Text
                      class={
                        imod(props.tick + idx(), 6) === 0
                          ? "text-sm text-red-600"
                          : imod(props.tick + idx(), 6) === 1
                            ? "text-sm text-amber-600"
                            : imod(props.tick + idx(), 6) === 2
                              ? "text-sm text-emerald-600"
                              : imod(props.tick + idx(), 6) === 3
                                ? "text-sm text-cyan-600"
                                : imod(props.tick + idx(), 6) === 4
                                  ? "text-sm text-blue-600"
                                  : "text-sm text-violet-600"
                      }
                    >
                      North Pier
                    </Text>
                  </View>
                )}
              </For>
            </View>
          </Match>

          {/* Scene 8: Screen sized text (seven original paragraphs, scrolling vertically) */}
          <Match when={props.scene === 8}>
            <View class="relative w-full h-full bg-slate-200">
              <View
                class="absolute top-0 left-0 w-[524] flex-col gap-3 px-2 py-2"
                style={{ translateY: -pingPong(props.tick * 3, 520) }}
              >
                <Text class="w-[500] text-wrap text-sm text-slate-900">
                  At six in the morning the harbor is still blue. The first ferry is tied to a floating landing near the market. A deckhand in a yellow coat brings a bicycle aboard and secures it beside a crate of oranges. On the water a line of silver marks the edge of the outgoing tide. We take our seats on the upper deck and unfold a paper map of the islands. Only the main routes have names. Around the smaller bays somebody has drawn a dozen little arrows in soft pencil.
                </Text>
                <Text class="w-[500] text-wrap text-sm text-slate-900">
                  The boat leaves without a bell. From the stern we can watch the city slip behind the breakwater. Windows on the hill pick up the sun one by one. For a few minutes the towers seem to float above their own reflections. Then a turn to the north puts the wind in our faces. We put away the map. The captain points to a white post between two rocks and tells us to watch for seals. By the time we reach it there are three heads above the waves.
                </Text>
                <Text class="w-[500] text-wrap text-sm text-slate-900">
                  We land at the old mail pier. A handcart waits under a roof of corrugated iron. Its wheels have cut two neat lines through the sand all the way to the first house. The road beyond is narrow enough for a single van. Along the wall small painted tiles show the way to the lighthouse. Some are almost hidden under ivy. One has fallen loose and rests in a shallow bowl on a garden gate. A red arrow on the back sends walkers through a grove of pines.
                </Text>
                <Text class="w-[500] text-wrap text-sm text-slate-900">
                  Past the trees we find a flight of stone steps. Every landing has a different view of the bay. At the first we can see the ferry unloading. At the second the entire village fits between the two ends of a fishing net hung out to dry. At the third a cloud moves across the sun and the sea changes from green to charcoal. We stop for bread and tea on the sheltered side of a low wall.
                </Text>
                <Text class="w-[500] text-wrap text-sm text-slate-900">
                  The keeper has left a notebook beside the door of the tower. Each page records the wind at noon, the height of the water and the number of boats in the channel. Between the columns are sketches of things that washed ashore. There is a wooden spoon with a long handle, half a blue glass float and a piece of timber with three brass hooks still screwed into it. A small envelope holds a photograph of the pier before the winter storm. We recognize the curved roof of the post office.
                </Text>
                <Text class="w-[500] text-wrap text-sm text-slate-900">
                  On the way down we take the path along the west shore. It passes a row of empty sheds and a meadow full of white flowers. The rocks below are striped with salt. A child in tall boots is building a harbor out of flat stones in a pool. Every few minutes a wave rolls over the outer wall. She lifts one stone, turns it around and sets it back in the gap. When we leave, a fleet of small brown leaves is safely at anchor.
                </Text>
                <Text class="w-[500] text-wrap text-sm text-slate-900">
                  The last ferry runs a little early in good weather. We arrive with time to spare and sit on the warm boards of the landing. A pair of swallows circles the roof while the mail cart rattles down the road. Across the channel the first lights of the city have come on. We spread the map between us again. This time we add our own pencil mark beside the steps, a small open circle for the place where we could see both shores at once. The boat turns toward home.
                </Text>
              </View>
            </View>
          </Match>

          {/* Scene 9: Multiple arcs (6x11 = 66 arcs, 100x100 phys, arcWidth 10px phys) */}
          <Match when={props.scene === 9}>
            <View class="relative w-full h-full bg-slate-200">
              <For each={items66()} by={(i) => i}>
                {(idx) => (
                  <View
                    class={
                      imod(idx(), 4) === 0
                        ? "absolute top-0 left-0 w-[50] h-[50] bg-blue-600"
                        : imod(idx(), 4) === 1
                          ? "absolute top-0 left-0 w-[50] h-[50] bg-emerald-600"
                          : imod(idx(), 4) === 2
                            ? "absolute top-0 left-0 w-[50] h-[50] bg-rose-600"
                            : "absolute top-0 left-0 w-[50] h-[50] bg-amber-600"
                    }
                    style={{
                      translateX: 20 + imod(idx(), 6) * 86,
                      translateY: 16 + idiv(idx(), 6) * 82,
                      arcStart: 135,
                      arcSweep: 10 + pingPong(props.tick * (2 + imod(idx(), 4)) + idx() * 23, 340),
                      arcWidth: 5,
                    }}
                  />
                )}
              </For>
            </View>
          </Match>

          {/* Scene 10: Containers (3x10 = 30 cards 270x120 phys with avatar + 2 labels + action, fall 30px) */}
          <Match when={props.scene === 10}>
            <View class="relative w-full h-full bg-slate-200">
              <For each={items30()} by={(i) => i}>
                {(idx) => (
                  <View
                    class="absolute top-0 left-0 w-[135] h-[60] rounded-lg bg-white border border-slate-300"
                    style={{
                      translateX: 34 + imod(idx(), 3) * 169,
                      translateY: 12 + idiv(idx(), 3) * 88 + pingPong(props.tick * (1 + imod(idx(), 3)) + idx() * 7, 15),
                    }}
                  >
                    <View class="absolute top-[10] left-[4] w-[40] h-[40]">
                      <Image class="w-[40] h-[40]" src="pilot.png" />
                    </View>
                    <View class="absolute top-[4] left-[50]">
                      <Text class="text-xs text-slate-900 font-bold">Mira Stone</Text>
                    </View>
                    <View class="absolute top-[18] left-[50]">
                      <Text class="text-xs text-slate-500">Field notes</Text>
                    </View>
                    <View class="absolute top-[34] left-[50] px-2 py-0.5 rounded-md bg-blue-500">
                      <Text class="text-xs text-white font-bold">Explore</Text>
                    </View>
                  </View>
                )}
              </For>
            </View>
          </Match>

          {/* Scene 11: Containers with overlay (30 bouncing cards + 50% opacity full-screen color overlay) */}
          <Match when={props.scene === 11}>
            <View class="relative w-full h-full bg-slate-200">
              <For each={items30()} by={(i) => i}>
                {(idx) => (
                  <View
                    class="absolute top-0 left-0 w-[135] h-[60] rounded-lg bg-white border border-slate-300"
                    style={{
                      translateX: 34 + imod(idx(), 3) * 169,
                      translateY: 12 + idiv(idx(), 3) * 88 + pingPong(props.tick * (1 + imod(idx(), 3)) + idx() * 7, 15),
                    }}
                  >
                    <View class="absolute top-[10] left-[4] w-[40] h-[40]">
                      <Image class="w-[40] h-[40]" src="pilot.png" />
                    </View>
                    <View class="absolute top-[4] left-[50]">
                      <Text class="text-xs text-slate-900 font-bold">Mira Stone</Text>
                    </View>
                    <View class="absolute top-[18] left-[50]">
                      <Text class="text-xs text-slate-500">Field notes</Text>
                    </View>
                    <View class="absolute top-[34] left-[50] px-2 py-0.5 rounded-md bg-blue-500">
                      <Text class="text-xs text-white font-bold">Explore</Text>
                    </View>
                  </View>
                )}
              </For>
              <View
                class={
                  imod(props.tick, 6) === 0
                    ? "absolute top-0 left-0 w-[540] h-[936] bg-red-500 opacity-50"
                    : imod(props.tick, 6) === 1
                      ? "absolute top-0 left-0 w-[540] h-[936] bg-amber-500 opacity-50"
                      : imod(props.tick, 6) === 2
                        ? "absolute top-0 left-0 w-[540] h-[936] bg-emerald-500 opacity-50"
                        : imod(props.tick, 6) === 3
                          ? "absolute top-0 left-0 w-[540] h-[936] bg-cyan-500 opacity-50"
                          : imod(props.tick, 6) === 4
                            ? "absolute top-0 left-0 w-[540] h-[936] bg-blue-500 opacity-50"
                            : "absolute top-0 left-0 w-[540] h-[936] bg-violet-500 opacity-50"
                }
              />
            </View>
          </Match>

          {/* Scene 12: Containers with opa (30 bouncing cards at 50% opacity) */}
          <Match when={props.scene === 12}>
            <View class="relative w-full h-full bg-slate-200">
              <For each={items30()} by={(i) => i}>
                {(idx) => (
                  <View
                    class="absolute top-0 left-0 w-[135] h-[60] rounded-lg bg-white border border-slate-300 opacity-50"
                    style={{
                      translateX: 34 + imod(idx(), 3) * 169,
                      translateY: 12 + idiv(idx(), 3) * 88 + pingPong(props.tick * (1 + imod(idx(), 3)) + idx() * 7, 15),
                    }}
                  >
                    <View class="absolute top-[10] left-[4] w-[40] h-[40]">
                      <Image class="w-[40] h-[40]" src="pilot.png" />
                    </View>
                    <View class="absolute top-[4] left-[50]">
                      <Text class="text-xs text-slate-900 font-bold">Mira Stone</Text>
                    </View>
                    <View class="absolute top-[18] left-[50]">
                      <Text class="text-xs text-slate-500">Field notes</Text>
                    </View>
                    <View class="absolute top-[34] left-[50] px-2 py-0.5 rounded-md bg-blue-500">
                      <Text class="text-xs text-white font-bold">Explore</Text>
                    </View>
                  </View>
                )}
              </For>
            </View>
          </Match>

          {/* Scene 13: Second opacity pass (PocketJS uses the same compositing path as scene 12) */}
          <Match when={props.scene === 13}>
            <View class="relative w-full h-full bg-slate-200">
              <For each={items30()} by={(i) => i}>
                {(idx) => (
                  <View
                    class="absolute top-0 left-0 w-[135] h-[60] rounded-lg bg-white border border-slate-300 opacity-50"
                    style={{
                      translateX: 34 + imod(idx(), 3) * 169,
                      translateY: 12 + idiv(idx(), 3) * 88 + pingPong(props.tick * (1 + imod(idx(), 3)) + idx() * 7, 15),
                    }}
                  >
                    <View class="absolute top-[10] left-[4] w-[40] h-[40]">
                      <Image class="w-[40] h-[40]" src="pilot.png" />
                    </View>
                    <View class="absolute top-[4] left-[50]">
                      <Text class="text-xs text-slate-900 font-bold">Mira Stone</Text>
                    </View>
                    <View class="absolute top-[18] left-[50]">
                      <Text class="text-xs text-slate-500">Field notes</Text>
                    </View>
                    <View class="absolute top-[34] left-[50] px-2 py-0.5 rounded-md bg-blue-500">
                      <Text class="text-xs text-white font-bold">Explore</Text>
                    </View>
                  </View>
                )}
              </For>
            </View>
          </Match>

          {/* Scene 14: Containers with scrolling (2x24 = 48 cards, row gap 32px phys, smooth vertical scroll) */}
          <Match when={props.scene === 14}>
            <View class="relative w-full h-full bg-slate-200">
              <View
                class="absolute top-0 left-0 w-[540] h-[1860]"
                style={{ translateY: -pingPong(props.tick * 4, 900) }}
              >
                <For each={items48()} by={(i) => i}>
                  {(idx) => (
                    <View
                      class="absolute top-0 left-0 w-[135] h-[60] rounded-lg bg-white border border-slate-300"
                      style={{
                        translateX: 90 + imod(idx(), 2) * 225,
                        translateY: 12 + idiv(idx(), 2) * 76,
                      }}
                    >
                      <View class="absolute top-[10] left-[4] w-[40] h-[40]">
                        <Image class="w-[40] h-[40]" src="pilot.png" />
                      </View>
                      <View class="absolute top-[4] left-[50]">
                        <Text class="text-xs text-slate-900 font-bold">Mira Stone</Text>
                      </View>
                      <View class="absolute top-[18] left-[50]">
                        <Text class="text-xs text-slate-500">Field notes</Text>
                      </View>
                      <View class="absolute top-[34] left-[50] px-2 py-0.5 rounded-md bg-blue-500">
                        <Text class="text-xs text-white font-bold">Explore</Text>
                      </View>
                    </View>
                  )}
                </For>
              </View>
            </View>
          </Match>

          {/* Scene 15: Widgets demo (profile + live bars + 16-ch chart + 8 widget rows) */}
          <Match when={props.scene === 15}>
            <View class="w-full h-full flex-col justify-between p-4 bg-slate-100 gap-3">
              <View class="flex-row items-center gap-3 p-3 rounded-xl bg-white border border-slate-300">
                <Image class="w-[40] h-[40]" src="pilot.png" />
                <View class="flex-col gap-1">
                  <Text class="text-base text-slate-900 font-bold">Mira Stone</Text>
                  <Text class="text-xs text-slate-500">Embedded UI Engineer · T153 Cortex-A7</Text>
                </View>
              </View>

              <View class="flex-row gap-3">
                <View class="flex-1 flex-col gap-2 p-3 rounded-xl bg-white border border-slate-300">
                  <Text class="text-xs text-slate-500 font-bold">PRIMARY METRIC</Text>
                  <Text class="text-4xl text-slate-900 font-bold">{pingPong(props.tick * 3, 260)}</Text>
                  <View class="w-[220] h-2 rounded-md bg-slate-200">
                    <View class="h-2 rounded-md bg-blue-500" style={{ width: 12 + pingPong(props.tick * 4, 208) }} />
                  </View>
                </View>
                <View class="flex-1 flex-col gap-2 p-3 rounded-xl bg-white border border-slate-300">
                  <Text class="text-xs text-slate-500 font-bold">POWER OUTPUT</Text>
                  <Text class="text-4xl text-emerald-600 font-bold">{pingPong(props.tick * 5, 240)} kW</Text>
                  <View class="w-[220] h-2 rounded-md bg-slate-200">
                    <View class="h-2 rounded-md bg-emerald-500" style={{ width: 12 + pingPong(props.tick * 6, 208) }} />
                  </View>
                </View>
              </View>

              <View class="flex-col gap-2 p-3 rounded-xl bg-white border border-slate-300">
                <Text class="text-xs text-slate-500 font-bold">MONTHLY REVENUE CHART</Text>
                <View class="flex-row items-end justify-between w-[484] h-[140] contain-strict">
                  <For each={items16()} by={(i) => i}>
                    {(idx) => (
                      <View
                        class={imod(idx(), 3) === 0 ? "w-[24] rounded-sm bg-blue-500" : imod(idx(), 3) === 1 ? "w-[24] rounded-sm bg-emerald-500" : "w-[24] rounded-sm bg-amber-500"}
                        style={{ height: 16 + pingPong(props.tick * 5 + idx() * 17, 120) }}
                      />
                    )}
                  </For>
                </View>
              </View>

              <View class="flex-col gap-2">
                <For each={items8()} by={(i) => i}>
                  {(idx) => (
                    <View class="flex-row items-center justify-between px-3 py-2 rounded-xl bg-white border border-slate-300">
                      <Text class="text-sm text-slate-800 font-bold">Task #{idx() + 1}</Text>
                      <View class="w-[200] h-3 rounded-md bg-slate-200">
                        <View
                          class={imod(idx(), 2) === 0 ? "h-3 rounded-md bg-blue-500" : "h-3 rounded-md bg-rose-500"}
                          style={{ width: 16 + pingPong(props.tick * (3 + imod(idx(), 3)) + idx() * 23, 184) }}
                        />
                      </View>
                      <Text class="text-xs text-blue-600 font-bold">{pingPong(props.tick * 2 + idx() * 11, 100)}%</Text>
                    </View>
                  )}
                </For>
              </View>
            </View>
          </Match>

        </Switch>
      </View>
    </View>
  );
}
