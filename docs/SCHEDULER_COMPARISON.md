# Scheduling comparison · QA3

## Result

Same-process comparisons in `src-tauri/tests/optimizer.rs` use the same persisted fixture and revision for both policies. Each policy gets one reference call and nine repeated timed calls with an equality assertion. The table shows the median of the three release-run medians, in milliseconds. The raw results include maxima and weekly ranking tuples in [qa3-benchmark.txt](evidence/qa3-benchmark.txt).

Fixture | Greedy result | Automatic result | Greedy ms | Automatic ms
---|---|---|---:|---:
Fragmented morning | 30 minutes | 70 minutes | 1.512 | 1.461
Academic week | 7 tasks, 210 minutes, 0 fixed submissions | 7 tasks, 210 minutes, 1 fixed submission on time | 8.114 | 20.421

The morning has 40 free minutes, a protected 20-minute gap and another 30 free minutes. First-fit places a high-priority 30-minute task first and strands the 40-minute item. The beam places the longer item first, then fills the second window. The small timing difference is within run variability.

The week has one 30-minute slot per day, a low-priority prerequisite, a dependent fixed paper due on day two and seven competing tasks. Immediate priority alone exhausts the window. Deadline propagation reserves the prerequisite on day one and the paper on day two. The additional median cost is 12.307 ms. Starting or completing the paper before the prerequisite actually finishes is rejected after acceptance. The extra computation has a measured cost even when total minutes are unchanged.

## Choice and bounds

1. Preserve the deterministic score-based first-fit policy as `strategy=greedy` and as the daily incumbent. Subtract occupied intervals, protected rest, elapsed time, reserves, caps, interruptions, logged work and commitments outside the edited dates. Reject blocked or expired fixed work. The candidate score is a preference within these constraints.
2. For up to 512 candidates and 16 free intervals with positive capacity, sort the candidates by fixed status, cutoff, due date, score and stable ties. Explore up to 24 candidates, retaining at most 24 states per step. Each state can skip or place at the start of each feasible interval. Bound placement attempts by 24 × 24 × 16 = 9,216 per call. Complete the tail with first-fit. Compare fixed count, due non-review count, total factor score rounded to ten-thousandths per item and minutes lexicographically. Preserve the incumbent on a tie. Return chronological blocks.
3. Evaluate at most three seven-day trajectories inside savepoints. Compare strict first-fit, conditional earlier-day reservations, and a variant promoting predecessors of near deadlines over up to six propagation passes. Maximize fixed tasks, on-time dated tasks, block count, then minutes. Preserve the earlier candidate on ties. The result exposes strategy, trials, conditional dependencies, rejected items and window conflicts. Acceptance recalculates and verifies the fingerprint.
4. Over 512 open non-inbox tasks, the week uses one rolling trajectory. Large individual days, zero capacity and excessive fragmentation use deterministic first-fit. This bounds the search, not the size of SQL results or total time on arbitrary hardware. Replacing days is explicit. An optional stretch item must have an estimate and no deadline or fixed flag. It uses spare capacity and is excluded from missed obligations. A split copies dependencies and preserves the total estimate. No task is automatically divided to make a score look better.

A minute-indexed dynamic program would need additional state for prerequisites, fragmented windows and deadlines. Exhaustive search would grow exponentially. A separate solver would add packaging and maintenance costs. A bounded frontier retains the incumbent and uses existing constraint checks. It can miss feasible arrangements, especially long chains or a useful choice beyond the search prefix. A rejected candidate is a conflict with the proposed arrangement, never proof of global infeasibility.

## Regression boundaries

`planner_invariants_over_generated_inputs` checks 320 deterministic generated cases including fallback. A failing ordering case was retained and repaired. `independent_reservations_and_release` covers overlapping independent day and week requests. `planned_continuation_never_duplicates_time_or_outlives_release` covers explicit continuation and a changed source day. `optional_work_and_retained_conflicts` covers spare work and revised availability. The larger release fixture is in PERFORMANCE_REPORT.md. No claim about all production schedules follows from these fixtures.

```sh
cargo test --release --locked --manifest-path src-tauri/Cargo.toml --test optimizer --test stress -- --nocapture --test-threads=1
cargo test --locked --manifest-path src-tauri/Cargo.toml --test qualification3 --test horizons
```

The four tests in commitments.rs recheck accepted work. A nine-task chain fills seven dates without claiming completion. Replacing a deadline, increasing a duration, adding a required concept, disabling a card or changing the local time zone invalidates the affected reservation. The retained day keeps its original record and provides no conditional unlock while in conflict. B35 verifies the conflict reason, ID and unchanged revision in the UI.

The optimizer and benchmark code in 69529e9 is unchanged from the measured f8106e4 build. The supplementary release test `midnight_offsets_dst_and_capacity_overrides` verifies elapsed-minute calculations with spring and fall transitions, intersecting protected intervals, a prior-local-date event and an interruption limit. It also checks that these proposals do not alter the workspace revision.
