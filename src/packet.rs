//! Borrowed PM4 packets and documented gfx7 payload views.
//!
//! All offsets are measured in dwords. Packet framing and payload interpretation
//! are separate: an unfamiliar opcode remains a lossless borrowed packet.

use core::iter::FusedIterator;

use thiserror::Error;

use crate::registers::RegisterSpace;

macro_rules! opcodes {
    ($($name:ident = $value:literal, $doc:literal;)+) => {
        /// Type-3 operations whose numeric identity is known on gfx7.
        #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
        #[repr(u8)]
        #[non_exhaustive]
        pub enum Opcode {
            $(#[doc = $doc] $name = $value,)+
        }

        impl Opcode {
            /// All operations decoded by this gfx7 front end, in wire-number order.
            pub const ALL: &'static [Self] = &[$(Self::$name,)+];

            /// Returns the encoded eight-bit operation number.
            #[must_use]
            pub const fn value(self) -> u8 {
                self as u8
            }

            /// Resolves a gfx7 operation number; newer operations stay unknown.
            #[must_use]
            pub const fn from_raw(value: u8) -> Option<Self> {
                match value {
                    $($value => Some(Self::$name),)+
                    _ => None,
                }
            }
        }
    };
}

opcodes! {
    Nop = 0x10, "Skips embedded dwords.";
    SetBase = 0x11, "Sets an indirect argument or other indexed base.";
    ClearState = 0x12, "Controls the hardware clear-state context.";
    IndexBufferSize = 0x13, "Sets the bounded index-buffer element count.";
    DispatchDirect = 0x15, "Dispatches explicit compute dimensions.";
    DispatchIndirect = 0x16, "Dispatches dimensions from indirect arguments.";
    AtomicGds = 0x1d, "Performs a command-processor atomic operation on GDS.";
    SetPredication = 0x20, "Controls predicate state.";
    CondExec = 0x22, "Conditionally executes subsequent packets.";
    DrawIndirect = 0x24, "Draws from non-indexed indirect arguments.";
    DrawIndexIndirect = 0x25, "Draws from indexed indirect arguments.";
    IndexBase = 0x26, "Sets the index-buffer base encoding.";
    DrawIndex2 = 0x27, "Draws from an explicitly bounded index buffer.";
    ContextControl = 0x28, "Controls register shadow loading and storing.";
    IndexType = 0x2a, "Sets index width and byte-swap control.";
    DrawIndirectMulti = 0x2c, "Draws multiple non-indexed indirect records.";
    DrawIndexAuto = 0x2d, "Draws with generated indices.";
    NumInstances = 0x2f, "Sets the instance count.";
    DrawIndexMultiAuto = 0x30, "Issues repeated generated-index draws.";
    IndirectBufferConst = 0x33, "Fetches a constant-engine indirect buffer.";
    DrawIndexOffset2 = 0x35, "Draws from a bounded buffer with an index offset.";
    WriteData = 0x37, "Writes embedded data to a selected destination.";
    DrawIndexIndirectMulti = 0x38, "Draws multiple indexed indirect records.";
    WaitRegMem = 0x3c, "Waits for a register or memory comparison.";
    IndirectBuffer = 0x3f, "Fetches a draw-engine indirect buffer.";
    CopyData = 0x40, "Copies one or two dwords between selected endpoints.";
    PfpSyncMe = 0x42, "Orders the prefetch parser behind the micro-engine.";
    SurfaceSync = 0x43, "Requests cache/coherency synchronization.";
    EventWrite = 0x46, "Emits a pipeline event, optionally to memory.";
    EventWriteEop = 0x47, "Emits an end-of-pipe event and optional fence.";
    EventWriteEos = 0x48, "Emits an end-of-shader event and optional fence.";
    ReleaseMem = 0x49, "Emits a gfx7 compute-ring completion and memory-release operation.";
    PreambleControl = 0x4a, "Marks a preamble or clear-state initialization boundary.";
    DmaData = 0x50, "Performs a gfx7 CP DMA operation.";
    AcquireMem = 0x58, "Acquires memory through coherency actions.";
    SetConfigReg = 0x68, "Writes consecutive configuration registers.";
    SetContextReg = 0x69, "Writes consecutive context registers.";
    SetShReg = 0x76, "Writes consecutive shader registers.";
    SetUconfigReg = 0x79, "Writes consecutive user-configuration registers.";
    LoadConstRam = 0x80, "Loads the constant-engine RAM from memory.";
    WriteConstRam = 0x81, "Writes embedded data to constant-engine RAM.";
    DumpConstRam = 0x83, "Copies constant-engine RAM to memory.";
    IncrementCeCounter = 0x84, "Increments the constant-engine counter.";
    IncrementDeCounter = 0x85, "Increments the draw-engine counter.";
    WaitOnCeCounter = 0x86, "Waits for the constant-engine counter.";
    WaitOnDeCounterDiff = 0x88, "Waits for the constant/draw counter difference.";
    SwitchBuffer = 0x8b, "Switches the command processor's draw/constant buffer state.";
}

/// Shader pipeline selected by a type-3 header.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum ShaderType {
    /// Graphics pipeline.
    Graphics,
    /// Compute pipeline.
    Compute,
}

/// Decoded PM4 header fields; the original word lives in [`Packet::raw_header`].
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[non_exhaustive]
pub enum Header {
    /// Consecutive absolute-register writes.
    Type0 {
        /// Absolute starting register in dword units.
        base: u16,
        /// Number of payload dwords, including the header count's implied one.
        count: usize,
    },
    /// One-dword filler packet; reserved bits have no payload meaning.
    Type2,
    /// Operation with an opcode-specific payload.
    ///
    /// Reserved Type-3 header bits 7:2 are omitted here and preserved in
    /// [`Packet::raw_header`].
    Type3 {
        /// Raw eight-bit operation number.
        opcode: u8,
        /// Whether execution depends on the current predicate.
        predicate: bool,
        /// Shader pipeline selected by header bit one.
        shader_type: ShaderType,
    },
}

impl Header {
    /// Returns whether this packet requires predicate evaluation.
    #[must_use]
    pub const fn is_predicated(self) -> bool {
        matches!(
            self,
            Self::Type3 {
                predicate: true,
                ..
            }
        )
    }
}

/// A zero-copy framed command, with diagnostic location and exact raw contents.
///
/// Obtain packets through [`Packets`], which validates framing before exposing
/// these borrowed views. External callers cannot construct unchecked packets.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Packet<'a> {
    /// Header offset in the containing command buffer, in dwords.
    pub(crate) offset: usize,
    /// Original header word, including reserved bits.
    pub(crate) raw_header: u32,
    /// Fields that determine packet framing.
    pub(crate) header: Header,
    /// Payload borrowed from the caller's buffer.
    pub(crate) payload: &'a [u32],
}

/// Framing failure in an untrusted command buffer.
#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
#[non_exhaustive]
pub enum ParseError {
    /// Type one is unsupported by the documented PM4 format.
    #[error("unsupported PM4 packet type at dword {offset}: {header:#010x}")]
    UnsupportedType {
        /// Header offset in dwords.
        offset: usize,
        /// Original header word.
        header: u32,
    },
    /// A header's advertised payload extends past the command buffer.
    #[error(
        "truncated PM4 packet at dword {offset}: needs {expected_dwords} payload dwords, has {available_dwords}"
    )]
    Truncated {
        /// Header offset in dwords.
        offset: usize,
        /// Advertised payload length.
        expected_dwords: usize,
        /// Available payload length.
        available_dwords: usize,
    },
}

/// Fused iterator over a dword command buffer; no allocation or payload copying.
#[derive(Clone, Debug)]
pub struct Packets<'a> {
    words: &'a [u32],
    offset: usize,
    failed: bool,
}

impl<'a> Packets<'a> {
    /// Begins framing at the first dword of `words`.
    #[must_use]
    pub const fn new(words: &'a [u32]) -> Self {
        Self {
            words,
            offset: 0,
            failed: false,
        }
    }

    /// Returns the offset of the next header, in dwords.
    #[must_use]
    pub const fn position(&self) -> usize {
        self.offset
    }
}

impl<'a> Packet<'a> {
    #[inline]
    pub(crate) fn frame_at(words: &'a [u32], offset: usize) -> Option<Result<Self, ParseError>> {
        let (&raw_header, remaining) = words.get(offset..)?.split_first()?;
        Some(Self::frame(remaining, offset, raw_header))
    }

    #[inline]
    fn frame(remaining: &'a [u32], offset: usize, raw_header: u32) -> Result<Self, ParseError> {
        let count = ((raw_header >> 16) & 0x3fff) as usize + 1;
        let (header, payload_len) = match raw_header >> 30 {
            0 => (
                Header::Type0 {
                    base: low_u16(raw_header),
                    count,
                },
                count,
            ),
            2 => (Header::Type2, 0),
            3 => (
                Header::Type3 {
                    opcode: raw_header.to_le_bytes()[1],
                    predicate: raw_header & 1 != 0,
                    shader_type: if raw_header & 2 == 0 {
                        ShaderType::Graphics
                    } else {
                        ShaderType::Compute
                    },
                },
                if raw_header == 0xffff_1000 { 0 } else { count },
            ),
            _ => {
                return Err(ParseError::UnsupportedType {
                    offset,
                    header: raw_header,
                });
            }
        };
        let payload = remaining.get(..payload_len).ok_or(ParseError::Truncated {
            offset,
            expected_dwords: payload_len,
            available_dwords: remaining.len(),
        })?;
        Ok(Self {
            offset,
            raw_header,
            header,
            payload,
        })
    }
}

impl<'a> Iterator for Packets<'a> {
    type Item = Result<Packet<'a>, ParseError>;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        if self.failed {
            return None;
        }
        let packet = Packet::frame_at(self.words, self.offset)?;
        match packet {
            Ok(packet) => self.offset += packet.dwords(),
            Err(_) => self.failed = true,
        }
        Some(packet)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (
            0,
            Some(if self.failed {
                0
            } else {
                self.words.len() - self.offset
            }),
        )
    }
}

impl FusedIterator for Packets<'_> {}

/// Decoding failure for a recognized PM4 operation.
#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
#[non_exhaustive]
pub enum DecodeError {
    /// A known operation requires execution state this front end cannot model.
    #[error("unsupported PM4 opcode {opcode:#04x} at dword {offset}: {reason}")]
    UnsupportedOperation {
        /// Header offset in dwords.
        offset: usize,
        /// Publicly identified operation number.
        opcode: u8,
        /// Operation name and the missing execution contract.
        reason: &'static str,
    },
    /// A fixed-size documented payload does not have its required size.
    #[error(
        "PM4 opcode {opcode:#04x} at dword {offset} needs exactly {expected} payload words, has {actual}"
    )]
    WrongLength {
        /// Header offset in dwords.
        offset: usize,
        /// Raw operation number.
        opcode: u8,
        /// Required payload length.
        expected: usize,
        /// Actual payload length.
        actual: usize,
    },
    /// A documented payload with multiple fixed forms does not match any accepted length.
    #[error(
        "PM4 opcode {opcode:#04x} at dword {offset} needs one of {expected:?} payload words, has {actual}"
    )]
    ExpectedOneOf {
        /// Header offset in dwords.
        offset: usize,
        /// Raw operation number.
        opcode: u8,
        /// Accepted payload lengths in ascending order.
        expected: &'static [usize],
        /// Actual payload length.
        actual: usize,
    },
    /// A variable-size payload omits required prefix words.
    #[error(
        "PM4 opcode {opcode:#04x} at dword {offset} needs at least {minimum} payload words, has {actual}"
    )]
    TooShort {
        /// Header offset in dwords.
        offset: usize,
        /// Raw operation number.
        opcode: u8,
        /// Required prefix plus minimum data length.
        minimum: usize,
        /// Actual payload length.
        actual: usize,
    },
}

/// Borrowed consecutive register writes; offsets are relative to `space`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RegisterWrites<'a> {
    /// Register address space.
    pub space: RegisterSpace,
    /// Starting register offset in dwords.
    pub offset: u16,
    /// Selector nibble in the gfx7 SET packet offset word.
    pub index: u8,
    /// Original offset/control word, including every reserved bit.
    pub control: u32,
    /// Consecutive register values.
    pub values: &'a [u32],
}

/// Draw arguments; the initiator remains raw for register-field interpretation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Draw {
    /// Generated-index draw.
    Auto {
        /// Number of generated indices.
        index_count: u32,
        /// VGT draw initiator value.
        initiator: u32,
    },
    /// Explicit bounded-index-buffer draw.
    Indexed {
        /// Maximum index count before out-of-bounds access.
        max_size: u32,
        /// Original lower index-base encoding.
        base_low: u32,
        /// Original upper index-base encoding.
        base_high: u32,
        /// Number of indices to consume.
        index_count: u32,
        /// VGT draw initiator value.
        initiator: u32,
    },
    /// Bounded draw using the previously selected index base and width.
    IndexedOffset {
        /// Maximum available index count.
        max_size: u32,
        /// Starting index number, rather than a byte offset.
        index_offset: u32,
        /// Number of indices to consume.
        index_count: u32,
        /// VGT draw initiator value.
        initiator: u32,
    },
    /// Indirect argument draw.
    Indirect {
        /// Whether the argument record is indexed.
        indexed: bool,
        /// Byte offset from the previously selected indirect argument base.
        data_offset: u32,
        /// Original base-vertex user-data register word, including reserved bits.
        base_vertex_register: u32,
        /// Original start-instance user-data register word, including reserved bits.
        start_instance_register: u32,
        /// VGT draw initiator value.
        initiator: u32,
    },
    /// Multi-indirect draw (nine-dword form with draw-index control and count buffer);
    /// execution support depends on command-processor firmware.
    IndirectMulti {
        /// Whether records contain indexed arguments.
        indexed: bool,
        /// Byte offset into the previously selected argument base.
        data_offset: u32,
        /// Original base-vertex user-data register word, including reserved bits.
        base_vertex_register: u32,
        /// Original start-instance user-data register word, including reserved bits.
        start_instance_register: u32,
        /// Original draw-index register and enable/control word.
        draw_index_control: u32,
        /// Maximum number of draw argument records.
        draw_count: u32,
        /// Original optional count-buffer address pair.
        count_address: u64,
        /// Distance between argument records in bytes.
        stride: u32,
        /// Original VGT draw initiator.
        initiator: u32,
    },
    /// Original six-dword gfx7 multi-indirect draw without draw-index control or count buffer.
    IndirectMultiLegacy {
        /// Whether records contain indexed arguments.
        indexed: bool,
        /// Byte offset into the previously selected argument base.
        data_offset: u32,
        /// Original base-vertex user-data register word, including reserved bits.
        base_vertex_register: u32,
        /// Original start-instance user-data register word, including reserved bits.
        start_instance_register: u32,
        /// Number of draw argument records.
        draw_count: u32,
        /// Distance between argument records in bytes.
        stride: u32,
        /// Original VGT draw initiator.
        initiator: u32,
    },
    /// Repeated generated-index primitive draws.
    MultiAuto {
        /// Number of primitives.
        primitive_count: u32,
        /// Original VGT draw initiator.
        initiator: u32,
        /// Packed index offset, primitive type and generated index count.
        control: u32,
    },
}

/// Compute launch arguments.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Dispatch {
    /// Explicit dispatch dimensions.
    Direct {
        /// X dimension.
        x: u32,
        /// Y dimension.
        y: u32,
        /// Z dimension.
        z: u32,
        /// Compute dispatch initiator.
        initiator: u32,
    },
    /// Dispatch dimensions read from the argument buffer.
    Indirect {
        /// Byte offset in the argument buffer.
        data_offset: u32,
        /// Compute dispatch initiator.
        initiator: u32,
    },
}

/// Raw command-processor GDS atomic controls and operands (AMD SI guide section 2.8.2).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AtomicGds {
    /// DS opcode, return width and repeat/complete controls.
    pub control: u32,
    /// Auto-increment and domain-mode controls.
    pub atom_control: u32,
    /// GDS byte-window base.
    pub base: u32,
    /// GDS byte-window extent.
    pub size: u32,
    /// Paired-operation byte-offset controls.
    pub offsets: u32,
    /// Destination byte offset in the selected GDS window.
    pub destination: u32,
    /// Two 64-bit source operands in little-endian dword order.
    pub source: [u32; 4],
}

/// An indirect-buffer jump or call; raw controls remain available to the caller.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct IndirectBuffer {
    /// Dword-aligned 48-bit GPU byte address.
    pub address: u64,
    /// Buffer size in dwords, taken from bits zero through nineteen.
    pub dwords: u32,
    /// Whether the buffer replaces the containing stream instead of returning.
    pub chain: bool,
    /// Whether this buffer executes on the constant engine.
    pub constant_engine: bool,
    /// Complete control word, including valid/pre-enable and VMID fields.
    pub control: u32,
    /// Complete low address word, including swap bits.
    pub base_low: u32,
    /// Complete high address word, including reserved bits.
    pub base_high: u32,
}

impl IndirectBuffer {
    /// Returns the gfx7 VALID bit; policy belongs to the memory walker.
    #[must_use]
    pub const fn valid(self) -> bool {
        self.control & (1 << 23) != 0
    }

    /// Returns the address word's two-bit swap mode.
    #[must_use]
    pub const fn swap_mode(self) -> u8 {
        (self.base_low & 3) as u8
    }
}

/// Pipeline event with an optional sample destination.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct EventWrite {
    /// Original event-control word.
    pub control: u32,
    /// Original optional destination pair, preserving address and reserved bits.
    pub address: Option<u64>,
}

impl EventWrite {
    /// Returns the six-bit VGT event type.
    #[must_use]
    pub const fn event_type(self) -> u8 {
        (self.control & 0x3f) as u8
    }

    /// Returns the four-bit CP event index.
    #[must_use]
    pub const fn event_index(self) -> u8 {
        ((self.control >> 8) & 0xf) as u8
    }
}

/// Engine completion point of a fence/event operation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FenceKind {
    /// Completion at the end of the graphics pipeline.
    EndOfPipe,
    /// Completion at the end of shader execution.
    EndOfShader,
}

/// Fence/event fields without assuming that `DATA_SEL` requests an actual write.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Fence {
    /// End-of-pipe or end-of-shader completion.
    pub kind: FenceKind,
    /// Original event word, including cache actions.
    pub event_control: u32,
    /// Original address-high/control word, including data and interrupt selectors.
    pub address_control: u32,
    /// Original low word and the control word's sixteen address bits.
    pub address: u64,
    /// Embedded data, or EOS command/data encoding, retained without side effects.
    pub data: u64,
}

/// gfx7 compute-ring release/completion operation.
///
/// Controls are preserved independently of the address, unlike `EVENT_WRITE_EOP`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ReleaseMem {
    /// Original event/cache-action word.
    pub event_control: u32,
    /// Original data, interrupt and destination selector word.
    pub selection_control: u32,
    /// Original destination address pair.
    pub address: u64,
    /// Original data pair; interpretation depends on the data selector.
    pub data: u64,
}

/// `WAIT_REG_MEM` comparison arguments; control semantics are not executed here.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct WaitRegMem {
    /// Function, space, engine and reserved control bits.
    pub control: u32,
    /// Original address/register low word.
    pub address_low: u32,
    /// Original high word, including mode-dependent reserved bits.
    pub address_high: u32,
    /// Value compared with the masked source.
    pub reference: u32,
    /// Bit mask applied to the fetched value.
    pub mask: u32,
    /// Original polling interval word.
    pub poll_interval: u32,
}

/// Embedded `WRITE_DATA` payload.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct WriteData<'a> {
    /// Engine/destination selector and write-confirm controls.
    pub control: u32,
    /// Destination low word; interpretation depends on the selector.
    pub destination_low: u32,
    /// Destination high word.
    pub destination_high: u32,
    /// Dwords to write, borrowed from the command buffer.
    pub values: &'a [u32],
}

/// gfx7 `DMA_DATA` source, destination and command encodings.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DmaData {
    /// Engine, synchronization, cache policies and source/destination selectors.
    pub control: u32,
    /// Raw source pair; may encode an immediate rather than a memory address.
    pub source: u64,
    /// Raw destination pair; memory/register interpretation is control-dependent.
    pub destination: u64,
    /// Byte count, address-space, increment, swap and wait controls.
    pub command: u32,
}

impl DmaData {
    /// Returns the gfx7 command's twenty-one-bit byte count.
    #[must_use]
    pub const fn byte_count(self) -> u32 {
        self.command & 0x1f_ffff
    }
}

/// `COPY_DATA` endpoint encodings.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CopyData {
    /// Endpoint selectors, width, engine and write-confirm controls.
    pub control: u32,
    /// Raw source pair; may be a register, immediate or memory address.
    pub source: u64,
    /// Raw destination pair; interpretation depends on `control`.
    pub destination: u64,
}

/// Legacy gfx7 surface-coherency operation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SurfaceSync {
    /// Raw coherency action mask.
    pub control: u32,
    /// Size encoded in 256-byte blocks.
    pub size_blocks: u32,
    /// Base encoded in 256-byte blocks.
    pub base_blocks: u32,
    /// Raw polling interval.
    pub poll_interval: u32,
}

/// gfx7 memory-acquire payload, preserving hardware coherency units.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AcquireMem {
    /// Raw coherency/engine controls.
    pub control: u32,
    /// Low size word in hardware coherency units.
    pub size_low: u32,
    /// High size/control word.
    pub size_high: u32,
    /// Low base word in hardware coherency units.
    pub base_low: u32,
    /// High base/control word.
    pub base_high: u32,
    /// Raw polling interval word.
    pub poll_interval: u32,
}

/// Counter engine selected by a constant-engine packet.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CounterEngine {
    /// Constant engine.
    Constant,
    /// Draw engine.
    Draw,
}

/// Constant-engine operations; RAM offsets preserve their original units.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum ConstantEngine<'a> {
    /// Embedded data upload.
    Write {
        /// Original RAM offset word.
        offset: u32,
        /// Borrowed embedded dwords.
        values: &'a [u32],
    },
    /// Constant RAM download to memory.
    Dump {
        /// Original RAM byte offset word.
        offset: u32,
        /// Original number-of-dwords word.
        dwords: u32,
        /// Raw 64-bit destination byte address.
        address: u64,
    },
    /// Constant RAM upload from memory.
    Load {
        /// Raw 64-bit source byte address.
        address: u64,
        /// Original number-of-dwords word.
        dwords: u32,
        /// Original RAM byte offset word.
        offset: u32,
    },
    /// Engine-counter increment.
    Increment {
        /// Counter engine.
        engine: CounterEngine,
        /// Complete dummy/control word.
        control: u32,
    },
    /// Wait for the constant-engine counter.
    Wait {
        /// Complete control word.
        control: u32,
    },
    /// Wait until the constant/draw counter difference is less than the threshold.
    WaitOnDrawDifference {
        /// Original unsigned difference threshold word.
        difference: u32,
    },
}

/// Typed payload interpretation, independent of execution and synchronization.
///
/// Every decoded payload word and documented control field is preserved. Reserved
/// header bits (Type-2 pad bits 29:0 and Type-3 header bits 7:2) live on
/// [`Packet::raw_header`] rather than in this view.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Decoded<'a> {
    /// Absolute-register writes from a type-zero packet.
    Type0 {
        /// Absolute starting register address in dwords.
        base: u16,
        /// Borrowed consecutive register values.
        values: &'a [u32],
    },
    /// Header-only type-two filler.
    Type2,
    /// Space-relative register writes.
    Registers(RegisterWrites<'a>),
    /// Draw arguments.
    Draw(Draw),
    /// Compute launch arguments.
    Dispatch(Dispatch),
    /// Original index-width/swap control.
    IndexType(u32),
    /// Original `INDEX_BASE` encodings; no undocumented address shift is imposed.
    IndexBase {
        /// Low address encoding.
        low: u32,
        /// High address encoding.
        high: u32,
    },
    /// Number of indices in the current index buffer.
    IndexBufferSize(u32),
    /// Number of instances for subsequent draws.
    NumInstances(u32),
    /// Indirect-buffer transfer.
    IndirectBuffer(IndirectBuffer),
    /// Pipeline event.
    Event(EventWrite),
    /// End-of-pipe/shader event or fence.
    Fence(Fence),
    /// gfx7 compute-ring release/completion operation.
    ReleaseMem(ReleaseMem),
    /// Register/memory wait.
    Wait(WaitRegMem),
    /// Embedded destination writes.
    WriteData(WriteData<'a>),
    /// CP DMA operation.
    Dma(DmaData),
    /// Selected-endpoint copy.
    Copy(CopyData),
    /// Command-processor atomic GDS operation.
    AtomicGds(AtomicGds),
    /// Legacy surface synchronization.
    SurfaceSync(SurfaceSync),
    /// gfx7 coherency acquisition.
    AcquireMem(AcquireMem),
    /// Register-shadow control words.
    ContextControl {
        /// Original load-control word.
        load: u32,
        /// Original shadow-control word.
        shadow: u32,
    },
    /// Original clear-state control word.
    ClearState(u32),
    /// Original `PFP_SYNC_ME` dummy/control word.
    PfpSyncMe(u32),
    /// Original preamble/clear-state boundary command word.
    PreambleControl(u32),
    /// Original command-buffer switch dummy/control word.
    SwitchBuffer(u32),
    /// Original predicate setup words.
    Predication {
        /// Lower predicate address word.
        address_low: u32,
        /// Upper address and predicate-control word.
        control: u32,
    },
    /// gfx7 conditional execution fields.
    CondExec {
        /// Original predicate-address low word.
        address_low: u32,
        /// Original predicate-address high word.
        address_high: u32,
        /// Original control word; known emissions use zero.
        control: u32,
        /// Number of following command-buffer dwords controlled by the predicate.
        exec_count: u32,
    },
    /// Constant-engine operation.
    ConstantEngine(ConstantEngine<'a>),
    /// Indexed argument/base setup.
    SetBase {
        /// Original base-index word.
        index: u32,
        /// Raw base address pair.
        address: u64,
    },
    /// Ignored payload, including zero-dword `NOP_PAD`.
    Nop(&'a [u32]),
    /// Opcode whose gfx7 semantics are unsupported or unverified.
    Unknown {
        /// Raw operation number.
        opcode: u8,
        /// Exact borrowed payload.
        payload: &'a [u32],
    },
}

impl Decoded<'_> {
    /// Returns the original byte-address pair for index-base setup/indexed draws.
    #[must_use]
    pub const fn index_address(self) -> Option<u64> {
        match self {
            Self::IndexBase { low, high } => Some(pair(low, high)),
            Self::Draw(Draw::Indexed {
                base_low,
                base_high,
                ..
            }) => Some(pair(base_low, base_high)),
            _ => None,
        }
    }
}

impl<'a> Packet<'a> {
    /// Returns the header's dword offset in its containing command buffer.
    #[must_use]
    pub const fn offset(self) -> usize {
        self.offset
    }

    /// Returns the original header word, including reserved bits.
    #[must_use]
    pub const fn raw_header(self) -> u32 {
        self.raw_header
    }

    /// Returns the decoded header fields that determine framing.
    #[must_use]
    pub const fn header(self) -> Header {
        self.header
    }

    /// Borrows the original payload without copying it.
    #[must_use]
    pub const fn payload(self) -> &'a [u32] {
        self.payload
    }

    /// Returns whether this packet requires predicate evaluation before execution.
    #[must_use]
    pub const fn predicate(self) -> bool {
        self.header.is_predicated()
    }

    /// Returns the decoded payload count, including PM4's implied count increment.
    ///
    /// The special header-only `NOP_PAD` packet returns zero.
    #[must_use]
    pub const fn payload_dwords(self) -> usize {
        self.payload.len()
    }

    /// Returns the framed packet size, including its header, in dwords.
    #[must_use]
    pub const fn dwords(self) -> usize {
        self.payload.len() + 1
    }

    /// Validates the documented prefix/size and decodes a borrowed typed view.
    ///
    /// This method has no side effects. Unknown opcodes and deliberately raw
    /// generation-specific views must be handled explicitly by an executor.
    /// Identified operations that require unsupported synchronization or stream
    /// state return [`DecodeError::UnsupportedOperation`] rather than a no-op.
    // Keep the numeric operation dispatch together so each wire layout can be
    // compared directly against its evidence; helpers validate every array size.
    #[allow(clippy::too_many_lines)]
    pub fn decode(self) -> Result<Decoded<'a>, DecodeError> {
        let opcode = match self.header {
            Header::Type0 { base, .. } => {
                return Ok(Decoded::Type0 {
                    base,
                    values: self.payload,
                });
            }
            Header::Type2 => return Ok(Decoded::Type2),
            Header::Type3 { opcode, .. } => opcode,
        };
        let Some(operation) = Opcode::from_raw(opcode) else {
            // Refuse known operations that require unmodeled execution state
            // before yielding a view a consumer could mistake for a NOP.
            let unsupported = match opcode {
                0x34 => Some(
                    "STRMOUT_BUFFER_UPDATE requires stream-output filled-size state and ordered memory updates",
                ),
                0x39 => {
                    Some("MEM_SEMAPHORE requires ordered semaphore signal/wait memory operations")
                }
                0x59 => Some(
                    "REWIND requires compute-ring control and live command-buffer fetch semantics",
                ),
                _ => None,
            };
            if let Some(reason) = unsupported {
                return Err(self.unsupported(opcode, reason));
            }
            return Ok(Decoded::Unknown {
                opcode,
                payload: self.payload,
            });
        };
        let view = match operation {
            Opcode::Nop => Decoded::Nop(self.payload),
            Opcode::SetConfigReg
            | Opcode::SetContextReg
            | Opcode::SetShReg
            | Opcode::SetUconfigReg => {
                self.minimum(opcode, 2)?;
                let control = self.payload[0];
                let space = match operation {
                    Opcode::SetConfigReg => RegisterSpace::Config,
                    Opcode::SetContextReg => RegisterSpace::Context,
                    Opcode::SetShReg => RegisterSpace::Shader,
                    _ => RegisterSpace::Uconfig,
                };
                Decoded::Registers(RegisterWrites {
                    space,
                    offset: low_u16(control),
                    index: (control >> 28) as u8,
                    control,
                    values: &self.payload[1..],
                })
            }
            Opcode::SetBase => {
                let &[index, low, high] = self.exact::<3>(opcode)?;
                Decoded::SetBase {
                    index,
                    address: pair(low, high),
                }
            }
            Opcode::AtomicGds => {
                let &[
                    control,
                    atom_control,
                    base,
                    size,
                    offsets,
                    destination,
                    s0,
                    s1,
                    s2,
                    s3,
                ] = self.exact::<10>(opcode)?;
                Decoded::AtomicGds(AtomicGds {
                    control,
                    atom_control,
                    base,
                    size,
                    offsets,
                    destination,
                    source: [s0, s1, s2, s3],
                })
            }
            Opcode::DrawIndexAuto => {
                let &[index_count, initiator] = self.exact::<2>(opcode)?;
                Decoded::Draw(Draw::Auto {
                    index_count,
                    initiator,
                })
            }
            Opcode::DrawIndex2 => {
                let &[max_size, base_low, base_high, index_count, initiator] =
                    self.exact::<5>(opcode)?;
                Decoded::Draw(Draw::Indexed {
                    max_size,
                    base_low,
                    base_high,
                    index_count,
                    initiator,
                })
            }
            Opcode::DrawIndexOffset2 => {
                let &[max_size, index_offset, index_count, initiator] = self.exact::<4>(opcode)?;
                Decoded::Draw(Draw::IndexedOffset {
                    max_size,
                    index_offset,
                    index_count,
                    initiator,
                })
            }
            Opcode::DrawIndirect | Opcode::DrawIndexIndirect => {
                let &[data_offset, vertex, instance, initiator] = self.exact::<4>(opcode)?;
                Decoded::Draw(Draw::Indirect {
                    indexed: operation == Opcode::DrawIndexIndirect,
                    data_offset,
                    base_vertex_register: vertex,
                    start_instance_register: instance,
                    initiator,
                })
            }
            Opcode::DrawIndirectMulti | Opcode::DrawIndexIndirectMulti => {
                // gfx7 firmware accepts both the six-dword form (no draw-index SGPR
                // or count buffer) and the nine-dword form.
                match *self.payload {
                    [data_offset, vertex, instance, draw_count, stride, initiator] => {
                        Decoded::Draw(Draw::IndirectMultiLegacy {
                            indexed: operation == Opcode::DrawIndexIndirectMulti,
                            data_offset,
                            base_vertex_register: vertex,
                            start_instance_register: instance,
                            draw_count,
                            stride,
                            initiator,
                        })
                    }
                    [
                        data_offset,
                        vertex,
                        instance,
                        draw_index_control,
                        draw_count,
                        count_low,
                        count_high,
                        stride,
                        initiator,
                    ] => Decoded::Draw(Draw::IndirectMulti {
                        indexed: operation == Opcode::DrawIndexIndirectMulti,
                        data_offset,
                        base_vertex_register: vertex,
                        start_instance_register: instance,
                        draw_index_control,
                        draw_count,
                        count_address: pair(count_low, count_high),
                        stride,
                        initiator,
                    }),
                    _ => return Err(self.expected_one_of(opcode, &[6, 9])),
                }
            }
            Opcode::DrawIndexMultiAuto => {
                let &[primitive_count, initiator, control] = self.exact::<3>(opcode)?;
                Decoded::Draw(Draw::MultiAuto {
                    primitive_count,
                    initiator,
                    control,
                })
            }
            Opcode::DispatchDirect => {
                let &[x, y, z, initiator] = self.exact::<4>(opcode)?;
                Decoded::Dispatch(Dispatch::Direct { x, y, z, initiator })
            }
            Opcode::DispatchIndirect => {
                let &[data_offset, initiator] = self.exact::<2>(opcode)?;
                Decoded::Dispatch(Dispatch::Indirect {
                    data_offset,
                    initiator,
                })
            }
            Opcode::IndexType => Decoded::IndexType(self.exact::<1>(opcode)?[0]),
            Opcode::IndexBase => {
                let &[low, high] = self.exact::<2>(opcode)?;
                Decoded::IndexBase { low, high }
            }
            Opcode::IndexBufferSize => Decoded::IndexBufferSize(self.exact::<1>(opcode)?[0]),
            Opcode::NumInstances => Decoded::NumInstances(self.exact::<1>(opcode)?[0]),
            Opcode::IndirectBuffer | Opcode::IndirectBufferConst => {
                let &[base_low, base_high, control] = self.exact::<3>(opcode)?;
                Decoded::IndirectBuffer(IndirectBuffer {
                    address: pair(base_low & !3, base_high & 0xffff),
                    dwords: control & 0x000f_ffff,
                    chain: control & (1 << 20) != 0,
                    constant_engine: operation == Opcode::IndirectBufferConst,
                    control,
                    base_low,
                    base_high,
                })
            }
            Opcode::EventWrite => {
                let (control, address) = match *self.payload {
                    [control] => (control, None),
                    [control, low, high] => (control, Some(pair(low, high))),
                    _ => return Err(self.expected_one_of(opcode, &[1, 3])),
                };
                Decoded::Event(EventWrite { control, address })
            }
            Opcode::EventWriteEop => {
                let &[event_control, low, address_control, data_low, data_high] =
                    self.exact::<5>(opcode)?;
                Decoded::Fence(Fence {
                    kind: FenceKind::EndOfPipe,
                    event_control,
                    address_control,
                    address: pair(low, address_control & 0xffff),
                    data: pair(data_low, data_high),
                })
            }
            Opcode::EventWriteEos => {
                let &[event_control, low, address_control, data] = self.exact::<4>(opcode)?;
                Decoded::Fence(Fence {
                    kind: FenceKind::EndOfShader,
                    event_control,
                    address_control,
                    address: pair(low, address_control & 0xffff),
                    data: u64::from(data),
                })
            }
            Opcode::WaitRegMem => {
                let &[
                    control,
                    address_low,
                    address_high,
                    reference,
                    mask,
                    poll_interval,
                ] = self.exact::<6>(opcode)?;
                Decoded::Wait(WaitRegMem {
                    control,
                    address_low,
                    address_high,
                    reference,
                    mask,
                    poll_interval,
                })
            }
            Opcode::ReleaseMem => {
                let &[
                    event_control,
                    selection_control,
                    low,
                    high,
                    data_low,
                    data_high,
                ] = self.exact::<6>(opcode)?;
                Decoded::ReleaseMem(ReleaseMem {
                    event_control,
                    selection_control,
                    address: pair(low, high),
                    data: pair(data_low, data_high),
                })
            }
            Opcode::WriteData => {
                self.minimum(opcode, 4)?;
                Decoded::WriteData(WriteData {
                    control: self.payload[0],
                    destination_low: self.payload[1],
                    destination_high: self.payload[2],
                    values: &self.payload[3..],
                })
            }
            Opcode::DmaData => {
                let &[
                    control,
                    source_low,
                    source_high,
                    destination_low,
                    destination_high,
                    command,
                ] = self.exact::<6>(opcode)?;
                Decoded::Dma(DmaData {
                    control,
                    source: pair(source_low, source_high),
                    destination: pair(destination_low, destination_high),
                    command,
                })
            }
            Opcode::CopyData => {
                let &[
                    control,
                    source_low,
                    source_high,
                    destination_low,
                    destination_high,
                ] = self.exact::<5>(opcode)?;
                Decoded::Copy(CopyData {
                    control,
                    source: pair(source_low, source_high),
                    destination: pair(destination_low, destination_high),
                })
            }
            Opcode::SurfaceSync => {
                let &[control, size_blocks, base_blocks, poll_interval] =
                    self.exact::<4>(opcode)?;
                Decoded::SurfaceSync(SurfaceSync {
                    control,
                    size_blocks,
                    base_blocks,
                    poll_interval,
                })
            }
            Opcode::AcquireMem => {
                let &[
                    control,
                    size_low,
                    size_high,
                    base_low,
                    base_high,
                    poll_interval,
                ] = self.exact::<6>(opcode)?;
                Decoded::AcquireMem(AcquireMem {
                    control,
                    size_low,
                    size_high,
                    base_low,
                    base_high,
                    poll_interval,
                })
            }
            Opcode::ContextControl => {
                let &[load, shadow] = self.exact::<2>(opcode)?;
                Decoded::ContextControl { load, shadow }
            }
            Opcode::ClearState => Decoded::ClearState(self.exact::<1>(opcode)?[0]),
            Opcode::PfpSyncMe => Decoded::PfpSyncMe(self.exact::<1>(opcode)?[0]),
            Opcode::PreambleControl => Decoded::PreambleControl(self.exact::<1>(opcode)?[0]),
            Opcode::SwitchBuffer => Decoded::SwitchBuffer(self.exact::<1>(opcode)?[0]),
            Opcode::SetPredication => {
                let &[address_low, control] = self.exact::<2>(opcode)?;
                Decoded::Predication {
                    address_low,
                    control,
                }
            }
            Opcode::CondExec => {
                let &[address_low, address_high, control, exec_count] = self.exact::<4>(opcode)?;
                Decoded::CondExec {
                    address_low,
                    address_high,
                    control,
                    exec_count,
                }
            }
            Opcode::WriteConstRam => {
                self.minimum(opcode, 2)?;
                Decoded::ConstantEngine(ConstantEngine::Write {
                    offset: self.payload[0],
                    values: &self.payload[1..],
                })
            }
            Opcode::DumpConstRam => {
                let &[offset, dwords, low, high] = self.exact::<4>(opcode)?;
                Decoded::ConstantEngine(ConstantEngine::Dump {
                    offset,
                    dwords,
                    address: pair(low, high),
                })
            }
            Opcode::LoadConstRam => {
                let &[low, high, dwords, offset] = self.exact::<4>(opcode)?;
                Decoded::ConstantEngine(ConstantEngine::Load {
                    address: pair(low, high),
                    dwords,
                    offset,
                })
            }
            Opcode::IncrementCeCounter | Opcode::IncrementDeCounter => {
                let engine = if operation == Opcode::IncrementCeCounter {
                    CounterEngine::Constant
                } else {
                    CounterEngine::Draw
                };
                Decoded::ConstantEngine(ConstantEngine::Increment {
                    engine,
                    control: self.exact::<1>(opcode)?[0],
                })
            }
            Opcode::WaitOnCeCounter => Decoded::ConstantEngine(ConstantEngine::Wait {
                control: self.exact::<1>(opcode)?[0],
            }),
            Opcode::WaitOnDeCounterDiff => {
                Decoded::ConstantEngine(ConstantEngine::WaitOnDrawDifference {
                    difference: self.exact::<1>(opcode)?[0],
                })
            }
        };
        Ok(view)
    }

    #[cold]
    const fn unsupported(self, opcode: u8, reason: &'static str) -> DecodeError {
        DecodeError::UnsupportedOperation {
            offset: self.offset,
            opcode,
            reason,
        }
    }

    fn exact<const N: usize>(self, opcode: u8) -> Result<&'a [u32; N], DecodeError> {
        self.payload
            .try_into()
            .map_err(|_| self.wrong_length(opcode, N))
    }

    fn minimum(self, opcode: u8, minimum: usize) -> Result<(), DecodeError> {
        if self.payload.len() >= minimum {
            Ok(())
        } else {
            Err(self.too_short(opcode, minimum))
        }
    }

    #[cold]
    fn wrong_length(self, opcode: u8, expected: usize) -> DecodeError {
        DecodeError::WrongLength {
            offset: self.offset,
            opcode,
            expected,
            actual: self.payload.len(),
        }
    }

    #[cold]
    fn expected_one_of(self, opcode: u8, expected: &'static [usize]) -> DecodeError {
        DecodeError::ExpectedOneOf {
            offset: self.offset,
            opcode,
            expected,
            actual: self.payload.len(),
        }
    }

    #[cold]
    fn too_short(self, opcode: u8, minimum: usize) -> DecodeError {
        DecodeError::TooShort {
            offset: self.offset,
            opcode,
            minimum,
            actual: self.payload.len(),
        }
    }
}

const fn pair(low: u32, high: u32) -> u64 {
    (high as u64) << 32 | low as u64
}

const fn low_u16(word: u32) -> u16 {
    let bytes = word.to_le_bytes();
    u16::from_le_bytes([bytes[0], bytes[1]])
}

/// Canonical valid body size for tests that explicitly cover every known opcode.
#[cfg(test)]
#[must_use]
pub(crate) const fn valid_test_payload_len(opcode: Opcode) -> usize {
    match opcode {
        Opcode::Nop
        | Opcode::ClearState
        | Opcode::IndexBufferSize
        | Opcode::IndexType
        | Opcode::NumInstances
        | Opcode::PfpSyncMe
        | Opcode::PreambleControl
        | Opcode::SwitchBuffer
        | Opcode::IncrementCeCounter
        | Opcode::IncrementDeCounter
        | Opcode::WaitOnCeCounter
        | Opcode::WaitOnDeCounterDiff => 1,
        Opcode::SetConfigReg
        | Opcode::SetContextReg
        | Opcode::SetShReg
        | Opcode::SetUconfigReg
        | Opcode::DispatchIndirect
        | Opcode::DrawIndexAuto
        | Opcode::SetPredication
        | Opcode::IndexBase
        | Opcode::ContextControl
        | Opcode::WriteConstRam => 2,
        Opcode::SetBase
        | Opcode::DrawIndexMultiAuto
        | Opcode::IndirectBuffer
        | Opcode::IndirectBufferConst
        | Opcode::EventWrite => 3,
        Opcode::DispatchDirect
        | Opcode::CondExec
        | Opcode::DrawIndirect
        | Opcode::DrawIndexIndirect
        | Opcode::DrawIndexOffset2
        | Opcode::WriteData
        | Opcode::SurfaceSync
        | Opcode::EventWriteEos
        | Opcode::LoadConstRam
        | Opcode::DumpConstRam => 4,
        Opcode::DrawIndex2 | Opcode::CopyData | Opcode::EventWriteEop => 5,
        Opcode::WaitRegMem | Opcode::DmaData | Opcode::AcquireMem | Opcode::ReleaseMem => 6,
        Opcode::DrawIndirectMulti | Opcode::DrawIndexIndirectMulti => 9,
        Opcode::AtomicGds => 10,
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn header(opcode: Opcode, payload: usize) -> u32 {
        0xc000_0000
            | ((u32::try_from(payload).unwrap() - 1) << 16)
            | (u32::from(opcode.value()) << 8)
    }

    fn assert_view(opcode: Opcode, payload: &[u32], expected: Decoded<'_>) {
        let mut words = vec![header(opcode, payload.len())];
        words.extend_from_slice(payload);
        let packet = Packets::new(&words).next().unwrap().unwrap();
        assert_eq!(packet.decode().unwrap(), expected);
    }

    #[test]
    fn known_argument_setup_and_remaining_draw_layouts() {
        assert_view(
            Opcode::SetBase,
            &[1, 0x1234_5678, 0xabcd_9876],
            Decoded::SetBase {
                index: 1,
                address: 0xabcd_9876_1234_5678,
            },
        );
        assert_view(
            Opcode::DispatchIndirect,
            &[0x10, 0xaabb_ccdd],
            Decoded::Dispatch(Dispatch::Indirect {
                data_offset: 0x10,
                initiator: 0xaabb_ccdd,
            }),
        );
        assert_view(
            Opcode::SetPredication,
            &[0x1234_5000, 0x8001_9876],
            Decoded::Predication {
                address_low: 0x1234_5000,
                control: 0x8001_9876,
            },
        );
        for (opcode, indexed) in [
            (Opcode::DrawIndirect, false),
            (Opcode::DrawIndexIndirect, true),
        ] {
            assert_view(
                opcode,
                &[16, 0xabcd_1234, 0xdcba_5678, 0x9900],
                Decoded::Draw(Draw::Indirect {
                    indexed,
                    data_offset: 16,
                    base_vertex_register: 0xabcd_1234,
                    start_instance_register: 0xdcba_5678,
                    initiator: 0x9900,
                }),
            );
        }
        assert_view(
            Opcode::DrawIndexMultiAuto,
            &[3, 0x9901, 0xabcd_4321],
            Decoded::Draw(Draw::MultiAuto {
                primitive_count: 3,
                initiator: 0x9901,
                control: 0xabcd_4321,
            }),
        );
        assert_view(
            Opcode::DrawIndexOffset2,
            &[42, 5, 12, 0x9902],
            Decoded::Draw(Draw::IndexedOffset {
                max_size: 42,
                index_offset: 5,
                index_count: 12,
                initiator: 0x9902,
            }),
        );
        assert_view(
            Opcode::ContextControl,
            &[0x8001_0003, 0x8010_0001],
            Decoded::ContextControl {
                load: 0x8001_0003,
                shadow: 0x8010_0001,
            },
        );
        let payload = &[0x7654_3202, 0x1234_5678];
        let view = Decoded::IndexBase {
            low: payload[0],
            high: payload[1],
        };
        assert_eq!(view.index_address(), Some(0x1234_5678_7654_3202));
        assert_view(Opcode::IndexBase, payload, view);
    }

    #[test]
    fn known_copy_sync_event_and_acquire_layouts() {
        assert_view(
            Opcode::CopyData,
            &[0x0010_0005, 0x1234, 0x4321, 0x5678, 0x8765],
            Decoded::Copy(CopyData {
                control: 0x0010_0005,
                source: 0x4321_0000_1234,
                destination: 0x8765_0000_5678,
            }),
        );
        assert_view(Opcode::PfpSyncMe, &[0], Decoded::PfpSyncMe(0));
        assert_view(
            Opcode::SurfaceSync,
            &[0x1234, 0x80, 0x99, 10],
            Decoded::SurfaceSync(SurfaceSync {
                control: 0x1234,
                size_blocks: 0x80,
                base_blocks: 0x99,
                poll_interval: 10,
            }),
        );
        assert_view(
            Opcode::EventWrite,
            &[0x410],
            Decoded::Event(EventWrite {
                control: 0x410,
                address: None,
            }),
        );
        assert_view(
            Opcode::EventWrite,
            &[0x115, 0x1234_567f, 0xdead_beef],
            Decoded::Event(EventWrite {
                control: 0x115,
                address: Some(0xdead_beef_1234_567f),
            }),
        );
        assert_view(
            Opcode::EventWriteEos,
            &[0x62f, 0x1234_567b, 0x4000_9876, 0xdead_beef],
            Decoded::Fence(Fence {
                kind: FenceKind::EndOfShader,
                event_control: 0x62f,
                address_control: 0x4000_9876,
                address: 0x9876_1234_567b,
                data: 0xdead_beef,
            }),
        );
        assert_view(
            Opcode::AcquireMem,
            &[0x1000, 0xffff_ffff, 0x99, 0x5000, 0x88, 10],
            Decoded::AcquireMem(AcquireMem {
                control: 0x1000,
                size_low: 0xffff_ffff,
                size_high: 0x99,
                base_low: 0x5000,
                base_high: 0x88,
                poll_interval: 10,
            }),
        );
    }

    #[test]
    fn known_constant_engine_uploads_and_counters() {
        assert_view(
            Opcode::LoadConstRam,
            &[0x1234_5000, 0x9876_4321, 8, 32],
            Decoded::ConstantEngine(ConstantEngine::Load {
                address: 0x9876_4321_1234_5000,
                dwords: 8,
                offset: 32,
            }),
        );
        let payload = [32, 0xaabb_ccdd, 0x1122_3344];
        assert_view(
            Opcode::WriteConstRam,
            &payload,
            Decoded::ConstantEngine(ConstantEngine::Write {
                offset: 32,
                values: &payload[1..],
            }),
        );
        assert_view(
            Opcode::IncrementCeCounter,
            &[0x1234],
            Decoded::ConstantEngine(ConstantEngine::Increment {
                engine: CounterEngine::Constant,
                control: 0x1234,
            }),
        );
        assert_view(
            Opcode::IncrementDeCounter,
            &[0x9876],
            Decoded::ConstantEngine(ConstantEngine::Increment {
                engine: CounterEngine::Draw,
                control: 0x9876,
            }),
        );
        assert_view(
            Opcode::WaitOnCeCounter,
            &[0],
            Decoded::ConstantEngine(ConstantEngine::Wait { control: 0 }),
        );
    }

    #[test]
    fn gfx7_release_and_buffer_control_known_answers() {
        let words = [
            0xc005_4902,
            0x0001_0514,
            0x4000_0000,
            0x1234_5000,
            0x9876_4321,
            0xaabb_ccdd,
            0x1122_3344,
        ];
        let packet = Packets::new(&words).next().unwrap().unwrap();
        assert_eq!(
            packet.decode().unwrap(),
            Decoded::ReleaseMem(ReleaseMem {
                event_control: 0x0001_0514,
                selection_control: 0x4000_0000,
                address: 0x9876_4321_1234_5000,
                data: 0x1122_3344_aabb_ccdd,
            })
        );
        let words = [0xc000_8800, 7, 0xc000_8b00, 0, 0xc000_4a00, 0x2000_0000];
        let mut packets = Packets::new(&words);
        assert_eq!(
            packets.next().unwrap().unwrap().decode().unwrap(),
            Decoded::ConstantEngine(ConstantEngine::WaitOnDrawDifference { difference: 7 })
        );
        assert_eq!(
            packets.next().unwrap().unwrap().decode().unwrap(),
            Decoded::SwitchBuffer(0)
        );
        assert_eq!(
            packets.next().unwrap().unwrap().decode().unwrap(),
            Decoded::PreambleControl(0x2000_0000)
        );
        assert!(packets.next().is_none());
    }

    #[test]
    fn known_headers_and_zero_copy_views() {
        let words = [
            0x0001_a000,
            9,
            10,
            0xbfff_ffff,
            0xc001_7603,
            0x2000_0004,
            42,
        ];
        let mut packets = Packets::new(&words);
        let first = packets.next().unwrap().unwrap();
        assert_eq!(first.offset, 0);
        assert_eq!(first.offset(), 0);
        assert_eq!(first.raw_header(), 0x0001_a000);
        assert_eq!(
            first.header,
            Header::Type0 {
                base: 0xa000,
                count: 2
            }
        );
        assert_eq!(first.payload.as_ptr(), words[1..].as_ptr());
        assert_eq!(first.header(), first.header);
        assert_eq!(first.payload(), &words[1..3]);
        assert_eq!(first.payload().as_ptr(), words[1..].as_ptr());
        assert_eq!(packets.next().unwrap().unwrap().header, Header::Type2);
        let third = packets.next().unwrap().unwrap();
        assert_eq!(third.offset, 4);
        assert_eq!(
            third.header,
            Header::Type3 {
                opcode: 0x76,
                predicate: true,
                shader_type: ShaderType::Compute
            }
        );
        assert_eq!(
            third.decode().unwrap(),
            Decoded::Registers(RegisterWrites {
                space: RegisterSpace::Shader,
                offset: 4,
                index: 2,
                control: 0x2000_0004,
                values: &words[6..],
            })
        );
        assert!(packets.next().is_none());
    }

    #[test]
    fn type_two_and_nop_padding_are_single_dwords() {
        let words = [
            0x8fff_aaaa,
            0xffff_1000,
            header(Opcode::Nop, 2),
            0x8000_0000,
            123,
        ];
        let packets: Vec<_> = Packets::new(&words).map(Result::unwrap).collect();
        assert_eq!(packets.len(), 3);
        assert_eq!(packets[0].payload.len(), 0);
        assert_eq!(packets[1].decode().unwrap(), Decoded::Nop(&[]));
        assert_eq!(packets[2].decode().unwrap(), Decoded::Nop(&words[3..]));
    }

    #[test]
    fn type_zero_max_count_borrows_exactly_its_payload() {
        let count = crate::builder::MAX_PAYLOAD_DWORDS;
        let mut words = vec![0; count + 2];
        words[0] = 0x3fff_a000;
        words[count + 1] = 0xbfff_ffff;

        let mut parser = Packets::new(&words);
        let packet = parser.next().unwrap().unwrap();
        let Decoded::Type0 { base, values } = packet.decode().unwrap() else {
            panic!("expected consecutive register writes");
        };
        assert_eq!(base, 0xa000);
        assert_eq!(values.len(), count);
        assert!(core::ptr::eq(values.as_ptr(), words[1..].as_ptr()));
        assert_eq!(parser.position(), count + 1);
        assert_eq!(parser.next().unwrap().unwrap().decode(), Ok(Decoded::Type2));
        assert!(parser.next().is_none());

        assert_eq!(
            Packets::new(&words[..count]).next(),
            Some(Err(ParseError::Truncated {
                offset: 0,
                expected_dwords: count,
                available_dwords: count - 1,
            }))
        );
    }

    #[test]
    fn parser_fuses_after_type_one_or_truncation() {
        for words in [&[0x4000_0000, 0x8000_0000][..], &[0xc003_2700, 1][..]] {
            let mut parser = Packets::new(words);
            assert!(parser.next().unwrap().is_err());
            assert!(parser.next().is_none());
            assert!(parser.next().is_none());
            assert_eq!(parser.size_hint(), (0, Some(0)));
        }
    }

    #[test]
    fn indirect_buffer_masks_swap_and_reserved_address_bits() {
        let words = [
            header(Opcode::IndirectBufferConst, 3),
            0x1234_5673,
            0xabcd_4321,
            0x00b0_0011,
        ];
        let packet = Packets::new(&words).next().unwrap().unwrap();
        let Decoded::IndirectBuffer(ib) = packet.decode().unwrap() else {
            panic!("wrong view");
        };
        assert_eq!(ib.address, 0x4321_1234_5670);
        assert_eq!(ib.dwords, 17);
        assert!(ib.chain);
        assert!(ib.constant_engine);
        assert!(ib.valid());
        assert_eq!(ib.swap_mode(), 3);
        assert_eq!(ib.control, 0x00b0_0011);
    }

    #[test]
    fn known_draw_dispatch_and_fence_payloads() {
        let streams = [
            (
                vec![
                    header(Opcode::DrawIndex2, 5),
                    100,
                    0x1234_5602,
                    1,
                    12,
                    0xabc,
                ],
                Decoded::Draw(Draw::Indexed {
                    max_size: 100,
                    base_low: 0x1234_5602,
                    base_high: 1,
                    index_count: 12,
                    initiator: 0xabc,
                }),
            ),
            (
                vec![header(Opcode::DispatchDirect, 4), 2, 3, 4, 9],
                Decoded::Dispatch(Dispatch::Direct {
                    x: 2,
                    y: 3,
                    z: 4,
                    initiator: 9,
                }),
            ),
            (
                vec![
                    header(Opcode::EventWriteEop, 5),
                    0x514,
                    0x5678_1000,
                    0x4000_1234,
                    0x1122_3344,
                    0x5566_7788,
                ],
                Decoded::Fence(Fence {
                    kind: FenceKind::EndOfPipe,
                    event_control: 0x514,
                    address_control: 0x4000_1234,
                    address: 0x1234_5678_1000,
                    data: 0x5566_7788_1122_3344,
                }),
            ),
        ];
        for (words, expected) in streams {
            assert_eq!(
                Packets::new(&words)
                    .next()
                    .unwrap()
                    .unwrap()
                    .decode()
                    .unwrap(),
                expected
            );
        }
    }

    #[test]
    fn identified_cold_operations_report_missing_contracts() {
        for (opcode, name, contract) in [
            (
                0x34u8,
                "STRMOUT_BUFFER_UPDATE",
                "stream-output filled-size state",
            ),
            (0x39, "MEM_SEMAPHORE", "semaphore signal/wait"),
            (0x59, "REWIND", "live command-buffer fetch"),
        ] {
            let words = [0x8000_0000, 0xc000_0002 | (u32::from(opcode) << 8), 0];
            let mut packets = Packets::new(&words);
            assert_eq!(
                packets.next().unwrap().unwrap().decode(),
                Ok(Decoded::Type2)
            );
            let error = packets.next().unwrap().unwrap().decode().unwrap_err();
            let DecodeError::UnsupportedOperation {
                offset,
                opcode: refused_opcode,
                reason,
            } = error
            else {
                panic!("expected an identified refusal");
            };
            assert_eq!(offset, 1);
            assert_eq!(refused_opcode, opcode);
            assert!(reason.contains(name));
            assert!(reason.contains(contract));
            assert!(error.to_string().contains(name));
            assert!(packets.next().is_none());
        }
    }

    #[test]
    fn unknown_and_post_gfx7_opcodes_are_lossless() {
        for opcode in [0xff, 0x2e, 0x7a, 0x9b] {
            let words = [0xc001_0000 | (u32::from(opcode) << 8), 0x123, 0x456];
            assert_eq!(
                Packets::new(&words)
                    .next()
                    .unwrap()
                    .unwrap()
                    .decode()
                    .unwrap(),
                Decoded::Unknown {
                    opcode,
                    payload: &words[1..]
                }
            );
        }
    }

    #[test]
    fn fixed_payload_sizes_are_checked_for_constructed_packets() {
        let packet = Packet {
            offset: 19,
            raw_header: 0,
            header: Header::Type3 {
                opcode: Opcode::DrawIndex2.value(),
                predicate: false,
                shader_type: ShaderType::Graphics,
            },
            payload: &[1, 2],
        };
        assert_eq!(
            packet.decode(),
            Err(DecodeError::WrongLength {
                offset: 19,
                opcode: 0x27,
                expected: 5,
                actual: 2
            })
        );
        let event = Packet {
            offset: 4,
            raw_header: 0,
            header: Header::Type3 {
                opcode: Opcode::EventWrite.value(),
                predicate: false,
                shader_type: ShaderType::Graphics,
            },
            payload: &[1, 2],
        };
        assert_eq!(
            event.decode(),
            Err(DecodeError::ExpectedOneOf {
                offset: 4,
                opcode: 0x46,
                expected: &[1, 3],
                actual: 2,
            })
        );
        let multi = Packet {
            offset: 8,
            raw_header: 0,
            header: Header::Type3 {
                opcode: Opcode::DrawIndirectMulti.value(),
                predicate: false,
                shader_type: ShaderType::Graphics,
            },
            payload: &[1, 2, 3, 4, 5, 6, 7],
        };
        assert_eq!(
            multi.decode(),
            Err(DecodeError::ExpectedOneOf {
                offset: 8,
                opcode: 0x2c,
                expected: &[6, 9],
                actual: 7,
            })
        );
    }

    #[test]
    fn original_gfx7_six_dword_multi_indirect_layout() {
        for (opcode, indexed) in [
            (Opcode::DrawIndirectMulti, false),
            (Opcode::DrawIndexIndirectMulti, true),
        ] {
            assert_view(
                opcode,
                &[0x80, 0x4e, 0x4f, 5, 32, 2],
                Decoded::Draw(Draw::IndirectMultiLegacy {
                    indexed,
                    data_offset: 0x80,
                    base_vertex_register: 0x4e,
                    start_instance_register: 0x4f,
                    draw_count: 5,
                    stride: 32,
                    initiator: 2,
                }),
            );
        }
    }

    #[test]
    fn known_multi_indirect_and_gfx7_conditional_layouts() {
        let words = [
            header(Opcode::DrawIndexIndirectMulti, 9),
            16,
            0x20,
            0x21,
            0xc000_0022,
            5,
            0x1234_0000,
            2,
            20,
            0xabc,
        ];
        let draw = Packets::new(&words)
            .next()
            .unwrap()
            .unwrap()
            .decode()
            .unwrap();
        assert_eq!(
            draw,
            Decoded::Draw(Draw::IndirectMulti {
                indexed: true,
                data_offset: 16,
                base_vertex_register: 0x20,
                start_instance_register: 0x21,
                draw_index_control: 0xc000_0022,
                draw_count: 5,
                count_address: 0x0002_1234_0000,
                stride: 20,
                initiator: 0xabc,
            })
        );
        let words = [header(Opcode::CondExec, 4), 0x5000, 7, 0, 23];
        let packet = Packets::new(&words).next().unwrap().unwrap();
        assert_eq!(packet.payload_dwords(), 4);
        assert_eq!(
            packet.decode().unwrap(),
            Decoded::CondExec {
                address_low: 0x5000,
                address_high: 7,
                control: 0,
                exec_count: 23,
            }
        );
    }

    #[test]
    fn known_dma_wait_write_and_constant_ram_layouts() {
        let words = [
            header(Opcode::DmaData, 6),
            0x8000_0001,
            0x1234,
            2,
            0x5678,
            3,
            0x0400_0100,
        ];
        let Decoded::Dma(dma) = Packets::new(&words)
            .next()
            .unwrap()
            .unwrap()
            .decode()
            .unwrap()
        else {
            panic!("wrong DMA view");
        };
        assert_eq!(dma.source, 0x0002_0000_1234);
        assert_eq!(dma.destination, 0x0003_0000_5678);
        assert_eq!(dma.byte_count(), 256);
        assert_eq!(dma.control, 0x8000_0001);
        assert_eq!(dma.command, 0x0400_0100);
        let words = [
            header(Opcode::WaitRegMem, 6),
            0x13,
            0x1000,
            0x1234,
            9,
            0xff,
            4,
        ];
        assert_eq!(
            Packets::new(&words)
                .next()
                .unwrap()
                .unwrap()
                .decode()
                .unwrap(),
            Decoded::Wait(WaitRegMem {
                control: 0x13,
                address_low: 0x1000,
                address_high: 0x1234,
                reference: 9,
                mask: 0xff,
                poll_interval: 4,
            })
        );
        let words = [header(Opcode::WriteData, 5), 0x100, 0x2220, 7, 11, 12];
        assert_eq!(
            Packets::new(&words)
                .next()
                .unwrap()
                .unwrap()
                .decode()
                .unwrap(),
            Decoded::WriteData(WriteData {
                control: 0x100,
                destination_low: 0x2220,
                destination_high: 7,
                values: &words[4..],
            })
        );
        let words = [header(Opcode::DumpConstRam, 4), 32, 8, 0x5000, 9];
        assert_eq!(
            Packets::new(&words)
                .next()
                .unwrap()
                .unwrap()
                .decode()
                .unwrap(),
            Decoded::ConstantEngine(ConstantEngine::Dump {
                offset: 32,
                dwords: 8,
                address: 0x0009_0000_5000,
            })
        );
    }

    proptest! {
        #[test]
        fn identified_refusals_never_depend_on_payload_bits(
            opcode in prop::sample::select(vec![0x34u8, 0x39, 0x59]),
            payload in prop::collection::vec(any::<u32>(), 1..64),
            predicate in any::<bool>(),
            compute in any::<bool>(),
        ) {
            let mut words = vec![0xc000_0000
                | ((u32::try_from(payload.len()).unwrap() - 1) << 16)
                | (u32::from(opcode) << 8)
                | u32::from(predicate)
                | (u32::from(compute) << 1)];
            words.extend_from_slice(&payload);
            let result = Packets::new(&words).next().unwrap().unwrap().decode();
            prop_assert!(matches!(result, Err(DecodeError::UnsupportedOperation {
                offset: 0, opcode: refused, ..
            }) if refused == opcode), "identified operation must be refused");
        }

        #[test]
        fn every_known_opcode_reaches_a_typed_success(words in any::<[u32; 16]>(), predicate in any::<bool>(), compute in any::<bool>()) {
            for &opcode in Opcode::ALL {
                let count = valid_test_payload_len(opcode);
                let mut stream = vec![header(opcode, count) | u32::from(predicate) | (u32::from(compute) << 1)];
                stream.extend_from_slice(&words[..count]);
                let packet = Packets::new(&stream).next().unwrap().unwrap();
                let view = packet.decode().unwrap();
                prop_assert!(!matches!(view, Decoded::Unknown { .. }), "supported opcode must decode to a typed view");
                prop_assert_eq!(packet.payload, &words[..count]);
                prop_assert_eq!(packet.predicate(), predicate);
                prop_assert_eq!(packet.payload_dwords(), count);
            }
        }

        #[test]
        fn every_known_opcode_checks_near_valid_lengths(words in any::<[u32; 16]>()) {
            for &opcode in Opcode::ALL {
                let count = valid_test_payload_len(opcode);
                let short = Packet { offset: 17, raw_header: 0, header: Header::Type3 {
                    opcode: opcode.value(), predicate: false, shader_type: ShaderType::Graphics,
                }, payload: &words[..count - 1] };
                let result = short.decode();
                if opcode != Opcode::Nop {
                    prop_assert!(result.is_err());
                }
                let long = Packet { payload: &words[..=count], ..short };
                let result = long.decode();
                if matches!(opcode, Opcode::Nop | Opcode::SetConfigReg | Opcode::SetContextReg
                    | Opcode::SetShReg | Opcode::SetUconfigReg | Opcode::WriteData | Opcode::WriteConstRam) {
                    prop_assert!(result.is_ok());
                } else {
                    prop_assert!(result.is_err());
                }
            }
        }

        #[test]
        fn arbitrary_dwords_frame_and_decode_without_panics(words in prop::collection::vec(any::<u32>(), 0..1024)) {
            let mut iterator = Packets::new(&words);
            let mut end = 0;
            while let Some(item) = iterator.next() {
                if let Ok(packet) = item {
                        prop_assert_eq!(packet.offset, end);
                        end += packet.dwords();
                        prop_assert!(end <= words.len());
                        let _ = packet.decode();
                } else {
                        prop_assert!(iterator.next().is_none());
                        break;
                }
            }
            prop_assert!(iterator.next().is_none());
        }

        #[test]
        fn arbitrary_public_payload_views_never_panic(opcode in any::<u8>(), words in prop::collection::vec(any::<u32>(), 0..64)) {
            let packet = Packet { offset: 0, raw_header: 0, header: Header::Type3 {
                opcode, predicate: false, shader_type: ShaderType::Graphics,
            }, payload: &words };
            let _ = packet.decode();
        }

        #[test]
        fn generated_framed_streams_round_trip(records in prop::collection::vec((0u8..=255, prop::collection::vec(any::<u32>(), 1..32), any::<bool>(), any::<bool>()), 0..64)) {
            let mut words = Vec::new();
            for (opcode, payload, predicate, compute) in &records {
                words.push(0xc000_0000 | ((u32::try_from(payload.len()).unwrap() - 1) << 16) | (u32::from(*opcode) << 8)
                    | u32::from(*predicate) | (u32::from(*compute) << 1));
                words.extend_from_slice(payload);
            }
            let mut framed = Packets::new(&words);
            for (opcode, payload, predicate, compute) in &records {
                let packet = framed.next().unwrap().unwrap();
                prop_assert_eq!(packet.payload, payload.as_slice());
                prop_assert_eq!(packet.header, Header::Type3 { opcode: *opcode, predicate: *predicate,
                    shader_type: if *compute { ShaderType::Compute } else { ShaderType::Graphics } });
            }
            prop_assert!(framed.next().is_none());
        }
    }
}
