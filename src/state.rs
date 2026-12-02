//! Dense shadow values with separate known and dirty bits.
//!
//! Only feed packets whose execution has been decided by the caller. This module
//! does not evaluate GPU predicates, conditional execution, register loads from
//! memory, context shadowing, or memory effects. Unknown packets are events that
//! a renderer must resolve before trusting subsequent state.

use alloc::{boxed::Box, vec};
use core::iter::{Enumerate, FusedIterator};
use core::slice::Iter;

use crate::packet::{DecodeError, Decoded, Packet, RegisterWrites};
use crate::registers::RegisterSpace;

const WORDS: usize = 0x7000;
const BIT_WORDS: usize = WORDS / 64;
const SUMMARY_WORDS: usize = BIT_WORDS / 64;

// These compile-time checks justify dense u16 offsets and both bitset levels.
const _: () = assert!(WORDS < 0xffff);
const _: () = assert!(WORDS.is_multiple_of(64));
const _: () = assert!(BIT_WORDS.is_multiple_of(64));
const _: () = assert!(SUMMARY_WORDS == 7);
const _: () = assert!(dense_base(RegisterSpace::Shader) == RegisterSpace::Config.len());
const _: () = assert!(
    dense_base(RegisterSpace::Context)
        == dense_base(RegisterSpace::Shader) + RegisterSpace::Shader.len()
);
const _: () = assert!(
    dense_base(RegisterSpace::Uconfig)
        == dense_base(RegisterSpace::Context) + RegisterSpace::Context.len()
);
const _: () = assert!(WORDS == dense_base(RegisterSpace::Uconfig) + RegisterSpace::Uconfig.len());
const _: () = assert!(RegisterSpace::Config.len().is_multiple_of(64));
const _: () = assert!(RegisterSpace::Shader.len().is_multiple_of(64));
const _: () = assert!(RegisterSpace::Context.len().is_multiple_of(64));
const _: () = assert!(RegisterSpace::Uconfig.len().is_multiple_of(64));
const _: () = assert!(dense_base(RegisterSpace::Context).is_multiple_of(4096));
const _: () = assert!(RegisterSpace::Context.len().is_multiple_of(4096));
const _: () = assert!(
    RegisterSpace::Config.base() == 0x2000
        && RegisterSpace::Config.len() == 0xc00
        && RegisterSpace::Shader.base() == 0x2c00
        && RegisterSpace::Shader.len() == 0x400
);
const _: () = assert!(
    RegisterSpace::Context.base() == 0xa000
        && RegisterSpace::Context.len() == 0x2000
        && RegisterSpace::Uconfig.base() == 0xc000
        && RegisterSpace::Uconfig.len() == 0x4000
);

/// Treatment of nonzero gfx7 SET-register selector nibbles.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum IndexedPolicy {
    /// Accept the documented gfx7 selections and reject unverified selections.
    #[default]
    Documented,
    /// Require the caller to resolve every nonzero selection before applying it.
    Reject,
}

/// Meaning of a supported gfx7 SET-register selector.
///
/// The nonzero selections identify CP handling of one named register. They do
/// not redirect the value to another shadow register or select a shader engine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum RegisterSelection {
    /// Ordinary consecutive writes, with selector zero.
    Direct,
    /// Selector one targets the uconfig `VGT_PRIMITIVE_TYPE` register.
    PrimitiveType,
    /// Selector one targets the context `IA_MULTI_VGT_PARAM` register.
    IaMultiVgtParam,
}

/// Resolve supported gfx7 selectors without applying a register write.
///
/// Nonzero selections are covered only for a single write to their named
/// register. This support boundary is narrower than a claim of hardware legality;
/// additional selectors require public evidence before their effects are modeled.
#[must_use = "use the resolved selector or handle the unsupported selection"]
pub fn register_selection(write: RegisterWrites<'_>) -> Result<RegisterSelection, StateError> {
    match write.index {
        0 => Ok(RegisterSelection::Direct),
        1 if write.values.len() == 1 => match (write.space, write.offset) {
            (RegisterSpace::Uconfig, 0x242) => Ok(RegisterSelection::PrimitiveType),
            (RegisterSpace::Context, 0x2aa) => Ok(RegisterSelection::IaMultiVgtParam),
            _ => Err(index_target_error(write)),
        },
        1 => Err(index_target_error(write)),
        index => Err(index_error(index)),
    }
}

#[cold]
fn index_error(index: u8) -> StateError {
    StateError::IndexedWrite(index)
}

#[cold]
fn index_target_error(write: RegisterWrites<'_>) -> StateError {
    StateError::IndexedTarget {
        space: write.space,
        offset: write.offset,
        count: write.values.len(),
    }
}

/// A tracked index/instance control, unknown until explicitly programmed.
///
/// Updated only by the dedicated `INDEX_TYPE`, `INDEX_BASE`, `INDEX_BUFFER_SIZE`,
/// and `NUM_INSTANCES` packets; `SET_UCONFIG_REG` shadow writes to `VGT_INDEX_TYPE`
/// or `VGT_NUM_INSTANCES` are tracked separately in the uconfig window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IndexState {
    /// Raw `INDEX_TYPE` control.
    pub index_type: Option<u32>,
    /// Raw `INDEX_BASE` address words, without assuming an undocumented shift.
    pub base: Option<[u32; 2]>,
    /// Index buffer size in indices.
    pub buffer_size: Option<u32>,
    /// Instance count.
    pub instances: Option<u32>,
}

/// A packet event with a dword offset in its current command buffer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StateEvent<'a> {
    /// Header offset, relative to the current buffer.
    pub offset: usize,
    /// Typed command; all effects beyond direct register writes belong to the caller.
    pub command: Decoded<'a>,
}

impl StateEvent<'_> {
    /// Resolve the SET-register selection retained in this event's raw command.
    ///
    /// Non-register events return `None`. A skipped unsupported selection remains
    /// available in `command` and returns its typed resolution error here.
    #[must_use = "use the resolved selector or handle the unsupported selection"]
    pub fn register_selection(self) -> Result<Option<RegisterSelection>, StateError> {
        match self.command {
            Decoded::Registers(write) => register_selection(write).map(Some),
            _ => Ok(None),
        }
    }
}

/// A rejected state update. Range failures do not partially update shadow state.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum StateError {
    /// Malformed opcode-specific layout.
    #[error(transparent)]
    Decode(#[from] DecodeError),
    /// Relative register span does not fit a tracked space.
    #[error("register span leaves its register space")]
    RegisterRange,
    /// Type-0 references an address outside the tracked graphics spaces.
    #[error("untracked absolute register address {0:#x}")]
    UntrackedRegister(u32),
    /// An unverified selector or the strict policy needs caller interpretation.
    #[error("register selector is unverified or rejected by policy (index {0})")]
    IndexedWrite(u8),
    /// Selector one is outside the supported single-register target combinations.
    #[error("unsupported selector-one target: {space:?} offset {offset:#x}, {count} values")]
    IndexedTarget {
        /// Register namespace.
        space: RegisterSpace,
        /// Relative dword offset.
        offset: u16,
        /// Number of consecutive values.
        count: usize,
    },
    /// Predicated packets need an explicit caller execution decision.
    #[error("predicated packet requires caller execution decision")]
    Predicate,
}

#[cold]
fn range_error() -> StateError {
    StateError::RegisterRange
}

const fn dense_base(space: RegisterSpace) -> usize {
    match space {
        RegisterSpace::Config => 0,
        RegisterSpace::Shader => 0xc00,
        RegisterSpace::Context => 0x1000,
        RegisterSpace::Uconfig => 0x3000,
    }
}

fn dense_address(index: usize) -> (RegisterSpace, u16) {
    let (space, base) = match index {
        0..0xc00 => (RegisterSpace::Config, 0),
        0xc00..0x1000 => (RegisterSpace::Shader, 0xc00),
        0x1000..0x3000 => (RegisterSpace::Context, 0x1000),
        _ => (RegisterSpace::Uconfig, 0x3000),
    };
    // Only private validated bitsets supply index. The const capacity checks
    // above prove index < WORDS < u16::MAX, hence this conversion cannot truncate.
    #[allow(clippy::cast_possible_truncation)]
    let offset = (index - base) as u16;
    (space, offset)
}

/// Frozen-capacity shadow state for exactly one explicitly scheduled GPU queue.
///
/// Graphics and compute queues need separate trackers even when their register
/// addresses overlap. Initialization and offline `Clone` snapshots allocate;
/// packet processing and dirty consumption do not allocate.
#[derive(Clone)]
pub struct StateTracker {
    values: Box<[u32]>,
    known: Box<[u64]>,
    dirty: Box<[u64]>,
    dirty_summary: [u64; SUMMARY_WORDS],
    index: IndexState,
    indirect_base: Option<u64>,
    indirect_user_data: [u16; 3],
    index_dirty: bool,
    /// Executed `INDEX_BASE` packets (wrapping), so a consumer can tell a same-value re-send
    /// from no re-send.
    index_base_writes: u64,
    invalidation_revision: u64,
    indexed_policy: IndexedPolicy,
}

impl core::fmt::Debug for StateTracker {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let known_count: u32 = self.known.iter().map(|word| word.count_ones()).sum();
        let dirty_count: u32 = self.dirty.iter().map(|word| word.count_ones()).sum();
        f.debug_struct("StateTracker")
            .field("known_count", &known_count)
            .field("dirty_count", &dirty_count)
            .field("index", &self.index)
            .field("indirect_base", &self.indirect_base)
            .field("indirect_user_data", &self.indirect_user_data)
            .field("index_dirty", &self.index_dirty)
            .field("index_base_writes", &self.index_base_writes)
            .field("invalidation_revision", &self.invalidation_revision)
            .field("indexed_policy", &self.indexed_policy)
            .finish_non_exhaustive()
    }
}

impl Default for StateTracker {
    fn default() -> Self {
        Self::new()
    }
}

impl StateTracker {
    /// Allocate dense state once. Every value initially has unknown validity.
    #[must_use]
    pub fn new() -> Self {
        Self::with_indexed_policy(IndexedPolicy::default())
    }

    /// Allocate a tracker with an explicit nonzero-selector policy.
    #[must_use]
    pub fn with_indexed_policy(indexed_policy: IndexedPolicy) -> Self {
        Self {
            values: vec![0; WORDS].into_boxed_slice(),
            known: vec![0; BIT_WORDS].into_boxed_slice(),
            dirty: vec![0; BIT_WORDS].into_boxed_slice(),
            dirty_summary: [0; SUMMARY_WORDS],
            index: IndexState::default(),
            indirect_base: None,
            indirect_user_data: [0; 3],
            index_dirty: false,
            index_base_writes: 0,
            invalidation_revision: 0,
            indexed_policy,
        }
    }

    /// Return a programmed value, or None for an out-of-range/unknown register.
    #[must_use]
    #[inline]
    pub fn read(&self, space: RegisterSpace, offset: u16) -> Option<u32> {
        let offset = usize::from(offset);
        if offset >= space.len() {
            return None;
        }
        let index = dense_base(space) + offset;
        (self.known[index / 64] & (1 << (index % 64)) != 0).then(|| self.values[index])
    }

    /// Read sixteen shader user-data registers, using zero for unknown or out-of-range slots.
    #[must_use]
    pub fn read_shader_user_data(&self, offset: u16) -> [u32; 16] {
        let mut result = [0; 16];
        let offset = usize::from(offset);
        let count = RegisterSpace::Shader.len().saturating_sub(offset).min(16);
        if count == 0 {
            return result;
        }

        let start = dense_base(RegisterSpace::Shader) + offset;
        let shift = start % 64;
        let mut known = self.known[start / 64] >> shift;
        if count > 64 - shift {
            known |= self.known[(start + count - 1) / 64] << (64 - shift);
        }
        let values = &self.values[start..start + count];
        if count == 16 && known & 0xffff == 0xffff {
            result.copy_from_slice(values);
        } else {
            for (slot, value) in result.iter_mut().zip(values) {
                if known & 1 != 0 {
                    *slot = *value;
                }
                known >>= 1;
            }
        }
        result
    }

    /// Program a checked consecutive range. Identical known values stay clean.
    pub fn write(
        &mut self,
        space: RegisterSpace,
        offset: u16,
        values: &[u32],
    ) -> Result<(), StateError> {
        let offset = usize::from(offset);
        if offset
            .checked_add(values.len())
            .is_none_or(|end| end > space.len())
        {
            return Err(range_error());
        }
        self.write_validated(dense_base(space) + offset, values);
        Ok(())
    }

    #[inline]
    fn clear_indirect_user_data(&mut self, start: usize, end: usize) {
        if start < 0xd5c && end > 0xc4c {
            for (bank, first) in [0xc4c, 0xccc, 0xd4c].into_iter().enumerate() {
                let lo = start.max(first);
                let hi = end.min(first + 16);
                if lo < hi {
                    let mask = (u16::MAX >> (16 - (hi - lo))) << (lo - first);
                    self.indirect_user_data[bank] &= !mask;
                }
            }
        }
    }

    #[inline]
    fn write_validated(&mut self, start: usize, values: &[u32]) {
        if values.is_empty() {
            return;
        }
        // The range was checked before this call. Clear each intersected bank once,
        // even when the incoming value equals the tracked value.
        self.clear_indirect_user_data(start, start + values.len());
        if let &[value] = values {
            let word = start / 64;
            let bit = 1u64 << (start % 64);
            let slot = &mut self.values[start];
            let known = self.known[word];
            if known & bit == 0 || *slot != value {
                *slot = value;
                self.known[word] = known | bit;
                self.dirty[word] |= bit;
                self.dirty_summary[word / 64] |= 1 << (word % 64);
            }
            return;
        }
        self.write_validated_slice(start, values);
    }

    fn write_validated_slice(&mut self, mut start: usize, mut values: &[u32]) {
        while !values.is_empty() {
            let word = start / 64;
            let bit_offset = start % 64;
            let length = values.len().min(64 - bit_offset);
            let write_mask = (u64::MAX >> (64 - length)) << bit_offset;
            let known = self.known[word];
            let old_dirty = self.dirty[word];
            let mut dirty = old_dirty;
            let dst = &mut self.values[start..start + length];
            let src = &values[..length];
            if known & write_mask == 0 || old_dirty & write_mask == write_mask {
                dst.copy_from_slice(src);
                dirty |= write_mask;
            } else if known & write_mask != write_mask || dst != src {
                let mut bit = 1u64 << bit_offset;
                for (slot, &value) in dst.iter_mut().zip(src) {
                    if known & bit == 0 || *slot != value {
                        dirty |= bit;
                    }
                    *slot = value;
                    bit <<= 1;
                }
            }
            if known & write_mask != write_mask {
                self.known[word] = known | write_mask;
            }
            if dirty != old_dirty {
                self.dirty[word] = dirty;
                self.dirty_summary[word / 64] |= 1 << (word % 64);
            }
            start += length;
            values = &values[length..];
        }
    }

    fn write_absolute(&mut self, base: u16, values: &[u32]) -> Result<(), StateError> {
        let length = u32::try_from(values.len()).map_err(|_| range_error())?;
        let start = u32::from(base);
        let end = start.checked_add(length).ok_or_else(range_error)?;
        if values.is_empty() {
            return Ok(());
        }
        // Validate the whole contiguous range against the two adjacent pairs of
        // tracked windows (Config+Shader at 0x2000..0x3000, Context+Uconfig at
        // 0xa000..0x10000) before mutating any state.
        let dense_start = match start {
            0x2000..0x3000 => {
                if end > 0x3000 {
                    return Err(StateError::UntrackedRegister(0x3000));
                }
                (start - 0x2000) as usize
            }
            0xa000..0x1_0000 => {
                if end > 0x1_0000 {
                    return Err(StateError::UntrackedRegister(0x1_0000));
                }
                dense_base(RegisterSpace::Context) + (start - 0xa000) as usize
            }
            _ => return Err(StateError::UntrackedRegister(start)),
        };
        self.write_validated(dense_start, values);
        Ok(())
    }

    /// Apply an unpredicated packet and emit its typed diagnostic event.
    ///
    /// Use `apply_decided` after a caller has evaluated a predicated packet.
    pub fn apply<'a>(&mut self, packet: Packet<'a>) -> Result<StateEvent<'a>, StateError> {
        if packet.predicate() {
            return Err(StateError::Predicate);
        }
        self.apply_decided(packet, true)
    }

    /// Apply a packet after the caller has decided whether it executes.
    ///
    /// Skipped packets emit their decoded event without changing state. The caller
    /// must also filter `COND_EXEC` ranges and resolve unverified indexed writes before feeding
    /// subsequent packets. The event itself does not indicate the decision.
    pub fn apply_decided<'a>(
        &mut self,
        packet: Packet<'a>,
        executes: bool,
    ) -> Result<StateEvent<'a>, StateError> {
        let command = packet.decode()?;
        if executes {
            self.apply_decoded(command)?;
        }
        Ok(StateEvent {
            offset: packet.offset,
            command,
        })
    }

    /// Apply the state effects of an already decoded, executing command.
    ///
    /// The caller must resolve predicates and conditional spans before calling this method.
    /// Unsupported register selectors and ranges are rejected as for [`Self::apply_decided`].
    /// [`Decoded::Type0`] absolute writes are applied directly; callers enforcing kernel
    /// command-stream restrictions that forbid Type-0 packets must reject them before applying.
    pub fn apply_decoded(&mut self, command: Decoded<'_>) -> Result<(), StateError> {
        match command {
            Decoded::Registers(write) => {
                if write.index != 0 {
                    if self.indexed_policy == IndexedPolicy::Reject {
                        return Err(index_error(write.index));
                    }
                    let _ = register_selection(write)?;
                }
                self.write(write.space, write.offset, write.values)?;
            }
            Decoded::Type0 { base, values } => self.write_absolute(base, values)?,
            Decoded::IndexType(value) => {
                self.index.index_type = Some(value);
                self.index_dirty = true;
            }
            Decoded::IndexBase { low, high } => {
                self.index.base = Some([low, high]);
                self.index_base_writes = self.index_base_writes.wrapping_add(1);
                self.index_dirty = true;
            }
            Decoded::IndexBufferSize(value) => {
                self.index.buffer_size = Some(value);
                self.index_dirty = true;
            }
            Decoded::NumInstances(value) => {
                self.index.instances = Some(value);
                self.index_dirty = true;
            }
            Decoded::SetBase { index, address } if index & 15 == 1 => {
                self.indirect_base = (index == 1).then_some(address);
            }
            Decoded::ClearState(_) => self.invalidate_context(),
            _ => {}
        }
        Ok(())
    }

    /// Iterate all known values in one register space, in ascending offset order.
    ///
    /// The iterator includes clean registers and known zeroes; unknown values are omitted.
    #[must_use]
    pub fn known_in(&self, space: RegisterSpace) -> KnownRegisters<'_> {
        let start = dense_base(space);
        let end = start + space.len();
        KnownRegisters {
            space,
            values: &self.values[start..end],
            words: self.known[start / 64..end / 64].iter().enumerate(),
            word: 0,
            remaining: 0,
        }
    }

    /// Iterate changed known register values without allocating or scanning names.
    #[must_use]
    pub fn dirty(&self) -> DirtyRegisters<'_> {
        DirtyRegisters {
            tracker: self,
            summary_word: 0,
            dirty_words: self.dirty_summary[0],
            word: 0,
            remaining: 0,
        }
    }

    /// Acknowledge changes after the renderer consumes them.
    pub fn clear_dirty(&mut self) {
        for (summary_index, summary) in self.dirty_summary.iter_mut().enumerate() {
            let mut words = *summary;
            while words != 0 {
                let bit = words.trailing_zeros() as usize;
                words &= words - 1;
                self.dirty[summary_index * 64 + bit] = 0;
            }
            *summary = 0;
        }
        self.index_dirty = false;
    }

    /// Current explicitly programmed index and instance controls.
    #[must_use]
    pub const fn index_state(&self) -> IndexState {
        self.index
    }

    /// Last executed `SET_BASE` for the draw/dispatch indirect argument table.
    /// Raw address bits remain available for the render decoder to validate.
    #[must_use]
    pub const fn indirect_base(&self) -> Option<u64> {
        self.indirect_base
    }

    /// Record an indirect CP write whose runtime argument value is not CPU-known.
    ///
    /// `register` is a **shader-space relative dword offset** (`RegisterSpace::Shader`):
    /// VS (`0x4c..0x5c`), ES (`0xcc..0xdc`), and LS (`0x14c..0x15c`). Offsets outside
    /// those three 16-register user-data banks are ignored.
    ///
    /// This mask is tracked independently of explicit CPU register writes: [`Self::read`],
    /// [`Self::read_shader_user_data`], and [`Self::dirty`] continue returning the last
    /// explicit write, and later explicit register writes clear precisely their overwritten
    /// bits here. Consumers that need runtime indirect values must check
    /// [`Self::indirect_user_data`].
    pub fn mark_indirect_user_data(&mut self, register: u16) {
        for (bank, first) in [0x4c, 0xcc, 0x14c].into_iter().enumerate() {
            if (first..first + 16).contains(&register) {
                self.indirect_user_data[bank] |= 1 << (register - first);
            }
        }
    }

    /// Unknown indirect-written user-data masks for VS, ES and LS respectively.
    ///
    /// Tracked independently from [`Self::read`] and [`Self::dirty`]; see
    /// [`Self::mark_indirect_user_data`].
    #[must_use]
    pub const fn indirect_user_data(&self) -> [u16; 3] {
        self.indirect_user_data
    }

    /// Whether index/instance controls changed since the last acknowledgement.
    #[must_use]
    pub const fn index_dirty(&self) -> bool {
        self.index_dirty
    }

    /// How many `INDEX_BASE` packets have executed (wrapping). A consumer that remembers the
    /// count can tell whether the base was re-sent, even with the same value, since it last
    /// looked: `INDEX_BASE` shares the index dirty bit with `INDEX_TYPE` and `NUM_INSTANCES`.
    #[must_use]
    pub const fn index_base_writes(&self) -> u64 {
        self.index_base_writes
    }

    /// Wrapping revision bumped when context or all-register validity is invalidated.
    ///
    /// Dirty iteration reports only known writes; a renderer must observe this
    /// revision as well when retaining previously consumed register state.
    #[must_use]
    pub const fn invalidation_revision(&self) -> u64 {
        self.invalidation_revision
    }

    /// Drop validity rather than inventing hardware reset/default values.
    pub fn invalidate_all(&mut self) {
        self.known.fill(0);
        self.clear_dirty();
        self.index = IndexState::default();
        self.indirect_base = None;
        self.indirect_user_data = [0; 3];
        self.index_dirty = true;
        self.invalidation_revision = self.invalidation_revision.wrapping_add(1);
    }

    /// Drop context validity while preserving the other windows and CP controls.
    ///
    /// `CLEAR_STATE` uses this conservative modeled scope. Its hardware defaults
    /// and context push/pop effects remain caller responsibilities. This method
    /// does not imply reset values for any register.
    pub fn invalidate_context(&mut self) {
        let first_word = dense_base(RegisterSpace::Context) / 64;
        let last_word = (dense_base(RegisterSpace::Context) + RegisterSpace::Context.len()) / 64;
        self.known[first_word..last_word].fill(0);
        self.dirty[first_word..last_word].fill(0);
        // Context spans whole aligned summary words (register indices 0x1000..0x3000).
        self.dirty_summary[first_word / 64..last_word / 64].fill(0);
        self.invalidation_revision = self.invalidation_revision.wrapping_add(1);
    }
}

/// One changed known register, expressed in relative dword units.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RegisterChange {
    /// Register namespace.
    pub space: RegisterSpace,
    /// Dword offset relative to the space base.
    pub offset: u16,
    /// Programmed register bits.
    pub value: u32,
}

/// Sparse bitset iteration over all known registers in one space.
#[derive(Clone, Debug)]
pub struct KnownRegisters<'a> {
    space: RegisterSpace,
    values: &'a [u32],
    words: Enumerate<Iter<'a, u64>>,
    word: usize,
    remaining: u64,
}

impl Iterator for KnownRegisters<'_> {
    type Item = RegisterChange;

    fn next(&mut self) -> Option<Self::Item> {
        while self.remaining == 0 {
            let (word, &bits) = self.words.next()?;
            self.word = word;
            self.remaining = bits;
        }
        let bit = self.remaining.trailing_zeros() as usize;
        self.remaining &= self.remaining - 1;
        let offset = self.word * 64 + bit;
        // Every space is contained in WORDS, and WORDS is smaller than u16::MAX.
        #[allow(clippy::cast_possible_truncation)]
        let offset = offset as u16;
        Some(RegisterChange {
            space: self.space,
            offset,
            value: self.values[usize::from(offset)],
        })
    }
}

impl FusedIterator for KnownRegisters<'_> {}

/// Sparse bitset iteration over changed registers.
#[derive(Clone)]
pub struct DirtyRegisters<'a> {
    tracker: &'a StateTracker,
    summary_word: usize,
    dirty_words: u64,
    word: usize,
    remaining: u64,
}

impl core::fmt::Debug for DirtyRegisters<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("DirtyRegisters")
            .field("summary_word", &self.summary_word)
            .field("dirty_words", &self.dirty_words)
            .field("word", &self.word)
            .field("remaining", &self.remaining)
            .finish_non_exhaustive()
    }
}

impl Iterator for DirtyRegisters<'_> {
    type Item = RegisterChange;
    fn next(&mut self) -> Option<Self::Item> {
        while self.remaining == 0 {
            while self.dirty_words == 0 {
                if self.summary_word >= SUMMARY_WORDS {
                    return None;
                }
                self.summary_word += 1;
                self.dirty_words = *self.tracker.dirty_summary.get(self.summary_word)?;
            }
            let bit = self.dirty_words.trailing_zeros() as usize;
            self.dirty_words &= self.dirty_words - 1;
            self.word = self.summary_word * 64 + bit;
            self.remaining = self.tracker.dirty[self.word];
        }
        let bit = self.remaining.trailing_zeros() as usize;
        self.remaining &= self.remaining - 1;
        let index = self.word * 64 + bit;
        let (space, offset) = dense_address(index);
        Some(RegisterChange {
            space,
            offset,
            value: self.tracker.values[index],
        })
    }
}

impl FusedIterator for DirtyRegisters<'_> {}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::builder::CommandBuilder;
    use crate::packet::Packets;
    use proptest::prelude::*;
    use std::collections::BTreeMap;

    // The previous validated-write path, retained as an independent equivalence oracle.
    fn scalar_write_validated(state: &mut StateTracker, mut start: usize, mut values: &[u32]) {
        for index in start..start + values.len() {
            for (bank, first) in [0xc4c, 0xccc, 0xd4c].into_iter().enumerate() {
                if (first..first + 16).contains(&index) {
                    state.indirect_user_data[bank] &= !(1 << (index - first));
                }
            }
        }
        while !values.is_empty() {
            let word = start / 64;
            let bit_offset = start % 64;
            let length = values.len().min(64 - bit_offset);
            let mut known = state.known[word];
            let mut dirty = state.dirty[word];
            let mut bit = 1u64 << bit_offset;
            for (index, &value) in (start..).zip(&values[..length]) {
                if known & bit == 0 || state.values[index] != value {
                    dirty |= bit;
                }
                known |= bit;
                state.values[index] = value;
                bit <<= 1;
            }
            state.known[word] = known;
            state.dirty[word] = dirty;
            if dirty != 0 {
                state.dirty_summary[word / 64] |= 1 << (word % 64);
            }
            start += length;
            values = &values[length..];
        }
    }

    fn compare_scalar_write(
        offset: u16,
        values: &[u32],
        masks: [u16; 3],
        known: bool,
        dirty: bool,
    ) {
        let start = dense_base(RegisterSpace::Shader) + usize::from(offset);
        let mut expected = StateTracker::new();
        if known {
            scalar_write_validated(&mut expected, start, &vec![0; values.len()]);
            if !dirty {
                expected.clear_dirty();
            }
        }
        expected.indirect_user_data = masks;
        let mut actual = expected.clone();
        scalar_write_validated(&mut expected, start, values);
        assert_eq!(actual.write(RegisterSpace::Shader, offset, values), Ok(()));
        assert_eq!(actual.indirect_user_data, expected.indirect_user_data);
        assert_eq!(actual.values, expected.values);
        assert_eq!(actual.known, expected.known);
        assert_eq!(actual.dirty, expected.dirty);
        assert_eq!(actual.dirty_summary, expected.dirty_summary);
    }

    #[test]
    fn indirect_mask_range_matches_scalar_at_bank_edges() {
        for offset in [
            0, 0x4b, 0x4c, 0x5b, 0x5c, 0xcb, 0xcc, 0xdb, 0xdc, 0x14b, 0x14c, 0x15b, 0x15c, 0x300,
        ] {
            for length in [0, 1, 2, 15, 16, 17, 128, 256] {
                let values = vec![0; length];
                compare_scalar_write(offset, &values, [u16::MAX; 3], true, false);
            }
        }
    }

    #[test]
    fn validity_and_dirty_acknowledgement() {
        let mut state = StateTracker::new();
        assert_eq!(state.read(RegisterSpace::Context, 3), None);
        assert_eq!(state.write(RegisterSpace::Context, 3, &[0, 42]), Ok(()));
        assert_eq!(state.dirty().count(), 2);
        state.clear_dirty();
        assert_eq!(state.write(RegisterSpace::Context, 3, &[0, 42]), Ok(()));
        assert_eq!(state.dirty().count(), 0);
        assert_eq!(state.write(RegisterSpace::Context, 3, &[7]), Ok(()));
        assert_eq!(
            state.dirty().collect::<Vec<_>>(),
            vec![RegisterChange {
                space: RegisterSpace::Context,
                offset: 3,
                value: 7
            }]
        );
        state.invalidate_all();
        assert_eq!(state.read(RegisterSpace::Context, 3), None);
        assert_eq!(state.invalidation_revision(), 1);
    }

    #[test]
    fn shader_user_data_preserves_validity_across_boundaries() {
        let mut state = StateTracker::new();
        let words = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16];
        assert_eq!(state.write(RegisterSpace::Shader, 60, &words), Ok(()));
        assert_eq!(state.read_shader_user_data(60), words);

        state.invalidate_all();
        assert_eq!(state.write(RegisterSpace::Shader, 62, &[90, 0, 99]), Ok(()));
        assert_eq!(
            state.write(RegisterSpace::Shader, 1018, &[20, 21, 22, 23, 24, 25]),
            Ok(())
        );
        state.invalidate_context();
        let mut expected = [0; 16];
        expected[2] = 90;
        expected[4] = 99;
        assert_eq!(state.read_shader_user_data(60), expected);
        for offset in [
            0,
            47,
            48,
            49,
            59,
            60,
            63,
            64,
            79,
            80,
            1008,
            1017,
            1018,
            1023,
            1024,
            u16::MAX,
        ] {
            let expected = std::array::from_fn(|index| {
                u16::try_from(index)
                    .ok()
                    .and_then(|index| offset.checked_add(index))
                    .and_then(|index| state.read(RegisterSpace::Shader, index))
                    .unwrap_or_default()
            });
            assert_eq!(state.read_shader_user_data(offset), expected);
        }
    }

    #[test]
    fn invalid_range_is_transactional() {
        let mut state = StateTracker::new();
        assert!(state.write(RegisterSpace::Shader, 0x3ff, &[1, 2]).is_err());
        assert_eq!(state.read(RegisterSpace::Shader, 0x3ff), None);
        assert_eq!(state.dirty().count(), 0);
        assert!(state.write_absolute(0x2fff, &[1, 2]).is_err());
        assert_eq!(state.read(RegisterSpace::Shader, 0x3ff), None);
    }

    #[test]
    fn predicate_decision_and_complete_window_boundaries() -> Result<(), Box<dyn std::error::Error>>
    {
        let words = [0xc001_6901, 0x1fff, 99];
        let packet = Packets::new(&words)
            .next()
            .ok_or("missing synthetic packet")??;
        let mut state = StateTracker::new();
        assert!(matches!(state.apply(packet), Err(StateError::Predicate)));
        state.apply_decided(packet, false)?;
        assert_eq!(state.read(RegisterSpace::Context, 0x1fff), None);
        assert_eq!(state.dirty().count(), 0);
        state.apply_decided(packet, true)?;
        assert_eq!(state.read(RegisterSpace::Context, 0x1fff), Some(99));
        state.write(RegisterSpace::Uconfig, 0x3fff, &[123])?;
        assert_eq!(state.read(RegisterSpace::Uconfig, 0x3fff), Some(123));
        assert_eq!(state.dirty().count(), 2);
        assert!(state.write(RegisterSpace::Context, 0x2000, &[1]).is_err());
        assert!(state.write(RegisterSpace::Uconfig, 0x4000, &[1]).is_err());
        Ok(())
    }

    #[test]
    fn index_controls_and_clear_state_invalidation() -> Result<(), Box<dyn std::error::Error>> {
        let words = [
            0xc000_2a00,
            1,
            0xc001_2600,
            0x10,
            2,
            0xc000_1300,
            17,
            0xc000_2f00,
            3,
        ];
        let mut state = StateTracker::new();
        for packet in Packets::new(&words) {
            state.apply(packet?)?;
        }
        assert_eq!(
            state.index_state(),
            IndexState {
                index_type: Some(1),
                base: Some([0x10, 2]),
                buffer_size: Some(17),
                instances: Some(3)
            }
        );
        assert!(state.index_dirty());
        let saved_index = state.index_state();
        for space in RegisterSpace::ALL {
            state.write(space, 8, &[0xfeed_0000 | space.base()])?;
        }
        state.clear_dirty();
        assert!(!state.index_dirty());
        let clear = [0xc000_1200, 0];
        state.apply(Packets::new(&clear).next().ok_or("missing clear")??)?;
        assert_eq!(state.index_state(), saved_index);
        assert!(!state.index_dirty());
        for space in RegisterSpace::ALL {
            assert_eq!(
                state.read(space, 8),
                if space == RegisterSpace::Context {
                    None
                } else {
                    Some(0xfeed_0000 | space.base())
                }
            );
        }
        assert_eq!(state.invalidation_revision(), 1);
        Ok(())
    }

    #[test]
    fn indirect_base_follows_executed_selector_one_and_survives_clear_state() {
        let words = [0xc002_1101, 1, 0x1000, 2];
        let packet = Packets::new(&words).next().unwrap().unwrap();
        let mut state = StateTracker::new();
        state.apply_decided(packet, false).unwrap();
        assert_eq!(state.indirect_base(), None);
        state.apply_decided(packet, true).unwrap();
        assert_eq!(state.indirect_base(), Some(0x2_0000_1000));
        let other = [0xc002_1100, 2, 0x2000, 0];
        state
            .apply(Packets::new(&other).next().unwrap().unwrap())
            .unwrap();
        state.invalidate_context();
        assert_eq!(state.indirect_base(), Some(0x2_0000_1000));
        let malformed = [0xc002_1100, 0x101, 0x2000, 0];
        state
            .apply(Packets::new(&malformed).next().unwrap().unwrap())
            .unwrap();
        assert_eq!(state.indirect_base(), None);
        state.invalidate_all();
        assert_eq!(state.indirect_base(), None);
    }

    #[test]
    fn documented_selectors_write_named_targets_and_remain_in_events()
    -> Result<(), Box<dyn std::error::Error>> {
        let words = [0xc001_7900, 0x1000_0242, 4, 0xc001_6900, 0x1000_02aa, 0x100];
        let mut state = StateTracker::new();
        let mut strict = StateTracker::with_indexed_policy(IndexedPolicy::Reject);
        let selections = [
            RegisterSelection::PrimitiveType,
            RegisterSelection::IaMultiVgtParam,
        ];
        for (packet, expected) in Packets::new(&words).zip(selections) {
            let packet = packet?;
            assert!(matches!(
                strict.apply(packet),
                Err(StateError::IndexedWrite(1))
            ));
            let event = state.apply(packet)?;
            assert_eq!(event.register_selection()?, Some(expected));
            let Decoded::Registers(write) = event.command else {
                return Err("expected register event".into());
            };
            assert_eq!(write.index, 1);
            assert_eq!(write.control >> 28, 1);
        }
        assert_eq!(state.read(RegisterSpace::Uconfig, 0x242), Some(4));
        assert_eq!(state.read(RegisterSpace::Context, 0x2aa), Some(0x100));
        assert_eq!(strict.dirty().count(), 0);
        Ok(())
    }

    #[test]
    fn unverified_selectors_and_targets_are_transactional() -> Result<(), Box<dyn std::error::Error>>
    {
        let mut state = StateTracker::new();
        state.write(RegisterSpace::Context, 0x2aa, &[77])?;
        state.clear_dirty();
        for words in [
            &[0xc001_6900, 0x2000_02aa, 3][..],
            &[0xc001_7900, 0x1000_0243, 4][..],
            &[0xc001_7600, 0x1000_0000, 5][..],
            &[0xc002_6900, 0x1000_02aa, 6, 7][..],
        ] {
            let packet = Packets::new(words)
                .next()
                .ok_or("missing register packet")??;
            assert!(matches!(
                state.apply(packet),
                Err(StateError::IndexedWrite(_) | StateError::IndexedTarget { .. })
            ));
            assert_eq!(state.read(RegisterSpace::Context, 0x2aa), Some(77));
            assert_eq!(state.dirty().count(), 0);
            let event = state.apply_decided(packet, false)?;
            assert!(event.register_selection().is_err());
        }
        Ok(())
    }

    #[test]
    fn dirty_summary_crosses_words_and_preserves_other_spaces_on_invalidation()
    -> Result<(), StateError> {
        let mut state = StateTracker::new();
        state.write(RegisterSpace::Config, 63, &[1, 2])?;
        state.write(RegisterSpace::Shader, 1023, &[3])?;
        state.write(RegisterSpace::Context, 4095, &[4, 5])?;
        state.write(RegisterSpace::Uconfig, 16383, &[6])?;
        assert_eq!(
            state
                .dirty_summary
                .iter()
                .map(|word| word.count_ones())
                .sum::<u32>(),
            6
        );
        state.invalidate_context();
        assert_eq!(
            state.dirty().map(|change| change.value).collect::<Vec<_>>(),
            vec![1, 2, 3, 6]
        );
        assert_eq!(
            state
                .dirty_summary
                .iter()
                .map(|word| word.count_ones())
                .sum::<u32>(),
            4
        );
        let snapshot = state.clone();
        state.clear_dirty();
        assert_eq!(state.dirty_summary, [0; SUMMARY_WORDS]);
        assert!(state.dirty.iter().all(|word| *word == 0));
        assert_eq!(snapshot.dirty().count(), 4);
        let mut dirty = state.dirty();
        assert!(dirty.next().is_none());
        assert!(dirty.next().is_none());
        state.write(RegisterSpace::Context, 4095, &[4, 5])?;
        assert_eq!(state.dirty().count(), 2);
        Ok(())
    }

    #[test]
    fn skipped_clear_and_index_controls_preserve_state() -> Result<(), Box<dyn std::error::Error>> {
        let mut state = StateTracker::new();
        state.write(RegisterSpace::Context, 7, &[123])?;
        state.index.instances = Some(9);
        state.clear_dirty();
        for words in [[0xc000_1201, 0], [0xc000_2f01, 42]] {
            let packet = Packets::new(&words)
                .next()
                .ok_or("missing control packet")??;
            state.apply_decided(packet, false)?;
        }
        assert_eq!(state.read(RegisterSpace::Context, 7), Some(123));
        assert_eq!(state.index_state().instances, Some(9));
        assert!(!state.index_dirty());
        assert_eq!(state.invalidation_revision(), 0);
        assert_eq!(state.dirty().count(), 0);
        Ok(())
    }

    #[test]
    fn executed_index_base_packets_are_counted_whatever_their_value()
    -> Result<(), Box<dyn std::error::Error>> {
        let words = [0xc001_2600, 0x10, 2];
        let packet = Packets::new(&words).next().ok_or("missing INDEX_BASE")??;
        let mut state = StateTracker::new();
        assert_eq!(state.index_base_writes(), 0);
        state.apply(packet)?;
        state.clear_dirty();
        // A same-value re-send is a write the value cannot show.
        state.apply(packet)?;
        assert_eq!(state.index_base_writes(), 2);
        assert_eq!(state.index_state().base, Some([0x10, 2]));
        // A predicated-off packet did not execute.
        state.apply_decided(packet, false)?;
        assert_eq!(state.index_base_writes(), 2);
        // Other index controls are not INDEX_BASE writes, though they share the dirty bit.
        let instances = [0xc000_2f00, 3];
        state.apply(
            Packets::new(&instances)
                .next()
                .ok_or("missing NUM_INSTANCES")??,
        )?;
        assert!(state.index_dirty());
        assert_eq!(state.index_base_writes(), 2);
        Ok(())
    }

    #[test]
    fn absolute_type_zero_crosses_contiguous_spaces_only() -> Result<(), StateError> {
        let mut state = StateTracker::new();
        state.write_absolute(0x2bff, &[1, 2])?;
        assert_eq!(state.read(RegisterSpace::Config, 0xbff), Some(1));
        assert_eq!(state.read(RegisterSpace::Shader, 0), Some(2));
        state.write_absolute(0xbfff, &[10, 20])?;
        assert_eq!(state.read(RegisterSpace::Context, 0x1fff), Some(10));
        assert_eq!(state.read(RegisterSpace::Uconfig, 0), Some(20));
        state.clear_dirty();
        assert!(matches!(
            state.write_absolute(0x1fff, &[1]),
            Err(StateError::UntrackedRegister(0x1fff))
        ));
        assert!(matches!(
            state.write_absolute(0x2fff, &[3, 4]),
            Err(StateError::UntrackedRegister(0x3000))
        ));
        assert!(matches!(
            state.write_absolute(0x9fff, &[5, 6]),
            Err(StateError::UntrackedRegister(0x9fff))
        ));
        assert!(matches!(
            state.write_absolute(0xffff, &[7, 8]),
            Err(StateError::UntrackedRegister(0x1_0000))
        ));
        assert_eq!(state.read(RegisterSpace::Shader, 0x3ff), None);
        assert_eq!(state.read(RegisterSpace::Uconfig, 0x3fff), None);
        assert_eq!(state.dirty().count(), 0);
        Ok(())
    }

    #[test]
    fn debug_output_is_compact_and_iterators_clone() -> Result<(), StateError> {
        let mut state = StateTracker::new();
        state.write(RegisterSpace::Context, 10, &[0x1234, 0x5678])?;
        assert!(format!("{state:?}").len() < 1024);
        let dirty = state.dirty();
        assert!(format!("{dirty:?}").len() < 1024);
        assert_eq!(dirty.clone().collect::<Vec<_>>(), dirty.collect::<Vec<_>>());
        let known = state.known_in(RegisterSpace::Context);
        assert_eq!(known.clone().collect::<Vec<_>>(), known.collect::<Vec<_>>());
        Ok(())
    }

    proptest! {
        #![proptest_config(ProptestConfig {
            rng_seed: proptest::test_runner::RngSeed::Fixed(0x504d_3407),
            ..ProptestConfig::default()
        })]

        #[test]
        fn indirect_mask_ranges_match_scalar(
            offset in 0u16..=0x300,
            values in prop::collection::vec(0u32..4, 0..=256),
            masks in any::<[u16; 3]>(),
            known in any::<bool>(),
            dirty in any::<bool>(),
        ) {
            compare_scalar_write(offset, &values, masks, known, dirty);
        }

        #[test]
        fn tracker_values_and_dirty_match_reference(
            actions in prop::collection::vec((0u8..7, 0usize..4, 0usize..16384, prop::collection::vec(any::<u32>(), 1..32), any::<bool>()), 0..80)
        ) {
            let spaces = [RegisterSpace::Config, RegisterSpace::Shader, RegisterSpace::Context, RegisterSpace::Uconfig];
            let mut model = vec![None; WORDS];
            let mut changed = BTreeMap::new();
            let mut revision = 0_u64;
            let mut state = StateTracker::new();
            for (action, space_index, raw_offset, values, executes) in actions {
                if action == 3 {
                    state.clear_dirty();
                    changed.clear();
                } else if action == 4 {
                    state.invalidate_all();
                    model.fill(None);
                    changed.clear();
                    revision += 1;
                } else if action == 5 {
                    let mut storage = [0; 2];
                    let mut builder = CommandBuilder::new(&mut storage);
                    prop_assert!(builder.push_type3(0x12, crate::builder::PacketFlags::default(), &[0]).is_ok());
                    let packet = Packets::new(builder.words()).next().ok_or_else(|| TestCaseError::fail("missing clear packet"))?
                        .map_err(|error| TestCaseError::fail(error.to_string()))?;
                    prop_assert!(state.apply_decided(packet, executes).is_ok());
                    if executes {
                        let first = dense_base(RegisterSpace::Context);
                        let end = first + RegisterSpace::Context.len();
                        model[first..end].fill(None);
                        changed.retain(|_, change: &mut RegisterChange| change.space != RegisterSpace::Context);
                        revision += 1;
                    }
                } else {
                    let space = spaces[space_index];
                    let offset = raw_offset % (space.len() - values.len() + 1);
                    let offset16 = u16::try_from(offset).map_err(|error| TestCaseError::fail(error.to_string()))?;
                    let mut storage = [0; 34];
                    let mut builder = CommandBuilder::new(&mut storage);
                    let (write_space, write_offset, write_values) = if action == 6 {
                        let (selected_space, selected_offset) = if space_index.is_multiple_of(2) {
                            (RegisterSpace::Uconfig, 0x242_u16)
                        } else { (RegisterSpace::Context, 0x2aa_u16) };
                        let body = [0x1000_0000 | u32::from(selected_offset), values[0]];
                        let opcode = if selected_space == RegisterSpace::Uconfig { 0x79 } else { 0x69 };
                        prop_assert!(builder.push_type3(opcode, crate::builder::PacketFlags::default(), &body).is_ok());
                        (selected_space, selected_offset, &values[..1])
                    } else {
                        prop_assert!(builder.set_registers(space, offset16, &values).is_ok());
                        (space, offset16, &values[..])
                    };
                    let packet = Packets::new(builder.words()).next().ok_or_else(|| TestCaseError::fail("missing register packet"))?
                        .map_err(|error| TestCaseError::fail(error.to_string()))?;
                    prop_assert!(state.apply_decided(packet, executes).is_ok());
                    if executes {
                        let start = dense_base(write_space) + usize::from(write_offset);
                        for (index, &value) in write_values.iter().enumerate() {
                            let dense = start + index;
                            let offset = usize::from(write_offset) + index;
                            let offset = u16::try_from(offset).map_err(|error| TestCaseError::fail(error.to_string()))?;
                            if model[dense] != Some(value) || changed.contains_key(&dense) {
                                changed.insert(dense, RegisterChange { space: write_space, offset, value });
                            }
                            model[dense] = Some(value);
                        }
                    }
                }
                let expected = changed.values().copied().collect::<Vec<_>>();
                prop_assert_eq!(state.dirty().collect::<Vec<_>>(), expected);
                prop_assert_eq!(state.invalidation_revision(), revision);
            }
            for space in spaces {
                for offset in 0..space.len() {
                    let offset16 = u16::try_from(offset).map_err(|error| TestCaseError::fail(error.to_string()))?;
                    prop_assert_eq!(state.read(space, offset16), model[dense_base(space) + offset]);
                }
            }
        }

        #[test]
        fn arbitrary_packet_state_never_panics(words in prop::collection::vec(any::<u32>(), 0..400)) {
            let mut state = StateTracker::new();
            for packet in Packets::new(&words).flatten() { let _ = state.apply(packet); }
        }
    }
}
