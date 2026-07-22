# ttab — TUI ASCII Guitar Tab Editor

A terminal-based, vim-modal tablature editor with full MIDI support, planned GP5/TuxGuitar import, and a native save format. Written in Rust.

**Status: early Phase 1. No terminal UI, no MIDI, no file I/O exist yet.** What's here is the core music data model only. This README describes what's actually implemented, not the target design — see the project spec for the full plan.

## What's implemented (Phase 1 — data model)

- `Pitch`, `TimeSig` — basic music-theory primitives
- `Note`, `NoteEffects` (bend curves, slides, hammer-ons/pull-offs, harmonics, palm mute, etc.)
- `Beat`, `BeatEffects`, `Duration`, `Tuplet`, including `Beat::ticks()` for converting notation duration to MIDI ticks (handles dotted notes and tuplets)
- `Measure` (time signature/tempo overrides, repeat markers, alternate endings)
- `Track`, `TrackKind` (fretted instruments with tuning/capo, or percussion with polyphony lanes)
- `Song`, enforcing the invariant that every track has the same measure count via `insert_measure`/`remove_measure`/`add_track`

All model types derive `Serialize`/`Deserialize` in preparation for the native file format, but **no serialization code has been written yet** — there is no save/load functionality.

## What's explicitly not implemented yet

- Terminal rendering of any kind (no `ratatui` integration)
- Score layout / system-break algorithm
- Cursor navigation, modal editing, vim motions
- Native file format read/write
- GP5 / TuxGuitar import
- MIDI playback or export
- The `:` command line

These are all planned in later phases — see the project spec document for the full architecture and phase breakdown.

## Building

```
cargo build
```

## Testing

```
cargo test
```

## Project layout

```
src/
  main.rs
  model/
    mod.rs
    pitch.rs      — Pitch
    time_sig.rs   — TimeSig
    note.rs       — Note, NoteEffects, BendCurve, BendPoint, SlideKind, HarmonicKind
    beat.rs       — Beat, BeatEffects, StrokeDirection, Duration, Tuplet, Beat::ticks
    measure.rs    — Measure
    track.rs      — Track, TrackKind
    song.rs       — Song, MAX_TRACKS
```

Module dependency flow is strictly downward: `pitch`/`time_sig`/`note` have no internal dependencies, `beat` depends on `note`, `measure` depends on `beat` and `time_sig`, `track` depends on `measure` and `pitch`, `song` depends on `track` and `time_sig`. This mirrors the intended crate-wide rule that `model` never depends on anything else in the crate.

## Design principles

These are architectural commitments carried through the whole project, not just the model layer:

1. Model is the source of truth — it knows nothing about terminals, ticks, or MIDI bytes.
2. Rendering, layout, and playback are all projections of the model, computed fresh rather than mutated in place.
3. Every model mutation goes through an explicit, invertible command (undo/redo support, not yet implemented).
4. Import is lossy by design — musical intent is preserved over file fidelity; unsupported data produces a warning, not a failure.

