# Own-decoder plan (future) — bypassing Media Foundation's hidden tax

Written 2026-12-21 after the MF audit + encoder A/B. Status: **planned, not
scheduled.** MF + Lighten stays the shipped path until a trigger below fires.
Numbers in this file are measured on this machine unless marked as cited;
a future session re-measures before building.

## Why this exists

After Lighten (screen-sized, 1 reference frame — `933c23a`), the remaining
decoder memory floor is MF tax, not codec buffers:

- Engine: 30 threads, ~23 belong to MF/COM work queues (`RTWorkQ.DLL`).
  Muivly counted ~80 on theirs; ours is lower because we run fewer pools.
- Each idle pool thread is a committed stack (~1 MB reserve, growing with
  use) that never shows in working set. This matches the long-standing
  "private commit plateau" in every tier bench: commit 133–149 MB at 1080p
  across all presets while WS moved.
- Codec buffers are NOT the remaining floor: H.264 vs HEVC Lighten copies
  measured identical private commit (182.8 vs 182.4 MB at 1440p, refs=1),
  because buffers = refs × frame size for both.

## Triggers to start (any one)

1. A wallpaper format MF cannot decode (e.g. AV1 on a user GPU without
   the AV1 Video Extension, VP9 profiles MF rejects) becomes common in
   the library.
2. Private commit becomes the binding constraint (e.g. a "laptop mode"
   target < 100 MB while playing) that Lighten cannot reach.
3. MF thread pools visibly grow with per-monitor wallpapers (today one
   shared reader per distinct source; verify this still holds).

## The swap (what "own decoder" means here)

Not writing a codec from scratch — embedding FFmpeg's demuxer+decoder
(`libavformat`/`libavcodec`) with D3D11VA hardware frames, behind the
existing producer/presenter seam (`vendor/litewall/media`).

- Crate: `ffmpeg-next` (ffmpeg-sys-next). Build risk is real: static
  linking on Windows/MSVC is the known pain point (rust-lang/cargo#13389,
  multiple SO threads). Dynamic-link the FFmpeg DLLs first; static only
  if measured worth it.
- License: build FFmpeg **without** `--enable-gpl`/`--enable-nonfree`
  (LGPL route) and dynamic-link, per ffmpeg.org/legal. x264 in Lighten
  is already GPL — but that is a user-side CLI invocation, not linked
  code. Linking changes the obligation; decide before vendoring.
- HW path: `av_hwframe_ctx` D3D11VA → `AVFrame` surfaces →
  `CopySubresourceRegion` into our existing D3D11 pipeline (the same
  zero-copy shape MF uses via `IMFDXGIBuffer` today). Software fallback
  for formats with no HW decoder.
- Codec coverage FFmpeg adds over MF: VP9 all profiles, AV1 software,
  MKV/WebM containers, exotic audio. Rotation/HDR metadata: parsed by
  us, not inherited from MF (budget for it).
- Threading we control: 1 decode thread + 1 demux thread per source.
  No work-queue pools. Expected thread count: ~10–12 total vs 30.
- Expected saving (estimate, NOT measured): MF pool stacks + decoded-
  frame queue ≈ 30–50 MB private commit at the same Lighten settings.
  Muivly kept MF and took the same saving via Lighten + queue control;
  treat 30 MB as the floor of the estimate, 50 MB as the ceiling.

## Sequencing if triggered

1. Spike (half day): `ffmpeg-next` + prebuilt static libs in a scratch
   clone; decode one MKV + one AV1 file to D3D11VA surfaces; measure
   thread count and private commit vs the MF path on the same file.
2. Seam: implement behind the current `media` producer interface so
   presenters/widgets/governor are untouched. MF stays as fallback.
3. A/B table (same protocol as the encoder bench): private/peak/WS,
   presents/late/dropped, thread count, per codec (H.264/HEVC/VP9/AV1).
4. Ship only if the win reproduces ≥30 MB on ≥2 codecs; else delete
   the branch and record the null here.

## MF tax: what to do NOW (no rewrite)

Already in place (verified 2026-12-21):
- `MF_LOW_LATENCY=1` on reader attributes (`session.rs:1491`).
- `MF_SOURCE_READER_ENABLE_VIDEO_PROCESSING=0` on the HW path
  (`session.rs:1482`) — no software YUV→RGB processing stage.
  Advanced video processing (XVP) is likewise unset; we do scaling/
  color in our own shaders.
- Demand-driven reads: `request_reads` issues one async `ReadSample`
  per source per pass, gated by the surface budget. No read-ahead
  queue of our making.
- One shared reader per distinct source feeds all outputs
  (`producer_count` = live domains).

Still open, in payoff order:

1. **Pool audit on switch — DONE 2026-12-21 (probe, PID 30212, 12
   switches, one long-lived engine).** Threads: 30 -> 33 -> 36 ->
   35 -> 35 -> 33 (round 1), 37 at round-2 end. Private oscillates
   302-520 MB by wallpaper (codec/ref differences), peak climbs
   383 -> 589 -> 655 MB across switches. Verdict: pool threads do
   NOT accumulate per switch (count wobbles 30-37, no staircase) —
   but the wobble itself is the finding: MF keeps a shared pool
   alive and re-shapes it per source, and the peak-commit climb is
   restart-transient pool overlap (old + new surfaces coexisting),
   the same churn measured before. Nothing to fix in the reader
   lifecycle; the tax is the shared pool's existence, which only
   the swap removes. Round-2 evidence in
   `scratch/poolprobe.json` (session artifact, not committed).
2. **Fine-grained threading MFT option**: Xbox/Windows MF exposes
   decoder thread controls for *software* decode
   (`MF_SOURCE_READER_DISABLE_DXVA` path) — irrelevant on the HW path;
   do not chase. HW decode thread pools are not configurable.
3. Nothing else. The remaining MF tax is fixed cost per reader;
   minimizing readers (already done) is the only lever left short of
   the swap above.

## Measured anchors (2026-12-21, GTX 1080, Smooth tier, 2560×1440, refs=1)

| Encode | Private | Peak | WS | GPU local | Decode |
|---|---|---|---|---|---|
| H.264 x264 (Lighten today) | 182.8 MB | 215.1 | 78.9 | 99.9 | HW |
| HEVC x265 | 182.4 MB | 182.5 | 79.1 | 126.8 | HW |
| VP9 libvpx | 197.3 MB | 197.3 | 75.9 | 56.8 | HW |
| AV1 SVT-AV1 | 166.7 MB | 167.0 | 128.5 | 38.6 | **SW** (GTX 1080 has no AV1 decode; 223 dropped) |

Original 4K (3840×2160, refs=1): 347.1 MB private / 227.9 MB GPU.
Lighten's 164 MB saving dwarfs any encoder swap; the own-decoder
saving (est. 30–50 MB) is second-order — hence "future", not "now".
