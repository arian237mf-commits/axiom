# Performance and installer size · QA2

## Original package investigation

The earlier QA installer measured 309,498,170 bytes, 295.16 MiB or 309.50 decimal MB. SHA-256 was 5ce69a313cdc9b36c4441403fa8c3e9abbce46a5b335a31c8dda59ee44bcd089. The GNU application file before NSIS compression was 46,635,520 bytes. The table uses 7-Zip 25.01 listing output with the -slt switch. Packed sizes are direct measurements. The last row is the exact unassigned difference to the package length. Percentages are rounded.

Component | Packed bytes | Share
---|---:|---:
$PLUGINSDIR/modern-wizard.bmp | 1,884 | 0.0006%
$PLUGINSDIR/nsDialogs.dll | 6,037 | 0.0020%
$PLUGINSDIR/System.dll | 11,703 | 0.0038%
$PLUGINSDIR/WebView2.exe | 295,406,344 | 95.4469%
axiom.exe | 13,771,230 | 4.4495%
WebView2Loader.dll | 80,593 | 0.0260%
USER_GUIDE_FA.md | 4,757 | 0.0015%
RELEASE_NOTES.md | 606 | 0.0002%
THIRD_PARTY_NOTICES.md | 3,868 | 0.0012%
LICENSES.txt | 78,487 | 0.0254%
NSIS executable, installer metadata, uninstaller and unlisted stream data | 132,661 | 0.0429%

The embedded runtime digest was 00e9d4b9a1fc262393234092f4aa5ec565479caed2801d2df01634a7429674eb. Its 295,406,344 stored bytes account for nearly all the footprint. Removing it would save approximately 282 MiB while losing offline installation on machines missing the runtime. QA2 retains Tauri's offlineInstaller setting. A bootstrapper would depend on connectivity. A runtime-required slim build would need reliable version detection and a tested offline provisioning alternative. Neither is shipped. The optional GNU path remains documented for engineering use.

## Local volume experiment

The final standalone run used Debian x64, AMD EPYC 9V74 virtual CPU, two CPU quota, 8 GiB memory ceiling, Rust 1.100.1 dev/test profile with debug symbols disabled, Node 24.22.3 and pnpm 11.25.0. Synthetic data included 10,000 tasks, 5,000 topics, 15,000 edges, 20,000 study records across 1,250 dates, 50,000 review items plus 50,000 logs, 1,000 projects, 10,000 experiments and 10,000 outcomes. Generated SQL is in src-tauri/tests/stress.rs. Volume data is designed for database load. Many rows use artificial keys, durations, dates and timestamps. End-to-end semantic data validation is tested separately.

| Measurement | Result | Scope |
|---|---:|---|
| Database/service reopen | 3.77 ms | Existing database, warm OS cache |
| Dashboard p50 / p95 | 49.02 / 57.28 ms | 40 calls, sorted elements 20 and 38 |
| Atlas read | 148.53 ms | First 500 nodes, bounded edges and all-topic counts |
| Normalized search | 102.59 ms | Synthetic Persian query |
| 365-day report | 110.00 ms | 1,000 grouped project outcomes |
| Daily proposal | 320.18 ms | 10,000 tasks, 120 minutes, 12-minute reserve |
| Verified backup | 1.815 s | Snapshot, ZIP, manifest and staging checks |
| Restore | 4.264 s | Includes safety backup, swap and checks |
| Database health | 732.22 ms | Full integrity and FK check |

These are service-level elapsed times, including the test request helper. All except dashboard are single samples. A repeated per-topic search over the review table took 8.359 seconds for one Atlas response. The updated read groups next due dates once in a materialized query. The final standalone read took 0.149 seconds. See evidence/qa2-slow-atlas.txt and evidence/qa2-benchmark.txt. Load and cache differences preclude a precise speedup guarantee. The Vite build reports 881.79 kB for the main script and 1,593.71 kB for the ELK graph worker. The graph component is lazy-loaded. Further splitting and interactive profiling remain open.

## Windows measurement boundaries

Section 13 targets cold interactive start within 3 seconds, warm p95 within 200 ms, idle CPU around or below 1 percent over 60 seconds, and ordinary dashboard working set at or below 200 MB including WebView2 where measurable. The hosted check times a nonzero window handle plus database presence. Window creation can precede usability. The process-tree sample sums working sets and can double count shared pages. CPU is measured against one logical processor when membership is unchanged. A relaunch is a short activity sample, not representative sustained use. The 320 ms debug proposal warrants a release-profile test on representative hardware. Interactive p95, sustained active use and populated graph rendering remain unmeasured.

## MSVC candidate measurements

[Run 50052977234](https://github.com/arian237mf-commits/axiom/actions/runs/50052977234) tested 9b2d58a on Microsoft Windows Server 2025 Datacenter, AMD EPYC 7763, four logical processors, fresh test profile. Evidence is in evidence/qa2-windows.txt.

| Item | Measurement | Interpretation |
|---|---:|---|
| Offline NSIS file | 305,570,227 bytes | 291.41 MiB, 3,927,943 bytes below the previous GNU package |
| Installed AXIOM executable | 21,205,504 bytes | PE32+ Windows GUI, x86-64 |
| Installed AXIOM folder | 21,923,686 bytes | Includes notices, guides and uninstaller. Excludes the shared WebView2 runtime, app data and caches |
| Initial launch | 3,099 ms | Window plus SQLite existence, 99 ms beyond the cold-start target. Actual readiness unverified |
| Reopen after same-version reinstall | 110 ms | One observation with a warm OS cache |
| Main process five seconds after initial launch | 45,232,128 bytes | Excludes child processes |
| Process tree after second launch attempt | 363,978,752 bytes | Short post-launch activity sample |
| Idle process tree | 362,872,832 to 364,716,032 bytes | Seven processes, 347.82 MiB final summed working set. Above the 200 MB dashboard target |
| Idle CPU | 0.2342 percent of one logical processor | Stable process membership for 60.048 seconds, within the idle target on this runner |

The NSIS wrapper is a 32-bit bootstrap executable. The installed executable is x64. This is Tauri's MSVC packaging path. The archive uses solid LZMA, so an individual compressed byte attribution is unavailable for this bundle. Its uncompressed Microsoft runtime payload is 295,406,344 bytes and matches the prior standalone runtime digest. The size difference between configurations does not isolate compiler effects. Verify private working set, shared pages and process ownership on both client systems before treating the above-target memory observation as resolved. Do not drop the standalone runtime to meet a memory target.
