# QA3 performance and installer composition

**NFR-03 fails.** The targets remain cold launch within 3 seconds, warm interaction p95 within 200 ms, roughly under 1% of one CPU over 60 seconds at idle and ordinary dashboard working set within 200 MB including app-owned WebView2 processes. The packaged client has no Windows 10 or 11 pass.

## Hosted Windows measurements

QA2 used [run 50052977234](https://github.com/arian237mf-commits/axiom/actions/runs/50052977234) at 9b2d58a. The QA3 measurements come from [run 50194482299](https://github.com/arian237mf-commits/axiom/actions/runs/50194482299) at f8106e417dd4f3af555788c8e21a874b2ff2b73a. The QA3 host ran Windows Server 2025 Datacenter with four logical processors on AMD EPYC 9V45. Different runner machines, runtime caches and loads limit direct comparisons. Each launch below is a single observation.

Observation | QA2 | QA3
---|---:|---:
First window and SQLite file present | 3,099 ms | 7,675 ms
First post-render dashboard title | unmeasured | 7,885 ms
Reinstalled window and file present | 110 ms | 114 ms
Reinstalled dashboard paint marker | unmeasured | 491 ms
First confirmed input response since launch | unmeasured | 8,667 ms
End of first idle tree sample | 347.82 MiB | 371.60 MiB
First idle CPU, one logical core | 0.234% | 0.182% over 60.04 s
Dashboard-only steady tree | unmeasured | 346.39 MiB
Dashboard-only CPU | unmeasured | 0.078% over 60.03 s

The first run included native UI Automation actions on the installed, empty profile. The main window title changes after two animation frames. A response requires a new route title following invocation. Launch to first response includes automation setup. This is an upper bound on the time to a responsive control on that host. The route measurements below are individual transitions. The dashboard-only run followed reinstall with no navigation. No populated native workload or repeated Windows p95 has been established.

Phase | Input to render (ms) | Main bytes | WebView2 bytes | Sum bytes | Private resident | Shareable resident
---|---:|---:|---:|---:|---:|---:
Analytics | 95 | 36,294,656 | 350,179,328 | 386,473,984 | 89,399,296 | 296,865,792
Knowledge | 385 | 36,585,472 | 360,099,840 | 396,685,312 | 95,985,664 | 300,699,648
Dashboard | 59 | 37,031,936 | 362,299,392 | 399,331,328 | 100,810,752 | 296,689,664
Idle after navigation | — | 36,556,800 | 353,079,296 | 389,636,096 | 91,848,704 | 297,787,392
Dashboard after reinstall | — | 36,204,544 | 326,778,880 | 362,983,424 | 81,219,584 | 281,763,840
Dashboard after 60 seconds | — | 35,995,648 | 327,221,248 | 363,216,896 | 77,279,232 | 285,937,664

WebView2 accounted for 90.1% of the steady dashboard sum. Private and shareable memory came from independently sampled counters. The sum may count shared physical pages multiple times. The 200 MB target still applies to the whole process tree. The earlier 49bf60b dashboard tree measured 371,281,920 bytes. See [previous evidence](evidence/qa3-49bf60b-windows.txt), [this package](evidence/qa3-windows.txt), [QA2](evidence/qa2-windows.txt) and [client procedure](WINDOWS_QA.md).

## Production web bundle and Rust service

The initial JavaScript chunk fell from 881.79 to 547.60 kB, or 269.82 to 165.72 kB gzip. Lazy loading the knowledge and Markdown routes defers work. A Vite warning still flags a chunk larger than 500 kB. Disabling the optional companion now destroys its window. No WebView2 sandbox, antimalware or signing bypass is required. Neither optimization resolved the full Windows memory budget.

The following test served built assets on loopback in Chromium 156.0.8078.79 at 1366 × 768 with the release Rust harness, SQLite, 120 nodes, 119 edges and 80 tasks. It contains no activity history. The same procedure opened each view 21 times, recording the first separately. Time starts at programmatic navigation click and ends at a route-specific DOM marker followed by two animation frames. For knowledge the script waits for all 120 node elements. p95 is the nineteenth sorted warm sample of 20. This tests renderer and service latency, excluding human input, native window management and the packaged IPC transport.

View | QA2 first / warm p95 (ms) | QA3 first / warm p95 (ms)
---|---:|---:
Analytics | 128.7 / 66.6 | 79.9 / 68.6
Knowledge | 1498.8 / 617.5 | 973.3 / 253.4
Dashboard | 77.8 / 72.8 | 76.9 / 73.6

The 120-node graph p95 improved by 364.1 ms, about 59% in this comparison. It still exceeds 200 ms. The earlier QA3 build at 49bf60b recorded 667.6 ms in a separate run. The layout cache retains one ordered topology and its positions. Graph content is read fresh. A full set of stored coordinates also avoids starting the worker. The alternative table mounts at most 15 data rows for a 500-node page. The dashboard and analytics p95 values rose by 0.8 and 2.0 ms. Both runs ended at the original revision without renderer exceptions or external HTTP(S) requests. They used separate temporary profiles and real application services. Build each checkout with the locked dependencies and use QA3's benchmark script for both. Pass the corresponding built dist and harness paths. See [QA2 samples](evidence/qa2-ui-benchmark.txt) and [QA3 samples](evidence/qa3-ui-benchmark.txt).

```sh
pnpm build
cargo build --locked --release --manifest-path src-tauri/Cargo.toml --features harness --bin harness
CHROMIUM=/usr/bin/chromium node scripts/ui-benchmark.mjs dist src-tauri/target/release/harness
```

## Release service comparison

Debian x64 cloud workspace, AMD EPYC 9V74 virtual CPU at sampling, two CPU quota and 8 GiB memory ceiling. Rust 1.100.1, Node 24.22.3 and pnpm 11.25.0. Three separate single-test-thread release trials per revision. The baseline is the audited source at 7b0e7b20940e683faf2a546ecea3a5ede330bfd2. The baseline program prints a literal “Rust debug fixture” even when cargo reports the optimized release profile. Both logs retain the actual build profile. Earlier QA2 samples may include competing workloads. The final QA3 timing sequence ran after compilation and the browser regression suite. The ranges show substantial variance. Comparisons describe these fixture runs only.

Synthetic volume comprises 10,000 tasks, 5,000 topics, 15,000 edges, 20,000 study records across 1,250 dates, 50,000 review items, 50,000 review logs, 1,000 projects, 10,000 experiments and 10,000 outcomes. See src-tauri/tests/stress.rs. The fixture checks a 500-node graph page, due count and restored record totals. The dashboard series has 40 requests per trial. Other entries are one observation per trial. Times in milliseconds include the service helper.

Operation | QA2 median | QA3 median | QA3 range
---|---:|---:|---:
Database reopen | 1.532 | 1.617 | 1.382–1.724
Dashboard p50 | 19.044 | 21.871 | 21.725–23.541
Dashboard p95 | 32.801 | 24.587 | 23.748–33.226
Knowledge view data | 72.399 | 102.317 | 92.504–108.930
Search | 15.492 | 15.097 | 14.136–15.496
Annual report | 38.138 | 34.361 | 33.958–41.041
Day proposal | 152.318 | 63.053 | 61.734–82.613
Verified backup | 518.415 | 452.656 | 451.256–480.579
Restore including safety copy | 1319.050 | 1339.208 | 1245.423–1366.252
Integrity check | 293.937 | 267.983 | 257.513–272.934

Day proposal time fell from 152.318 to 63.053 ms. Annual report and verified backup were faster on this fixture. Knowledge view data took 102.317 ms, up from 72.399 ms. Restore, reopen and median dashboard requests took longer, though dashboard p95 fell. The service timing and client interaction measurements have different end points. See [scheduler comparison](SCHEDULER_COMPARISON.md), [baseline](evidence/qa2-release-baseline.txt) and [candidate](evidence/qa3-benchmark.txt) for results and commands. The earlier QA3 trial recorded before the Windows retry change is superseded here by runs against the packaged application revision.

## MSVC installer

Size | QA2 bytes | QA3 bytes
---|---:|---:
Installer | 305,570,227 | 305,493,100
Application executable | 21,205,504 | 21,661,184
Installed files under application directory | 21,923,686 | 22,390,573

The QA3 NSIS installer is 291.34 MiB. The application directory excludes the user profile and system runtime. NSIS uses a solid compressed stream. Assigning the whole packed stream to its first member would give a misleading per-file figure. The following uncompressed member counts are from the 7-Zip listing and hash-matched payloads. The last member's size uses the matched guide file.

Member | Uncompressed bytes
---|---:
MicrosoftEdgeWebView2RuntimeInstaller.exe | 295,219,424
axiom.exe | 21,661,184
LICENSES.txt | 596,766
THIRD_PARTY_NOTICES.md | 20,445
RELEASE_NOTES.md | 1,841
USER_GUIDE_FA.md | 29,261
System.dll, wizard bitmap, nsDialogs, NSIS Tauri utilities and StartMenu | 91,010
Total | 317,619,931

The Evergreen offline installer accounts for 92.95% of uncompressed bytes. Its SHA-256 is `4fe15948ee6fc75d71cc12c45cb2ec22bc3e61c48ed524c0d2657aa36823e094`. This payload changed since the previous QA package. Runtime changes can change the installer digest even from identical sources. Offline setup on a client without WebView2 still requires verification. See [inspection](evidence/qa3-inspection.txt).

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
