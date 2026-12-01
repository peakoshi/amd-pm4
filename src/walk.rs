//! Resumable caller-driven traversal with bounded indirect-buffer reads.
//!
//! This is a packet front end, not a GPU executor. Caller decisions evaluate
//! predicates, while waits, memory effects and inter-engine ordering remain events.

use core::error::Error;

use crate::packet::{DecodeError, Decoded, IndirectBuffer, Packet, ParseError};

/// Maximum active command frames including the root.
pub const MAX_DEPTH: usize = 32;

/// Checked snapshot request retaining GPU address-space and IB controls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IbRead {
    /// Dword-aligned GPU byte address.
    pub address: u64,
    /// Requested command dwords.
    pub dwords: u32,
    /// GPU address-space identifier; never collapsed into a host address lookup.
    pub vmid: u8,
    /// Original address swap mode; the reader must convert when allowed.
    pub swap_mode: u8,
    /// Complete IB control word for coherency/prefetch integration.
    pub control: u32,
}

/// Concrete checked command-snapshot provider.
///
/// Return exactly the requested dwords from stable storage. Guest integrations
/// may preallocate an arena up to `max_ib_dwords` and reset it between walks.
/// The walker charges cumulative reads before calling this method, including
/// repeated addresses. No guest code may run while snapshots are borrowed.
pub trait MemoryReader {
    /// Concrete read failure.
    type Error: Error + 'static;
    /// Read the requested VMID/address and retain a stable command snapshot.
    fn read_ib(&self, request: IbRead) -> Result<&[u32], Self::Error>;
}

/// Engine whose explicitly scheduled stream is traversed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WalkEngine {
    /// Graphics/dependent engine.
    #[default]
    Graphics,
    /// Compute engine.
    Compute,
    /// Constant engine, scheduled independently of the dependent engine.
    Constant,
}

/// Predication handling chosen by the consumer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ConditionalPolicy {
    /// Yield controls and pause until the caller resolves each pending decision.
    #[default]
    Caller,
    /// Explicit strict mode for consumers that cannot process conditionals.
    Reject,
}

/// VALID handling; gfx7 graphics producers need not set the bit on an IB call.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ValidityPolicy {
    /// Traverse either bit value and preserve it in the event/request.
    #[default]
    Preserve,
    /// Require VALID only for CHAIN, as an opt-in submission policy.
    RequireChain,
    /// Require VALID for every IB, as an opt-in queue policy.
    RequireAll,
}

/// Explicit interpretation of the IB control word's upper byte.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum VmidEncoding {
    /// Eight-bit VMID field; all upper bits remain part of the address-space key.
    #[default]
    EightBit,
    /// Caller-selected four-bit VMID plus separate cache controls; never inferred
    /// from shader type or silently substituted for the documented eight-bit form.
    FourBitWithCache,
}

/// GPU address-space and control handling for snapshot traversal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IbPolicy {
    /// Four bitmaps covering all 256 VMID values; bit zero is VMID zero.
    pub allowed_vmids: [u64; 4],
    /// Explicit upper-byte format; default retains the full eight-bit VMID field.
    pub vmid_encoding: VmidEncoding,
    /// Known prefetch/cache bits ignored structurally but retained for the reader.
    /// Bits 21/22 are available in either form; bits 28/29 require the explicit
    /// four-bit VMID format because eight-bit mode assigns them to the VMID.
    pub ignored_control_bits: u32,
    /// VALID is preserved by default, not required by the structural front end.
    pub validity: ValidityPolicy,
    /// Allow a snapshot provider which performs the specified dword swapping.
    pub allow_swap: bool,
}

impl Default for IbPolicy {
    fn default() -> Self {
        Self {
            allowed_vmids: [1, 0, 0, 0],
            vmid_encoding: VmidEncoding::EightBit,
            ignored_control_bits: 0x0060_0000,
            validity: ValidityPolicy::Preserve,
            allow_swap: false,
        }
    }
}

/// Independent bounds on recursive calls, packet work and cumulative snapshot work.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WalkLimits {
    /// Active frames including the root, in 1..=32.
    pub max_depth: usize,
    /// Maximum headers consumed, including IB jumps and skipped predicated headers.
    pub max_packets: u64,
    /// Total IB dwords requested, including repeated/cyclic reads; charged before I/O.
    pub max_ib_dwords: u64,
    /// Caller-driven decisions by default.
    pub conditional_policy: ConditionalPolicy,
    /// Snapshot address-space/cache/validity policy.
    pub ib_policy: IbPolicy,
}

impl Default for WalkLimits {
    fn default() -> Self {
        // Default budget: 64k draws x 64 command dwords = 4 Mi dwords (16 MiB), with 4x headroom.
        Self {
            max_depth: 8,
            max_packets: 1 << 20,
            max_ib_dwords: 1 << 24,
            conditional_policy: ConditionalPolicy::Caller,
            ib_policy: IbPolicy::default(),
        }
    }
}

/// Packet origin for diagnostics.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Location {
    /// None for root storage; GPU byte address for an IB.
    pub buffer_address: Option<u64>,
    /// GPU address-space identity for indirect storage.
    pub vmid: u8,
    /// Header's local dword offset.
    pub dword_offset: usize,
    /// Active frame count (root is depth one).
    pub depth: usize,
}

/// Execution status attached to a yielded packet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Execution {
    /// The caller may apply this packet's direct state effects.
    Execute,
    /// The current cached predicate is false; no IB is read or followed.
    Skip,
    /// Resolve the pending request before applying this packet or advancing.
    AwaitingDecision,
}

/// One borrowed packet and its origin/execution status.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LocatedPacket<'a> {
    /// Buffer identity, local offset and call depth.
    pub location: Location,
    /// Borrowed original packet.
    pub packet: Packet<'a>,
    /// Whether its immediate effects may be applied.
    pub execution: Execution,
    command: Decoded<'a>,
}

impl<'a> LocatedPacket<'a> {
    /// The command already decoded and validated while advancing the walker.
    /// Replacing the public `packet` field does not change this original command.
    #[must_use]
    #[inline]
    pub const fn command(&self) -> Decoded<'a> {
        self.command
    }
}

/// Operation whose result must be supplied by the consumer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DecisionKind {
    /// Setup/update the predicate result used by later predicated packets.
    PredicationSetup,
    /// Decide only the current predicated packet.
    PacketPredicate,
    /// Decide a following span; count is the documented 14-bit dword field.
    ConditionalSpan {
        /// Exact number of following dwords to discard when false.
        dwords: u32,
    },
}

/// Stable request for immediate evaluation or later resumption.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DecisionRequest<'a> {
    /// Origin of the controlling packet.
    pub location: Location,
    /// Decision semantics.
    pub kind: DecisionKind,
    /// Typed raw arguments for the caller's memory/predicate evaluator.
    pub command: Decoded<'a>,
}

/// Caller result. Defer consumes neither packets nor snapshot budget.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    /// Predicate true / execute current packet or conditional span.
    Execute,
    /// Predicate false / skip current packet or conditional span.
    Skip,
    /// Keep the request pending without reading or advancing.
    Defer,
}

/// Explicit progress, so deferral cannot masquerade as iterator exhaustion.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WalkStep<'a> {
    /// A packet, including predicate setup and conditional controls.
    Packet(LocatedPacket<'a>),
    /// Previously yielded control remains unresolved; no state advanced.
    AwaitingDecision(DecisionRequest<'a>),
    /// All active frames completed, or traversal stopped after a fatal error.
    Complete,
}

/// Attributed traversal failures; caller API misuse is recoverable.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum WalkError<E: Error + 'static> {
    /// Invalid configured depth or cache-control mask.
    #[error("invalid PM4 walk limits/policy")]
    Limits,
    /// Malformed framing.
    #[error("packet framing at {location:?}: {error}")]
    Parse {
        /// Packet origin.
        location: Location,
        /// Parser detail.
        #[source]
        error: ParseError,
    },
    /// Malformed known payload.
    #[error("packet layout at {location:?}: {error}")]
    Decode {
        /// Packet origin.
        location: Location,
        /// Decoder detail.
        #[source]
        error: DecodeError,
    },
    /// Snapshot read failed.
    #[error("IB read at {location:?}: {error}")]
    Memory {
        /// IB packet origin.
        location: Location,
        /// Reader detail.
        #[source]
        error: E,
    },
    /// Reader returned a different size.
    #[error("IB snapshot length mismatch at {0:?}")]
    ReadLength(Location),
    /// Recursive call exceeds depth.
    #[error("IB depth exceeded at {0:?}")]
    Depth(Location),
    /// A transfer re-enters an active IB snapshot instead of returning to it.
    #[error("cyclic IB transfer at {0:?}")]
    Cycle(Location),
    /// Header work exhausted.
    #[error("PM4 packet budget exceeded at {0:?}")]
    Budget(Location),
    /// Cumulative IB read work exhausted, before calling the reader.
    #[error("IB dword read budget exceeded at {0:?}")]
    IbBudget(Location),
    /// Explicit strict policy rejected a conditional.
    #[error("strict conditional policy rejected control at {0:?}")]
    Conditional(Location),
    /// Another engine must be scheduled independently.
    #[error("IB targets a different engine at {0:?}")]
    EngineMismatch(Location),
    /// Snapshot provider is not configured to perform swapping.
    #[error("IB byte-swap mode requires conversion at {0:?}")]
    ByteSwap(Location),
    /// Snapshot range crosses the end of the 48-bit GPU address space.
    #[error("IB snapshot leaves the GPU address space at {0:?}")]
    IbRange(Location),
    /// Address/control bits require unsupported semantics under current policy.
    #[error(
        "IB control {control:#010x} (base high {base_high:#x}) is not allowed by policy at {location:?}"
    )]
    IbControl {
        /// IB packet origin.
        location: Location,
        /// Original IB control word.
        control: u32,
        /// Original upper IB base word.
        base_high: u32,
    },
    /// Requested decision when none was pending.
    #[error("no caller decision is pending")]
    NoDecision,
    /// Exact conditional skip exceeds the containing buffer.
    #[error("conditional dword span leaves its command buffer")]
    SkipRange,
    /// Manual skip would bypass an unresolved control.
    #[error("resolve the pending control before manually skipping")]
    PendingDecision,
}

#[derive(Clone, Copy, Debug)]
struct Frame<'a> {
    words: &'a [u32],
    offset: usize,
    address: Option<u64>,
    vmid: u8,
    swap_mode: u8,
}
impl<'a> Frame<'a> {
    fn new(words: &'a [u32], address: Option<u64>, vmid: u8, swap_mode: u8) -> Self {
        Self {
            words,
            offset: 0,
            address,
            vmid,
            swap_mode,
        }
    }
}

/// Resumable fixed-stack front end with concrete memory reads and explicit steps.
#[derive(Debug)]
pub struct Walker<'a, R: MemoryReader> {
    reader: &'a R,
    frames: [Frame<'a>; MAX_DEPTH],
    depth: usize,
    limits: WalkLimits,
    emitted: u64,
    ib_dwords: u64,
    stopped: bool,
    engine: WalkEngine,
    predicate: Option<bool>,
    pending: Option<DecisionRequest<'a>>,
}

impl<'a, R: MemoryReader> Walker<'a, R> {
    /// Start a graphics/dependent stream.
    pub fn new(
        root: &'a [u32],
        reader: &'a R,
        limits: WalkLimits,
    ) -> Result<Self, WalkError<R::Error>> {
        Self::for_engine(root, reader, limits, WalkEngine::Graphics)
    }
    /// Traverse an explicitly scheduled engine with its own frame stack.
    pub fn for_engine(
        root: &'a [u32],
        reader: &'a R,
        limits: WalkLimits,
        engine: WalkEngine,
    ) -> Result<Self, WalkError<R::Error>> {
        let ignore_mask = match limits.ib_policy.vmid_encoding {
            VmidEncoding::EightBit => 0x0060_0000,
            VmidEncoding::FourBitWithCache => 0x3060_0000,
        };
        if !(1..=MAX_DEPTH).contains(&limits.max_depth)
            || limits.ib_policy.ignored_control_bits & !ignore_mask != 0
        {
            return Err(WalkError::Limits);
        }
        let mut frames = [Frame::new(&[], None, 0, 0); MAX_DEPTH];
        frames[0] = Frame::new(root, None, 0, 0);
        Ok(Self {
            reader,
            frames,
            depth: 1,
            limits,
            emitted: 0,
            ib_dwords: 0,
            stopped: false,
            engine,
            predicate: None,
            pending: None,
        })
    }

    /// Replace cached predicate evaluation for subsequent packets. None requests
    /// per-packet decisions. Resolve an existing request with `resolve` first.
    pub fn set_predicate_result(&mut self, result: Option<bool>) {
        self.predicate = result;
    }

    /// Outstanding caller request, including the original decoded arguments.
    #[must_use]
    pub const fn pending(&self) -> Option<DecisionRequest<'a>> {
        self.pending
    }

    /// Cumulative IB dwords charged, including failed reads.
    #[must_use]
    pub const fn ib_dwords_read(&self) -> u64 {
        self.ib_dwords
    }

    /// Headers consumed (deferral polling does not increment this).
    #[must_use]
    pub const fn packets_consumed(&self) -> u64 {
        self.emitted
    }

    /// Resolve the current request; Defer is a no-op.
    ///
    /// For `SET_PREDICATION`, Execute/Skip supplies the cached predicate boolean.
    /// For a predicated packet it decides that packet only; an executed conditional
    /// control can produce a second request. For `COND_EXEC`, Skip discards exactly
    /// its low-14-bit count in the current frame, and Execute retains the span.
    pub fn resolve(&mut self, decision: Decision) -> Result<(), WalkError<R::Error>> {
        let pending = self.pending.ok_or(WalkError::NoDecision)?;
        if decision == Decision::Defer {
            return Ok(());
        }
        match pending.kind {
            DecisionKind::PredicationSetup => {
                self.predicate = Some(decision == Decision::Execute);
            }
            DecisionKind::ConditionalSpan { dwords } => {
                if decision == Decision::Skip {
                    self.skip_exact(dwords)?;
                }
            }
            DecisionKind::PacketPredicate => {
                self.pending = None;
                if decision == Decision::Execute
                    && let Err(error) = self.after_execution(pending.location, pending.command)
                {
                    self.stopped = true;
                    return Err(error);
                }
                return Ok(());
            }
        }
        self.pending = None;
        Ok(())
    }

    fn skip_exact(&mut self, count: u32) -> Result<(), WalkError<R::Error>> {
        let frame = self
            .frames
            .get_mut(self.depth.checked_sub(1).ok_or(WalkError::SkipRange)?)
            .ok_or(WalkError::SkipRange)?;
        let count = usize::try_from(count).map_err(|_| WalkError::SkipRange)?;
        let end = frame
            .offset
            .checked_add(count)
            .filter(|end| *end <= frame.words.len())
            .ok_or(WalkError::SkipRange)?;
        frame.offset = end;
        Ok(())
    }

    /// Manually skip raw dwords in the current frame, saturating at its end.
    /// Returns the actual skipped count. It cannot cross into a parent frame or
    /// bypass a pending decision; `COND_EXEC` resolution uses checked exact skipping.
    pub fn skip_dwords(&mut self, count: usize) -> Result<usize, WalkError<R::Error>> {
        if self.pending.is_some() {
            return Err(WalkError::PendingDecision);
        }
        if self.depth == 0 || self.stopped {
            return Ok(0);
        }
        let frame = &mut self.frames[self.depth - 1];
        let skipped = count.min(frame.words.len() - frame.offset);
        frame.offset += skipped;
        Ok(skipped)
    }

    fn follow_ib(
        &mut self,
        location: Location,
        ib: IndirectBuffer,
    ) -> Result<(), WalkError<R::Error>> {
        if ib.constant_engine != (self.engine == WalkEngine::Constant) {
            return Err(WalkError::EngineMismatch(location));
        }
        let policy = self.limits.ib_policy;
        let swap_mode = ib.swap_mode();
        if swap_mode != 0 && !policy.allow_swap {
            return Err(WalkError::ByteSwap(location));
        }
        let (vmid, vmid_mask) = match policy.vmid_encoding {
            VmidEncoding::EightBit => (ib.control.to_le_bytes()[3], 0xff00_0000),
            VmidEncoding::FourBitWithCache => (ib.control.to_le_bytes()[3] & 0xf, 0x0f00_0000),
        };
        let needs_valid = policy.validity == ValidityPolicy::RequireAll
            || (ib.chain && policy.validity == ValidityPolicy::RequireChain);
        if (needs_valid && !ib.valid())
            || policy.allowed_vmids[usize::from(vmid) / 64] & (1u64 << (vmid % 64)) == 0
            || ib.control & !(vmid_mask | 0x009f_ffff | policy.ignored_control_bits) != 0
            || ib.base_high & !0xffff != 0
        {
            return Err(WalkError::IbControl {
                location,
                control: ib.control,
                base_high: ib.base_high,
            });
        }
        if !ib.chain && self.depth >= self.limits.max_depth {
            return Err(WalkError::Depth(location));
        }
        if ib.address + u64::from(ib.dwords) * 4 > 1 << 48 {
            return Err(WalkError::IbRange(location));
        }
        // A chain replaces its own frame. Transitions among replaced frames
        // remain bounded by the packet and dword budgets.
        let active = self.depth - usize::from(ib.chain);
        if self.frames[..active].iter().any(|frame| {
            frame.address == Some(ib.address)
                && frame.vmid == vmid
                && frame.swap_mode == swap_mode
                && u32::try_from(frame.words.len()).ok() == Some(ib.dwords)
        }) {
            return Err(WalkError::Cycle(location));
        }
        let charged = self
            .ib_dwords
            .checked_add(u64::from(ib.dwords))
            .filter(|count| *count <= self.limits.max_ib_dwords)
            .ok_or(WalkError::IbBudget(location))?;
        self.ib_dwords = charged;
        let words = self
            .reader
            .read_ib(IbRead {
                address: ib.address,
                dwords: ib.dwords,
                vmid,
                swap_mode,
                control: ib.control,
            })
            .map_err(|error| WalkError::Memory { location, error })?;
        if u32::try_from(words.len()).ok() != Some(ib.dwords) {
            return Err(WalkError::ReadLength(location));
        }
        let frame = Frame::new(words, Some(ib.address), vmid, swap_mode);
        if ib.chain {
            self.frames[self.depth - 1] = frame;
        } else {
            self.frames[self.depth] = frame;
            self.depth += 1;
        }
        Ok(())
    }

    fn after_execution(
        &mut self,
        location: Location,
        command: Decoded<'a>,
    ) -> Result<(), WalkError<R::Error>> {
        match command {
            Decoded::IndirectBuffer(ib) => self.follow_ib(location, ib)?,
            Decoded::Predication { .. } => {
                self.pending = Some(DecisionRequest {
                    location,
                    command,
                    kind: DecisionKind::PredicationSetup,
                });
            }
            Decoded::CondExec { exec_count, .. } => {
                self.pending = Some(DecisionRequest {
                    location,
                    command,
                    kind: DecisionKind::ConditionalSpan {
                        dwords: exec_count & 0x3fff,
                    },
                });
            }
            _ => {}
        }
        Ok(())
    }

    fn advance(&mut self) -> Result<WalkStep<'a>, WalkError<R::Error>> {
        if let Some(request) = self.pending {
            return Ok(WalkStep::AwaitingDecision(request));
        }
        loop {
            if self.depth == 0 {
                return Ok(WalkStep::Complete);
            }
            let frame = &mut self.frames[self.depth - 1];
            if frame.offset == frame.words.len() {
                self.depth -= 1;
                continue;
            }
            let location = Location {
                buffer_address: frame.address,
                vmid: frame.vmid,
                dword_offset: frame.offset,
                depth: self.depth,
            };
            if self.emitted >= self.limits.max_packets {
                return Err(WalkError::Budget(location));
            }
            let packet = Packet::frame_at(frame.words, frame.offset)
                .ok_or(WalkError::SkipRange)?
                .map_err(|error| WalkError::Parse { location, error })?;
            frame.offset += packet.dwords();
            self.emitted += 1;
            let command = packet
                .decode()
                .map_err(|error| WalkError::Decode { location, error })?;
            let conditional = packet.predicate()
                || matches!(
                    command,
                    Decoded::Predication { .. } | Decoded::CondExec { .. }
                );
            if conditional && self.limits.conditional_policy == ConditionalPolicy::Reject {
                return Err(WalkError::Conditional(location));
            }
            let execution = if packet.predicate() {
                match self.predicate {
                    Some(true) => {
                        self.after_execution(location, command)?;
                        Execution::Execute
                    }
                    Some(false) => Execution::Skip,
                    None => {
                        self.pending = Some(DecisionRequest {
                            location,
                            command,
                            kind: DecisionKind::PacketPredicate,
                        });
                        Execution::AwaitingDecision
                    }
                }
            } else {
                self.after_execution(location, command)?;
                Execution::Execute
            };
            return Ok(WalkStep::Packet(LocatedPacket {
                location,
                packet,
                execution,
                command,
            }));
        }
    }

    /// Advance, yield a pending decision, or finish. Fatal errors stop traversal;
    /// deferral remains a normal progress state and is explicitly resumable.
    pub fn next_step(&mut self) -> Result<WalkStep<'a>, WalkError<R::Error>> {
        if self.stopped {
            return Ok(WalkStep::Complete);
        }
        let result = self.advance();
        if result.is_err() || matches!(result, Ok(WalkStep::Complete)) {
            self.stopped = true;
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;
    use std::cell::Cell;

    #[derive(Debug, thiserror::Error)]
    #[error("unmapped synthetic address")]
    struct Unmapped;
    #[derive(Debug)]
    struct Reader {
        entries: Vec<(u64, Vec<u32>)>,
        reads: Cell<u64>,
        dwords: Cell<u64>,
        last_vmid: Cell<u8>,
    }
    impl Reader {
        fn new(entries: Vec<(u64, Vec<u32>)>) -> Self {
            Self {
                entries,
                reads: Cell::new(0),
                dwords: Cell::new(0),
                last_vmid: Cell::new(0),
            }
        }
    }
    impl MemoryReader for Reader {
        type Error = Unmapped;
        fn read_ib(&self, request: IbRead) -> Result<&[u32], Unmapped> {
            self.reads.set(self.reads.get() + 1);
            self.dwords
                .set(self.dwords.get() + u64::from(request.dwords));
            self.last_vmid.set(request.vmid);
            self.entries
                .iter()
                .find(|(base, _)| *base == request.address)
                .and_then(|(_, words)| words.get(..usize::try_from(request.dwords).ok()?))
                .ok_or(Unmapped)
        }
    }
    fn collect<'a>(
        walker: &mut Walker<'a, Reader>,
    ) -> Result<Vec<LocatedPacket<'a>>, WalkError<Unmapped>> {
        let mut packets = Vec::new();
        loop {
            match walker.next_step()? {
                WalkStep::Packet(packet) => packets.push(packet),
                WalkStep::AwaitingDecision(_) => walker.resolve(Decision::Execute)?,
                WalkStep::Complete => return Ok(packets),
            }
        }
    }

    #[test]
    fn nested_calls_chain_return_and_unset_valid() -> Result<(), Box<dyn std::error::Error>> {
        let reader = Reader::new(vec![
            (
                0x1000,
                vec![0xc002_3f00, 0x2000, 0, (1 << 20) | 1, 0x8000_0004],
            ),
            (0x2000, vec![0x8000_0001]),
        ]);
        let root = [0xc002_3f00, 0x1000, 0, 5, 0x8000_0002];
        let packets = collect(&mut Walker::new(&root, &reader, WalkLimits::default())?)?;
        assert_eq!(packets.len(), 4);
        assert_eq!(packets[2].location.buffer_address, Some(0x2000));
        assert_eq!(packets[2].location.depth, 2);
        assert_eq!(packets[3].location.buffer_address, None);
        assert_eq!(packets[3].location.dword_offset, 4);
        Ok(())
    }

    #[test]
    fn evaluate_defer_skip_conditional_and_resume() -> Result<(), Box<dyn std::error::Error>> {
        let reader = Reader::new(vec![]);
        let root = [
            0xc001_2000,
            0x1000,
            0,
            0xc001_2d01,
            3,
            2,
            0xc003_2200,
            0x2000,
            0,
            0,
            3,
            0xc001_2d00,
            7,
            2,
            0x8000_0000,
        ];
        let mut walker = Walker::new(&root, &reader, WalkLimits::default())?;
        assert!(matches!(walker.next_step()?, WalkStep::Packet(_)));
        assert_eq!(
            walker.pending().ok_or("no setup")?.kind,
            DecisionKind::PredicationSetup
        );
        walker.resolve(Decision::Defer)?;
        assert!(matches!(walker.next_step()?, WalkStep::AwaitingDecision(_)));
        assert_eq!(walker.packets_consumed(), 1);
        walker.resolve(Decision::Skip)?;
        let WalkStep::Packet(draw) = walker.next_step()? else {
            return Err("missing draw".into());
        };
        assert_eq!(draw.execution, Execution::Skip);
        assert!(matches!(walker.next_step()?, WalkStep::Packet(_)));
        walker.resolve(Decision::Defer)?;
        assert!(matches!(walker.next_step()?, WalkStep::AwaitingDecision(_)));
        walker.resolve(Decision::Skip)?;
        let WalkStep::Packet(last) = walker.next_step()? else {
            return Err("missing final".into());
        };
        assert_eq!(last.location.dword_offset, 14);
        assert!(matches!(walker.next_step()?, WalkStep::Complete));
        Ok(())
    }

    #[test]
    fn deferred_predicated_ib_does_not_read_until_executed()
    -> Result<(), Box<dyn std::error::Error>> {
        let reader = Reader::new(vec![(0x1000, vec![0x8000_0000])]);
        for decision in [Decision::Execute, Decision::Skip] {
            let before = reader.reads.get();
            let root = [0xc002_3f01, 0x1000, 0, 1, 0x8000_0002];
            let mut walker = Walker::new(&root, &reader, WalkLimits::default())?;
            let WalkStep::Packet(packet) = walker.next_step()? else {
                return Err("missing IB".into());
            };
            assert_eq!(packet.execution, Execution::AwaitingDecision);
            assert_eq!(reader.reads.get(), before);
            walker.resolve(Decision::Defer)?;
            assert!(matches!(walker.next_step()?, WalkStep::AwaitingDecision(_)));
            walker.resolve(decision)?;
            assert_eq!(
                reader.reads.get() - before,
                u64::from(decision == Decision::Execute)
            );
            let packets = collect(&mut walker)?;
            assert_eq!(
                packets.len(),
                if decision == Decision::Execute { 2 } else { 1 }
            );
        }
        Ok(())
    }

    #[test]
    fn exact_skip_errors_are_recoverable_manual_skip_saturates()
    -> Result<(), Box<dyn std::error::Error>> {
        let reader = Reader::new(vec![]);
        let root = [0xc003_2200, 0, 0, 0, 20, 0x8000_0000];
        let mut walker = Walker::new(&root, &reader, WalkLimits::default())?;
        walker.next_step()?;
        assert!(matches!(
            walker.resolve(Decision::Skip),
            Err(WalkError::SkipRange)
        ));
        assert!(walker.pending().is_some());
        assert!(matches!(
            walker.skip_dwords(1),
            Err(WalkError::PendingDecision)
        ));
        walker.resolve(Decision::Execute)?;
        assert_eq!(walker.skip_dwords(usize::MAX)?, 1);
        assert!(matches!(walker.next_step()?, WalkStep::Complete));
        Ok(())
    }

    #[test]
    fn budgets_prevent_cyclic_staging_work_and_bound_time() -> Result<(), Box<dyn std::error::Error>>
    {
        let size = 0x000f_ffffu32;
        let mut buffer = vec![0x8000_0000; usize::try_from(size)?];
        buffer[..4].copy_from_slice(&[0xc002_3f00, 0x1000, 0, (1 << 20) | size]);
        let reader = Reader::new(vec![(0x1000, buffer)]);
        let root = [0xc002_3f00, 0x1000, 0, (1 << 20) | size];
        let limits = WalkLimits {
            max_depth: 1,
            max_packets: 99,
            max_ib_dwords: u64::from(size) * 3,
            ..WalkLimits::default()
        };
        let mut walker = Walker::new(&root, &reader, limits)?;
        for _ in 0..3 {
            assert!(matches!(walker.next_step()?, WalkStep::Packet(_)));
        }
        assert!(matches!(walker.next_step(), Err(WalkError::IbBudget(_))));
        assert_eq!(reader.reads.get(), 3);
        assert_eq!(reader.dwords.get(), u64::from(size) * 3);
        assert_eq!(walker.ib_dwords_read() * 4, u64::from(size) * 12); // <12 MiB even for a copying reader.
        assert!(matches!(walker.next_step()?, WalkStep::Complete));
        let tiny = [0xc002_3f00, 0x2000, 0, (1 << 20) | 4];
        let cycle = Reader::new(vec![
            (0x1000, tiny.to_vec()),
            (0x2000, vec![0xc002_3f00, 0x1000, 0, (1 << 20) | 4]),
        ]);
        let mut walker = Walker::new(
            &tiny,
            &cycle,
            WalkLimits {
                max_packets: 3,
                max_ib_dwords: 100,
                ..WalkLimits::default()
            },
        )?;
        for _ in 0..3 {
            walker.next_step()?;
        }
        assert!(matches!(walker.next_step(), Err(WalkError::Budget(_))));
        assert_eq!(cycle.reads.get(), 3);
        Ok(())
    }

    #[test]
    fn policies_preserve_vmid_and_ce_is_separate() -> Result<(), Box<dyn std::error::Error>> {
        let reader = Reader::new(vec![(0x1000, vec![0x8000_0000])]);
        let root = [0xc002_3f00, 0x1000, 0, (2 << 24) | (1 << 22) | 1];
        let mut walker = Walker::new(&root, &reader, WalkLimits::default())?;
        assert!(matches!(
            walker.next_step(),
            Err(WalkError::IbControl { .. })
        ));
        assert_eq!(reader.reads.get(), 0);
        let mut limits = WalkLimits::default();
        limits.ib_policy.allowed_vmids[0] = 1 | (1 << 2);
        let packets = collect(&mut Walker::new(&root, &reader, limits)?)?;
        assert_eq!(reader.last_vmid.get(), 2);
        assert_eq!(packets[1].location.vmid, 2);
        let upper_vmid = [0xc002_3f00, 0x1000, 0, (0x12 << 24) | 1];
        // Eight-bit VMID 0x12 must not collapse to the already allowed VMID 2.
        assert!(matches!(
            Walker::new(&upper_vmid, &reader, limits)?.next_step(),
            Err(WalkError::IbControl { .. })
        ));
        limits.ib_policy.allowed_vmids[0] |= 1 << 0x12;
        assert_eq!(
            collect(&mut Walker::new(&upper_vmid, &reader, limits)?)?[1]
                .location
                .vmid,
            0x12
        );
        assert_eq!(reader.last_vmid.get(), 0x12);
        let ce = [0xc002_3300, 0x1000, 0, 1];
        assert!(matches!(
            Walker::new(&ce, &reader, limits)?.next_step(),
            Err(WalkError::EngineMismatch(_))
        ));
        assert_eq!(
            collect(&mut Walker::for_engine(
                &ce,
                &reader,
                limits,
                WalkEngine::Constant
            )?)?
            .len(),
            2
        );
        let reject = WalkLimits {
            conditional_policy: ConditionalPolicy::Reject,
            ..WalkLimits::default()
        };
        assert!(matches!(
            Walker::new(&[0xc001_2d01, 3, 2], &reader, reject)?.next_step(),
            Err(WalkError::Conditional(_))
        ));
        let mut required = WalkLimits::default();
        required.ib_policy.validity = ValidityPolicy::RequireAll;
        assert!(matches!(
            Walker::new(&[0xc002_3f00, 0x1000, 0, 1], &reader, required)?.next_step(),
            Err(WalkError::IbControl { .. })
        ));
        Ok(())
    }

    #[test]
    fn conditional_span_in_ib_executes_or_skips_then_returns()
    -> Result<(), Box<dyn std::error::Error>> {
        let child = vec![0xc003_2200, 0x2000, 0, 0, 3, 0xc001_2d00, 7, 2, 0x8000_0000];
        let reader = Reader::new(vec![(0x1000, child)]);
        let root = [0xc002_3f00, 0x1000, 0, 9, 0xc001_2d00, 9, 2];
        for decision in [Decision::Execute, Decision::Skip] {
            let mut walker = Walker::new(&root, &reader, WalkLimits::default())?;
            assert!(matches!(walker.next_step()?, WalkStep::Packet(_)));
            assert!(matches!(walker.next_step()?, WalkStep::Packet(_)));
            assert!(matches!(walker.next_step()?, WalkStep::AwaitingDecision(_)));
            walker.resolve(decision)?;
            let packets = collect(&mut walker)?;
            assert_eq!(
                packets.len(),
                if decision == Decision::Execute { 3 } else { 2 }
            );
            let last = packets.last().ok_or("missing parent continuation")?;
            assert_eq!(last.location.buffer_address, None);
            assert_eq!(last.location.dword_offset, 4);
        }
        let predicated = [0xc001_2000, 0x1000, 0, 0xc001_2d01, 3, 2];
        let packets = collect(&mut Walker::new(
            &predicated,
            &reader,
            WalkLimits::default(),
        )?)?;
        assert_eq!(packets[1].execution, Execution::Execute);
        Ok(())
    }

    #[test]
    fn recursive_depth_and_zero_read_budget_fail_before_io()
    -> Result<(), Box<dyn std::error::Error>> {
        let call = [0xc002_3f00, 0x1000, 0, 4];
        let reader = Reader::new(vec![
            (0x1000, vec![0xc002_3f00, 0x2000, 0, 4]),
            (0x2000, vec![0xc002_3f00, 0x3000, 0, 4]),
        ]);
        let limits = WalkLimits {
            max_depth: 3,
            max_packets: 100,
            ..WalkLimits::default()
        };
        let mut walker = Walker::new(&call, &reader, limits)?;
        for _ in 0..2 {
            assert!(matches!(walker.next_step()?, WalkStep::Packet(_)));
        }
        assert!(matches!(walker.next_step(), Err(WalkError::Depth(_))));
        assert_eq!(reader.reads.get(), 2);
        assert_eq!(walker.ib_dwords_read(), 8);
        assert!(matches!(walker.next_step()?, WalkStep::Complete));
        let before = reader.reads.get();
        let mut capped = Walker::new(
            &call,
            &reader,
            WalkLimits {
                max_ib_dwords: 0,
                ..WalkLimits::default()
            },
        )?;
        assert!(matches!(capped.next_step(), Err(WalkError::IbBudget(_))));
        assert_eq!(reader.reads.get(), before);
        assert_eq!(capped.ib_dwords_read(), 0);
        assert!(matches!(
            Walker::new(
                &call,
                &reader,
                WalkLimits {
                    max_depth: MAX_DEPTH + 1,
                    ..WalkLimits::default()
                }
            ),
            Err(WalkError::Limits)
        ));
        Ok(())
    }

    #[test]
    fn active_ib_reentry_fails_before_another_read() -> Result<(), Box<dyn std::error::Error>> {
        let root = [0xc002_3f00, 0x1000, 0, 4];
        let reader = Reader::new(vec![(0x1000, root.to_vec())]);
        let mut walker = Walker::new(&root, &reader, WalkLimits::default())?;
        assert!(matches!(walker.next_step()?, WalkStep::Packet(_)));
        assert!(matches!(walker.next_step(), Err(WalkError::Cycle(_))));
        assert_eq!(reader.reads.get(), 1);
        assert_eq!(walker.ib_dwords_read(), 4);
        assert!(matches!(walker.next_step()?, WalkStep::Complete));

        let reader = Reader::new(vec![
            (0x1000, vec![0xc002_3f00, 0x2000, 0, 4]),
            (0x2000, vec![0xc002_3f00, 0x1000, 0, (1 << 20) | 4]),
        ]);
        let mut walker = Walker::new(&root, &reader, WalkLimits::default())?;
        for _ in 0..2 {
            assert!(matches!(walker.next_step()?, WalkStep::Packet(_)));
        }
        assert!(matches!(walker.next_step(), Err(WalkError::Cycle(_))));
        assert_eq!(reader.reads.get(), 2);
        Ok(())
    }

    #[test]
    fn ib_range_includes_the_last_gpu_dword() -> Result<(), Box<dyn std::error::Error>> {
        let reader = Reader::new(vec![(0xffff_ffff_fffc, vec![0x8000_0000])]);
        let mut root = [0xc002_3f00, 0xffff_fffc, 0xffff, 2];
        let mut walker = Walker::new(&root, &reader, WalkLimits::default())?;
        assert!(matches!(walker.next_step(), Err(WalkError::IbRange(_))));
        assert_eq!(reader.reads.get(), 0);
        assert_eq!(walker.ib_dwords_read(), 0);

        root[3] = 1;
        assert_eq!(
            collect(&mut Walker::new(&root, &reader, WalkLimits::default())?)?.len(),
            2
        );
        assert_eq!(reader.reads.get(), 1);
        Ok(())
    }

    #[test]
    fn parse_errors_report_frame_offset_in_both_location_and_inner_error()
    -> Result<(), Box<dyn std::error::Error>> {
        let reader = Reader::new(vec![]);
        let bad_type = [0x8000_0000, 0x4000_0000];
        let mut walker = Walker::new(&bad_type, &reader, WalkLimits::default())?;
        assert!(matches!(walker.next_step()?, WalkStep::Packet(_)));
        assert!(matches!(
            walker.next_step(),
            Err(WalkError::Parse {
                location: Location {
                    dword_offset: 1,
                    ..
                },
                error: ParseError::UnsupportedType {
                    offset: 1,
                    header: 0x4000_0000,
                },
            })
        ));

        let truncated = [0x8000_0000, 0xc002_2d00, 1];
        let mut walker = Walker::new(&truncated, &reader, WalkLimits::default())?;
        assert!(matches!(walker.next_step()?, WalkStep::Packet(_)));
        assert!(matches!(
            walker.next_step(),
            Err(WalkError::Parse {
                location: Location {
                    dword_offset: 1,
                    ..
                },
                error: ParseError::Truncated {
                    offset: 1,
                    expected_dwords: 3,
                    available_dwords: 1,
                },
            })
        ));
        Ok(())
    }

    proptest! {
        #[test]
        fn structured_streams_reach_draws_registers_ibs_and_terminate(data in prop::collection::vec(any::<u32>(), 1..40), chain in any::<bool>(), predicate in any::<bool>()) {
            let child = [0xc001_6900, 7, data[0], 0xc001_2d01, 3, 2];
            let reader = Reader::new(vec![(0x1000, child.to_vec())]);
            let root = [0xc001_6900, 1, data[0], 0xc002_3f00 | u32::from(predicate), 0x1000, 0,
                u32::try_from(child.len()).map_err(|e| TestCaseError::fail(e.to_string()))? | (u32::from(chain) << 20), 0x8000_0000];
            let mut walker = Walker::new(&root, &reader, WalkLimits { max_packets: 20, max_ib_dwords: 40, ..WalkLimits::default() })
                .map_err(|e| TestCaseError::fail(e.to_string()))?;
            let mut steps = 0;
            loop {
                steps += 1; prop_assert!(steps <= 20);
                match walker.next_step().map_err(|e| TestCaseError::fail(e.to_string()))? {
                    WalkStep::Packet(packet) => {
                        let decoded = packet.packet.decode().map_err(|error| TestCaseError::fail(error.to_string()))?;
                        prop_assert_eq!(packet.command(), decoded);
                    }
                    WalkStep::AwaitingDecision(_) => { walker.resolve(Decision::Execute).map_err(|e| TestCaseError::fail(e.to_string()))?; }
                    WalkStep::Complete => break,
                }
            }
            prop_assert_eq!(reader.reads.get(), 1);
        }
    }
}
