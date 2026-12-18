# AXIOM 1.0.0 QA3 · artifact record

**Release blocked.** Test only in a disposable Windows account with synthetic records. The package is unsigned. Respect OS security controls. Existing profiles upgrade to schema 5. Preserve a pre-upgrade backup before testing. Do not use an older executable with an upgraded profile.

## Downloads

- [Windows x64 installer inside a ZIP](https://github.com/arian237mf-commits/axiom/actions/runs/50194482299/artifacts/17183210273) from [GitHub Actions](https://github.com/arian237mf-commits/axiom/actions/runs/50194482299/job/154799859010). GitHub may require sign-in. Retention ends on 25 December 2026 at 00:57 UTC. Verify the outer ZIP and its sole installer separately. The installer includes the offline Microsoft WebView2 runtime.
- [Source, tests and documentation ZIP](https://github.com/arian237mf-commits/axiom/archive/81ed10cabe42e09193b675e3db7ebc3bef7d21a4.zip). Checked all 201 tracked files against the Git tree. The source adds evidence, documentation and verification tools after packaging. No application, bundled resources, tests or build workflow changed.

Artifact | Source | Bytes | SHA-256
---|---|---:|---
Actions ZIP | [Build f8106e4](https://github.com/arian237mf-commits/axiom/commit/f8106e417dd4f3af555788c8e21a874b2ff2b73a) | 305,493,264 | `458b452b07ea53cc117a0809bd82b02f3b5bb0d4b13071cb8d25c4fb2f802b0f`
NSIS installer | `f8106e417dd4f3af555788c8e21a874b2ff2b73a` | 305,493,100 | `bb17d38d2ba7f2edd71e8f76e5fa90bc3d43ba0a3b0a27b948899fe8db6afedb`
Installed axiom.exe | Same job | 21,661,184 | `a4e39c1167041d20338b3e581540b4c28daeca145a80d46fa3a9b85e752ccd66`
Source ZIP | [81ed10cabe42e09193b675e3db7ebc3bef7d21a4](https://github.com/arian237mf-commits/axiom/tree/81ed10cabe42e09193b675e3db7ebc3bef7d21a4) | 678,097 | `6ec2322b752e266013e363cc8266bf8ed5419552014e77c752afa261947029c9`

## Verification

Use a trusted copy of [SHA256SUMS.txt](../SHA256SUMS.txt) and [the job record](evidence/qa3-package.json). Filenames can differ on download. The digest is independent of the filename. Do not run a file whose digest does not match. Python 3.11 or later can validate the ZIP or the extracted installer without launching it.

```powershell
python scripts/verify-qa.py AXIOM-Windows-QA3.zip
Get-FileHash -Algorithm SHA256 .\AXIOM_1.0.0_x64_QA3-setup.exe
Get-AuthenticodeSignature .\AXIOM_1.0.0_x64_QA3-setup.exe
```

GitHub may change ZIP compression. Check archive identity and each blob against the exact commit from a Git checkout. The manifest follows the source commit to avoid hashing itself.

```sh
python3 scripts/verify-source.py --github --revision 81ed10cabe42e09193b675e3db7ebc3bef7d21a4 AXIOM_1.0.0_QA3_source.zip
```

See the [test report](TEST_REPORT.md), [performance measurements](PERFORMANCE_REPORT.md), [security findings](SECURITY_REPORT.md), [functional gaps](FUNCTIONAL_BLOCKERS.md), [environment-only checks](ENVIRONMENT_BLOCKERS.md) and [Persian guide](USER_GUIDE_FA.md).
