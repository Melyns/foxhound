# PR Merge Log

Purpose: Track upstream PRs merged into this fork and any local conflict resolutions.
AI agents: read this file before modifying merged areas; revert via listed commits.

## Repository
- Fork: `Melyns/foxhound`
- Upstream: `readmet3xt-lab/foxhound`
- Working branch: `perf-pr-merge`
- Base commit (main): `7281175` (v0.8.2 launcher recommended settings)
- Build status after merges: `cargo build` OK

## Merged PRs (in apply order)
| Order | PR | Title | Commit | Notes |
|---:|---:|---|---|---|
| 1 | #109 | View memory guarded beside the submission's asking | `37baa2e` | ~4.8 ms/frame off submitting thread |
| 2 | #89 | Preludes recorded on a thread of their own | `02b8e32` | ~3.6 ms/frame off submitting thread |
| 3 | #93 | The asking thread runs at the highest priority | `c9a8ed6` | ~2.5-3.0 ms/frame; resolved conflict with #109 |
| 4 | #121 | perf(shader): barrier UAV fence elision, aligned 16-bit fast path, integer peepholes | `9f450bb` | adds `crates/victory-shader/src/emit/barrier_uav.rs` |
| 5 | #152 | Frame generation: no 14 fps lock; 100 ms pipeline wait; drop reasons/logs | `0aadc75` | 8 files |
| 6 | #107 | Scripts hold VRAM back for frame generation on 12 GB cards | `8692648` | sets VICTORY_VRAM_BUDGET_MB=9000 with -FrameGen |
| 7 | #182 | Scratch chunks: 512 MiB kept on 32 GB PC | `601e623` | relevant at <=32 GB RAM |
| 8 | #83 | Texture turns back off while they find nothing | `4a6380d` | backoff for unchanged textures |
| 9 | #116 | Read-back buffers of textures copied back kept for next copy | `30064b4` | small pool, max 64 |
| 10 | #108 | Release idle snapshot buffers and streamline write-range tracking | `d6969c2` | adds idle_pool.rs, write_ranges.rs, bench docs |

## Excluded
- PR #97 (reuse shader scan on DLSS/RT switch) intentionally NOT merged per user request.

## Local changes / conflict resolutions
- `crates/victory-gpu/src/watch.rs`: merged PR #93's `ask_thread_priority()` with PR #109's `guard_first()` in same region; both functions retained. Fixed missing closing brace for `guard_first()` before `ask_thread_priority()`. No logic changes beyond combining both functions.

## Revert guidance
- Revert single PR: `git revert <commit>` on branch `perf-pr-merge`.
- Revert all merges: `git checkout main` or `git reset --hard 7281175` (discard branch).
- Do not cherry-pick partial files; PRs touch multiple files.

## Verification
- `cargo build` succeeded after all 10 merges.
- `cargo check -p victory-gpu` succeeded after conflict resolution.
