import { defineHostConfig } from "@pocketjs/framework/host-config";

export default defineHostConfig({
  host: "./pocket.host.json",
  app: {
    id: "dev.pocket-nexus.t153.bench",
    title: "PocketJS T153 raster benchmark",
    version: "1.0.0",
    entry: "app.tsx",
    output: "t153-bench-main",
    framework: "solid",
    viewport: { fixed: { logical: [540, 960], presentation: "native" } },
    features: ["text.glyphs.baked", "input.buttons"],
    aot: true,
    model: "compiled",
  },
});
