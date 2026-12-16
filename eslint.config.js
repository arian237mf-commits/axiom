import ts from "typescript-eslint";
export default ts.config({
  files: ["**/*.{ts,tsx}"],
  languageOptions: { parser: ts.parser },
  plugins: { "@typescript-eslint": ts.plugin },
  rules: {
    "no-debugger": "error",
    "no-constant-condition": "error",
    "no-duplicate-case": "error",
    "no-unreachable": "error",
    "@typescript-eslint/no-floating-promises": "off",
  },
});
