//! Gfx7 register windows, diagnostic metadata, and checked field access.
//!
//! Addresses in this module are absolute **dword** addresses. AMD register
//! documentation usually prints byte addresses; divide those addresses by four.
//! Metadata is deliberately separate from packet processing and shadow writes.

use core::marker::PhantomData;

use thiserror::Error;

/// Permissive tracked address windows for PM4 register state.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RegisterSpace {
    /// Configuration registers at dword address 0x2000.
    Config,
    /// Eight-context render state at dword address 0xa000.
    Context,
    /// Persistent shader state at dword address 0x2c00.
    Shader,
    /// Gfx7 user configuration at dword address 0xc000.
    Uconfig,
}

impl RegisterSpace {
    /// Every supported window, in configuration/context/shader/uconfig order.
    pub const ALL: [Self; 4] = [Self::Config, Self::Context, Self::Shader, Self::Uconfig];

    /// Absolute dword address at the start of the window.
    #[must_use]
    pub const fn base(self) -> u32 {
        match self {
            Self::Config => 0x2000,
            Self::Context => 0xa000,
            Self::Shader => 0x2c00,
            Self::Uconfig => 0xc000,
        }
    }

    /// Number of dwords in the permissive tracked address window.
    ///
    /// The context and uconfig spans cover the broader tracked register windows,
    /// including performance registers. Packet-specific hardware limits can be
    /// narrower. Membership does not imply an implemented hardware register.
    #[must_use]
    #[allow(
        clippy::len_without_is_empty,
        reason = "reports a fixed address span, not the length of a collection"
    )]
    pub const fn len(self) -> usize {
        match self {
            Self::Config => 0xc00,
            Self::Context => 0x2000,
            Self::Shader => 0x400,
            Self::Uconfig => 0x4000,
        }
    }

    /// Maps an absolute dword address to a tracked window and zero-based offset.
    #[must_use]
    pub const fn from_address(address: u32) -> Option<(Self, usize)> {
        let space = match address {
            0x2000..0x2c00 => Self::Config,
            0x2c00..0x3000 => Self::Shader,
            0xa000..0xc000 => Self::Context,
            0xc000..0x1_0000 => Self::Uconfig,
            _ => return None,
        };
        Some((space, (address - space.base()) as usize))
    }
}

/// Invalid field layout or a value which cannot fit in that field.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
#[non_exhaustive]
pub enum FieldError {
    /// The width is zero or the field extends outside a 32-bit register.
    #[error("field must fit within a 32-bit register")]
    InvalidRange,
    /// Checked insertion received a value larger than the field can represent.
    #[error("value does not fit the register field")]
    ValueTooWide,
}

/// A validated contiguous unsigned bit field in a 32-bit register.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Field {
    shift: u8,
    width: u8,
    mask: u32,
}

impl Field {
    /// Creates a field from its least-significant bit and bit count.
    #[must_use = "invalid field layouts must be handled"]
    pub const fn new(shift: u8, width: u8) -> Result<Self, FieldError> {
        if width == 0 || shift >= 32 || width > 32 - shift {
            return Err(invalid_range());
        }
        Ok(Self {
            shift,
            width,
            mask: (u32::MAX >> (32 - width)) << shift,
        })
    }

    /// Least-significant register bit occupied by the field.
    #[must_use]
    pub const fn shift(self) -> u8 {
        self.shift
    }

    /// Number of field bits.
    #[must_use]
    pub const fn width(self) -> u8 {
        self.width
    }

    /// Mask in the register's original bit positions.
    #[must_use]
    pub const fn mask(self) -> u32 {
        self.mask
    }

    /// Extracts the field as an unshifted unsigned value.
    #[must_use]
    pub const fn extract(self, register: u32) -> u32 {
        (register & self.mask) >> self.shift
    }

    /// Replaces this field and preserves every bit outside it.
    #[must_use = "an inserted field value or overflow error must be handled"]
    pub const fn insert(self, register: u32, value: u32) -> Result<u32, FieldError> {
        if value > self.mask >> self.shift {
            return Err(value_too_wide());
        }
        Ok((register & !self.mask) | (value << self.shift))
    }
}

#[cold]
const fn invalid_range() -> FieldError {
    FieldError::InvalidRange
}

#[cold]
const fn value_too_wide() -> FieldError {
    FieldError::ValueTooWide
}

/// A register field's hardware name and checked layout.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FieldInfo {
    /// Hardware field name from the register reference.
    pub name: &'static str,
    /// Validated field layout.
    pub field: Field,
}

/// Diagnostic metadata for one documented gfx7 register.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RegisterInfo {
    /// Absolute dword address, including its window base.
    pub address: u32,
    /// Hardware register name.
    pub name: &'static str,
    /// Packet write window containing this address.
    pub space: RegisterSpace,
    /// Covered fields; an empty slice means that field metadata is not covered.
    pub fields: &'static [FieldInfo],
}

/// A documented register descriptor paired with its generated field layout.
///
/// `L` is a marker for the register's layout, shared by registers with identical
/// covered fields. Descriptors contain no strings, heap storage or runtime
/// metadata lookup. Use the constants and family helpers under [`regs`].
///
/// ```
/// use amd_pm4::registers::regs::context::{DB_DEPTH_CONTROL, db_depth_control};
/// let depth = DB_DEPTH_CONTROL.value(5 << 4);
/// assert_eq!(db_depth_control::ZFUNC.extract(depth), 5);
/// assert_eq!(DB_DEPTH_CONTROL.address(), 0x28800 / 4);
/// ```
///
/// Fields from a different layout cannot read the typed word:
///
/// ```compile_fail
/// use amd_pm4::registers::regs::context::{DB_DEPTH_CONTROL, cb_color0_info};
/// let depth = DB_DEPTH_CONTROL.value(0);
/// let _ = cb_color0_info::FORMAT.extract(depth);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Register<L: Copy> {
    space: RegisterSpace,
    offset: u16,
    layout: PhantomData<fn() -> L>,
}

impl<L: Copy> Register<L> {
    // Generated descriptions validate space membership and offsets before emission.
    const fn defined(space: RegisterSpace, offset: u16) -> Self {
        Self {
            space,
            offset,
            layout: PhantomData,
        }
    }

    /// Absolute dword register address, including its space base.
    #[must_use]
    pub const fn address(self) -> u32 {
        self.space.base() + self.offset as u32
    }

    /// Register state space used by the shadow tracker.
    #[must_use]
    pub const fn space(self) -> RegisterSpace {
        self.space
    }

    /// Dword offset within the space, directly usable with the shadow tracker.
    #[must_use]
    pub const fn offset(self) -> u16 {
        self.offset
    }

    /// Creates a view of a raw register word using this register's field layout.
    ///
    /// Reserved field encodings are preserved; device constraints are separate.
    #[must_use]
    pub const fn value(self, raw: u32) -> RegisterValue<L> {
        RegisterValue {
            raw,
            layout: PhantomData,
        }
    }
}

impl<L: Copy> core::hash::Hash for Register<L> {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        self.space.hash(state);
        self.offset.hash(state);
    }
}

/// A raw register word paired with its generated field layout.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RegisterValue<L: Copy> {
    raw: u32,
    layout: PhantomData<fn() -> L>,
}

impl<L: Copy> core::hash::Hash for RegisterValue<L> {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        self.raw.hash(state);
    }
}

impl<L: Copy> RegisterValue<L> {
    /// Original raw word, including reserved or uncovered bits.
    #[must_use]
    pub const fn raw(self) -> u32 {
        self.raw
    }

    /// Reads a field whose layout matches this register value.
    #[must_use]
    pub const fn field(self, field: RegisterField<L>) -> u32 {
        field.extract(self)
    }
}

/// A checked bit field paired with the generated layout of its register.
///
/// This prevents using fields from a different layout with a typed register word.
/// No string comparison or metadata lookup occurs when reading or inserting bits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RegisterField<L: Copy> {
    field: Field,
    layout: PhantomData<fn() -> L>,
}

impl<L: Copy> RegisterField<L> {
    const fn defined(field: Field) -> Self {
        Self {
            field,
            layout: PhantomData,
        }
    }

    /// Untyped checked bit layout for diagnostics or raw-word integrations.
    #[must_use]
    pub const fn bits(self) -> Field {
        self.field
    }

    /// Extracts an unsigned field value from a word with the matching layout.
    #[must_use]
    pub const fn extract(self, value: RegisterValue<L>) -> u32 {
        self.field.extract(value.raw)
    }

    /// Replaces a matching field, rejecting overflow and preserving other bits.
    #[must_use = "an inserted field value or overflow error must be handled"]
    pub const fn insert(
        self,
        original: RegisterValue<L>,
        value: u32,
    ) -> Result<RegisterValue<L>, FieldError> {
        match self.field.insert(original.raw, value) {
            Ok(raw) => Ok(RegisterValue {
                raw,
                layout: PhantomData,
            }),
            Err(err) => Err(err),
        }
    }
}

impl<L: Copy> core::hash::Hash for RegisterField<L> {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        self.field.hash(state);
    }
}

#[cfg(test)]
#[derive(Debug)]
struct GeneratedFamily {
    first: usize,
    addresses: &'static [u32],
    at: fn(usize) -> Option<u32>,
}

include!("../data/generated.rs");

/// Looks up covered diagnostic metadata by absolute dword address.
///
/// Unknown addresses return `None`; callers may still retain their raw values.
#[must_use]
#[cold]
pub fn register_info(address: u32) -> Option<&'static RegisterInfo> {
    REGISTERS
        .binary_search_by_key(&address, |register| register.address)
        .ok()
        .map(|index| &REGISTERS[index])
}

/// Hardware shader stages, including the compute stage.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ShaderStage {
    /// Pixel shader (PS).
    Pixel,
    /// Vertex shader (VS).
    Vertex,
    /// Geometry shader (GS).
    Geometry,
    /// Export shader (ES).
    Export,
    /// Hull shader (HS).
    Hull,
    /// Local shader (LS).
    Local,
    /// Compute shader (CS).
    Compute,
}

/// Absolute dword addresses for a stage's program and common resources.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProgramRegisters {
    /// Low shader program base register.
    pub low: u32,
    /// High shader program base register.
    pub high: u32,
    /// Shader resource allocation register one.
    pub resource1: u32,
    /// Shader resource allocation register two.
    pub resource2: u32,
    /// First of 16 user-data SGPR source registers.
    pub user_data_start: u32,
}

impl ShaderStage {
    /// Program/resource/user-data register addresses for this hardware stage.
    #[must_use]
    pub const fn registers(self) -> ProgramRegisters {
        let byte_base = match self {
            Self::Pixel => 0xb000,
            Self::Vertex => 0xb100,
            Self::Geometry => 0xb200,
            Self::Export => 0xb300,
            Self::Hull => 0xb400,
            Self::Local => 0xb500,
            Self::Compute => {
                return ProgramRegisters {
                    low: 0xb830 / 4,
                    high: 0xb834 / 4,
                    resource1: 0xb848 / 4,
                    resource2: 0xb84c / 4,
                    user_data_start: 0xb900 / 4,
                };
            }
        };
        ProgramRegisters {
            low: (byte_base + 0x20) / 4,
            high: (byte_base + 0x24) / 4,
            resource1: (byte_base + 0x28) / 4,
            resource2: (byte_base + 0x2c) / 4,
            user_data_start: (byte_base + 0x30) / 4,
        }
    }

    /// Absolute register address for a user-data slot; indices 16+ are invalid.
    #[must_use]
    pub const fn user_data(self, index: u8) -> Option<u32> {
        if index < 16 {
            Some(self.registers().user_data_start + index as u32)
        } else {
            None
        }
    }
}

/// Common gfx7 shader allocation fields in `*_PGM_RSRC1`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShaderResources1(u32);

impl ShaderResources1 {
    /// Borrows the meaning of common RSRC1 bits without altering raw state.
    #[must_use]
    pub const fn from_raw(raw: u32) -> Self {
        Self(raw)
    }

    /// Original register value.
    #[must_use]
    pub const fn raw(self) -> u32 {
        self.0
    }

    /// Allocated vector registers per work item, in four-register granules.
    #[must_use]
    pub const fn vector_register_count(self) -> u32 {
        ((self.0 & 0x3f) + 1) * 4
    }

    /// Allocated scalar registers per wave, in eight-register granules.
    ///
    /// This reports the field encoding; stage/device allocation limits are separate.
    #[must_use]
    pub const fn scalar_register_count(self) -> u32 {
        (((self.0 >> 6) & 0xf) + 1) * 8
    }

    /// Wave priority encoding.
    #[must_use]
    pub const fn priority(self) -> u32 {
        (self.0 >> 10) & 3
    }

    /// Floating-point mode encoding passed to the shader core.
    #[must_use]
    pub const fn float_mode(self) -> u32 {
        (self.0 >> 12) & 0xff
    }

    /// Whether IEEE floating-point mode is requested.
    #[must_use]
    pub const fn ieee_mode(self) -> bool {
        self.0 & (1 << 23) != 0
    }
}

/// Common gfx7 shader fields in `*_PGM_RSRC2`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShaderResources2(u32);

impl ShaderResources2 {
    /// Creates a view over the common RSRC2 bits.
    #[must_use]
    pub const fn from_raw(raw: u32) -> Self {
        Self(raw)
    }

    /// Original register value.
    #[must_use]
    pub const fn raw(self) -> u32 {
        self.0
    }

    /// Whether register spilling uses scratch memory.
    #[must_use]
    pub const fn scratch_enabled(self) -> bool {
        self.0 & 1 != 0
    }

    /// Raw user SGPR count encoding (documented valid values are 0 through 16).
    #[must_use]
    pub const fn user_sgpr_count(self) -> u32 {
        (self.0 >> 1) & 0x1f
    }

    /// Whether trap processing is enabled for the wave.
    #[must_use]
    pub const fn trap_present(self) -> bool {
        self.0 & (1 << 6) != 0
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;
    use proptest::prelude::*;
    use std::collections::BTreeMap;

    #[derive(Clone, Debug)]
    struct DescribedField {
        name: String,
        shift: u8,
        width: u8,
        mask: u32,
    }

    #[derive(Debug)]
    struct DescribedRegister {
        address: u32,
        name: String,
        fields: Vec<DescribedField>,
    }

    fn parse_fields(description: &str) -> Vec<DescribedField> {
        description
            .split(',')
            .map(|field| {
                let parts: Vec<_> = field.split(':').collect();
                assert_eq!(parts.len(), 3, "source field schema");
                let shift: u8 = parts[1].parse().expect("source shift");
                let width: u8 = parts[2].parse().expect("source width");
                assert!(width > 0 && u16::from(shift) + u16::from(width) <= 32);
                let mask = u32::try_from(((1_u64 << width) - 1) << shift)
                    .expect("source fields fit one word");
                DescribedField {
                    name: parts[0].to_owned(),
                    shift,
                    width,
                    mask,
                }
            })
            .collect()
    }

    fn describe_register(
        records: &mut Vec<DescribedRegister>,
        layouts: &BTreeMap<String, Vec<DescribedField>>,
        byte_address: u32,
        name: String,
        layout: &str,
    ) {
        assert_eq!(byte_address % 4, 0, "source register alignment");
        let fields = if layout.is_empty() {
            Vec::new()
        } else {
            layouts.get(layout).expect("source layout exists").clone()
        };
        records.push(DescribedRegister {
            address: byte_address / 4,
            name,
            fields,
        });
    }

    fn parse_own_description() -> Vec<DescribedRegister> {
        let mut layouts = BTreeMap::<String, Vec<DescribedField>>::new();
        let mut records = Vec::new();
        for line in include_str!("../data/gfx7.txt").lines() {
            if line.starts_with('#') || line.trim().is_empty() {
                continue;
            }
            let parts: Vec<_> = line.split('|').collect();
            match parts[0] {
                "F" => {
                    assert_eq!(parts.len(), 3, "source field record schema");
                    assert!(
                        layouts
                            .insert(parts[1].to_owned(), parse_fields(parts[2]))
                            .is_none()
                    );
                }
                "A" => {
                    assert_eq!(parts.len(), 4, "source inherited field schema");
                    let mut fields = layouts.get(parts[2]).expect("source parent exists").clone();
                    fields.extend(parse_fields(parts[3]));
                    assert!(layouts.insert(parts[1].to_owned(), fields).is_none());
                }
                "R" => {
                    assert_eq!(parts.len(), 4, "source register record schema");
                    describe_register(
                        &mut records,
                        &layouts,
                        u32::from_str_radix(parts[1], 16).expect("source byte address"),
                        parts[2].to_owned(),
                        parts[3],
                    );
                }
                "G" => {
                    assert!(
                        matches!(parts.len(), 6 | 7),
                        "source register family schema"
                    );
                    let start = u32::from_str_radix(parts[1], 16).expect("source family start");
                    let count: u32 = parts[2].parse().expect("source family count");
                    let stride: u32 = parts[3].parse().expect("source family stride");
                    let first: u32 = parts
                        .get(6)
                        .map_or(0, |first| first.parse().expect("source family index"));
                    for index in 0..count {
                        let byte_address = start
                            .checked_add(index.checked_mul(stride).expect("source stride fits"))
                            .expect("source family address fits");
                        let slot = first.checked_add(index).expect("source slot fits");
                        describe_register(
                            &mut records,
                            &layouts,
                            byte_address,
                            parts[4].replace("{i}", &slot.to_string()),
                            parts[5],
                        );
                    }
                }
                _ => assert_eq!(parts[0], "known record kind", "unrecognized source schema"),
            }
        }
        records.sort_unstable_by_key(|register| register.address);
        records
    }

    fn assert_description_matches(records: &[RegisterInfo], description: &[DescribedRegister]) {
        assert_eq!(records.len(), description.len(), "generated register count");
        for (actual, expected) in records.iter().zip(description) {
            assert_eq!(actual.name, expected.name);
            assert_eq!(actual.address, expected.address, "{}", actual.name);
            assert_eq!(
                actual.fields.len(),
                expected.fields.len(),
                "{}",
                actual.name
            );
            for (field, described) in actual.fields.iter().zip(&expected.fields) {
                assert_eq!(field.name, described.name, "{}", actual.name);
                assert_eq!(field.field.shift(), described.shift);
                assert_eq!(field.field.width(), described.width);
                assert_eq!(field.field.mask(), described.mask);
            }
        }
    }

    #[test]
    fn generated_metadata_and_typed_constants_match_own_description() {
        let description = parse_own_description();
        assert_description_matches(REGISTERS, &description);
        assert_description_matches(TYPED_REGISTERS, &description);
    }

    #[test]
    fn every_generated_family_covers_and_checks_its_slots() {
        for family in GENERATED_FAMILIES {
            for (offset, &address) in family.addresses.iter().enumerate() {
                assert_eq!((family.at)(family.first + offset), Some(address));
            }
            if family.first > 0 {
                assert_eq!((family.at)(family.first - 1), None);
            }
            assert_eq!((family.at)(family.first + family.addresses.len()), None);
            assert_eq!((family.at)(usize::MAX), None);
        }
    }

    #[test]
    fn typed_renderer_fields_preserve_other_bits_and_reject_overflow() {
        use regs::context::{DB_DEPTH_CONTROL, cb_color0_info, db_depth_control};
        let depth = DB_DEPTH_CONTROL.value(u32::MAX);
        let changed = db_depth_control::ZFUNC
            .insert(depth, 5)
            .expect("depth compare encoding");
        assert_eq!(changed.field(db_depth_control::ZFUNC), 5);
        assert_eq!(db_depth_control::Z_ENABLE.extract(changed), 1);
        assert_eq!(changed.raw() & !0x70, !0x70);
        assert_eq!(
            db_depth_control::ZFUNC.insert(depth, 8),
            Err(FieldError::ValueTooWide)
        );
        assert_eq!(DB_DEPTH_CONTROL.space(), RegisterSpace::Context);
        assert_eq!(DB_DEPTH_CONTROL.offset(), 0x200);
        let color = regs::context::cb_color_info(7)
            .expect("last color target")
            .value(10 << 2);
        assert_eq!(cb_color0_info::FORMAT.extract(color), 10);
        assert_eq!(regs::context::cb_color_info(8), None);
        assert_eq!(
            regs::context::pa_cl_vport_xscale(0),
            Some(regs::context::PA_CL_VPORT_XSCALE)
        );
        assert_eq!(
            regs::shader::spi_shader_user_data_vs(15)
                .expect("last SGPR")
                .address(),
            0xb16c / 4
        );
        assert_eq!(regs::shader::spi_shader_user_data_vs(16), None);
    }

    #[test]
    fn tracked_window_boundaries() {
        for space in RegisterSpace::ALL {
            assert_eq!(RegisterSpace::from_address(space.base()), Some((space, 0)));
            let length = u32::try_from(space.len()).expect("small register window");
            assert_eq!(
                RegisterSpace::from_address(space.base() + length - 1),
                Some((space, space.len() - 1))
            );
        }
        assert_eq!(RegisterSpace::from_address(0x3000), None);
        assert_eq!(RegisterSpace::from_address(0x1_0000), None);
        assert_eq!(RegisterSpace::from_address(u32::MAX), None);
    }

    #[test]
    fn generated_table_is_consistent() {
        let mut previous = None;
        for register in REGISTERS {
            assert!(previous.is_none_or(|address| address < register.address));
            assert_eq!(register_info(register.address), Some(register));
            assert_eq!(
                RegisterSpace::from_address(register.address),
                Some((
                    register.space,
                    (register.address - register.space.base()) as usize
                ))
            );
            let mut occupied = 0;
            for field in register.fields {
                assert_eq!(occupied & field.field.mask(), 0);
                occupied |= field.field.mask();
                assert_eq!(
                    Field::new(field.field.shift(), field.field.width()),
                    Ok(field.field)
                );
            }
            previous = Some(register.address);
        }
        assert!(register_info(0).is_none());
    }

    #[test]
    fn documented_shader_and_depth_answers() {
        let ps = ShaderStage::Pixel.registers();
        assert_eq!(ps.low * 4, 0xb020);
        assert_eq!(ShaderStage::Compute.registers().resource2 * 4, 0xb84c);
        assert_eq!(ShaderStage::Hull.user_data(15), Some(0xb46c / 4));
        assert_eq!(ShaderStage::Hull.user_data(16), None);
        let resources = ShaderResources1::from_raw(5 | (3 << 6) | (0xc0 << 12));
        assert_eq!(resources.vector_register_count(), 24);
        assert_eq!(resources.scalar_register_count(), 32);
        assert_eq!(resources.float_mode(), 0xc0);
        let depth = regs::context::DB_DEPTH_CONTROL.value(5 << 4);
        assert_eq!(regs::context::db_depth_control::ZFUNC.extract(depth), 5);
        let full = Field::new(0, 32).expect("full dword");
        assert_eq!(full.insert(0, u32::MAX), Ok(u32::MAX));
        assert_eq!(Field::new(31, 2), Err(FieldError::InvalidRange));
        assert_eq!(Field::new(0, 0), Err(FieldError::InvalidRange));
    }

    proptest! {
        #[test]
        fn arbitrary_family_indices_never_panic(index in any::<usize>()) {
            for family in GENERATED_FAMILIES {
                let address = (family.at)(index);
                if index >= family.first && index - family.first < family.addresses.len() {
                    prop_assert_eq!(address, Some(family.addresses[index - family.first]));
                } else {
                    prop_assert_eq!(address, None);
                }
            }
        }

        #[test]
        fn typed_depth_field_round_trips(raw in any::<u32>(), function in 0_u32..8) {
            let original = regs::context::DB_DEPTH_CONTROL.value(raw);
            let field = regs::context::db_depth_control::ZFUNC;
            let updated = field.insert(original, function).expect("bounded compare value");
            prop_assert_eq!(field.extract(updated), function);
            prop_assert_eq!(updated.raw() & !field.bits().mask(), raw & !field.bits().mask());
        }

        #[test]
        fn arbitrary_field_layouts_and_values_never_panic(
            shift in any::<u8>(), width in any::<u8>(), register in any::<u32>(), value in any::<u32>()
        ) {
            if let Ok(field) = Field::new(shift, width) {
                match field.insert(register, value) {
                    Ok(updated) => {
                        prop_assert_eq!(field.extract(updated), value);
                        prop_assert_eq!(updated & !field.mask(), register & !field.mask());
                    }
                    Err(error) => {
                        prop_assert_eq!(error, FieldError::ValueTooWide);
                        prop_assert!(value > (field.mask() >> field.shift()));
                    }
                }
            } else {
                prop_assert!(width == 0 || shift >= 32 || u16::from(shift) + u16::from(width) > 32);
            }
        }

        #[test]
        fn every_valid_field_round_trips(
            shift in 0_u8..32, width_seed in any::<u8>(), raw in any::<u32>(), original in any::<u32>()
        ) {
            let width = 1 + width_seed % (32 - shift);
            let field = Field::new(shift, width).expect("generated valid field");
            let value = raw & (field.mask() >> shift);
            let updated = field.insert(original, value).expect("masked field value");
            prop_assert_eq!(field.extract(updated), value);
            prop_assert_eq!(updated & !field.mask(), original & !field.mask());
        }

        #[test]
        fn arbitrary_register_addresses_never_panic(address in any::<u32>()) {
            if let Some((space, offset)) = RegisterSpace::from_address(address) {
                prop_assert!(offset < space.len());
                prop_assert_eq!(space.base() + u32::try_from(offset).expect("bounded offset"), address);
            }
            if let Some(register) = register_info(address) {
                prop_assert_eq!(register.address, address);
            }
        }
    }
}
