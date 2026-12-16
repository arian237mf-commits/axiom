import { defineConfig } from "@playwright/test";
export default defineConfig({
  testDir: "tests",
  testMatch: /.*\.spec\.ts/,
  workers: 1,
  timeout: 30000,
  use: {
    baseURL: "http://127.0.0.1:5173",
    launchOptions: process.env.CHROMIUM
      ? { executablePath: process.env.CHROMIUM }
      : {},
    viewport: { width: 1366, height: 768 },
  },
  webServer: {
    reuseExistingServer: true,
    command: "pnpm dev --bypass-lock --host 127.0.0.1",
    url: "http://127.0.0.1:5173",
  },
});
