import { defineConfig } from "@playwright/test";

export default defineConfig({
  testDir: "./e2e",
  timeout: 30_000,
  use: { baseURL: "http://127.0.0.1:4173", channel: "chromium" },
  webServer: {
    command: "node server.js",
    url: "http://127.0.0.1:4173",
    reuseExistingServer: false,
    env: {
      PORT: "4173",
      WORKBENCH_DATA: process.env.WORKBENCH_DATA ?? "workbench-e2e-data.json",
    },
  },
});
