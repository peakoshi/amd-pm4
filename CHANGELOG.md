# Changelog

## 0.1.0 - 2026-11-24

First release.

- Zero-copy PM4 packet framing (`Packets`, `Packet`, `Header`) and typed gfx7 payload decoding (`Decoded`, `Opcode`) with explicit refusal of unmodeled operations.
- Checked command-stream emission (`CommandBuilder`, `FixedSink`, `CommandSink`) supporting fixed allocation-free buffers, growable `Vec<u32>` sinks, reservations, and patches.
- Resumable, bounded indirect-buffer walker (`Walker`, `MemoryReader`, `WalkLimits`, `IbPolicy`) with explicit caller control over predicates, `COND_EXEC` spans, VMIDs, and graphics/constant engines.
- Dense shadow register state (`StateTracker`) with separate known/dirty bitsets, hierarchical dirty summary iteration, `CLEAR_STATE` invalidation, and documented gfx7 register selectors.
- Typed gfx7 register descriptors, checked bit fields (`Field`, `Register`, `RegisterField`), and diagnostic metadata (`regs`, `register_info`).
