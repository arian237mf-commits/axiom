import { defineConfig } from "@playwright/test";
const built = process.env.AXIOM_E2E_BUNDLE === "1";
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
    reuseExistingServer: !built,
    command: built
      ? "pnpm exec vite preview --bypass-lock --host 127.0.0.1 --port 5173 --strictPort"
      : "pnpm dev --bypass-lock --host 127.0.0.1",
    url: "http://127.0.0.1:5173",
  },
});
