# AXIOM 1.0.0 QA3 · artifact record

**Release blocked.** Test only in a disposable Windows account with synthetic records. The package is unsigned. Respect OS security controls. Existing profiles upgrade to schema 5. Preserve a pre-upgrade backup before testing. Do not use an older executable with an upgraded profile.

## Downloads

- [Windows x64 installer inside a ZIP](https://github.com/arian237mf-commits/axiom/actions/runs/50289681814/artifacts/17224769259) from [GitHub Actions](https://github.com/arian237mf-commits/axiom/actions/runs/50289681814/job/155116398208). GitHub may require sign-in. Retention ends on 25 December 2026 at 12:13 UTC. Verify the outer ZIP and its sole installer separately. The installer includes the offline Microsoft WebView2 runtime.
- [Source, tests and documentation ZIP](https://github.com/arian237mf-commits/axiom/archive/46fcbf78c657e8b15795c77f8ee773505c06a164.zip). Checked all 208 tracked files against the Git tree. The source adds tests, harness cleanup, evidence, documentation and verification tools after packaging. Application code, bundled resources and build workflow match the installer revision. See the separate test counts in TEST_REPORT.md.

Artifact | Source | Bytes | SHA-256
---|---|---:|---
Actions ZIP | [Build 69529e9](https://github.com/arian237mf-commits/axiom/commit/69529e9d4463f13dddb995627a3bf8ee7827c0ce) | 305,491,209 | `1a6b19aa84bf8eab688f5fcf2c32ef90db8bef653b958cbc63afbb342a3c4160`
NSIS installer | `69529e9d4463f13dddb995627a3bf8ee7827c0ce` | 305,491,045 | `3d3db4bfedfe60950d7396caa0414386c29d07e2f3638754f931aa2fe708f9c7`
Installed axiom.exe | Same job | 21,663,232 | `f8411735d2ec51ae9e339e3048e6fa61bbf605236bfa7798c098ec270c214293`
Source ZIP | [46fcbf78c657e8b15795c77f8ee773505c06a164](https://github.com/arian237mf-commits/axiom/tree/46fcbf78c657e8b15795c77f8ee773505c06a164) | 704,724 | `679738a3309d1627dfaf4cb5af0d7861bf83f1fafb50050287450cd09d9df44f`

## Verification

Use a trusted copy of [SHA256SUMS.txt](../SHA256SUMS.txt) and [the job record](evidence/qa3-package.json). Filenames can differ on download. The digest is independent of the filename. Do not run a file whose digest does not match. Python 3.11 or later can validate the ZIP or the extracted installer without launching it.

```powershell
python scripts/verify-qa.py AXIOM-Windows-QA3.zip
Get-FileHash -Algorithm SHA256 .\AXIOM_1.0.0_x64_QA3-setup.exe
Get-AuthenticodeSignature .\AXIOM_1.0.0_x64_QA3-setup.exe
```

GitHub may change ZIP compression. Check archive identity and each blob against the exact commit from a Git checkout. The manifest follows the source commit to avoid hashing itself.

```sh
python3 scripts/verify-source.py --github --revision 46fcbf78c657e8b15795c77f8ee773505c06a164 AXIOM_1.0.0_QA3_source.zip
```

See the [test report](TEST_REPORT.md), [performance measurements](PERFORMANCE_REPORT.md), [security findings](SECURITY_REPORT.md), [functional gaps](FUNCTIONAL_BLOCKERS.md), [environment-only checks](ENVIRONMENT_BLOCKERS.md) and [Persian guide](USER_GUIDE_FA.md).
