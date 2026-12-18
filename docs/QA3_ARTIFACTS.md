# AXIOM 1.0.0 QA3 · artifact record

**Production release blocked.** Use a disposable account and synthetic data only. AXIOM is unsigned. Do not bypass Windows safeguards. The packaged runtime opened external TCP connections on the test host. No owner records or personal annual plan are included.

## Download and verify

1. [Get the Windows x64 package from GitHub Actions](https://github.com/arian237mf-commits/axiom/actions/runs/50172309224/artifacts/17171554330). Sign in to GitHub if prompted. The retained Actions ZIP is scheduled to expire on 24 December 2026 at 22:44 UTC. Its SHA-256 is `69d3f2d6e5a4eb98dbc4982fb693037d7f190b8d6578e9c4aae3f704b88a5c65`. Verify the ZIP before extracting the single NSIS installer. The [build job](https://github.com/arian237mf-commits/axiom/actions/runs/50172309224/job/154723281328) contains the original checks.
2. [Get the pinned source, tests and documentation](https://github.com/arian237mf-commits/axiom/archive/e5a6e1adf3b90dae2b680e293033a1f2def5dc22.zip). The source archive includes all 189 tracked files at that revision. It has been verified against the Git tree. GitHub can change compression without changing the tree. If the hash differs, stop and verify every blob and the revision before use.
3. Compare the unzipped installer and downloaded source ZIP against [SHA256SUMS.txt](../SHA256SUMS.txt). Filenames in the local handoff differ from GitHub's defaults. Renaming files leaves the checksums intact.

```powershell
Get-FileHash -Algorithm SHA256 .\AXIOM_1.0.0_x64_QA3-setup.exe
Get-AuthenticodeSignature .\AXIOM_1.0.0_x64_QA3-setup.exe
Get-FileHash -Algorithm SHA256 .\AXIOM_1.0.0_QA3_source.zip
```

Artifact | Revision | SHA-256
---|---|---
Windows installer | [49bf60b30303fadfc0bb7c56a1145a0cdb59de8c](https://github.com/arian237mf-commits/axiom/commit/49bf60b30303fadfc0bb7c56a1145a0cdb59de8c) | `dc6546a0b4a58593b49c6d49d202905fd3eeb3deda63356a3d20efc2f5eda9ee`
Installed axiom.exe | Same Windows job | `48f3b5003c28979e9f2292881e67eb774836bd6119030299db0e27d19db9ab0a`
Source ZIP | [e5a6e1adf3b90dae2b680e293033a1f2def5dc22](https://github.com/arian237mf-commits/axiom/tree/e5a6e1adf3b90dae2b680e293033a1f2def5dc22) | `65e68c7c3e8a984dc8d1fdbff37c48521eea9e2a8862b55e43fd8ff29b1a9e21`

The later source revision includes qualification evidence and audit tooling. Git comparison found no differences to packaged application sources, web UI, bundled guides, tests, lockfile or Windows build workflow. This record and SHA256SUMS.txt follow the source archive to avoid a self-referential checksum.

From a Git checkout containing the source commit, run the following check against the downloaded ZIP.

```sh
python3 scripts/verify-source.py --github --revision e5a6e1adf3b90dae2b680e293033a1f2def5dc22 AXIOM_1.0.0_QA3_source.zip
```

The [test report](TEST_REPORT.md), [performance comparison](PERFORMANCE_REPORT.md), [security findings](SECURITY_REPORT.md), [functional blockers](FUNCTIONAL_BLOCKERS.md), [environment-only blockers](ENVIRONMENT_BLOCKERS.md) and [Persian user guide](USER_GUIDE_FA.md) accompany the build.
