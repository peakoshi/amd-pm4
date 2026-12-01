//! Checked PM4 emission into fixed storage or a caller-provided concrete sink.
//!
//! Fixed sinks and wire planning allocate nothing. A guest-memory adapter can
//! implement [`CommandSink`] through checked writes instead of borrowing guest memory.

use alloc::collections::TryReserveError;
use alloc::vec::Vec;

use crate::packet::{
    AcquireMem, ConstantEngine, CopyData, CounterEngine, Decoded, Dispatch, DmaData, Draw,
    EventWrite, Fence, FenceKind, IndirectBuffer, Opcode, RegisterWrites, ReleaseMem, SurfaceSync,
    WaitRegMem, WriteData,
};
use crate::registers::RegisterSpace;

/// Largest ordinary body represented by PM4's fourteen-bit count.
pub const MAX_PAYLOAD_DWORDS: usize = 0x4000;

/// Canonical Type-3 header controls (bits 1:0), independent of payload interpretation.
///
/// Reserved Type-3 header bits 7:2 are always emitted as zero.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PacketFlags {
    /// Evaluate the current GPU predicate before executing this packet.
    pub predicate: bool,
    /// Select compute shader packet mode.
    pub compute: bool,
}

/// Checked emission failure; failed appends and patches preserve words and length.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum BuildError {
    /// An ordinary body must contain 1..=16384 dwords.
    #[error("invalid PM4 payload length: {0}")]
    PayloadLength(usize),
    /// A register, memory or constant-RAM write omits its required data tail.
    #[error("PM4 write requires at least one data dword")]
    EmptyValues,
    /// Fixed storage cannot hold the complete append.
    #[error("command storage needs {needed} dwords; {available} available")]
    Capacity {
        /// Number of dwords to append.
        needed: usize,
        /// Unused capacity.
        available: usize,
    },
    /// A type-two pad exceeds thirty bits.
    #[error("type-2 padding exceeds 30 bits")]
    Padding,
    /// Consecutive register writes leave the selected register window.
    #[error("register write range is outside its space")]
    RegisterRange,
    /// An ordinary NOP header would become the header-only sentinel.
    #[error("NOP length collides with the single-dword NOP pad header")]
    NopPadCollision,
    /// Dword-length or patch arithmetic overflows usize.
    #[error("command dword arithmetic overflow")]
    SizeOverflow,
    /// Growable storage could not reserve the complete append.
    #[error("could not allocate command storage")]
    Allocation,
    /// A patch extends outside emitted/reserved words.
    #[error("patch at {offset} with {count} dwords leaves emitted length {emitted}")]
    PatchRange {
        /// Starting dword offset.
        offset: usize,
        /// Replacement length.
        count: usize,
        /// Current emitted/reserved length.
        emitted: usize,
    },
    /// Redundant typed fields disagree with retained wire controls.
    #[error("inconsistent PM4 fields: {0}")]
    InconsistentFields(&'static str),
}

#[cold]
fn bad_length(length: usize) -> BuildError {
    BuildError::PayloadLength(length)
}
#[cold]
fn overflow() -> BuildError {
    BuildError::SizeOverflow
}
#[cold]
fn inconsistent(field: &'static str) -> BuildError {
    BuildError::InconsistentFields(field)
}
#[cold]
fn allocation(_: TryReserveError) -> BuildError {
    BuildError::Allocation
}

fn body_count(length: usize) -> Result<u32, BuildError> {
    if !(1..=MAX_PAYLOAD_DWORDS).contains(&length) {
        return Err(bad_length(length));
    }
    u32::try_from(length - 1).map_err(|_| bad_length(length))
}
fn append_size(prefix: &[u32], tail: &[u32]) -> Result<usize, BuildError> {
    prefix
        .len()
        .checked_add(tail.len())
        .and_then(|n| n.checked_add(1))
        .ok_or_else(overflow)
}
fn patch_end(offset: usize, count: usize, emitted: usize) -> Result<usize, BuildError> {
    let end = offset.checked_add(count).ok_or_else(overflow)?;
    if end > emitted {
        return Err(BuildError::PatchRange {
            offset,
            count,
            emitted,
        });
    }
    Ok(end)
}

/// Encode a type-zero header with an absolute dword register address.
#[must_use = "use the checked header or handle its error"]
pub fn type0_header(base: u16, payload_dwords: usize) -> Result<u32, BuildError> {
    Ok((body_count(payload_dwords)? << 16) | u32::from(base))
}

/// Encode a type-three header, rejecting the accidental header-only NOP collision.
#[must_use = "use the checked header or handle its error"]
pub fn type3_header(
    opcode: u8,
    flags: PacketFlags,
    payload_dwords: usize,
) -> Result<u32, BuildError> {
    let header = 0xc000_0000
        | (body_count(payload_dwords)? << 16)
        | (u32::from(opcode) << 8)
        | u32::from(flags.predicate)
        | (u32::from(flags.compute) << 1);
    if header == 0xffff_1000 {
        return Err(BuildError::NopPadCollision);
    }
    Ok(header)
}

/// Concrete destination for atomic appends, zeroed reservations and patches.
///
/// Validate complete ranges before mutation. Every error must preserve length
/// and contents. Reservations initialize words to zero; successful append returns
/// the old length. A guest adapter enforces these rules through checked memory APIs.
pub trait CommandSink {
    /// Number of emitted/reserved dwords.
    #[must_use]
    fn len(&self) -> usize;
    /// Whether the sink has no emitted/reserved words.
    #[must_use]
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
    /// Atomically append a header, prefix and borrowed tail in that order.
    fn emit(&mut self, header: u32, prefix: &[u32], tail: &[u32]) -> Result<usize, BuildError>;
    /// Atomically append zeroed placeholders, returning their start offset.
    fn reserve_dwords(&mut self, count: usize) -> Result<usize, BuildError>;
    /// Atomically replace an already emitted/reserved range.
    fn patch_dwords(&mut self, offset: usize, values: &[u32]) -> Result<(), BuildError>;
}

/// Allocation-free destination backed by fixed caller-owned storage.
#[derive(Debug)]
pub struct FixedSink<'a> {
    storage: &'a mut [u32],
    used: usize,
}
impl<'a> FixedSink<'a> {
    /// Begin with no emitted words.
    #[must_use]
    pub fn new(storage: &'a mut [u32]) -> Self {
        Self { storage, used: 0 }
    }
    /// Borrow the emitted/reserved words.
    #[must_use]
    pub fn words(&self) -> &[u32] {
        &self.storage[..self.used]
    }
    /// Consume the sink, retaining the storage lifetime.
    #[must_use]
    pub fn finish(self) -> &'a [u32] {
        &self.storage[..self.used]
    }
    /// Remaining fixed capacity in dwords.
    #[must_use]
    pub fn remaining(&self) -> usize {
        self.storage.len() - self.used
    }
    fn reserve_range(&mut self, count: usize) -> Result<usize, BuildError> {
        let end = self.used.checked_add(count).ok_or_else(overflow)?;
        if end > self.storage.len() {
            return Err(BuildError::Capacity {
                needed: count,
                available: self.remaining(),
            });
        }
        let start = self.used;
        self.used = end;
        Ok(start)
    }
}
impl CommandSink for FixedSink<'_> {
    fn len(&self) -> usize {
        self.used
    }
    fn emit(&mut self, header: u32, prefix: &[u32], tail: &[u32]) -> Result<usize, BuildError> {
        let size = append_size(prefix, tail)?;
        let start = self.reserve_range(size)?;
        let destination = &mut self.storage[start..self.used];
        destination[0] = header;
        let middle = 1 + prefix.len();
        destination[1..middle].copy_from_slice(prefix);
        destination[middle..].copy_from_slice(tail);
        Ok(start)
    }
    fn reserve_dwords(&mut self, count: usize) -> Result<usize, BuildError> {
        let start = self.reserve_range(count)?;
        self.storage[start..self.used].fill(0);
        Ok(start)
    }
    fn patch_dwords(&mut self, offset: usize, values: &[u32]) -> Result<(), BuildError> {
        let end = patch_end(offset, values.len(), self.used)?;
        self.storage[offset..end].copy_from_slice(values);
        Ok(())
    }
}
impl CommandSink for Vec<u32> {
    fn len(&self) -> usize {
        self.as_slice().len()
    }
    fn emit(&mut self, header: u32, prefix: &[u32], tail: &[u32]) -> Result<usize, BuildError> {
        let size = append_size(prefix, tail)?;
        let start = self.len();
        let _ = start.checked_add(size).ok_or_else(overflow)?;
        self.try_reserve(size).map_err(allocation)?;
        self.push(header);
        self.extend_from_slice(prefix);
        self.extend_from_slice(tail);
        Ok(start)
    }
    fn reserve_dwords(&mut self, count: usize) -> Result<usize, BuildError> {
        let start = self.len();
        let end = start.checked_add(count).ok_or_else(overflow)?;
        self.try_reserve(count).map_err(allocation)?;
        self.resize(end, 0);
        Ok(start)
    }
    fn patch_dwords(&mut self, offset: usize, values: &[u32]) -> Result<(), BuildError> {
        let end = patch_end(offset, values.len(), self.len())?;
        self[offset..end].copy_from_slice(values);
        Ok(())
    }
}
#[derive(Debug)]
struct Wire<'a> {
    header: u32,
    prefix: [u32; 10],
    prefix_len: usize,
    tail: &'a [u32],
}
impl<'a> Wire<'a> {
    fn parts(header: u32, prefix: &[u32], tail: &'a [u32]) -> Result<Self, BuildError> {
        let mut words = [0; 10];
        words
            .get_mut(..prefix.len())
            .ok_or_else(|| inconsistent("wire prefix"))?
            .copy_from_slice(prefix);
        Ok(Self {
            header,
            prefix: words,
            prefix_len: prefix.len(),
            tail,
        })
    }
    fn packet(
        opcode: Opcode,
        flags: PacketFlags,
        prefix: &[u32],
        tail: &'a [u32],
    ) -> Result<Self, BuildError> {
        let length = prefix.len().checked_add(tail.len()).ok_or_else(overflow)?;
        Self::parts(type3_header(opcode.value(), flags, length)?, prefix, tail)
    }
    fn prefix(&self) -> &[u32] {
        &self.prefix[..self.prefix_len]
    }
}
const fn split(value: u64) -> (u32, u32) {
    let bytes = value.to_le_bytes();
    (
        u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]),
        u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]),
    )
}
const fn low_u16(value: u32) -> u16 {
    let bytes = value.to_le_bytes();
    u16::from_le_bytes([bytes[0], bytes[1]])
}
const fn register_opcode(space: RegisterSpace) -> Opcode {
    match space {
        RegisterSpace::Config => Opcode::SetConfigReg,
        RegisterSpace::Context => Opcode::SetContextReg,
        RegisterSpace::Shader => Opcode::SetShReg,
        RegisterSpace::Uconfig => Opcode::SetUconfigReg,
    }
}

#[allow(clippy::too_many_lines)]
fn draw_wire(draw: Draw, flags: PacketFlags) -> Result<Wire<'static>, BuildError> {
    match draw {
        Draw::Auto {
            index_count,
            initiator,
        } => Wire::packet(Opcode::DrawIndexAuto, flags, &[index_count, initiator], &[]),
        Draw::Indexed {
            max_size,
            base_low,
            base_high,
            index_count,
            initiator,
        } => Wire::packet(
            Opcode::DrawIndex2,
            flags,
            &[max_size, base_low, base_high, index_count, initiator],
            &[],
        ),
        Draw::IndexedOffset {
            max_size,
            index_offset,
            index_count,
            initiator,
        } => Wire::packet(
            Opcode::DrawIndexOffset2,
            flags,
            &[max_size, index_offset, index_count, initiator],
            &[],
        ),
        Draw::Indirect {
            indexed,
            data_offset,
            base_vertex_register,
            start_instance_register,
            initiator,
        } => Wire::packet(
            if indexed {
                Opcode::DrawIndexIndirect
            } else {
                Opcode::DrawIndirect
            },
            flags,
            &[
                data_offset,
                base_vertex_register,
                start_instance_register,
                initiator,
            ],
            &[],
        ),
        Draw::IndirectMulti {
            indexed,
            data_offset,
            base_vertex_register,
            start_instance_register,
            draw_index_control,
            draw_count,
            count_address,
            stride,
            initiator,
        } => {
            let (low, high) = split(count_address);
            Wire::packet(
                if indexed {
                    Opcode::DrawIndexIndirectMulti
                } else {
                    Opcode::DrawIndirectMulti
                },
                flags,
                &[
                    data_offset,
                    base_vertex_register,
                    start_instance_register,
                    draw_index_control,
                    draw_count,
                    low,
                    high,
                    stride,
                    initiator,
                ],
                &[],
            )
        }
        Draw::IndirectMultiLegacy {
            indexed,
            data_offset,
            base_vertex_register,
            start_instance_register,
            draw_count,
            stride,
            initiator,
        } => Wire::packet(
            if indexed {
                Opcode::DrawIndexIndirectMulti
            } else {
                Opcode::DrawIndirectMulti
            },
            flags,
            &[
                data_offset,
                base_vertex_register,
                start_instance_register,
                draw_count,
                stride,
                initiator,
            ],
            &[],
        ),
        Draw::MultiAuto {
            primitive_count,
            initiator,
            control,
        } => Wire::packet(
            Opcode::DrawIndexMultiAuto,
            flags,
            &[primitive_count, initiator, control],
            &[],
        ),
    }
}
fn fence_wire(fence: Fence, flags: PacketFlags) -> Result<Wire<'static>, BuildError> {
    let (low, high) = split(fence.address);
    let (data_low, data_high) = split(fence.data);
    if high != fence.address_control & 0xffff {
        return Err(inconsistent("fence address/control"));
    }
    match fence.kind {
        FenceKind::EndOfPipe => Wire::packet(
            Opcode::EventWriteEop,
            flags,
            &[
                fence.event_control,
                low,
                fence.address_control,
                data_low,
                data_high,
            ],
            &[],
        ),
        FenceKind::EndOfShader => {
            if data_high != 0 {
                return Err(inconsistent("EOS data width"));
            }
            Wire::packet(
                Opcode::EventWriteEos,
                flags,
                &[fence.event_control, low, fence.address_control, data_low],
                &[],
            )
        }
    }
}
fn constant_wire(command: ConstantEngine<'_>, flags: PacketFlags) -> Result<Wire<'_>, BuildError> {
    match command {
        ConstantEngine::Write { offset, values } => {
            if values.is_empty() {
                return Err(BuildError::EmptyValues);
            }
            Wire::packet(Opcode::WriteConstRam, flags, &[offset], values)
        }
        ConstantEngine::Dump {
            offset,
            dwords,
            address,
        } => {
            let (low, high) = split(address);
            Wire::packet(
                Opcode::DumpConstRam,
                flags,
                &[offset, dwords, low, high],
                &[],
            )
        }
        ConstantEngine::Load {
            address,
            dwords,
            offset,
        } => {
            let (low, high) = split(address);
            Wire::packet(
                Opcode::LoadConstRam,
                flags,
                &[low, high, dwords, offset],
                &[],
            )
        }
        ConstantEngine::Increment { engine, control } => Wire::packet(
            match engine {
                CounterEngine::Constant => Opcode::IncrementCeCounter,
                CounterEngine::Draw => Opcode::IncrementDeCounter,
            },
            flags,
            &[control],
            &[],
        ),
        ConstantEngine::Wait { control } => {
            Wire::packet(Opcode::WaitOnCeCounter, flags, &[control], &[])
        }
        ConstantEngine::WaitOnDrawDifference { difference } => {
            Wire::packet(Opcode::WaitOnDeCounterDiff, flags, &[difference], &[])
        }
    }
}
// Keep the inverse dispatch together for comparison with the decoder's wire layouts.
#[allow(clippy::too_many_lines)]
fn plan(command: Decoded<'_>, flags: PacketFlags) -> Result<Wire<'_>, BuildError> {
    match command {
        Decoded::Type0 { base, values } => {
            if flags != PacketFlags::default() {
                return Err(inconsistent("type-0 flags"));
            }
            Wire::parts(type0_header(base, values.len())?, &[], values)
        }
        Decoded::Type2 => {
            if flags != PacketFlags::default() {
                return Err(inconsistent("type-2 flags"));
            }
            Wire::parts(0x8000_0000, &[], &[])
        }
        Decoded::Registers(write) => {
            if write.offset != low_u16(write.control)
                || u32::from(write.index) != write.control >> 28
            {
                return Err(inconsistent("register offset/index/control"));
            }
            if write.values.is_empty() {
                return Err(BuildError::EmptyValues);
            }
            Wire::packet(
                register_opcode(write.space),
                flags,
                &[write.control],
                write.values,
            )
        }
        Decoded::Draw(draw) => draw_wire(draw, flags),
        Decoded::Dispatch(Dispatch::Direct { x, y, z, initiator }) => {
            Wire::packet(Opcode::DispatchDirect, flags, &[x, y, z, initiator], &[])
        }
        Decoded::Dispatch(Dispatch::Indirect {
            data_offset,
            initiator,
        }) => Wire::packet(
            Opcode::DispatchIndirect,
            flags,
            &[data_offset, initiator],
            &[],
        ),
        Decoded::IndexType(value) => Wire::packet(Opcode::IndexType, flags, &[value], &[]),
        Decoded::IndexBase { low, high } => {
            Wire::packet(Opcode::IndexBase, flags, &[low, high], &[])
        }
        Decoded::IndexBufferSize(value) => {
            Wire::packet(Opcode::IndexBufferSize, flags, &[value], &[])
        }
        Decoded::NumInstances(value) => Wire::packet(Opcode::NumInstances, flags, &[value], &[]),
        Decoded::IndirectBuffer(ib) => {
            let address = (u64::from(ib.base_high & 0xffff) << 32) | u64::from(ib.base_low & !3);
            if ib.address != address
                || ib.dwords != ib.control & 0x000f_ffff
                || ib.chain != (ib.control & (1 << 20) != 0)
            {
                return Err(inconsistent("IB address/size/chain/control"));
            }
            Wire::packet(
                if ib.constant_engine {
                    Opcode::IndirectBufferConst
                } else {
                    Opcode::IndirectBuffer
                },
                flags,
                &[ib.base_low, ib.base_high, ib.control],
                &[],
            )
        }
        Decoded::Event(event) => match event.address {
            Some(address) => {
                let (low, high) = split(address);
                Wire::packet(Opcode::EventWrite, flags, &[event.control, low, high], &[])
            }
            None => Wire::packet(Opcode::EventWrite, flags, &[event.control], &[]),
        },
        Decoded::Fence(fence) => fence_wire(fence, flags),
        Decoded::ReleaseMem(release) => {
            let (low, high) = split(release.address);
            let (data_low, data_high) = split(release.data);
            Wire::packet(
                Opcode::ReleaseMem,
                flags,
                &[
                    release.event_control,
                    release.selection_control,
                    low,
                    high,
                    data_low,
                    data_high,
                ],
                &[],
            )
        }
        Decoded::Wait(wait) => Wire::packet(
            Opcode::WaitRegMem,
            flags,
            &[
                wait.control,
                wait.address_low,
                wait.address_high,
                wait.reference,
                wait.mask,
                wait.poll_interval,
            ],
            &[],
        ),
        Decoded::WriteData(write) => {
            if write.values.is_empty() {
                return Err(BuildError::EmptyValues);
            }
            Wire::packet(
                Opcode::WriteData,
                flags,
                &[write.control, write.destination_low, write.destination_high],
                write.values,
            )
        }
        Decoded::Dma(dma) => {
            let (source_low, source_high) = split(dma.source);
            let (destination_low, destination_high) = split(dma.destination);
            Wire::packet(
                Opcode::DmaData,
                flags,
                &[
                    dma.control,
                    source_low,
                    source_high,
                    destination_low,
                    destination_high,
                    dma.command,
                ],
                &[],
            )
        }
        Decoded::Copy(copy) => {
            let (source_low, source_high) = split(copy.source);
            let (destination_low, destination_high) = split(copy.destination);
            Wire::packet(
                Opcode::CopyData,
                flags,
                &[
                    copy.control,
                    source_low,
                    source_high,
                    destination_low,
                    destination_high,
                ],
                &[],
            )
        }
        Decoded::SurfaceSync(sync) => Wire::packet(
            Opcode::SurfaceSync,
            flags,
            &[
                sync.control,
                sync.size_blocks,
                sync.base_blocks,
                sync.poll_interval,
            ],
            &[],
        ),
        Decoded::AcquireMem(acquire) => Wire::packet(
            Opcode::AcquireMem,
            flags,
            &[
                acquire.control,
                acquire.size_low,
                acquire.size_high,
                acquire.base_low,
                acquire.base_high,
                acquire.poll_interval,
            ],
            &[],
        ),
        Decoded::ContextControl { load, shadow } => {
            Wire::packet(Opcode::ContextControl, flags, &[load, shadow], &[])
        }
        Decoded::ClearState(control) => Wire::packet(Opcode::ClearState, flags, &[control], &[]),
        Decoded::PfpSyncMe(control) => Wire::packet(Opcode::PfpSyncMe, flags, &[control], &[]),
        Decoded::PreambleControl(control) => {
            Wire::packet(Opcode::PreambleControl, flags, &[control], &[])
        }
        Decoded::SwitchBuffer(control) => {
            Wire::packet(Opcode::SwitchBuffer, flags, &[control], &[])
        }
        Decoded::Predication {
            address_low,
            control,
        } => Wire::packet(Opcode::SetPredication, flags, &[address_low, control], &[]),
        Decoded::CondExec {
            address_low,
            address_high,
            control,
            exec_count,
        } => Wire::packet(
            Opcode::CondExec,
            flags,
            &[address_low, address_high, control, exec_count],
            &[],
        ),
        Decoded::ConstantEngine(command) => constant_wire(command, flags),
        Decoded::SetBase { index, address } => {
            let (low, high) = split(address);
            Wire::packet(Opcode::SetBase, flags, &[index, low, high], &[])
        }
        Decoded::AtomicGds(atomic) => Wire::packet(
            Opcode::AtomicGds,
            flags,
            &[
                atomic.control,
                atomic.atom_control,
                atomic.base,
                atomic.size,
                atomic.offsets,
                atomic.destination,
                atomic.source[0],
                atomic.source[1],
                atomic.source[2],
                atomic.source[3],
            ],
            &[],
        ),
        Decoded::Nop([]) => {
            if flags != PacketFlags::default() {
                return Err(inconsistent("NOP_PAD flags"));
            }
            Wire::parts(0xffff_1000, &[], &[])
        }
        Decoded::Nop(values) => Wire::packet(Opcode::Nop, flags, &[], values),
        Decoded::Unknown { opcode, payload } => {
            if Opcode::from_raw(opcode).is_some() {
                return Err(inconsistent("known opcode in Unknown view"));
            }
            Wire::parts(type3_header(opcode, flags, payload.len())?, &[], payload)
        }
    }
}

/// Encode one typed command into scratch storage and return its dword count.
///
/// All covered layouts preserve raw payload controls and validate redundant fields.
/// Reserved header bits are canonicalized to zero (Type-2 pad bits 29:0 and
/// Type-3 header bits 7:2); callers requiring bit-exact passthrough of
/// non-canonical headers should copy [`crate::packet::Packet::raw_header`] and
/// [`crate::packet::Packet::payload`] directly. Likewise, a 16,384-dword `NOP`
/// cannot be encoded with [`PacketFlags::default`] because its canonical header
/// collides with the header-only `0xffff_1000` pad sentinel.
/// [`Decoded::Unknown`] emits its raw opcode verbatim, including unmodeled
/// opcodes (`0x34`, `0x39`, `0x59`) that [`crate::packet::Packet::decode`]
/// refuses with [`crate::packet::DecodeError::UnsupportedOperation`].
/// Failure leaves storage unchanged. Execution legality belongs to the consumer.
#[must_use = "use the packet length or handle its error"]
pub fn encode(
    command: &Decoded<'_>,
    flags: PacketFlags,
    storage: &mut [u32],
) -> Result<usize, BuildError> {
    let wire = plan(*command, flags)?;
    let mut sink = FixedSink::new(storage);
    sink.emit(wire.header, wire.prefix(), wire.tail)?;
    Ok(sink.len())
}

/// Packet builder monomorphized for a concrete fixed, growable or guest-memory sink.
#[derive(Debug)]
pub struct CommandBuilder<S: CommandSink> {
    sink: S,
}
impl<'a> CommandBuilder<FixedSink<'a>> {
    /// Start an allocation-free stream in caller-owned storage.
    #[must_use]
    pub fn new(storage: &'a mut [u32]) -> Self {
        Self::with_sink(FixedSink::new(storage))
    }
    /// Borrow emitted/reserved dwords.
    #[must_use]
    pub fn words(&self) -> &[u32] {
        self.sink.words()
    }
    /// Consume the builder, retaining the backing storage lifetime.
    #[must_use]
    pub fn finish(self) -> &'a [u32] {
        self.sink.finish()
    }
    /// Remaining dword capacity.
    #[must_use]
    pub fn remaining(&self) -> usize {
        self.sink.remaining()
    }
}
impl CommandBuilder<Vec<u32>> {
    /// Borrow the growable sink's emitted/reserved dwords.
    #[must_use]
    pub fn words(&self) -> &[u32] {
        &self.sink
    }
}
impl<S: CommandSink> CommandBuilder<S> {
    /// Build over a concrete sink without allocation or dynamic dispatch.
    #[must_use]
    pub const fn with_sink(sink: S) -> Self {
        Self { sink }
    }
    /// Consume the builder and return its sink.
    #[must_use]
    pub fn into_sink(self) -> S {
        self.sink
    }
    /// Current emitted/reserved length.
    #[must_use]
    pub fn len(&self) -> usize {
        self.sink.len()
    }
    /// Whether the sink is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.sink.is_empty()
    }
    /// Reserve zero-initialized placeholders for later checked patching.
    pub fn reserve_dwords(&mut self, count: usize) -> Result<usize, BuildError> {
        self.sink.reserve_dwords(count)
    }
    /// Patch only previously emitted/reserved words.
    pub fn patch_dwords(&mut self, offset: usize, values: &[u32]) -> Result<(), BuildError> {
        self.sink.patch_dwords(offset, values)
    }
    /// Patch one previously emitted/reserved word.
    pub fn patch_dword(&mut self, offset: usize, value: u32) -> Result<(), BuildError> {
        self.patch_dwords(offset, &[value])
    }
    /// Atomically append any covered typed command, returning its header offset.
    pub fn emit(&mut self, command: Decoded<'_>, flags: PacketFlags) -> Result<usize, BuildError> {
        let wire = plan(command, flags)?;
        self.sink.emit(wire.header, wire.prefix(), wire.tail)
    }
    /// Append raw type-zero writes with checked framing.
    pub fn push_type0(&mut self, base: u16, payload: &[u32]) -> Result<usize, BuildError> {
        self.sink
            .emit(type0_header(base, payload.len())?, &[], payload)
    }
    /// Append type-two padding retaining its ignored thirty bits.
    pub fn push_type2(&mut self, padding: u32) -> Result<usize, BuildError> {
        if padding > 0x3fff_ffff {
            return Err(BuildError::Padding);
        }
        self.sink.emit(0x8000_0000 | padding, &[], &[])
    }
    /// Append the exact header-only gfx7 NOP sentinel.
    pub fn push_nop_pad(&mut self) -> Result<usize, BuildError> {
        self.sink.emit(0xffff_1000, &[], &[])
    }
    /// Append a raw type-three payload with checked framing only.
    pub fn push_type3(
        &mut self,
        opcode: u8,
        flags: PacketFlags,
        payload: &[u32],
    ) -> Result<usize, BuildError> {
        self.sink
            .emit(type3_header(opcode, flags, payload.len())?, &[], payload)
    }
    /// Emit consecutive register writes with selector zero.
    pub fn set_registers(
        &mut self,
        space: RegisterSpace,
        offset: u16,
        values: &[u32],
    ) -> Result<usize, BuildError> {
        self.set_registers_indexed(space, offset, 0, values)
    }
    /// Emit checked-window writes retaining an explicit selector nibble.
    ///
    /// Selector support is evaluated separately by the tracker or executor.
    pub fn set_registers_indexed(
        &mut self,
        space: RegisterSpace,
        offset: u16,
        index: u8,
        values: &[u32],
    ) -> Result<usize, BuildError> {
        if index > 15 {
            return Err(inconsistent("register selector exceeds four bits"));
        }
        if values.is_empty() {
            return Err(BuildError::EmptyValues);
        }
        if usize::from(offset)
            .checked_add(values.len())
            .is_none_or(|end| end > space.len())
        {
            return Err(BuildError::RegisterRange);
        }
        self.emit(
            Decoded::Registers(RegisterWrites {
                space,
                offset,
                index,
                control: u32::from(offset) | (u32::from(index) << 28),
                values,
            }),
            PacketFlags::default(),
        )
    }
    /// Emit explicit dispatch dimensions with the compute header bit.
    pub fn dispatch_direct(
        &mut self,
        groups: [u32; 3],
        initiator: u32,
    ) -> Result<usize, BuildError> {
        self.emit(
            Decoded::Dispatch(Dispatch::Direct {
                x: groups[0],
                y: groups[1],
                z: groups[2],
                initiator,
            }),
            PacketFlags {
                predicate: false,
                compute: true,
            },
        )
    }
    /// Emit generated-index drawing.
    pub fn draw_index_auto(&mut self, count: u32, initiator: u32) -> Result<usize, BuildError> {
        self.draw(Draw::Auto {
            index_count: count,
            initiator,
        })
    }
    /// Emit bounded indexed drawing from an explicit address pair.
    pub fn draw_index2(
        &mut self,
        max_size: u32,
        address: u64,
        count: u32,
        initiator: u32,
    ) -> Result<usize, BuildError> {
        let (base_low, base_high) = split(address);
        self.draw(Draw::Indexed {
            max_size,
            base_low,
            base_high,
            index_count: count,
            initiator,
        })
    }
    /// Emit bounded indexed drawing using the previously selected base.
    pub fn draw_index_offset2(
        &mut self,
        max_size: u32,
        index_offset: u32,
        count: u32,
        initiator: u32,
    ) -> Result<usize, BuildError> {
        self.draw(Draw::IndexedOffset {
            max_size,
            index_offset,
            index_count: count,
            initiator,
        })
    }
    /// Emit any covered draw view with default graphics flags.
    pub fn draw(&mut self, draw: Draw) -> Result<usize, BuildError> {
        self.emit(Decoded::Draw(draw), PacketFlags::default())
    }
    /// Emit an IB retaining checked redundant fields and raw controls.
    pub fn indirect_buffer(&mut self, ib: IndirectBuffer) -> Result<usize, BuildError> {
        self.emit(Decoded::IndirectBuffer(ib), PacketFlags::default())
    }
    /// Emit an event, with or without a destination pair.
    pub fn event_write(&mut self, event: EventWrite) -> Result<usize, BuildError> {
        self.emit(Decoded::Event(event), PacketFlags::default())
    }
    /// Emit an end-of-pipe fence whose supplied kind agrees.
    pub fn event_write_eop(&mut self, fence: Fence) -> Result<usize, BuildError> {
        if fence.kind != FenceKind::EndOfPipe {
            return Err(inconsistent("EOP helper fence kind"));
        }
        self.emit(Decoded::Fence(fence), PacketFlags::default())
    }
    /// Emit an end-of-shader fence whose supplied kind and data width agree.
    pub fn event_write_eos(&mut self, fence: Fence) -> Result<usize, BuildError> {
        if fence.kind != FenceKind::EndOfShader {
            return Err(inconsistent("EOS helper fence kind"));
        }
        self.emit(Decoded::Fence(fence), PacketFlags::default())
    }
    /// Emit a register/memory comparison wait.
    pub fn wait_reg_mem(&mut self, wait: WaitRegMem) -> Result<usize, BuildError> {
        self.emit(Decoded::Wait(wait), PacketFlags::default())
    }
    /// Emit borrowed words to a control-selected destination.
    pub fn write_data(&mut self, write: WriteData<'_>) -> Result<usize, BuildError> {
        self.emit(Decoded::WriteData(write), PacketFlags::default())
    }
    /// Emit CP DMA retaining source/destination modes.
    pub fn dma_data(&mut self, dma: DmaData) -> Result<usize, BuildError> {
        self.emit(Decoded::Dma(dma), PacketFlags::default())
    }
    /// Emit selected-endpoint copying.
    pub fn copy_data(&mut self, copy: CopyData) -> Result<usize, BuildError> {
        self.emit(Decoded::Copy(copy), PacketFlags::default())
    }
    /// Emit compute-ring release with the compute header bit.
    pub fn release_mem(&mut self, release: ReleaseMem) -> Result<usize, BuildError> {
        self.emit(
            Decoded::ReleaseMem(release),
            PacketFlags {
                predicate: false,
                compute: true,
            },
        )
    }
    /// Emit coherency acquisition in raw hardware units.
    pub fn acquire_mem(&mut self, acquire: AcquireMem) -> Result<usize, BuildError> {
        self.emit(Decoded::AcquireMem(acquire), PacketFlags::default())
    }
    /// Emit legacy surface synchronization.
    pub fn surface_sync(&mut self, sync: SurfaceSync) -> Result<usize, BuildError> {
        self.emit(Decoded::SurfaceSync(sync), PacketFlags::default())
    }
    /// Emit register-shadow load/store controls.
    pub fn context_control(&mut self, load: u32, shadow: u32) -> Result<usize, BuildError> {
        self.emit(
            Decoded::ContextControl { load, shadow },
            PacketFlags::default(),
        )
    }
    /// Emit an uninterpreted clear-state control word.
    pub fn clear_state(&mut self, control: u32) -> Result<usize, BuildError> {
        self.emit(Decoded::ClearState(control), PacketFlags::default())
    }
    /// Emit index width and byte-swap control.
    pub fn index_type(&mut self, control: u32) -> Result<usize, BuildError> {
        self.emit(Decoded::IndexType(control), PacketFlags::default())
    }
    /// Emit an original index-buffer address pair.
    pub fn index_base(&mut self, address: u64) -> Result<usize, BuildError> {
        let (low, high) = split(address);
        self.emit(Decoded::IndexBase { low, high }, PacketFlags::default())
    }
    /// Emit index-buffer size in indices.
    pub fn index_buffer_size(&mut self, count: u32) -> Result<usize, BuildError> {
        self.emit(Decoded::IndexBufferSize(count), PacketFlags::default())
    }
    /// Emit the instance count.
    pub fn num_instances(&mut self, count: u32) -> Result<usize, BuildError> {
        self.emit(Decoded::NumInstances(count), PacketFlags::default())
    }
    /// Emit a payload NOP, or a header-only pad when empty.
    pub fn nop(&mut self, values: &[u32]) -> Result<usize, BuildError> {
        self.emit(Decoded::Nop(values), PacketFlags::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::packet::{Packets, valid_test_payload_len};
    use proptest::prelude::*;

    fn first(words: &[u32]) -> Result<crate::packet::Packet<'_>, Box<dyn std::error::Error>> {
        Ok(Packets::new(words).next().ok_or("missing packet")??)
    }

    #[test]
    fn known_headers_and_transactional_capacity() {
        assert_eq!(type0_header(0xa000, 2), Ok(0x0001_a000));
        assert_eq!(
            type3_header(Opcode::SetContextReg.value(), PacketFlags::default(), 2),
            Ok(0xc001_6900)
        );
        assert_eq!(
            type3_header(
                Opcode::DispatchDirect.value(),
                PacketFlags {
                    predicate: true,
                    compute: true
                },
                4
            ),
            Ok(0xc003_1503)
        );
        let mut storage = [0xfeed_face; 2];
        let mut builder = CommandBuilder::new(&mut storage);
        assert!(
            builder
                .push_type3(Opcode::Nop.value(), PacketFlags::default(), &[1, 2])
                .is_err()
        );
        assert_eq!(
            builder.set_registers(RegisterSpace::Shader, 0, &[]),
            Err(BuildError::EmptyValues)
        );
        assert_eq!(
            builder.set_registers(RegisterSpace::Shader, 0x3ff, &[1, 2]),
            Err(BuildError::RegisterRange)
        );
        assert!(builder.is_empty());
        assert_eq!(builder.remaining(), 2);
        assert_eq!(storage, [0xfeed_face; 2]);
    }

    #[test]
    fn length_boundaries_and_nop_collision() -> Result<(), BuildError> {
        assert!(type0_header(0, 0).is_err());
        assert_eq!(type0_header(0, 0x4000), Ok(0x3fff_0000));
        assert!(type0_header(0, usize::MAX).is_err());
        assert_eq!(
            type3_header(Opcode::Nop.value(), PacketFlags::default(), 0x4000),
            Err(BuildError::NopPadCollision)
        );
        let mut storage = vec![0; MAX_PAYLOAD_DWORDS + 1];
        let mut builder = CommandBuilder::new(&mut storage);
        let values = vec![123; MAX_PAYLOAD_DWORDS];
        assert_eq!(builder.push_type0(0, &values)?, 0);
        assert_eq!(builder.remaining(), 0);
        Ok(())
    }

    #[test]
    fn fixed_reservation_and_patch_failures_are_atomic() -> Result<(), BuildError> {
        let mut storage = [0xfeed_face; 8];
        let mut builder = CommandBuilder::new(&mut storage);
        assert_eq!(builder.reserve_dwords(3)?, 0);
        assert_eq!(builder.words(), &[0, 0, 0]);
        builder.patch_dword(1, 42)?;
        builder.patch_dwords(2, &[99])?;
        assert!(matches!(
            builder.patch_dwords(2, &[5, 6]),
            Err(BuildError::PatchRange { .. })
        ));
        assert_eq!(
            builder.patch_dwords(usize::MAX, &[1]),
            Err(BuildError::SizeOverflow)
        );
        assert_eq!(
            builder.reserve_dwords(usize::MAX),
            Err(BuildError::SizeOverflow)
        );
        assert!(matches!(
            builder.reserve_dwords(6),
            Err(BuildError::Capacity { .. })
        ));
        assert_eq!(builder.words(), &[0, 42, 99]);
        assert_eq!(builder.len(), 3);
        assert_eq!(builder.finish(), &[0, 42, 99]);
        assert_eq!(&storage[3..], &[0xfeed_face; 5]);
        Ok(())
    }

    #[test]
    fn growing_sink_uses_existing_capacity_and_reports_impossible_reservations()
    -> Result<(), BuildError> {
        let mut builder = CommandBuilder::with_sink(Vec::with_capacity(8));
        let pointer = builder.words().as_ptr();
        builder.draw_index_auto(3, 2)?;
        assert_eq!(builder.reserve_dwords(2)?, 3);
        builder.patch_dwords(3, &[8, 9])?;
        assert_eq!(builder.words().as_ptr(), pointer);
        assert_eq!(
            builder.reserve_dwords(usize::MAX),
            Err(BuildError::SizeOverflow)
        );
        assert_eq!(builder.words(), &[0xc001_2d00, 3, 2, 8, 9]);
        let words = builder.into_sink();
        assert_eq!(words.len(), 5);
        let mut empty = Vec::<u32>::new();
        assert_eq!(
            CommandSink::reserve_dwords(&mut empty, usize::MAX),
            Err(BuildError::Allocation)
        );
        assert_eq!(empty.len(), 0);
        Ok(())
    }

    #[test]
    fn concrete_adapter_can_emit_without_staging_whole_packets() -> Result<(), BuildError> {
        #[derive(Debug)]
        struct Adapter<'a> {
            sink: FixedSink<'a>,
            emits: usize,
        }
        impl CommandSink for Adapter<'_> {
            fn len(&self) -> usize {
                self.sink.len()
            }
            fn emit(
                &mut self,
                header: u32,
                prefix: &[u32],
                tail: &[u32],
            ) -> Result<usize, BuildError> {
                let offset = self.sink.emit(header, prefix, tail)?;
                self.emits += 1;
                Ok(offset)
            }
            fn reserve_dwords(&mut self, count: usize) -> Result<usize, BuildError> {
                self.sink.reserve_dwords(count)
            }
            fn patch_dwords(&mut self, offset: usize, values: &[u32]) -> Result<(), BuildError> {
                self.sink.patch_dwords(offset, values)
            }
        }
        let mut storage = [0; 6];
        let mut builder = CommandBuilder::with_sink(Adapter {
            sink: FixedSink::new(&mut storage),
            emits: 0,
        });
        builder.set_registers_indexed(RegisterSpace::Uconfig, 0x242, 1, &[4])?;
        builder.draw_index_auto(3, 2)?;
        assert!(builder.draw_index_auto(4, 2).is_err());
        let adapter = builder.into_sink();
        assert_eq!(adapter.emits, 2);
        assert_eq!(
            adapter.sink.words(),
            &[0xc001_7900, 0x1000_0242, 4, 0xc001_2d00, 3, 2]
        );
        Ok(())
    }

    #[test]
    fn type_zero_two_unknown_and_nop_variants_round_trip() -> Result<(), Box<dyn std::error::Error>>
    {
        let mut storage = [0; 32];
        let mut builder = CommandBuilder::new(&mut storage);
        builder.push_type0(0xa000, &[9, 10])?;
        builder.push_type2(0x123)?;
        builder.push_nop_pad()?;
        builder.nop(&[0x8000_0000, 123])?;
        builder.emit(
            Decoded::Unknown {
                opcode: 0xff,
                payload: &[3, 4],
            },
            PacketFlags::default(),
        )?;
        let commands = Packets::new(builder.words())
            .map(|packet| Ok(packet?.decode()?))
            .collect::<Result<Vec<_>, Box<dyn std::error::Error>>>()?;
        assert_eq!(commands.len(), 5);
        for command in commands {
            let mut encoded = [0xfeed_face; 8];
            let length = encode(&command, PacketFlags::default(), &mut encoded)?;
            assert_eq!(first(&encoded[..length])?.decode()?, command);
        }
        assert_eq!(builder.push_type2(0x4000_0000), Err(BuildError::Padding));
        Ok(())
    }

    // This test calls every convenience helper; opcode/layout properties below
    // independently compare their common typed emission path with the decoder.
    #[test]
    #[allow(clippy::too_many_lines)]
    fn convenience_helpers_emit_expected_opcodes() -> Result<(), Box<dyn std::error::Error>> {
        let mut storage = [0; 256];
        let mut builder = CommandBuilder::new(&mut storage);
        builder.set_registers(RegisterSpace::Shader, 8, &[7])?;
        builder.set_registers_indexed(RegisterSpace::Context, 0x2aa, 1, &[0x100])?;
        builder.dispatch_direct([2, 3, 4], 1)?;
        builder.draw_index_auto(3, 2)?;
        builder.draw_index2(100, 0x1234_0000, 12, 0)?;
        builder.draw_index_offset2(100, 3, 12, 0)?;
        builder.indirect_buffer(IndirectBuffer {
            address: 0x1000,
            dwords: 3,
            chain: false,
            constant_engine: false,
            control: 3,
            base_low: 0x1000,
            base_high: 0,
        })?;
        builder.event_write(EventWrite {
            control: 4,
            address: None,
        })?;
        builder.event_write(EventWrite {
            control: 5,
            address: Some(0xabcd_1000),
        })?;
        builder.event_write_eop(Fence {
            kind: FenceKind::EndOfPipe,
            event_control: 1,
            address_control: 0x4000_0001,
            address: 0x0001_1000_0000,
            data: 0x1234_5678_9abc_def0,
        })?;
        builder.event_write_eos(Fence {
            kind: FenceKind::EndOfShader,
            event_control: 2,
            address_control: 0x4000_0000,
            address: 0x1000,
            data: 42,
        })?;
        builder.wait_reg_mem(WaitRegMem {
            control: 3,
            address_low: 0x1000,
            address_high: 0,
            reference: 99,
            mask: u32::MAX,
            poll_interval: 1,
        })?;
        builder.write_data(WriteData {
            control: 0,
            destination_low: 0x2000,
            destination_high: 0,
            values: &[1, 2],
        })?;
        builder.dma_data(DmaData {
            control: 0,
            source: 0x1000,
            destination: 0x2000,
            command: 64,
        })?;
        builder.copy_data(CopyData {
            control: 0,
            source: 0x1000,
            destination: 0x2000,
        })?;
        builder.release_mem(ReleaseMem {
            event_control: 1,
            selection_control: 2,
            address: 0x1000,
            data: 42,
        })?;
        builder.acquire_mem(AcquireMem {
            control: 0,
            size_low: 100,
            size_high: 0,
            base_low: 0x1000,
            base_high: 0,
            poll_interval: 1,
        })?;
        builder.surface_sync(SurfaceSync {
            control: 0,
            size_blocks: 100,
            base_blocks: 0x1000,
            poll_interval: 1,
        })?;
        builder.context_control(1, 2)?;
        builder.clear_state(0)?;
        builder.index_type(1)?;
        builder.index_base(0x1234_1000)?;
        builder.index_buffer_size(100)?;
        builder.num_instances(2)?;
        builder.nop(&[7])?;
        let expected = [
            Opcode::SetShReg,
            Opcode::SetContextReg,
            Opcode::DispatchDirect,
            Opcode::DrawIndexAuto,
            Opcode::DrawIndex2,
            Opcode::DrawIndexOffset2,
            Opcode::IndirectBuffer,
            Opcode::EventWrite,
            Opcode::EventWrite,
            Opcode::EventWriteEop,
            Opcode::EventWriteEos,
            Opcode::WaitRegMem,
            Opcode::WriteData,
            Opcode::DmaData,
            Opcode::CopyData,
            Opcode::ReleaseMem,
            Opcode::AcquireMem,
            Opcode::SurfaceSync,
            Opcode::ContextControl,
            Opcode::ClearState,
            Opcode::IndexType,
            Opcode::IndexBase,
            Opcode::IndexBufferSize,
            Opcode::NumInstances,
            Opcode::Nop,
        ];
        let packets = Packets::new(builder.words()).collect::<Result<Vec<_>, _>>()?;
        assert_eq!(packets.len(), expected.len());
        for (packet, expected) in packets.into_iter().zip(expected) {
            let crate::packet::Header::Type3 { opcode, .. } = packet.header else {
                return Err("wrong header".into());
            };
            assert_eq!(opcode, expected.value());
            let _ = packet.decode()?;
        }
        Ok(())
    }

    #[test]
    fn inconsistent_fields_are_rejected_without_mutation() {
        let mut output = [0xfeed_face; 8];
        let commands = [
            Decoded::Registers(RegisterWrites {
                space: RegisterSpace::Context,
                offset: 1,
                index: 0,
                control: 2,
                values: &[3],
            }),
            Decoded::Registers(RegisterWrites {
                space: RegisterSpace::Context,
                offset: 1,
                index: 16,
                control: 1,
                values: &[3],
            }),
            Decoded::IndirectBuffer(IndirectBuffer {
                address: 0x1000,
                dwords: 2,
                chain: false,
                constant_engine: false,
                control: 3,
                base_low: 0x1000,
                base_high: 0,
            }),
            Decoded::IndirectBuffer(IndirectBuffer {
                address: 0x1004,
                dwords: 3,
                chain: false,
                constant_engine: false,
                control: 3,
                base_low: 0x1000,
                base_high: 0,
            }),
            Decoded::IndirectBuffer(IndirectBuffer {
                address: 0x1000,
                dwords: 3,
                chain: true,
                constant_engine: false,
                control: 3,
                base_low: 0x1000,
                base_high: 0,
            }),
            Decoded::Fence(Fence {
                kind: FenceKind::EndOfPipe,
                event_control: 0,
                address_control: 0,
                address: 1 << 32,
                data: 0,
            }),
            Decoded::Fence(Fence {
                kind: FenceKind::EndOfShader,
                event_control: 0,
                address_control: 0,
                address: 0,
                data: 1 << 32,
            }),
            Decoded::Unknown {
                opcode: Opcode::DrawIndexAuto.value(),
                payload: &[1, 2],
            },
        ];
        for command in commands {
            assert!(matches!(
                encode(&command, PacketFlags::default(), &mut output),
                Err(BuildError::InconsistentFields(_))
            ));
            assert_eq!(output, [0xfeed_face; 8]);
        }
        let command = Decoded::WriteData(WriteData {
            control: 0,
            destination_low: 0,
            destination_high: 0,
            values: &[1, 2, 3, 4, 5],
        });
        assert!(matches!(
            encode(&command, PacketFlags::default(), &mut output),
            Err(BuildError::Capacity { .. })
        ));
        assert_eq!(output, [0xfeed_face; 8]);
        assert!(
            encode(
                &Decoded::Nop(&[]),
                PacketFlags {
                    predicate: true,
                    compute: false
                },
                &mut output
            )
            .is_err()
        );
    }

    #[test]
    fn alternate_fixed_layouts_round_trip_wire_exact() -> Result<(), Box<dyn std::error::Error>> {
        let cases: &[&[u32]] = &[
            &[0xc005_2c00, 0x80, 0x4e, 0x4f, 5, 32, 2],
            &[0xc005_3801, 0x90, 0x50, 0x51, 7, 24, 3],
            &[0xc000_4600, 0x16],
        ];
        for &wire in cases {
            let packet = first(wire)?;
            let flags = match packet.header() {
                crate::packet::Header::Type3 {
                    predicate,
                    shader_type,
                    ..
                } => PacketFlags {
                    predicate,
                    compute: shader_type == crate::packet::ShaderType::Compute,
                },
                _ => PacketFlags::default(),
            };
            let decoded = packet.decode()?;
            let mut out = [0_u32; 10];
            let used = encode(&decoded, flags, &mut out)?;
            assert_eq!(&out[..used], wire);
            assert_eq!(first(&out[..used])?.decode()?, decoded);
        }
        Ok(())
    }

    proptest! {
        #[test]
        fn every_known_opcode_typed_round_trips_exact_wire(words in any::<[u32;16]>(), predicate in any::<bool>(), compute in any::<bool>()) {
            let flags = PacketFlags { predicate, compute };
            for &opcode in Opcode::ALL {
                let length = valid_test_payload_len(opcode);
                let mut raw = [0; 17];
                let mut builder = CommandBuilder::new(&mut raw);
                prop_assert_eq!(builder.push_type3(opcode.value(), flags, &words[..length]), Ok(0));
                let packet = first(builder.words()).map_err(|error| TestCaseError::fail(error.to_string()))?;
                let decoded = packet.decode().map_err(|error| TestCaseError::fail(error.to_string()))?;
                let mut output = [0xfeed_face; 17];
                let used = encode(&decoded, flags, &mut output).map_err(|error| TestCaseError::fail(error.to_string()))?;
                prop_assert_eq!(&output[..used], builder.words());
                let again = first(&output[..used]).map_err(|error| TestCaseError::fail(error.to_string()))?
                    .decode().map_err(|error| TestCaseError::fail(error.to_string()))?;
                prop_assert_eq!(again, decoded);
                let mut typed = CommandBuilder::with_sink(Vec::with_capacity(used));
                prop_assert_eq!(typed.emit(decoded, flags), Ok(0));
                prop_assert_eq!(typed.words(), builder.words());
            }
        }

        #[test]
        fn variable_tail_views_preserve_borrowed_payload(body in prop::collection::vec(any::<u32>(), 1..128), controls in any::<[u32;3]>()) {
            for command in [
                Decoded::Type0 { base: 0xa000, values: &body },
                Decoded::Registers(RegisterWrites { space: RegisterSpace::Context,
                    offset: low_u16(controls[0]), index: u8::try_from(controls[0] >> 28).map_err(|error| TestCaseError::fail(error.to_string()))?,
                    control: controls[0], values: &body }),
                Decoded::WriteData(WriteData { control: controls[0], destination_low: controls[1], destination_high: controls[2], values: &body }),
                Decoded::ConstantEngine(ConstantEngine::Write { offset: controls[0], values: &body }),
                Decoded::Nop(&body),
                Decoded::Unknown { opcode: 0xff, payload: &body },
            ] {
                let mut output = vec![0; body.len() + 4];
                let length = encode(&command, PacketFlags::default(), &mut output).map_err(|error| TestCaseError::fail(error.to_string()))?;
                let decoded = first(&output[..length]).map_err(|error| TestCaseError::fail(error.to_string()))?
                    .decode().map_err(|error| TestCaseError::fail(error.to_string()))?;
                prop_assert_eq!(decoded, command);
                prop_assert_eq!(&output[length-body.len()..length], body.as_slice());
            }
        }

        #[test]
        fn raw_builder_preserves_payload(op in any::<u8>(), predicate in any::<bool>(), compute in any::<bool>(), body in prop::collection::vec(any::<u32>(), 1..200)) {
            let mut storage = vec![0; body.len() + 1];
            let mut builder = CommandBuilder::new(&mut storage);
            let flags = PacketFlags { predicate, compute };
            prop_assert_eq!(builder.push_type3(op, flags, &body), Ok(0));
            prop_assert_eq!(&builder.words()[1..], &body);
            prop_assert_eq!((builder.words()[0] >> 8) & 0xff, u32::from(op));
            prop_assert_eq!(builder.words()[0] & 3, u32::from(predicate) | (u32::from(compute) << 1));
        }

        #[test]
        fn arbitrary_lengths_are_checked(length in any::<usize>()) {
            prop_assert_eq!(type3_header(0, PacketFlags::default(), length).is_ok(), (1..=MAX_PAYLOAD_DWORDS).contains(&length));
        }
    }
}
