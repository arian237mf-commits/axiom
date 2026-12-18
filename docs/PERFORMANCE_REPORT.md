# QA3 performance and installer composition

**NFR-03 fails.** The targets remain cold launch within 3 seconds, warm interaction p95 within 200 ms, roughly under 1% of one CPU over 60 seconds at idle and ordinary dashboard working set within 200 MB including app-owned WebView2 processes. The packaged client has no Windows 10 or 11 pass.

## Hosted Windows measurements

QA2 is [the earlier Windows run](https://github.com/arian237mf-commits/axiom/actions/runs/50052977234) at 9b2d58a. QA3 is [run 50172309224](https://github.com/arian237mf-commits/axiom/actions/runs/50172309224) at 49bf60b30303fadfc0bb7c56a1145a0cdb59de8c. Both ran on disposable Windows Server images. QA3 used Server 2025 Datacenter with four logical processors on an Intel Xeon Platinum 8370C. Hardware, runtime cache and machine load vary between hosted runners. The following are observations from different machines. They do not isolate a causal effect of changing the code.

Observation | QA2 | QA3
---|---:|---:
First window and SQLite file present | 3,099 ms | 7,737 ms
First post-render dashboard title | unmeasured | 8,027 ms
Reinstalled window and file present | 110 ms | 107 ms
Reinstalled dashboard paint marker | unmeasured | 722 ms
Successful foreground input response | unmeasured | unconfirmed
End of first idle tree sample | 347.82 MiB | 348.56 MiB
First idle CPU, one logical core | 0.234% | 0.208% over 60.04 s
Dashboard-only steady tree | unmeasured | 354.08 MiB
Dashboard-only CPU | unmeasured | 0.234% over 60.05 s

After reinstall and a quiet minute on the dashboard, the main process used 36,003,840 bytes and WebView2 children used 335,278,080 bytes. The summed tree was 371,281,920 bytes. Independent performance counters reported 80,494,592 private and 290,787,328 shareable resident bytes. Summing processes can count the same physical page more than once. The resident breakdown describes attribution. It cannot replace the original 200 MB tree target. WebView2 accounts for about 90% of the sum even without a graph open.

The readiness title is set after two animation frames. Sending input to switch to analytics and the Atlas did not yield a confirmed transition on this host. Returning to an already active dashboard was deliberately excluded. Actual time to first interactive response and native active graph and report RAM remain unmeasured. See [the target procedure](WINDOWS_QA.md) for client checks. Raw logs are [QA2](evidence/qa2-windows.txt), [earlier QA3 runs](evidence/qa3-preliminary-windows.txt) and [this package](evidence/qa3-windows.txt). Earlier QA3 samples include cold window and database times from different machines. Already active routes in those older runs do not establish interaction.

## Production web bundle and Rust service

The initial JavaScript chunk fell from 881.79 to 539.30 kB, or 269.82 to 163.50 kB gzip. Lazy loading the knowledge and Markdown routes defers work. A Vite warning still flags a chunk larger than 500 kB. Disabling the optional companion now destroys its window. No WebView2 sandbox, antimalware or signing bypass is required. Neither optimization resolved the full Windows memory budget.

The following test served built assets on loopback in Chromium 156.0.8078.79 at 1366 × 768 with the release Rust harness, SQLite, 120 nodes, 119 edges and 80 tasks. It contains no activity history. The same procedure opened each view 21 times, recording the first separately. Time starts at programmatic navigation click and ends at a route-specific DOM marker followed by two animation frames. For knowledge the script waits for all 120 node elements. p95 is the nineteenth sorted warm sample of 20. This tests renderer and service latency, excluding human input, native window management and the packaged IPC transport.

View | QA2 first / warm p95 (ms) | QA3 first / warm p95 (ms)
---|---:|---:
Analytics | 451.6 / 85.0 | 121.5 / 77.6
Knowledge | 1338.9 / 1191.8 | 1321.3 / 667.6
Dashboard | 121.3 / 93.2 | 66.7 / 83.3

The Atlas still exceeds 200 ms. Both runs ended at the original revision without renderer exceptions or external HTTP(S) requests. They used separate temporary profiles and real application services. Build each checkout with the locked dependencies and use QA3's benchmark script for both. Pass the corresponding built dist and harness paths. See [QA2 samples](evidence/qa2-ui-benchmark.txt) and [QA3 samples](evidence/qa3-ui-benchmark.txt).

```sh
pnpm build
cargo build --locked --release --manifest-path src-tauri/Cargo.toml --features harness --bin harness
CHROMIUM=/usr/bin/chromium node scripts/ui-benchmark.mjs dist src-tauri/target/release/harness
```

## Release service comparison

Debian x64 cloud workspace, AMD EPYC 9V74 virtual CPU at sampling, two CPU quota and 8 GiB memory ceiling. Rust 1.100.1, Node 24.22.3 and pnpm 11.25.0. Three separate single-test-thread release trials per revision. The baseline is the audited source at 7b0e7b20940e683faf2a546ecea3a5ede330bfd2. The baseline program prints a literal “Rust debug fixture” even when cargo reports the optimized release profile. Both logs retain the actual build profile. Some runs overlapped build or browser work. The ranges show substantial variance. Comparisons describe these fixture runs only.

Synthetic volume comprises 10,000 tasks, 5,000 topics, 15,000 edges, 20,000 study records across 1,250 dates, 50,000 review items, 50,000 review logs, 1,000 projects, 10,000 experiments and 10,000 outcomes. See src-tauri/tests/stress.rs. The fixture checks a 500-node graph page, due count and restored record totals. The dashboard series has 40 requests per trial. Other entries are one observation per trial. Times in milliseconds include the service helper.

Operation | QA2 median | QA3 median | QA3 range
---|---:|---:|---:
Database reopen | 1.532 | 1.308 | 1.294–2.079
Dashboard p50 | 19.044 | 25.421 | 25.400–29.836
Dashboard p95 | 32.801 | 41.958 | 36.154–173.005
Knowledge view data | 72.399 | 140.817 | 140.202–209.163
Search | 15.492 | 29.709 | 15.164–253.671
Annual report | 38.138 | 57.632 | 40.479–124.523
Day proposal | 152.318 | 104.446 | 80.852–123.222
Verified backup | 518.415 | 602.832 | 535.133–1076.458
Restore including safety copy | 1319.050 | 2316.965 | 2045.791–3573.850
Integrity check | 293.937 | 348.617 | 348.458–684.344

Median large proposals were faster. The additional knowledge projection, report, backup and restore work had higher medians in these runs. The service timing and client interaction measurements have different end points. See [scheduler comparison](SCHEDULER_COMPARISON.md), [baseline](evidence/qa2-release-baseline.txt) and [candidate](evidence/qa3-benchmark.txt) for results and commands. The earlier QA3 trial recorded before the Windows retry change is superseded here by runs against the packaged application revision.

## MSVC installer

Size | QA2 bytes | QA3 bytes
---|---:|---:
Installer | 305,570,227 | 305,661,208
Application executable | 21,205,504 | 21,593,600
Installed files under application directory | 21,923,686 | 22,318,377

The QA3 NSIS installer is 291.50 MiB. It contains a solid compressed stream. 7-Zip reports the stream size against the first member so that number cannot be attributed to an individual file. The following are uncompressed member sizes verified by listing and the extracted files. Installed file totals exclude the separate system runtime and user profile.

Member | Uncompressed bytes
---|---:
MicrosoftEdgeWebView2RuntimeInstaller.exe | 295,406,344
axiom.exe | 21,593,600
LICENSES.txt | 596,766
THIRD_PARTY_NOTICES.md | 20,445
RELEASE_NOTES.md | 1,673
USER_GUIDE_FA.md | 24,817
System.dll, wizard bitmap, nsDialogs, NSIS Tauri utilities and StartMenu | 91,010
Total | 317,734,655

The Evergreen offline installer accounts for 92.97% of uncompressed payload. Its SHA-256 is `00e9d4b9a1fc262393234092f4aa5ec565479caed2801d2df01634a7429674eb`. Dropping it would break runtime-absent disconnected setup. The application ships no slim or network-bootstrap alternative. See [inspection](evidence/qa3-inspection.txt) for payload verification.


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
