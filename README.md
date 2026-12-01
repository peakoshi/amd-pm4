# amd-pm4

[![crates.io](https://img.shields.io/crates/v/amd-pm4.svg)](https://crates.io/crates/amd-pm4)
[![docs.rs](https://img.shields.io/docsrs/amd-pm4)](https://docs.rs/amd-pm4)
[![CI](https://github.com/peakoshi/amd-pm4/actions/workflows/ci.yml/badge.svg)](https://github.com/peakoshi/amd-pm4/actions/workflows/ci.yml)

Safe AMD gfx7 (Sea Islands) PM4 command-stream framing, decoding, building, indirect-buffer walking, and register shadow state in pure Rust.

- Safe `no_std` Rust with `alloc` and a single runtime dependency (`thiserror`).
- Zero-copy packet framing (`Packets`, `Packet`) preserving raw headers and payloads, plus typed gfx7 payload decoding (`Decoded`, `Opcode`) that keeps unfamiliar opcodes intact and refuses known unmodeled operations explicitly.
- Checked command-stream emission (`CommandBuilder`, `FixedSink`, `CommandSink`) with atomic appends, zeroed reservations, and patches.
- Resumable indirect-buffer walker (`Walker`, `MemoryReader`, `WalkLimits`, `IbPolicy`) with active-cycle and address-range checks, depth, packet, and IB-dword budgets, explicit predicate/`COND_EXEC` decisions, VMID filtering, and graphics/constant engine separation.
- Dense shadow register state (`StateTracker`) covering config, shader, context, and uconfig windows with separate known and dirty bitsets, hierarchical dirty iteration, and zero allocation during packet processing.
- Typed gfx7 register descriptors and checked bit fields (`regs`, `Register`, `RegisterField`, `Field`) alongside diagnostic lookup (`register_info`).

## Usage

```toml
[dependencies]
amd-pm4 = "0.1"
```

```rust
use amd_pm4::builder::CommandBuilder;
use amd_pm4::packet::{Decoded, Draw, Packets};
use amd_pm4::regs::context::{DB_DEPTH_CONTROL, db_depth_control};
use amd_pm4::state::StateTracker;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let depth = db_depth_control::ZFUNC.insert(DB_DEPTH_CONTROL.value(0), 5)?;
    let depth = db_depth_control::Z_ENABLE.insert(depth, 1)?;

    let mut storage = [0_u32; 16];
    let mut builder = CommandBuilder::new(&mut storage);
    builder.set_registers(
        DB_DEPTH_CONTROL.space(),
        DB_DEPTH_CONTROL.offset(),
        &[depth.raw()],
    )?;
    builder.draw_index_auto(3, 2)?;

    let mut state = StateTracker::new();
    let mut draws = 0_u32;
    for packet in Packets::new(builder.words()) {
        let event = state.apply(packet?)?;
        if matches!(event.command, Decoded::Draw(Draw::Auto { .. })) {
            let raw = state
                .read(DB_DEPTH_CONTROL.space(), DB_DEPTH_CONTROL.offset())
                .ok_or("depth control not programmed")?;
            let view = DB_DEPTH_CONTROL.value(raw);
            assert_eq!(view.field(db_depth_control::ZFUNC), 5);
            assert_eq!(view.field(db_depth_control::Z_ENABLE), 1);
            assert_eq!(state.dirty().count(), 1);
            state.clear_dirty();
            draws += 1;
        }
    }
    assert_eq!(draws, 1);
    Ok(())
}
```

## Units and scope

- Packet offsets and register addresses use **dwords**; GPU memory addresses use **bytes**.
- Parsing, walking, and state tracking have no side effects: waits, memory writes, draws, fences, predicates, and `CLEAR_STATE` defaults belong to the caller.
- Register descriptors under `regs` and `register_info` are generated from `data/gfx7.txt`, covering the gfx7 config (`0x2000..0x2c00`), shader (`0x2c00..0x3000`), context (`0xa000..0xc000`), and uconfig (`0xc000..0x10000`) windows. Unlisted registers remain readable and writable as raw dwords through `StateTracker`.

## Testing and benchmarks

```sh
cargo test
cargo bench --bench streams
```

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.
