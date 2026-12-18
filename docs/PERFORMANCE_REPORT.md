# QA4 measurements

Windows Server 2025 hosted run [50355173353](https://github.com/arian237mf-commits/axiom/actions/runs/50355173353). Empty profile. Same paint and process-tree definitions. Single samples cannot isolate causation. NFR-03 remains defective.

Metric | QA3 | QA4
---|---:|---:
Initial dashboard paint | 5970 ms | 6808 ms
60 s dashboard tree | 346.67 MiB | 346.16 MiB
60 s CPU, one logical processor | 0.182% | 0.078%
Chromium warm knowledge p95 | 252.6 ms | 173.9 ms
Chromium warm analytics p95 | 63.9 ms | 67 ms
Chromium warm dashboard p95 | 72.7 ms | 72.8 ms

At steady state the main process used 34.24 MiB and WebView2 used 311.92 MiB. Private and shareable totals were 73.44 and 272.71 MiB. Reinstall paint took 574 ms. Hosted knowledge response took 410 ms and dashboard response 53 ms. Analytics response was unconfirmed. The Linux release fixture measured dashboard p95 31.36 ms, annual report 47.97 ms, proposal 90.92 ms, backup 501 ms and restore with safety copy 1.47 s. Academic schedule median was 25.36 ms versus greedy 16.54 ms with one more fixed commitment in the planner result. See [service](evidence/qa4-rust.txt), [browser](evidence/qa4-ui-benchmark.txt) and [host](evidence/qa4-windows.txt) records. QA3 composition below is historical.

---

# QA3 performance and installer composition

**NFR-03 fails.** The targets remain cold launch within 3 seconds, warm interaction p95 within 200 ms, roughly under 1% of one CPU over 60 seconds at idle and ordinary dashboard working set within 200 MB including app-owned WebView2 processes. The packaged client has no Windows 10 or 11 pass.

## Hosted Windows measurements

QA2 used [run 50052977234](https://github.com/arian237mf-commits/axiom/actions/runs/50052977234) at 9b2d58a. The QA3 measurements come from [run 50289681814](https://github.com/arian237mf-commits/axiom/actions/runs/50289681814) at 69529e9d4463f13dddb995627a3bf8ee7827c0ce. The runner used Windows Server 2025 Datacenter and four Intel Xeon Platinum 8370C logical processors at 2.80 GHz. Different runner machines, runtime caches and loads limit direct comparisons. Each launch below is a single observation.

Observation | QA2 | QA3
---|---:|---:
First window and SQLite file present | 3,099 ms | 5,550 ms
First post-render dashboard title | unmeasured | 5,972 ms
Reinstalled window and file present | 110 ms | 112 ms
Reinstalled dashboard paint marker | unmeasured | 723 ms
First confirmed input response since launch | unmeasured | 6,625 ms
End of first idle tree sample | 347.82 MiB | 377.06 MiB
First idle CPU, one logical core | 0.234% | 0.104% over 60.04 s
Dashboard-only steady tree | unmeasured | 346.67 MiB
Dashboard-only CPU | unmeasured | 0.182% over 60.04 s

The first run included native UI Automation actions on the installed, empty profile. The main window title changes after two animation frames. A response requires a new route title following invocation. Launch to first response includes automation setup. This is an upper bound on the time to a responsive control on that host. The route measurements below are individual transitions. The dashboard-only run followed reinstall with no navigation. No populated native workload or repeated Windows p95 has been established.

Phase | Input to render (ms) | Main bytes | WebView2 bytes | Sum bytes | Private resident | Shareable resident
---|---:|---:|---:|---:|---:|---:
Analytics | 94 | 43,679,744 | 340,471,808 | 384,151,552 | 86,335,488 | 299,892,736
Knowledge | 394 | 43,925,504 | 351,449,088 | 395,374,592 | 93,278,208 | 302,096,384
Dashboard | 80 | 44,220,416 | 356,876,288 | 401,096,704 | 97,026,048 | 304,140,288
Idle after navigation | — | 44,158,976 | 351,219,712 | 395,378,688 | 90,132,480 | 305,246,208
Dashboard after reinstall | — | 36,085,760 | 326,569,984 | 362,655,744 | 81,072,128 | 281,583,616
Dashboard after 60 seconds | — | 35,905,536 | 327,602,176 | 363,507,712 | 77,697,024 | 285,810,688

WebView2 accounted for 90.1% of the steady dashboard sum. Private and shareable memory came from independently sampled counters. The sum may count shared physical pages multiple times. The 200 MB target still applies to the whole process tree. The earlier 49bf60b dashboard tree measured 371,281,920 bytes. See [previous evidence](evidence/qa3-49bf60b-windows.txt), [this package](evidence/qa3-windows.txt), [QA2](evidence/qa2-windows.txt) and [client procedure](WINDOWS_QA.md).

The [preceding build](evidence/qa3-f8106e4-windows.txt) at f8106e4 recorded 7,885 ms to the first dashboard marker, 8,667 ms to the first response and 346.39 MiB at dashboard idle. The spread across hosts does not establish a causal performance effect from a UI change.

## Production web bundle and Rust service

The initial JavaScript chunk fell from 881.79 to 551.71 kB, or 269.82 to 166.94 kB gzip. Lazy loading the knowledge and Markdown routes defers work. A Vite warning still flags a chunk larger than 500 kB. Disabling the optional companion now destroys its window. No WebView2 sandbox, antimalware or signing bypass is required. Neither optimization resolved the full Windows memory budget.

The following test served built assets on loopback in Chromium 156.0.8078.79 at 1366 × 768 with the release Rust harness, SQLite, 120 nodes, 119 edges and 80 tasks. It contains no activity history. The same procedure opened each view 21 times, recording the first separately. Time starts at programmatic navigation click and ends at a route-specific DOM marker followed by two animation frames. For knowledge the script waits for all 120 node elements. p95 is the nineteenth sorted warm sample of 20. This tests renderer and service latency, excluding human input, native window management and the packaged IPC transport.

View | QA2 first / warm p95 (ms) | QA3 first / warm p95 (ms)
---|---:|---:
Analytics | 128.7 / 66.6 | 253.1 / 63.9
Knowledge | 1498.8 / 617.5 | 1051.0 / 252.6
Dashboard | 77.8 / 72.8 | 65.3 / 72.7

The 120-node graph p95 improved by 364.9 ms, about 59% in this comparison. It still exceeds 200 ms. The earlier QA3 build at 49bf60b recorded 667.6 ms in a separate run. The layout cache retains one ordered topology and its positions. Graph content is read fresh. A full set of stored coordinates also avoids starting the worker. The alternative table mounts at most 15 data rows for a 500-node page. The dashboard and analytics p95 values rose by 0.8 and 2.0 ms. Both runs ended at the original revision without renderer exceptions or external HTTP(S) requests. They used separate temporary profiles and real application services. Build each checkout with the locked dependencies and use QA3's benchmark script for both. Pass the corresponding built dist and harness paths. See [QA2 samples](evidence/qa2-ui-benchmark.txt) and [QA3 samples](evidence/qa3-ui-benchmark.txt).

```sh
pnpm build
cargo build --locked --release --manifest-path src-tauri/Cargo.toml --features harness --bin harness
CHROMIUM=/usr/bin/chromium node scripts/ui-benchmark.mjs dist src-tauri/target/release/harness
```

## Release service comparison

The following three-trial timings are from f8106e4. The 69529e9 build has identical Rust application, migration and benchmark sources. The new run above remeasured web interaction separately. No result below is a native client claim.

Debian x64 cloud workspace, AMD EPYC 9V74 virtual CPU at sampling, two CPU quota and 8 GiB memory ceiling. Rust 1.100.1, Node 24.22.3 and pnpm 11.25.0. Three separate single-test-thread release trials per revision. The baseline is the audited source at 7b0e7b20940e683faf2a546ecea3a5ede330bfd2. The baseline program prints a literal “Rust debug fixture” even when cargo reports the optimized release profile. Both logs retain the actual build profile. Earlier QA2 samples may include competing workloads. The final QA3 timing sequence ran after compilation and the browser regression suite. The ranges show substantial variance. Comparisons describe these fixture runs only.

The synthetic volume comprises 10,000 tasks, 5,000 topics, 15,000 edges, 20,000 study records across 1,250 dates, 50,000 review items, 50,000 review logs, 1,000 projects, 10,000 experiments and 10,000 outcomes. See src-tauri/tests/stress.rs. The fixture checks a 500-node graph page, due count and restored record totals. The dashboard series has 40 requests per trial. Other entries are one observation per trial. Times in milliseconds include the service helper.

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
Installer | 305,570,227 | 305,491,045
Application executable | 21,205,504 | 21,663,232
Installed files under application directory | 21,923,686 | 22,395,233

The QA3 NSIS installer is 291.34 MiB. The application directory excludes the user profile and system runtime. NSIS uses a solid compressed stream. Assigning the whole packed stream to its first member would give a misleading per-file figure. The following uncompressed member counts are from the 7-Zip listing and hash-matched payloads. The last member's size uses the matched guide file.

Member | Uncompressed bytes
---|---:
MicrosoftEdgeWebView2RuntimeInstaller.exe | 295,219,424
axiom.exe | 21,663,232
LICENSES.txt | 596,766
THIRD_PARTY_NOTICES.md | 20,445
RELEASE_NOTES.md | 2,173
USER_GUIDE_FA.md | 31,541
System.dll, wizard bitmap, nsDialogs, NSIS Tauri utilities and StartMenu | 91,010
Total | 317,624,591

The Evergreen offline installer accounts for 92.95% of uncompressed bytes. Its SHA-256 is `4fe15948ee6fc75d71cc12c45cb2ec22bc3e61c48ed524c0d2657aa36823e094`. Runtime changes can change the installer digest even from identical sources. Offline setup on a client without WebView2 still requires verification. See [inspection](evidence/qa3-inspection.txt).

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
