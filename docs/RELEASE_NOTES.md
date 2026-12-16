# AXIOM 1.0.0 · QA build

**Release blocked. For disposable test data on an isolated Windows account.**

The cross-built installer is unsigned. It targets Windows 10/11 x64 and includes the Microsoft Evergreen WebView2 standalone installer. Native installation, launch, upgrades, tray, DPI, suspend and uninstall have not been verified on Windows. QA and future release builds use the same app identifier. Keep this build separate from personal data. Review the full status matrix before testing.

The GUI relies on local SQLite, local fonts and the WebView2 runtime. The app does not need an account, AI service or network connection to a backend. External resource links open only on request. Microsoft runtime behavior still requires native network testing. The full archive includes personal journal text and linked file paths in cleartext. Keep archives private.

See USER_GUIDE_FA.md, IMPLEMENTATION_STATUS.md, TEST_REPORT.md and WINDOWS_QA.md. This package does not certify the release criteria or owner setup.
