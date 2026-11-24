//! Synthetic throughput benchmarks for PM4 framing, decoding, state tracking, and IB walking.
#![forbid(unsafe_code)]

use amd_pm4::builder::{BuildError, CommandBuilder, CommandSink};
use amd_pm4::packet::{Decoded, Packets};
use amd_pm4::registers::RegisterSpace;
use amd_pm4::state::StateTracker;
use amd_pm4::walk::{IbRead, MemoryReader, WalkLimits, WalkStep, Walker};
use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use std::hint::black_box;
use std::time::Duration;

const PACKETS: u32 = 8192;

fn register_stream(values: u32) -> Vec<u32> {
    let mut words = Vec::new();
    for packet in 0..PACKETS {
        words.push(0xc000_6900 | (values << 16));
        words.push((packet * values) % (0x400 - values));
        for value in 0..values {
            words.push(packet.wrapping_mul(67).wrapping_add(value));
        }
    }
    words
}

fn streams(criterion: &mut Criterion) {
    let words = register_stream(64);
    assert_eq!(Packets::new(&words).count(), PACKETS as usize);
    assert!(Packets::new(&words).all(|packet| packet.is_ok_and(|packet| packet.decode().is_ok())));

    let mut framing = criterion.benchmark_group("framing");
    framing.throughput(Throughput::Elements(u64::from(PACKETS)));
    framing.bench_function("64_register_packets_per_second", |bench| {
        bench.iter(|| {
            let mut sum = 0;
            for packet in Packets::new(black_box(&words)).flatten() {
                sum += black_box(packet.payload().len());
            }
            black_box(sum)
        });
    });
    framing.finish();

    let mut decoding = criterion.benchmark_group("decode");
    decoding.throughput(Throughput::Elements(u64::from(PACKETS)));
    decoding.bench_function("64_register_packets_per_second", |bench| {
        bench.iter(|| {
            let mut sum = 0;
            for packet in Packets::new(black_box(&words)).flatten() {
                if let Ok(Decoded::Registers(write)) = packet.decode() {
                    sum += black_box(write.values.len());
                }
            }
            black_box(sum)
        });
    });
    decoding.finish();

    let mut tracking = criterion.benchmark_group("track");
    for count in [1, 64] {
        let stream = register_stream(count);
        let mut tracker = StateTracker::new();
        assert!(
            Packets::new(&stream)
                .all(|packet| packet.is_ok_and(|packet| tracker.apply(packet).is_ok()))
        );
        tracking.throughput(Throughput::Elements(u64::from(PACKETS) * u64::from(count)));
        tracking.bench_function(format!("{count}_register_writes_per_second"), |bench| {
            bench.iter(|| {
                for packet in Packets::new(black_box(&stream)).flatten() {
                    let _ = black_box(tracker.apply(packet));
                }
                black_box(&tracker);
            });
        });
    }
    tracking.finish();

    register_reads(criterion);
    snapshot_reads(criterion);
    mixed(criterion);
}

fn snapshot_reads(criterion: &mut Criterion) {
    let mut tracker = StateTracker::new();
    for space in RegisterSpace::ALL {
        for offset in [0, 3, 63, 64, 250, 400] {
            assert!(
                tracker
                    .write(space, offset, &[u32::from(offset) + 1])
                    .is_ok()
            );
        }
    }
    tracker.clear_dirty();
    let mut group = criterion.benchmark_group("snapshot_reads");
    group.throughput(Throughput::Elements(1));
    group.bench_function("scalar_full_scan", |bench| {
        bench.iter(|| {
            let tracker = black_box(&tracker);
            let mut sum = 0_u32;
            for space in RegisterSpace::ALL {
                for raw_offset in 0..space.len() {
                    if let Ok(offset) = u16::try_from(raw_offset) {
                        sum = sum.wrapping_add(tracker.read(space, offset).unwrap_or_default());
                    }
                }
            }
            black_box(sum)
        });
    });
    group.bench_function("known_bitmap", |bench| {
        bench.iter(|| {
            let tracker = black_box(&tracker);
            let mut sum = 0_u32;
            for space in RegisterSpace::ALL {
                for change in tracker.known_in(space) {
                    sum = sum.wrapping_add(change.value);
                }
            }
            black_box(sum)
        });
    });
    group.finish();
}

fn register_reads(criterion: &mut Criterion) {
    let mut group = criterion.benchmark_group("register_reads");
    group.throughput(Throughput::Elements(16));
    for (name, populated) in [("known", 16_u16), ("partly_unknown", 8)] {
        let mut tracker = StateTracker::new();
        for index in 0..populated {
            assert!(
                tracker
                    .write(RegisterSpace::Shader, 80 + index, &[u32::from(index) + 1])
                    .is_ok()
            );
        }
        group.bench_function(format!("shader_stage_16_{name}"), |bench| {
            bench.iter(|| {
                let tracker = black_box(&tracker);
                let base = black_box(80_u16);
                let mut values = [0; 16];
                for (index, slot) in values.iter_mut().enumerate() {
                    let index = u16::try_from(index).unwrap_or_default();
                    *slot = tracker
                        .read(RegisterSpace::Shader, base + index)
                        .unwrap_or_default();
                }
                black_box(values)
            });
        });
        group.bench_function(format!("shader_stage_16_batch_{name}"), |bench| {
            bench.iter(|| {
                let tracker = black_box(&tracker);
                black_box(tracker.read_shader_user_data(black_box(80)))
            });
        });
    }
    group.finish();
}

const DRAWS: u32 = 4096;
const DWORDS_PER_DRAW: usize = 27;

fn build_draw<S: CommandSink>(
    builder: &mut CommandBuilder<S>,
    value: u32,
) -> Result<(), BuildError> {
    builder.set_registers(RegisterSpace::Context, 0x200, &[value])?;
    builder.set_registers(RegisterSpace::Context, 0x2d8, &[value])?;
    builder.set_registers(RegisterSpace::Shader, 8, &[value, value ^ 0x55])?;
    builder.set_registers(RegisterSpace::Context, 0x318, &[value, value ^ 0xaa])?;
    builder.set_registers(RegisterSpace::Context, 0x80, &[value, value + 1, value + 2])?;
    builder.set_registers(
        RegisterSpace::Uconfig,
        0x200,
        &[value, value + 3, value + 4],
    )?;
    builder.draw_index_auto(3, 2)?;
    Ok(())
}

#[derive(Debug, thiserror::Error)]
#[error("unmapped benchmark IB")]
struct MissingBuffer;

#[derive(Debug)]
struct BenchMemory<'a> {
    words: &'a [u32],
}

impl MemoryReader for BenchMemory<'_> {
    type Error = MissingBuffer;
    fn read_ib(&self, request: IbRead) -> Result<&[u32], Self::Error> {
        if request.address == 0x1000
            && request.vmid == 0
            && usize::try_from(request.dwords).ok() == Some(self.words.len())
        {
            Ok(self.words)
        } else {
            Err(MissingBuffer)
        }
    }
}

fn mixed(criterion: &mut Criterion) {
    let mut builder =
        CommandBuilder::with_sink(Vec::with_capacity(DRAWS as usize * DWORDS_PER_DRAW));
    for draw in 0..DRAWS {
        assert!(build_draw(&mut builder, draw).is_ok());
    }
    let words = builder.into_sink();
    assert_eq!(words.len(), DRAWS as usize * DWORDS_PER_DRAW);
    let mut group = criterion.benchmark_group("mixed_6_small_writes_and_draw");
    group.throughput(Throughput::Elements(words.len() as u64));
    let mut state = StateTracker::new();
    group.bench_function("apply_stream_dwords", |bench| {
        bench.iter(|| {
            for packet in Packets::new(black_box(&words)).flatten() {
                let _ = black_box(state.apply(packet));
            }
            black_box(&state);
        });
    });
    group.bench_function("apply_consume_dirty_clear_per_draw_dwords", |bench| {
        bench.iter(|| {
            for packet in Packets::new(black_box(&words)).flatten() {
                if let Ok(event) = state.apply(packet) {
                    if matches!(event.command, Decoded::Draw(_)) {
                        for change in state.dirty() {
                            black_box(change);
                        }
                        state.clear_dirty();
                    }
                    black_box(event);
                }
            }
        });
    });
    let mut storage = vec![0; words.len()];
    group.bench_function("typed_builder_fixed_sink_dwords", |bench| {
        bench.iter(|| {
            let size = {
                let mut builder = CommandBuilder::new(black_box(&mut storage));
                for draw in 0..DRAWS {
                    let _ = black_box(build_draw(&mut builder, draw));
                }
                builder.words().len()
            };
            black_box(&storage[..size]);
        });
    });
    let memory = BenchMemory { words: &words };
    let dwords = u32::try_from(words.len()).unwrap_or_default();
    assert!(dwords != 0);
    let root = [0xc002_3f00, 0x1000, 0, dwords];
    assert!(valid_walk_fixture(&root, &memory));
    group.bench_function("ib_walk_apply_consume_dirty_per_draw_dwords", |bench| {
        bench.iter(|| {
            if let Ok(mut walker) = Walker::new(black_box(&root), &memory, WalkLimits::default()) {
                while let Ok(WalkStep::Packet(packet)) = walker.next_step() {
                    if let Ok(event) = state.apply(packet.packet) {
                        if matches!(event.command, Decoded::Draw(_)) {
                            for change in state.dirty() {
                                black_box(change);
                            }
                            state.clear_dirty();
                        }
                        black_box(event);
                    }
                }
            }
        });
    });
    group.finish();
}

fn valid_walk_fixture(root: &[u32], memory: &BenchMemory<'_>) -> bool {
    let Ok(mut walker) = Walker::new(root, memory, WalkLimits::default()) else {
        return false;
    };
    let mut draws = 0;
    let mut state = StateTracker::new();
    loop {
        match walker.next_step() {
            Ok(WalkStep::Packet(packet)) => {
                let Ok(event) = state.apply(packet.packet) else {
                    return false;
                };
                if matches!(event.command, Decoded::Draw(_)) {
                    draws += 1;
                }
            }
            Ok(WalkStep::Complete) => return draws == DRAWS,
            Ok(WalkStep::AwaitingDecision(_)) | Err(_) => return false,
        }
    }
}

criterion_group! {
    name = benches;
    config = Criterion::default().sample_size(20).warm_up_time(Duration::from_secs(1)).measurement_time(Duration::from_secs(3));
    targets = streams
}
criterion_main!(benches);
