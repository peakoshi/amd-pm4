// Pre-generated gfx7 register table; verified against data/gfx7.txt by unit tests.
/// Marker layouts and typed fields shared by registers with the same covered bits.
#[doc(hidden)]
pub mod field_layouts {
    use super::{Field, RegisterField};
    /// Registers whose field metadata is uncovered.
    pub mod opaque {
        /// Marker for an opaque register word.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
    }
    /// Typed fields for the `DATA` description layout.
    pub mod data {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `DATA` in register bits 31:0.
        pub const DATA: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 0,
            width: 32,
            mask: 0xffff_ffff,
        });
    }
    /// Typed fields for the `PROGRAM_LO` description layout.
    pub mod program_lo {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `MEM_BASE` in register bits 31:0.
        pub const MEM_BASE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 0,
            width: 32,
            mask: 0xffff_ffff,
        });
    }
    /// Typed fields for the `PROGRAM_HI` description layout.
    pub mod program_hi {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `MEM_BASE` in register bits 7:0.
        pub const MEM_BASE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 0,
            width: 8,
            mask: 0x0000_00ff,
        });
    }
    /// Typed fields for the `R1_PS` description layout.
    pub mod r1_ps {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `VGPRS` in register bits 5:0.
        pub const VGPRS: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 0,
            width: 6,
            mask: 0x0000_003f,
        });
        /// `SGPRS` in register bits 9:6.
        pub const SGPRS: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 6,
            width: 4,
            mask: 0x0000_03c0,
        });
        /// `PRIORITY` in register bits 11:10.
        pub const PRIORITY: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 10,
            width: 2,
            mask: 0x0000_0c00,
        });
        /// `FLOAT_MODE` in register bits 19:12.
        pub const FLOAT_MODE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 12,
            width: 8,
            mask: 0x000f_f000,
        });
        /// `PRIV` in register bits 20:20.
        pub const PRIV: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 20,
            width: 1,
            mask: 0x0010_0000,
        });
        /// `DX10_CLAMP` in register bits 21:21.
        pub const DX10_CLAMP: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 21,
            width: 1,
            mask: 0x0020_0000,
        });
        /// `DEBUG_MODE` in register bits 22:22.
        pub const DEBUG_MODE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 22,
            width: 1,
            mask: 0x0040_0000,
        });
        /// `IEEE_MODE` in register bits 23:23.
        pub const IEEE_MODE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 23,
            width: 1,
            mask: 0x0080_0000,
        });
        /// `CU_GROUP_DISABLE` in register bits 24:24.
        pub const CU_GROUP_DISABLE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 24,
            width: 1,
            mask: 0x0100_0000,
        });
        /// `CACHE_CTL` in register bits 27:25.
        pub const CACHE_CTL: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 25,
            width: 3,
            mask: 0x0e00_0000,
        });
        /// `CDBG_USER` in register bits 28:28.
        pub const CDBG_USER: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 28,
            width: 1,
            mask: 0x1000_0000,
        });
    }
    /// Typed fields for the `R1_VS_ES` description layout.
    pub mod r1_vs_es {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `VGPRS` in register bits 5:0.
        pub const VGPRS: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 0,
            width: 6,
            mask: 0x0000_003f,
        });
        /// `SGPRS` in register bits 9:6.
        pub const SGPRS: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 6,
            width: 4,
            mask: 0x0000_03c0,
        });
        /// `PRIORITY` in register bits 11:10.
        pub const PRIORITY: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 10,
            width: 2,
            mask: 0x0000_0c00,
        });
        /// `FLOAT_MODE` in register bits 19:12.
        pub const FLOAT_MODE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 12,
            width: 8,
            mask: 0x000f_f000,
        });
        /// `PRIV` in register bits 20:20.
        pub const PRIV: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 20,
            width: 1,
            mask: 0x0010_0000,
        });
        /// `DX10_CLAMP` in register bits 21:21.
        pub const DX10_CLAMP: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 21,
            width: 1,
            mask: 0x0020_0000,
        });
        /// `DEBUG_MODE` in register bits 22:22.
        pub const DEBUG_MODE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 22,
            width: 1,
            mask: 0x0040_0000,
        });
        /// `IEEE_MODE` in register bits 23:23.
        pub const IEEE_MODE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 23,
            width: 1,
            mask: 0x0080_0000,
        });
        /// `VGPR_COMP_CNT` in register bits 25:24.
        pub const VGPR_COMP_CNT: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 24,
            width: 2,
            mask: 0x0300_0000,
        });
        /// `CU_GROUP_ENABLE` in register bits 26:26.
        pub const CU_GROUP_ENABLE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 26,
            width: 1,
            mask: 0x0400_0000,
        });
        /// `CACHE_CTL` in register bits 29:27.
        pub const CACHE_CTL: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 27,
            width: 3,
            mask: 0x3800_0000,
        });
        /// `CDBG_USER` in register bits 30:30.
        pub const CDBG_USER: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 30,
            width: 1,
            mask: 0x4000_0000,
        });
    }
    /// Typed fields for the `R1_GS` description layout.
    pub mod r1_gs {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `VGPRS` in register bits 5:0.
        pub const VGPRS: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 0,
            width: 6,
            mask: 0x0000_003f,
        });
        /// `SGPRS` in register bits 9:6.
        pub const SGPRS: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 6,
            width: 4,
            mask: 0x0000_03c0,
        });
        /// `PRIORITY` in register bits 11:10.
        pub const PRIORITY: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 10,
            width: 2,
            mask: 0x0000_0c00,
        });
        /// `FLOAT_MODE` in register bits 19:12.
        pub const FLOAT_MODE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 12,
            width: 8,
            mask: 0x000f_f000,
        });
        /// `PRIV` in register bits 20:20.
        pub const PRIV: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 20,
            width: 1,
            mask: 0x0010_0000,
        });
        /// `DX10_CLAMP` in register bits 21:21.
        pub const DX10_CLAMP: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 21,
            width: 1,
            mask: 0x0020_0000,
        });
        /// `DEBUG_MODE` in register bits 22:22.
        pub const DEBUG_MODE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 22,
            width: 1,
            mask: 0x0040_0000,
        });
        /// `IEEE_MODE` in register bits 23:23.
        pub const IEEE_MODE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 23,
            width: 1,
            mask: 0x0080_0000,
        });
        /// `CU_GROUP_ENABLE` in register bits 24:24.
        pub const CU_GROUP_ENABLE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 24,
            width: 1,
            mask: 0x0100_0000,
        });
        /// `CACHE_CTL` in register bits 27:25.
        pub const CACHE_CTL: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 25,
            width: 3,
            mask: 0x0e00_0000,
        });
        /// `CDBG_USER` in register bits 28:28.
        pub const CDBG_USER: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 28,
            width: 1,
            mask: 0x1000_0000,
        });
    }
    /// Typed fields for the `R1_HS` description layout.
    pub mod r1_hs {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `VGPRS` in register bits 5:0.
        pub const VGPRS: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 0,
            width: 6,
            mask: 0x0000_003f,
        });
        /// `SGPRS` in register bits 9:6.
        pub const SGPRS: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 6,
            width: 4,
            mask: 0x0000_03c0,
        });
        /// `PRIORITY` in register bits 11:10.
        pub const PRIORITY: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 10,
            width: 2,
            mask: 0x0000_0c00,
        });
        /// `FLOAT_MODE` in register bits 19:12.
        pub const FLOAT_MODE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 12,
            width: 8,
            mask: 0x000f_f000,
        });
        /// `PRIV` in register bits 20:20.
        pub const PRIV: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 20,
            width: 1,
            mask: 0x0010_0000,
        });
        /// `DX10_CLAMP` in register bits 21:21.
        pub const DX10_CLAMP: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 21,
            width: 1,
            mask: 0x0020_0000,
        });
        /// `DEBUG_MODE` in register bits 22:22.
        pub const DEBUG_MODE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 22,
            width: 1,
            mask: 0x0040_0000,
        });
        /// `IEEE_MODE` in register bits 23:23.
        pub const IEEE_MODE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 23,
            width: 1,
            mask: 0x0080_0000,
        });
        /// `CACHE_CTL` in register bits 26:24.
        pub const CACHE_CTL: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 24,
            width: 3,
            mask: 0x0700_0000,
        });
        /// `CDBG_USER` in register bits 27:27.
        pub const CDBG_USER: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 27,
            width: 1,
            mask: 0x0800_0000,
        });
    }
    /// Typed fields for the `R1_LS` description layout.
    pub mod r1_ls {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `VGPRS` in register bits 5:0.
        pub const VGPRS: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 0,
            width: 6,
            mask: 0x0000_003f,
        });
        /// `SGPRS` in register bits 9:6.
        pub const SGPRS: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 6,
            width: 4,
            mask: 0x0000_03c0,
        });
        /// `PRIORITY` in register bits 11:10.
        pub const PRIORITY: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 10,
            width: 2,
            mask: 0x0000_0c00,
        });
        /// `FLOAT_MODE` in register bits 19:12.
        pub const FLOAT_MODE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 12,
            width: 8,
            mask: 0x000f_f000,
        });
        /// `PRIV` in register bits 20:20.
        pub const PRIV: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 20,
            width: 1,
            mask: 0x0010_0000,
        });
        /// `DX10_CLAMP` in register bits 21:21.
        pub const DX10_CLAMP: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 21,
            width: 1,
            mask: 0x0020_0000,
        });
        /// `DEBUG_MODE` in register bits 22:22.
        pub const DEBUG_MODE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 22,
            width: 1,
            mask: 0x0040_0000,
        });
        /// `IEEE_MODE` in register bits 23:23.
        pub const IEEE_MODE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 23,
            width: 1,
            mask: 0x0080_0000,
        });
        /// `VGPR_COMP_CNT` in register bits 25:24.
        pub const VGPR_COMP_CNT: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 24,
            width: 2,
            mask: 0x0300_0000,
        });
        /// `CACHE_CTL` in register bits 28:26.
        pub const CACHE_CTL: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 26,
            width: 3,
            mask: 0x1c00_0000,
        });
        /// `CDBG_USER` in register bits 29:29.
        pub const CDBG_USER: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 29,
            width: 1,
            mask: 0x2000_0000,
        });
    }
    /// Typed fields for the `R1_CS` description layout.
    pub mod r1_cs {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `VGPRS` in register bits 5:0.
        pub const VGPRS: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 0,
            width: 6,
            mask: 0x0000_003f,
        });
        /// `SGPRS` in register bits 9:6.
        pub const SGPRS: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 6,
            width: 4,
            mask: 0x0000_03c0,
        });
        /// `PRIORITY` in register bits 11:10.
        pub const PRIORITY: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 10,
            width: 2,
            mask: 0x0000_0c00,
        });
        /// `FLOAT_MODE` in register bits 19:12.
        pub const FLOAT_MODE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 12,
            width: 8,
            mask: 0x000f_f000,
        });
        /// `PRIV` in register bits 20:20.
        pub const PRIV: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 20,
            width: 1,
            mask: 0x0010_0000,
        });
        /// `DX10_CLAMP` in register bits 21:21.
        pub const DX10_CLAMP: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 21,
            width: 1,
            mask: 0x0020_0000,
        });
        /// `DEBUG_MODE` in register bits 22:22.
        pub const DEBUG_MODE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 22,
            width: 1,
            mask: 0x0040_0000,
        });
        /// `IEEE_MODE` in register bits 23:23.
        pub const IEEE_MODE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 23,
            width: 1,
            mask: 0x0080_0000,
        });
        /// `BULKY` in register bits 24:24.
        pub const BULKY: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 24,
            width: 1,
            mask: 0x0100_0000,
        });
        /// `CDBG_USER` in register bits 25:25.
        pub const CDBG_USER: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 25,
            width: 1,
            mask: 0x0200_0000,
        });
    }
    /// Typed fields for the `R2_PS` description layout.
    pub mod r2_ps {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `SCRATCH_EN` in register bits 0:0.
        pub const SCRATCH_EN: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 0,
            width: 1,
            mask: 0x0000_0001,
        });
        /// `USER_SGPR` in register bits 5:1.
        pub const USER_SGPR: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 1,
            width: 5,
            mask: 0x0000_003e,
        });
        /// `TRAP_PRESENT` in register bits 6:6.
        pub const TRAP_PRESENT: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 6,
            width: 1,
            mask: 0x0000_0040,
        });
        /// `WAVE_CNT_EN` in register bits 7:7.
        pub const WAVE_CNT_EN: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 7,
            width: 1,
            mask: 0x0000_0080,
        });
        /// `EXTRA_LDS_SIZE` in register bits 15:8.
        pub const EXTRA_LDS_SIZE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 8,
            width: 8,
            mask: 0x0000_ff00,
        });
        /// `EXCP_EN` in register bits 24:16.
        pub const EXCP_EN: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 16,
            width: 9,
            mask: 0x01ff_0000,
        });
    }
    /// Typed fields for the `R2_VS` description layout.
    pub mod r2_vs {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `SCRATCH_EN` in register bits 0:0.
        pub const SCRATCH_EN: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 0,
            width: 1,
            mask: 0x0000_0001,
        });
        /// `USER_SGPR` in register bits 5:1.
        pub const USER_SGPR: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 1,
            width: 5,
            mask: 0x0000_003e,
        });
        /// `TRAP_PRESENT` in register bits 6:6.
        pub const TRAP_PRESENT: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 6,
            width: 1,
            mask: 0x0000_0040,
        });
        /// `OC_LDS_EN` in register bits 7:7.
        pub const OC_LDS_EN: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 7,
            width: 1,
            mask: 0x0000_0080,
        });
        /// `SO_BASE0_EN` in register bits 8:8.
        pub const SO_BASE0_EN: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 8,
            width: 1,
            mask: 0x0000_0100,
        });
        /// `SO_BASE1_EN` in register bits 9:9.
        pub const SO_BASE1_EN: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 9,
            width: 1,
            mask: 0x0000_0200,
        });
        /// `SO_BASE2_EN` in register bits 10:10.
        pub const SO_BASE2_EN: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 10,
            width: 1,
            mask: 0x0000_0400,
        });
        /// `SO_BASE3_EN` in register bits 11:11.
        pub const SO_BASE3_EN: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 11,
            width: 1,
            mask: 0x0000_0800,
        });
        /// `SO_EN` in register bits 12:12.
        pub const SO_EN: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 12,
            width: 1,
            mask: 0x0000_1000,
        });
        /// `EXCP_EN` in register bits 21:13.
        pub const EXCP_EN: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 13,
            width: 9,
            mask: 0x003f_e000,
        });
    }
    /// Typed fields for the `R2_GS` description layout.
    pub mod r2_gs {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `SCRATCH_EN` in register bits 0:0.
        pub const SCRATCH_EN: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 0,
            width: 1,
            mask: 0x0000_0001,
        });
        /// `USER_SGPR` in register bits 5:1.
        pub const USER_SGPR: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 1,
            width: 5,
            mask: 0x0000_003e,
        });
        /// `TRAP_PRESENT` in register bits 6:6.
        pub const TRAP_PRESENT: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 6,
            width: 1,
            mask: 0x0000_0040,
        });
        /// `EXCP_EN` in register bits 15:7.
        pub const EXCP_EN: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 7,
            width: 9,
            mask: 0x0000_ff80,
        });
    }
    /// Typed fields for the `R2_ES` description layout.
    pub mod r2_es {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `SCRATCH_EN` in register bits 0:0.
        pub const SCRATCH_EN: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 0,
            width: 1,
            mask: 0x0000_0001,
        });
        /// `USER_SGPR` in register bits 5:1.
        pub const USER_SGPR: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 1,
            width: 5,
            mask: 0x0000_003e,
        });
        /// `TRAP_PRESENT` in register bits 6:6.
        pub const TRAP_PRESENT: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 6,
            width: 1,
            mask: 0x0000_0040,
        });
        /// `OC_LDS_EN` in register bits 7:7.
        pub const OC_LDS_EN: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 7,
            width: 1,
            mask: 0x0000_0080,
        });
        /// `EXCP_EN` in register bits 16:8.
        pub const EXCP_EN: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 8,
            width: 9,
            mask: 0x0001_ff00,
        });
        /// `LDS_SIZE` in register bits 28:20.
        pub const LDS_SIZE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 20,
            width: 9,
            mask: 0x1ff0_0000,
        });
    }
    /// Typed fields for the `R2_HS` description layout.
    pub mod r2_hs {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `SCRATCH_EN` in register bits 0:0.
        pub const SCRATCH_EN: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 0,
            width: 1,
            mask: 0x0000_0001,
        });
        /// `USER_SGPR` in register bits 5:1.
        pub const USER_SGPR: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 1,
            width: 5,
            mask: 0x0000_003e,
        });
        /// `TRAP_PRESENT` in register bits 6:6.
        pub const TRAP_PRESENT: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 6,
            width: 1,
            mask: 0x0000_0040,
        });
        /// `OC_LDS_EN` in register bits 7:7.
        pub const OC_LDS_EN: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 7,
            width: 1,
            mask: 0x0000_0080,
        });
        /// `TG_SIZE_EN` in register bits 8:8.
        pub const TG_SIZE_EN: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 8,
            width: 1,
            mask: 0x0000_0100,
        });
        /// `EXCP_EN` in register bits 17:9.
        pub const EXCP_EN: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 9,
            width: 9,
            mask: 0x0003_fe00,
        });
    }
    /// Typed fields for the `R2_LS` description layout.
    pub mod r2_ls {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `SCRATCH_EN` in register bits 0:0.
        pub const SCRATCH_EN: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 0,
            width: 1,
            mask: 0x0000_0001,
        });
        /// `USER_SGPR` in register bits 5:1.
        pub const USER_SGPR: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 1,
            width: 5,
            mask: 0x0000_003e,
        });
        /// `TRAP_PRESENT` in register bits 6:6.
        pub const TRAP_PRESENT: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 6,
            width: 1,
            mask: 0x0000_0040,
        });
        /// `LDS_SIZE` in register bits 15:7.
        pub const LDS_SIZE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 7,
            width: 9,
            mask: 0x0000_ff80,
        });
        /// `EXCP_EN` in register bits 24:16.
        pub const EXCP_EN: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 16,
            width: 9,
            mask: 0x01ff_0000,
        });
    }
    /// Typed fields for the `R2_CS` description layout.
    pub mod r2_cs {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `SCRATCH_EN` in register bits 0:0.
        pub const SCRATCH_EN: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 0,
            width: 1,
            mask: 0x0000_0001,
        });
        /// `USER_SGPR` in register bits 5:1.
        pub const USER_SGPR: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 1,
            width: 5,
            mask: 0x0000_003e,
        });
        /// `TRAP_PRESENT` in register bits 6:6.
        pub const TRAP_PRESENT: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 6,
            width: 1,
            mask: 0x0000_0040,
        });
        /// `TGID_X_EN` in register bits 7:7.
        pub const TGID_X_EN: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 7,
            width: 1,
            mask: 0x0000_0080,
        });
        /// `TGID_Y_EN` in register bits 8:8.
        pub const TGID_Y_EN: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 8,
            width: 1,
            mask: 0x0000_0100,
        });
        /// `TGID_Z_EN` in register bits 9:9.
        pub const TGID_Z_EN: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 9,
            width: 1,
            mask: 0x0000_0200,
        });
        /// `TG_SIZE_EN` in register bits 10:10.
        pub const TG_SIZE_EN: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 10,
            width: 1,
            mask: 0x0000_0400,
        });
        /// `TIDIG_COMP_CNT` in register bits 12:11.
        pub const TIDIG_COMP_CNT: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 11,
            width: 2,
            mask: 0x0000_1800,
        });
        /// `EXCP_EN_MSB` in register bits 14:13.
        pub const EXCP_EN_MSB: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 13,
            width: 2,
            mask: 0x0000_6000,
        });
        /// `LDS_SIZE` in register bits 23:15.
        pub const LDS_SIZE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 15,
            width: 9,
            mask: 0x00ff_8000,
        });
        /// `EXCP_EN` in register bits 30:24.
        pub const EXCP_EN: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 24,
            width: 7,
            mask: 0x7f00_0000,
        });
    }
    /// Typed fields for the `R3` description layout.
    pub mod r3 {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `CU_EN` in register bits 15:0.
        pub const CU_EN: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 0,
            width: 16,
            mask: 0x0000_ffff,
        });
        /// `WAVE_LIMIT` in register bits 21:16.
        pub const WAVE_LIMIT: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 16,
            width: 6,
            mask: 0x003f_0000,
        });
        /// `LOCK_LOW_THRESHOLD` in register bits 25:22.
        pub const LOCK_LOW_THRESHOLD: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 22,
            width: 4,
            mask: 0x03c0_0000,
        });
    }
    /// Typed fields for the `R3_HS` description layout.
    pub mod r3_hs {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `WAVE_LIMIT` in register bits 5:0.
        pub const WAVE_LIMIT: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 0,
            width: 6,
            mask: 0x0000_003f,
        });
        /// `LOCK_LOW_THRESHOLD` in register bits 9:6.
        pub const LOCK_LOW_THRESHOLD: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 6,
            width: 4,
            mask: 0x0000_03c0,
        });
    }
    /// Typed fields for the `COMPUTE_HI` description layout.
    pub mod compute_hi {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `DATA` in register bits 7:0.
        pub const DATA: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 0,
            width: 8,
            mask: 0x0000_00ff,
        });
        /// `INST_ATC` in register bits 8:8.
        pub const INST_ATC: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 8,
            width: 1,
            mask: 0x0000_0100,
        });
    }
    /// Typed fields for the `THREAD` description layout.
    pub mod thread {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `NUM_THREAD_FULL` in register bits 15:0.
        pub const NUM_THREAD_FULL: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 0,
            width: 16,
            mask: 0x0000_ffff,
        });
        /// `NUM_THREAD_PARTIAL` in register bits 31:16.
        pub const NUM_THREAD_PARTIAL: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 16,
            width: 16,
            mask: 0xffff_0000,
        });
    }
    /// Typed fields for the `DISPATCH` description layout.
    pub mod dispatch {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `COMPUTE_SHADER_EN` in register bits 0:0.
        pub const COMPUTE_SHADER_EN: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 0,
            width: 1,
            mask: 0x0000_0001,
        });
        /// `PARTIAL_TG_EN` in register bits 1:1.
        pub const PARTIAL_TG_EN: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 1,
            width: 1,
            mask: 0x0000_0002,
        });
        /// `FORCE_START_AT_000` in register bits 2:2.
        pub const FORCE_START_AT_000: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 2,
            width: 1,
            mask: 0x0000_0004,
        });
        /// `ORDERED_APPEND_ENBL` in register bits 3:3.
        pub const ORDERED_APPEND_ENBL: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 3,
            width: 1,
            mask: 0x0000_0008,
        });
        /// `ORDERED_APPEND_MODE` in register bits 4:4.
        pub const ORDERED_APPEND_MODE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 4,
            width: 1,
            mask: 0x0000_0010,
        });
        /// `USE_THREAD_DIMENSIONS` in register bits 5:5.
        pub const USE_THREAD_DIMENSIONS: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 5,
            width: 1,
            mask: 0x0000_0020,
        });
        /// `ORDER_MODE` in register bits 6:6.
        pub const ORDER_MODE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 6,
            width: 1,
            mask: 0x0000_0040,
        });
        /// `DISPATCH_CACHE_CNTL` in register bits 9:7.
        pub const DISPATCH_CACHE_CNTL: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 7,
            width: 3,
            mask: 0x0000_0380,
        });
        /// `SCALAR_L1_INV_VOL` in register bits 10:10.
        pub const SCALAR_L1_INV_VOL: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 10,
            width: 1,
            mask: 0x0000_0400,
        });
        /// `VECTOR_L1_INV_VOL` in register bits 11:11.
        pub const VECTOR_L1_INV_VOL: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 11,
            width: 1,
            mask: 0x0000_0800,
        });
        /// `DATA_ATC` in register bits 12:12.
        pub const DATA_ATC: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 12,
            width: 1,
            mask: 0x0000_1000,
        });
        /// `RESTORE` in register bits 14:14.
        pub const RESTORE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 14,
            width: 1,
            mask: 0x0000_4000,
        });
    }
    /// Typed fields for the `BLEND` description layout.
    pub mod blend {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `COLOR_SRCBLEND` in register bits 4:0.
        pub const COLOR_SRCBLEND: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 0,
            width: 5,
            mask: 0x0000_001f,
        });
        /// `COLOR_COMB_FCN` in register bits 7:5.
        pub const COLOR_COMB_FCN: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 5,
            width: 3,
            mask: 0x0000_00e0,
        });
        /// `COLOR_DESTBLEND` in register bits 12:8.
        pub const COLOR_DESTBLEND: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 8,
            width: 5,
            mask: 0x0000_1f00,
        });
        /// `ALPHA_SRCBLEND` in register bits 20:16.
        pub const ALPHA_SRCBLEND: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 16,
            width: 5,
            mask: 0x001f_0000,
        });
        /// `ALPHA_COMB_FCN` in register bits 23:21.
        pub const ALPHA_COMB_FCN: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 21,
            width: 3,
            mask: 0x00e0_0000,
        });
        /// `ALPHA_DESTBLEND` in register bits 28:24.
        pub const ALPHA_DESTBLEND: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 24,
            width: 5,
            mask: 0x1f00_0000,
        });
        /// `SEPARATE_ALPHA_BLEND` in register bits 29:29.
        pub const SEPARATE_ALPHA_BLEND: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 29,
            width: 1,
            mask: 0x2000_0000,
        });
        /// `ENABLE` in register bits 30:30.
        pub const ENABLE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 30,
            width: 1,
            mask: 0x4000_0000,
        });
        /// `DISABLE_ROP3` in register bits 31:31.
        pub const DISABLE_ROP3: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 31,
            width: 1,
            mask: 0x8000_0000,
        });
    }
    /// Typed fields for the `COLOR_INFO` description layout.
    pub mod color_info {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `ENDIAN` in register bits 1:0.
        pub const ENDIAN: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 0,
            width: 2,
            mask: 0x0000_0003,
        });
        /// `FORMAT` in register bits 6:2.
        pub const FORMAT: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 2,
            width: 5,
            mask: 0x0000_007c,
        });
        /// `LINEAR_GENERAL` in register bits 7:7.
        pub const LINEAR_GENERAL: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 7,
            width: 1,
            mask: 0x0000_0080,
        });
        /// `NUMBER_TYPE` in register bits 10:8.
        pub const NUMBER_TYPE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 8,
            width: 3,
            mask: 0x0000_0700,
        });
        /// `COMP_SWAP` in register bits 12:11.
        pub const COMP_SWAP: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 11,
            width: 2,
            mask: 0x0000_1800,
        });
        /// `FAST_CLEAR` in register bits 13:13.
        pub const FAST_CLEAR: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 13,
            width: 1,
            mask: 0x0000_2000,
        });
        /// `COMPRESSION` in register bits 14:14.
        pub const COMPRESSION: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 14,
            width: 1,
            mask: 0x0000_4000,
        });
        /// `BLEND_CLAMP` in register bits 15:15.
        pub const BLEND_CLAMP: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 15,
            width: 1,
            mask: 0x0000_8000,
        });
        /// `BLEND_BYPASS` in register bits 16:16.
        pub const BLEND_BYPASS: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 16,
            width: 1,
            mask: 0x0001_0000,
        });
        /// `SIMPLE_FLOAT` in register bits 17:17.
        pub const SIMPLE_FLOAT: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 17,
            width: 1,
            mask: 0x0002_0000,
        });
        /// `ROUND_MODE` in register bits 18:18.
        pub const ROUND_MODE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 18,
            width: 1,
            mask: 0x0004_0000,
        });
        /// `CMASK_IS_LINEAR` in register bits 19:19.
        pub const CMASK_IS_LINEAR: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 19,
            width: 1,
            mask: 0x0008_0000,
        });
        /// `BLEND_OPT_DONT_RD_DST` in register bits 22:20.
        pub const BLEND_OPT_DONT_RD_DST: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 20,
            width: 3,
            mask: 0x0070_0000,
        });
        /// `BLEND_OPT_DISCARD_PIXEL` in register bits 25:23.
        pub const BLEND_OPT_DISCARD_PIXEL: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 23,
            width: 3,
            mask: 0x0380_0000,
        });
        /// `FMASK_COMPRESSION_DISABLE` in register bits 26:26.
        pub const FMASK_COMPRESSION_DISABLE: RegisterField<Layout> =
            RegisterField::defined(Field {
                shift: 26,
                width: 1,
                mask: 0x0400_0000,
            });
    }
    /// Typed fields for the `COLOR_ATTRIB` description layout.
    pub mod color_attrib {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `TILE_MODE_INDEX` in register bits 4:0.
        pub const TILE_MODE_INDEX: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 0,
            width: 5,
            mask: 0x0000_001f,
        });
        /// `FMASK_TILE_MODE_INDEX` in register bits 9:5.
        pub const FMASK_TILE_MODE_INDEX: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 5,
            width: 5,
            mask: 0x0000_03e0,
        });
        /// `FMASK_BANK_HEIGHT` in register bits 11:10.
        pub const FMASK_BANK_HEIGHT: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 10,
            width: 2,
            mask: 0x0000_0c00,
        });
        /// `NUM_SAMPLES` in register bits 14:12.
        pub const NUM_SAMPLES: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 12,
            width: 3,
            mask: 0x0000_7000,
        });
        /// `NUM_FRAGMENTS` in register bits 16:15.
        pub const NUM_FRAGMENTS: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 15,
            width: 2,
            mask: 0x0001_8000,
        });
        /// `FORCE_DST_ALPHA_1` in register bits 17:17.
        pub const FORCE_DST_ALPHA_1: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 17,
            width: 1,
            mask: 0x0002_0000,
        });
    }
    /// Typed fields for the `PITCH` description layout.
    pub mod pitch {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `TILE_MAX` in register bits 10:0.
        pub const TILE_MAX: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 0,
            width: 11,
            mask: 0x0000_07ff,
        });
        /// `FMASK_TILE_MAX` in register bits 30:20.
        pub const FMASK_TILE_MAX: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 20,
            width: 11,
            mask: 0x7ff0_0000,
        });
    }
    /// Typed fields for the `SLICE` description layout.
    pub mod slice {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `TILE_MAX` in register bits 21:0.
        pub const TILE_MAX: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 0,
            width: 22,
            mask: 0x003f_ffff,
        });
    }
    /// Typed fields for the `CMASK_SLICE` description layout.
    pub mod cmask_slice {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `TILE_MAX` in register bits 13:0.
        pub const TILE_MAX: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 0,
            width: 14,
            mask: 0x0000_3fff,
        });
    }
    /// Typed fields for the `VIEW` description layout.
    pub mod view {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `SLICE_START` in register bits 10:0.
        pub const SLICE_START: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 0,
            width: 11,
            mask: 0x0000_07ff,
        });
        /// `SLICE_MAX` in register bits 23:13.
        pub const SLICE_MAX: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 13,
            width: 11,
            mask: 0x00ff_e000,
        });
    }
    /// Typed fields for the `COLOR_CONTROL` description layout.
    pub mod color_control {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `DEGAMMA_ENABLE` in register bits 3:3.
        pub const DEGAMMA_ENABLE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 3,
            width: 1,
            mask: 0x0000_0008,
        });
        /// `MODE` in register bits 6:4.
        pub const MODE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 4,
            width: 3,
            mask: 0x0000_0070,
        });
        /// `ROP3` in register bits 23:16.
        pub const ROP3: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 16,
            width: 8,
            mask: 0x00ff_0000,
        });
    }
    /// Typed fields for the `TARGET_MASK` description layout.
    pub mod target_mask {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `TARGET0_ENABLE` in register bits 3:0.
        pub const TARGET0_ENABLE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 0,
            width: 4,
            mask: 0x0000_000f,
        });
        /// `TARGET1_ENABLE` in register bits 7:4.
        pub const TARGET1_ENABLE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 4,
            width: 4,
            mask: 0x0000_00f0,
        });
        /// `TARGET2_ENABLE` in register bits 11:8.
        pub const TARGET2_ENABLE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 8,
            width: 4,
            mask: 0x0000_0f00,
        });
        /// `TARGET3_ENABLE` in register bits 15:12.
        pub const TARGET3_ENABLE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 12,
            width: 4,
            mask: 0x0000_f000,
        });
        /// `TARGET4_ENABLE` in register bits 19:16.
        pub const TARGET4_ENABLE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 16,
            width: 4,
            mask: 0x000f_0000,
        });
        /// `TARGET5_ENABLE` in register bits 23:20.
        pub const TARGET5_ENABLE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 20,
            width: 4,
            mask: 0x00f0_0000,
        });
        /// `TARGET6_ENABLE` in register bits 27:24.
        pub const TARGET6_ENABLE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 24,
            width: 4,
            mask: 0x0f00_0000,
        });
        /// `TARGET7_ENABLE` in register bits 31:28.
        pub const TARGET7_ENABLE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 28,
            width: 4,
            mask: 0xf000_0000,
        });
    }
    /// Typed fields for the `SHADER_MASK` description layout.
    pub mod shader_mask {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `OUTPUT0_ENABLE` in register bits 3:0.
        pub const OUTPUT0_ENABLE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 0,
            width: 4,
            mask: 0x0000_000f,
        });
        /// `OUTPUT1_ENABLE` in register bits 7:4.
        pub const OUTPUT1_ENABLE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 4,
            width: 4,
            mask: 0x0000_00f0,
        });
        /// `OUTPUT2_ENABLE` in register bits 11:8.
        pub const OUTPUT2_ENABLE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 8,
            width: 4,
            mask: 0x0000_0f00,
        });
        /// `OUTPUT3_ENABLE` in register bits 15:12.
        pub const OUTPUT3_ENABLE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 12,
            width: 4,
            mask: 0x0000_f000,
        });
        /// `OUTPUT4_ENABLE` in register bits 19:16.
        pub const OUTPUT4_ENABLE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 16,
            width: 4,
            mask: 0x000f_0000,
        });
        /// `OUTPUT5_ENABLE` in register bits 23:20.
        pub const OUTPUT5_ENABLE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 20,
            width: 4,
            mask: 0x00f0_0000,
        });
        /// `OUTPUT6_ENABLE` in register bits 27:24.
        pub const OUTPUT6_ENABLE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 24,
            width: 4,
            mask: 0x0f00_0000,
        });
        /// `OUTPUT7_ENABLE` in register bits 31:28.
        pub const OUTPUT7_ENABLE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 28,
            width: 4,
            mask: 0xf000_0000,
        });
    }
    /// Typed fields for the `DEPTH` description layout.
    pub mod depth {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `STENCIL_ENABLE` in register bits 0:0.
        pub const STENCIL_ENABLE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 0,
            width: 1,
            mask: 0x0000_0001,
        });
        /// `Z_ENABLE` in register bits 1:1.
        pub const Z_ENABLE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 1,
            width: 1,
            mask: 0x0000_0002,
        });
        /// `Z_WRITE_ENABLE` in register bits 2:2.
        pub const Z_WRITE_ENABLE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 2,
            width: 1,
            mask: 0x0000_0004,
        });
        /// `DEPTH_BOUNDS_ENABLE` in register bits 3:3.
        pub const DEPTH_BOUNDS_ENABLE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 3,
            width: 1,
            mask: 0x0000_0008,
        });
        /// `ZFUNC` in register bits 6:4.
        pub const ZFUNC: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 4,
            width: 3,
            mask: 0x0000_0070,
        });
        /// `BACKFACE_ENABLE` in register bits 7:7.
        pub const BACKFACE_ENABLE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 7,
            width: 1,
            mask: 0x0000_0080,
        });
        /// `STENCILFUNC` in register bits 10:8.
        pub const STENCILFUNC: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 8,
            width: 3,
            mask: 0x0000_0700,
        });
        /// `STENCILFUNC_BF` in register bits 22:20.
        pub const STENCILFUNC_BF: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 20,
            width: 3,
            mask: 0x0070_0000,
        });
        /// `ENABLE_COLOR_WRITES_ON_DEPTH_FAIL` in register bits 30:30.
        pub const ENABLE_COLOR_WRITES_ON_DEPTH_FAIL: RegisterField<Layout> =
            RegisterField::defined(Field {
                shift: 30,
                width: 1,
                mask: 0x4000_0000,
            });
        /// `DISABLE_COLOR_WRITES_ON_DEPTH_PASS` in register bits 31:31.
        pub const DISABLE_COLOR_WRITES_ON_DEPTH_PASS: RegisterField<Layout> =
            RegisterField::defined(Field {
                shift: 31,
                width: 1,
                mask: 0x8000_0000,
            });
    }
    /// Typed fields for the `STENCIL` description layout.
    pub mod stencil {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `STENCILFAIL` in register bits 3:0.
        pub const STENCILFAIL: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 0,
            width: 4,
            mask: 0x0000_000f,
        });
        /// `STENCILZPASS` in register bits 7:4.
        pub const STENCILZPASS: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 4,
            width: 4,
            mask: 0x0000_00f0,
        });
        /// `STENCILZFAIL` in register bits 11:8.
        pub const STENCILZFAIL: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 8,
            width: 4,
            mask: 0x0000_0f00,
        });
        /// `STENCILFAIL_BF` in register bits 15:12.
        pub const STENCILFAIL_BF: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 12,
            width: 4,
            mask: 0x0000_f000,
        });
        /// `STENCILZPASS_BF` in register bits 19:16.
        pub const STENCILZPASS_BF: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 16,
            width: 4,
            mask: 0x000f_0000,
        });
        /// `STENCILZFAIL_BF` in register bits 23:20.
        pub const STENCILZFAIL_BF: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 20,
            width: 4,
            mask: 0x00f0_0000,
        });
    }
    /// Typed fields for the `STENCIL_REF` description layout.
    pub mod stencil_ref {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `STENCILTESTVAL` in register bits 7:0.
        pub const STENCILTESTVAL: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 0,
            width: 8,
            mask: 0x0000_00ff,
        });
        /// `STENCILMASK` in register bits 15:8.
        pub const STENCILMASK: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 8,
            width: 8,
            mask: 0x0000_ff00,
        });
        /// `STENCILWRITEMASK` in register bits 23:16.
        pub const STENCILWRITEMASK: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 16,
            width: 8,
            mask: 0x00ff_0000,
        });
        /// `STENCILOPVAL` in register bits 31:24.
        pub const STENCILOPVAL: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 24,
            width: 8,
            mask: 0xff00_0000,
        });
    }
    /// Typed fields for the `STENCIL_REF_BF` description layout.
    pub mod stencil_ref_bf {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `STENCILTESTVAL_BF` in register bits 7:0.
        pub const STENCILTESTVAL_BF: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 0,
            width: 8,
            mask: 0x0000_00ff,
        });
        /// `STENCILMASK_BF` in register bits 15:8.
        pub const STENCILMASK_BF: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 8,
            width: 8,
            mask: 0x0000_ff00,
        });
        /// `STENCILWRITEMASK_BF` in register bits 23:16.
        pub const STENCILWRITEMASK_BF: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 16,
            width: 8,
            mask: 0x00ff_0000,
        });
        /// `STENCILOPVAL_BF` in register bits 31:24.
        pub const STENCILOPVAL_BF: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 24,
            width: 8,
            mask: 0xff00_0000,
        });
    }
    /// Typed fields for the `STENCIL_CLEAR` description layout.
    pub mod stencil_clear {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `CLEAR` in register bits 7:0.
        pub const CLEAR: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 0,
            width: 8,
            mask: 0x0000_00ff,
        });
    }
    /// Typed fields for the `DB_VIEW` description layout.
    pub mod db_view {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `SLICE_START` in register bits 10:0.
        pub const SLICE_START: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 0,
            width: 11,
            mask: 0x0000_07ff,
        });
        /// `SLICE_MAX` in register bits 23:13.
        pub const SLICE_MAX: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 13,
            width: 11,
            mask: 0x00ff_e000,
        });
        /// `Z_READ_ONLY` in register bits 24:24.
        pub const Z_READ_ONLY: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 24,
            width: 1,
            mask: 0x0100_0000,
        });
        /// `STENCIL_READ_ONLY` in register bits 25:25.
        pub const STENCIL_READ_ONLY: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 25,
            width: 1,
            mask: 0x0200_0000,
        });
    }
    /// Typed fields for the `DB_SIZE` description layout.
    pub mod db_size {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `PITCH_TILE_MAX` in register bits 10:0.
        pub const PITCH_TILE_MAX: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 0,
            width: 11,
            mask: 0x0000_07ff,
        });
        /// `HEIGHT_TILE_MAX` in register bits 21:11.
        pub const HEIGHT_TILE_MAX: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 11,
            width: 11,
            mask: 0x003f_f800,
        });
    }
    /// Typed fields for the `DB_SLICE` description layout.
    pub mod db_slice {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `SLICE_TILE_MAX` in register bits 21:0.
        pub const SLICE_TILE_MAX: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 0,
            width: 22,
            mask: 0x003f_ffff,
        });
    }
    /// Typed fields for the `Z_INFO` description layout.
    pub mod z_info {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `FORMAT` in register bits 1:0.
        pub const FORMAT: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 0,
            width: 2,
            mask: 0x0000_0003,
        });
        /// `NUM_SAMPLES` in register bits 3:2.
        pub const NUM_SAMPLES: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 2,
            width: 2,
            mask: 0x0000_000c,
        });
        /// `TILE_SPLIT` in register bits 15:13.
        pub const TILE_SPLIT: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 13,
            width: 3,
            mask: 0x0000_e000,
        });
        /// `TILE_MODE_INDEX` in register bits 22:20.
        pub const TILE_MODE_INDEX: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 20,
            width: 3,
            mask: 0x0070_0000,
        });
        /// `ALLOW_EXPCLEAR` in register bits 27:27.
        pub const ALLOW_EXPCLEAR: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 27,
            width: 1,
            mask: 0x0800_0000,
        });
        /// `READ_SIZE` in register bits 28:28.
        pub const READ_SIZE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 28,
            width: 1,
            mask: 0x1000_0000,
        });
        /// `TILE_SURFACE_ENABLE` in register bits 29:29.
        pub const TILE_SURFACE_ENABLE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 29,
            width: 1,
            mask: 0x2000_0000,
        });
        /// `ZRANGE_PRECISION` in register bits 31:31.
        pub const ZRANGE_PRECISION: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 31,
            width: 1,
            mask: 0x8000_0000,
        });
    }
    /// Typed fields for the `STENCIL_INFO` description layout.
    pub mod stencil_info {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `FORMAT` in register bits 0:0.
        pub const FORMAT: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 0,
            width: 1,
            mask: 0x0000_0001,
        });
        /// `TILE_SPLIT` in register bits 15:13.
        pub const TILE_SPLIT: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 13,
            width: 3,
            mask: 0x0000_e000,
        });
        /// `TILE_MODE_INDEX` in register bits 22:20.
        pub const TILE_MODE_INDEX: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 20,
            width: 3,
            mask: 0x0070_0000,
        });
        /// `ALLOW_EXPCLEAR` in register bits 27:27.
        pub const ALLOW_EXPCLEAR: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 27,
            width: 1,
            mask: 0x0800_0000,
        });
        /// `TILE_STENCIL_DISABLE` in register bits 29:29.
        pub const TILE_STENCIL_DISABLE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 29,
            width: 1,
            mask: 0x2000_0000,
        });
    }
    /// Typed fields for the `DB_SHADER` description layout.
    pub mod db_shader {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `Z_EXPORT_ENABLE` in register bits 0:0.
        pub const Z_EXPORT_ENABLE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 0,
            width: 1,
            mask: 0x0000_0001,
        });
        /// `STENCIL_TEST_VAL_EXPORT_ENABLE` in register bits 1:1.
        pub const STENCIL_TEST_VAL_EXPORT_ENABLE: RegisterField<Layout> =
            RegisterField::defined(Field {
                shift: 1,
                width: 1,
                mask: 0x0000_0002,
            });
        /// `STENCIL_OP_VAL_EXPORT_ENABLE` in register bits 2:2.
        pub const STENCIL_OP_VAL_EXPORT_ENABLE: RegisterField<Layout> =
            RegisterField::defined(Field {
                shift: 2,
                width: 1,
                mask: 0x0000_0004,
            });
        /// `Z_ORDER` in register bits 5:4.
        pub const Z_ORDER: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 4,
            width: 2,
            mask: 0x0000_0030,
        });
        /// `KILL_ENABLE` in register bits 6:6.
        pub const KILL_ENABLE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 6,
            width: 1,
            mask: 0x0000_0040,
        });
        /// `COVERAGE_TO_MASK_ENABLE` in register bits 7:7.
        pub const COVERAGE_TO_MASK_ENABLE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 7,
            width: 1,
            mask: 0x0000_0080,
        });
        /// `MASK_EXPORT_ENABLE` in register bits 8:8.
        pub const MASK_EXPORT_ENABLE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 8,
            width: 1,
            mask: 0x0000_0100,
        });
        /// `EXEC_ON_HIER_FAIL` in register bits 9:9.
        pub const EXEC_ON_HIER_FAIL: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 9,
            width: 1,
            mask: 0x0000_0200,
        });
        /// `EXEC_ON_NOOP` in register bits 10:10.
        pub const EXEC_ON_NOOP: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 10,
            width: 1,
            mask: 0x0000_0400,
        });
        /// `ALPHA_TO_MASK_DISABLE` in register bits 11:11.
        pub const ALPHA_TO_MASK_DISABLE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 11,
            width: 1,
            mask: 0x0000_0800,
        });
        /// `DEPTH_BEFORE_SHADER` in register bits 12:12.
        pub const DEPTH_BEFORE_SHADER: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 12,
            width: 1,
            mask: 0x0000_1000,
        });
        /// `CONSERVATIVE_Z_EXPORT` in register bits 14:13.
        pub const CONSERVATIVE_Z_EXPORT: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 13,
            width: 2,
            mask: 0x0000_6000,
        });
    }
    /// Typed fields for the `SCISSOR_TL` description layout.
    pub mod scissor_tl {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `TL_X` in register bits 14:0.
        pub const TL_X: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 0,
            width: 15,
            mask: 0x0000_7fff,
        });
        /// `TL_Y` in register bits 30:16.
        pub const TL_Y: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 16,
            width: 15,
            mask: 0x7fff_0000,
        });
        /// `WINDOW_OFFSET_DISABLE` in register bits 31:31.
        pub const WINDOW_OFFSET_DISABLE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 31,
            width: 1,
            mask: 0x8000_0000,
        });
    }
    /// Typed fields for the `SCISSOR_BR` description layout.
    pub mod scissor_br {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `BR_X` in register bits 14:0.
        pub const BR_X: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 0,
            width: 15,
            mask: 0x0000_7fff,
        });
        /// `BR_Y` in register bits 30:16.
        pub const BR_Y: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 16,
            width: 15,
            mask: 0x7fff_0000,
        });
    }
    /// Typed fields for the `SCREEN_TL` description layout.
    pub mod screen_tl {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `TL_X` in register bits 15:0.
        pub const TL_X: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 0,
            width: 16,
            mask: 0x0000_ffff,
        });
        /// `TL_Y` in register bits 31:16.
        pub const TL_Y: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 16,
            width: 16,
            mask: 0xffff_0000,
        });
    }
    /// Typed fields for the `SCREEN_BR` description layout.
    pub mod screen_br {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `BR_X` in register bits 15:0.
        pub const BR_X: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 0,
            width: 16,
            mask: 0x0000_ffff,
        });
        /// `BR_Y` in register bits 31:16.
        pub const BR_Y: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 16,
            width: 16,
            mask: 0xffff_0000,
        });
    }
    /// Typed fields for the `VTE` description layout.
    pub mod vte {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `VPORT_X_SCALE_ENA` in register bits 0:0.
        pub const VPORT_X_SCALE_ENA: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 0,
            width: 1,
            mask: 0x0000_0001,
        });
        /// `VPORT_X_OFFSET_ENA` in register bits 1:1.
        pub const VPORT_X_OFFSET_ENA: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 1,
            width: 1,
            mask: 0x0000_0002,
        });
        /// `VPORT_Y_SCALE_ENA` in register bits 2:2.
        pub const VPORT_Y_SCALE_ENA: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 2,
            width: 1,
            mask: 0x0000_0004,
        });
        /// `VPORT_Y_OFFSET_ENA` in register bits 3:3.
        pub const VPORT_Y_OFFSET_ENA: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 3,
            width: 1,
            mask: 0x0000_0008,
        });
        /// `VPORT_Z_SCALE_ENA` in register bits 4:4.
        pub const VPORT_Z_SCALE_ENA: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 4,
            width: 1,
            mask: 0x0000_0010,
        });
        /// `VPORT_Z_OFFSET_ENA` in register bits 5:5.
        pub const VPORT_Z_OFFSET_ENA: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 5,
            width: 1,
            mask: 0x0000_0020,
        });
        /// `VTX_XY_FMT` in register bits 8:8.
        pub const VTX_XY_FMT: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 8,
            width: 1,
            mask: 0x0000_0100,
        });
        /// `VTX_Z_FMT` in register bits 9:9.
        pub const VTX_Z_FMT: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 9,
            width: 1,
            mask: 0x0000_0200,
        });
        /// `VTX_W0_FMT` in register bits 10:10.
        pub const VTX_W0_FMT: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 10,
            width: 1,
            mask: 0x0000_0400,
        });
        /// `PERFCOUNTER_REF` in register bits 11:11.
        pub const PERFCOUNTER_REF: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 11,
            width: 1,
            mask: 0x0000_0800,
        });
    }
    /// Typed fields for the `CLIP` description layout.
    pub mod clip {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `UCP_ENA_0` in register bits 0:0.
        pub const UCP_ENA_0: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 0,
            width: 1,
            mask: 0x0000_0001,
        });
        /// `UCP_ENA_1` in register bits 1:1.
        pub const UCP_ENA_1: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 1,
            width: 1,
            mask: 0x0000_0002,
        });
        /// `UCP_ENA_2` in register bits 2:2.
        pub const UCP_ENA_2: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 2,
            width: 1,
            mask: 0x0000_0004,
        });
        /// `UCP_ENA_3` in register bits 3:3.
        pub const UCP_ENA_3: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 3,
            width: 1,
            mask: 0x0000_0008,
        });
        /// `UCP_ENA_4` in register bits 4:4.
        pub const UCP_ENA_4: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 4,
            width: 1,
            mask: 0x0000_0010,
        });
        /// `UCP_ENA_5` in register bits 5:5.
        pub const UCP_ENA_5: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 5,
            width: 1,
            mask: 0x0000_0020,
        });
        /// `PS_UCP_Y_SCALE_NEG` in register bits 13:13.
        pub const PS_UCP_Y_SCALE_NEG: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 13,
            width: 1,
            mask: 0x0000_2000,
        });
        /// `PS_UCP_MODE` in register bits 15:14.
        pub const PS_UCP_MODE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 14,
            width: 2,
            mask: 0x0000_c000,
        });
        /// `CLIP_DISABLE` in register bits 16:16.
        pub const CLIP_DISABLE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 16,
            width: 1,
            mask: 0x0001_0000,
        });
        /// `UCP_CULL_ONLY_ENA` in register bits 17:17.
        pub const UCP_CULL_ONLY_ENA: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 17,
            width: 1,
            mask: 0x0002_0000,
        });
        /// `BOUNDARY_EDGE_FLAG_ENA` in register bits 18:18.
        pub const BOUNDARY_EDGE_FLAG_ENA: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 18,
            width: 1,
            mask: 0x0004_0000,
        });
        /// `DX_CLIP_SPACE_DEF` in register bits 19:19.
        pub const DX_CLIP_SPACE_DEF: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 19,
            width: 1,
            mask: 0x0008_0000,
        });
        /// `DIS_CLIP_ERR_DETECT` in register bits 20:20.
        pub const DIS_CLIP_ERR_DETECT: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 20,
            width: 1,
            mask: 0x0010_0000,
        });
        /// `VTX_KILL_OR` in register bits 21:21.
        pub const VTX_KILL_OR: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 21,
            width: 1,
            mask: 0x0020_0000,
        });
        /// `DX_RASTERIZATION_KILL` in register bits 22:22.
        pub const DX_RASTERIZATION_KILL: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 22,
            width: 1,
            mask: 0x0040_0000,
        });
        /// `DX_LINEAR_ATTR_CLIP_ENA` in register bits 24:24.
        pub const DX_LINEAR_ATTR_CLIP_ENA: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 24,
            width: 1,
            mask: 0x0100_0000,
        });
        /// `VTE_VPORT_PROVOKE_DISABLE` in register bits 25:25.
        pub const VTE_VPORT_PROVOKE_DISABLE: RegisterField<Layout> =
            RegisterField::defined(Field {
                shift: 25,
                width: 1,
                mask: 0x0200_0000,
            });
        /// `ZCLIP_NEAR_DISABLE` in register bits 26:26.
        pub const ZCLIP_NEAR_DISABLE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 26,
            width: 1,
            mask: 0x0400_0000,
        });
        /// `ZCLIP_FAR_DISABLE` in register bits 27:27.
        pub const ZCLIP_FAR_DISABLE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 27,
            width: 1,
            mask: 0x0800_0000,
        });
    }
    /// Typed fields for the `MULTI_VGT` description layout.
    pub mod multi_vgt {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `PRIMGROUP_SIZE` in register bits 15:0.
        pub const PRIMGROUP_SIZE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 0,
            width: 16,
            mask: 0x0000_ffff,
        });
        /// `PARTIAL_VS_WAVE_ON` in register bits 16:16.
        pub const PARTIAL_VS_WAVE_ON: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 16,
            width: 1,
            mask: 0x0001_0000,
        });
        /// `SWITCH_ON_EOP` in register bits 17:17.
        pub const SWITCH_ON_EOP: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 17,
            width: 1,
            mask: 0x0002_0000,
        });
        /// `PARTIAL_ES_WAVE_ON` in register bits 18:18.
        pub const PARTIAL_ES_WAVE_ON: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 18,
            width: 1,
            mask: 0x0004_0000,
        });
        /// `SWITCH_ON_EOI` in register bits 19:19.
        pub const SWITCH_ON_EOI: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 19,
            width: 1,
            mask: 0x0008_0000,
        });
        /// `WD_SWITCH_ON_EOP` in register bits 20:20.
        pub const WD_SWITCH_ON_EOP: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 20,
            width: 1,
            mask: 0x0010_0000,
        });
    }
    /// Typed fields for the `STAGES` description layout.
    pub mod stages {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `LS_EN` in register bits 1:0.
        pub const LS_EN: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 0,
            width: 2,
            mask: 0x0000_0003,
        });
        /// `HS_EN` in register bits 2:2.
        pub const HS_EN: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 2,
            width: 1,
            mask: 0x0000_0004,
        });
        /// `ES_EN` in register bits 4:3.
        pub const ES_EN: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 3,
            width: 2,
            mask: 0x0000_0018,
        });
        /// `GS_EN` in register bits 5:5.
        pub const GS_EN: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 5,
            width: 1,
            mask: 0x0000_0020,
        });
        /// `VS_EN` in register bits 7:6.
        pub const VS_EN: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 6,
            width: 2,
            mask: 0x0000_00c0,
        });
        /// `DYNAMIC_HS` in register bits 8:8.
        pub const DYNAMIC_HS: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 8,
            width: 1,
            mask: 0x0000_0100,
        });
    }
    /// Typed fields for the `LS_HS` description layout.
    pub mod ls_hs {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `NUM_PATCHES` in register bits 7:0.
        pub const NUM_PATCHES: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 0,
            width: 8,
            mask: 0x0000_00ff,
        });
        /// `HS_NUM_INPUT_CP` in register bits 13:8.
        pub const HS_NUM_INPUT_CP: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 8,
            width: 6,
            mask: 0x0000_3f00,
        });
        /// `HS_NUM_OUTPUT_CP` in register bits 19:14.
        pub const HS_NUM_OUTPUT_CP: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 14,
            width: 6,
            mask: 0x000f_c000,
        });
    }
    /// Typed fields for the `PRIMITIVE` description layout.
    pub mod primitive {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `PRIM_TYPE` in register bits 5:0.
        pub const PRIM_TYPE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 0,
            width: 6,
            mask: 0x0000_003f,
        });
    }
    /// Typed fields for the `INDEX` description layout.
    pub mod index {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `INDEX_TYPE` in register bits 1:0.
        pub const INDEX_TYPE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 0,
            width: 2,
            mask: 0x0000_0003,
        });
    }
    /// Typed fields for the `DMA_INDEX` description layout.
    pub mod dma_index {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `INDEX_TYPE` in register bits 1:0.
        pub const INDEX_TYPE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 0,
            width: 2,
            mask: 0x0000_0003,
        });
        /// `SWAP_MODE` in register bits 3:2.
        pub const SWAP_MODE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 2,
            width: 2,
            mask: 0x0000_000c,
        });
    }
    /// Typed fields for the `TF` description layout.
    pub mod tf {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `TYPE` in register bits 1:0.
        pub const TYPE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 0,
            width: 2,
            mask: 0x0000_0003,
        });
        /// `PARTITIONING` in register bits 4:2.
        pub const PARTITIONING: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 2,
            width: 3,
            mask: 0x0000_001c,
        });
        /// `TOPOLOGY` in register bits 7:5.
        pub const TOPOLOGY: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 5,
            width: 3,
            mask: 0x0000_00e0,
        });
    }
    /// Typed fields for the `SU_MODE` description layout.
    pub mod su_mode {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `CULL_FRONT` in register bits 0:0.
        pub const CULL_FRONT: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 0,
            width: 1,
            mask: 0x0000_0001,
        });
        /// `CULL_BACK` in register bits 1:1.
        pub const CULL_BACK: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 1,
            width: 1,
            mask: 0x0000_0002,
        });
        /// `FACE` in register bits 2:2.
        pub const FACE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 2,
            width: 1,
            mask: 0x0000_0004,
        });
        /// `POLY_MODE` in register bits 4:3.
        pub const POLY_MODE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 3,
            width: 2,
            mask: 0x0000_0018,
        });
        /// `POLYMODE_FRONT_PTYPE` in register bits 7:5.
        pub const POLYMODE_FRONT_PTYPE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 5,
            width: 3,
            mask: 0x0000_00e0,
        });
        /// `POLYMODE_BACK_PTYPE` in register bits 10:8.
        pub const POLYMODE_BACK_PTYPE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 8,
            width: 3,
            mask: 0x0000_0700,
        });
        /// `POLY_OFFSET_FRONT_ENABLE` in register bits 11:11.
        pub const POLY_OFFSET_FRONT_ENABLE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 11,
            width: 1,
            mask: 0x0000_0800,
        });
        /// `POLY_OFFSET_BACK_ENABLE` in register bits 12:12.
        pub const POLY_OFFSET_BACK_ENABLE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 12,
            width: 1,
            mask: 0x0000_1000,
        });
        /// `POLY_OFFSET_PARA_ENABLE` in register bits 13:13.
        pub const POLY_OFFSET_PARA_ENABLE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 13,
            width: 1,
            mask: 0x0000_2000,
        });
        /// `VTX_WINDOW_OFFSET_ENABLE` in register bits 16:16.
        pub const VTX_WINDOW_OFFSET_ENABLE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 16,
            width: 1,
            mask: 0x0001_0000,
        });
        /// `PROVOKING_VTX_LAST` in register bits 19:19.
        pub const PROVOKING_VTX_LAST: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 19,
            width: 1,
            mask: 0x0008_0000,
        });
        /// `PERSP_CORR_DIS` in register bits 20:20.
        pub const PERSP_CORR_DIS: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 20,
            width: 1,
            mask: 0x0010_0000,
        });
        /// `MULTI_PRIM_IB_ENA` in register bits 21:21.
        pub const MULTI_PRIM_IB_ENA: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 21,
            width: 1,
            mask: 0x0020_0000,
        });
    }
    /// Typed fields for the `PS_INPUT_EARLY` description layout.
    pub mod ps_input_early {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `OFFSET` in register bits 5:0.
        pub const OFFSET: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 0,
            width: 6,
            mask: 0x0000_003f,
        });
        /// `DEFAULT_VAL` in register bits 9:8.
        pub const DEFAULT_VAL: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 8,
            width: 2,
            mask: 0x0000_0300,
        });
        /// `FLAT_SHADE` in register bits 10:10.
        pub const FLAT_SHADE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 10,
            width: 1,
            mask: 0x0000_0400,
        });
        /// `CYL_WRAP` in register bits 16:13.
        pub const CYL_WRAP: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 13,
            width: 4,
            mask: 0x0001_e000,
        });
        /// `PT_SPRITE_TEX` in register bits 17:17.
        pub const PT_SPRITE_TEX: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 17,
            width: 1,
            mask: 0x0002_0000,
        });
        /// `DUP` in register bits 18:18.
        pub const DUP: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 18,
            width: 1,
            mask: 0x0004_0000,
        });
    }
    /// Typed fields for the `PS_INPUT_LATE` description layout.
    pub mod ps_input_late {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `OFFSET` in register bits 5:0.
        pub const OFFSET: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 0,
            width: 6,
            mask: 0x0000_003f,
        });
        /// `DEFAULT_VAL` in register bits 9:8.
        pub const DEFAULT_VAL: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 8,
            width: 2,
            mask: 0x0000_0300,
        });
        /// `FLAT_SHADE` in register bits 10:10.
        pub const FLAT_SHADE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 10,
            width: 1,
            mask: 0x0000_0400,
        });
        /// `DUP` in register bits 18:18.
        pub const DUP: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 18,
            width: 1,
            mask: 0x0004_0000,
        });
    }
    /// Typed fields for the `PS_INPUT_ENABLE` description layout.
    pub mod ps_input_enable {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `PERSP_SAMPLE_ENA` in register bits 0:0.
        pub const PERSP_SAMPLE_ENA: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 0,
            width: 1,
            mask: 0x0000_0001,
        });
        /// `PERSP_CENTER_ENA` in register bits 1:1.
        pub const PERSP_CENTER_ENA: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 1,
            width: 1,
            mask: 0x0000_0002,
        });
        /// `PERSP_CENTROID_ENA` in register bits 2:2.
        pub const PERSP_CENTROID_ENA: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 2,
            width: 1,
            mask: 0x0000_0004,
        });
        /// `PERSP_PULL_MODEL_ENA` in register bits 3:3.
        pub const PERSP_PULL_MODEL_ENA: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 3,
            width: 1,
            mask: 0x0000_0008,
        });
        /// `LINEAR_SAMPLE_ENA` in register bits 4:4.
        pub const LINEAR_SAMPLE_ENA: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 4,
            width: 1,
            mask: 0x0000_0010,
        });
        /// `LINEAR_CENTER_ENA` in register bits 5:5.
        pub const LINEAR_CENTER_ENA: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 5,
            width: 1,
            mask: 0x0000_0020,
        });
        /// `LINEAR_CENTROID_ENA` in register bits 6:6.
        pub const LINEAR_CENTROID_ENA: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 6,
            width: 1,
            mask: 0x0000_0040,
        });
        /// `LINE_STIPPLE_TEX_ENA` in register bits 7:7.
        pub const LINE_STIPPLE_TEX_ENA: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 7,
            width: 1,
            mask: 0x0000_0080,
        });
        /// `POS_X_FLOAT_ENA` in register bits 8:8.
        pub const POS_X_FLOAT_ENA: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 8,
            width: 1,
            mask: 0x0000_0100,
        });
        /// `POS_Y_FLOAT_ENA` in register bits 9:9.
        pub const POS_Y_FLOAT_ENA: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 9,
            width: 1,
            mask: 0x0000_0200,
        });
        /// `POS_Z_FLOAT_ENA` in register bits 10:10.
        pub const POS_Z_FLOAT_ENA: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 10,
            width: 1,
            mask: 0x0000_0400,
        });
        /// `POS_W_FLOAT_ENA` in register bits 11:11.
        pub const POS_W_FLOAT_ENA: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 11,
            width: 1,
            mask: 0x0000_0800,
        });
        /// `FRONT_FACE_ENA` in register bits 12:12.
        pub const FRONT_FACE_ENA: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 12,
            width: 1,
            mask: 0x0000_1000,
        });
        /// `ANCILLARY_ENA` in register bits 13:13.
        pub const ANCILLARY_ENA: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 13,
            width: 1,
            mask: 0x0000_2000,
        });
        /// `SAMPLE_COVERAGE_ENA` in register bits 14:14.
        pub const SAMPLE_COVERAGE_ENA: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 14,
            width: 1,
            mask: 0x0000_4000,
        });
        /// `POS_FIXED_PT_ENA` in register bits 15:15.
        pub const POS_FIXED_PT_ENA: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 15,
            width: 1,
            mask: 0x0000_8000,
        });
    }
    /// Typed fields for the `PS_CONTROL` description layout.
    pub mod ps_control {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `NUM_INTERP` in register bits 5:0.
        pub const NUM_INTERP: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 0,
            width: 6,
            mask: 0x0000_003f,
        });
        /// `PARAM_GEN` in register bits 6:6.
        pub const PARAM_GEN: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 6,
            width: 1,
            mask: 0x0000_0040,
        });
        /// `BC_OPTIMIZE_DISABLE` in register bits 14:14.
        pub const BC_OPTIMIZE_DISABLE: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 14,
            width: 1,
            mask: 0x0000_4000,
        });
    }
    /// Typed fields for the `COLOR_EXPORT` description layout.
    pub mod color_export {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `COL0_EXPORT_FORMAT` in register bits 3:0.
        pub const COL0_EXPORT_FORMAT: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 0,
            width: 4,
            mask: 0x0000_000f,
        });
        /// `COL1_EXPORT_FORMAT` in register bits 7:4.
        pub const COL1_EXPORT_FORMAT: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 4,
            width: 4,
            mask: 0x0000_00f0,
        });
        /// `COL2_EXPORT_FORMAT` in register bits 11:8.
        pub const COL2_EXPORT_FORMAT: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 8,
            width: 4,
            mask: 0x0000_0f00,
        });
        /// `COL3_EXPORT_FORMAT` in register bits 15:12.
        pub const COL3_EXPORT_FORMAT: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 12,
            width: 4,
            mask: 0x0000_f000,
        });
        /// `COL4_EXPORT_FORMAT` in register bits 19:16.
        pub const COL4_EXPORT_FORMAT: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 16,
            width: 4,
            mask: 0x000f_0000,
        });
        /// `COL5_EXPORT_FORMAT` in register bits 23:20.
        pub const COL5_EXPORT_FORMAT: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 20,
            width: 4,
            mask: 0x00f0_0000,
        });
        /// `COL6_EXPORT_FORMAT` in register bits 27:24.
        pub const COL6_EXPORT_FORMAT: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 24,
            width: 4,
            mask: 0x0f00_0000,
        });
        /// `COL7_EXPORT_FORMAT` in register bits 31:28.
        pub const COL7_EXPORT_FORMAT: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 28,
            width: 4,
            mask: 0xf000_0000,
        });
    }
    /// Typed fields for the `LATE_ALLOC` description layout.
    pub mod late_alloc {
        use super::{Field, RegisterField};
        /// Marker for register words sharing these covered bit fields.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Layout {}
        /// `LIMIT` in register bits 5:0.
        pub const LIMIT: RegisterField<Layout> = RegisterField::defined(Field {
            shift: 0,
            width: 6,
            mask: 0x0000_003f,
        });
    }
}
const FIELDS_DATA: &[FieldInfo] = &[FieldInfo {
    name: "DATA",
    field: field_layouts::data::DATA.bits(),
}];
const FIELDS_PROGRAM_LO: &[FieldInfo] = &[FieldInfo {
    name: "MEM_BASE",
    field: field_layouts::program_lo::MEM_BASE.bits(),
}];
const FIELDS_PROGRAM_HI: &[FieldInfo] = &[FieldInfo {
    name: "MEM_BASE",
    field: field_layouts::program_hi::MEM_BASE.bits(),
}];
const FIELDS_R1_PS: &[FieldInfo] = &[
    FieldInfo {
        name: "VGPRS",
        field: field_layouts::r1_ps::VGPRS.bits(),
    },
    FieldInfo {
        name: "SGPRS",
        field: field_layouts::r1_ps::SGPRS.bits(),
    },
    FieldInfo {
        name: "PRIORITY",
        field: field_layouts::r1_ps::PRIORITY.bits(),
    },
    FieldInfo {
        name: "FLOAT_MODE",
        field: field_layouts::r1_ps::FLOAT_MODE.bits(),
    },
    FieldInfo {
        name: "PRIV",
        field: field_layouts::r1_ps::PRIV.bits(),
    },
    FieldInfo {
        name: "DX10_CLAMP",
        field: field_layouts::r1_ps::DX10_CLAMP.bits(),
    },
    FieldInfo {
        name: "DEBUG_MODE",
        field: field_layouts::r1_ps::DEBUG_MODE.bits(),
    },
    FieldInfo {
        name: "IEEE_MODE",
        field: field_layouts::r1_ps::IEEE_MODE.bits(),
    },
    FieldInfo {
        name: "CU_GROUP_DISABLE",
        field: field_layouts::r1_ps::CU_GROUP_DISABLE.bits(),
    },
    FieldInfo {
        name: "CACHE_CTL",
        field: field_layouts::r1_ps::CACHE_CTL.bits(),
    },
    FieldInfo {
        name: "CDBG_USER",
        field: field_layouts::r1_ps::CDBG_USER.bits(),
    },
];
const FIELDS_R1_VS_ES: &[FieldInfo] = &[
    FieldInfo {
        name: "VGPRS",
        field: field_layouts::r1_vs_es::VGPRS.bits(),
    },
    FieldInfo {
        name: "SGPRS",
        field: field_layouts::r1_vs_es::SGPRS.bits(),
    },
    FieldInfo {
        name: "PRIORITY",
        field: field_layouts::r1_vs_es::PRIORITY.bits(),
    },
    FieldInfo {
        name: "FLOAT_MODE",
        field: field_layouts::r1_vs_es::FLOAT_MODE.bits(),
    },
    FieldInfo {
        name: "PRIV",
        field: field_layouts::r1_vs_es::PRIV.bits(),
    },
    FieldInfo {
        name: "DX10_CLAMP",
        field: field_layouts::r1_vs_es::DX10_CLAMP.bits(),
    },
    FieldInfo {
        name: "DEBUG_MODE",
        field: field_layouts::r1_vs_es::DEBUG_MODE.bits(),
    },
    FieldInfo {
        name: "IEEE_MODE",
        field: field_layouts::r1_vs_es::IEEE_MODE.bits(),
    },
    FieldInfo {
        name: "VGPR_COMP_CNT",
        field: field_layouts::r1_vs_es::VGPR_COMP_CNT.bits(),
    },
    FieldInfo {
        name: "CU_GROUP_ENABLE",
        field: field_layouts::r1_vs_es::CU_GROUP_ENABLE.bits(),
    },
    FieldInfo {
        name: "CACHE_CTL",
        field: field_layouts::r1_vs_es::CACHE_CTL.bits(),
    },
    FieldInfo {
        name: "CDBG_USER",
        field: field_layouts::r1_vs_es::CDBG_USER.bits(),
    },
];
const FIELDS_R1_GS: &[FieldInfo] = &[
    FieldInfo {
        name: "VGPRS",
        field: field_layouts::r1_gs::VGPRS.bits(),
    },
    FieldInfo {
        name: "SGPRS",
        field: field_layouts::r1_gs::SGPRS.bits(),
    },
    FieldInfo {
        name: "PRIORITY",
        field: field_layouts::r1_gs::PRIORITY.bits(),
    },
    FieldInfo {
        name: "FLOAT_MODE",
        field: field_layouts::r1_gs::FLOAT_MODE.bits(),
    },
    FieldInfo {
        name: "PRIV",
        field: field_layouts::r1_gs::PRIV.bits(),
    },
    FieldInfo {
        name: "DX10_CLAMP",
        field: field_layouts::r1_gs::DX10_CLAMP.bits(),
    },
    FieldInfo {
        name: "DEBUG_MODE",
        field: field_layouts::r1_gs::DEBUG_MODE.bits(),
    },
    FieldInfo {
        name: "IEEE_MODE",
        field: field_layouts::r1_gs::IEEE_MODE.bits(),
    },
    FieldInfo {
        name: "CU_GROUP_ENABLE",
        field: field_layouts::r1_gs::CU_GROUP_ENABLE.bits(),
    },
    FieldInfo {
        name: "CACHE_CTL",
        field: field_layouts::r1_gs::CACHE_CTL.bits(),
    },
    FieldInfo {
        name: "CDBG_USER",
        field: field_layouts::r1_gs::CDBG_USER.bits(),
    },
];
const FIELDS_R1_HS: &[FieldInfo] = &[
    FieldInfo {
        name: "VGPRS",
        field: field_layouts::r1_hs::VGPRS.bits(),
    },
    FieldInfo {
        name: "SGPRS",
        field: field_layouts::r1_hs::SGPRS.bits(),
    },
    FieldInfo {
        name: "PRIORITY",
        field: field_layouts::r1_hs::PRIORITY.bits(),
    },
    FieldInfo {
        name: "FLOAT_MODE",
        field: field_layouts::r1_hs::FLOAT_MODE.bits(),
    },
    FieldInfo {
        name: "PRIV",
        field: field_layouts::r1_hs::PRIV.bits(),
    },
    FieldInfo {
        name: "DX10_CLAMP",
        field: field_layouts::r1_hs::DX10_CLAMP.bits(),
    },
    FieldInfo {
        name: "DEBUG_MODE",
        field: field_layouts::r1_hs::DEBUG_MODE.bits(),
    },
    FieldInfo {
        name: "IEEE_MODE",
        field: field_layouts::r1_hs::IEEE_MODE.bits(),
    },
    FieldInfo {
        name: "CACHE_CTL",
        field: field_layouts::r1_hs::CACHE_CTL.bits(),
    },
    FieldInfo {
        name: "CDBG_USER",
        field: field_layouts::r1_hs::CDBG_USER.bits(),
    },
];
const FIELDS_R1_LS: &[FieldInfo] = &[
    FieldInfo {
        name: "VGPRS",
        field: field_layouts::r1_ls::VGPRS.bits(),
    },
    FieldInfo {
        name: "SGPRS",
        field: field_layouts::r1_ls::SGPRS.bits(),
    },
    FieldInfo {
        name: "PRIORITY",
        field: field_layouts::r1_ls::PRIORITY.bits(),
    },
    FieldInfo {
        name: "FLOAT_MODE",
        field: field_layouts::r1_ls::FLOAT_MODE.bits(),
    },
    FieldInfo {
        name: "PRIV",
        field: field_layouts::r1_ls::PRIV.bits(),
    },
    FieldInfo {
        name: "DX10_CLAMP",
        field: field_layouts::r1_ls::DX10_CLAMP.bits(),
    },
    FieldInfo {
        name: "DEBUG_MODE",
        field: field_layouts::r1_ls::DEBUG_MODE.bits(),
    },
    FieldInfo {
        name: "IEEE_MODE",
        field: field_layouts::r1_ls::IEEE_MODE.bits(),
    },
    FieldInfo {
        name: "VGPR_COMP_CNT",
        field: field_layouts::r1_ls::VGPR_COMP_CNT.bits(),
    },
    FieldInfo {
        name: "CACHE_CTL",
        field: field_layouts::r1_ls::CACHE_CTL.bits(),
    },
    FieldInfo {
        name: "CDBG_USER",
        field: field_layouts::r1_ls::CDBG_USER.bits(),
    },
];
const FIELDS_R1_CS: &[FieldInfo] = &[
    FieldInfo {
        name: "VGPRS",
        field: field_layouts::r1_cs::VGPRS.bits(),
    },
    FieldInfo {
        name: "SGPRS",
        field: field_layouts::r1_cs::SGPRS.bits(),
    },
    FieldInfo {
        name: "PRIORITY",
        field: field_layouts::r1_cs::PRIORITY.bits(),
    },
    FieldInfo {
        name: "FLOAT_MODE",
        field: field_layouts::r1_cs::FLOAT_MODE.bits(),
    },
    FieldInfo {
        name: "PRIV",
        field: field_layouts::r1_cs::PRIV.bits(),
    },
    FieldInfo {
        name: "DX10_CLAMP",
        field: field_layouts::r1_cs::DX10_CLAMP.bits(),
    },
    FieldInfo {
        name: "DEBUG_MODE",
        field: field_layouts::r1_cs::DEBUG_MODE.bits(),
    },
    FieldInfo {
        name: "IEEE_MODE",
        field: field_layouts::r1_cs::IEEE_MODE.bits(),
    },
    FieldInfo {
        name: "BULKY",
        field: field_layouts::r1_cs::BULKY.bits(),
    },
    FieldInfo {
        name: "CDBG_USER",
        field: field_layouts::r1_cs::CDBG_USER.bits(),
    },
];
const FIELDS_R2_PS: &[FieldInfo] = &[
    FieldInfo {
        name: "SCRATCH_EN",
        field: field_layouts::r2_ps::SCRATCH_EN.bits(),
    },
    FieldInfo {
        name: "USER_SGPR",
        field: field_layouts::r2_ps::USER_SGPR.bits(),
    },
    FieldInfo {
        name: "TRAP_PRESENT",
        field: field_layouts::r2_ps::TRAP_PRESENT.bits(),
    },
    FieldInfo {
        name: "WAVE_CNT_EN",
        field: field_layouts::r2_ps::WAVE_CNT_EN.bits(),
    },
    FieldInfo {
        name: "EXTRA_LDS_SIZE",
        field: field_layouts::r2_ps::EXTRA_LDS_SIZE.bits(),
    },
    FieldInfo {
        name: "EXCP_EN",
        field: field_layouts::r2_ps::EXCP_EN.bits(),
    },
];
const FIELDS_R2_VS: &[FieldInfo] = &[
    FieldInfo {
        name: "SCRATCH_EN",
        field: field_layouts::r2_vs::SCRATCH_EN.bits(),
    },
    FieldInfo {
        name: "USER_SGPR",
        field: field_layouts::r2_vs::USER_SGPR.bits(),
    },
    FieldInfo {
        name: "TRAP_PRESENT",
        field: field_layouts::r2_vs::TRAP_PRESENT.bits(),
    },
    FieldInfo {
        name: "OC_LDS_EN",
        field: field_layouts::r2_vs::OC_LDS_EN.bits(),
    },
    FieldInfo {
        name: "SO_BASE0_EN",
        field: field_layouts::r2_vs::SO_BASE0_EN.bits(),
    },
    FieldInfo {
        name: "SO_BASE1_EN",
        field: field_layouts::r2_vs::SO_BASE1_EN.bits(),
    },
    FieldInfo {
        name: "SO_BASE2_EN",
        field: field_layouts::r2_vs::SO_BASE2_EN.bits(),
    },
    FieldInfo {
        name: "SO_BASE3_EN",
        field: field_layouts::r2_vs::SO_BASE3_EN.bits(),
    },
    FieldInfo {
        name: "SO_EN",
        field: field_layouts::r2_vs::SO_EN.bits(),
    },
    FieldInfo {
        name: "EXCP_EN",
        field: field_layouts::r2_vs::EXCP_EN.bits(),
    },
];
const FIELDS_R2_GS: &[FieldInfo] = &[
    FieldInfo {
        name: "SCRATCH_EN",
        field: field_layouts::r2_gs::SCRATCH_EN.bits(),
    },
    FieldInfo {
        name: "USER_SGPR",
        field: field_layouts::r2_gs::USER_SGPR.bits(),
    },
    FieldInfo {
        name: "TRAP_PRESENT",
        field: field_layouts::r2_gs::TRAP_PRESENT.bits(),
    },
    FieldInfo {
        name: "EXCP_EN",
        field: field_layouts::r2_gs::EXCP_EN.bits(),
    },
];
const FIELDS_R2_ES: &[FieldInfo] = &[
    FieldInfo {
        name: "SCRATCH_EN",
        field: field_layouts::r2_es::SCRATCH_EN.bits(),
    },
    FieldInfo {
        name: "USER_SGPR",
        field: field_layouts::r2_es::USER_SGPR.bits(),
    },
    FieldInfo {
        name: "TRAP_PRESENT",
        field: field_layouts::r2_es::TRAP_PRESENT.bits(),
    },
    FieldInfo {
        name: "OC_LDS_EN",
        field: field_layouts::r2_es::OC_LDS_EN.bits(),
    },
    FieldInfo {
        name: "EXCP_EN",
        field: field_layouts::r2_es::EXCP_EN.bits(),
    },
    FieldInfo {
        name: "LDS_SIZE",
        field: field_layouts::r2_es::LDS_SIZE.bits(),
    },
];
const FIELDS_R2_HS: &[FieldInfo] = &[
    FieldInfo {
        name: "SCRATCH_EN",
        field: field_layouts::r2_hs::SCRATCH_EN.bits(),
    },
    FieldInfo {
        name: "USER_SGPR",
        field: field_layouts::r2_hs::USER_SGPR.bits(),
    },
    FieldInfo {
        name: "TRAP_PRESENT",
        field: field_layouts::r2_hs::TRAP_PRESENT.bits(),
    },
    FieldInfo {
        name: "OC_LDS_EN",
        field: field_layouts::r2_hs::OC_LDS_EN.bits(),
    },
    FieldInfo {
        name: "TG_SIZE_EN",
        field: field_layouts::r2_hs::TG_SIZE_EN.bits(),
    },
    FieldInfo {
        name: "EXCP_EN",
        field: field_layouts::r2_hs::EXCP_EN.bits(),
    },
];
const FIELDS_R2_LS: &[FieldInfo] = &[
    FieldInfo {
        name: "SCRATCH_EN",
        field: field_layouts::r2_ls::SCRATCH_EN.bits(),
    },
    FieldInfo {
        name: "USER_SGPR",
        field: field_layouts::r2_ls::USER_SGPR.bits(),
    },
    FieldInfo {
        name: "TRAP_PRESENT",
        field: field_layouts::r2_ls::TRAP_PRESENT.bits(),
    },
    FieldInfo {
        name: "LDS_SIZE",
        field: field_layouts::r2_ls::LDS_SIZE.bits(),
    },
    FieldInfo {
        name: "EXCP_EN",
        field: field_layouts::r2_ls::EXCP_EN.bits(),
    },
];
const FIELDS_R2_CS: &[FieldInfo] = &[
    FieldInfo {
        name: "SCRATCH_EN",
        field: field_layouts::r2_cs::SCRATCH_EN.bits(),
    },
    FieldInfo {
        name: "USER_SGPR",
        field: field_layouts::r2_cs::USER_SGPR.bits(),
    },
    FieldInfo {
        name: "TRAP_PRESENT",
        field: field_layouts::r2_cs::TRAP_PRESENT.bits(),
    },
    FieldInfo {
        name: "TGID_X_EN",
        field: field_layouts::r2_cs::TGID_X_EN.bits(),
    },
    FieldInfo {
        name: "TGID_Y_EN",
        field: field_layouts::r2_cs::TGID_Y_EN.bits(),
    },
    FieldInfo {
        name: "TGID_Z_EN",
        field: field_layouts::r2_cs::TGID_Z_EN.bits(),
    },
    FieldInfo {
        name: "TG_SIZE_EN",
        field: field_layouts::r2_cs::TG_SIZE_EN.bits(),
    },
    FieldInfo {
        name: "TIDIG_COMP_CNT",
        field: field_layouts::r2_cs::TIDIG_COMP_CNT.bits(),
    },
    FieldInfo {
        name: "EXCP_EN_MSB",
        field: field_layouts::r2_cs::EXCP_EN_MSB.bits(),
    },
    FieldInfo {
        name: "LDS_SIZE",
        field: field_layouts::r2_cs::LDS_SIZE.bits(),
    },
    FieldInfo {
        name: "EXCP_EN",
        field: field_layouts::r2_cs::EXCP_EN.bits(),
    },
];
const FIELDS_R3: &[FieldInfo] = &[
    FieldInfo {
        name: "CU_EN",
        field: field_layouts::r3::CU_EN.bits(),
    },
    FieldInfo {
        name: "WAVE_LIMIT",
        field: field_layouts::r3::WAVE_LIMIT.bits(),
    },
    FieldInfo {
        name: "LOCK_LOW_THRESHOLD",
        field: field_layouts::r3::LOCK_LOW_THRESHOLD.bits(),
    },
];
const FIELDS_R3_HS: &[FieldInfo] = &[
    FieldInfo {
        name: "WAVE_LIMIT",
        field: field_layouts::r3_hs::WAVE_LIMIT.bits(),
    },
    FieldInfo {
        name: "LOCK_LOW_THRESHOLD",
        field: field_layouts::r3_hs::LOCK_LOW_THRESHOLD.bits(),
    },
];
const FIELDS_COMPUTE_HI: &[FieldInfo] = &[
    FieldInfo {
        name: "DATA",
        field: field_layouts::compute_hi::DATA.bits(),
    },
    FieldInfo {
        name: "INST_ATC",
        field: field_layouts::compute_hi::INST_ATC.bits(),
    },
];
const FIELDS_THREAD: &[FieldInfo] = &[
    FieldInfo {
        name: "NUM_THREAD_FULL",
        field: field_layouts::thread::NUM_THREAD_FULL.bits(),
    },
    FieldInfo {
        name: "NUM_THREAD_PARTIAL",
        field: field_layouts::thread::NUM_THREAD_PARTIAL.bits(),
    },
];
const FIELDS_DISPATCH: &[FieldInfo] = &[
    FieldInfo {
        name: "COMPUTE_SHADER_EN",
        field: field_layouts::dispatch::COMPUTE_SHADER_EN.bits(),
    },
    FieldInfo {
        name: "PARTIAL_TG_EN",
        field: field_layouts::dispatch::PARTIAL_TG_EN.bits(),
    },
    FieldInfo {
        name: "FORCE_START_AT_000",
        field: field_layouts::dispatch::FORCE_START_AT_000.bits(),
    },
    FieldInfo {
        name: "ORDERED_APPEND_ENBL",
        field: field_layouts::dispatch::ORDERED_APPEND_ENBL.bits(),
    },
    FieldInfo {
        name: "ORDERED_APPEND_MODE",
        field: field_layouts::dispatch::ORDERED_APPEND_MODE.bits(),
    },
    FieldInfo {
        name: "USE_THREAD_DIMENSIONS",
        field: field_layouts::dispatch::USE_THREAD_DIMENSIONS.bits(),
    },
    FieldInfo {
        name: "ORDER_MODE",
        field: field_layouts::dispatch::ORDER_MODE.bits(),
    },
    FieldInfo {
        name: "DISPATCH_CACHE_CNTL",
        field: field_layouts::dispatch::DISPATCH_CACHE_CNTL.bits(),
    },
    FieldInfo {
        name: "SCALAR_L1_INV_VOL",
        field: field_layouts::dispatch::SCALAR_L1_INV_VOL.bits(),
    },
    FieldInfo {
        name: "VECTOR_L1_INV_VOL",
        field: field_layouts::dispatch::VECTOR_L1_INV_VOL.bits(),
    },
    FieldInfo {
        name: "DATA_ATC",
        field: field_layouts::dispatch::DATA_ATC.bits(),
    },
    FieldInfo {
        name: "RESTORE",
        field: field_layouts::dispatch::RESTORE.bits(),
    },
];
const FIELDS_BLEND: &[FieldInfo] = &[
    FieldInfo {
        name: "COLOR_SRCBLEND",
        field: field_layouts::blend::COLOR_SRCBLEND.bits(),
    },
    FieldInfo {
        name: "COLOR_COMB_FCN",
        field: field_layouts::blend::COLOR_COMB_FCN.bits(),
    },
    FieldInfo {
        name: "COLOR_DESTBLEND",
        field: field_layouts::blend::COLOR_DESTBLEND.bits(),
    },
    FieldInfo {
        name: "ALPHA_SRCBLEND",
        field: field_layouts::blend::ALPHA_SRCBLEND.bits(),
    },
    FieldInfo {
        name: "ALPHA_COMB_FCN",
        field: field_layouts::blend::ALPHA_COMB_FCN.bits(),
    },
    FieldInfo {
        name: "ALPHA_DESTBLEND",
        field: field_layouts::blend::ALPHA_DESTBLEND.bits(),
    },
    FieldInfo {
        name: "SEPARATE_ALPHA_BLEND",
        field: field_layouts::blend::SEPARATE_ALPHA_BLEND.bits(),
    },
    FieldInfo {
        name: "ENABLE",
        field: field_layouts::blend::ENABLE.bits(),
    },
    FieldInfo {
        name: "DISABLE_ROP3",
        field: field_layouts::blend::DISABLE_ROP3.bits(),
    },
];
const FIELDS_COLOR_INFO: &[FieldInfo] = &[
    FieldInfo {
        name: "ENDIAN",
        field: field_layouts::color_info::ENDIAN.bits(),
    },
    FieldInfo {
        name: "FORMAT",
        field: field_layouts::color_info::FORMAT.bits(),
    },
    FieldInfo {
        name: "LINEAR_GENERAL",
        field: field_layouts::color_info::LINEAR_GENERAL.bits(),
    },
    FieldInfo {
        name: "NUMBER_TYPE",
        field: field_layouts::color_info::NUMBER_TYPE.bits(),
    },
    FieldInfo {
        name: "COMP_SWAP",
        field: field_layouts::color_info::COMP_SWAP.bits(),
    },
    FieldInfo {
        name: "FAST_CLEAR",
        field: field_layouts::color_info::FAST_CLEAR.bits(),
    },
    FieldInfo {
        name: "COMPRESSION",
        field: field_layouts::color_info::COMPRESSION.bits(),
    },
    FieldInfo {
        name: "BLEND_CLAMP",
        field: field_layouts::color_info::BLEND_CLAMP.bits(),
    },
    FieldInfo {
        name: "BLEND_BYPASS",
        field: field_layouts::color_info::BLEND_BYPASS.bits(),
    },
    FieldInfo {
        name: "SIMPLE_FLOAT",
        field: field_layouts::color_info::SIMPLE_FLOAT.bits(),
    },
    FieldInfo {
        name: "ROUND_MODE",
        field: field_layouts::color_info::ROUND_MODE.bits(),
    },
    FieldInfo {
        name: "CMASK_IS_LINEAR",
        field: field_layouts::color_info::CMASK_IS_LINEAR.bits(),
    },
    FieldInfo {
        name: "BLEND_OPT_DONT_RD_DST",
        field: field_layouts::color_info::BLEND_OPT_DONT_RD_DST.bits(),
    },
    FieldInfo {
        name: "BLEND_OPT_DISCARD_PIXEL",
        field: field_layouts::color_info::BLEND_OPT_DISCARD_PIXEL.bits(),
    },
    FieldInfo {
        name: "FMASK_COMPRESSION_DISABLE",
        field: field_layouts::color_info::FMASK_COMPRESSION_DISABLE.bits(),
    },
];
const FIELDS_COLOR_ATTRIB: &[FieldInfo] = &[
    FieldInfo {
        name: "TILE_MODE_INDEX",
        field: field_layouts::color_attrib::TILE_MODE_INDEX.bits(),
    },
    FieldInfo {
        name: "FMASK_TILE_MODE_INDEX",
        field: field_layouts::color_attrib::FMASK_TILE_MODE_INDEX.bits(),
    },
    FieldInfo {
        name: "FMASK_BANK_HEIGHT",
        field: field_layouts::color_attrib::FMASK_BANK_HEIGHT.bits(),
    },
    FieldInfo {
        name: "NUM_SAMPLES",
        field: field_layouts::color_attrib::NUM_SAMPLES.bits(),
    },
    FieldInfo {
        name: "NUM_FRAGMENTS",
        field: field_layouts::color_attrib::NUM_FRAGMENTS.bits(),
    },
    FieldInfo {
        name: "FORCE_DST_ALPHA_1",
        field: field_layouts::color_attrib::FORCE_DST_ALPHA_1.bits(),
    },
];
const FIELDS_PITCH: &[FieldInfo] = &[
    FieldInfo {
        name: "TILE_MAX",
        field: field_layouts::pitch::TILE_MAX.bits(),
    },
    FieldInfo {
        name: "FMASK_TILE_MAX",
        field: field_layouts::pitch::FMASK_TILE_MAX.bits(),
    },
];
const FIELDS_SLICE: &[FieldInfo] = &[FieldInfo {
    name: "TILE_MAX",
    field: field_layouts::slice::TILE_MAX.bits(),
}];
const FIELDS_CMASK_SLICE: &[FieldInfo] = &[FieldInfo {
    name: "TILE_MAX",
    field: field_layouts::cmask_slice::TILE_MAX.bits(),
}];
const FIELDS_VIEW: &[FieldInfo] = &[
    FieldInfo {
        name: "SLICE_START",
        field: field_layouts::view::SLICE_START.bits(),
    },
    FieldInfo {
        name: "SLICE_MAX",
        field: field_layouts::view::SLICE_MAX.bits(),
    },
];
const FIELDS_COLOR_CONTROL: &[FieldInfo] = &[
    FieldInfo {
        name: "DEGAMMA_ENABLE",
        field: field_layouts::color_control::DEGAMMA_ENABLE.bits(),
    },
    FieldInfo {
        name: "MODE",
        field: field_layouts::color_control::MODE.bits(),
    },
    FieldInfo {
        name: "ROP3",
        field: field_layouts::color_control::ROP3.bits(),
    },
];
const FIELDS_TARGET_MASK: &[FieldInfo] = &[
    FieldInfo {
        name: "TARGET0_ENABLE",
        field: field_layouts::target_mask::TARGET0_ENABLE.bits(),
    },
    FieldInfo {
        name: "TARGET1_ENABLE",
        field: field_layouts::target_mask::TARGET1_ENABLE.bits(),
    },
    FieldInfo {
        name: "TARGET2_ENABLE",
        field: field_layouts::target_mask::TARGET2_ENABLE.bits(),
    },
    FieldInfo {
        name: "TARGET3_ENABLE",
        field: field_layouts::target_mask::TARGET3_ENABLE.bits(),
    },
    FieldInfo {
        name: "TARGET4_ENABLE",
        field: field_layouts::target_mask::TARGET4_ENABLE.bits(),
    },
    FieldInfo {
        name: "TARGET5_ENABLE",
        field: field_layouts::target_mask::TARGET5_ENABLE.bits(),
    },
    FieldInfo {
        name: "TARGET6_ENABLE",
        field: field_layouts::target_mask::TARGET6_ENABLE.bits(),
    },
    FieldInfo {
        name: "TARGET7_ENABLE",
        field: field_layouts::target_mask::TARGET7_ENABLE.bits(),
    },
];
const FIELDS_SHADER_MASK: &[FieldInfo] = &[
    FieldInfo {
        name: "OUTPUT0_ENABLE",
        field: field_layouts::shader_mask::OUTPUT0_ENABLE.bits(),
    },
    FieldInfo {
        name: "OUTPUT1_ENABLE",
        field: field_layouts::shader_mask::OUTPUT1_ENABLE.bits(),
    },
    FieldInfo {
        name: "OUTPUT2_ENABLE",
        field: field_layouts::shader_mask::OUTPUT2_ENABLE.bits(),
    },
    FieldInfo {
        name: "OUTPUT3_ENABLE",
        field: field_layouts::shader_mask::OUTPUT3_ENABLE.bits(),
    },
    FieldInfo {
        name: "OUTPUT4_ENABLE",
        field: field_layouts::shader_mask::OUTPUT4_ENABLE.bits(),
    },
    FieldInfo {
        name: "OUTPUT5_ENABLE",
        field: field_layouts::shader_mask::OUTPUT5_ENABLE.bits(),
    },
    FieldInfo {
        name: "OUTPUT6_ENABLE",
        field: field_layouts::shader_mask::OUTPUT6_ENABLE.bits(),
    },
    FieldInfo {
        name: "OUTPUT7_ENABLE",
        field: field_layouts::shader_mask::OUTPUT7_ENABLE.bits(),
    },
];
const FIELDS_DEPTH: &[FieldInfo] = &[
    FieldInfo {
        name: "STENCIL_ENABLE",
        field: field_layouts::depth::STENCIL_ENABLE.bits(),
    },
    FieldInfo {
        name: "Z_ENABLE",
        field: field_layouts::depth::Z_ENABLE.bits(),
    },
    FieldInfo {
        name: "Z_WRITE_ENABLE",
        field: field_layouts::depth::Z_WRITE_ENABLE.bits(),
    },
    FieldInfo {
        name: "DEPTH_BOUNDS_ENABLE",
        field: field_layouts::depth::DEPTH_BOUNDS_ENABLE.bits(),
    },
    FieldInfo {
        name: "ZFUNC",
        field: field_layouts::depth::ZFUNC.bits(),
    },
    FieldInfo {
        name: "BACKFACE_ENABLE",
        field: field_layouts::depth::BACKFACE_ENABLE.bits(),
    },
    FieldInfo {
        name: "STENCILFUNC",
        field: field_layouts::depth::STENCILFUNC.bits(),
    },
    FieldInfo {
        name: "STENCILFUNC_BF",
        field: field_layouts::depth::STENCILFUNC_BF.bits(),
    },
    FieldInfo {
        name: "ENABLE_COLOR_WRITES_ON_DEPTH_FAIL",
        field: field_layouts::depth::ENABLE_COLOR_WRITES_ON_DEPTH_FAIL.bits(),
    },
    FieldInfo {
        name: "DISABLE_COLOR_WRITES_ON_DEPTH_PASS",
        field: field_layouts::depth::DISABLE_COLOR_WRITES_ON_DEPTH_PASS.bits(),
    },
];
const FIELDS_STENCIL: &[FieldInfo] = &[
    FieldInfo {
        name: "STENCILFAIL",
        field: field_layouts::stencil::STENCILFAIL.bits(),
    },
    FieldInfo {
        name: "STENCILZPASS",
        field: field_layouts::stencil::STENCILZPASS.bits(),
    },
    FieldInfo {
        name: "STENCILZFAIL",
        field: field_layouts::stencil::STENCILZFAIL.bits(),
    },
    FieldInfo {
        name: "STENCILFAIL_BF",
        field: field_layouts::stencil::STENCILFAIL_BF.bits(),
    },
    FieldInfo {
        name: "STENCILZPASS_BF",
        field: field_layouts::stencil::STENCILZPASS_BF.bits(),
    },
    FieldInfo {
        name: "STENCILZFAIL_BF",
        field: field_layouts::stencil::STENCILZFAIL_BF.bits(),
    },
];
const FIELDS_STENCIL_REF: &[FieldInfo] = &[
    FieldInfo {
        name: "STENCILTESTVAL",
        field: field_layouts::stencil_ref::STENCILTESTVAL.bits(),
    },
    FieldInfo {
        name: "STENCILMASK",
        field: field_layouts::stencil_ref::STENCILMASK.bits(),
    },
    FieldInfo {
        name: "STENCILWRITEMASK",
        field: field_layouts::stencil_ref::STENCILWRITEMASK.bits(),
    },
    FieldInfo {
        name: "STENCILOPVAL",
        field: field_layouts::stencil_ref::STENCILOPVAL.bits(),
    },
];
const FIELDS_STENCIL_REF_BF: &[FieldInfo] = &[
    FieldInfo {
        name: "STENCILTESTVAL_BF",
        field: field_layouts::stencil_ref_bf::STENCILTESTVAL_BF.bits(),
    },
    FieldInfo {
        name: "STENCILMASK_BF",
        field: field_layouts::stencil_ref_bf::STENCILMASK_BF.bits(),
    },
    FieldInfo {
        name: "STENCILWRITEMASK_BF",
        field: field_layouts::stencil_ref_bf::STENCILWRITEMASK_BF.bits(),
    },
    FieldInfo {
        name: "STENCILOPVAL_BF",
        field: field_layouts::stencil_ref_bf::STENCILOPVAL_BF.bits(),
    },
];
const FIELDS_STENCIL_CLEAR: &[FieldInfo] = &[FieldInfo {
    name: "CLEAR",
    field: field_layouts::stencil_clear::CLEAR.bits(),
}];
const FIELDS_DB_VIEW: &[FieldInfo] = &[
    FieldInfo {
        name: "SLICE_START",
        field: field_layouts::db_view::SLICE_START.bits(),
    },
    FieldInfo {
        name: "SLICE_MAX",
        field: field_layouts::db_view::SLICE_MAX.bits(),
    },
    FieldInfo {
        name: "Z_READ_ONLY",
        field: field_layouts::db_view::Z_READ_ONLY.bits(),
    },
    FieldInfo {
        name: "STENCIL_READ_ONLY",
        field: field_layouts::db_view::STENCIL_READ_ONLY.bits(),
    },
];
const FIELDS_DB_SIZE: &[FieldInfo] = &[
    FieldInfo {
        name: "PITCH_TILE_MAX",
        field: field_layouts::db_size::PITCH_TILE_MAX.bits(),
    },
    FieldInfo {
        name: "HEIGHT_TILE_MAX",
        field: field_layouts::db_size::HEIGHT_TILE_MAX.bits(),
    },
];
const FIELDS_DB_SLICE: &[FieldInfo] = &[FieldInfo {
    name: "SLICE_TILE_MAX",
    field: field_layouts::db_slice::SLICE_TILE_MAX.bits(),
}];
const FIELDS_Z_INFO: &[FieldInfo] = &[
    FieldInfo {
        name: "FORMAT",
        field: field_layouts::z_info::FORMAT.bits(),
    },
    FieldInfo {
        name: "NUM_SAMPLES",
        field: field_layouts::z_info::NUM_SAMPLES.bits(),
    },
    FieldInfo {
        name: "TILE_SPLIT",
        field: field_layouts::z_info::TILE_SPLIT.bits(),
    },
    FieldInfo {
        name: "TILE_MODE_INDEX",
        field: field_layouts::z_info::TILE_MODE_INDEX.bits(),
    },
    FieldInfo {
        name: "ALLOW_EXPCLEAR",
        field: field_layouts::z_info::ALLOW_EXPCLEAR.bits(),
    },
    FieldInfo {
        name: "READ_SIZE",
        field: field_layouts::z_info::READ_SIZE.bits(),
    },
    FieldInfo {
        name: "TILE_SURFACE_ENABLE",
        field: field_layouts::z_info::TILE_SURFACE_ENABLE.bits(),
    },
    FieldInfo {
        name: "ZRANGE_PRECISION",
        field: field_layouts::z_info::ZRANGE_PRECISION.bits(),
    },
];
const FIELDS_STENCIL_INFO: &[FieldInfo] = &[
    FieldInfo {
        name: "FORMAT",
        field: field_layouts::stencil_info::FORMAT.bits(),
    },
    FieldInfo {
        name: "TILE_SPLIT",
        field: field_layouts::stencil_info::TILE_SPLIT.bits(),
    },
    FieldInfo {
        name: "TILE_MODE_INDEX",
        field: field_layouts::stencil_info::TILE_MODE_INDEX.bits(),
    },
    FieldInfo {
        name: "ALLOW_EXPCLEAR",
        field: field_layouts::stencil_info::ALLOW_EXPCLEAR.bits(),
    },
    FieldInfo {
        name: "TILE_STENCIL_DISABLE",
        field: field_layouts::stencil_info::TILE_STENCIL_DISABLE.bits(),
    },
];
const FIELDS_DB_SHADER: &[FieldInfo] = &[
    FieldInfo {
        name: "Z_EXPORT_ENABLE",
        field: field_layouts::db_shader::Z_EXPORT_ENABLE.bits(),
    },
    FieldInfo {
        name: "STENCIL_TEST_VAL_EXPORT_ENABLE",
        field: field_layouts::db_shader::STENCIL_TEST_VAL_EXPORT_ENABLE.bits(),
    },
    FieldInfo {
        name: "STENCIL_OP_VAL_EXPORT_ENABLE",
        field: field_layouts::db_shader::STENCIL_OP_VAL_EXPORT_ENABLE.bits(),
    },
    FieldInfo {
        name: "Z_ORDER",
        field: field_layouts::db_shader::Z_ORDER.bits(),
    },
    FieldInfo {
        name: "KILL_ENABLE",
        field: field_layouts::db_shader::KILL_ENABLE.bits(),
    },
    FieldInfo {
        name: "COVERAGE_TO_MASK_ENABLE",
        field: field_layouts::db_shader::COVERAGE_TO_MASK_ENABLE.bits(),
    },
    FieldInfo {
        name: "MASK_EXPORT_ENABLE",
        field: field_layouts::db_shader::MASK_EXPORT_ENABLE.bits(),
    },
    FieldInfo {
        name: "EXEC_ON_HIER_FAIL",
        field: field_layouts::db_shader::EXEC_ON_HIER_FAIL.bits(),
    },
    FieldInfo {
        name: "EXEC_ON_NOOP",
        field: field_layouts::db_shader::EXEC_ON_NOOP.bits(),
    },
    FieldInfo {
        name: "ALPHA_TO_MASK_DISABLE",
        field: field_layouts::db_shader::ALPHA_TO_MASK_DISABLE.bits(),
    },
    FieldInfo {
        name: "DEPTH_BEFORE_SHADER",
        field: field_layouts::db_shader::DEPTH_BEFORE_SHADER.bits(),
    },
    FieldInfo {
        name: "CONSERVATIVE_Z_EXPORT",
        field: field_layouts::db_shader::CONSERVATIVE_Z_EXPORT.bits(),
    },
];
const FIELDS_SCISSOR_TL: &[FieldInfo] = &[
    FieldInfo {
        name: "TL_X",
        field: field_layouts::scissor_tl::TL_X.bits(),
    },
    FieldInfo {
        name: "TL_Y",
        field: field_layouts::scissor_tl::TL_Y.bits(),
    },
    FieldInfo {
        name: "WINDOW_OFFSET_DISABLE",
        field: field_layouts::scissor_tl::WINDOW_OFFSET_DISABLE.bits(),
    },
];
const FIELDS_SCISSOR_BR: &[FieldInfo] = &[
    FieldInfo {
        name: "BR_X",
        field: field_layouts::scissor_br::BR_X.bits(),
    },
    FieldInfo {
        name: "BR_Y",
        field: field_layouts::scissor_br::BR_Y.bits(),
    },
];
const FIELDS_SCREEN_TL: &[FieldInfo] = &[
    FieldInfo {
        name: "TL_X",
        field: field_layouts::screen_tl::TL_X.bits(),
    },
    FieldInfo {
        name: "TL_Y",
        field: field_layouts::screen_tl::TL_Y.bits(),
    },
];
const FIELDS_SCREEN_BR: &[FieldInfo] = &[
    FieldInfo {
        name: "BR_X",
        field: field_layouts::screen_br::BR_X.bits(),
    },
    FieldInfo {
        name: "BR_Y",
        field: field_layouts::screen_br::BR_Y.bits(),
    },
];
const FIELDS_VTE: &[FieldInfo] = &[
    FieldInfo {
        name: "VPORT_X_SCALE_ENA",
        field: field_layouts::vte::VPORT_X_SCALE_ENA.bits(),
    },
    FieldInfo {
        name: "VPORT_X_OFFSET_ENA",
        field: field_layouts::vte::VPORT_X_OFFSET_ENA.bits(),
    },
    FieldInfo {
        name: "VPORT_Y_SCALE_ENA",
        field: field_layouts::vte::VPORT_Y_SCALE_ENA.bits(),
    },
    FieldInfo {
        name: "VPORT_Y_OFFSET_ENA",
        field: field_layouts::vte::VPORT_Y_OFFSET_ENA.bits(),
    },
    FieldInfo {
        name: "VPORT_Z_SCALE_ENA",
        field: field_layouts::vte::VPORT_Z_SCALE_ENA.bits(),
    },
    FieldInfo {
        name: "VPORT_Z_OFFSET_ENA",
        field: field_layouts::vte::VPORT_Z_OFFSET_ENA.bits(),
    },
    FieldInfo {
        name: "VTX_XY_FMT",
        field: field_layouts::vte::VTX_XY_FMT.bits(),
    },
    FieldInfo {
        name: "VTX_Z_FMT",
        field: field_layouts::vte::VTX_Z_FMT.bits(),
    },
    FieldInfo {
        name: "VTX_W0_FMT",
        field: field_layouts::vte::VTX_W0_FMT.bits(),
    },
    FieldInfo {
        name: "PERFCOUNTER_REF",
        field: field_layouts::vte::PERFCOUNTER_REF.bits(),
    },
];
const FIELDS_CLIP: &[FieldInfo] = &[
    FieldInfo {
        name: "UCP_ENA_0",
        field: field_layouts::clip::UCP_ENA_0.bits(),
    },
    FieldInfo {
        name: "UCP_ENA_1",
        field: field_layouts::clip::UCP_ENA_1.bits(),
    },
    FieldInfo {
        name: "UCP_ENA_2",
        field: field_layouts::clip::UCP_ENA_2.bits(),
    },
    FieldInfo {
        name: "UCP_ENA_3",
        field: field_layouts::clip::UCP_ENA_3.bits(),
    },
    FieldInfo {
        name: "UCP_ENA_4",
        field: field_layouts::clip::UCP_ENA_4.bits(),
    },
    FieldInfo {
        name: "UCP_ENA_5",
        field: field_layouts::clip::UCP_ENA_5.bits(),
    },
    FieldInfo {
        name: "PS_UCP_Y_SCALE_NEG",
        field: field_layouts::clip::PS_UCP_Y_SCALE_NEG.bits(),
    },
    FieldInfo {
        name: "PS_UCP_MODE",
        field: field_layouts::clip::PS_UCP_MODE.bits(),
    },
    FieldInfo {
        name: "CLIP_DISABLE",
        field: field_layouts::clip::CLIP_DISABLE.bits(),
    },
    FieldInfo {
        name: "UCP_CULL_ONLY_ENA",
        field: field_layouts::clip::UCP_CULL_ONLY_ENA.bits(),
    },
    FieldInfo {
        name: "BOUNDARY_EDGE_FLAG_ENA",
        field: field_layouts::clip::BOUNDARY_EDGE_FLAG_ENA.bits(),
    },
    FieldInfo {
        name: "DX_CLIP_SPACE_DEF",
        field: field_layouts::clip::DX_CLIP_SPACE_DEF.bits(),
    },
    FieldInfo {
        name: "DIS_CLIP_ERR_DETECT",
        field: field_layouts::clip::DIS_CLIP_ERR_DETECT.bits(),
    },
    FieldInfo {
        name: "VTX_KILL_OR",
        field: field_layouts::clip::VTX_KILL_OR.bits(),
    },
    FieldInfo {
        name: "DX_RASTERIZATION_KILL",
        field: field_layouts::clip::DX_RASTERIZATION_KILL.bits(),
    },
    FieldInfo {
        name: "DX_LINEAR_ATTR_CLIP_ENA",
        field: field_layouts::clip::DX_LINEAR_ATTR_CLIP_ENA.bits(),
    },
    FieldInfo {
        name: "VTE_VPORT_PROVOKE_DISABLE",
        field: field_layouts::clip::VTE_VPORT_PROVOKE_DISABLE.bits(),
    },
    FieldInfo {
        name: "ZCLIP_NEAR_DISABLE",
        field: field_layouts::clip::ZCLIP_NEAR_DISABLE.bits(),
    },
    FieldInfo {
        name: "ZCLIP_FAR_DISABLE",
        field: field_layouts::clip::ZCLIP_FAR_DISABLE.bits(),
    },
];
const FIELDS_MULTI_VGT: &[FieldInfo] = &[
    FieldInfo {
        name: "PRIMGROUP_SIZE",
        field: field_layouts::multi_vgt::PRIMGROUP_SIZE.bits(),
    },
    FieldInfo {
        name: "PARTIAL_VS_WAVE_ON",
        field: field_layouts::multi_vgt::PARTIAL_VS_WAVE_ON.bits(),
    },
    FieldInfo {
        name: "SWITCH_ON_EOP",
        field: field_layouts::multi_vgt::SWITCH_ON_EOP.bits(),
    },
    FieldInfo {
        name: "PARTIAL_ES_WAVE_ON",
        field: field_layouts::multi_vgt::PARTIAL_ES_WAVE_ON.bits(),
    },
    FieldInfo {
        name: "SWITCH_ON_EOI",
        field: field_layouts::multi_vgt::SWITCH_ON_EOI.bits(),
    },
    FieldInfo {
        name: "WD_SWITCH_ON_EOP",
        field: field_layouts::multi_vgt::WD_SWITCH_ON_EOP.bits(),
    },
];
const FIELDS_STAGES: &[FieldInfo] = &[
    FieldInfo {
        name: "LS_EN",
        field: field_layouts::stages::LS_EN.bits(),
    },
    FieldInfo {
        name: "HS_EN",
        field: field_layouts::stages::HS_EN.bits(),
    },
    FieldInfo {
        name: "ES_EN",
        field: field_layouts::stages::ES_EN.bits(),
    },
    FieldInfo {
        name: "GS_EN",
        field: field_layouts::stages::GS_EN.bits(),
    },
    FieldInfo {
        name: "VS_EN",
        field: field_layouts::stages::VS_EN.bits(),
    },
    FieldInfo {
        name: "DYNAMIC_HS",
        field: field_layouts::stages::DYNAMIC_HS.bits(),
    },
];
const FIELDS_LS_HS: &[FieldInfo] = &[
    FieldInfo {
        name: "NUM_PATCHES",
        field: field_layouts::ls_hs::NUM_PATCHES.bits(),
    },
    FieldInfo {
        name: "HS_NUM_INPUT_CP",
        field: field_layouts::ls_hs::HS_NUM_INPUT_CP.bits(),
    },
    FieldInfo {
        name: "HS_NUM_OUTPUT_CP",
        field: field_layouts::ls_hs::HS_NUM_OUTPUT_CP.bits(),
    },
];
const FIELDS_PRIMITIVE: &[FieldInfo] = &[FieldInfo {
    name: "PRIM_TYPE",
    field: field_layouts::primitive::PRIM_TYPE.bits(),
}];
const FIELDS_INDEX: &[FieldInfo] = &[FieldInfo {
    name: "INDEX_TYPE",
    field: field_layouts::index::INDEX_TYPE.bits(),
}];
const FIELDS_DMA_INDEX: &[FieldInfo] = &[
    FieldInfo {
        name: "INDEX_TYPE",
        field: field_layouts::dma_index::INDEX_TYPE.bits(),
    },
    FieldInfo {
        name: "SWAP_MODE",
        field: field_layouts::dma_index::SWAP_MODE.bits(),
    },
];
const FIELDS_TF: &[FieldInfo] = &[
    FieldInfo {
        name: "TYPE",
        field: field_layouts::tf::TYPE.bits(),
    },
    FieldInfo {
        name: "PARTITIONING",
        field: field_layouts::tf::PARTITIONING.bits(),
    },
    FieldInfo {
        name: "TOPOLOGY",
        field: field_layouts::tf::TOPOLOGY.bits(),
    },
];
const FIELDS_SU_MODE: &[FieldInfo] = &[
    FieldInfo {
        name: "CULL_FRONT",
        field: field_layouts::su_mode::CULL_FRONT.bits(),
    },
    FieldInfo {
        name: "CULL_BACK",
        field: field_layouts::su_mode::CULL_BACK.bits(),
    },
    FieldInfo {
        name: "FACE",
        field: field_layouts::su_mode::FACE.bits(),
    },
    FieldInfo {
        name: "POLY_MODE",
        field: field_layouts::su_mode::POLY_MODE.bits(),
    },
    FieldInfo {
        name: "POLYMODE_FRONT_PTYPE",
        field: field_layouts::su_mode::POLYMODE_FRONT_PTYPE.bits(),
    },
    FieldInfo {
        name: "POLYMODE_BACK_PTYPE",
        field: field_layouts::su_mode::POLYMODE_BACK_PTYPE.bits(),
    },
    FieldInfo {
        name: "POLY_OFFSET_FRONT_ENABLE",
        field: field_layouts::su_mode::POLY_OFFSET_FRONT_ENABLE.bits(),
    },
    FieldInfo {
        name: "POLY_OFFSET_BACK_ENABLE",
        field: field_layouts::su_mode::POLY_OFFSET_BACK_ENABLE.bits(),
    },
    FieldInfo {
        name: "POLY_OFFSET_PARA_ENABLE",
        field: field_layouts::su_mode::POLY_OFFSET_PARA_ENABLE.bits(),
    },
    FieldInfo {
        name: "VTX_WINDOW_OFFSET_ENABLE",
        field: field_layouts::su_mode::VTX_WINDOW_OFFSET_ENABLE.bits(),
    },
    FieldInfo {
        name: "PROVOKING_VTX_LAST",
        field: field_layouts::su_mode::PROVOKING_VTX_LAST.bits(),
    },
    FieldInfo {
        name: "PERSP_CORR_DIS",
        field: field_layouts::su_mode::PERSP_CORR_DIS.bits(),
    },
    FieldInfo {
        name: "MULTI_PRIM_IB_ENA",
        field: field_layouts::su_mode::MULTI_PRIM_IB_ENA.bits(),
    },
];
const FIELDS_PS_INPUT_EARLY: &[FieldInfo] = &[
    FieldInfo {
        name: "OFFSET",
        field: field_layouts::ps_input_early::OFFSET.bits(),
    },
    FieldInfo {
        name: "DEFAULT_VAL",
        field: field_layouts::ps_input_early::DEFAULT_VAL.bits(),
    },
    FieldInfo {
        name: "FLAT_SHADE",
        field: field_layouts::ps_input_early::FLAT_SHADE.bits(),
    },
    FieldInfo {
        name: "CYL_WRAP",
        field: field_layouts::ps_input_early::CYL_WRAP.bits(),
    },
    FieldInfo {
        name: "PT_SPRITE_TEX",
        field: field_layouts::ps_input_early::PT_SPRITE_TEX.bits(),
    },
    FieldInfo {
        name: "DUP",
        field: field_layouts::ps_input_early::DUP.bits(),
    },
];
const FIELDS_PS_INPUT_LATE: &[FieldInfo] = &[
    FieldInfo {
        name: "OFFSET",
        field: field_layouts::ps_input_late::OFFSET.bits(),
    },
    FieldInfo {
        name: "DEFAULT_VAL",
        field: field_layouts::ps_input_late::DEFAULT_VAL.bits(),
    },
    FieldInfo {
        name: "FLAT_SHADE",
        field: field_layouts::ps_input_late::FLAT_SHADE.bits(),
    },
    FieldInfo {
        name: "DUP",
        field: field_layouts::ps_input_late::DUP.bits(),
    },
];
const FIELDS_PS_INPUT_ENABLE: &[FieldInfo] = &[
    FieldInfo {
        name: "PERSP_SAMPLE_ENA",
        field: field_layouts::ps_input_enable::PERSP_SAMPLE_ENA.bits(),
    },
    FieldInfo {
        name: "PERSP_CENTER_ENA",
        field: field_layouts::ps_input_enable::PERSP_CENTER_ENA.bits(),
    },
    FieldInfo {
        name: "PERSP_CENTROID_ENA",
        field: field_layouts::ps_input_enable::PERSP_CENTROID_ENA.bits(),
    },
    FieldInfo {
        name: "PERSP_PULL_MODEL_ENA",
        field: field_layouts::ps_input_enable::PERSP_PULL_MODEL_ENA.bits(),
    },
    FieldInfo {
        name: "LINEAR_SAMPLE_ENA",
        field: field_layouts::ps_input_enable::LINEAR_SAMPLE_ENA.bits(),
    },
    FieldInfo {
        name: "LINEAR_CENTER_ENA",
        field: field_layouts::ps_input_enable::LINEAR_CENTER_ENA.bits(),
    },
    FieldInfo {
        name: "LINEAR_CENTROID_ENA",
        field: field_layouts::ps_input_enable::LINEAR_CENTROID_ENA.bits(),
    },
    FieldInfo {
        name: "LINE_STIPPLE_TEX_ENA",
        field: field_layouts::ps_input_enable::LINE_STIPPLE_TEX_ENA.bits(),
    },
    FieldInfo {
        name: "POS_X_FLOAT_ENA",
        field: field_layouts::ps_input_enable::POS_X_FLOAT_ENA.bits(),
    },
    FieldInfo {
        name: "POS_Y_FLOAT_ENA",
        field: field_layouts::ps_input_enable::POS_Y_FLOAT_ENA.bits(),
    },
    FieldInfo {
        name: "POS_Z_FLOAT_ENA",
        field: field_layouts::ps_input_enable::POS_Z_FLOAT_ENA.bits(),
    },
    FieldInfo {
        name: "POS_W_FLOAT_ENA",
        field: field_layouts::ps_input_enable::POS_W_FLOAT_ENA.bits(),
    },
    FieldInfo {
        name: "FRONT_FACE_ENA",
        field: field_layouts::ps_input_enable::FRONT_FACE_ENA.bits(),
    },
    FieldInfo {
        name: "ANCILLARY_ENA",
        field: field_layouts::ps_input_enable::ANCILLARY_ENA.bits(),
    },
    FieldInfo {
        name: "SAMPLE_COVERAGE_ENA",
        field: field_layouts::ps_input_enable::SAMPLE_COVERAGE_ENA.bits(),
    },
    FieldInfo {
        name: "POS_FIXED_PT_ENA",
        field: field_layouts::ps_input_enable::POS_FIXED_PT_ENA.bits(),
    },
];
const FIELDS_PS_CONTROL: &[FieldInfo] = &[
    FieldInfo {
        name: "NUM_INTERP",
        field: field_layouts::ps_control::NUM_INTERP.bits(),
    },
    FieldInfo {
        name: "PARAM_GEN",
        field: field_layouts::ps_control::PARAM_GEN.bits(),
    },
    FieldInfo {
        name: "BC_OPTIMIZE_DISABLE",
        field: field_layouts::ps_control::BC_OPTIMIZE_DISABLE.bits(),
    },
];
const FIELDS_COLOR_EXPORT: &[FieldInfo] = &[
    FieldInfo {
        name: "COL0_EXPORT_FORMAT",
        field: field_layouts::color_export::COL0_EXPORT_FORMAT.bits(),
    },
    FieldInfo {
        name: "COL1_EXPORT_FORMAT",
        field: field_layouts::color_export::COL1_EXPORT_FORMAT.bits(),
    },
    FieldInfo {
        name: "COL2_EXPORT_FORMAT",
        field: field_layouts::color_export::COL2_EXPORT_FORMAT.bits(),
    },
    FieldInfo {
        name: "COL3_EXPORT_FORMAT",
        field: field_layouts::color_export::COL3_EXPORT_FORMAT.bits(),
    },
    FieldInfo {
        name: "COL4_EXPORT_FORMAT",
        field: field_layouts::color_export::COL4_EXPORT_FORMAT.bits(),
    },
    FieldInfo {
        name: "COL5_EXPORT_FORMAT",
        field: field_layouts::color_export::COL5_EXPORT_FORMAT.bits(),
    },
    FieldInfo {
        name: "COL6_EXPORT_FORMAT",
        field: field_layouts::color_export::COL6_EXPORT_FORMAT.bits(),
    },
    FieldInfo {
        name: "COL7_EXPORT_FORMAT",
        field: field_layouts::color_export::COL7_EXPORT_FORMAT.bits(),
    },
];
const FIELDS_LATE_ALLOC: &[FieldInfo] = &[FieldInfo {
    name: "LIMIT",
    field: field_layouts::late_alloc::LIMIT.bits(),
}];
/// Covered gfx7 register metadata, sorted by absolute dword address.
pub const REGISTERS: &[RegisterInfo] = &[
    RegisterInfo {
        address: 0x2231,
        name: "VGT_CACHE_INVALIDATION",
        space: RegisterSpace::Config,
        fields: &[],
    },
    RegisterInfo {
        address: 0x2235,
        name: "VGT_GS_VERTEX_REUSE",
        space: RegisterSpace::Config,
        fields: &[],
    },
    RegisterInfo {
        address: 0x2c07,
        name: "SPI_SHADER_PGM_RSRC3_PS",
        space: RegisterSpace::Shader,
        fields: FIELDS_R3,
    },
    RegisterInfo {
        address: 0x2c08,
        name: "SPI_SHADER_PGM_LO_PS",
        space: RegisterSpace::Shader,
        fields: FIELDS_PROGRAM_LO,
    },
    RegisterInfo {
        address: 0x2c09,
        name: "SPI_SHADER_PGM_HI_PS",
        space: RegisterSpace::Shader,
        fields: FIELDS_PROGRAM_HI,
    },
    RegisterInfo {
        address: 0x2c0a,
        name: "SPI_SHADER_PGM_RSRC1_PS",
        space: RegisterSpace::Shader,
        fields: FIELDS_R1_PS,
    },
    RegisterInfo {
        address: 0x2c0b,
        name: "SPI_SHADER_PGM_RSRC2_PS",
        space: RegisterSpace::Shader,
        fields: FIELDS_R2_PS,
    },
    RegisterInfo {
        address: 0x2c0c,
        name: "SPI_SHADER_USER_DATA_PS_0",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2c0d,
        name: "SPI_SHADER_USER_DATA_PS_1",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2c0e,
        name: "SPI_SHADER_USER_DATA_PS_2",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2c0f,
        name: "SPI_SHADER_USER_DATA_PS_3",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2c10,
        name: "SPI_SHADER_USER_DATA_PS_4",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2c11,
        name: "SPI_SHADER_USER_DATA_PS_5",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2c12,
        name: "SPI_SHADER_USER_DATA_PS_6",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2c13,
        name: "SPI_SHADER_USER_DATA_PS_7",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2c14,
        name: "SPI_SHADER_USER_DATA_PS_8",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2c15,
        name: "SPI_SHADER_USER_DATA_PS_9",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2c16,
        name: "SPI_SHADER_USER_DATA_PS_10",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2c17,
        name: "SPI_SHADER_USER_DATA_PS_11",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2c18,
        name: "SPI_SHADER_USER_DATA_PS_12",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2c19,
        name: "SPI_SHADER_USER_DATA_PS_13",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2c1a,
        name: "SPI_SHADER_USER_DATA_PS_14",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2c1b,
        name: "SPI_SHADER_USER_DATA_PS_15",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2c46,
        name: "SPI_SHADER_PGM_RSRC3_VS",
        space: RegisterSpace::Shader,
        fields: FIELDS_R3,
    },
    RegisterInfo {
        address: 0x2c47,
        name: "SPI_SHADER_LATE_ALLOC_VS",
        space: RegisterSpace::Shader,
        fields: FIELDS_LATE_ALLOC,
    },
    RegisterInfo {
        address: 0x2c48,
        name: "SPI_SHADER_PGM_LO_VS",
        space: RegisterSpace::Shader,
        fields: FIELDS_PROGRAM_LO,
    },
    RegisterInfo {
        address: 0x2c49,
        name: "SPI_SHADER_PGM_HI_VS",
        space: RegisterSpace::Shader,
        fields: FIELDS_PROGRAM_HI,
    },
    RegisterInfo {
        address: 0x2c4a,
        name: "SPI_SHADER_PGM_RSRC1_VS",
        space: RegisterSpace::Shader,
        fields: FIELDS_R1_VS_ES,
    },
    RegisterInfo {
        address: 0x2c4b,
        name: "SPI_SHADER_PGM_RSRC2_VS",
        space: RegisterSpace::Shader,
        fields: FIELDS_R2_VS,
    },
    RegisterInfo {
        address: 0x2c4c,
        name: "SPI_SHADER_USER_DATA_VS_0",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2c4d,
        name: "SPI_SHADER_USER_DATA_VS_1",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2c4e,
        name: "SPI_SHADER_USER_DATA_VS_2",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2c4f,
        name: "SPI_SHADER_USER_DATA_VS_3",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2c50,
        name: "SPI_SHADER_USER_DATA_VS_4",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2c51,
        name: "SPI_SHADER_USER_DATA_VS_5",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2c52,
        name: "SPI_SHADER_USER_DATA_VS_6",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2c53,
        name: "SPI_SHADER_USER_DATA_VS_7",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2c54,
        name: "SPI_SHADER_USER_DATA_VS_8",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2c55,
        name: "SPI_SHADER_USER_DATA_VS_9",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2c56,
        name: "SPI_SHADER_USER_DATA_VS_10",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2c57,
        name: "SPI_SHADER_USER_DATA_VS_11",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2c58,
        name: "SPI_SHADER_USER_DATA_VS_12",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2c59,
        name: "SPI_SHADER_USER_DATA_VS_13",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2c5a,
        name: "SPI_SHADER_USER_DATA_VS_14",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2c5b,
        name: "SPI_SHADER_USER_DATA_VS_15",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2c87,
        name: "SPI_SHADER_PGM_RSRC3_GS",
        space: RegisterSpace::Shader,
        fields: FIELDS_R3,
    },
    RegisterInfo {
        address: 0x2c88,
        name: "SPI_SHADER_PGM_LO_GS",
        space: RegisterSpace::Shader,
        fields: FIELDS_PROGRAM_LO,
    },
    RegisterInfo {
        address: 0x2c89,
        name: "SPI_SHADER_PGM_HI_GS",
        space: RegisterSpace::Shader,
        fields: FIELDS_PROGRAM_HI,
    },
    RegisterInfo {
        address: 0x2c8a,
        name: "SPI_SHADER_PGM_RSRC1_GS",
        space: RegisterSpace::Shader,
        fields: FIELDS_R1_GS,
    },
    RegisterInfo {
        address: 0x2c8b,
        name: "SPI_SHADER_PGM_RSRC2_GS",
        space: RegisterSpace::Shader,
        fields: FIELDS_R2_GS,
    },
    RegisterInfo {
        address: 0x2c8c,
        name: "SPI_SHADER_USER_DATA_GS_0",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2c8d,
        name: "SPI_SHADER_USER_DATA_GS_1",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2c8e,
        name: "SPI_SHADER_USER_DATA_GS_2",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2c8f,
        name: "SPI_SHADER_USER_DATA_GS_3",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2c90,
        name: "SPI_SHADER_USER_DATA_GS_4",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2c91,
        name: "SPI_SHADER_USER_DATA_GS_5",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2c92,
        name: "SPI_SHADER_USER_DATA_GS_6",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2c93,
        name: "SPI_SHADER_USER_DATA_GS_7",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2c94,
        name: "SPI_SHADER_USER_DATA_GS_8",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2c95,
        name: "SPI_SHADER_USER_DATA_GS_9",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2c96,
        name: "SPI_SHADER_USER_DATA_GS_10",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2c97,
        name: "SPI_SHADER_USER_DATA_GS_11",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2c98,
        name: "SPI_SHADER_USER_DATA_GS_12",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2c99,
        name: "SPI_SHADER_USER_DATA_GS_13",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2c9a,
        name: "SPI_SHADER_USER_DATA_GS_14",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2c9b,
        name: "SPI_SHADER_USER_DATA_GS_15",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2cc7,
        name: "SPI_SHADER_PGM_RSRC3_ES",
        space: RegisterSpace::Shader,
        fields: FIELDS_R3,
    },
    RegisterInfo {
        address: 0x2cc8,
        name: "SPI_SHADER_PGM_LO_ES",
        space: RegisterSpace::Shader,
        fields: FIELDS_PROGRAM_LO,
    },
    RegisterInfo {
        address: 0x2cc9,
        name: "SPI_SHADER_PGM_HI_ES",
        space: RegisterSpace::Shader,
        fields: FIELDS_PROGRAM_HI,
    },
    RegisterInfo {
        address: 0x2cca,
        name: "SPI_SHADER_PGM_RSRC1_ES",
        space: RegisterSpace::Shader,
        fields: FIELDS_R1_VS_ES,
    },
    RegisterInfo {
        address: 0x2ccb,
        name: "SPI_SHADER_PGM_RSRC2_ES",
        space: RegisterSpace::Shader,
        fields: FIELDS_R2_ES,
    },
    RegisterInfo {
        address: 0x2ccc,
        name: "SPI_SHADER_USER_DATA_ES_0",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2ccd,
        name: "SPI_SHADER_USER_DATA_ES_1",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2cce,
        name: "SPI_SHADER_USER_DATA_ES_2",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2ccf,
        name: "SPI_SHADER_USER_DATA_ES_3",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2cd0,
        name: "SPI_SHADER_USER_DATA_ES_4",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2cd1,
        name: "SPI_SHADER_USER_DATA_ES_5",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2cd2,
        name: "SPI_SHADER_USER_DATA_ES_6",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2cd3,
        name: "SPI_SHADER_USER_DATA_ES_7",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2cd4,
        name: "SPI_SHADER_USER_DATA_ES_8",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2cd5,
        name: "SPI_SHADER_USER_DATA_ES_9",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2cd6,
        name: "SPI_SHADER_USER_DATA_ES_10",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2cd7,
        name: "SPI_SHADER_USER_DATA_ES_11",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2cd8,
        name: "SPI_SHADER_USER_DATA_ES_12",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2cd9,
        name: "SPI_SHADER_USER_DATA_ES_13",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2cda,
        name: "SPI_SHADER_USER_DATA_ES_14",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2cdb,
        name: "SPI_SHADER_USER_DATA_ES_15",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2d07,
        name: "SPI_SHADER_PGM_RSRC3_HS",
        space: RegisterSpace::Shader,
        fields: FIELDS_R3_HS,
    },
    RegisterInfo {
        address: 0x2d08,
        name: "SPI_SHADER_PGM_LO_HS",
        space: RegisterSpace::Shader,
        fields: FIELDS_PROGRAM_LO,
    },
    RegisterInfo {
        address: 0x2d09,
        name: "SPI_SHADER_PGM_HI_HS",
        space: RegisterSpace::Shader,
        fields: FIELDS_PROGRAM_HI,
    },
    RegisterInfo {
        address: 0x2d0a,
        name: "SPI_SHADER_PGM_RSRC1_HS",
        space: RegisterSpace::Shader,
        fields: FIELDS_R1_HS,
    },
    RegisterInfo {
        address: 0x2d0b,
        name: "SPI_SHADER_PGM_RSRC2_HS",
        space: RegisterSpace::Shader,
        fields: FIELDS_R2_HS,
    },
    RegisterInfo {
        address: 0x2d0c,
        name: "SPI_SHADER_USER_DATA_HS_0",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2d0d,
        name: "SPI_SHADER_USER_DATA_HS_1",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2d0e,
        name: "SPI_SHADER_USER_DATA_HS_2",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2d0f,
        name: "SPI_SHADER_USER_DATA_HS_3",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2d10,
        name: "SPI_SHADER_USER_DATA_HS_4",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2d11,
        name: "SPI_SHADER_USER_DATA_HS_5",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2d12,
        name: "SPI_SHADER_USER_DATA_HS_6",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2d13,
        name: "SPI_SHADER_USER_DATA_HS_7",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2d14,
        name: "SPI_SHADER_USER_DATA_HS_8",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2d15,
        name: "SPI_SHADER_USER_DATA_HS_9",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2d16,
        name: "SPI_SHADER_USER_DATA_HS_10",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2d17,
        name: "SPI_SHADER_USER_DATA_HS_11",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2d18,
        name: "SPI_SHADER_USER_DATA_HS_12",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2d19,
        name: "SPI_SHADER_USER_DATA_HS_13",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2d1a,
        name: "SPI_SHADER_USER_DATA_HS_14",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2d1b,
        name: "SPI_SHADER_USER_DATA_HS_15",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2d47,
        name: "SPI_SHADER_PGM_RSRC3_LS",
        space: RegisterSpace::Shader,
        fields: FIELDS_R3,
    },
    RegisterInfo {
        address: 0x2d48,
        name: "SPI_SHADER_PGM_LO_LS",
        space: RegisterSpace::Shader,
        fields: FIELDS_PROGRAM_LO,
    },
    RegisterInfo {
        address: 0x2d49,
        name: "SPI_SHADER_PGM_HI_LS",
        space: RegisterSpace::Shader,
        fields: FIELDS_PROGRAM_HI,
    },
    RegisterInfo {
        address: 0x2d4a,
        name: "SPI_SHADER_PGM_RSRC1_LS",
        space: RegisterSpace::Shader,
        fields: FIELDS_R1_LS,
    },
    RegisterInfo {
        address: 0x2d4b,
        name: "SPI_SHADER_PGM_RSRC2_LS",
        space: RegisterSpace::Shader,
        fields: FIELDS_R2_LS,
    },
    RegisterInfo {
        address: 0x2d4c,
        name: "SPI_SHADER_USER_DATA_LS_0",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2d4d,
        name: "SPI_SHADER_USER_DATA_LS_1",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2d4e,
        name: "SPI_SHADER_USER_DATA_LS_2",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2d4f,
        name: "SPI_SHADER_USER_DATA_LS_3",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2d50,
        name: "SPI_SHADER_USER_DATA_LS_4",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2d51,
        name: "SPI_SHADER_USER_DATA_LS_5",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2d52,
        name: "SPI_SHADER_USER_DATA_LS_6",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2d53,
        name: "SPI_SHADER_USER_DATA_LS_7",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2d54,
        name: "SPI_SHADER_USER_DATA_LS_8",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2d55,
        name: "SPI_SHADER_USER_DATA_LS_9",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2d56,
        name: "SPI_SHADER_USER_DATA_LS_10",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2d57,
        name: "SPI_SHADER_USER_DATA_LS_11",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2d58,
        name: "SPI_SHADER_USER_DATA_LS_12",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2d59,
        name: "SPI_SHADER_USER_DATA_LS_13",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2d5a,
        name: "SPI_SHADER_USER_DATA_LS_14",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2d5b,
        name: "SPI_SHADER_USER_DATA_LS_15",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2e00,
        name: "COMPUTE_DISPATCH_INITIATOR",
        space: RegisterSpace::Shader,
        fields: FIELDS_DISPATCH,
    },
    RegisterInfo {
        address: 0x2e01,
        name: "COMPUTE_DIM_X",
        space: RegisterSpace::Shader,
        fields: &[],
    },
    RegisterInfo {
        address: 0x2e02,
        name: "COMPUTE_DIM_Y",
        space: RegisterSpace::Shader,
        fields: &[],
    },
    RegisterInfo {
        address: 0x2e03,
        name: "COMPUTE_DIM_Z",
        space: RegisterSpace::Shader,
        fields: &[],
    },
    RegisterInfo {
        address: 0x2e04,
        name: "COMPUTE_START_X",
        space: RegisterSpace::Shader,
        fields: &[],
    },
    RegisterInfo {
        address: 0x2e05,
        name: "COMPUTE_START_Y",
        space: RegisterSpace::Shader,
        fields: &[],
    },
    RegisterInfo {
        address: 0x2e06,
        name: "COMPUTE_START_Z",
        space: RegisterSpace::Shader,
        fields: &[],
    },
    RegisterInfo {
        address: 0x2e07,
        name: "COMPUTE_NUM_THREAD_X",
        space: RegisterSpace::Shader,
        fields: FIELDS_THREAD,
    },
    RegisterInfo {
        address: 0x2e08,
        name: "COMPUTE_NUM_THREAD_Y",
        space: RegisterSpace::Shader,
        fields: FIELDS_THREAD,
    },
    RegisterInfo {
        address: 0x2e09,
        name: "COMPUTE_NUM_THREAD_Z",
        space: RegisterSpace::Shader,
        fields: FIELDS_THREAD,
    },
    RegisterInfo {
        address: 0x2e0c,
        name: "COMPUTE_PGM_LO",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2e0d,
        name: "COMPUTE_PGM_HI",
        space: RegisterSpace::Shader,
        fields: FIELDS_COMPUTE_HI,
    },
    RegisterInfo {
        address: 0x2e12,
        name: "COMPUTE_PGM_RSRC1",
        space: RegisterSpace::Shader,
        fields: FIELDS_R1_CS,
    },
    RegisterInfo {
        address: 0x2e13,
        name: "COMPUTE_PGM_RSRC2",
        space: RegisterSpace::Shader,
        fields: FIELDS_R2_CS,
    },
    RegisterInfo {
        address: 0x2e15,
        name: "COMPUTE_RESOURCE_LIMITS",
        space: RegisterSpace::Shader,
        fields: &[],
    },
    RegisterInfo {
        address: 0x2e16,
        name: "COMPUTE_STATIC_THREAD_MGMT_SE0",
        space: RegisterSpace::Shader,
        fields: &[],
    },
    RegisterInfo {
        address: 0x2e17,
        name: "COMPUTE_STATIC_THREAD_MGMT_SE1",
        space: RegisterSpace::Shader,
        fields: &[],
    },
    RegisterInfo {
        address: 0x2e18,
        name: "COMPUTE_TMPRING_SIZE",
        space: RegisterSpace::Shader,
        fields: &[],
    },
    RegisterInfo {
        address: 0x2e19,
        name: "COMPUTE_STATIC_THREAD_MGMT_SE2",
        space: RegisterSpace::Shader,
        fields: &[],
    },
    RegisterInfo {
        address: 0x2e1a,
        name: "COMPUTE_STATIC_THREAD_MGMT_SE3",
        space: RegisterSpace::Shader,
        fields: &[],
    },
    RegisterInfo {
        address: 0x2e1b,
        name: "COMPUTE_RESTART_X",
        space: RegisterSpace::Shader,
        fields: &[],
    },
    RegisterInfo {
        address: 0x2e1c,
        name: "COMPUTE_RESTART_Y",
        space: RegisterSpace::Shader,
        fields: &[],
    },
    RegisterInfo {
        address: 0x2e1d,
        name: "COMPUTE_RESTART_Z",
        space: RegisterSpace::Shader,
        fields: &[],
    },
    RegisterInfo {
        address: 0x2e40,
        name: "COMPUTE_USER_DATA_0",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2e41,
        name: "COMPUTE_USER_DATA_1",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2e42,
        name: "COMPUTE_USER_DATA_2",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2e43,
        name: "COMPUTE_USER_DATA_3",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2e44,
        name: "COMPUTE_USER_DATA_4",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2e45,
        name: "COMPUTE_USER_DATA_5",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2e46,
        name: "COMPUTE_USER_DATA_6",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2e47,
        name: "COMPUTE_USER_DATA_7",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2e48,
        name: "COMPUTE_USER_DATA_8",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2e49,
        name: "COMPUTE_USER_DATA_9",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2e4a,
        name: "COMPUTE_USER_DATA_10",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2e4b,
        name: "COMPUTE_USER_DATA_11",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2e4c,
        name: "COMPUTE_USER_DATA_12",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2e4d,
        name: "COMPUTE_USER_DATA_13",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2e4e,
        name: "COMPUTE_USER_DATA_14",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0x2e4f,
        name: "COMPUTE_USER_DATA_15",
        space: RegisterSpace::Shader,
        fields: FIELDS_DATA,
    },
    RegisterInfo {
        address: 0xa000,
        name: "DB_RENDER_CONTROL",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa001,
        name: "DB_COUNT_CONTROL",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa002,
        name: "DB_DEPTH_VIEW",
        space: RegisterSpace::Context,
        fields: FIELDS_DB_VIEW,
    },
    RegisterInfo {
        address: 0xa003,
        name: "DB_RENDER_OVERRIDE",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa004,
        name: "DB_RENDER_OVERRIDE2",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa005,
        name: "DB_HTILE_DATA_BASE",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa008,
        name: "DB_DEPTH_BOUNDS_MIN",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa009,
        name: "DB_DEPTH_BOUNDS_MAX",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa00a,
        name: "DB_STENCIL_CLEAR",
        space: RegisterSpace::Context,
        fields: FIELDS_STENCIL_CLEAR,
    },
    RegisterInfo {
        address: 0xa00b,
        name: "DB_DEPTH_CLEAR",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa00c,
        name: "PA_SC_SCREEN_SCISSOR_TL",
        space: RegisterSpace::Context,
        fields: FIELDS_SCREEN_TL,
    },
    RegisterInfo {
        address: 0xa00d,
        name: "PA_SC_SCREEN_SCISSOR_BR",
        space: RegisterSpace::Context,
        fields: FIELDS_SCREEN_BR,
    },
    RegisterInfo {
        address: 0xa00f,
        name: "DB_DEPTH_INFO",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa010,
        name: "DB_Z_INFO",
        space: RegisterSpace::Context,
        fields: FIELDS_Z_INFO,
    },
    RegisterInfo {
        address: 0xa011,
        name: "DB_STENCIL_INFO",
        space: RegisterSpace::Context,
        fields: FIELDS_STENCIL_INFO,
    },
    RegisterInfo {
        address: 0xa012,
        name: "DB_Z_READ_BASE",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa013,
        name: "DB_STENCIL_READ_BASE",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa014,
        name: "DB_Z_WRITE_BASE",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa015,
        name: "DB_STENCIL_WRITE_BASE",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa016,
        name: "DB_DEPTH_SIZE",
        space: RegisterSpace::Context,
        fields: FIELDS_DB_SIZE,
    },
    RegisterInfo {
        address: 0xa017,
        name: "DB_DEPTH_SLICE",
        space: RegisterSpace::Context,
        fields: FIELDS_DB_SLICE,
    },
    RegisterInfo {
        address: 0xa08e,
        name: "CB_TARGET_MASK",
        space: RegisterSpace::Context,
        fields: FIELDS_TARGET_MASK,
    },
    RegisterInfo {
        address: 0xa08f,
        name: "CB_SHADER_MASK",
        space: RegisterSpace::Context,
        fields: FIELDS_SHADER_MASK,
    },
    RegisterInfo {
        address: 0xa090,
        name: "PA_SC_GENERIC_SCISSOR_TL",
        space: RegisterSpace::Context,
        fields: FIELDS_SCISSOR_TL,
    },
    RegisterInfo {
        address: 0xa091,
        name: "PA_SC_GENERIC_SCISSOR_BR",
        space: RegisterSpace::Context,
        fields: FIELDS_SCISSOR_BR,
    },
    RegisterInfo {
        address: 0xa094,
        name: "PA_SC_VPORT_SCISSOR_0_TL",
        space: RegisterSpace::Context,
        fields: FIELDS_SCISSOR_TL,
    },
    RegisterInfo {
        address: 0xa095,
        name: "PA_SC_VPORT_SCISSOR_0_BR",
        space: RegisterSpace::Context,
        fields: FIELDS_SCISSOR_BR,
    },
    RegisterInfo {
        address: 0xa096,
        name: "PA_SC_VPORT_SCISSOR_1_TL",
        space: RegisterSpace::Context,
        fields: FIELDS_SCISSOR_TL,
    },
    RegisterInfo {
        address: 0xa097,
        name: "PA_SC_VPORT_SCISSOR_1_BR",
        space: RegisterSpace::Context,
        fields: FIELDS_SCISSOR_BR,
    },
    RegisterInfo {
        address: 0xa098,
        name: "PA_SC_VPORT_SCISSOR_2_TL",
        space: RegisterSpace::Context,
        fields: FIELDS_SCISSOR_TL,
    },
    RegisterInfo {
        address: 0xa099,
        name: "PA_SC_VPORT_SCISSOR_2_BR",
        space: RegisterSpace::Context,
        fields: FIELDS_SCISSOR_BR,
    },
    RegisterInfo {
        address: 0xa09a,
        name: "PA_SC_VPORT_SCISSOR_3_TL",
        space: RegisterSpace::Context,
        fields: FIELDS_SCISSOR_TL,
    },
    RegisterInfo {
        address: 0xa09b,
        name: "PA_SC_VPORT_SCISSOR_3_BR",
        space: RegisterSpace::Context,
        fields: FIELDS_SCISSOR_BR,
    },
    RegisterInfo {
        address: 0xa09c,
        name: "PA_SC_VPORT_SCISSOR_4_TL",
        space: RegisterSpace::Context,
        fields: FIELDS_SCISSOR_TL,
    },
    RegisterInfo {
        address: 0xa09d,
        name: "PA_SC_VPORT_SCISSOR_4_BR",
        space: RegisterSpace::Context,
        fields: FIELDS_SCISSOR_BR,
    },
    RegisterInfo {
        address: 0xa09e,
        name: "PA_SC_VPORT_SCISSOR_5_TL",
        space: RegisterSpace::Context,
        fields: FIELDS_SCISSOR_TL,
    },
    RegisterInfo {
        address: 0xa09f,
        name: "PA_SC_VPORT_SCISSOR_5_BR",
        space: RegisterSpace::Context,
        fields: FIELDS_SCISSOR_BR,
    },
    RegisterInfo {
        address: 0xa0a0,
        name: "PA_SC_VPORT_SCISSOR_6_TL",
        space: RegisterSpace::Context,
        fields: FIELDS_SCISSOR_TL,
    },
    RegisterInfo {
        address: 0xa0a1,
        name: "PA_SC_VPORT_SCISSOR_6_BR",
        space: RegisterSpace::Context,
        fields: FIELDS_SCISSOR_BR,
    },
    RegisterInfo {
        address: 0xa0a2,
        name: "PA_SC_VPORT_SCISSOR_7_TL",
        space: RegisterSpace::Context,
        fields: FIELDS_SCISSOR_TL,
    },
    RegisterInfo {
        address: 0xa0a3,
        name: "PA_SC_VPORT_SCISSOR_7_BR",
        space: RegisterSpace::Context,
        fields: FIELDS_SCISSOR_BR,
    },
    RegisterInfo {
        address: 0xa0a4,
        name: "PA_SC_VPORT_SCISSOR_8_TL",
        space: RegisterSpace::Context,
        fields: FIELDS_SCISSOR_TL,
    },
    RegisterInfo {
        address: 0xa0a5,
        name: "PA_SC_VPORT_SCISSOR_8_BR",
        space: RegisterSpace::Context,
        fields: FIELDS_SCISSOR_BR,
    },
    RegisterInfo {
        address: 0xa0a6,
        name: "PA_SC_VPORT_SCISSOR_9_TL",
        space: RegisterSpace::Context,
        fields: FIELDS_SCISSOR_TL,
    },
    RegisterInfo {
        address: 0xa0a7,
        name: "PA_SC_VPORT_SCISSOR_9_BR",
        space: RegisterSpace::Context,
        fields: FIELDS_SCISSOR_BR,
    },
    RegisterInfo {
        address: 0xa0a8,
        name: "PA_SC_VPORT_SCISSOR_10_TL",
        space: RegisterSpace::Context,
        fields: FIELDS_SCISSOR_TL,
    },
    RegisterInfo {
        address: 0xa0a9,
        name: "PA_SC_VPORT_SCISSOR_10_BR",
        space: RegisterSpace::Context,
        fields: FIELDS_SCISSOR_BR,
    },
    RegisterInfo {
        address: 0xa0aa,
        name: "PA_SC_VPORT_SCISSOR_11_TL",
        space: RegisterSpace::Context,
        fields: FIELDS_SCISSOR_TL,
    },
    RegisterInfo {
        address: 0xa0ab,
        name: "PA_SC_VPORT_SCISSOR_11_BR",
        space: RegisterSpace::Context,
        fields: FIELDS_SCISSOR_BR,
    },
    RegisterInfo {
        address: 0xa0ac,
        name: "PA_SC_VPORT_SCISSOR_12_TL",
        space: RegisterSpace::Context,
        fields: FIELDS_SCISSOR_TL,
    },
    RegisterInfo {
        address: 0xa0ad,
        name: "PA_SC_VPORT_SCISSOR_12_BR",
        space: RegisterSpace::Context,
        fields: FIELDS_SCISSOR_BR,
    },
    RegisterInfo {
        address: 0xa0ae,
        name: "PA_SC_VPORT_SCISSOR_13_TL",
        space: RegisterSpace::Context,
        fields: FIELDS_SCISSOR_TL,
    },
    RegisterInfo {
        address: 0xa0af,
        name: "PA_SC_VPORT_SCISSOR_13_BR",
        space: RegisterSpace::Context,
        fields: FIELDS_SCISSOR_BR,
    },
    RegisterInfo {
        address: 0xa0b0,
        name: "PA_SC_VPORT_SCISSOR_14_TL",
        space: RegisterSpace::Context,
        fields: FIELDS_SCISSOR_TL,
    },
    RegisterInfo {
        address: 0xa0b1,
        name: "PA_SC_VPORT_SCISSOR_14_BR",
        space: RegisterSpace::Context,
        fields: FIELDS_SCISSOR_BR,
    },
    RegisterInfo {
        address: 0xa0b2,
        name: "PA_SC_VPORT_SCISSOR_15_TL",
        space: RegisterSpace::Context,
        fields: FIELDS_SCISSOR_TL,
    },
    RegisterInfo {
        address: 0xa0b3,
        name: "PA_SC_VPORT_SCISSOR_15_BR",
        space: RegisterSpace::Context,
        fields: FIELDS_SCISSOR_BR,
    },
    RegisterInfo {
        address: 0xa0b4,
        name: "PA_SC_VPORT_ZMIN_0",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa0b5,
        name: "PA_SC_VPORT_ZMAX_0",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa0b6,
        name: "PA_SC_VPORT_ZMIN_1",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa0b7,
        name: "PA_SC_VPORT_ZMAX_1",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa0b8,
        name: "PA_SC_VPORT_ZMIN_2",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa0b9,
        name: "PA_SC_VPORT_ZMAX_2",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa0ba,
        name: "PA_SC_VPORT_ZMIN_3",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa0bb,
        name: "PA_SC_VPORT_ZMAX_3",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa0bc,
        name: "PA_SC_VPORT_ZMIN_4",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa0bd,
        name: "PA_SC_VPORT_ZMAX_4",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa0be,
        name: "PA_SC_VPORT_ZMIN_5",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa0bf,
        name: "PA_SC_VPORT_ZMAX_5",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa0c0,
        name: "PA_SC_VPORT_ZMIN_6",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa0c1,
        name: "PA_SC_VPORT_ZMAX_6",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa0c2,
        name: "PA_SC_VPORT_ZMIN_7",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa0c3,
        name: "PA_SC_VPORT_ZMAX_7",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa0c4,
        name: "PA_SC_VPORT_ZMIN_8",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa0c5,
        name: "PA_SC_VPORT_ZMAX_8",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa0c6,
        name: "PA_SC_VPORT_ZMIN_9",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa0c7,
        name: "PA_SC_VPORT_ZMAX_9",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa0c8,
        name: "PA_SC_VPORT_ZMIN_10",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa0c9,
        name: "PA_SC_VPORT_ZMAX_10",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa0ca,
        name: "PA_SC_VPORT_ZMIN_11",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa0cb,
        name: "PA_SC_VPORT_ZMAX_11",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa0cc,
        name: "PA_SC_VPORT_ZMIN_12",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa0cd,
        name: "PA_SC_VPORT_ZMAX_12",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa0ce,
        name: "PA_SC_VPORT_ZMIN_13",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa0cf,
        name: "PA_SC_VPORT_ZMAX_13",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa0d0,
        name: "PA_SC_VPORT_ZMIN_14",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa0d1,
        name: "PA_SC_VPORT_ZMAX_14",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa0d2,
        name: "PA_SC_VPORT_ZMIN_15",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa0d3,
        name: "PA_SC_VPORT_ZMAX_15",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa100,
        name: "VGT_MAX_VTX_INDX",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa101,
        name: "VGT_MIN_VTX_INDX",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa102,
        name: "VGT_INDX_OFFSET",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa103,
        name: "VGT_MULTI_PRIM_IB_RESET_INDX",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa105,
        name: "CB_BLEND_RED",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa106,
        name: "CB_BLEND_GREEN",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa107,
        name: "CB_BLEND_BLUE",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa108,
        name: "CB_BLEND_ALPHA",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa10b,
        name: "DB_STENCIL_CONTROL",
        space: RegisterSpace::Context,
        fields: FIELDS_STENCIL,
    },
    RegisterInfo {
        address: 0xa10c,
        name: "DB_STENCILREFMASK",
        space: RegisterSpace::Context,
        fields: FIELDS_STENCIL_REF,
    },
    RegisterInfo {
        address: 0xa10d,
        name: "DB_STENCILREFMASK_BF",
        space: RegisterSpace::Context,
        fields: FIELDS_STENCIL_REF_BF,
    },
    RegisterInfo {
        address: 0xa10f,
        name: "PA_CL_VPORT_XSCALE",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa110,
        name: "PA_CL_VPORT_XOFFSET",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa111,
        name: "PA_CL_VPORT_YSCALE",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa112,
        name: "PA_CL_VPORT_YOFFSET",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa113,
        name: "PA_CL_VPORT_ZSCALE",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa114,
        name: "PA_CL_VPORT_ZOFFSET",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa115,
        name: "PA_CL_VPORT_XSCALE_1",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa116,
        name: "PA_CL_VPORT_XOFFSET_1",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa117,
        name: "PA_CL_VPORT_YSCALE_1",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa118,
        name: "PA_CL_VPORT_YOFFSET_1",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa119,
        name: "PA_CL_VPORT_ZSCALE_1",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa11a,
        name: "PA_CL_VPORT_ZOFFSET_1",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa11b,
        name: "PA_CL_VPORT_XSCALE_2",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa11c,
        name: "PA_CL_VPORT_XOFFSET_2",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa11d,
        name: "PA_CL_VPORT_YSCALE_2",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa11e,
        name: "PA_CL_VPORT_YOFFSET_2",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa11f,
        name: "PA_CL_VPORT_ZSCALE_2",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa120,
        name: "PA_CL_VPORT_ZOFFSET_2",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa121,
        name: "PA_CL_VPORT_XSCALE_3",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa122,
        name: "PA_CL_VPORT_XOFFSET_3",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa123,
        name: "PA_CL_VPORT_YSCALE_3",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa124,
        name: "PA_CL_VPORT_YOFFSET_3",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa125,
        name: "PA_CL_VPORT_ZSCALE_3",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa126,
        name: "PA_CL_VPORT_ZOFFSET_3",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa127,
        name: "PA_CL_VPORT_XSCALE_4",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa128,
        name: "PA_CL_VPORT_XOFFSET_4",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa129,
        name: "PA_CL_VPORT_YSCALE_4",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa12a,
        name: "PA_CL_VPORT_YOFFSET_4",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa12b,
        name: "PA_CL_VPORT_ZSCALE_4",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa12c,
        name: "PA_CL_VPORT_ZOFFSET_4",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa12d,
        name: "PA_CL_VPORT_XSCALE_5",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa12e,
        name: "PA_CL_VPORT_XOFFSET_5",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa12f,
        name: "PA_CL_VPORT_YSCALE_5",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa130,
        name: "PA_CL_VPORT_YOFFSET_5",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa131,
        name: "PA_CL_VPORT_ZSCALE_5",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa132,
        name: "PA_CL_VPORT_ZOFFSET_5",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa133,
        name: "PA_CL_VPORT_XSCALE_6",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa134,
        name: "PA_CL_VPORT_XOFFSET_6",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa135,
        name: "PA_CL_VPORT_YSCALE_6",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa136,
        name: "PA_CL_VPORT_YOFFSET_6",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa137,
        name: "PA_CL_VPORT_ZSCALE_6",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa138,
        name: "PA_CL_VPORT_ZOFFSET_6",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa139,
        name: "PA_CL_VPORT_XSCALE_7",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa13a,
        name: "PA_CL_VPORT_XOFFSET_7",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa13b,
        name: "PA_CL_VPORT_YSCALE_7",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa13c,
        name: "PA_CL_VPORT_YOFFSET_7",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa13d,
        name: "PA_CL_VPORT_ZSCALE_7",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa13e,
        name: "PA_CL_VPORT_ZOFFSET_7",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa13f,
        name: "PA_CL_VPORT_XSCALE_8",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa140,
        name: "PA_CL_VPORT_XOFFSET_8",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa141,
        name: "PA_CL_VPORT_YSCALE_8",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa142,
        name: "PA_CL_VPORT_YOFFSET_8",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa143,
        name: "PA_CL_VPORT_ZSCALE_8",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa144,
        name: "PA_CL_VPORT_ZOFFSET_8",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa145,
        name: "PA_CL_VPORT_XSCALE_9",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa146,
        name: "PA_CL_VPORT_XOFFSET_9",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa147,
        name: "PA_CL_VPORT_YSCALE_9",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa148,
        name: "PA_CL_VPORT_YOFFSET_9",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa149,
        name: "PA_CL_VPORT_ZSCALE_9",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa14a,
        name: "PA_CL_VPORT_ZOFFSET_9",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa14b,
        name: "PA_CL_VPORT_XSCALE_10",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa14c,
        name: "PA_CL_VPORT_XOFFSET_10",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa14d,
        name: "PA_CL_VPORT_YSCALE_10",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa14e,
        name: "PA_CL_VPORT_YOFFSET_10",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa14f,
        name: "PA_CL_VPORT_ZSCALE_10",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa150,
        name: "PA_CL_VPORT_ZOFFSET_10",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa151,
        name: "PA_CL_VPORT_XSCALE_11",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa152,
        name: "PA_CL_VPORT_XOFFSET_11",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa153,
        name: "PA_CL_VPORT_YSCALE_11",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa154,
        name: "PA_CL_VPORT_YOFFSET_11",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa155,
        name: "PA_CL_VPORT_ZSCALE_11",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa156,
        name: "PA_CL_VPORT_ZOFFSET_11",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa157,
        name: "PA_CL_VPORT_XSCALE_12",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa158,
        name: "PA_CL_VPORT_XOFFSET_12",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa159,
        name: "PA_CL_VPORT_YSCALE_12",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa15a,
        name: "PA_CL_VPORT_YOFFSET_12",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa15b,
        name: "PA_CL_VPORT_ZSCALE_12",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa15c,
        name: "PA_CL_VPORT_ZOFFSET_12",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa15d,
        name: "PA_CL_VPORT_XSCALE_13",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa15e,
        name: "PA_CL_VPORT_XOFFSET_13",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa15f,
        name: "PA_CL_VPORT_YSCALE_13",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa160,
        name: "PA_CL_VPORT_YOFFSET_13",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa161,
        name: "PA_CL_VPORT_ZSCALE_13",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa162,
        name: "PA_CL_VPORT_ZOFFSET_13",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa163,
        name: "PA_CL_VPORT_XSCALE_14",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa164,
        name: "PA_CL_VPORT_XOFFSET_14",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa165,
        name: "PA_CL_VPORT_YSCALE_14",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa166,
        name: "PA_CL_VPORT_YOFFSET_14",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa167,
        name: "PA_CL_VPORT_ZSCALE_14",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa168,
        name: "PA_CL_VPORT_ZOFFSET_14",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa169,
        name: "PA_CL_VPORT_XSCALE_15",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa16a,
        name: "PA_CL_VPORT_XOFFSET_15",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa16b,
        name: "PA_CL_VPORT_YSCALE_15",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa16c,
        name: "PA_CL_VPORT_YOFFSET_15",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa16d,
        name: "PA_CL_VPORT_ZSCALE_15",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa16e,
        name: "PA_CL_VPORT_ZOFFSET_15",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa191,
        name: "SPI_PS_INPUT_CNTL_0",
        space: RegisterSpace::Context,
        fields: FIELDS_PS_INPUT_EARLY,
    },
    RegisterInfo {
        address: 0xa192,
        name: "SPI_PS_INPUT_CNTL_1",
        space: RegisterSpace::Context,
        fields: FIELDS_PS_INPUT_EARLY,
    },
    RegisterInfo {
        address: 0xa193,
        name: "SPI_PS_INPUT_CNTL_2",
        space: RegisterSpace::Context,
        fields: FIELDS_PS_INPUT_EARLY,
    },
    RegisterInfo {
        address: 0xa194,
        name: "SPI_PS_INPUT_CNTL_3",
        space: RegisterSpace::Context,
        fields: FIELDS_PS_INPUT_EARLY,
    },
    RegisterInfo {
        address: 0xa195,
        name: "SPI_PS_INPUT_CNTL_4",
        space: RegisterSpace::Context,
        fields: FIELDS_PS_INPUT_EARLY,
    },
    RegisterInfo {
        address: 0xa196,
        name: "SPI_PS_INPUT_CNTL_5",
        space: RegisterSpace::Context,
        fields: FIELDS_PS_INPUT_EARLY,
    },
    RegisterInfo {
        address: 0xa197,
        name: "SPI_PS_INPUT_CNTL_6",
        space: RegisterSpace::Context,
        fields: FIELDS_PS_INPUT_EARLY,
    },
    RegisterInfo {
        address: 0xa198,
        name: "SPI_PS_INPUT_CNTL_7",
        space: RegisterSpace::Context,
        fields: FIELDS_PS_INPUT_EARLY,
    },
    RegisterInfo {
        address: 0xa199,
        name: "SPI_PS_INPUT_CNTL_8",
        space: RegisterSpace::Context,
        fields: FIELDS_PS_INPUT_EARLY,
    },
    RegisterInfo {
        address: 0xa19a,
        name: "SPI_PS_INPUT_CNTL_9",
        space: RegisterSpace::Context,
        fields: FIELDS_PS_INPUT_EARLY,
    },
    RegisterInfo {
        address: 0xa19b,
        name: "SPI_PS_INPUT_CNTL_10",
        space: RegisterSpace::Context,
        fields: FIELDS_PS_INPUT_EARLY,
    },
    RegisterInfo {
        address: 0xa19c,
        name: "SPI_PS_INPUT_CNTL_11",
        space: RegisterSpace::Context,
        fields: FIELDS_PS_INPUT_EARLY,
    },
    RegisterInfo {
        address: 0xa19d,
        name: "SPI_PS_INPUT_CNTL_12",
        space: RegisterSpace::Context,
        fields: FIELDS_PS_INPUT_EARLY,
    },
    RegisterInfo {
        address: 0xa19e,
        name: "SPI_PS_INPUT_CNTL_13",
        space: RegisterSpace::Context,
        fields: FIELDS_PS_INPUT_EARLY,
    },
    RegisterInfo {
        address: 0xa19f,
        name: "SPI_PS_INPUT_CNTL_14",
        space: RegisterSpace::Context,
        fields: FIELDS_PS_INPUT_EARLY,
    },
    RegisterInfo {
        address: 0xa1a0,
        name: "SPI_PS_INPUT_CNTL_15",
        space: RegisterSpace::Context,
        fields: FIELDS_PS_INPUT_EARLY,
    },
    RegisterInfo {
        address: 0xa1a1,
        name: "SPI_PS_INPUT_CNTL_16",
        space: RegisterSpace::Context,
        fields: FIELDS_PS_INPUT_EARLY,
    },
    RegisterInfo {
        address: 0xa1a2,
        name: "SPI_PS_INPUT_CNTL_17",
        space: RegisterSpace::Context,
        fields: FIELDS_PS_INPUT_EARLY,
    },
    RegisterInfo {
        address: 0xa1a3,
        name: "SPI_PS_INPUT_CNTL_18",
        space: RegisterSpace::Context,
        fields: FIELDS_PS_INPUT_EARLY,
    },
    RegisterInfo {
        address: 0xa1a4,
        name: "SPI_PS_INPUT_CNTL_19",
        space: RegisterSpace::Context,
        fields: FIELDS_PS_INPUT_EARLY,
    },
    RegisterInfo {
        address: 0xa1a5,
        name: "SPI_PS_INPUT_CNTL_20",
        space: RegisterSpace::Context,
        fields: FIELDS_PS_INPUT_LATE,
    },
    RegisterInfo {
        address: 0xa1a6,
        name: "SPI_PS_INPUT_CNTL_21",
        space: RegisterSpace::Context,
        fields: FIELDS_PS_INPUT_LATE,
    },
    RegisterInfo {
        address: 0xa1a7,
        name: "SPI_PS_INPUT_CNTL_22",
        space: RegisterSpace::Context,
        fields: FIELDS_PS_INPUT_LATE,
    },
    RegisterInfo {
        address: 0xa1a8,
        name: "SPI_PS_INPUT_CNTL_23",
        space: RegisterSpace::Context,
        fields: FIELDS_PS_INPUT_LATE,
    },
    RegisterInfo {
        address: 0xa1a9,
        name: "SPI_PS_INPUT_CNTL_24",
        space: RegisterSpace::Context,
        fields: FIELDS_PS_INPUT_LATE,
    },
    RegisterInfo {
        address: 0xa1aa,
        name: "SPI_PS_INPUT_CNTL_25",
        space: RegisterSpace::Context,
        fields: FIELDS_PS_INPUT_LATE,
    },
    RegisterInfo {
        address: 0xa1ab,
        name: "SPI_PS_INPUT_CNTL_26",
        space: RegisterSpace::Context,
        fields: FIELDS_PS_INPUT_LATE,
    },
    RegisterInfo {
        address: 0xa1ac,
        name: "SPI_PS_INPUT_CNTL_27",
        space: RegisterSpace::Context,
        fields: FIELDS_PS_INPUT_LATE,
    },
    RegisterInfo {
        address: 0xa1ad,
        name: "SPI_PS_INPUT_CNTL_28",
        space: RegisterSpace::Context,
        fields: FIELDS_PS_INPUT_LATE,
    },
    RegisterInfo {
        address: 0xa1ae,
        name: "SPI_PS_INPUT_CNTL_29",
        space: RegisterSpace::Context,
        fields: FIELDS_PS_INPUT_LATE,
    },
    RegisterInfo {
        address: 0xa1af,
        name: "SPI_PS_INPUT_CNTL_30",
        space: RegisterSpace::Context,
        fields: FIELDS_PS_INPUT_LATE,
    },
    RegisterInfo {
        address: 0xa1b0,
        name: "SPI_PS_INPUT_CNTL_31",
        space: RegisterSpace::Context,
        fields: FIELDS_PS_INPUT_LATE,
    },
    RegisterInfo {
        address: 0xa1b1,
        name: "SPI_VS_OUT_CONFIG",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa1b3,
        name: "SPI_PS_INPUT_ENA",
        space: RegisterSpace::Context,
        fields: FIELDS_PS_INPUT_ENABLE,
    },
    RegisterInfo {
        address: 0xa1b4,
        name: "SPI_PS_INPUT_ADDR",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa1b5,
        name: "SPI_INTERP_CONTROL_0",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa1b6,
        name: "SPI_PS_IN_CONTROL",
        space: RegisterSpace::Context,
        fields: FIELDS_PS_CONTROL,
    },
    RegisterInfo {
        address: 0xa1b8,
        name: "SPI_BARYC_CNTL",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa1ba,
        name: "SPI_TMPRING_SIZE",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa1c3,
        name: "SPI_SHADER_POS_FORMAT",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa1c4,
        name: "SPI_SHADER_Z_FORMAT",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa1c5,
        name: "SPI_SHADER_COL_FORMAT",
        space: RegisterSpace::Context,
        fields: FIELDS_COLOR_EXPORT,
    },
    RegisterInfo {
        address: 0xa1e0,
        name: "CB_BLEND0_CONTROL",
        space: RegisterSpace::Context,
        fields: FIELDS_BLEND,
    },
    RegisterInfo {
        address: 0xa1e1,
        name: "CB_BLEND1_CONTROL",
        space: RegisterSpace::Context,
        fields: FIELDS_BLEND,
    },
    RegisterInfo {
        address: 0xa1e2,
        name: "CB_BLEND2_CONTROL",
        space: RegisterSpace::Context,
        fields: FIELDS_BLEND,
    },
    RegisterInfo {
        address: 0xa1e3,
        name: "CB_BLEND3_CONTROL",
        space: RegisterSpace::Context,
        fields: FIELDS_BLEND,
    },
    RegisterInfo {
        address: 0xa1e4,
        name: "CB_BLEND4_CONTROL",
        space: RegisterSpace::Context,
        fields: FIELDS_BLEND,
    },
    RegisterInfo {
        address: 0xa1e5,
        name: "CB_BLEND5_CONTROL",
        space: RegisterSpace::Context,
        fields: FIELDS_BLEND,
    },
    RegisterInfo {
        address: 0xa1e6,
        name: "CB_BLEND6_CONTROL",
        space: RegisterSpace::Context,
        fields: FIELDS_BLEND,
    },
    RegisterInfo {
        address: 0xa1e7,
        name: "CB_BLEND7_CONTROL",
        space: RegisterSpace::Context,
        fields: FIELDS_BLEND,
    },
    RegisterInfo {
        address: 0xa1f9,
        name: "VGT_DMA_BASE_HI",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa1fa,
        name: "VGT_DMA_BASE",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa200,
        name: "DB_DEPTH_CONTROL",
        space: RegisterSpace::Context,
        fields: FIELDS_DEPTH,
    },
    RegisterInfo {
        address: 0xa201,
        name: "DB_EQAA",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa202,
        name: "CB_COLOR_CONTROL",
        space: RegisterSpace::Context,
        fields: FIELDS_COLOR_CONTROL,
    },
    RegisterInfo {
        address: 0xa203,
        name: "DB_SHADER_CONTROL",
        space: RegisterSpace::Context,
        fields: FIELDS_DB_SHADER,
    },
    RegisterInfo {
        address: 0xa204,
        name: "PA_CL_CLIP_CNTL",
        space: RegisterSpace::Context,
        fields: FIELDS_CLIP,
    },
    RegisterInfo {
        address: 0xa205,
        name: "PA_SU_SC_MODE_CNTL",
        space: RegisterSpace::Context,
        fields: FIELDS_SU_MODE,
    },
    RegisterInfo {
        address: 0xa206,
        name: "PA_CL_VTE_CNTL",
        space: RegisterSpace::Context,
        fields: FIELDS_VTE,
    },
    RegisterInfo {
        address: 0xa207,
        name: "PA_CL_VS_OUT_CNTL",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa208,
        name: "PA_CL_NANINF_CNTL",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa284,
        name: "VGT_OUTPUT_PATH_CNTL",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa286,
        name: "VGT_HOS_MAX_TESS_LEVEL",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa287,
        name: "VGT_HOS_MIN_TESS_LEVEL",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa290,
        name: "VGT_GS_MODE",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa291,
        name: "VGT_GS_ONCHIP_CNTL",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa295,
        name: "VGT_GS_PER_ES",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa297,
        name: "VGT_GS_PER_VS",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa29b,
        name: "VGT_GS_OUT_PRIM_TYPE",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa29f,
        name: "VGT_DMA_INDEX_TYPE",
        space: RegisterSpace::Context,
        fields: FIELDS_DMA_INDEX,
    },
    RegisterInfo {
        address: 0xa2a1,
        name: "VGT_PRIMITIVEID_EN",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa2a5,
        name: "VGT_MULTI_PRIM_IB_RESET_EN",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa2a8,
        name: "VGT_INSTANCE_STEP_RATE_0",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa2a9,
        name: "VGT_INSTANCE_STEP_RATE_1",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa2aa,
        name: "IA_MULTI_VGT_PARAM",
        space: RegisterSpace::Context,
        fields: FIELDS_MULTI_VGT,
    },
    RegisterInfo {
        address: 0xa2ad,
        name: "VGT_REUSE_OFF",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa2ce,
        name: "VGT_GS_MAX_VERT_OUT",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa2d5,
        name: "VGT_SHADER_STAGES_EN",
        space: RegisterSpace::Context,
        fields: FIELDS_STAGES,
    },
    RegisterInfo {
        address: 0xa2d6,
        name: "VGT_LS_HS_CONFIG",
        space: RegisterSpace::Context,
        fields: FIELDS_LS_HS,
    },
    RegisterInfo {
        address: 0xa2d7,
        name: "VGT_GS_VERT_ITEMSIZE",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa2db,
        name: "VGT_TF_PARAM",
        space: RegisterSpace::Context,
        fields: FIELDS_TF,
    },
    RegisterInfo {
        address: 0xa318,
        name: "CB_COLOR0_BASE",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa319,
        name: "CB_COLOR0_PITCH",
        space: RegisterSpace::Context,
        fields: FIELDS_PITCH,
    },
    RegisterInfo {
        address: 0xa31a,
        name: "CB_COLOR0_SLICE",
        space: RegisterSpace::Context,
        fields: FIELDS_SLICE,
    },
    RegisterInfo {
        address: 0xa31b,
        name: "CB_COLOR0_VIEW",
        space: RegisterSpace::Context,
        fields: FIELDS_VIEW,
    },
    RegisterInfo {
        address: 0xa31c,
        name: "CB_COLOR0_INFO",
        space: RegisterSpace::Context,
        fields: FIELDS_COLOR_INFO,
    },
    RegisterInfo {
        address: 0xa31d,
        name: "CB_COLOR0_ATTRIB",
        space: RegisterSpace::Context,
        fields: FIELDS_COLOR_ATTRIB,
    },
    RegisterInfo {
        address: 0xa31f,
        name: "CB_COLOR0_CMASK",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa320,
        name: "CB_COLOR0_CMASK_SLICE",
        space: RegisterSpace::Context,
        fields: FIELDS_CMASK_SLICE,
    },
    RegisterInfo {
        address: 0xa321,
        name: "CB_COLOR0_FMASK",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa322,
        name: "CB_COLOR0_FMASK_SLICE",
        space: RegisterSpace::Context,
        fields: FIELDS_SLICE,
    },
    RegisterInfo {
        address: 0xa323,
        name: "CB_COLOR0_CLEAR_WORD0",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa324,
        name: "CB_COLOR0_CLEAR_WORD1",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa327,
        name: "CB_COLOR1_BASE",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa328,
        name: "CB_COLOR1_PITCH",
        space: RegisterSpace::Context,
        fields: FIELDS_PITCH,
    },
    RegisterInfo {
        address: 0xa329,
        name: "CB_COLOR1_SLICE",
        space: RegisterSpace::Context,
        fields: FIELDS_SLICE,
    },
    RegisterInfo {
        address: 0xa32a,
        name: "CB_COLOR1_VIEW",
        space: RegisterSpace::Context,
        fields: FIELDS_VIEW,
    },
    RegisterInfo {
        address: 0xa32b,
        name: "CB_COLOR1_INFO",
        space: RegisterSpace::Context,
        fields: FIELDS_COLOR_INFO,
    },
    RegisterInfo {
        address: 0xa32c,
        name: "CB_COLOR1_ATTRIB",
        space: RegisterSpace::Context,
        fields: FIELDS_COLOR_ATTRIB,
    },
    RegisterInfo {
        address: 0xa32e,
        name: "CB_COLOR1_CMASK",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa32f,
        name: "CB_COLOR1_CMASK_SLICE",
        space: RegisterSpace::Context,
        fields: FIELDS_CMASK_SLICE,
    },
    RegisterInfo {
        address: 0xa330,
        name: "CB_COLOR1_FMASK",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa331,
        name: "CB_COLOR1_FMASK_SLICE",
        space: RegisterSpace::Context,
        fields: FIELDS_SLICE,
    },
    RegisterInfo {
        address: 0xa332,
        name: "CB_COLOR1_CLEAR_WORD0",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa333,
        name: "CB_COLOR1_CLEAR_WORD1",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa336,
        name: "CB_COLOR2_BASE",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa337,
        name: "CB_COLOR2_PITCH",
        space: RegisterSpace::Context,
        fields: FIELDS_PITCH,
    },
    RegisterInfo {
        address: 0xa338,
        name: "CB_COLOR2_SLICE",
        space: RegisterSpace::Context,
        fields: FIELDS_SLICE,
    },
    RegisterInfo {
        address: 0xa339,
        name: "CB_COLOR2_VIEW",
        space: RegisterSpace::Context,
        fields: FIELDS_VIEW,
    },
    RegisterInfo {
        address: 0xa33a,
        name: "CB_COLOR2_INFO",
        space: RegisterSpace::Context,
        fields: FIELDS_COLOR_INFO,
    },
    RegisterInfo {
        address: 0xa33b,
        name: "CB_COLOR2_ATTRIB",
        space: RegisterSpace::Context,
        fields: FIELDS_COLOR_ATTRIB,
    },
    RegisterInfo {
        address: 0xa33d,
        name: "CB_COLOR2_CMASK",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa33e,
        name: "CB_COLOR2_CMASK_SLICE",
        space: RegisterSpace::Context,
        fields: FIELDS_CMASK_SLICE,
    },
    RegisterInfo {
        address: 0xa33f,
        name: "CB_COLOR2_FMASK",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa340,
        name: "CB_COLOR2_FMASK_SLICE",
        space: RegisterSpace::Context,
        fields: FIELDS_SLICE,
    },
    RegisterInfo {
        address: 0xa341,
        name: "CB_COLOR2_CLEAR_WORD0",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa342,
        name: "CB_COLOR2_CLEAR_WORD1",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa345,
        name: "CB_COLOR3_BASE",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa346,
        name: "CB_COLOR3_PITCH",
        space: RegisterSpace::Context,
        fields: FIELDS_PITCH,
    },
    RegisterInfo {
        address: 0xa347,
        name: "CB_COLOR3_SLICE",
        space: RegisterSpace::Context,
        fields: FIELDS_SLICE,
    },
    RegisterInfo {
        address: 0xa348,
        name: "CB_COLOR3_VIEW",
        space: RegisterSpace::Context,
        fields: FIELDS_VIEW,
    },
    RegisterInfo {
        address: 0xa349,
        name: "CB_COLOR3_INFO",
        space: RegisterSpace::Context,
        fields: FIELDS_COLOR_INFO,
    },
    RegisterInfo {
        address: 0xa34a,
        name: "CB_COLOR3_ATTRIB",
        space: RegisterSpace::Context,
        fields: FIELDS_COLOR_ATTRIB,
    },
    RegisterInfo {
        address: 0xa34c,
        name: "CB_COLOR3_CMASK",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa34d,
        name: "CB_COLOR3_CMASK_SLICE",
        space: RegisterSpace::Context,
        fields: FIELDS_CMASK_SLICE,
    },
    RegisterInfo {
        address: 0xa34e,
        name: "CB_COLOR3_FMASK",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa34f,
        name: "CB_COLOR3_FMASK_SLICE",
        space: RegisterSpace::Context,
        fields: FIELDS_SLICE,
    },
    RegisterInfo {
        address: 0xa350,
        name: "CB_COLOR3_CLEAR_WORD0",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa351,
        name: "CB_COLOR3_CLEAR_WORD1",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa354,
        name: "CB_COLOR4_BASE",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa355,
        name: "CB_COLOR4_PITCH",
        space: RegisterSpace::Context,
        fields: FIELDS_PITCH,
    },
    RegisterInfo {
        address: 0xa356,
        name: "CB_COLOR4_SLICE",
        space: RegisterSpace::Context,
        fields: FIELDS_SLICE,
    },
    RegisterInfo {
        address: 0xa357,
        name: "CB_COLOR4_VIEW",
        space: RegisterSpace::Context,
        fields: FIELDS_VIEW,
    },
    RegisterInfo {
        address: 0xa358,
        name: "CB_COLOR4_INFO",
        space: RegisterSpace::Context,
        fields: FIELDS_COLOR_INFO,
    },
    RegisterInfo {
        address: 0xa359,
        name: "CB_COLOR4_ATTRIB",
        space: RegisterSpace::Context,
        fields: FIELDS_COLOR_ATTRIB,
    },
    RegisterInfo {
        address: 0xa35b,
        name: "CB_COLOR4_CMASK",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa35c,
        name: "CB_COLOR4_CMASK_SLICE",
        space: RegisterSpace::Context,
        fields: FIELDS_CMASK_SLICE,
    },
    RegisterInfo {
        address: 0xa35d,
        name: "CB_COLOR4_FMASK",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa35e,
        name: "CB_COLOR4_FMASK_SLICE",
        space: RegisterSpace::Context,
        fields: FIELDS_SLICE,
    },
    RegisterInfo {
        address: 0xa35f,
        name: "CB_COLOR4_CLEAR_WORD0",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa360,
        name: "CB_COLOR4_CLEAR_WORD1",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa363,
        name: "CB_COLOR5_BASE",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa364,
        name: "CB_COLOR5_PITCH",
        space: RegisterSpace::Context,
        fields: FIELDS_PITCH,
    },
    RegisterInfo {
        address: 0xa365,
        name: "CB_COLOR5_SLICE",
        space: RegisterSpace::Context,
        fields: FIELDS_SLICE,
    },
    RegisterInfo {
        address: 0xa366,
        name: "CB_COLOR5_VIEW",
        space: RegisterSpace::Context,
        fields: FIELDS_VIEW,
    },
    RegisterInfo {
        address: 0xa367,
        name: "CB_COLOR5_INFO",
        space: RegisterSpace::Context,
        fields: FIELDS_COLOR_INFO,
    },
    RegisterInfo {
        address: 0xa368,
        name: "CB_COLOR5_ATTRIB",
        space: RegisterSpace::Context,
        fields: FIELDS_COLOR_ATTRIB,
    },
    RegisterInfo {
        address: 0xa36a,
        name: "CB_COLOR5_CMASK",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa36b,
        name: "CB_COLOR5_CMASK_SLICE",
        space: RegisterSpace::Context,
        fields: FIELDS_CMASK_SLICE,
    },
    RegisterInfo {
        address: 0xa36c,
        name: "CB_COLOR5_FMASK",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa36d,
        name: "CB_COLOR5_FMASK_SLICE",
        space: RegisterSpace::Context,
        fields: FIELDS_SLICE,
    },
    RegisterInfo {
        address: 0xa36e,
        name: "CB_COLOR5_CLEAR_WORD0",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa36f,
        name: "CB_COLOR5_CLEAR_WORD1",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa372,
        name: "CB_COLOR6_BASE",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa373,
        name: "CB_COLOR6_PITCH",
        space: RegisterSpace::Context,
        fields: FIELDS_PITCH,
    },
    RegisterInfo {
        address: 0xa374,
        name: "CB_COLOR6_SLICE",
        space: RegisterSpace::Context,
        fields: FIELDS_SLICE,
    },
    RegisterInfo {
        address: 0xa375,
        name: "CB_COLOR6_VIEW",
        space: RegisterSpace::Context,
        fields: FIELDS_VIEW,
    },
    RegisterInfo {
        address: 0xa376,
        name: "CB_COLOR6_INFO",
        space: RegisterSpace::Context,
        fields: FIELDS_COLOR_INFO,
    },
    RegisterInfo {
        address: 0xa377,
        name: "CB_COLOR6_ATTRIB",
        space: RegisterSpace::Context,
        fields: FIELDS_COLOR_ATTRIB,
    },
    RegisterInfo {
        address: 0xa379,
        name: "CB_COLOR6_CMASK",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa37a,
        name: "CB_COLOR6_CMASK_SLICE",
        space: RegisterSpace::Context,
        fields: FIELDS_CMASK_SLICE,
    },
    RegisterInfo {
        address: 0xa37b,
        name: "CB_COLOR6_FMASK",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa37c,
        name: "CB_COLOR6_FMASK_SLICE",
        space: RegisterSpace::Context,
        fields: FIELDS_SLICE,
    },
    RegisterInfo {
        address: 0xa37d,
        name: "CB_COLOR6_CLEAR_WORD0",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa37e,
        name: "CB_COLOR6_CLEAR_WORD1",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa381,
        name: "CB_COLOR7_BASE",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa382,
        name: "CB_COLOR7_PITCH",
        space: RegisterSpace::Context,
        fields: FIELDS_PITCH,
    },
    RegisterInfo {
        address: 0xa383,
        name: "CB_COLOR7_SLICE",
        space: RegisterSpace::Context,
        fields: FIELDS_SLICE,
    },
    RegisterInfo {
        address: 0xa384,
        name: "CB_COLOR7_VIEW",
        space: RegisterSpace::Context,
        fields: FIELDS_VIEW,
    },
    RegisterInfo {
        address: 0xa385,
        name: "CB_COLOR7_INFO",
        space: RegisterSpace::Context,
        fields: FIELDS_COLOR_INFO,
    },
    RegisterInfo {
        address: 0xa386,
        name: "CB_COLOR7_ATTRIB",
        space: RegisterSpace::Context,
        fields: FIELDS_COLOR_ATTRIB,
    },
    RegisterInfo {
        address: 0xa388,
        name: "CB_COLOR7_CMASK",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa389,
        name: "CB_COLOR7_CMASK_SLICE",
        space: RegisterSpace::Context,
        fields: FIELDS_CMASK_SLICE,
    },
    RegisterInfo {
        address: 0xa38a,
        name: "CB_COLOR7_FMASK",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa38b,
        name: "CB_COLOR7_FMASK_SLICE",
        space: RegisterSpace::Context,
        fields: FIELDS_SLICE,
    },
    RegisterInfo {
        address: 0xa38c,
        name: "CB_COLOR7_CLEAR_WORD0",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xa38d,
        name: "CB_COLOR7_CLEAR_WORD1",
        space: RegisterSpace::Context,
        fields: &[],
    },
    RegisterInfo {
        address: 0xc242,
        name: "VGT_PRIMITIVE_TYPE",
        space: RegisterSpace::Uconfig,
        fields: FIELDS_PRIMITIVE,
    },
    RegisterInfo {
        address: 0xc243,
        name: "VGT_INDEX_TYPE",
        space: RegisterSpace::Uconfig,
        fields: FIELDS_INDEX,
    },
    RegisterInfo {
        address: 0xc24c,
        name: "VGT_NUM_INDICES",
        space: RegisterSpace::Uconfig,
        fields: &[],
    },
    RegisterInfo {
        address: 0xc24d,
        name: "VGT_NUM_INSTANCES",
        space: RegisterSpace::Uconfig,
        fields: &[],
    },
    RegisterInfo {
        address: 0xc24f,
        name: "VGT_HS_OFFCHIP_PARAM",
        space: RegisterSpace::Uconfig,
        fields: &[],
    },
    RegisterInfo {
        address: 0xc250,
        name: "VGT_TF_MEMORY_BASE",
        space: RegisterSpace::Uconfig,
        fields: &[],
    },
];
/// Generated register descriptors, typed fields and checked family index helpers.
pub mod regs {
    use super::{Register, RegisterSpace, field_layouts};
    /// Typed descriptors in the `Config` register space.
    pub mod config {
        use super::{Register, RegisterSpace, field_layouts};
        /// `VGT_CACHE_INVALIDATION` descriptor; addresses and offsets are in dwords.
        pub const VGT_CACHE_INVALIDATION: Register<vgt_cache_invalidation::Layout> =
            Register::defined(RegisterSpace::Config, 0x0231);
        /// Typed field constants and layout marker for `VGT_CACHE_INVALIDATION`.
        pub mod vgt_cache_invalidation {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `VGT_GS_VERTEX_REUSE` descriptor; addresses and offsets are in dwords.
        pub const VGT_GS_VERTEX_REUSE: Register<vgt_gs_vertex_reuse::Layout> =
            Register::defined(RegisterSpace::Config, 0x0235);
        /// Typed field constants and layout marker for `VGT_GS_VERTEX_REUSE`.
        pub mod vgt_gs_vertex_reuse {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
    }
    /// Typed descriptors in the `Context` register space.
    pub mod context {
        use super::{Register, RegisterSpace, field_layouts};
        /// `DB_RENDER_CONTROL` descriptor; addresses and offsets are in dwords.
        pub const DB_RENDER_CONTROL: Register<db_render_control::Layout> =
            Register::defined(RegisterSpace::Context, 0x0000);
        /// Typed field constants and layout marker for `DB_RENDER_CONTROL`.
        pub mod db_render_control {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `DB_COUNT_CONTROL` descriptor; addresses and offsets are in dwords.
        pub const DB_COUNT_CONTROL: Register<db_count_control::Layout> =
            Register::defined(RegisterSpace::Context, 0x0001);
        /// Typed field constants and layout marker for `DB_COUNT_CONTROL`.
        pub mod db_count_control {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `DB_DEPTH_VIEW` descriptor; addresses and offsets are in dwords.
        pub const DB_DEPTH_VIEW: Register<db_depth_view::Layout> =
            Register::defined(RegisterSpace::Context, 0x0002);
        /// Typed field constants and layout marker for `DB_DEPTH_VIEW`.
        pub mod db_depth_view {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::db_view::{
                Layout, SLICE_MAX, SLICE_START, STENCIL_READ_ONLY, Z_READ_ONLY,
            };
        }
        /// `DB_RENDER_OVERRIDE` descriptor; addresses and offsets are in dwords.
        pub const DB_RENDER_OVERRIDE: Register<db_render_override::Layout> =
            Register::defined(RegisterSpace::Context, 0x0003);
        /// Typed field constants and layout marker for `DB_RENDER_OVERRIDE`.
        pub mod db_render_override {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `DB_RENDER_OVERRIDE2` descriptor; addresses and offsets are in dwords.
        pub const DB_RENDER_OVERRIDE2: Register<db_render_override2::Layout> =
            Register::defined(RegisterSpace::Context, 0x0004);
        /// Typed field constants and layout marker for `DB_RENDER_OVERRIDE2`.
        pub mod db_render_override2 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `DB_HTILE_DATA_BASE` descriptor; addresses and offsets are in dwords.
        pub const DB_HTILE_DATA_BASE: Register<db_htile_data_base::Layout> =
            Register::defined(RegisterSpace::Context, 0x0005);
        /// Typed field constants and layout marker for `DB_HTILE_DATA_BASE`.
        pub mod db_htile_data_base {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `DB_DEPTH_BOUNDS_MIN` descriptor; addresses and offsets are in dwords.
        pub const DB_DEPTH_BOUNDS_MIN: Register<db_depth_bounds_min::Layout> =
            Register::defined(RegisterSpace::Context, 0x0008);
        /// Typed field constants and layout marker for `DB_DEPTH_BOUNDS_MIN`.
        pub mod db_depth_bounds_min {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `DB_DEPTH_BOUNDS_MAX` descriptor; addresses and offsets are in dwords.
        pub const DB_DEPTH_BOUNDS_MAX: Register<db_depth_bounds_max::Layout> =
            Register::defined(RegisterSpace::Context, 0x0009);
        /// Typed field constants and layout marker for `DB_DEPTH_BOUNDS_MAX`.
        pub mod db_depth_bounds_max {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `DB_STENCIL_CLEAR` descriptor; addresses and offsets are in dwords.
        pub const DB_STENCIL_CLEAR: Register<db_stencil_clear::Layout> =
            Register::defined(RegisterSpace::Context, 0x000a);
        /// Typed field constants and layout marker for `DB_STENCIL_CLEAR`.
        pub mod db_stencil_clear {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::stencil_clear::{CLEAR, Layout};
        }
        /// `DB_DEPTH_CLEAR` descriptor; addresses and offsets are in dwords.
        pub const DB_DEPTH_CLEAR: Register<db_depth_clear::Layout> =
            Register::defined(RegisterSpace::Context, 0x000b);
        /// Typed field constants and layout marker for `DB_DEPTH_CLEAR`.
        pub mod db_depth_clear {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_SC_SCREEN_SCISSOR_TL` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_SCREEN_SCISSOR_TL: Register<pa_sc_screen_scissor_tl::Layout> =
            Register::defined(RegisterSpace::Context, 0x000c);
        /// Typed field constants and layout marker for `PA_SC_SCREEN_SCISSOR_TL`.
        pub mod pa_sc_screen_scissor_tl {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::screen_tl::{Layout, TL_X, TL_Y};
        }
        /// `PA_SC_SCREEN_SCISSOR_BR` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_SCREEN_SCISSOR_BR: Register<pa_sc_screen_scissor_br::Layout> =
            Register::defined(RegisterSpace::Context, 0x000d);
        /// Typed field constants and layout marker for `PA_SC_SCREEN_SCISSOR_BR`.
        pub mod pa_sc_screen_scissor_br {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::screen_br::{BR_X, BR_Y, Layout};
        }
        /// `DB_DEPTH_INFO` descriptor; addresses and offsets are in dwords.
        pub const DB_DEPTH_INFO: Register<db_depth_info::Layout> =
            Register::defined(RegisterSpace::Context, 0x000f);
        /// Typed field constants and layout marker for `DB_DEPTH_INFO`.
        pub mod db_depth_info {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `DB_Z_INFO` descriptor; addresses and offsets are in dwords.
        pub const DB_Z_INFO: Register<db_z_info::Layout> =
            Register::defined(RegisterSpace::Context, 0x0010);
        /// Typed field constants and layout marker for `DB_Z_INFO`.
        pub mod db_z_info {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::z_info::{
                ALLOW_EXPCLEAR, FORMAT, Layout, NUM_SAMPLES, READ_SIZE, TILE_MODE_INDEX,
                TILE_SPLIT, TILE_SURFACE_ENABLE, ZRANGE_PRECISION,
            };
        }
        /// `DB_STENCIL_INFO` descriptor; addresses and offsets are in dwords.
        pub const DB_STENCIL_INFO: Register<db_stencil_info::Layout> =
            Register::defined(RegisterSpace::Context, 0x0011);
        /// Typed field constants and layout marker for `DB_STENCIL_INFO`.
        pub mod db_stencil_info {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::stencil_info::{
                ALLOW_EXPCLEAR, FORMAT, Layout, TILE_MODE_INDEX, TILE_SPLIT, TILE_STENCIL_DISABLE,
            };
        }
        /// `DB_Z_READ_BASE` descriptor; addresses and offsets are in dwords.
        pub const DB_Z_READ_BASE: Register<db_z_read_base::Layout> =
            Register::defined(RegisterSpace::Context, 0x0012);
        /// Typed field constants and layout marker for `DB_Z_READ_BASE`.
        pub mod db_z_read_base {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `DB_STENCIL_READ_BASE` descriptor; addresses and offsets are in dwords.
        pub const DB_STENCIL_READ_BASE: Register<db_stencil_read_base::Layout> =
            Register::defined(RegisterSpace::Context, 0x0013);
        /// Typed field constants and layout marker for `DB_STENCIL_READ_BASE`.
        pub mod db_stencil_read_base {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `DB_Z_WRITE_BASE` descriptor; addresses and offsets are in dwords.
        pub const DB_Z_WRITE_BASE: Register<db_z_write_base::Layout> =
            Register::defined(RegisterSpace::Context, 0x0014);
        /// Typed field constants and layout marker for `DB_Z_WRITE_BASE`.
        pub mod db_z_write_base {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `DB_STENCIL_WRITE_BASE` descriptor; addresses and offsets are in dwords.
        pub const DB_STENCIL_WRITE_BASE: Register<db_stencil_write_base::Layout> =
            Register::defined(RegisterSpace::Context, 0x0015);
        /// Typed field constants and layout marker for `DB_STENCIL_WRITE_BASE`.
        pub mod db_stencil_write_base {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `DB_DEPTH_SIZE` descriptor; addresses and offsets are in dwords.
        pub const DB_DEPTH_SIZE: Register<db_depth_size::Layout> =
            Register::defined(RegisterSpace::Context, 0x0016);
        /// Typed field constants and layout marker for `DB_DEPTH_SIZE`.
        pub mod db_depth_size {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::db_size::{HEIGHT_TILE_MAX, Layout, PITCH_TILE_MAX};
        }
        /// `DB_DEPTH_SLICE` descriptor; addresses and offsets are in dwords.
        pub const DB_DEPTH_SLICE: Register<db_depth_slice::Layout> =
            Register::defined(RegisterSpace::Context, 0x0017);
        /// Typed field constants and layout marker for `DB_DEPTH_SLICE`.
        pub mod db_depth_slice {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::db_slice::{Layout, SLICE_TILE_MAX};
        }
        /// `CB_TARGET_MASK` descriptor; addresses and offsets are in dwords.
        pub const CB_TARGET_MASK: Register<cb_target_mask::Layout> =
            Register::defined(RegisterSpace::Context, 0x008e);
        /// Typed field constants and layout marker for `CB_TARGET_MASK`.
        pub mod cb_target_mask {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::target_mask::{
                Layout, TARGET0_ENABLE, TARGET1_ENABLE, TARGET2_ENABLE, TARGET3_ENABLE,
                TARGET4_ENABLE, TARGET5_ENABLE, TARGET6_ENABLE, TARGET7_ENABLE,
            };
        }
        /// `CB_SHADER_MASK` descriptor; addresses and offsets are in dwords.
        pub const CB_SHADER_MASK: Register<cb_shader_mask::Layout> =
            Register::defined(RegisterSpace::Context, 0x008f);
        /// Typed field constants and layout marker for `CB_SHADER_MASK`.
        pub mod cb_shader_mask {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::shader_mask::{
                Layout, OUTPUT0_ENABLE, OUTPUT1_ENABLE, OUTPUT2_ENABLE, OUTPUT3_ENABLE,
                OUTPUT4_ENABLE, OUTPUT5_ENABLE, OUTPUT6_ENABLE, OUTPUT7_ENABLE,
            };
        }
        /// `PA_SC_GENERIC_SCISSOR_TL` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_GENERIC_SCISSOR_TL: Register<pa_sc_generic_scissor_tl::Layout> =
            Register::defined(RegisterSpace::Context, 0x0090);
        /// Typed field constants and layout marker for `PA_SC_GENERIC_SCISSOR_TL`.
        pub mod pa_sc_generic_scissor_tl {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::scissor_tl::{Layout, TL_X, TL_Y, WINDOW_OFFSET_DISABLE};
        }
        /// `PA_SC_GENERIC_SCISSOR_BR` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_GENERIC_SCISSOR_BR: Register<pa_sc_generic_scissor_br::Layout> =
            Register::defined(RegisterSpace::Context, 0x0091);
        /// Typed field constants and layout marker for `PA_SC_GENERIC_SCISSOR_BR`.
        pub mod pa_sc_generic_scissor_br {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::scissor_br::{BR_X, BR_Y, Layout};
        }
        /// `PA_SC_VPORT_SCISSOR_0_TL` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_SCISSOR_0_TL: Register<pa_sc_vport_scissor_0_tl::Layout> =
            Register::defined(RegisterSpace::Context, 0x0094);
        /// Typed field constants and layout marker for `PA_SC_VPORT_SCISSOR_0_TL`.
        pub mod pa_sc_vport_scissor_0_tl {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::scissor_tl::{Layout, TL_X, TL_Y, WINDOW_OFFSET_DISABLE};
        }
        /// `PA_SC_VPORT_SCISSOR_0_BR` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_SCISSOR_0_BR: Register<pa_sc_vport_scissor_0_br::Layout> =
            Register::defined(RegisterSpace::Context, 0x0095);
        /// Typed field constants and layout marker for `PA_SC_VPORT_SCISSOR_0_BR`.
        pub mod pa_sc_vport_scissor_0_br {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::scissor_br::{BR_X, BR_Y, Layout};
        }
        /// `PA_SC_VPORT_SCISSOR_1_TL` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_SCISSOR_1_TL: Register<pa_sc_vport_scissor_1_tl::Layout> =
            Register::defined(RegisterSpace::Context, 0x0096);
        /// Typed field constants and layout marker for `PA_SC_VPORT_SCISSOR_1_TL`.
        pub mod pa_sc_vport_scissor_1_tl {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::scissor_tl::{Layout, TL_X, TL_Y, WINDOW_OFFSET_DISABLE};
        }
        /// `PA_SC_VPORT_SCISSOR_1_BR` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_SCISSOR_1_BR: Register<pa_sc_vport_scissor_1_br::Layout> =
            Register::defined(RegisterSpace::Context, 0x0097);
        /// Typed field constants and layout marker for `PA_SC_VPORT_SCISSOR_1_BR`.
        pub mod pa_sc_vport_scissor_1_br {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::scissor_br::{BR_X, BR_Y, Layout};
        }
        /// `PA_SC_VPORT_SCISSOR_2_TL` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_SCISSOR_2_TL: Register<pa_sc_vport_scissor_2_tl::Layout> =
            Register::defined(RegisterSpace::Context, 0x0098);
        /// Typed field constants and layout marker for `PA_SC_VPORT_SCISSOR_2_TL`.
        pub mod pa_sc_vport_scissor_2_tl {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::scissor_tl::{Layout, TL_X, TL_Y, WINDOW_OFFSET_DISABLE};
        }
        /// `PA_SC_VPORT_SCISSOR_2_BR` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_SCISSOR_2_BR: Register<pa_sc_vport_scissor_2_br::Layout> =
            Register::defined(RegisterSpace::Context, 0x0099);
        /// Typed field constants and layout marker for `PA_SC_VPORT_SCISSOR_2_BR`.
        pub mod pa_sc_vport_scissor_2_br {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::scissor_br::{BR_X, BR_Y, Layout};
        }
        /// `PA_SC_VPORT_SCISSOR_3_TL` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_SCISSOR_3_TL: Register<pa_sc_vport_scissor_3_tl::Layout> =
            Register::defined(RegisterSpace::Context, 0x009a);
        /// Typed field constants and layout marker for `PA_SC_VPORT_SCISSOR_3_TL`.
        pub mod pa_sc_vport_scissor_3_tl {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::scissor_tl::{Layout, TL_X, TL_Y, WINDOW_OFFSET_DISABLE};
        }
        /// `PA_SC_VPORT_SCISSOR_3_BR` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_SCISSOR_3_BR: Register<pa_sc_vport_scissor_3_br::Layout> =
            Register::defined(RegisterSpace::Context, 0x009b);
        /// Typed field constants and layout marker for `PA_SC_VPORT_SCISSOR_3_BR`.
        pub mod pa_sc_vport_scissor_3_br {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::scissor_br::{BR_X, BR_Y, Layout};
        }
        /// `PA_SC_VPORT_SCISSOR_4_TL` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_SCISSOR_4_TL: Register<pa_sc_vport_scissor_4_tl::Layout> =
            Register::defined(RegisterSpace::Context, 0x009c);
        /// Typed field constants and layout marker for `PA_SC_VPORT_SCISSOR_4_TL`.
        pub mod pa_sc_vport_scissor_4_tl {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::scissor_tl::{Layout, TL_X, TL_Y, WINDOW_OFFSET_DISABLE};
        }
        /// `PA_SC_VPORT_SCISSOR_4_BR` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_SCISSOR_4_BR: Register<pa_sc_vport_scissor_4_br::Layout> =
            Register::defined(RegisterSpace::Context, 0x009d);
        /// Typed field constants and layout marker for `PA_SC_VPORT_SCISSOR_4_BR`.
        pub mod pa_sc_vport_scissor_4_br {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::scissor_br::{BR_X, BR_Y, Layout};
        }
        /// `PA_SC_VPORT_SCISSOR_5_TL` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_SCISSOR_5_TL: Register<pa_sc_vport_scissor_5_tl::Layout> =
            Register::defined(RegisterSpace::Context, 0x009e);
        /// Typed field constants and layout marker for `PA_SC_VPORT_SCISSOR_5_TL`.
        pub mod pa_sc_vport_scissor_5_tl {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::scissor_tl::{Layout, TL_X, TL_Y, WINDOW_OFFSET_DISABLE};
        }
        /// `PA_SC_VPORT_SCISSOR_5_BR` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_SCISSOR_5_BR: Register<pa_sc_vport_scissor_5_br::Layout> =
            Register::defined(RegisterSpace::Context, 0x009f);
        /// Typed field constants and layout marker for `PA_SC_VPORT_SCISSOR_5_BR`.
        pub mod pa_sc_vport_scissor_5_br {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::scissor_br::{BR_X, BR_Y, Layout};
        }
        /// `PA_SC_VPORT_SCISSOR_6_TL` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_SCISSOR_6_TL: Register<pa_sc_vport_scissor_6_tl::Layout> =
            Register::defined(RegisterSpace::Context, 0x00a0);
        /// Typed field constants and layout marker for `PA_SC_VPORT_SCISSOR_6_TL`.
        pub mod pa_sc_vport_scissor_6_tl {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::scissor_tl::{Layout, TL_X, TL_Y, WINDOW_OFFSET_DISABLE};
        }
        /// `PA_SC_VPORT_SCISSOR_6_BR` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_SCISSOR_6_BR: Register<pa_sc_vport_scissor_6_br::Layout> =
            Register::defined(RegisterSpace::Context, 0x00a1);
        /// Typed field constants and layout marker for `PA_SC_VPORT_SCISSOR_6_BR`.
        pub mod pa_sc_vport_scissor_6_br {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::scissor_br::{BR_X, BR_Y, Layout};
        }
        /// `PA_SC_VPORT_SCISSOR_7_TL` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_SCISSOR_7_TL: Register<pa_sc_vport_scissor_7_tl::Layout> =
            Register::defined(RegisterSpace::Context, 0x00a2);
        /// Typed field constants and layout marker for `PA_SC_VPORT_SCISSOR_7_TL`.
        pub mod pa_sc_vport_scissor_7_tl {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::scissor_tl::{Layout, TL_X, TL_Y, WINDOW_OFFSET_DISABLE};
        }
        /// `PA_SC_VPORT_SCISSOR_7_BR` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_SCISSOR_7_BR: Register<pa_sc_vport_scissor_7_br::Layout> =
            Register::defined(RegisterSpace::Context, 0x00a3);
        /// Typed field constants and layout marker for `PA_SC_VPORT_SCISSOR_7_BR`.
        pub mod pa_sc_vport_scissor_7_br {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::scissor_br::{BR_X, BR_Y, Layout};
        }
        /// `PA_SC_VPORT_SCISSOR_8_TL` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_SCISSOR_8_TL: Register<pa_sc_vport_scissor_8_tl::Layout> =
            Register::defined(RegisterSpace::Context, 0x00a4);
        /// Typed field constants and layout marker for `PA_SC_VPORT_SCISSOR_8_TL`.
        pub mod pa_sc_vport_scissor_8_tl {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::scissor_tl::{Layout, TL_X, TL_Y, WINDOW_OFFSET_DISABLE};
        }
        /// `PA_SC_VPORT_SCISSOR_8_BR` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_SCISSOR_8_BR: Register<pa_sc_vport_scissor_8_br::Layout> =
            Register::defined(RegisterSpace::Context, 0x00a5);
        /// Typed field constants and layout marker for `PA_SC_VPORT_SCISSOR_8_BR`.
        pub mod pa_sc_vport_scissor_8_br {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::scissor_br::{BR_X, BR_Y, Layout};
        }
        /// `PA_SC_VPORT_SCISSOR_9_TL` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_SCISSOR_9_TL: Register<pa_sc_vport_scissor_9_tl::Layout> =
            Register::defined(RegisterSpace::Context, 0x00a6);
        /// Typed field constants and layout marker for `PA_SC_VPORT_SCISSOR_9_TL`.
        pub mod pa_sc_vport_scissor_9_tl {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::scissor_tl::{Layout, TL_X, TL_Y, WINDOW_OFFSET_DISABLE};
        }
        /// `PA_SC_VPORT_SCISSOR_9_BR` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_SCISSOR_9_BR: Register<pa_sc_vport_scissor_9_br::Layout> =
            Register::defined(RegisterSpace::Context, 0x00a7);
        /// Typed field constants and layout marker for `PA_SC_VPORT_SCISSOR_9_BR`.
        pub mod pa_sc_vport_scissor_9_br {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::scissor_br::{BR_X, BR_Y, Layout};
        }
        /// `PA_SC_VPORT_SCISSOR_10_TL` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_SCISSOR_10_TL: Register<pa_sc_vport_scissor_10_tl::Layout> =
            Register::defined(RegisterSpace::Context, 0x00a8);
        /// Typed field constants and layout marker for `PA_SC_VPORT_SCISSOR_10_TL`.
        pub mod pa_sc_vport_scissor_10_tl {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::scissor_tl::{Layout, TL_X, TL_Y, WINDOW_OFFSET_DISABLE};
        }
        /// `PA_SC_VPORT_SCISSOR_10_BR` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_SCISSOR_10_BR: Register<pa_sc_vport_scissor_10_br::Layout> =
            Register::defined(RegisterSpace::Context, 0x00a9);
        /// Typed field constants and layout marker for `PA_SC_VPORT_SCISSOR_10_BR`.
        pub mod pa_sc_vport_scissor_10_br {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::scissor_br::{BR_X, BR_Y, Layout};
        }
        /// `PA_SC_VPORT_SCISSOR_11_TL` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_SCISSOR_11_TL: Register<pa_sc_vport_scissor_11_tl::Layout> =
            Register::defined(RegisterSpace::Context, 0x00aa);
        /// Typed field constants and layout marker for `PA_SC_VPORT_SCISSOR_11_TL`.
        pub mod pa_sc_vport_scissor_11_tl {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::scissor_tl::{Layout, TL_X, TL_Y, WINDOW_OFFSET_DISABLE};
        }
        /// `PA_SC_VPORT_SCISSOR_11_BR` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_SCISSOR_11_BR: Register<pa_sc_vport_scissor_11_br::Layout> =
            Register::defined(RegisterSpace::Context, 0x00ab);
        /// Typed field constants and layout marker for `PA_SC_VPORT_SCISSOR_11_BR`.
        pub mod pa_sc_vport_scissor_11_br {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::scissor_br::{BR_X, BR_Y, Layout};
        }
        /// `PA_SC_VPORT_SCISSOR_12_TL` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_SCISSOR_12_TL: Register<pa_sc_vport_scissor_12_tl::Layout> =
            Register::defined(RegisterSpace::Context, 0x00ac);
        /// Typed field constants and layout marker for `PA_SC_VPORT_SCISSOR_12_TL`.
        pub mod pa_sc_vport_scissor_12_tl {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::scissor_tl::{Layout, TL_X, TL_Y, WINDOW_OFFSET_DISABLE};
        }
        /// `PA_SC_VPORT_SCISSOR_12_BR` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_SCISSOR_12_BR: Register<pa_sc_vport_scissor_12_br::Layout> =
            Register::defined(RegisterSpace::Context, 0x00ad);
        /// Typed field constants and layout marker for `PA_SC_VPORT_SCISSOR_12_BR`.
        pub mod pa_sc_vport_scissor_12_br {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::scissor_br::{BR_X, BR_Y, Layout};
        }
        /// `PA_SC_VPORT_SCISSOR_13_TL` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_SCISSOR_13_TL: Register<pa_sc_vport_scissor_13_tl::Layout> =
            Register::defined(RegisterSpace::Context, 0x00ae);
        /// Typed field constants and layout marker for `PA_SC_VPORT_SCISSOR_13_TL`.
        pub mod pa_sc_vport_scissor_13_tl {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::scissor_tl::{Layout, TL_X, TL_Y, WINDOW_OFFSET_DISABLE};
        }
        /// `PA_SC_VPORT_SCISSOR_13_BR` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_SCISSOR_13_BR: Register<pa_sc_vport_scissor_13_br::Layout> =
            Register::defined(RegisterSpace::Context, 0x00af);
        /// Typed field constants and layout marker for `PA_SC_VPORT_SCISSOR_13_BR`.
        pub mod pa_sc_vport_scissor_13_br {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::scissor_br::{BR_X, BR_Y, Layout};
        }
        /// `PA_SC_VPORT_SCISSOR_14_TL` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_SCISSOR_14_TL: Register<pa_sc_vport_scissor_14_tl::Layout> =
            Register::defined(RegisterSpace::Context, 0x00b0);
        /// Typed field constants and layout marker for `PA_SC_VPORT_SCISSOR_14_TL`.
        pub mod pa_sc_vport_scissor_14_tl {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::scissor_tl::{Layout, TL_X, TL_Y, WINDOW_OFFSET_DISABLE};
        }
        /// `PA_SC_VPORT_SCISSOR_14_BR` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_SCISSOR_14_BR: Register<pa_sc_vport_scissor_14_br::Layout> =
            Register::defined(RegisterSpace::Context, 0x00b1);
        /// Typed field constants and layout marker for `PA_SC_VPORT_SCISSOR_14_BR`.
        pub mod pa_sc_vport_scissor_14_br {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::scissor_br::{BR_X, BR_Y, Layout};
        }
        /// `PA_SC_VPORT_SCISSOR_15_TL` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_SCISSOR_15_TL: Register<pa_sc_vport_scissor_15_tl::Layout> =
            Register::defined(RegisterSpace::Context, 0x00b2);
        /// Typed field constants and layout marker for `PA_SC_VPORT_SCISSOR_15_TL`.
        pub mod pa_sc_vport_scissor_15_tl {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::scissor_tl::{Layout, TL_X, TL_Y, WINDOW_OFFSET_DISABLE};
        }
        /// `PA_SC_VPORT_SCISSOR_15_BR` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_SCISSOR_15_BR: Register<pa_sc_vport_scissor_15_br::Layout> =
            Register::defined(RegisterSpace::Context, 0x00b3);
        /// Typed field constants and layout marker for `PA_SC_VPORT_SCISSOR_15_BR`.
        pub mod pa_sc_vport_scissor_15_br {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::scissor_br::{BR_X, BR_Y, Layout};
        }
        /// `PA_SC_VPORT_ZMIN_0` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_ZMIN_0: Register<pa_sc_vport_zmin_0::Layout> =
            Register::defined(RegisterSpace::Context, 0x00b4);
        /// Typed field constants and layout marker for `PA_SC_VPORT_ZMIN_0`.
        pub mod pa_sc_vport_zmin_0 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_SC_VPORT_ZMAX_0` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_ZMAX_0: Register<pa_sc_vport_zmax_0::Layout> =
            Register::defined(RegisterSpace::Context, 0x00b5);
        /// Typed field constants and layout marker for `PA_SC_VPORT_ZMAX_0`.
        pub mod pa_sc_vport_zmax_0 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_SC_VPORT_ZMIN_1` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_ZMIN_1: Register<pa_sc_vport_zmin_1::Layout> =
            Register::defined(RegisterSpace::Context, 0x00b6);
        /// Typed field constants and layout marker for `PA_SC_VPORT_ZMIN_1`.
        pub mod pa_sc_vport_zmin_1 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_SC_VPORT_ZMAX_1` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_ZMAX_1: Register<pa_sc_vport_zmax_1::Layout> =
            Register::defined(RegisterSpace::Context, 0x00b7);
        /// Typed field constants and layout marker for `PA_SC_VPORT_ZMAX_1`.
        pub mod pa_sc_vport_zmax_1 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_SC_VPORT_ZMIN_2` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_ZMIN_2: Register<pa_sc_vport_zmin_2::Layout> =
            Register::defined(RegisterSpace::Context, 0x00b8);
        /// Typed field constants and layout marker for `PA_SC_VPORT_ZMIN_2`.
        pub mod pa_sc_vport_zmin_2 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_SC_VPORT_ZMAX_2` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_ZMAX_2: Register<pa_sc_vport_zmax_2::Layout> =
            Register::defined(RegisterSpace::Context, 0x00b9);
        /// Typed field constants and layout marker for `PA_SC_VPORT_ZMAX_2`.
        pub mod pa_sc_vport_zmax_2 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_SC_VPORT_ZMIN_3` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_ZMIN_3: Register<pa_sc_vport_zmin_3::Layout> =
            Register::defined(RegisterSpace::Context, 0x00ba);
        /// Typed field constants and layout marker for `PA_SC_VPORT_ZMIN_3`.
        pub mod pa_sc_vport_zmin_3 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_SC_VPORT_ZMAX_3` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_ZMAX_3: Register<pa_sc_vport_zmax_3::Layout> =
            Register::defined(RegisterSpace::Context, 0x00bb);
        /// Typed field constants and layout marker for `PA_SC_VPORT_ZMAX_3`.
        pub mod pa_sc_vport_zmax_3 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_SC_VPORT_ZMIN_4` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_ZMIN_4: Register<pa_sc_vport_zmin_4::Layout> =
            Register::defined(RegisterSpace::Context, 0x00bc);
        /// Typed field constants and layout marker for `PA_SC_VPORT_ZMIN_4`.
        pub mod pa_sc_vport_zmin_4 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_SC_VPORT_ZMAX_4` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_ZMAX_4: Register<pa_sc_vport_zmax_4::Layout> =
            Register::defined(RegisterSpace::Context, 0x00bd);
        /// Typed field constants and layout marker for `PA_SC_VPORT_ZMAX_4`.
        pub mod pa_sc_vport_zmax_4 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_SC_VPORT_ZMIN_5` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_ZMIN_5: Register<pa_sc_vport_zmin_5::Layout> =
            Register::defined(RegisterSpace::Context, 0x00be);
        /// Typed field constants and layout marker for `PA_SC_VPORT_ZMIN_5`.
        pub mod pa_sc_vport_zmin_5 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_SC_VPORT_ZMAX_5` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_ZMAX_5: Register<pa_sc_vport_zmax_5::Layout> =
            Register::defined(RegisterSpace::Context, 0x00bf);
        /// Typed field constants and layout marker for `PA_SC_VPORT_ZMAX_5`.
        pub mod pa_sc_vport_zmax_5 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_SC_VPORT_ZMIN_6` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_ZMIN_6: Register<pa_sc_vport_zmin_6::Layout> =
            Register::defined(RegisterSpace::Context, 0x00c0);
        /// Typed field constants and layout marker for `PA_SC_VPORT_ZMIN_6`.
        pub mod pa_sc_vport_zmin_6 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_SC_VPORT_ZMAX_6` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_ZMAX_6: Register<pa_sc_vport_zmax_6::Layout> =
            Register::defined(RegisterSpace::Context, 0x00c1);
        /// Typed field constants and layout marker for `PA_SC_VPORT_ZMAX_6`.
        pub mod pa_sc_vport_zmax_6 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_SC_VPORT_ZMIN_7` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_ZMIN_7: Register<pa_sc_vport_zmin_7::Layout> =
            Register::defined(RegisterSpace::Context, 0x00c2);
        /// Typed field constants and layout marker for `PA_SC_VPORT_ZMIN_7`.
        pub mod pa_sc_vport_zmin_7 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_SC_VPORT_ZMAX_7` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_ZMAX_7: Register<pa_sc_vport_zmax_7::Layout> =
            Register::defined(RegisterSpace::Context, 0x00c3);
        /// Typed field constants and layout marker for `PA_SC_VPORT_ZMAX_7`.
        pub mod pa_sc_vport_zmax_7 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_SC_VPORT_ZMIN_8` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_ZMIN_8: Register<pa_sc_vport_zmin_8::Layout> =
            Register::defined(RegisterSpace::Context, 0x00c4);
        /// Typed field constants and layout marker for `PA_SC_VPORT_ZMIN_8`.
        pub mod pa_sc_vport_zmin_8 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_SC_VPORT_ZMAX_8` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_ZMAX_8: Register<pa_sc_vport_zmax_8::Layout> =
            Register::defined(RegisterSpace::Context, 0x00c5);
        /// Typed field constants and layout marker for `PA_SC_VPORT_ZMAX_8`.
        pub mod pa_sc_vport_zmax_8 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_SC_VPORT_ZMIN_9` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_ZMIN_9: Register<pa_sc_vport_zmin_9::Layout> =
            Register::defined(RegisterSpace::Context, 0x00c6);
        /// Typed field constants and layout marker for `PA_SC_VPORT_ZMIN_9`.
        pub mod pa_sc_vport_zmin_9 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_SC_VPORT_ZMAX_9` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_ZMAX_9: Register<pa_sc_vport_zmax_9::Layout> =
            Register::defined(RegisterSpace::Context, 0x00c7);
        /// Typed field constants and layout marker for `PA_SC_VPORT_ZMAX_9`.
        pub mod pa_sc_vport_zmax_9 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_SC_VPORT_ZMIN_10` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_ZMIN_10: Register<pa_sc_vport_zmin_10::Layout> =
            Register::defined(RegisterSpace::Context, 0x00c8);
        /// Typed field constants and layout marker for `PA_SC_VPORT_ZMIN_10`.
        pub mod pa_sc_vport_zmin_10 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_SC_VPORT_ZMAX_10` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_ZMAX_10: Register<pa_sc_vport_zmax_10::Layout> =
            Register::defined(RegisterSpace::Context, 0x00c9);
        /// Typed field constants and layout marker for `PA_SC_VPORT_ZMAX_10`.
        pub mod pa_sc_vport_zmax_10 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_SC_VPORT_ZMIN_11` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_ZMIN_11: Register<pa_sc_vport_zmin_11::Layout> =
            Register::defined(RegisterSpace::Context, 0x00ca);
        /// Typed field constants and layout marker for `PA_SC_VPORT_ZMIN_11`.
        pub mod pa_sc_vport_zmin_11 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_SC_VPORT_ZMAX_11` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_ZMAX_11: Register<pa_sc_vport_zmax_11::Layout> =
            Register::defined(RegisterSpace::Context, 0x00cb);
        /// Typed field constants and layout marker for `PA_SC_VPORT_ZMAX_11`.
        pub mod pa_sc_vport_zmax_11 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_SC_VPORT_ZMIN_12` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_ZMIN_12: Register<pa_sc_vport_zmin_12::Layout> =
            Register::defined(RegisterSpace::Context, 0x00cc);
        /// Typed field constants and layout marker for `PA_SC_VPORT_ZMIN_12`.
        pub mod pa_sc_vport_zmin_12 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_SC_VPORT_ZMAX_12` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_ZMAX_12: Register<pa_sc_vport_zmax_12::Layout> =
            Register::defined(RegisterSpace::Context, 0x00cd);
        /// Typed field constants and layout marker for `PA_SC_VPORT_ZMAX_12`.
        pub mod pa_sc_vport_zmax_12 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_SC_VPORT_ZMIN_13` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_ZMIN_13: Register<pa_sc_vport_zmin_13::Layout> =
            Register::defined(RegisterSpace::Context, 0x00ce);
        /// Typed field constants and layout marker for `PA_SC_VPORT_ZMIN_13`.
        pub mod pa_sc_vport_zmin_13 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_SC_VPORT_ZMAX_13` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_ZMAX_13: Register<pa_sc_vport_zmax_13::Layout> =
            Register::defined(RegisterSpace::Context, 0x00cf);
        /// Typed field constants and layout marker for `PA_SC_VPORT_ZMAX_13`.
        pub mod pa_sc_vport_zmax_13 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_SC_VPORT_ZMIN_14` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_ZMIN_14: Register<pa_sc_vport_zmin_14::Layout> =
            Register::defined(RegisterSpace::Context, 0x00d0);
        /// Typed field constants and layout marker for `PA_SC_VPORT_ZMIN_14`.
        pub mod pa_sc_vport_zmin_14 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_SC_VPORT_ZMAX_14` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_ZMAX_14: Register<pa_sc_vport_zmax_14::Layout> =
            Register::defined(RegisterSpace::Context, 0x00d1);
        /// Typed field constants and layout marker for `PA_SC_VPORT_ZMAX_14`.
        pub mod pa_sc_vport_zmax_14 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_SC_VPORT_ZMIN_15` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_ZMIN_15: Register<pa_sc_vport_zmin_15::Layout> =
            Register::defined(RegisterSpace::Context, 0x00d2);
        /// Typed field constants and layout marker for `PA_SC_VPORT_ZMIN_15`.
        pub mod pa_sc_vport_zmin_15 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_SC_VPORT_ZMAX_15` descriptor; addresses and offsets are in dwords.
        pub const PA_SC_VPORT_ZMAX_15: Register<pa_sc_vport_zmax_15::Layout> =
            Register::defined(RegisterSpace::Context, 0x00d3);
        /// Typed field constants and layout marker for `PA_SC_VPORT_ZMAX_15`.
        pub mod pa_sc_vport_zmax_15 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `VGT_MAX_VTX_INDX` descriptor; addresses and offsets are in dwords.
        pub const VGT_MAX_VTX_INDX: Register<vgt_max_vtx_indx::Layout> =
            Register::defined(RegisterSpace::Context, 0x0100);
        /// Typed field constants and layout marker for `VGT_MAX_VTX_INDX`.
        pub mod vgt_max_vtx_indx {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `VGT_MIN_VTX_INDX` descriptor; addresses and offsets are in dwords.
        pub const VGT_MIN_VTX_INDX: Register<vgt_min_vtx_indx::Layout> =
            Register::defined(RegisterSpace::Context, 0x0101);
        /// Typed field constants and layout marker for `VGT_MIN_VTX_INDX`.
        pub mod vgt_min_vtx_indx {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `VGT_INDX_OFFSET` descriptor; addresses and offsets are in dwords.
        pub const VGT_INDX_OFFSET: Register<vgt_indx_offset::Layout> =
            Register::defined(RegisterSpace::Context, 0x0102);
        /// Typed field constants and layout marker for `VGT_INDX_OFFSET`.
        pub mod vgt_indx_offset {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `VGT_MULTI_PRIM_IB_RESET_INDX` descriptor; addresses and offsets are in dwords.
        pub const VGT_MULTI_PRIM_IB_RESET_INDX: Register<vgt_multi_prim_ib_reset_indx::Layout> =
            Register::defined(RegisterSpace::Context, 0x0103);
        /// Typed field constants and layout marker for `VGT_MULTI_PRIM_IB_RESET_INDX`.
        pub mod vgt_multi_prim_ib_reset_indx {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `CB_BLEND_RED` descriptor; addresses and offsets are in dwords.
        pub const CB_BLEND_RED: Register<cb_blend_red::Layout> =
            Register::defined(RegisterSpace::Context, 0x0105);
        /// Typed field constants and layout marker for `CB_BLEND_RED`.
        pub mod cb_blend_red {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `CB_BLEND_GREEN` descriptor; addresses and offsets are in dwords.
        pub const CB_BLEND_GREEN: Register<cb_blend_green::Layout> =
            Register::defined(RegisterSpace::Context, 0x0106);
        /// Typed field constants and layout marker for `CB_BLEND_GREEN`.
        pub mod cb_blend_green {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `CB_BLEND_BLUE` descriptor; addresses and offsets are in dwords.
        pub const CB_BLEND_BLUE: Register<cb_blend_blue::Layout> =
            Register::defined(RegisterSpace::Context, 0x0107);
        /// Typed field constants and layout marker for `CB_BLEND_BLUE`.
        pub mod cb_blend_blue {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `CB_BLEND_ALPHA` descriptor; addresses and offsets are in dwords.
        pub const CB_BLEND_ALPHA: Register<cb_blend_alpha::Layout> =
            Register::defined(RegisterSpace::Context, 0x0108);
        /// Typed field constants and layout marker for `CB_BLEND_ALPHA`.
        pub mod cb_blend_alpha {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `DB_STENCIL_CONTROL` descriptor; addresses and offsets are in dwords.
        pub const DB_STENCIL_CONTROL: Register<db_stencil_control::Layout> =
            Register::defined(RegisterSpace::Context, 0x010b);
        /// Typed field constants and layout marker for `DB_STENCIL_CONTROL`.
        pub mod db_stencil_control {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::stencil::{
                Layout, STENCILFAIL, STENCILFAIL_BF, STENCILZFAIL, STENCILZFAIL_BF, STENCILZPASS,
                STENCILZPASS_BF,
            };
        }
        /// `DB_STENCILREFMASK` descriptor; addresses and offsets are in dwords.
        pub const DB_STENCILREFMASK: Register<db_stencilrefmask::Layout> =
            Register::defined(RegisterSpace::Context, 0x010c);
        /// Typed field constants and layout marker for `DB_STENCILREFMASK`.
        pub mod db_stencilrefmask {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::stencil_ref::{
                Layout, STENCILMASK, STENCILOPVAL, STENCILTESTVAL, STENCILWRITEMASK,
            };
        }
        /// `DB_STENCILREFMASK_BF` descriptor; addresses and offsets are in dwords.
        pub const DB_STENCILREFMASK_BF: Register<db_stencilrefmask_bf::Layout> =
            Register::defined(RegisterSpace::Context, 0x010d);
        /// Typed field constants and layout marker for `DB_STENCILREFMASK_BF`.
        pub mod db_stencilrefmask_bf {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::stencil_ref_bf::{
                Layout, STENCILMASK_BF, STENCILOPVAL_BF, STENCILTESTVAL_BF, STENCILWRITEMASK_BF,
            };
        }
        /// `PA_CL_VPORT_XSCALE` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_XSCALE: Register<pa_cl_vport_xscale::Layout> =
            Register::defined(RegisterSpace::Context, 0x010f);
        /// Typed field constants and layout marker for `PA_CL_VPORT_XSCALE`.
        pub mod pa_cl_vport_xscale {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_XOFFSET` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_XOFFSET: Register<pa_cl_vport_xoffset::Layout> =
            Register::defined(RegisterSpace::Context, 0x0110);
        /// Typed field constants and layout marker for `PA_CL_VPORT_XOFFSET`.
        pub mod pa_cl_vport_xoffset {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_YSCALE` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_YSCALE: Register<pa_cl_vport_yscale::Layout> =
            Register::defined(RegisterSpace::Context, 0x0111);
        /// Typed field constants and layout marker for `PA_CL_VPORT_YSCALE`.
        pub mod pa_cl_vport_yscale {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_YOFFSET` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_YOFFSET: Register<pa_cl_vport_yoffset::Layout> =
            Register::defined(RegisterSpace::Context, 0x0112);
        /// Typed field constants and layout marker for `PA_CL_VPORT_YOFFSET`.
        pub mod pa_cl_vport_yoffset {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_ZSCALE` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_ZSCALE: Register<pa_cl_vport_zscale::Layout> =
            Register::defined(RegisterSpace::Context, 0x0113);
        /// Typed field constants and layout marker for `PA_CL_VPORT_ZSCALE`.
        pub mod pa_cl_vport_zscale {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_ZOFFSET` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_ZOFFSET: Register<pa_cl_vport_zoffset::Layout> =
            Register::defined(RegisterSpace::Context, 0x0114);
        /// Typed field constants and layout marker for `PA_CL_VPORT_ZOFFSET`.
        pub mod pa_cl_vport_zoffset {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_XSCALE_1` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_XSCALE_1: Register<pa_cl_vport_xscale_1::Layout> =
            Register::defined(RegisterSpace::Context, 0x0115);
        /// Typed field constants and layout marker for `PA_CL_VPORT_XSCALE_1`.
        pub mod pa_cl_vport_xscale_1 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_XOFFSET_1` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_XOFFSET_1: Register<pa_cl_vport_xoffset_1::Layout> =
            Register::defined(RegisterSpace::Context, 0x0116);
        /// Typed field constants and layout marker for `PA_CL_VPORT_XOFFSET_1`.
        pub mod pa_cl_vport_xoffset_1 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_YSCALE_1` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_YSCALE_1: Register<pa_cl_vport_yscale_1::Layout> =
            Register::defined(RegisterSpace::Context, 0x0117);
        /// Typed field constants and layout marker for `PA_CL_VPORT_YSCALE_1`.
        pub mod pa_cl_vport_yscale_1 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_YOFFSET_1` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_YOFFSET_1: Register<pa_cl_vport_yoffset_1::Layout> =
            Register::defined(RegisterSpace::Context, 0x0118);
        /// Typed field constants and layout marker for `PA_CL_VPORT_YOFFSET_1`.
        pub mod pa_cl_vport_yoffset_1 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_ZSCALE_1` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_ZSCALE_1: Register<pa_cl_vport_zscale_1::Layout> =
            Register::defined(RegisterSpace::Context, 0x0119);
        /// Typed field constants and layout marker for `PA_CL_VPORT_ZSCALE_1`.
        pub mod pa_cl_vport_zscale_1 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_ZOFFSET_1` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_ZOFFSET_1: Register<pa_cl_vport_zoffset_1::Layout> =
            Register::defined(RegisterSpace::Context, 0x011a);
        /// Typed field constants and layout marker for `PA_CL_VPORT_ZOFFSET_1`.
        pub mod pa_cl_vport_zoffset_1 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_XSCALE_2` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_XSCALE_2: Register<pa_cl_vport_xscale_2::Layout> =
            Register::defined(RegisterSpace::Context, 0x011b);
        /// Typed field constants and layout marker for `PA_CL_VPORT_XSCALE_2`.
        pub mod pa_cl_vport_xscale_2 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_XOFFSET_2` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_XOFFSET_2: Register<pa_cl_vport_xoffset_2::Layout> =
            Register::defined(RegisterSpace::Context, 0x011c);
        /// Typed field constants and layout marker for `PA_CL_VPORT_XOFFSET_2`.
        pub mod pa_cl_vport_xoffset_2 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_YSCALE_2` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_YSCALE_2: Register<pa_cl_vport_yscale_2::Layout> =
            Register::defined(RegisterSpace::Context, 0x011d);
        /// Typed field constants and layout marker for `PA_CL_VPORT_YSCALE_2`.
        pub mod pa_cl_vport_yscale_2 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_YOFFSET_2` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_YOFFSET_2: Register<pa_cl_vport_yoffset_2::Layout> =
            Register::defined(RegisterSpace::Context, 0x011e);
        /// Typed field constants and layout marker for `PA_CL_VPORT_YOFFSET_2`.
        pub mod pa_cl_vport_yoffset_2 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_ZSCALE_2` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_ZSCALE_2: Register<pa_cl_vport_zscale_2::Layout> =
            Register::defined(RegisterSpace::Context, 0x011f);
        /// Typed field constants and layout marker for `PA_CL_VPORT_ZSCALE_2`.
        pub mod pa_cl_vport_zscale_2 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_ZOFFSET_2` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_ZOFFSET_2: Register<pa_cl_vport_zoffset_2::Layout> =
            Register::defined(RegisterSpace::Context, 0x0120);
        /// Typed field constants and layout marker for `PA_CL_VPORT_ZOFFSET_2`.
        pub mod pa_cl_vport_zoffset_2 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_XSCALE_3` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_XSCALE_3: Register<pa_cl_vport_xscale_3::Layout> =
            Register::defined(RegisterSpace::Context, 0x0121);
        /// Typed field constants and layout marker for `PA_CL_VPORT_XSCALE_3`.
        pub mod pa_cl_vport_xscale_3 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_XOFFSET_3` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_XOFFSET_3: Register<pa_cl_vport_xoffset_3::Layout> =
            Register::defined(RegisterSpace::Context, 0x0122);
        /// Typed field constants and layout marker for `PA_CL_VPORT_XOFFSET_3`.
        pub mod pa_cl_vport_xoffset_3 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_YSCALE_3` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_YSCALE_3: Register<pa_cl_vport_yscale_3::Layout> =
            Register::defined(RegisterSpace::Context, 0x0123);
        /// Typed field constants and layout marker for `PA_CL_VPORT_YSCALE_3`.
        pub mod pa_cl_vport_yscale_3 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_YOFFSET_3` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_YOFFSET_3: Register<pa_cl_vport_yoffset_3::Layout> =
            Register::defined(RegisterSpace::Context, 0x0124);
        /// Typed field constants and layout marker for `PA_CL_VPORT_YOFFSET_3`.
        pub mod pa_cl_vport_yoffset_3 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_ZSCALE_3` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_ZSCALE_3: Register<pa_cl_vport_zscale_3::Layout> =
            Register::defined(RegisterSpace::Context, 0x0125);
        /// Typed field constants and layout marker for `PA_CL_VPORT_ZSCALE_3`.
        pub mod pa_cl_vport_zscale_3 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_ZOFFSET_3` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_ZOFFSET_3: Register<pa_cl_vport_zoffset_3::Layout> =
            Register::defined(RegisterSpace::Context, 0x0126);
        /// Typed field constants and layout marker for `PA_CL_VPORT_ZOFFSET_3`.
        pub mod pa_cl_vport_zoffset_3 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_XSCALE_4` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_XSCALE_4: Register<pa_cl_vport_xscale_4::Layout> =
            Register::defined(RegisterSpace::Context, 0x0127);
        /// Typed field constants and layout marker for `PA_CL_VPORT_XSCALE_4`.
        pub mod pa_cl_vport_xscale_4 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_XOFFSET_4` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_XOFFSET_4: Register<pa_cl_vport_xoffset_4::Layout> =
            Register::defined(RegisterSpace::Context, 0x0128);
        /// Typed field constants and layout marker for `PA_CL_VPORT_XOFFSET_4`.
        pub mod pa_cl_vport_xoffset_4 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_YSCALE_4` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_YSCALE_4: Register<pa_cl_vport_yscale_4::Layout> =
            Register::defined(RegisterSpace::Context, 0x0129);
        /// Typed field constants and layout marker for `PA_CL_VPORT_YSCALE_4`.
        pub mod pa_cl_vport_yscale_4 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_YOFFSET_4` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_YOFFSET_4: Register<pa_cl_vport_yoffset_4::Layout> =
            Register::defined(RegisterSpace::Context, 0x012a);
        /// Typed field constants and layout marker for `PA_CL_VPORT_YOFFSET_4`.
        pub mod pa_cl_vport_yoffset_4 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_ZSCALE_4` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_ZSCALE_4: Register<pa_cl_vport_zscale_4::Layout> =
            Register::defined(RegisterSpace::Context, 0x012b);
        /// Typed field constants and layout marker for `PA_CL_VPORT_ZSCALE_4`.
        pub mod pa_cl_vport_zscale_4 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_ZOFFSET_4` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_ZOFFSET_4: Register<pa_cl_vport_zoffset_4::Layout> =
            Register::defined(RegisterSpace::Context, 0x012c);
        /// Typed field constants and layout marker for `PA_CL_VPORT_ZOFFSET_4`.
        pub mod pa_cl_vport_zoffset_4 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_XSCALE_5` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_XSCALE_5: Register<pa_cl_vport_xscale_5::Layout> =
            Register::defined(RegisterSpace::Context, 0x012d);
        /// Typed field constants and layout marker for `PA_CL_VPORT_XSCALE_5`.
        pub mod pa_cl_vport_xscale_5 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_XOFFSET_5` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_XOFFSET_5: Register<pa_cl_vport_xoffset_5::Layout> =
            Register::defined(RegisterSpace::Context, 0x012e);
        /// Typed field constants and layout marker for `PA_CL_VPORT_XOFFSET_5`.
        pub mod pa_cl_vport_xoffset_5 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_YSCALE_5` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_YSCALE_5: Register<pa_cl_vport_yscale_5::Layout> =
            Register::defined(RegisterSpace::Context, 0x012f);
        /// Typed field constants and layout marker for `PA_CL_VPORT_YSCALE_5`.
        pub mod pa_cl_vport_yscale_5 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_YOFFSET_5` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_YOFFSET_5: Register<pa_cl_vport_yoffset_5::Layout> =
            Register::defined(RegisterSpace::Context, 0x0130);
        /// Typed field constants and layout marker for `PA_CL_VPORT_YOFFSET_5`.
        pub mod pa_cl_vport_yoffset_5 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_ZSCALE_5` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_ZSCALE_5: Register<pa_cl_vport_zscale_5::Layout> =
            Register::defined(RegisterSpace::Context, 0x0131);
        /// Typed field constants and layout marker for `PA_CL_VPORT_ZSCALE_5`.
        pub mod pa_cl_vport_zscale_5 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_ZOFFSET_5` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_ZOFFSET_5: Register<pa_cl_vport_zoffset_5::Layout> =
            Register::defined(RegisterSpace::Context, 0x0132);
        /// Typed field constants and layout marker for `PA_CL_VPORT_ZOFFSET_5`.
        pub mod pa_cl_vport_zoffset_5 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_XSCALE_6` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_XSCALE_6: Register<pa_cl_vport_xscale_6::Layout> =
            Register::defined(RegisterSpace::Context, 0x0133);
        /// Typed field constants and layout marker for `PA_CL_VPORT_XSCALE_6`.
        pub mod pa_cl_vport_xscale_6 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_XOFFSET_6` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_XOFFSET_6: Register<pa_cl_vport_xoffset_6::Layout> =
            Register::defined(RegisterSpace::Context, 0x0134);
        /// Typed field constants and layout marker for `PA_CL_VPORT_XOFFSET_6`.
        pub mod pa_cl_vport_xoffset_6 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_YSCALE_6` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_YSCALE_6: Register<pa_cl_vport_yscale_6::Layout> =
            Register::defined(RegisterSpace::Context, 0x0135);
        /// Typed field constants and layout marker for `PA_CL_VPORT_YSCALE_6`.
        pub mod pa_cl_vport_yscale_6 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_YOFFSET_6` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_YOFFSET_6: Register<pa_cl_vport_yoffset_6::Layout> =
            Register::defined(RegisterSpace::Context, 0x0136);
        /// Typed field constants and layout marker for `PA_CL_VPORT_YOFFSET_6`.
        pub mod pa_cl_vport_yoffset_6 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_ZSCALE_6` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_ZSCALE_6: Register<pa_cl_vport_zscale_6::Layout> =
            Register::defined(RegisterSpace::Context, 0x0137);
        /// Typed field constants and layout marker for `PA_CL_VPORT_ZSCALE_6`.
        pub mod pa_cl_vport_zscale_6 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_ZOFFSET_6` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_ZOFFSET_6: Register<pa_cl_vport_zoffset_6::Layout> =
            Register::defined(RegisterSpace::Context, 0x0138);
        /// Typed field constants and layout marker for `PA_CL_VPORT_ZOFFSET_6`.
        pub mod pa_cl_vport_zoffset_6 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_XSCALE_7` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_XSCALE_7: Register<pa_cl_vport_xscale_7::Layout> =
            Register::defined(RegisterSpace::Context, 0x0139);
        /// Typed field constants and layout marker for `PA_CL_VPORT_XSCALE_7`.
        pub mod pa_cl_vport_xscale_7 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_XOFFSET_7` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_XOFFSET_7: Register<pa_cl_vport_xoffset_7::Layout> =
            Register::defined(RegisterSpace::Context, 0x013a);
        /// Typed field constants and layout marker for `PA_CL_VPORT_XOFFSET_7`.
        pub mod pa_cl_vport_xoffset_7 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_YSCALE_7` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_YSCALE_7: Register<pa_cl_vport_yscale_7::Layout> =
            Register::defined(RegisterSpace::Context, 0x013b);
        /// Typed field constants and layout marker for `PA_CL_VPORT_YSCALE_7`.
        pub mod pa_cl_vport_yscale_7 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_YOFFSET_7` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_YOFFSET_7: Register<pa_cl_vport_yoffset_7::Layout> =
            Register::defined(RegisterSpace::Context, 0x013c);
        /// Typed field constants and layout marker for `PA_CL_VPORT_YOFFSET_7`.
        pub mod pa_cl_vport_yoffset_7 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_ZSCALE_7` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_ZSCALE_7: Register<pa_cl_vport_zscale_7::Layout> =
            Register::defined(RegisterSpace::Context, 0x013d);
        /// Typed field constants and layout marker for `PA_CL_VPORT_ZSCALE_7`.
        pub mod pa_cl_vport_zscale_7 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_ZOFFSET_7` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_ZOFFSET_7: Register<pa_cl_vport_zoffset_7::Layout> =
            Register::defined(RegisterSpace::Context, 0x013e);
        /// Typed field constants and layout marker for `PA_CL_VPORT_ZOFFSET_7`.
        pub mod pa_cl_vport_zoffset_7 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_XSCALE_8` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_XSCALE_8: Register<pa_cl_vport_xscale_8::Layout> =
            Register::defined(RegisterSpace::Context, 0x013f);
        /// Typed field constants and layout marker for `PA_CL_VPORT_XSCALE_8`.
        pub mod pa_cl_vport_xscale_8 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_XOFFSET_8` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_XOFFSET_8: Register<pa_cl_vport_xoffset_8::Layout> =
            Register::defined(RegisterSpace::Context, 0x0140);
        /// Typed field constants and layout marker for `PA_CL_VPORT_XOFFSET_8`.
        pub mod pa_cl_vport_xoffset_8 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_YSCALE_8` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_YSCALE_8: Register<pa_cl_vport_yscale_8::Layout> =
            Register::defined(RegisterSpace::Context, 0x0141);
        /// Typed field constants and layout marker for `PA_CL_VPORT_YSCALE_8`.
        pub mod pa_cl_vport_yscale_8 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_YOFFSET_8` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_YOFFSET_8: Register<pa_cl_vport_yoffset_8::Layout> =
            Register::defined(RegisterSpace::Context, 0x0142);
        /// Typed field constants and layout marker for `PA_CL_VPORT_YOFFSET_8`.
        pub mod pa_cl_vport_yoffset_8 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_ZSCALE_8` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_ZSCALE_8: Register<pa_cl_vport_zscale_8::Layout> =
            Register::defined(RegisterSpace::Context, 0x0143);
        /// Typed field constants and layout marker for `PA_CL_VPORT_ZSCALE_8`.
        pub mod pa_cl_vport_zscale_8 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_ZOFFSET_8` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_ZOFFSET_8: Register<pa_cl_vport_zoffset_8::Layout> =
            Register::defined(RegisterSpace::Context, 0x0144);
        /// Typed field constants and layout marker for `PA_CL_VPORT_ZOFFSET_8`.
        pub mod pa_cl_vport_zoffset_8 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_XSCALE_9` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_XSCALE_9: Register<pa_cl_vport_xscale_9::Layout> =
            Register::defined(RegisterSpace::Context, 0x0145);
        /// Typed field constants and layout marker for `PA_CL_VPORT_XSCALE_9`.
        pub mod pa_cl_vport_xscale_9 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_XOFFSET_9` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_XOFFSET_9: Register<pa_cl_vport_xoffset_9::Layout> =
            Register::defined(RegisterSpace::Context, 0x0146);
        /// Typed field constants and layout marker for `PA_CL_VPORT_XOFFSET_9`.
        pub mod pa_cl_vport_xoffset_9 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_YSCALE_9` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_YSCALE_9: Register<pa_cl_vport_yscale_9::Layout> =
            Register::defined(RegisterSpace::Context, 0x0147);
        /// Typed field constants and layout marker for `PA_CL_VPORT_YSCALE_9`.
        pub mod pa_cl_vport_yscale_9 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_YOFFSET_9` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_YOFFSET_9: Register<pa_cl_vport_yoffset_9::Layout> =
            Register::defined(RegisterSpace::Context, 0x0148);
        /// Typed field constants and layout marker for `PA_CL_VPORT_YOFFSET_9`.
        pub mod pa_cl_vport_yoffset_9 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_ZSCALE_9` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_ZSCALE_9: Register<pa_cl_vport_zscale_9::Layout> =
            Register::defined(RegisterSpace::Context, 0x0149);
        /// Typed field constants and layout marker for `PA_CL_VPORT_ZSCALE_9`.
        pub mod pa_cl_vport_zscale_9 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_ZOFFSET_9` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_ZOFFSET_9: Register<pa_cl_vport_zoffset_9::Layout> =
            Register::defined(RegisterSpace::Context, 0x014a);
        /// Typed field constants and layout marker for `PA_CL_VPORT_ZOFFSET_9`.
        pub mod pa_cl_vport_zoffset_9 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_XSCALE_10` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_XSCALE_10: Register<pa_cl_vport_xscale_10::Layout> =
            Register::defined(RegisterSpace::Context, 0x014b);
        /// Typed field constants and layout marker for `PA_CL_VPORT_XSCALE_10`.
        pub mod pa_cl_vport_xscale_10 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_XOFFSET_10` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_XOFFSET_10: Register<pa_cl_vport_xoffset_10::Layout> =
            Register::defined(RegisterSpace::Context, 0x014c);
        /// Typed field constants and layout marker for `PA_CL_VPORT_XOFFSET_10`.
        pub mod pa_cl_vport_xoffset_10 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_YSCALE_10` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_YSCALE_10: Register<pa_cl_vport_yscale_10::Layout> =
            Register::defined(RegisterSpace::Context, 0x014d);
        /// Typed field constants and layout marker for `PA_CL_VPORT_YSCALE_10`.
        pub mod pa_cl_vport_yscale_10 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_YOFFSET_10` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_YOFFSET_10: Register<pa_cl_vport_yoffset_10::Layout> =
            Register::defined(RegisterSpace::Context, 0x014e);
        /// Typed field constants and layout marker for `PA_CL_VPORT_YOFFSET_10`.
        pub mod pa_cl_vport_yoffset_10 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_ZSCALE_10` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_ZSCALE_10: Register<pa_cl_vport_zscale_10::Layout> =
            Register::defined(RegisterSpace::Context, 0x014f);
        /// Typed field constants and layout marker for `PA_CL_VPORT_ZSCALE_10`.
        pub mod pa_cl_vport_zscale_10 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_ZOFFSET_10` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_ZOFFSET_10: Register<pa_cl_vport_zoffset_10::Layout> =
            Register::defined(RegisterSpace::Context, 0x0150);
        /// Typed field constants and layout marker for `PA_CL_VPORT_ZOFFSET_10`.
        pub mod pa_cl_vport_zoffset_10 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_XSCALE_11` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_XSCALE_11: Register<pa_cl_vport_xscale_11::Layout> =
            Register::defined(RegisterSpace::Context, 0x0151);
        /// Typed field constants and layout marker for `PA_CL_VPORT_XSCALE_11`.
        pub mod pa_cl_vport_xscale_11 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_XOFFSET_11` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_XOFFSET_11: Register<pa_cl_vport_xoffset_11::Layout> =
            Register::defined(RegisterSpace::Context, 0x0152);
        /// Typed field constants and layout marker for `PA_CL_VPORT_XOFFSET_11`.
        pub mod pa_cl_vport_xoffset_11 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_YSCALE_11` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_YSCALE_11: Register<pa_cl_vport_yscale_11::Layout> =
            Register::defined(RegisterSpace::Context, 0x0153);
        /// Typed field constants and layout marker for `PA_CL_VPORT_YSCALE_11`.
        pub mod pa_cl_vport_yscale_11 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_YOFFSET_11` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_YOFFSET_11: Register<pa_cl_vport_yoffset_11::Layout> =
            Register::defined(RegisterSpace::Context, 0x0154);
        /// Typed field constants and layout marker for `PA_CL_VPORT_YOFFSET_11`.
        pub mod pa_cl_vport_yoffset_11 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_ZSCALE_11` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_ZSCALE_11: Register<pa_cl_vport_zscale_11::Layout> =
            Register::defined(RegisterSpace::Context, 0x0155);
        /// Typed field constants and layout marker for `PA_CL_VPORT_ZSCALE_11`.
        pub mod pa_cl_vport_zscale_11 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_ZOFFSET_11` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_ZOFFSET_11: Register<pa_cl_vport_zoffset_11::Layout> =
            Register::defined(RegisterSpace::Context, 0x0156);
        /// Typed field constants and layout marker for `PA_CL_VPORT_ZOFFSET_11`.
        pub mod pa_cl_vport_zoffset_11 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_XSCALE_12` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_XSCALE_12: Register<pa_cl_vport_xscale_12::Layout> =
            Register::defined(RegisterSpace::Context, 0x0157);
        /// Typed field constants and layout marker for `PA_CL_VPORT_XSCALE_12`.
        pub mod pa_cl_vport_xscale_12 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_XOFFSET_12` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_XOFFSET_12: Register<pa_cl_vport_xoffset_12::Layout> =
            Register::defined(RegisterSpace::Context, 0x0158);
        /// Typed field constants and layout marker for `PA_CL_VPORT_XOFFSET_12`.
        pub mod pa_cl_vport_xoffset_12 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_YSCALE_12` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_YSCALE_12: Register<pa_cl_vport_yscale_12::Layout> =
            Register::defined(RegisterSpace::Context, 0x0159);
        /// Typed field constants and layout marker for `PA_CL_VPORT_YSCALE_12`.
        pub mod pa_cl_vport_yscale_12 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_YOFFSET_12` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_YOFFSET_12: Register<pa_cl_vport_yoffset_12::Layout> =
            Register::defined(RegisterSpace::Context, 0x015a);
        /// Typed field constants and layout marker for `PA_CL_VPORT_YOFFSET_12`.
        pub mod pa_cl_vport_yoffset_12 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_ZSCALE_12` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_ZSCALE_12: Register<pa_cl_vport_zscale_12::Layout> =
            Register::defined(RegisterSpace::Context, 0x015b);
        /// Typed field constants and layout marker for `PA_CL_VPORT_ZSCALE_12`.
        pub mod pa_cl_vport_zscale_12 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_ZOFFSET_12` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_ZOFFSET_12: Register<pa_cl_vport_zoffset_12::Layout> =
            Register::defined(RegisterSpace::Context, 0x015c);
        /// Typed field constants and layout marker for `PA_CL_VPORT_ZOFFSET_12`.
        pub mod pa_cl_vport_zoffset_12 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_XSCALE_13` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_XSCALE_13: Register<pa_cl_vport_xscale_13::Layout> =
            Register::defined(RegisterSpace::Context, 0x015d);
        /// Typed field constants and layout marker for `PA_CL_VPORT_XSCALE_13`.
        pub mod pa_cl_vport_xscale_13 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_XOFFSET_13` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_XOFFSET_13: Register<pa_cl_vport_xoffset_13::Layout> =
            Register::defined(RegisterSpace::Context, 0x015e);
        /// Typed field constants and layout marker for `PA_CL_VPORT_XOFFSET_13`.
        pub mod pa_cl_vport_xoffset_13 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_YSCALE_13` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_YSCALE_13: Register<pa_cl_vport_yscale_13::Layout> =
            Register::defined(RegisterSpace::Context, 0x015f);
        /// Typed field constants and layout marker for `PA_CL_VPORT_YSCALE_13`.
        pub mod pa_cl_vport_yscale_13 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_YOFFSET_13` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_YOFFSET_13: Register<pa_cl_vport_yoffset_13::Layout> =
            Register::defined(RegisterSpace::Context, 0x0160);
        /// Typed field constants and layout marker for `PA_CL_VPORT_YOFFSET_13`.
        pub mod pa_cl_vport_yoffset_13 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_ZSCALE_13` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_ZSCALE_13: Register<pa_cl_vport_zscale_13::Layout> =
            Register::defined(RegisterSpace::Context, 0x0161);
        /// Typed field constants and layout marker for `PA_CL_VPORT_ZSCALE_13`.
        pub mod pa_cl_vport_zscale_13 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_ZOFFSET_13` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_ZOFFSET_13: Register<pa_cl_vport_zoffset_13::Layout> =
            Register::defined(RegisterSpace::Context, 0x0162);
        /// Typed field constants and layout marker for `PA_CL_VPORT_ZOFFSET_13`.
        pub mod pa_cl_vport_zoffset_13 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_XSCALE_14` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_XSCALE_14: Register<pa_cl_vport_xscale_14::Layout> =
            Register::defined(RegisterSpace::Context, 0x0163);
        /// Typed field constants and layout marker for `PA_CL_VPORT_XSCALE_14`.
        pub mod pa_cl_vport_xscale_14 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_XOFFSET_14` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_XOFFSET_14: Register<pa_cl_vport_xoffset_14::Layout> =
            Register::defined(RegisterSpace::Context, 0x0164);
        /// Typed field constants and layout marker for `PA_CL_VPORT_XOFFSET_14`.
        pub mod pa_cl_vport_xoffset_14 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_YSCALE_14` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_YSCALE_14: Register<pa_cl_vport_yscale_14::Layout> =
            Register::defined(RegisterSpace::Context, 0x0165);
        /// Typed field constants and layout marker for `PA_CL_VPORT_YSCALE_14`.
        pub mod pa_cl_vport_yscale_14 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_YOFFSET_14` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_YOFFSET_14: Register<pa_cl_vport_yoffset_14::Layout> =
            Register::defined(RegisterSpace::Context, 0x0166);
        /// Typed field constants and layout marker for `PA_CL_VPORT_YOFFSET_14`.
        pub mod pa_cl_vport_yoffset_14 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_ZSCALE_14` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_ZSCALE_14: Register<pa_cl_vport_zscale_14::Layout> =
            Register::defined(RegisterSpace::Context, 0x0167);
        /// Typed field constants and layout marker for `PA_CL_VPORT_ZSCALE_14`.
        pub mod pa_cl_vport_zscale_14 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_ZOFFSET_14` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_ZOFFSET_14: Register<pa_cl_vport_zoffset_14::Layout> =
            Register::defined(RegisterSpace::Context, 0x0168);
        /// Typed field constants and layout marker for `PA_CL_VPORT_ZOFFSET_14`.
        pub mod pa_cl_vport_zoffset_14 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_XSCALE_15` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_XSCALE_15: Register<pa_cl_vport_xscale_15::Layout> =
            Register::defined(RegisterSpace::Context, 0x0169);
        /// Typed field constants and layout marker for `PA_CL_VPORT_XSCALE_15`.
        pub mod pa_cl_vport_xscale_15 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_XOFFSET_15` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_XOFFSET_15: Register<pa_cl_vport_xoffset_15::Layout> =
            Register::defined(RegisterSpace::Context, 0x016a);
        /// Typed field constants and layout marker for `PA_CL_VPORT_XOFFSET_15`.
        pub mod pa_cl_vport_xoffset_15 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_YSCALE_15` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_YSCALE_15: Register<pa_cl_vport_yscale_15::Layout> =
            Register::defined(RegisterSpace::Context, 0x016b);
        /// Typed field constants and layout marker for `PA_CL_VPORT_YSCALE_15`.
        pub mod pa_cl_vport_yscale_15 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_YOFFSET_15` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_YOFFSET_15: Register<pa_cl_vport_yoffset_15::Layout> =
            Register::defined(RegisterSpace::Context, 0x016c);
        /// Typed field constants and layout marker for `PA_CL_VPORT_YOFFSET_15`.
        pub mod pa_cl_vport_yoffset_15 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_ZSCALE_15` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_ZSCALE_15: Register<pa_cl_vport_zscale_15::Layout> =
            Register::defined(RegisterSpace::Context, 0x016d);
        /// Typed field constants and layout marker for `PA_CL_VPORT_ZSCALE_15`.
        pub mod pa_cl_vport_zscale_15 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_VPORT_ZOFFSET_15` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VPORT_ZOFFSET_15: Register<pa_cl_vport_zoffset_15::Layout> =
            Register::defined(RegisterSpace::Context, 0x016e);
        /// Typed field constants and layout marker for `PA_CL_VPORT_ZOFFSET_15`.
        pub mod pa_cl_vport_zoffset_15 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `SPI_PS_INPUT_CNTL_0` descriptor; addresses and offsets are in dwords.
        pub const SPI_PS_INPUT_CNTL_0: Register<spi_ps_input_cntl_0::Layout> =
            Register::defined(RegisterSpace::Context, 0x0191);
        /// Typed field constants and layout marker for `SPI_PS_INPUT_CNTL_0`.
        pub mod spi_ps_input_cntl_0 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::ps_input_early::{
                CYL_WRAP, DEFAULT_VAL, DUP, FLAT_SHADE, Layout, OFFSET, PT_SPRITE_TEX,
            };
        }
        /// `SPI_PS_INPUT_CNTL_1` descriptor; addresses and offsets are in dwords.
        pub const SPI_PS_INPUT_CNTL_1: Register<spi_ps_input_cntl_1::Layout> =
            Register::defined(RegisterSpace::Context, 0x0192);
        /// Typed field constants and layout marker for `SPI_PS_INPUT_CNTL_1`.
        pub mod spi_ps_input_cntl_1 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::ps_input_early::{
                CYL_WRAP, DEFAULT_VAL, DUP, FLAT_SHADE, Layout, OFFSET, PT_SPRITE_TEX,
            };
        }
        /// `SPI_PS_INPUT_CNTL_2` descriptor; addresses and offsets are in dwords.
        pub const SPI_PS_INPUT_CNTL_2: Register<spi_ps_input_cntl_2::Layout> =
            Register::defined(RegisterSpace::Context, 0x0193);
        /// Typed field constants and layout marker for `SPI_PS_INPUT_CNTL_2`.
        pub mod spi_ps_input_cntl_2 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::ps_input_early::{
                CYL_WRAP, DEFAULT_VAL, DUP, FLAT_SHADE, Layout, OFFSET, PT_SPRITE_TEX,
            };
        }
        /// `SPI_PS_INPUT_CNTL_3` descriptor; addresses and offsets are in dwords.
        pub const SPI_PS_INPUT_CNTL_3: Register<spi_ps_input_cntl_3::Layout> =
            Register::defined(RegisterSpace::Context, 0x0194);
        /// Typed field constants and layout marker for `SPI_PS_INPUT_CNTL_3`.
        pub mod spi_ps_input_cntl_3 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::ps_input_early::{
                CYL_WRAP, DEFAULT_VAL, DUP, FLAT_SHADE, Layout, OFFSET, PT_SPRITE_TEX,
            };
        }
        /// `SPI_PS_INPUT_CNTL_4` descriptor; addresses and offsets are in dwords.
        pub const SPI_PS_INPUT_CNTL_4: Register<spi_ps_input_cntl_4::Layout> =
            Register::defined(RegisterSpace::Context, 0x0195);
        /// Typed field constants and layout marker for `SPI_PS_INPUT_CNTL_4`.
        pub mod spi_ps_input_cntl_4 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::ps_input_early::{
                CYL_WRAP, DEFAULT_VAL, DUP, FLAT_SHADE, Layout, OFFSET, PT_SPRITE_TEX,
            };
        }
        /// `SPI_PS_INPUT_CNTL_5` descriptor; addresses and offsets are in dwords.
        pub const SPI_PS_INPUT_CNTL_5: Register<spi_ps_input_cntl_5::Layout> =
            Register::defined(RegisterSpace::Context, 0x0196);
        /// Typed field constants and layout marker for `SPI_PS_INPUT_CNTL_5`.
        pub mod spi_ps_input_cntl_5 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::ps_input_early::{
                CYL_WRAP, DEFAULT_VAL, DUP, FLAT_SHADE, Layout, OFFSET, PT_SPRITE_TEX,
            };
        }
        /// `SPI_PS_INPUT_CNTL_6` descriptor; addresses and offsets are in dwords.
        pub const SPI_PS_INPUT_CNTL_6: Register<spi_ps_input_cntl_6::Layout> =
            Register::defined(RegisterSpace::Context, 0x0197);
        /// Typed field constants and layout marker for `SPI_PS_INPUT_CNTL_6`.
        pub mod spi_ps_input_cntl_6 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::ps_input_early::{
                CYL_WRAP, DEFAULT_VAL, DUP, FLAT_SHADE, Layout, OFFSET, PT_SPRITE_TEX,
            };
        }
        /// `SPI_PS_INPUT_CNTL_7` descriptor; addresses and offsets are in dwords.
        pub const SPI_PS_INPUT_CNTL_7: Register<spi_ps_input_cntl_7::Layout> =
            Register::defined(RegisterSpace::Context, 0x0198);
        /// Typed field constants and layout marker for `SPI_PS_INPUT_CNTL_7`.
        pub mod spi_ps_input_cntl_7 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::ps_input_early::{
                CYL_WRAP, DEFAULT_VAL, DUP, FLAT_SHADE, Layout, OFFSET, PT_SPRITE_TEX,
            };
        }
        /// `SPI_PS_INPUT_CNTL_8` descriptor; addresses and offsets are in dwords.
        pub const SPI_PS_INPUT_CNTL_8: Register<spi_ps_input_cntl_8::Layout> =
            Register::defined(RegisterSpace::Context, 0x0199);
        /// Typed field constants and layout marker for `SPI_PS_INPUT_CNTL_8`.
        pub mod spi_ps_input_cntl_8 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::ps_input_early::{
                CYL_WRAP, DEFAULT_VAL, DUP, FLAT_SHADE, Layout, OFFSET, PT_SPRITE_TEX,
            };
        }
        /// `SPI_PS_INPUT_CNTL_9` descriptor; addresses and offsets are in dwords.
        pub const SPI_PS_INPUT_CNTL_9: Register<spi_ps_input_cntl_9::Layout> =
            Register::defined(RegisterSpace::Context, 0x019a);
        /// Typed field constants and layout marker for `SPI_PS_INPUT_CNTL_9`.
        pub mod spi_ps_input_cntl_9 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::ps_input_early::{
                CYL_WRAP, DEFAULT_VAL, DUP, FLAT_SHADE, Layout, OFFSET, PT_SPRITE_TEX,
            };
        }
        /// `SPI_PS_INPUT_CNTL_10` descriptor; addresses and offsets are in dwords.
        pub const SPI_PS_INPUT_CNTL_10: Register<spi_ps_input_cntl_10::Layout> =
            Register::defined(RegisterSpace::Context, 0x019b);
        /// Typed field constants and layout marker for `SPI_PS_INPUT_CNTL_10`.
        pub mod spi_ps_input_cntl_10 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::ps_input_early::{
                CYL_WRAP, DEFAULT_VAL, DUP, FLAT_SHADE, Layout, OFFSET, PT_SPRITE_TEX,
            };
        }
        /// `SPI_PS_INPUT_CNTL_11` descriptor; addresses and offsets are in dwords.
        pub const SPI_PS_INPUT_CNTL_11: Register<spi_ps_input_cntl_11::Layout> =
            Register::defined(RegisterSpace::Context, 0x019c);
        /// Typed field constants and layout marker for `SPI_PS_INPUT_CNTL_11`.
        pub mod spi_ps_input_cntl_11 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::ps_input_early::{
                CYL_WRAP, DEFAULT_VAL, DUP, FLAT_SHADE, Layout, OFFSET, PT_SPRITE_TEX,
            };
        }
        /// `SPI_PS_INPUT_CNTL_12` descriptor; addresses and offsets are in dwords.
        pub const SPI_PS_INPUT_CNTL_12: Register<spi_ps_input_cntl_12::Layout> =
            Register::defined(RegisterSpace::Context, 0x019d);
        /// Typed field constants and layout marker for `SPI_PS_INPUT_CNTL_12`.
        pub mod spi_ps_input_cntl_12 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::ps_input_early::{
                CYL_WRAP, DEFAULT_VAL, DUP, FLAT_SHADE, Layout, OFFSET, PT_SPRITE_TEX,
            };
        }
        /// `SPI_PS_INPUT_CNTL_13` descriptor; addresses and offsets are in dwords.
        pub const SPI_PS_INPUT_CNTL_13: Register<spi_ps_input_cntl_13::Layout> =
            Register::defined(RegisterSpace::Context, 0x019e);
        /// Typed field constants and layout marker for `SPI_PS_INPUT_CNTL_13`.
        pub mod spi_ps_input_cntl_13 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::ps_input_early::{
                CYL_WRAP, DEFAULT_VAL, DUP, FLAT_SHADE, Layout, OFFSET, PT_SPRITE_TEX,
            };
        }
        /// `SPI_PS_INPUT_CNTL_14` descriptor; addresses and offsets are in dwords.
        pub const SPI_PS_INPUT_CNTL_14: Register<spi_ps_input_cntl_14::Layout> =
            Register::defined(RegisterSpace::Context, 0x019f);
        /// Typed field constants and layout marker for `SPI_PS_INPUT_CNTL_14`.
        pub mod spi_ps_input_cntl_14 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::ps_input_early::{
                CYL_WRAP, DEFAULT_VAL, DUP, FLAT_SHADE, Layout, OFFSET, PT_SPRITE_TEX,
            };
        }
        /// `SPI_PS_INPUT_CNTL_15` descriptor; addresses and offsets are in dwords.
        pub const SPI_PS_INPUT_CNTL_15: Register<spi_ps_input_cntl_15::Layout> =
            Register::defined(RegisterSpace::Context, 0x01a0);
        /// Typed field constants and layout marker for `SPI_PS_INPUT_CNTL_15`.
        pub mod spi_ps_input_cntl_15 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::ps_input_early::{
                CYL_WRAP, DEFAULT_VAL, DUP, FLAT_SHADE, Layout, OFFSET, PT_SPRITE_TEX,
            };
        }
        /// `SPI_PS_INPUT_CNTL_16` descriptor; addresses and offsets are in dwords.
        pub const SPI_PS_INPUT_CNTL_16: Register<spi_ps_input_cntl_16::Layout> =
            Register::defined(RegisterSpace::Context, 0x01a1);
        /// Typed field constants and layout marker for `SPI_PS_INPUT_CNTL_16`.
        pub mod spi_ps_input_cntl_16 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::ps_input_early::{
                CYL_WRAP, DEFAULT_VAL, DUP, FLAT_SHADE, Layout, OFFSET, PT_SPRITE_TEX,
            };
        }
        /// `SPI_PS_INPUT_CNTL_17` descriptor; addresses and offsets are in dwords.
        pub const SPI_PS_INPUT_CNTL_17: Register<spi_ps_input_cntl_17::Layout> =
            Register::defined(RegisterSpace::Context, 0x01a2);
        /// Typed field constants and layout marker for `SPI_PS_INPUT_CNTL_17`.
        pub mod spi_ps_input_cntl_17 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::ps_input_early::{
                CYL_WRAP, DEFAULT_VAL, DUP, FLAT_SHADE, Layout, OFFSET, PT_SPRITE_TEX,
            };
        }
        /// `SPI_PS_INPUT_CNTL_18` descriptor; addresses and offsets are in dwords.
        pub const SPI_PS_INPUT_CNTL_18: Register<spi_ps_input_cntl_18::Layout> =
            Register::defined(RegisterSpace::Context, 0x01a3);
        /// Typed field constants and layout marker for `SPI_PS_INPUT_CNTL_18`.
        pub mod spi_ps_input_cntl_18 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::ps_input_early::{
                CYL_WRAP, DEFAULT_VAL, DUP, FLAT_SHADE, Layout, OFFSET, PT_SPRITE_TEX,
            };
        }
        /// `SPI_PS_INPUT_CNTL_19` descriptor; addresses and offsets are in dwords.
        pub const SPI_PS_INPUT_CNTL_19: Register<spi_ps_input_cntl_19::Layout> =
            Register::defined(RegisterSpace::Context, 0x01a4);
        /// Typed field constants and layout marker for `SPI_PS_INPUT_CNTL_19`.
        pub mod spi_ps_input_cntl_19 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::ps_input_early::{
                CYL_WRAP, DEFAULT_VAL, DUP, FLAT_SHADE, Layout, OFFSET, PT_SPRITE_TEX,
            };
        }
        /// `SPI_PS_INPUT_CNTL_20` descriptor; addresses and offsets are in dwords.
        pub const SPI_PS_INPUT_CNTL_20: Register<spi_ps_input_cntl_20::Layout> =
            Register::defined(RegisterSpace::Context, 0x01a5);
        /// Typed field constants and layout marker for `SPI_PS_INPUT_CNTL_20`.
        pub mod spi_ps_input_cntl_20 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::ps_input_late::{
                DEFAULT_VAL, DUP, FLAT_SHADE, Layout, OFFSET,
            };
        }
        /// `SPI_PS_INPUT_CNTL_21` descriptor; addresses and offsets are in dwords.
        pub const SPI_PS_INPUT_CNTL_21: Register<spi_ps_input_cntl_21::Layout> =
            Register::defined(RegisterSpace::Context, 0x01a6);
        /// Typed field constants and layout marker for `SPI_PS_INPUT_CNTL_21`.
        pub mod spi_ps_input_cntl_21 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::ps_input_late::{
                DEFAULT_VAL, DUP, FLAT_SHADE, Layout, OFFSET,
            };
        }
        /// `SPI_PS_INPUT_CNTL_22` descriptor; addresses and offsets are in dwords.
        pub const SPI_PS_INPUT_CNTL_22: Register<spi_ps_input_cntl_22::Layout> =
            Register::defined(RegisterSpace::Context, 0x01a7);
        /// Typed field constants and layout marker for `SPI_PS_INPUT_CNTL_22`.
        pub mod spi_ps_input_cntl_22 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::ps_input_late::{
                DEFAULT_VAL, DUP, FLAT_SHADE, Layout, OFFSET,
            };
        }
        /// `SPI_PS_INPUT_CNTL_23` descriptor; addresses and offsets are in dwords.
        pub const SPI_PS_INPUT_CNTL_23: Register<spi_ps_input_cntl_23::Layout> =
            Register::defined(RegisterSpace::Context, 0x01a8);
        /// Typed field constants and layout marker for `SPI_PS_INPUT_CNTL_23`.
        pub mod spi_ps_input_cntl_23 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::ps_input_late::{
                DEFAULT_VAL, DUP, FLAT_SHADE, Layout, OFFSET,
            };
        }
        /// `SPI_PS_INPUT_CNTL_24` descriptor; addresses and offsets are in dwords.
        pub const SPI_PS_INPUT_CNTL_24: Register<spi_ps_input_cntl_24::Layout> =
            Register::defined(RegisterSpace::Context, 0x01a9);
        /// Typed field constants and layout marker for `SPI_PS_INPUT_CNTL_24`.
        pub mod spi_ps_input_cntl_24 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::ps_input_late::{
                DEFAULT_VAL, DUP, FLAT_SHADE, Layout, OFFSET,
            };
        }
        /// `SPI_PS_INPUT_CNTL_25` descriptor; addresses and offsets are in dwords.
        pub const SPI_PS_INPUT_CNTL_25: Register<spi_ps_input_cntl_25::Layout> =
            Register::defined(RegisterSpace::Context, 0x01aa);
        /// Typed field constants and layout marker for `SPI_PS_INPUT_CNTL_25`.
        pub mod spi_ps_input_cntl_25 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::ps_input_late::{
                DEFAULT_VAL, DUP, FLAT_SHADE, Layout, OFFSET,
            };
        }
        /// `SPI_PS_INPUT_CNTL_26` descriptor; addresses and offsets are in dwords.
        pub const SPI_PS_INPUT_CNTL_26: Register<spi_ps_input_cntl_26::Layout> =
            Register::defined(RegisterSpace::Context, 0x01ab);
        /// Typed field constants and layout marker for `SPI_PS_INPUT_CNTL_26`.
        pub mod spi_ps_input_cntl_26 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::ps_input_late::{
                DEFAULT_VAL, DUP, FLAT_SHADE, Layout, OFFSET,
            };
        }
        /// `SPI_PS_INPUT_CNTL_27` descriptor; addresses and offsets are in dwords.
        pub const SPI_PS_INPUT_CNTL_27: Register<spi_ps_input_cntl_27::Layout> =
            Register::defined(RegisterSpace::Context, 0x01ac);
        /// Typed field constants and layout marker for `SPI_PS_INPUT_CNTL_27`.
        pub mod spi_ps_input_cntl_27 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::ps_input_late::{
                DEFAULT_VAL, DUP, FLAT_SHADE, Layout, OFFSET,
            };
        }
        /// `SPI_PS_INPUT_CNTL_28` descriptor; addresses and offsets are in dwords.
        pub const SPI_PS_INPUT_CNTL_28: Register<spi_ps_input_cntl_28::Layout> =
            Register::defined(RegisterSpace::Context, 0x01ad);
        /// Typed field constants and layout marker for `SPI_PS_INPUT_CNTL_28`.
        pub mod spi_ps_input_cntl_28 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::ps_input_late::{
                DEFAULT_VAL, DUP, FLAT_SHADE, Layout, OFFSET,
            };
        }
        /// `SPI_PS_INPUT_CNTL_29` descriptor; addresses and offsets are in dwords.
        pub const SPI_PS_INPUT_CNTL_29: Register<spi_ps_input_cntl_29::Layout> =
            Register::defined(RegisterSpace::Context, 0x01ae);
        /// Typed field constants and layout marker for `SPI_PS_INPUT_CNTL_29`.
        pub mod spi_ps_input_cntl_29 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::ps_input_late::{
                DEFAULT_VAL, DUP, FLAT_SHADE, Layout, OFFSET,
            };
        }
        /// `SPI_PS_INPUT_CNTL_30` descriptor; addresses and offsets are in dwords.
        pub const SPI_PS_INPUT_CNTL_30: Register<spi_ps_input_cntl_30::Layout> =
            Register::defined(RegisterSpace::Context, 0x01af);
        /// Typed field constants and layout marker for `SPI_PS_INPUT_CNTL_30`.
        pub mod spi_ps_input_cntl_30 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::ps_input_late::{
                DEFAULT_VAL, DUP, FLAT_SHADE, Layout, OFFSET,
            };
        }
        /// `SPI_PS_INPUT_CNTL_31` descriptor; addresses and offsets are in dwords.
        pub const SPI_PS_INPUT_CNTL_31: Register<spi_ps_input_cntl_31::Layout> =
            Register::defined(RegisterSpace::Context, 0x01b0);
        /// Typed field constants and layout marker for `SPI_PS_INPUT_CNTL_31`.
        pub mod spi_ps_input_cntl_31 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::ps_input_late::{
                DEFAULT_VAL, DUP, FLAT_SHADE, Layout, OFFSET,
            };
        }
        /// `SPI_VS_OUT_CONFIG` descriptor; addresses and offsets are in dwords.
        pub const SPI_VS_OUT_CONFIG: Register<spi_vs_out_config::Layout> =
            Register::defined(RegisterSpace::Context, 0x01b1);
        /// Typed field constants and layout marker for `SPI_VS_OUT_CONFIG`.
        pub mod spi_vs_out_config {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `SPI_PS_INPUT_ENA` descriptor; addresses and offsets are in dwords.
        pub const SPI_PS_INPUT_ENA: Register<spi_ps_input_ena::Layout> =
            Register::defined(RegisterSpace::Context, 0x01b3);
        /// Typed field constants and layout marker for `SPI_PS_INPUT_ENA`.
        pub mod spi_ps_input_ena {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::ps_input_enable::{
                ANCILLARY_ENA, FRONT_FACE_ENA, LINE_STIPPLE_TEX_ENA, LINEAR_CENTER_ENA,
                LINEAR_CENTROID_ENA, LINEAR_SAMPLE_ENA, Layout, PERSP_CENTER_ENA,
                PERSP_CENTROID_ENA, PERSP_PULL_MODEL_ENA, PERSP_SAMPLE_ENA, POS_FIXED_PT_ENA,
                POS_W_FLOAT_ENA, POS_X_FLOAT_ENA, POS_Y_FLOAT_ENA, POS_Z_FLOAT_ENA,
                SAMPLE_COVERAGE_ENA,
            };
        }
        /// `SPI_PS_INPUT_ADDR` descriptor; addresses and offsets are in dwords.
        pub const SPI_PS_INPUT_ADDR: Register<spi_ps_input_addr::Layout> =
            Register::defined(RegisterSpace::Context, 0x01b4);
        /// Typed field constants and layout marker for `SPI_PS_INPUT_ADDR`.
        pub mod spi_ps_input_addr {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `SPI_INTERP_CONTROL_0` descriptor; addresses and offsets are in dwords.
        pub const SPI_INTERP_CONTROL_0: Register<spi_interp_control_0::Layout> =
            Register::defined(RegisterSpace::Context, 0x01b5);
        /// Typed field constants and layout marker for `SPI_INTERP_CONTROL_0`.
        pub mod spi_interp_control_0 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `SPI_PS_IN_CONTROL` descriptor; addresses and offsets are in dwords.
        pub const SPI_PS_IN_CONTROL: Register<spi_ps_in_control::Layout> =
            Register::defined(RegisterSpace::Context, 0x01b6);
        /// Typed field constants and layout marker for `SPI_PS_IN_CONTROL`.
        pub mod spi_ps_in_control {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::ps_control::{
                BC_OPTIMIZE_DISABLE, Layout, NUM_INTERP, PARAM_GEN,
            };
        }
        /// `SPI_BARYC_CNTL` descriptor; addresses and offsets are in dwords.
        pub const SPI_BARYC_CNTL: Register<spi_baryc_cntl::Layout> =
            Register::defined(RegisterSpace::Context, 0x01b8);
        /// Typed field constants and layout marker for `SPI_BARYC_CNTL`.
        pub mod spi_baryc_cntl {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `SPI_TMPRING_SIZE` descriptor; addresses and offsets are in dwords.
        pub const SPI_TMPRING_SIZE: Register<spi_tmpring_size::Layout> =
            Register::defined(RegisterSpace::Context, 0x01ba);
        /// Typed field constants and layout marker for `SPI_TMPRING_SIZE`.
        pub mod spi_tmpring_size {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `SPI_SHADER_POS_FORMAT` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_POS_FORMAT: Register<spi_shader_pos_format::Layout> =
            Register::defined(RegisterSpace::Context, 0x01c3);
        /// Typed field constants and layout marker for `SPI_SHADER_POS_FORMAT`.
        pub mod spi_shader_pos_format {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `SPI_SHADER_Z_FORMAT` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_Z_FORMAT: Register<spi_shader_z_format::Layout> =
            Register::defined(RegisterSpace::Context, 0x01c4);
        /// Typed field constants and layout marker for `SPI_SHADER_Z_FORMAT`.
        pub mod spi_shader_z_format {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `SPI_SHADER_COL_FORMAT` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_COL_FORMAT: Register<spi_shader_col_format::Layout> =
            Register::defined(RegisterSpace::Context, 0x01c5);
        /// Typed field constants and layout marker for `SPI_SHADER_COL_FORMAT`.
        pub mod spi_shader_col_format {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::color_export::{
                COL0_EXPORT_FORMAT, COL1_EXPORT_FORMAT, COL2_EXPORT_FORMAT, COL3_EXPORT_FORMAT,
                COL4_EXPORT_FORMAT, COL5_EXPORT_FORMAT, COL6_EXPORT_FORMAT, COL7_EXPORT_FORMAT,
                Layout,
            };
        }
        /// `CB_BLEND0_CONTROL` descriptor; addresses and offsets are in dwords.
        pub const CB_BLEND0_CONTROL: Register<cb_blend0_control::Layout> =
            Register::defined(RegisterSpace::Context, 0x01e0);
        /// Typed field constants and layout marker for `CB_BLEND0_CONTROL`.
        pub mod cb_blend0_control {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::blend::{
                ALPHA_COMB_FCN, ALPHA_DESTBLEND, ALPHA_SRCBLEND, COLOR_COMB_FCN, COLOR_DESTBLEND,
                COLOR_SRCBLEND, DISABLE_ROP3, ENABLE, Layout, SEPARATE_ALPHA_BLEND,
            };
        }
        /// `CB_BLEND1_CONTROL` descriptor; addresses and offsets are in dwords.
        pub const CB_BLEND1_CONTROL: Register<cb_blend1_control::Layout> =
            Register::defined(RegisterSpace::Context, 0x01e1);
        /// Typed field constants and layout marker for `CB_BLEND1_CONTROL`.
        pub mod cb_blend1_control {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::blend::{
                ALPHA_COMB_FCN, ALPHA_DESTBLEND, ALPHA_SRCBLEND, COLOR_COMB_FCN, COLOR_DESTBLEND,
                COLOR_SRCBLEND, DISABLE_ROP3, ENABLE, Layout, SEPARATE_ALPHA_BLEND,
            };
        }
        /// `CB_BLEND2_CONTROL` descriptor; addresses and offsets are in dwords.
        pub const CB_BLEND2_CONTROL: Register<cb_blend2_control::Layout> =
            Register::defined(RegisterSpace::Context, 0x01e2);
        /// Typed field constants and layout marker for `CB_BLEND2_CONTROL`.
        pub mod cb_blend2_control {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::blend::{
                ALPHA_COMB_FCN, ALPHA_DESTBLEND, ALPHA_SRCBLEND, COLOR_COMB_FCN, COLOR_DESTBLEND,
                COLOR_SRCBLEND, DISABLE_ROP3, ENABLE, Layout, SEPARATE_ALPHA_BLEND,
            };
        }
        /// `CB_BLEND3_CONTROL` descriptor; addresses and offsets are in dwords.
        pub const CB_BLEND3_CONTROL: Register<cb_blend3_control::Layout> =
            Register::defined(RegisterSpace::Context, 0x01e3);
        /// Typed field constants and layout marker for `CB_BLEND3_CONTROL`.
        pub mod cb_blend3_control {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::blend::{
                ALPHA_COMB_FCN, ALPHA_DESTBLEND, ALPHA_SRCBLEND, COLOR_COMB_FCN, COLOR_DESTBLEND,
                COLOR_SRCBLEND, DISABLE_ROP3, ENABLE, Layout, SEPARATE_ALPHA_BLEND,
            };
        }
        /// `CB_BLEND4_CONTROL` descriptor; addresses and offsets are in dwords.
        pub const CB_BLEND4_CONTROL: Register<cb_blend4_control::Layout> =
            Register::defined(RegisterSpace::Context, 0x01e4);
        /// Typed field constants and layout marker for `CB_BLEND4_CONTROL`.
        pub mod cb_blend4_control {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::blend::{
                ALPHA_COMB_FCN, ALPHA_DESTBLEND, ALPHA_SRCBLEND, COLOR_COMB_FCN, COLOR_DESTBLEND,
                COLOR_SRCBLEND, DISABLE_ROP3, ENABLE, Layout, SEPARATE_ALPHA_BLEND,
            };
        }
        /// `CB_BLEND5_CONTROL` descriptor; addresses and offsets are in dwords.
        pub const CB_BLEND5_CONTROL: Register<cb_blend5_control::Layout> =
            Register::defined(RegisterSpace::Context, 0x01e5);
        /// Typed field constants and layout marker for `CB_BLEND5_CONTROL`.
        pub mod cb_blend5_control {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::blend::{
                ALPHA_COMB_FCN, ALPHA_DESTBLEND, ALPHA_SRCBLEND, COLOR_COMB_FCN, COLOR_DESTBLEND,
                COLOR_SRCBLEND, DISABLE_ROP3, ENABLE, Layout, SEPARATE_ALPHA_BLEND,
            };
        }
        /// `CB_BLEND6_CONTROL` descriptor; addresses and offsets are in dwords.
        pub const CB_BLEND6_CONTROL: Register<cb_blend6_control::Layout> =
            Register::defined(RegisterSpace::Context, 0x01e6);
        /// Typed field constants and layout marker for `CB_BLEND6_CONTROL`.
        pub mod cb_blend6_control {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::blend::{
                ALPHA_COMB_FCN, ALPHA_DESTBLEND, ALPHA_SRCBLEND, COLOR_COMB_FCN, COLOR_DESTBLEND,
                COLOR_SRCBLEND, DISABLE_ROP3, ENABLE, Layout, SEPARATE_ALPHA_BLEND,
            };
        }
        /// `CB_BLEND7_CONTROL` descriptor; addresses and offsets are in dwords.
        pub const CB_BLEND7_CONTROL: Register<cb_blend7_control::Layout> =
            Register::defined(RegisterSpace::Context, 0x01e7);
        /// Typed field constants and layout marker for `CB_BLEND7_CONTROL`.
        pub mod cb_blend7_control {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::blend::{
                ALPHA_COMB_FCN, ALPHA_DESTBLEND, ALPHA_SRCBLEND, COLOR_COMB_FCN, COLOR_DESTBLEND,
                COLOR_SRCBLEND, DISABLE_ROP3, ENABLE, Layout, SEPARATE_ALPHA_BLEND,
            };
        }
        /// `VGT_DMA_BASE_HI` descriptor; addresses and offsets are in dwords.
        pub const VGT_DMA_BASE_HI: Register<vgt_dma_base_hi::Layout> =
            Register::defined(RegisterSpace::Context, 0x01f9);
        /// Typed field constants and layout marker for `VGT_DMA_BASE_HI`.
        pub mod vgt_dma_base_hi {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `VGT_DMA_BASE` descriptor; addresses and offsets are in dwords.
        pub const VGT_DMA_BASE: Register<vgt_dma_base::Layout> =
            Register::defined(RegisterSpace::Context, 0x01fa);
        /// Typed field constants and layout marker for `VGT_DMA_BASE`.
        pub mod vgt_dma_base {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `DB_DEPTH_CONTROL` descriptor; addresses and offsets are in dwords.
        pub const DB_DEPTH_CONTROL: Register<db_depth_control::Layout> =
            Register::defined(RegisterSpace::Context, 0x0200);
        /// Typed field constants and layout marker for `DB_DEPTH_CONTROL`.
        pub mod db_depth_control {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::depth::{
                BACKFACE_ENABLE, DEPTH_BOUNDS_ENABLE, DISABLE_COLOR_WRITES_ON_DEPTH_PASS,
                ENABLE_COLOR_WRITES_ON_DEPTH_FAIL, Layout, STENCIL_ENABLE, STENCILFUNC,
                STENCILFUNC_BF, Z_ENABLE, Z_WRITE_ENABLE, ZFUNC,
            };
        }
        /// `DB_EQAA` descriptor; addresses and offsets are in dwords.
        pub const DB_EQAA: Register<db_eqaa::Layout> =
            Register::defined(RegisterSpace::Context, 0x0201);
        /// Typed field constants and layout marker for `DB_EQAA`.
        pub mod db_eqaa {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `CB_COLOR_CONTROL` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR_CONTROL: Register<cb_color_control::Layout> =
            Register::defined(RegisterSpace::Context, 0x0202);
        /// Typed field constants and layout marker for `CB_COLOR_CONTROL`.
        pub mod cb_color_control {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::color_control::{DEGAMMA_ENABLE, Layout, MODE, ROP3};
        }
        /// `DB_SHADER_CONTROL` descriptor; addresses and offsets are in dwords.
        pub const DB_SHADER_CONTROL: Register<db_shader_control::Layout> =
            Register::defined(RegisterSpace::Context, 0x0203);
        /// Typed field constants and layout marker for `DB_SHADER_CONTROL`.
        pub mod db_shader_control {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::db_shader::{
                ALPHA_TO_MASK_DISABLE, CONSERVATIVE_Z_EXPORT, COVERAGE_TO_MASK_ENABLE,
                DEPTH_BEFORE_SHADER, EXEC_ON_HIER_FAIL, EXEC_ON_NOOP, KILL_ENABLE, Layout,
                MASK_EXPORT_ENABLE, STENCIL_OP_VAL_EXPORT_ENABLE, STENCIL_TEST_VAL_EXPORT_ENABLE,
                Z_EXPORT_ENABLE, Z_ORDER,
            };
        }
        /// `PA_CL_CLIP_CNTL` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_CLIP_CNTL: Register<pa_cl_clip_cntl::Layout> =
            Register::defined(RegisterSpace::Context, 0x0204);
        /// Typed field constants and layout marker for `PA_CL_CLIP_CNTL`.
        pub mod pa_cl_clip_cntl {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::clip::{
                BOUNDARY_EDGE_FLAG_ENA, CLIP_DISABLE, DIS_CLIP_ERR_DETECT, DX_CLIP_SPACE_DEF,
                DX_LINEAR_ATTR_CLIP_ENA, DX_RASTERIZATION_KILL, Layout, PS_UCP_MODE,
                PS_UCP_Y_SCALE_NEG, UCP_CULL_ONLY_ENA, UCP_ENA_0, UCP_ENA_1, UCP_ENA_2, UCP_ENA_3,
                UCP_ENA_4, UCP_ENA_5, VTE_VPORT_PROVOKE_DISABLE, VTX_KILL_OR, ZCLIP_FAR_DISABLE,
                ZCLIP_NEAR_DISABLE,
            };
        }
        /// `PA_SU_SC_MODE_CNTL` descriptor; addresses and offsets are in dwords.
        pub const PA_SU_SC_MODE_CNTL: Register<pa_su_sc_mode_cntl::Layout> =
            Register::defined(RegisterSpace::Context, 0x0205);
        /// Typed field constants and layout marker for `PA_SU_SC_MODE_CNTL`.
        pub mod pa_su_sc_mode_cntl {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::su_mode::{
                CULL_BACK, CULL_FRONT, FACE, Layout, MULTI_PRIM_IB_ENA, PERSP_CORR_DIS, POLY_MODE,
                POLY_OFFSET_BACK_ENABLE, POLY_OFFSET_FRONT_ENABLE, POLY_OFFSET_PARA_ENABLE,
                POLYMODE_BACK_PTYPE, POLYMODE_FRONT_PTYPE, PROVOKING_VTX_LAST,
                VTX_WINDOW_OFFSET_ENABLE,
            };
        }
        /// `PA_CL_VTE_CNTL` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VTE_CNTL: Register<pa_cl_vte_cntl::Layout> =
            Register::defined(RegisterSpace::Context, 0x0206);
        /// Typed field constants and layout marker for `PA_CL_VTE_CNTL`.
        pub mod pa_cl_vte_cntl {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::vte::{
                Layout, PERFCOUNTER_REF, VPORT_X_OFFSET_ENA, VPORT_X_SCALE_ENA, VPORT_Y_OFFSET_ENA,
                VPORT_Y_SCALE_ENA, VPORT_Z_OFFSET_ENA, VPORT_Z_SCALE_ENA, VTX_W0_FMT, VTX_XY_FMT,
                VTX_Z_FMT,
            };
        }
        /// `PA_CL_VS_OUT_CNTL` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_VS_OUT_CNTL: Register<pa_cl_vs_out_cntl::Layout> =
            Register::defined(RegisterSpace::Context, 0x0207);
        /// Typed field constants and layout marker for `PA_CL_VS_OUT_CNTL`.
        pub mod pa_cl_vs_out_cntl {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `PA_CL_NANINF_CNTL` descriptor; addresses and offsets are in dwords.
        pub const PA_CL_NANINF_CNTL: Register<pa_cl_naninf_cntl::Layout> =
            Register::defined(RegisterSpace::Context, 0x0208);
        /// Typed field constants and layout marker for `PA_CL_NANINF_CNTL`.
        pub mod pa_cl_naninf_cntl {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `VGT_OUTPUT_PATH_CNTL` descriptor; addresses and offsets are in dwords.
        pub const VGT_OUTPUT_PATH_CNTL: Register<vgt_output_path_cntl::Layout> =
            Register::defined(RegisterSpace::Context, 0x0284);
        /// Typed field constants and layout marker for `VGT_OUTPUT_PATH_CNTL`.
        pub mod vgt_output_path_cntl {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `VGT_HOS_MAX_TESS_LEVEL` descriptor; addresses and offsets are in dwords.
        pub const VGT_HOS_MAX_TESS_LEVEL: Register<vgt_hos_max_tess_level::Layout> =
            Register::defined(RegisterSpace::Context, 0x0286);
        /// Typed field constants and layout marker for `VGT_HOS_MAX_TESS_LEVEL`.
        pub mod vgt_hos_max_tess_level {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `VGT_HOS_MIN_TESS_LEVEL` descriptor; addresses and offsets are in dwords.
        pub const VGT_HOS_MIN_TESS_LEVEL: Register<vgt_hos_min_tess_level::Layout> =
            Register::defined(RegisterSpace::Context, 0x0287);
        /// Typed field constants and layout marker for `VGT_HOS_MIN_TESS_LEVEL`.
        pub mod vgt_hos_min_tess_level {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `VGT_GS_MODE` descriptor; addresses and offsets are in dwords.
        pub const VGT_GS_MODE: Register<vgt_gs_mode::Layout> =
            Register::defined(RegisterSpace::Context, 0x0290);
        /// Typed field constants and layout marker for `VGT_GS_MODE`.
        pub mod vgt_gs_mode {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `VGT_GS_ONCHIP_CNTL` descriptor; addresses and offsets are in dwords.
        pub const VGT_GS_ONCHIP_CNTL: Register<vgt_gs_onchip_cntl::Layout> =
            Register::defined(RegisterSpace::Context, 0x0291);
        /// Typed field constants and layout marker for `VGT_GS_ONCHIP_CNTL`.
        pub mod vgt_gs_onchip_cntl {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `VGT_GS_PER_ES` descriptor; addresses and offsets are in dwords.
        pub const VGT_GS_PER_ES: Register<vgt_gs_per_es::Layout> =
            Register::defined(RegisterSpace::Context, 0x0295);
        /// Typed field constants and layout marker for `VGT_GS_PER_ES`.
        pub mod vgt_gs_per_es {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `VGT_GS_PER_VS` descriptor; addresses and offsets are in dwords.
        pub const VGT_GS_PER_VS: Register<vgt_gs_per_vs::Layout> =
            Register::defined(RegisterSpace::Context, 0x0297);
        /// Typed field constants and layout marker for `VGT_GS_PER_VS`.
        pub mod vgt_gs_per_vs {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `VGT_GS_OUT_PRIM_TYPE` descriptor; addresses and offsets are in dwords.
        pub const VGT_GS_OUT_PRIM_TYPE: Register<vgt_gs_out_prim_type::Layout> =
            Register::defined(RegisterSpace::Context, 0x029b);
        /// Typed field constants and layout marker for `VGT_GS_OUT_PRIM_TYPE`.
        pub mod vgt_gs_out_prim_type {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `VGT_DMA_INDEX_TYPE` descriptor; addresses and offsets are in dwords.
        pub const VGT_DMA_INDEX_TYPE: Register<vgt_dma_index_type::Layout> =
            Register::defined(RegisterSpace::Context, 0x029f);
        /// Typed field constants and layout marker for `VGT_DMA_INDEX_TYPE`.
        pub mod vgt_dma_index_type {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::dma_index::{INDEX_TYPE, Layout, SWAP_MODE};
        }
        /// `VGT_PRIMITIVEID_EN` descriptor; addresses and offsets are in dwords.
        pub const VGT_PRIMITIVEID_EN: Register<vgt_primitiveid_en::Layout> =
            Register::defined(RegisterSpace::Context, 0x02a1);
        /// Typed field constants and layout marker for `VGT_PRIMITIVEID_EN`.
        pub mod vgt_primitiveid_en {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `VGT_MULTI_PRIM_IB_RESET_EN` descriptor; addresses and offsets are in dwords.
        pub const VGT_MULTI_PRIM_IB_RESET_EN: Register<vgt_multi_prim_ib_reset_en::Layout> =
            Register::defined(RegisterSpace::Context, 0x02a5);
        /// Typed field constants and layout marker for `VGT_MULTI_PRIM_IB_RESET_EN`.
        pub mod vgt_multi_prim_ib_reset_en {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `VGT_INSTANCE_STEP_RATE_0` descriptor; addresses and offsets are in dwords.
        pub const VGT_INSTANCE_STEP_RATE_0: Register<vgt_instance_step_rate_0::Layout> =
            Register::defined(RegisterSpace::Context, 0x02a8);
        /// Typed field constants and layout marker for `VGT_INSTANCE_STEP_RATE_0`.
        pub mod vgt_instance_step_rate_0 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `VGT_INSTANCE_STEP_RATE_1` descriptor; addresses and offsets are in dwords.
        pub const VGT_INSTANCE_STEP_RATE_1: Register<vgt_instance_step_rate_1::Layout> =
            Register::defined(RegisterSpace::Context, 0x02a9);
        /// Typed field constants and layout marker for `VGT_INSTANCE_STEP_RATE_1`.
        pub mod vgt_instance_step_rate_1 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `IA_MULTI_VGT_PARAM` descriptor; addresses and offsets are in dwords.
        pub const IA_MULTI_VGT_PARAM: Register<ia_multi_vgt_param::Layout> =
            Register::defined(RegisterSpace::Context, 0x02aa);
        /// Typed field constants and layout marker for `IA_MULTI_VGT_PARAM`.
        pub mod ia_multi_vgt_param {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::multi_vgt::{
                Layout, PARTIAL_ES_WAVE_ON, PARTIAL_VS_WAVE_ON, PRIMGROUP_SIZE, SWITCH_ON_EOI,
                SWITCH_ON_EOP, WD_SWITCH_ON_EOP,
            };
        }
        /// `VGT_REUSE_OFF` descriptor; addresses and offsets are in dwords.
        pub const VGT_REUSE_OFF: Register<vgt_reuse_off::Layout> =
            Register::defined(RegisterSpace::Context, 0x02ad);
        /// Typed field constants and layout marker for `VGT_REUSE_OFF`.
        pub mod vgt_reuse_off {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `VGT_GS_MAX_VERT_OUT` descriptor; addresses and offsets are in dwords.
        pub const VGT_GS_MAX_VERT_OUT: Register<vgt_gs_max_vert_out::Layout> =
            Register::defined(RegisterSpace::Context, 0x02ce);
        /// Typed field constants and layout marker for `VGT_GS_MAX_VERT_OUT`.
        pub mod vgt_gs_max_vert_out {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `VGT_SHADER_STAGES_EN` descriptor; addresses and offsets are in dwords.
        pub const VGT_SHADER_STAGES_EN: Register<vgt_shader_stages_en::Layout> =
            Register::defined(RegisterSpace::Context, 0x02d5);
        /// Typed field constants and layout marker for `VGT_SHADER_STAGES_EN`.
        pub mod vgt_shader_stages_en {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::stages::{
                DYNAMIC_HS, ES_EN, GS_EN, HS_EN, LS_EN, Layout, VS_EN,
            };
        }
        /// `VGT_LS_HS_CONFIG` descriptor; addresses and offsets are in dwords.
        pub const VGT_LS_HS_CONFIG: Register<vgt_ls_hs_config::Layout> =
            Register::defined(RegisterSpace::Context, 0x02d6);
        /// Typed field constants and layout marker for `VGT_LS_HS_CONFIG`.
        pub mod vgt_ls_hs_config {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::ls_hs::{
                HS_NUM_INPUT_CP, HS_NUM_OUTPUT_CP, Layout, NUM_PATCHES,
            };
        }
        /// `VGT_GS_VERT_ITEMSIZE` descriptor; addresses and offsets are in dwords.
        pub const VGT_GS_VERT_ITEMSIZE: Register<vgt_gs_vert_itemsize::Layout> =
            Register::defined(RegisterSpace::Context, 0x02d7);
        /// Typed field constants and layout marker for `VGT_GS_VERT_ITEMSIZE`.
        pub mod vgt_gs_vert_itemsize {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `VGT_TF_PARAM` descriptor; addresses and offsets are in dwords.
        pub const VGT_TF_PARAM: Register<vgt_tf_param::Layout> =
            Register::defined(RegisterSpace::Context, 0x02db);
        /// Typed field constants and layout marker for `VGT_TF_PARAM`.
        pub mod vgt_tf_param {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::tf::{Layout, PARTITIONING, TOPOLOGY, TYPE};
        }
        /// `CB_COLOR0_BASE` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR0_BASE: Register<cb_color0_base::Layout> =
            Register::defined(RegisterSpace::Context, 0x0318);
        /// Typed field constants and layout marker for `CB_COLOR0_BASE`.
        pub mod cb_color0_base {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `CB_COLOR0_PITCH` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR0_PITCH: Register<cb_color0_pitch::Layout> =
            Register::defined(RegisterSpace::Context, 0x0319);
        /// Typed field constants and layout marker for `CB_COLOR0_PITCH`.
        pub mod cb_color0_pitch {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::pitch::{FMASK_TILE_MAX, Layout, TILE_MAX};
        }
        /// `CB_COLOR0_SLICE` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR0_SLICE: Register<cb_color0_slice::Layout> =
            Register::defined(RegisterSpace::Context, 0x031a);
        /// Typed field constants and layout marker for `CB_COLOR0_SLICE`.
        pub mod cb_color0_slice {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::slice::{Layout, TILE_MAX};
        }
        /// `CB_COLOR0_VIEW` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR0_VIEW: Register<cb_color0_view::Layout> =
            Register::defined(RegisterSpace::Context, 0x031b);
        /// Typed field constants and layout marker for `CB_COLOR0_VIEW`.
        pub mod cb_color0_view {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::view::{Layout, SLICE_MAX, SLICE_START};
        }
        /// `CB_COLOR0_INFO` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR0_INFO: Register<cb_color0_info::Layout> =
            Register::defined(RegisterSpace::Context, 0x031c);
        /// Typed field constants and layout marker for `CB_COLOR0_INFO`.
        pub mod cb_color0_info {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::color_info::{
                BLEND_BYPASS, BLEND_CLAMP, BLEND_OPT_DISCARD_PIXEL, BLEND_OPT_DONT_RD_DST,
                CMASK_IS_LINEAR, COMP_SWAP, COMPRESSION, ENDIAN, FAST_CLEAR,
                FMASK_COMPRESSION_DISABLE, FORMAT, LINEAR_GENERAL, Layout, NUMBER_TYPE, ROUND_MODE,
                SIMPLE_FLOAT,
            };
        }
        /// `CB_COLOR0_ATTRIB` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR0_ATTRIB: Register<cb_color0_attrib::Layout> =
            Register::defined(RegisterSpace::Context, 0x031d);
        /// Typed field constants and layout marker for `CB_COLOR0_ATTRIB`.
        pub mod cb_color0_attrib {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::color_attrib::{
                FMASK_BANK_HEIGHT, FMASK_TILE_MODE_INDEX, FORCE_DST_ALPHA_1, Layout, NUM_FRAGMENTS,
                NUM_SAMPLES, TILE_MODE_INDEX,
            };
        }
        /// `CB_COLOR0_CMASK` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR0_CMASK: Register<cb_color0_cmask::Layout> =
            Register::defined(RegisterSpace::Context, 0x031f);
        /// Typed field constants and layout marker for `CB_COLOR0_CMASK`.
        pub mod cb_color0_cmask {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `CB_COLOR0_CMASK_SLICE` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR0_CMASK_SLICE: Register<cb_color0_cmask_slice::Layout> =
            Register::defined(RegisterSpace::Context, 0x0320);
        /// Typed field constants and layout marker for `CB_COLOR0_CMASK_SLICE`.
        pub mod cb_color0_cmask_slice {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::cmask_slice::{Layout, TILE_MAX};
        }
        /// `CB_COLOR0_FMASK` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR0_FMASK: Register<cb_color0_fmask::Layout> =
            Register::defined(RegisterSpace::Context, 0x0321);
        /// Typed field constants and layout marker for `CB_COLOR0_FMASK`.
        pub mod cb_color0_fmask {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `CB_COLOR0_FMASK_SLICE` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR0_FMASK_SLICE: Register<cb_color0_fmask_slice::Layout> =
            Register::defined(RegisterSpace::Context, 0x0322);
        /// Typed field constants and layout marker for `CB_COLOR0_FMASK_SLICE`.
        pub mod cb_color0_fmask_slice {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::slice::{Layout, TILE_MAX};
        }
        /// `CB_COLOR0_CLEAR_WORD0` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR0_CLEAR_WORD0: Register<cb_color0_clear_word0::Layout> =
            Register::defined(RegisterSpace::Context, 0x0323);
        /// Typed field constants and layout marker for `CB_COLOR0_CLEAR_WORD0`.
        pub mod cb_color0_clear_word0 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `CB_COLOR0_CLEAR_WORD1` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR0_CLEAR_WORD1: Register<cb_color0_clear_word1::Layout> =
            Register::defined(RegisterSpace::Context, 0x0324);
        /// Typed field constants and layout marker for `CB_COLOR0_CLEAR_WORD1`.
        pub mod cb_color0_clear_word1 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `CB_COLOR1_BASE` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR1_BASE: Register<cb_color1_base::Layout> =
            Register::defined(RegisterSpace::Context, 0x0327);
        /// Typed field constants and layout marker for `CB_COLOR1_BASE`.
        pub mod cb_color1_base {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `CB_COLOR1_PITCH` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR1_PITCH: Register<cb_color1_pitch::Layout> =
            Register::defined(RegisterSpace::Context, 0x0328);
        /// Typed field constants and layout marker for `CB_COLOR1_PITCH`.
        pub mod cb_color1_pitch {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::pitch::{FMASK_TILE_MAX, Layout, TILE_MAX};
        }
        /// `CB_COLOR1_SLICE` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR1_SLICE: Register<cb_color1_slice::Layout> =
            Register::defined(RegisterSpace::Context, 0x0329);
        /// Typed field constants and layout marker for `CB_COLOR1_SLICE`.
        pub mod cb_color1_slice {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::slice::{Layout, TILE_MAX};
        }
        /// `CB_COLOR1_VIEW` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR1_VIEW: Register<cb_color1_view::Layout> =
            Register::defined(RegisterSpace::Context, 0x032a);
        /// Typed field constants and layout marker for `CB_COLOR1_VIEW`.
        pub mod cb_color1_view {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::view::{Layout, SLICE_MAX, SLICE_START};
        }
        /// `CB_COLOR1_INFO` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR1_INFO: Register<cb_color1_info::Layout> =
            Register::defined(RegisterSpace::Context, 0x032b);
        /// Typed field constants and layout marker for `CB_COLOR1_INFO`.
        pub mod cb_color1_info {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::color_info::{
                BLEND_BYPASS, BLEND_CLAMP, BLEND_OPT_DISCARD_PIXEL, BLEND_OPT_DONT_RD_DST,
                CMASK_IS_LINEAR, COMP_SWAP, COMPRESSION, ENDIAN, FAST_CLEAR,
                FMASK_COMPRESSION_DISABLE, FORMAT, LINEAR_GENERAL, Layout, NUMBER_TYPE, ROUND_MODE,
                SIMPLE_FLOAT,
            };
        }
        /// `CB_COLOR1_ATTRIB` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR1_ATTRIB: Register<cb_color1_attrib::Layout> =
            Register::defined(RegisterSpace::Context, 0x032c);
        /// Typed field constants and layout marker for `CB_COLOR1_ATTRIB`.
        pub mod cb_color1_attrib {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::color_attrib::{
                FMASK_BANK_HEIGHT, FMASK_TILE_MODE_INDEX, FORCE_DST_ALPHA_1, Layout, NUM_FRAGMENTS,
                NUM_SAMPLES, TILE_MODE_INDEX,
            };
        }
        /// `CB_COLOR1_CMASK` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR1_CMASK: Register<cb_color1_cmask::Layout> =
            Register::defined(RegisterSpace::Context, 0x032e);
        /// Typed field constants and layout marker for `CB_COLOR1_CMASK`.
        pub mod cb_color1_cmask {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `CB_COLOR1_CMASK_SLICE` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR1_CMASK_SLICE: Register<cb_color1_cmask_slice::Layout> =
            Register::defined(RegisterSpace::Context, 0x032f);
        /// Typed field constants and layout marker for `CB_COLOR1_CMASK_SLICE`.
        pub mod cb_color1_cmask_slice {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::cmask_slice::{Layout, TILE_MAX};
        }
        /// `CB_COLOR1_FMASK` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR1_FMASK: Register<cb_color1_fmask::Layout> =
            Register::defined(RegisterSpace::Context, 0x0330);
        /// Typed field constants and layout marker for `CB_COLOR1_FMASK`.
        pub mod cb_color1_fmask {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `CB_COLOR1_FMASK_SLICE` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR1_FMASK_SLICE: Register<cb_color1_fmask_slice::Layout> =
            Register::defined(RegisterSpace::Context, 0x0331);
        /// Typed field constants and layout marker for `CB_COLOR1_FMASK_SLICE`.
        pub mod cb_color1_fmask_slice {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::slice::{Layout, TILE_MAX};
        }
        /// `CB_COLOR1_CLEAR_WORD0` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR1_CLEAR_WORD0: Register<cb_color1_clear_word0::Layout> =
            Register::defined(RegisterSpace::Context, 0x0332);
        /// Typed field constants and layout marker for `CB_COLOR1_CLEAR_WORD0`.
        pub mod cb_color1_clear_word0 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `CB_COLOR1_CLEAR_WORD1` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR1_CLEAR_WORD1: Register<cb_color1_clear_word1::Layout> =
            Register::defined(RegisterSpace::Context, 0x0333);
        /// Typed field constants and layout marker for `CB_COLOR1_CLEAR_WORD1`.
        pub mod cb_color1_clear_word1 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `CB_COLOR2_BASE` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR2_BASE: Register<cb_color2_base::Layout> =
            Register::defined(RegisterSpace::Context, 0x0336);
        /// Typed field constants and layout marker for `CB_COLOR2_BASE`.
        pub mod cb_color2_base {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `CB_COLOR2_PITCH` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR2_PITCH: Register<cb_color2_pitch::Layout> =
            Register::defined(RegisterSpace::Context, 0x0337);
        /// Typed field constants and layout marker for `CB_COLOR2_PITCH`.
        pub mod cb_color2_pitch {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::pitch::{FMASK_TILE_MAX, Layout, TILE_MAX};
        }
        /// `CB_COLOR2_SLICE` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR2_SLICE: Register<cb_color2_slice::Layout> =
            Register::defined(RegisterSpace::Context, 0x0338);
        /// Typed field constants and layout marker for `CB_COLOR2_SLICE`.
        pub mod cb_color2_slice {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::slice::{Layout, TILE_MAX};
        }
        /// `CB_COLOR2_VIEW` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR2_VIEW: Register<cb_color2_view::Layout> =
            Register::defined(RegisterSpace::Context, 0x0339);
        /// Typed field constants and layout marker for `CB_COLOR2_VIEW`.
        pub mod cb_color2_view {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::view::{Layout, SLICE_MAX, SLICE_START};
        }
        /// `CB_COLOR2_INFO` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR2_INFO: Register<cb_color2_info::Layout> =
            Register::defined(RegisterSpace::Context, 0x033a);
        /// Typed field constants and layout marker for `CB_COLOR2_INFO`.
        pub mod cb_color2_info {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::color_info::{
                BLEND_BYPASS, BLEND_CLAMP, BLEND_OPT_DISCARD_PIXEL, BLEND_OPT_DONT_RD_DST,
                CMASK_IS_LINEAR, COMP_SWAP, COMPRESSION, ENDIAN, FAST_CLEAR,
                FMASK_COMPRESSION_DISABLE, FORMAT, LINEAR_GENERAL, Layout, NUMBER_TYPE, ROUND_MODE,
                SIMPLE_FLOAT,
            };
        }
        /// `CB_COLOR2_ATTRIB` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR2_ATTRIB: Register<cb_color2_attrib::Layout> =
            Register::defined(RegisterSpace::Context, 0x033b);
        /// Typed field constants and layout marker for `CB_COLOR2_ATTRIB`.
        pub mod cb_color2_attrib {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::color_attrib::{
                FMASK_BANK_HEIGHT, FMASK_TILE_MODE_INDEX, FORCE_DST_ALPHA_1, Layout, NUM_FRAGMENTS,
                NUM_SAMPLES, TILE_MODE_INDEX,
            };
        }
        /// `CB_COLOR2_CMASK` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR2_CMASK: Register<cb_color2_cmask::Layout> =
            Register::defined(RegisterSpace::Context, 0x033d);
        /// Typed field constants and layout marker for `CB_COLOR2_CMASK`.
        pub mod cb_color2_cmask {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `CB_COLOR2_CMASK_SLICE` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR2_CMASK_SLICE: Register<cb_color2_cmask_slice::Layout> =
            Register::defined(RegisterSpace::Context, 0x033e);
        /// Typed field constants and layout marker for `CB_COLOR2_CMASK_SLICE`.
        pub mod cb_color2_cmask_slice {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::cmask_slice::{Layout, TILE_MAX};
        }
        /// `CB_COLOR2_FMASK` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR2_FMASK: Register<cb_color2_fmask::Layout> =
            Register::defined(RegisterSpace::Context, 0x033f);
        /// Typed field constants and layout marker for `CB_COLOR2_FMASK`.
        pub mod cb_color2_fmask {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `CB_COLOR2_FMASK_SLICE` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR2_FMASK_SLICE: Register<cb_color2_fmask_slice::Layout> =
            Register::defined(RegisterSpace::Context, 0x0340);
        /// Typed field constants and layout marker for `CB_COLOR2_FMASK_SLICE`.
        pub mod cb_color2_fmask_slice {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::slice::{Layout, TILE_MAX};
        }
        /// `CB_COLOR2_CLEAR_WORD0` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR2_CLEAR_WORD0: Register<cb_color2_clear_word0::Layout> =
            Register::defined(RegisterSpace::Context, 0x0341);
        /// Typed field constants and layout marker for `CB_COLOR2_CLEAR_WORD0`.
        pub mod cb_color2_clear_word0 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `CB_COLOR2_CLEAR_WORD1` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR2_CLEAR_WORD1: Register<cb_color2_clear_word1::Layout> =
            Register::defined(RegisterSpace::Context, 0x0342);
        /// Typed field constants and layout marker for `CB_COLOR2_CLEAR_WORD1`.
        pub mod cb_color2_clear_word1 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `CB_COLOR3_BASE` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR3_BASE: Register<cb_color3_base::Layout> =
            Register::defined(RegisterSpace::Context, 0x0345);
        /// Typed field constants and layout marker for `CB_COLOR3_BASE`.
        pub mod cb_color3_base {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `CB_COLOR3_PITCH` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR3_PITCH: Register<cb_color3_pitch::Layout> =
            Register::defined(RegisterSpace::Context, 0x0346);
        /// Typed field constants and layout marker for `CB_COLOR3_PITCH`.
        pub mod cb_color3_pitch {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::pitch::{FMASK_TILE_MAX, Layout, TILE_MAX};
        }
        /// `CB_COLOR3_SLICE` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR3_SLICE: Register<cb_color3_slice::Layout> =
            Register::defined(RegisterSpace::Context, 0x0347);
        /// Typed field constants and layout marker for `CB_COLOR3_SLICE`.
        pub mod cb_color3_slice {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::slice::{Layout, TILE_MAX};
        }
        /// `CB_COLOR3_VIEW` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR3_VIEW: Register<cb_color3_view::Layout> =
            Register::defined(RegisterSpace::Context, 0x0348);
        /// Typed field constants and layout marker for `CB_COLOR3_VIEW`.
        pub mod cb_color3_view {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::view::{Layout, SLICE_MAX, SLICE_START};
        }
        /// `CB_COLOR3_INFO` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR3_INFO: Register<cb_color3_info::Layout> =
            Register::defined(RegisterSpace::Context, 0x0349);
        /// Typed field constants and layout marker for `CB_COLOR3_INFO`.
        pub mod cb_color3_info {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::color_info::{
                BLEND_BYPASS, BLEND_CLAMP, BLEND_OPT_DISCARD_PIXEL, BLEND_OPT_DONT_RD_DST,
                CMASK_IS_LINEAR, COMP_SWAP, COMPRESSION, ENDIAN, FAST_CLEAR,
                FMASK_COMPRESSION_DISABLE, FORMAT, LINEAR_GENERAL, Layout, NUMBER_TYPE, ROUND_MODE,
                SIMPLE_FLOAT,
            };
        }
        /// `CB_COLOR3_ATTRIB` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR3_ATTRIB: Register<cb_color3_attrib::Layout> =
            Register::defined(RegisterSpace::Context, 0x034a);
        /// Typed field constants and layout marker for `CB_COLOR3_ATTRIB`.
        pub mod cb_color3_attrib {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::color_attrib::{
                FMASK_BANK_HEIGHT, FMASK_TILE_MODE_INDEX, FORCE_DST_ALPHA_1, Layout, NUM_FRAGMENTS,
                NUM_SAMPLES, TILE_MODE_INDEX,
            };
        }
        /// `CB_COLOR3_CMASK` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR3_CMASK: Register<cb_color3_cmask::Layout> =
            Register::defined(RegisterSpace::Context, 0x034c);
        /// Typed field constants and layout marker for `CB_COLOR3_CMASK`.
        pub mod cb_color3_cmask {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `CB_COLOR3_CMASK_SLICE` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR3_CMASK_SLICE: Register<cb_color3_cmask_slice::Layout> =
            Register::defined(RegisterSpace::Context, 0x034d);
        /// Typed field constants and layout marker for `CB_COLOR3_CMASK_SLICE`.
        pub mod cb_color3_cmask_slice {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::cmask_slice::{Layout, TILE_MAX};
        }
        /// `CB_COLOR3_FMASK` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR3_FMASK: Register<cb_color3_fmask::Layout> =
            Register::defined(RegisterSpace::Context, 0x034e);
        /// Typed field constants and layout marker for `CB_COLOR3_FMASK`.
        pub mod cb_color3_fmask {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `CB_COLOR3_FMASK_SLICE` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR3_FMASK_SLICE: Register<cb_color3_fmask_slice::Layout> =
            Register::defined(RegisterSpace::Context, 0x034f);
        /// Typed field constants and layout marker for `CB_COLOR3_FMASK_SLICE`.
        pub mod cb_color3_fmask_slice {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::slice::{Layout, TILE_MAX};
        }
        /// `CB_COLOR3_CLEAR_WORD0` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR3_CLEAR_WORD0: Register<cb_color3_clear_word0::Layout> =
            Register::defined(RegisterSpace::Context, 0x0350);
        /// Typed field constants and layout marker for `CB_COLOR3_CLEAR_WORD0`.
        pub mod cb_color3_clear_word0 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `CB_COLOR3_CLEAR_WORD1` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR3_CLEAR_WORD1: Register<cb_color3_clear_word1::Layout> =
            Register::defined(RegisterSpace::Context, 0x0351);
        /// Typed field constants and layout marker for `CB_COLOR3_CLEAR_WORD1`.
        pub mod cb_color3_clear_word1 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `CB_COLOR4_BASE` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR4_BASE: Register<cb_color4_base::Layout> =
            Register::defined(RegisterSpace::Context, 0x0354);
        /// Typed field constants and layout marker for `CB_COLOR4_BASE`.
        pub mod cb_color4_base {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `CB_COLOR4_PITCH` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR4_PITCH: Register<cb_color4_pitch::Layout> =
            Register::defined(RegisterSpace::Context, 0x0355);
        /// Typed field constants and layout marker for `CB_COLOR4_PITCH`.
        pub mod cb_color4_pitch {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::pitch::{FMASK_TILE_MAX, Layout, TILE_MAX};
        }
        /// `CB_COLOR4_SLICE` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR4_SLICE: Register<cb_color4_slice::Layout> =
            Register::defined(RegisterSpace::Context, 0x0356);
        /// Typed field constants and layout marker for `CB_COLOR4_SLICE`.
        pub mod cb_color4_slice {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::slice::{Layout, TILE_MAX};
        }
        /// `CB_COLOR4_VIEW` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR4_VIEW: Register<cb_color4_view::Layout> =
            Register::defined(RegisterSpace::Context, 0x0357);
        /// Typed field constants and layout marker for `CB_COLOR4_VIEW`.
        pub mod cb_color4_view {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::view::{Layout, SLICE_MAX, SLICE_START};
        }
        /// `CB_COLOR4_INFO` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR4_INFO: Register<cb_color4_info::Layout> =
            Register::defined(RegisterSpace::Context, 0x0358);
        /// Typed field constants and layout marker for `CB_COLOR4_INFO`.
        pub mod cb_color4_info {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::color_info::{
                BLEND_BYPASS, BLEND_CLAMP, BLEND_OPT_DISCARD_PIXEL, BLEND_OPT_DONT_RD_DST,
                CMASK_IS_LINEAR, COMP_SWAP, COMPRESSION, ENDIAN, FAST_CLEAR,
                FMASK_COMPRESSION_DISABLE, FORMAT, LINEAR_GENERAL, Layout, NUMBER_TYPE, ROUND_MODE,
                SIMPLE_FLOAT,
            };
        }
        /// `CB_COLOR4_ATTRIB` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR4_ATTRIB: Register<cb_color4_attrib::Layout> =
            Register::defined(RegisterSpace::Context, 0x0359);
        /// Typed field constants and layout marker for `CB_COLOR4_ATTRIB`.
        pub mod cb_color4_attrib {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::color_attrib::{
                FMASK_BANK_HEIGHT, FMASK_TILE_MODE_INDEX, FORCE_DST_ALPHA_1, Layout, NUM_FRAGMENTS,
                NUM_SAMPLES, TILE_MODE_INDEX,
            };
        }
        /// `CB_COLOR4_CMASK` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR4_CMASK: Register<cb_color4_cmask::Layout> =
            Register::defined(RegisterSpace::Context, 0x035b);
        /// Typed field constants and layout marker for `CB_COLOR4_CMASK`.
        pub mod cb_color4_cmask {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `CB_COLOR4_CMASK_SLICE` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR4_CMASK_SLICE: Register<cb_color4_cmask_slice::Layout> =
            Register::defined(RegisterSpace::Context, 0x035c);
        /// Typed field constants and layout marker for `CB_COLOR4_CMASK_SLICE`.
        pub mod cb_color4_cmask_slice {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::cmask_slice::{Layout, TILE_MAX};
        }
        /// `CB_COLOR4_FMASK` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR4_FMASK: Register<cb_color4_fmask::Layout> =
            Register::defined(RegisterSpace::Context, 0x035d);
        /// Typed field constants and layout marker for `CB_COLOR4_FMASK`.
        pub mod cb_color4_fmask {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `CB_COLOR4_FMASK_SLICE` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR4_FMASK_SLICE: Register<cb_color4_fmask_slice::Layout> =
            Register::defined(RegisterSpace::Context, 0x035e);
        /// Typed field constants and layout marker for `CB_COLOR4_FMASK_SLICE`.
        pub mod cb_color4_fmask_slice {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::slice::{Layout, TILE_MAX};
        }
        /// `CB_COLOR4_CLEAR_WORD0` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR4_CLEAR_WORD0: Register<cb_color4_clear_word0::Layout> =
            Register::defined(RegisterSpace::Context, 0x035f);
        /// Typed field constants and layout marker for `CB_COLOR4_CLEAR_WORD0`.
        pub mod cb_color4_clear_word0 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `CB_COLOR4_CLEAR_WORD1` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR4_CLEAR_WORD1: Register<cb_color4_clear_word1::Layout> =
            Register::defined(RegisterSpace::Context, 0x0360);
        /// Typed field constants and layout marker for `CB_COLOR4_CLEAR_WORD1`.
        pub mod cb_color4_clear_word1 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `CB_COLOR5_BASE` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR5_BASE: Register<cb_color5_base::Layout> =
            Register::defined(RegisterSpace::Context, 0x0363);
        /// Typed field constants and layout marker for `CB_COLOR5_BASE`.
        pub mod cb_color5_base {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `CB_COLOR5_PITCH` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR5_PITCH: Register<cb_color5_pitch::Layout> =
            Register::defined(RegisterSpace::Context, 0x0364);
        /// Typed field constants and layout marker for `CB_COLOR5_PITCH`.
        pub mod cb_color5_pitch {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::pitch::{FMASK_TILE_MAX, Layout, TILE_MAX};
        }
        /// `CB_COLOR5_SLICE` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR5_SLICE: Register<cb_color5_slice::Layout> =
            Register::defined(RegisterSpace::Context, 0x0365);
        /// Typed field constants and layout marker for `CB_COLOR5_SLICE`.
        pub mod cb_color5_slice {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::slice::{Layout, TILE_MAX};
        }
        /// `CB_COLOR5_VIEW` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR5_VIEW: Register<cb_color5_view::Layout> =
            Register::defined(RegisterSpace::Context, 0x0366);
        /// Typed field constants and layout marker for `CB_COLOR5_VIEW`.
        pub mod cb_color5_view {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::view::{Layout, SLICE_MAX, SLICE_START};
        }
        /// `CB_COLOR5_INFO` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR5_INFO: Register<cb_color5_info::Layout> =
            Register::defined(RegisterSpace::Context, 0x0367);
        /// Typed field constants and layout marker for `CB_COLOR5_INFO`.
        pub mod cb_color5_info {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::color_info::{
                BLEND_BYPASS, BLEND_CLAMP, BLEND_OPT_DISCARD_PIXEL, BLEND_OPT_DONT_RD_DST,
                CMASK_IS_LINEAR, COMP_SWAP, COMPRESSION, ENDIAN, FAST_CLEAR,
                FMASK_COMPRESSION_DISABLE, FORMAT, LINEAR_GENERAL, Layout, NUMBER_TYPE, ROUND_MODE,
                SIMPLE_FLOAT,
            };
        }
        /// `CB_COLOR5_ATTRIB` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR5_ATTRIB: Register<cb_color5_attrib::Layout> =
            Register::defined(RegisterSpace::Context, 0x0368);
        /// Typed field constants and layout marker for `CB_COLOR5_ATTRIB`.
        pub mod cb_color5_attrib {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::color_attrib::{
                FMASK_BANK_HEIGHT, FMASK_TILE_MODE_INDEX, FORCE_DST_ALPHA_1, Layout, NUM_FRAGMENTS,
                NUM_SAMPLES, TILE_MODE_INDEX,
            };
        }
        /// `CB_COLOR5_CMASK` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR5_CMASK: Register<cb_color5_cmask::Layout> =
            Register::defined(RegisterSpace::Context, 0x036a);
        /// Typed field constants and layout marker for `CB_COLOR5_CMASK`.
        pub mod cb_color5_cmask {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `CB_COLOR5_CMASK_SLICE` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR5_CMASK_SLICE: Register<cb_color5_cmask_slice::Layout> =
            Register::defined(RegisterSpace::Context, 0x036b);
        /// Typed field constants and layout marker for `CB_COLOR5_CMASK_SLICE`.
        pub mod cb_color5_cmask_slice {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::cmask_slice::{Layout, TILE_MAX};
        }
        /// `CB_COLOR5_FMASK` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR5_FMASK: Register<cb_color5_fmask::Layout> =
            Register::defined(RegisterSpace::Context, 0x036c);
        /// Typed field constants and layout marker for `CB_COLOR5_FMASK`.
        pub mod cb_color5_fmask {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `CB_COLOR5_FMASK_SLICE` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR5_FMASK_SLICE: Register<cb_color5_fmask_slice::Layout> =
            Register::defined(RegisterSpace::Context, 0x036d);
        /// Typed field constants and layout marker for `CB_COLOR5_FMASK_SLICE`.
        pub mod cb_color5_fmask_slice {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::slice::{Layout, TILE_MAX};
        }
        /// `CB_COLOR5_CLEAR_WORD0` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR5_CLEAR_WORD0: Register<cb_color5_clear_word0::Layout> =
            Register::defined(RegisterSpace::Context, 0x036e);
        /// Typed field constants and layout marker for `CB_COLOR5_CLEAR_WORD0`.
        pub mod cb_color5_clear_word0 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `CB_COLOR5_CLEAR_WORD1` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR5_CLEAR_WORD1: Register<cb_color5_clear_word1::Layout> =
            Register::defined(RegisterSpace::Context, 0x036f);
        /// Typed field constants and layout marker for `CB_COLOR5_CLEAR_WORD1`.
        pub mod cb_color5_clear_word1 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `CB_COLOR6_BASE` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR6_BASE: Register<cb_color6_base::Layout> =
            Register::defined(RegisterSpace::Context, 0x0372);
        /// Typed field constants and layout marker for `CB_COLOR6_BASE`.
        pub mod cb_color6_base {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `CB_COLOR6_PITCH` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR6_PITCH: Register<cb_color6_pitch::Layout> =
            Register::defined(RegisterSpace::Context, 0x0373);
        /// Typed field constants and layout marker for `CB_COLOR6_PITCH`.
        pub mod cb_color6_pitch {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::pitch::{FMASK_TILE_MAX, Layout, TILE_MAX};
        }
        /// `CB_COLOR6_SLICE` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR6_SLICE: Register<cb_color6_slice::Layout> =
            Register::defined(RegisterSpace::Context, 0x0374);
        /// Typed field constants and layout marker for `CB_COLOR6_SLICE`.
        pub mod cb_color6_slice {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::slice::{Layout, TILE_MAX};
        }
        /// `CB_COLOR6_VIEW` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR6_VIEW: Register<cb_color6_view::Layout> =
            Register::defined(RegisterSpace::Context, 0x0375);
        /// Typed field constants and layout marker for `CB_COLOR6_VIEW`.
        pub mod cb_color6_view {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::view::{Layout, SLICE_MAX, SLICE_START};
        }
        /// `CB_COLOR6_INFO` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR6_INFO: Register<cb_color6_info::Layout> =
            Register::defined(RegisterSpace::Context, 0x0376);
        /// Typed field constants and layout marker for `CB_COLOR6_INFO`.
        pub mod cb_color6_info {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::color_info::{
                BLEND_BYPASS, BLEND_CLAMP, BLEND_OPT_DISCARD_PIXEL, BLEND_OPT_DONT_RD_DST,
                CMASK_IS_LINEAR, COMP_SWAP, COMPRESSION, ENDIAN, FAST_CLEAR,
                FMASK_COMPRESSION_DISABLE, FORMAT, LINEAR_GENERAL, Layout, NUMBER_TYPE, ROUND_MODE,
                SIMPLE_FLOAT,
            };
        }
        /// `CB_COLOR6_ATTRIB` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR6_ATTRIB: Register<cb_color6_attrib::Layout> =
            Register::defined(RegisterSpace::Context, 0x0377);
        /// Typed field constants and layout marker for `CB_COLOR6_ATTRIB`.
        pub mod cb_color6_attrib {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::color_attrib::{
                FMASK_BANK_HEIGHT, FMASK_TILE_MODE_INDEX, FORCE_DST_ALPHA_1, Layout, NUM_FRAGMENTS,
                NUM_SAMPLES, TILE_MODE_INDEX,
            };
        }
        /// `CB_COLOR6_CMASK` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR6_CMASK: Register<cb_color6_cmask::Layout> =
            Register::defined(RegisterSpace::Context, 0x0379);
        /// Typed field constants and layout marker for `CB_COLOR6_CMASK`.
        pub mod cb_color6_cmask {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `CB_COLOR6_CMASK_SLICE` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR6_CMASK_SLICE: Register<cb_color6_cmask_slice::Layout> =
            Register::defined(RegisterSpace::Context, 0x037a);
        /// Typed field constants and layout marker for `CB_COLOR6_CMASK_SLICE`.
        pub mod cb_color6_cmask_slice {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::cmask_slice::{Layout, TILE_MAX};
        }
        /// `CB_COLOR6_FMASK` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR6_FMASK: Register<cb_color6_fmask::Layout> =
            Register::defined(RegisterSpace::Context, 0x037b);
        /// Typed field constants and layout marker for `CB_COLOR6_FMASK`.
        pub mod cb_color6_fmask {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `CB_COLOR6_FMASK_SLICE` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR6_FMASK_SLICE: Register<cb_color6_fmask_slice::Layout> =
            Register::defined(RegisterSpace::Context, 0x037c);
        /// Typed field constants and layout marker for `CB_COLOR6_FMASK_SLICE`.
        pub mod cb_color6_fmask_slice {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::slice::{Layout, TILE_MAX};
        }
        /// `CB_COLOR6_CLEAR_WORD0` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR6_CLEAR_WORD0: Register<cb_color6_clear_word0::Layout> =
            Register::defined(RegisterSpace::Context, 0x037d);
        /// Typed field constants and layout marker for `CB_COLOR6_CLEAR_WORD0`.
        pub mod cb_color6_clear_word0 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `CB_COLOR6_CLEAR_WORD1` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR6_CLEAR_WORD1: Register<cb_color6_clear_word1::Layout> =
            Register::defined(RegisterSpace::Context, 0x037e);
        /// Typed field constants and layout marker for `CB_COLOR6_CLEAR_WORD1`.
        pub mod cb_color6_clear_word1 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `CB_COLOR7_BASE` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR7_BASE: Register<cb_color7_base::Layout> =
            Register::defined(RegisterSpace::Context, 0x0381);
        /// Typed field constants and layout marker for `CB_COLOR7_BASE`.
        pub mod cb_color7_base {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `CB_COLOR7_PITCH` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR7_PITCH: Register<cb_color7_pitch::Layout> =
            Register::defined(RegisterSpace::Context, 0x0382);
        /// Typed field constants and layout marker for `CB_COLOR7_PITCH`.
        pub mod cb_color7_pitch {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::pitch::{FMASK_TILE_MAX, Layout, TILE_MAX};
        }
        /// `CB_COLOR7_SLICE` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR7_SLICE: Register<cb_color7_slice::Layout> =
            Register::defined(RegisterSpace::Context, 0x0383);
        /// Typed field constants and layout marker for `CB_COLOR7_SLICE`.
        pub mod cb_color7_slice {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::slice::{Layout, TILE_MAX};
        }
        /// `CB_COLOR7_VIEW` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR7_VIEW: Register<cb_color7_view::Layout> =
            Register::defined(RegisterSpace::Context, 0x0384);
        /// Typed field constants and layout marker for `CB_COLOR7_VIEW`.
        pub mod cb_color7_view {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::view::{Layout, SLICE_MAX, SLICE_START};
        }
        /// `CB_COLOR7_INFO` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR7_INFO: Register<cb_color7_info::Layout> =
            Register::defined(RegisterSpace::Context, 0x0385);
        /// Typed field constants and layout marker for `CB_COLOR7_INFO`.
        pub mod cb_color7_info {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::color_info::{
                BLEND_BYPASS, BLEND_CLAMP, BLEND_OPT_DISCARD_PIXEL, BLEND_OPT_DONT_RD_DST,
                CMASK_IS_LINEAR, COMP_SWAP, COMPRESSION, ENDIAN, FAST_CLEAR,
                FMASK_COMPRESSION_DISABLE, FORMAT, LINEAR_GENERAL, Layout, NUMBER_TYPE, ROUND_MODE,
                SIMPLE_FLOAT,
            };
        }
        /// `CB_COLOR7_ATTRIB` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR7_ATTRIB: Register<cb_color7_attrib::Layout> =
            Register::defined(RegisterSpace::Context, 0x0386);
        /// Typed field constants and layout marker for `CB_COLOR7_ATTRIB`.
        pub mod cb_color7_attrib {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::color_attrib::{
                FMASK_BANK_HEIGHT, FMASK_TILE_MODE_INDEX, FORCE_DST_ALPHA_1, Layout, NUM_FRAGMENTS,
                NUM_SAMPLES, TILE_MODE_INDEX,
            };
        }
        /// `CB_COLOR7_CMASK` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR7_CMASK: Register<cb_color7_cmask::Layout> =
            Register::defined(RegisterSpace::Context, 0x0388);
        /// Typed field constants and layout marker for `CB_COLOR7_CMASK`.
        pub mod cb_color7_cmask {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `CB_COLOR7_CMASK_SLICE` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR7_CMASK_SLICE: Register<cb_color7_cmask_slice::Layout> =
            Register::defined(RegisterSpace::Context, 0x0389);
        /// Typed field constants and layout marker for `CB_COLOR7_CMASK_SLICE`.
        pub mod cb_color7_cmask_slice {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::cmask_slice::{Layout, TILE_MAX};
        }
        /// `CB_COLOR7_FMASK` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR7_FMASK: Register<cb_color7_fmask::Layout> =
            Register::defined(RegisterSpace::Context, 0x038a);
        /// Typed field constants and layout marker for `CB_COLOR7_FMASK`.
        pub mod cb_color7_fmask {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `CB_COLOR7_FMASK_SLICE` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR7_FMASK_SLICE: Register<cb_color7_fmask_slice::Layout> =
            Register::defined(RegisterSpace::Context, 0x038b);
        /// Typed field constants and layout marker for `CB_COLOR7_FMASK_SLICE`.
        pub mod cb_color7_fmask_slice {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::slice::{Layout, TILE_MAX};
        }
        /// `CB_COLOR7_CLEAR_WORD0` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR7_CLEAR_WORD0: Register<cb_color7_clear_word0::Layout> =
            Register::defined(RegisterSpace::Context, 0x038c);
        /// Typed field constants and layout marker for `CB_COLOR7_CLEAR_WORD0`.
        pub mod cb_color7_clear_word0 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `CB_COLOR7_CLEAR_WORD1` descriptor; addresses and offsets are in dwords.
        pub const CB_COLOR7_CLEAR_WORD1: Register<cb_color7_clear_word1::Layout> =
            Register::defined(RegisterSpace::Context, 0x038d);
        /// Typed field constants and layout marker for `CB_COLOR7_CLEAR_WORD1`.
        pub mod cb_color7_clear_word1 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// Returns the typed descriptor for slots 0 through 15; other indices return `None`.
        #[must_use]
        pub const fn pa_sc_vport_scissor_tl(
            index: usize,
        ) -> Option<Register<pa_sc_vport_scissor_0_tl::Layout>> {
            const MEMBERS: [Register<pa_sc_vport_scissor_0_tl::Layout>; 16] = [
                PA_SC_VPORT_SCISSOR_0_TL,
                PA_SC_VPORT_SCISSOR_1_TL,
                PA_SC_VPORT_SCISSOR_2_TL,
                PA_SC_VPORT_SCISSOR_3_TL,
                PA_SC_VPORT_SCISSOR_4_TL,
                PA_SC_VPORT_SCISSOR_5_TL,
                PA_SC_VPORT_SCISSOR_6_TL,
                PA_SC_VPORT_SCISSOR_7_TL,
                PA_SC_VPORT_SCISSOR_8_TL,
                PA_SC_VPORT_SCISSOR_9_TL,
                PA_SC_VPORT_SCISSOR_10_TL,
                PA_SC_VPORT_SCISSOR_11_TL,
                PA_SC_VPORT_SCISSOR_12_TL,
                PA_SC_VPORT_SCISSOR_13_TL,
                PA_SC_VPORT_SCISSOR_14_TL,
                PA_SC_VPORT_SCISSOR_15_TL,
            ];
            if index < 16 {
                Some(MEMBERS[index])
            } else {
                None
            }
        }
        /// Returns the typed descriptor for slots 0 through 15; other indices return `None`.
        #[must_use]
        pub const fn pa_sc_vport_scissor_br(
            index: usize,
        ) -> Option<Register<pa_sc_vport_scissor_0_br::Layout>> {
            const MEMBERS: [Register<pa_sc_vport_scissor_0_br::Layout>; 16] = [
                PA_SC_VPORT_SCISSOR_0_BR,
                PA_SC_VPORT_SCISSOR_1_BR,
                PA_SC_VPORT_SCISSOR_2_BR,
                PA_SC_VPORT_SCISSOR_3_BR,
                PA_SC_VPORT_SCISSOR_4_BR,
                PA_SC_VPORT_SCISSOR_5_BR,
                PA_SC_VPORT_SCISSOR_6_BR,
                PA_SC_VPORT_SCISSOR_7_BR,
                PA_SC_VPORT_SCISSOR_8_BR,
                PA_SC_VPORT_SCISSOR_9_BR,
                PA_SC_VPORT_SCISSOR_10_BR,
                PA_SC_VPORT_SCISSOR_11_BR,
                PA_SC_VPORT_SCISSOR_12_BR,
                PA_SC_VPORT_SCISSOR_13_BR,
                PA_SC_VPORT_SCISSOR_14_BR,
                PA_SC_VPORT_SCISSOR_15_BR,
            ];
            if index < 16 {
                Some(MEMBERS[index])
            } else {
                None
            }
        }
        /// Returns the typed descriptor for slots 0 through 15; other indices return `None`.
        #[must_use]
        pub const fn pa_sc_vport_zmin(
            index: usize,
        ) -> Option<Register<pa_sc_vport_zmin_0::Layout>> {
            const MEMBERS: [Register<pa_sc_vport_zmin_0::Layout>; 16] = [
                PA_SC_VPORT_ZMIN_0,
                PA_SC_VPORT_ZMIN_1,
                PA_SC_VPORT_ZMIN_2,
                PA_SC_VPORT_ZMIN_3,
                PA_SC_VPORT_ZMIN_4,
                PA_SC_VPORT_ZMIN_5,
                PA_SC_VPORT_ZMIN_6,
                PA_SC_VPORT_ZMIN_7,
                PA_SC_VPORT_ZMIN_8,
                PA_SC_VPORT_ZMIN_9,
                PA_SC_VPORT_ZMIN_10,
                PA_SC_VPORT_ZMIN_11,
                PA_SC_VPORT_ZMIN_12,
                PA_SC_VPORT_ZMIN_13,
                PA_SC_VPORT_ZMIN_14,
                PA_SC_VPORT_ZMIN_15,
            ];
            if index < 16 {
                Some(MEMBERS[index])
            } else {
                None
            }
        }
        /// Returns the typed descriptor for slots 0 through 15; other indices return `None`.
        #[must_use]
        pub const fn pa_sc_vport_zmax(
            index: usize,
        ) -> Option<Register<pa_sc_vport_zmax_0::Layout>> {
            const MEMBERS: [Register<pa_sc_vport_zmax_0::Layout>; 16] = [
                PA_SC_VPORT_ZMAX_0,
                PA_SC_VPORT_ZMAX_1,
                PA_SC_VPORT_ZMAX_2,
                PA_SC_VPORT_ZMAX_3,
                PA_SC_VPORT_ZMAX_4,
                PA_SC_VPORT_ZMAX_5,
                PA_SC_VPORT_ZMAX_6,
                PA_SC_VPORT_ZMAX_7,
                PA_SC_VPORT_ZMAX_8,
                PA_SC_VPORT_ZMAX_9,
                PA_SC_VPORT_ZMAX_10,
                PA_SC_VPORT_ZMAX_11,
                PA_SC_VPORT_ZMAX_12,
                PA_SC_VPORT_ZMAX_13,
                PA_SC_VPORT_ZMAX_14,
                PA_SC_VPORT_ZMAX_15,
            ];
            if index < 16 {
                Some(MEMBERS[index])
            } else {
                None
            }
        }
        /// Returns the typed descriptor for slots 0 through 15; other indices return `None`.
        #[must_use]
        pub const fn pa_cl_vport_xscale(
            index: usize,
        ) -> Option<Register<pa_cl_vport_xscale::Layout>> {
            const MEMBERS: [Register<pa_cl_vport_xscale::Layout>; 16] = [
                PA_CL_VPORT_XSCALE,
                PA_CL_VPORT_XSCALE_1,
                PA_CL_VPORT_XSCALE_2,
                PA_CL_VPORT_XSCALE_3,
                PA_CL_VPORT_XSCALE_4,
                PA_CL_VPORT_XSCALE_5,
                PA_CL_VPORT_XSCALE_6,
                PA_CL_VPORT_XSCALE_7,
                PA_CL_VPORT_XSCALE_8,
                PA_CL_VPORT_XSCALE_9,
                PA_CL_VPORT_XSCALE_10,
                PA_CL_VPORT_XSCALE_11,
                PA_CL_VPORT_XSCALE_12,
                PA_CL_VPORT_XSCALE_13,
                PA_CL_VPORT_XSCALE_14,
                PA_CL_VPORT_XSCALE_15,
            ];
            if index < 16 {
                Some(MEMBERS[index])
            } else {
                None
            }
        }
        /// Returns the typed descriptor for slots 0 through 15; other indices return `None`.
        #[must_use]
        pub const fn pa_cl_vport_xoffset(
            index: usize,
        ) -> Option<Register<pa_cl_vport_xoffset::Layout>> {
            const MEMBERS: [Register<pa_cl_vport_xoffset::Layout>; 16] = [
                PA_CL_VPORT_XOFFSET,
                PA_CL_VPORT_XOFFSET_1,
                PA_CL_VPORT_XOFFSET_2,
                PA_CL_VPORT_XOFFSET_3,
                PA_CL_VPORT_XOFFSET_4,
                PA_CL_VPORT_XOFFSET_5,
                PA_CL_VPORT_XOFFSET_6,
                PA_CL_VPORT_XOFFSET_7,
                PA_CL_VPORT_XOFFSET_8,
                PA_CL_VPORT_XOFFSET_9,
                PA_CL_VPORT_XOFFSET_10,
                PA_CL_VPORT_XOFFSET_11,
                PA_CL_VPORT_XOFFSET_12,
                PA_CL_VPORT_XOFFSET_13,
                PA_CL_VPORT_XOFFSET_14,
                PA_CL_VPORT_XOFFSET_15,
            ];
            if index < 16 {
                Some(MEMBERS[index])
            } else {
                None
            }
        }
        /// Returns the typed descriptor for slots 0 through 15; other indices return `None`.
        #[must_use]
        pub const fn pa_cl_vport_yscale(
            index: usize,
        ) -> Option<Register<pa_cl_vport_yscale::Layout>> {
            const MEMBERS: [Register<pa_cl_vport_yscale::Layout>; 16] = [
                PA_CL_VPORT_YSCALE,
                PA_CL_VPORT_YSCALE_1,
                PA_CL_VPORT_YSCALE_2,
                PA_CL_VPORT_YSCALE_3,
                PA_CL_VPORT_YSCALE_4,
                PA_CL_VPORT_YSCALE_5,
                PA_CL_VPORT_YSCALE_6,
                PA_CL_VPORT_YSCALE_7,
                PA_CL_VPORT_YSCALE_8,
                PA_CL_VPORT_YSCALE_9,
                PA_CL_VPORT_YSCALE_10,
                PA_CL_VPORT_YSCALE_11,
                PA_CL_VPORT_YSCALE_12,
                PA_CL_VPORT_YSCALE_13,
                PA_CL_VPORT_YSCALE_14,
                PA_CL_VPORT_YSCALE_15,
            ];
            if index < 16 {
                Some(MEMBERS[index])
            } else {
                None
            }
        }
        /// Returns the typed descriptor for slots 0 through 15; other indices return `None`.
        #[must_use]
        pub const fn pa_cl_vport_yoffset(
            index: usize,
        ) -> Option<Register<pa_cl_vport_yoffset::Layout>> {
            const MEMBERS: [Register<pa_cl_vport_yoffset::Layout>; 16] = [
                PA_CL_VPORT_YOFFSET,
                PA_CL_VPORT_YOFFSET_1,
                PA_CL_VPORT_YOFFSET_2,
                PA_CL_VPORT_YOFFSET_3,
                PA_CL_VPORT_YOFFSET_4,
                PA_CL_VPORT_YOFFSET_5,
                PA_CL_VPORT_YOFFSET_6,
                PA_CL_VPORT_YOFFSET_7,
                PA_CL_VPORT_YOFFSET_8,
                PA_CL_VPORT_YOFFSET_9,
                PA_CL_VPORT_YOFFSET_10,
                PA_CL_VPORT_YOFFSET_11,
                PA_CL_VPORT_YOFFSET_12,
                PA_CL_VPORT_YOFFSET_13,
                PA_CL_VPORT_YOFFSET_14,
                PA_CL_VPORT_YOFFSET_15,
            ];
            if index < 16 {
                Some(MEMBERS[index])
            } else {
                None
            }
        }
        /// Returns the typed descriptor for slots 0 through 15; other indices return `None`.
        #[must_use]
        pub const fn pa_cl_vport_zscale(
            index: usize,
        ) -> Option<Register<pa_cl_vport_zscale::Layout>> {
            const MEMBERS: [Register<pa_cl_vport_zscale::Layout>; 16] = [
                PA_CL_VPORT_ZSCALE,
                PA_CL_VPORT_ZSCALE_1,
                PA_CL_VPORT_ZSCALE_2,
                PA_CL_VPORT_ZSCALE_3,
                PA_CL_VPORT_ZSCALE_4,
                PA_CL_VPORT_ZSCALE_5,
                PA_CL_VPORT_ZSCALE_6,
                PA_CL_VPORT_ZSCALE_7,
                PA_CL_VPORT_ZSCALE_8,
                PA_CL_VPORT_ZSCALE_9,
                PA_CL_VPORT_ZSCALE_10,
                PA_CL_VPORT_ZSCALE_11,
                PA_CL_VPORT_ZSCALE_12,
                PA_CL_VPORT_ZSCALE_13,
                PA_CL_VPORT_ZSCALE_14,
                PA_CL_VPORT_ZSCALE_15,
            ];
            if index < 16 {
                Some(MEMBERS[index])
            } else {
                None
            }
        }
        /// Returns the typed descriptor for slots 0 through 15; other indices return `None`.
        #[must_use]
        pub const fn pa_cl_vport_zoffset(
            index: usize,
        ) -> Option<Register<pa_cl_vport_zoffset::Layout>> {
            const MEMBERS: [Register<pa_cl_vport_zoffset::Layout>; 16] = [
                PA_CL_VPORT_ZOFFSET,
                PA_CL_VPORT_ZOFFSET_1,
                PA_CL_VPORT_ZOFFSET_2,
                PA_CL_VPORT_ZOFFSET_3,
                PA_CL_VPORT_ZOFFSET_4,
                PA_CL_VPORT_ZOFFSET_5,
                PA_CL_VPORT_ZOFFSET_6,
                PA_CL_VPORT_ZOFFSET_7,
                PA_CL_VPORT_ZOFFSET_8,
                PA_CL_VPORT_ZOFFSET_9,
                PA_CL_VPORT_ZOFFSET_10,
                PA_CL_VPORT_ZOFFSET_11,
                PA_CL_VPORT_ZOFFSET_12,
                PA_CL_VPORT_ZOFFSET_13,
                PA_CL_VPORT_ZOFFSET_14,
                PA_CL_VPORT_ZOFFSET_15,
            ];
            if index < 16 {
                Some(MEMBERS[index])
            } else {
                None
            }
        }
        /// Returns the typed descriptor for slots 0 through 19; other indices return `None`.
        #[must_use]
        pub const fn spi_ps_input_cntl_0_19(
            index: usize,
        ) -> Option<Register<spi_ps_input_cntl_0::Layout>> {
            const MEMBERS: [Register<spi_ps_input_cntl_0::Layout>; 20] = [
                SPI_PS_INPUT_CNTL_0,
                SPI_PS_INPUT_CNTL_1,
                SPI_PS_INPUT_CNTL_2,
                SPI_PS_INPUT_CNTL_3,
                SPI_PS_INPUT_CNTL_4,
                SPI_PS_INPUT_CNTL_5,
                SPI_PS_INPUT_CNTL_6,
                SPI_PS_INPUT_CNTL_7,
                SPI_PS_INPUT_CNTL_8,
                SPI_PS_INPUT_CNTL_9,
                SPI_PS_INPUT_CNTL_10,
                SPI_PS_INPUT_CNTL_11,
                SPI_PS_INPUT_CNTL_12,
                SPI_PS_INPUT_CNTL_13,
                SPI_PS_INPUT_CNTL_14,
                SPI_PS_INPUT_CNTL_15,
                SPI_PS_INPUT_CNTL_16,
                SPI_PS_INPUT_CNTL_17,
                SPI_PS_INPUT_CNTL_18,
                SPI_PS_INPUT_CNTL_19,
            ];
            if index < 20 {
                Some(MEMBERS[index])
            } else {
                None
            }
        }
        /// Returns the typed descriptor for slots 20 through 31; other indices return `None`.
        #[must_use]
        pub const fn spi_ps_input_cntl_20_31(
            index: usize,
        ) -> Option<Register<spi_ps_input_cntl_20::Layout>> {
            const MEMBERS: [Register<spi_ps_input_cntl_20::Layout>; 12] = [
                SPI_PS_INPUT_CNTL_20,
                SPI_PS_INPUT_CNTL_21,
                SPI_PS_INPUT_CNTL_22,
                SPI_PS_INPUT_CNTL_23,
                SPI_PS_INPUT_CNTL_24,
                SPI_PS_INPUT_CNTL_25,
                SPI_PS_INPUT_CNTL_26,
                SPI_PS_INPUT_CNTL_27,
                SPI_PS_INPUT_CNTL_28,
                SPI_PS_INPUT_CNTL_29,
                SPI_PS_INPUT_CNTL_30,
                SPI_PS_INPUT_CNTL_31,
            ];
            if index >= 20 && index < 32 {
                Some(MEMBERS[index - 20])
            } else {
                None
            }
        }
        /// Returns the typed descriptor for slots 0 through 7; other indices return `None`.
        #[must_use]
        pub const fn cb_blend_control(index: usize) -> Option<Register<cb_blend0_control::Layout>> {
            const MEMBERS: [Register<cb_blend0_control::Layout>; 8] = [
                CB_BLEND0_CONTROL,
                CB_BLEND1_CONTROL,
                CB_BLEND2_CONTROL,
                CB_BLEND3_CONTROL,
                CB_BLEND4_CONTROL,
                CB_BLEND5_CONTROL,
                CB_BLEND6_CONTROL,
                CB_BLEND7_CONTROL,
            ];
            if index < 8 {
                Some(MEMBERS[index])
            } else {
                None
            }
        }
        /// Returns the typed descriptor for slots 0 through 7; other indices return `None`.
        #[must_use]
        pub const fn cb_color_base(index: usize) -> Option<Register<cb_color0_base::Layout>> {
            const MEMBERS: [Register<cb_color0_base::Layout>; 8] = [
                CB_COLOR0_BASE,
                CB_COLOR1_BASE,
                CB_COLOR2_BASE,
                CB_COLOR3_BASE,
                CB_COLOR4_BASE,
                CB_COLOR5_BASE,
                CB_COLOR6_BASE,
                CB_COLOR7_BASE,
            ];
            if index < 8 {
                Some(MEMBERS[index])
            } else {
                None
            }
        }
        /// Returns the typed descriptor for slots 0 through 7; other indices return `None`.
        #[must_use]
        pub const fn cb_color_pitch(index: usize) -> Option<Register<cb_color0_pitch::Layout>> {
            const MEMBERS: [Register<cb_color0_pitch::Layout>; 8] = [
                CB_COLOR0_PITCH,
                CB_COLOR1_PITCH,
                CB_COLOR2_PITCH,
                CB_COLOR3_PITCH,
                CB_COLOR4_PITCH,
                CB_COLOR5_PITCH,
                CB_COLOR6_PITCH,
                CB_COLOR7_PITCH,
            ];
            if index < 8 {
                Some(MEMBERS[index])
            } else {
                None
            }
        }
        /// Returns the typed descriptor for slots 0 through 7; other indices return `None`.
        #[must_use]
        pub const fn cb_color_slice(index: usize) -> Option<Register<cb_color0_slice::Layout>> {
            const MEMBERS: [Register<cb_color0_slice::Layout>; 8] = [
                CB_COLOR0_SLICE,
                CB_COLOR1_SLICE,
                CB_COLOR2_SLICE,
                CB_COLOR3_SLICE,
                CB_COLOR4_SLICE,
                CB_COLOR5_SLICE,
                CB_COLOR6_SLICE,
                CB_COLOR7_SLICE,
            ];
            if index < 8 {
                Some(MEMBERS[index])
            } else {
                None
            }
        }
        /// Returns the typed descriptor for slots 0 through 7; other indices return `None`.
        #[must_use]
        pub const fn cb_color_view(index: usize) -> Option<Register<cb_color0_view::Layout>> {
            const MEMBERS: [Register<cb_color0_view::Layout>; 8] = [
                CB_COLOR0_VIEW,
                CB_COLOR1_VIEW,
                CB_COLOR2_VIEW,
                CB_COLOR3_VIEW,
                CB_COLOR4_VIEW,
                CB_COLOR5_VIEW,
                CB_COLOR6_VIEW,
                CB_COLOR7_VIEW,
            ];
            if index < 8 {
                Some(MEMBERS[index])
            } else {
                None
            }
        }
        /// Returns the typed descriptor for slots 0 through 7; other indices return `None`.
        #[must_use]
        pub const fn cb_color_info(index: usize) -> Option<Register<cb_color0_info::Layout>> {
            const MEMBERS: [Register<cb_color0_info::Layout>; 8] = [
                CB_COLOR0_INFO,
                CB_COLOR1_INFO,
                CB_COLOR2_INFO,
                CB_COLOR3_INFO,
                CB_COLOR4_INFO,
                CB_COLOR5_INFO,
                CB_COLOR6_INFO,
                CB_COLOR7_INFO,
            ];
            if index < 8 {
                Some(MEMBERS[index])
            } else {
                None
            }
        }
        /// Returns the typed descriptor for slots 0 through 7; other indices return `None`.
        #[must_use]
        pub const fn cb_color_attrib(index: usize) -> Option<Register<cb_color0_attrib::Layout>> {
            const MEMBERS: [Register<cb_color0_attrib::Layout>; 8] = [
                CB_COLOR0_ATTRIB,
                CB_COLOR1_ATTRIB,
                CB_COLOR2_ATTRIB,
                CB_COLOR3_ATTRIB,
                CB_COLOR4_ATTRIB,
                CB_COLOR5_ATTRIB,
                CB_COLOR6_ATTRIB,
                CB_COLOR7_ATTRIB,
            ];
            if index < 8 {
                Some(MEMBERS[index])
            } else {
                None
            }
        }
        /// Returns the typed descriptor for slots 0 through 7; other indices return `None`.
        #[must_use]
        pub const fn cb_color_cmask(index: usize) -> Option<Register<cb_color0_cmask::Layout>> {
            const MEMBERS: [Register<cb_color0_cmask::Layout>; 8] = [
                CB_COLOR0_CMASK,
                CB_COLOR1_CMASK,
                CB_COLOR2_CMASK,
                CB_COLOR3_CMASK,
                CB_COLOR4_CMASK,
                CB_COLOR5_CMASK,
                CB_COLOR6_CMASK,
                CB_COLOR7_CMASK,
            ];
            if index < 8 {
                Some(MEMBERS[index])
            } else {
                None
            }
        }
        /// Returns the typed descriptor for slots 0 through 7; other indices return `None`.
        #[must_use]
        pub const fn cb_color_cmask_slice(
            index: usize,
        ) -> Option<Register<cb_color0_cmask_slice::Layout>> {
            const MEMBERS: [Register<cb_color0_cmask_slice::Layout>; 8] = [
                CB_COLOR0_CMASK_SLICE,
                CB_COLOR1_CMASK_SLICE,
                CB_COLOR2_CMASK_SLICE,
                CB_COLOR3_CMASK_SLICE,
                CB_COLOR4_CMASK_SLICE,
                CB_COLOR5_CMASK_SLICE,
                CB_COLOR6_CMASK_SLICE,
                CB_COLOR7_CMASK_SLICE,
            ];
            if index < 8 {
                Some(MEMBERS[index])
            } else {
                None
            }
        }
        /// Returns the typed descriptor for slots 0 through 7; other indices return `None`.
        #[must_use]
        pub const fn cb_color_fmask(index: usize) -> Option<Register<cb_color0_fmask::Layout>> {
            const MEMBERS: [Register<cb_color0_fmask::Layout>; 8] = [
                CB_COLOR0_FMASK,
                CB_COLOR1_FMASK,
                CB_COLOR2_FMASK,
                CB_COLOR3_FMASK,
                CB_COLOR4_FMASK,
                CB_COLOR5_FMASK,
                CB_COLOR6_FMASK,
                CB_COLOR7_FMASK,
            ];
            if index < 8 {
                Some(MEMBERS[index])
            } else {
                None
            }
        }
        /// Returns the typed descriptor for slots 0 through 7; other indices return `None`.
        #[must_use]
        pub const fn cb_color_fmask_slice(
            index: usize,
        ) -> Option<Register<cb_color0_fmask_slice::Layout>> {
            const MEMBERS: [Register<cb_color0_fmask_slice::Layout>; 8] = [
                CB_COLOR0_FMASK_SLICE,
                CB_COLOR1_FMASK_SLICE,
                CB_COLOR2_FMASK_SLICE,
                CB_COLOR3_FMASK_SLICE,
                CB_COLOR4_FMASK_SLICE,
                CB_COLOR5_FMASK_SLICE,
                CB_COLOR6_FMASK_SLICE,
                CB_COLOR7_FMASK_SLICE,
            ];
            if index < 8 {
                Some(MEMBERS[index])
            } else {
                None
            }
        }
        /// Returns the typed descriptor for slots 0 through 7; other indices return `None`.
        #[must_use]
        pub const fn cb_color_clear_word0(
            index: usize,
        ) -> Option<Register<cb_color0_clear_word0::Layout>> {
            const MEMBERS: [Register<cb_color0_clear_word0::Layout>; 8] = [
                CB_COLOR0_CLEAR_WORD0,
                CB_COLOR1_CLEAR_WORD0,
                CB_COLOR2_CLEAR_WORD0,
                CB_COLOR3_CLEAR_WORD0,
                CB_COLOR4_CLEAR_WORD0,
                CB_COLOR5_CLEAR_WORD0,
                CB_COLOR6_CLEAR_WORD0,
                CB_COLOR7_CLEAR_WORD0,
            ];
            if index < 8 {
                Some(MEMBERS[index])
            } else {
                None
            }
        }
        /// Returns the typed descriptor for slots 0 through 7; other indices return `None`.
        #[must_use]
        pub const fn cb_color_clear_word1(
            index: usize,
        ) -> Option<Register<cb_color0_clear_word1::Layout>> {
            const MEMBERS: [Register<cb_color0_clear_word1::Layout>; 8] = [
                CB_COLOR0_CLEAR_WORD1,
                CB_COLOR1_CLEAR_WORD1,
                CB_COLOR2_CLEAR_WORD1,
                CB_COLOR3_CLEAR_WORD1,
                CB_COLOR4_CLEAR_WORD1,
                CB_COLOR5_CLEAR_WORD1,
                CB_COLOR6_CLEAR_WORD1,
                CB_COLOR7_CLEAR_WORD1,
            ];
            if index < 8 {
                Some(MEMBERS[index])
            } else {
                None
            }
        }
    }
    /// Typed descriptors in the `Shader` register space.
    pub mod shader {
        use super::{Register, RegisterSpace, field_layouts};
        /// `SPI_SHADER_PGM_RSRC3_PS` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_PGM_RSRC3_PS: Register<spi_shader_pgm_rsrc3_ps::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0007);
        /// Typed field constants and layout marker for `SPI_SHADER_PGM_RSRC3_PS`.
        pub mod spi_shader_pgm_rsrc3_ps {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::r3::{CU_EN, LOCK_LOW_THRESHOLD, Layout, WAVE_LIMIT};
        }
        /// `SPI_SHADER_PGM_LO_PS` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_PGM_LO_PS: Register<spi_shader_pgm_lo_ps::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0008);
        /// Typed field constants and layout marker for `SPI_SHADER_PGM_LO_PS`.
        pub mod spi_shader_pgm_lo_ps {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::program_lo::{Layout, MEM_BASE};
        }
        /// `SPI_SHADER_PGM_HI_PS` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_PGM_HI_PS: Register<spi_shader_pgm_hi_ps::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0009);
        /// Typed field constants and layout marker for `SPI_SHADER_PGM_HI_PS`.
        pub mod spi_shader_pgm_hi_ps {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::program_hi::{Layout, MEM_BASE};
        }
        /// `SPI_SHADER_PGM_RSRC1_PS` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_PGM_RSRC1_PS: Register<spi_shader_pgm_rsrc1_ps::Layout> =
            Register::defined(RegisterSpace::Shader, 0x000a);
        /// Typed field constants and layout marker for `SPI_SHADER_PGM_RSRC1_PS`.
        pub mod spi_shader_pgm_rsrc1_ps {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::r1_ps::{
                CACHE_CTL, CDBG_USER, CU_GROUP_DISABLE, DEBUG_MODE, DX10_CLAMP, FLOAT_MODE,
                IEEE_MODE, Layout, PRIORITY, PRIV, SGPRS, VGPRS,
            };
        }
        /// `SPI_SHADER_PGM_RSRC2_PS` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_PGM_RSRC2_PS: Register<spi_shader_pgm_rsrc2_ps::Layout> =
            Register::defined(RegisterSpace::Shader, 0x000b);
        /// Typed field constants and layout marker for `SPI_SHADER_PGM_RSRC2_PS`.
        pub mod spi_shader_pgm_rsrc2_ps {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::r2_ps::{
                EXCP_EN, EXTRA_LDS_SIZE, Layout, SCRATCH_EN, TRAP_PRESENT, USER_SGPR, WAVE_CNT_EN,
            };
        }
        /// `SPI_SHADER_USER_DATA_PS_0` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_PS_0: Register<spi_shader_user_data_ps_0::Layout> =
            Register::defined(RegisterSpace::Shader, 0x000c);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_PS_0`.
        pub mod spi_shader_user_data_ps_0 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_PS_1` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_PS_1: Register<spi_shader_user_data_ps_1::Layout> =
            Register::defined(RegisterSpace::Shader, 0x000d);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_PS_1`.
        pub mod spi_shader_user_data_ps_1 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_PS_2` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_PS_2: Register<spi_shader_user_data_ps_2::Layout> =
            Register::defined(RegisterSpace::Shader, 0x000e);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_PS_2`.
        pub mod spi_shader_user_data_ps_2 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_PS_3` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_PS_3: Register<spi_shader_user_data_ps_3::Layout> =
            Register::defined(RegisterSpace::Shader, 0x000f);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_PS_3`.
        pub mod spi_shader_user_data_ps_3 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_PS_4` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_PS_4: Register<spi_shader_user_data_ps_4::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0010);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_PS_4`.
        pub mod spi_shader_user_data_ps_4 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_PS_5` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_PS_5: Register<spi_shader_user_data_ps_5::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0011);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_PS_5`.
        pub mod spi_shader_user_data_ps_5 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_PS_6` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_PS_6: Register<spi_shader_user_data_ps_6::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0012);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_PS_6`.
        pub mod spi_shader_user_data_ps_6 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_PS_7` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_PS_7: Register<spi_shader_user_data_ps_7::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0013);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_PS_7`.
        pub mod spi_shader_user_data_ps_7 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_PS_8` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_PS_8: Register<spi_shader_user_data_ps_8::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0014);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_PS_8`.
        pub mod spi_shader_user_data_ps_8 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_PS_9` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_PS_9: Register<spi_shader_user_data_ps_9::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0015);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_PS_9`.
        pub mod spi_shader_user_data_ps_9 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_PS_10` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_PS_10: Register<spi_shader_user_data_ps_10::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0016);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_PS_10`.
        pub mod spi_shader_user_data_ps_10 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_PS_11` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_PS_11: Register<spi_shader_user_data_ps_11::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0017);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_PS_11`.
        pub mod spi_shader_user_data_ps_11 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_PS_12` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_PS_12: Register<spi_shader_user_data_ps_12::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0018);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_PS_12`.
        pub mod spi_shader_user_data_ps_12 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_PS_13` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_PS_13: Register<spi_shader_user_data_ps_13::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0019);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_PS_13`.
        pub mod spi_shader_user_data_ps_13 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_PS_14` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_PS_14: Register<spi_shader_user_data_ps_14::Layout> =
            Register::defined(RegisterSpace::Shader, 0x001a);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_PS_14`.
        pub mod spi_shader_user_data_ps_14 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_PS_15` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_PS_15: Register<spi_shader_user_data_ps_15::Layout> =
            Register::defined(RegisterSpace::Shader, 0x001b);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_PS_15`.
        pub mod spi_shader_user_data_ps_15 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_PGM_RSRC3_VS` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_PGM_RSRC3_VS: Register<spi_shader_pgm_rsrc3_vs::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0046);
        /// Typed field constants and layout marker for `SPI_SHADER_PGM_RSRC3_VS`.
        pub mod spi_shader_pgm_rsrc3_vs {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::r3::{CU_EN, LOCK_LOW_THRESHOLD, Layout, WAVE_LIMIT};
        }
        /// `SPI_SHADER_LATE_ALLOC_VS` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_LATE_ALLOC_VS: Register<spi_shader_late_alloc_vs::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0047);
        /// Typed field constants and layout marker for `SPI_SHADER_LATE_ALLOC_VS`.
        pub mod spi_shader_late_alloc_vs {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::late_alloc::{LIMIT, Layout};
        }
        /// `SPI_SHADER_PGM_LO_VS` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_PGM_LO_VS: Register<spi_shader_pgm_lo_vs::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0048);
        /// Typed field constants and layout marker for `SPI_SHADER_PGM_LO_VS`.
        pub mod spi_shader_pgm_lo_vs {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::program_lo::{Layout, MEM_BASE};
        }
        /// `SPI_SHADER_PGM_HI_VS` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_PGM_HI_VS: Register<spi_shader_pgm_hi_vs::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0049);
        /// Typed field constants and layout marker for `SPI_SHADER_PGM_HI_VS`.
        pub mod spi_shader_pgm_hi_vs {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::program_hi::{Layout, MEM_BASE};
        }
        /// `SPI_SHADER_PGM_RSRC1_VS` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_PGM_RSRC1_VS: Register<spi_shader_pgm_rsrc1_vs::Layout> =
            Register::defined(RegisterSpace::Shader, 0x004a);
        /// Typed field constants and layout marker for `SPI_SHADER_PGM_RSRC1_VS`.
        pub mod spi_shader_pgm_rsrc1_vs {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::r1_vs_es::{
                CACHE_CTL, CDBG_USER, CU_GROUP_ENABLE, DEBUG_MODE, DX10_CLAMP, FLOAT_MODE,
                IEEE_MODE, Layout, PRIORITY, PRIV, SGPRS, VGPR_COMP_CNT, VGPRS,
            };
        }
        /// `SPI_SHADER_PGM_RSRC2_VS` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_PGM_RSRC2_VS: Register<spi_shader_pgm_rsrc2_vs::Layout> =
            Register::defined(RegisterSpace::Shader, 0x004b);
        /// Typed field constants and layout marker for `SPI_SHADER_PGM_RSRC2_VS`.
        pub mod spi_shader_pgm_rsrc2_vs {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::r2_vs::{
                EXCP_EN, Layout, OC_LDS_EN, SCRATCH_EN, SO_BASE0_EN, SO_BASE1_EN, SO_BASE2_EN,
                SO_BASE3_EN, SO_EN, TRAP_PRESENT, USER_SGPR,
            };
        }
        /// `SPI_SHADER_USER_DATA_VS_0` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_VS_0: Register<spi_shader_user_data_vs_0::Layout> =
            Register::defined(RegisterSpace::Shader, 0x004c);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_VS_0`.
        pub mod spi_shader_user_data_vs_0 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_VS_1` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_VS_1: Register<spi_shader_user_data_vs_1::Layout> =
            Register::defined(RegisterSpace::Shader, 0x004d);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_VS_1`.
        pub mod spi_shader_user_data_vs_1 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_VS_2` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_VS_2: Register<spi_shader_user_data_vs_2::Layout> =
            Register::defined(RegisterSpace::Shader, 0x004e);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_VS_2`.
        pub mod spi_shader_user_data_vs_2 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_VS_3` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_VS_3: Register<spi_shader_user_data_vs_3::Layout> =
            Register::defined(RegisterSpace::Shader, 0x004f);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_VS_3`.
        pub mod spi_shader_user_data_vs_3 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_VS_4` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_VS_4: Register<spi_shader_user_data_vs_4::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0050);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_VS_4`.
        pub mod spi_shader_user_data_vs_4 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_VS_5` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_VS_5: Register<spi_shader_user_data_vs_5::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0051);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_VS_5`.
        pub mod spi_shader_user_data_vs_5 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_VS_6` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_VS_6: Register<spi_shader_user_data_vs_6::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0052);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_VS_6`.
        pub mod spi_shader_user_data_vs_6 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_VS_7` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_VS_7: Register<spi_shader_user_data_vs_7::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0053);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_VS_7`.
        pub mod spi_shader_user_data_vs_7 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_VS_8` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_VS_8: Register<spi_shader_user_data_vs_8::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0054);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_VS_8`.
        pub mod spi_shader_user_data_vs_8 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_VS_9` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_VS_9: Register<spi_shader_user_data_vs_9::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0055);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_VS_9`.
        pub mod spi_shader_user_data_vs_9 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_VS_10` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_VS_10: Register<spi_shader_user_data_vs_10::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0056);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_VS_10`.
        pub mod spi_shader_user_data_vs_10 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_VS_11` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_VS_11: Register<spi_shader_user_data_vs_11::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0057);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_VS_11`.
        pub mod spi_shader_user_data_vs_11 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_VS_12` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_VS_12: Register<spi_shader_user_data_vs_12::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0058);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_VS_12`.
        pub mod spi_shader_user_data_vs_12 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_VS_13` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_VS_13: Register<spi_shader_user_data_vs_13::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0059);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_VS_13`.
        pub mod spi_shader_user_data_vs_13 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_VS_14` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_VS_14: Register<spi_shader_user_data_vs_14::Layout> =
            Register::defined(RegisterSpace::Shader, 0x005a);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_VS_14`.
        pub mod spi_shader_user_data_vs_14 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_VS_15` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_VS_15: Register<spi_shader_user_data_vs_15::Layout> =
            Register::defined(RegisterSpace::Shader, 0x005b);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_VS_15`.
        pub mod spi_shader_user_data_vs_15 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_PGM_RSRC3_GS` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_PGM_RSRC3_GS: Register<spi_shader_pgm_rsrc3_gs::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0087);
        /// Typed field constants and layout marker for `SPI_SHADER_PGM_RSRC3_GS`.
        pub mod spi_shader_pgm_rsrc3_gs {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::r3::{CU_EN, LOCK_LOW_THRESHOLD, Layout, WAVE_LIMIT};
        }
        /// `SPI_SHADER_PGM_LO_GS` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_PGM_LO_GS: Register<spi_shader_pgm_lo_gs::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0088);
        /// Typed field constants and layout marker for `SPI_SHADER_PGM_LO_GS`.
        pub mod spi_shader_pgm_lo_gs {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::program_lo::{Layout, MEM_BASE};
        }
        /// `SPI_SHADER_PGM_HI_GS` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_PGM_HI_GS: Register<spi_shader_pgm_hi_gs::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0089);
        /// Typed field constants and layout marker for `SPI_SHADER_PGM_HI_GS`.
        pub mod spi_shader_pgm_hi_gs {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::program_hi::{Layout, MEM_BASE};
        }
        /// `SPI_SHADER_PGM_RSRC1_GS` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_PGM_RSRC1_GS: Register<spi_shader_pgm_rsrc1_gs::Layout> =
            Register::defined(RegisterSpace::Shader, 0x008a);
        /// Typed field constants and layout marker for `SPI_SHADER_PGM_RSRC1_GS`.
        pub mod spi_shader_pgm_rsrc1_gs {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::r1_gs::{
                CACHE_CTL, CDBG_USER, CU_GROUP_ENABLE, DEBUG_MODE, DX10_CLAMP, FLOAT_MODE,
                IEEE_MODE, Layout, PRIORITY, PRIV, SGPRS, VGPRS,
            };
        }
        /// `SPI_SHADER_PGM_RSRC2_GS` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_PGM_RSRC2_GS: Register<spi_shader_pgm_rsrc2_gs::Layout> =
            Register::defined(RegisterSpace::Shader, 0x008b);
        /// Typed field constants and layout marker for `SPI_SHADER_PGM_RSRC2_GS`.
        pub mod spi_shader_pgm_rsrc2_gs {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::r2_gs::{
                EXCP_EN, Layout, SCRATCH_EN, TRAP_PRESENT, USER_SGPR,
            };
        }
        /// `SPI_SHADER_USER_DATA_GS_0` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_GS_0: Register<spi_shader_user_data_gs_0::Layout> =
            Register::defined(RegisterSpace::Shader, 0x008c);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_GS_0`.
        pub mod spi_shader_user_data_gs_0 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_GS_1` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_GS_1: Register<spi_shader_user_data_gs_1::Layout> =
            Register::defined(RegisterSpace::Shader, 0x008d);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_GS_1`.
        pub mod spi_shader_user_data_gs_1 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_GS_2` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_GS_2: Register<spi_shader_user_data_gs_2::Layout> =
            Register::defined(RegisterSpace::Shader, 0x008e);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_GS_2`.
        pub mod spi_shader_user_data_gs_2 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_GS_3` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_GS_3: Register<spi_shader_user_data_gs_3::Layout> =
            Register::defined(RegisterSpace::Shader, 0x008f);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_GS_3`.
        pub mod spi_shader_user_data_gs_3 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_GS_4` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_GS_4: Register<spi_shader_user_data_gs_4::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0090);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_GS_4`.
        pub mod spi_shader_user_data_gs_4 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_GS_5` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_GS_5: Register<spi_shader_user_data_gs_5::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0091);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_GS_5`.
        pub mod spi_shader_user_data_gs_5 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_GS_6` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_GS_6: Register<spi_shader_user_data_gs_6::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0092);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_GS_6`.
        pub mod spi_shader_user_data_gs_6 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_GS_7` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_GS_7: Register<spi_shader_user_data_gs_7::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0093);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_GS_7`.
        pub mod spi_shader_user_data_gs_7 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_GS_8` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_GS_8: Register<spi_shader_user_data_gs_8::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0094);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_GS_8`.
        pub mod spi_shader_user_data_gs_8 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_GS_9` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_GS_9: Register<spi_shader_user_data_gs_9::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0095);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_GS_9`.
        pub mod spi_shader_user_data_gs_9 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_GS_10` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_GS_10: Register<spi_shader_user_data_gs_10::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0096);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_GS_10`.
        pub mod spi_shader_user_data_gs_10 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_GS_11` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_GS_11: Register<spi_shader_user_data_gs_11::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0097);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_GS_11`.
        pub mod spi_shader_user_data_gs_11 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_GS_12` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_GS_12: Register<spi_shader_user_data_gs_12::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0098);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_GS_12`.
        pub mod spi_shader_user_data_gs_12 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_GS_13` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_GS_13: Register<spi_shader_user_data_gs_13::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0099);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_GS_13`.
        pub mod spi_shader_user_data_gs_13 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_GS_14` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_GS_14: Register<spi_shader_user_data_gs_14::Layout> =
            Register::defined(RegisterSpace::Shader, 0x009a);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_GS_14`.
        pub mod spi_shader_user_data_gs_14 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_GS_15` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_GS_15: Register<spi_shader_user_data_gs_15::Layout> =
            Register::defined(RegisterSpace::Shader, 0x009b);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_GS_15`.
        pub mod spi_shader_user_data_gs_15 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_PGM_RSRC3_ES` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_PGM_RSRC3_ES: Register<spi_shader_pgm_rsrc3_es::Layout> =
            Register::defined(RegisterSpace::Shader, 0x00c7);
        /// Typed field constants and layout marker for `SPI_SHADER_PGM_RSRC3_ES`.
        pub mod spi_shader_pgm_rsrc3_es {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::r3::{CU_EN, LOCK_LOW_THRESHOLD, Layout, WAVE_LIMIT};
        }
        /// `SPI_SHADER_PGM_LO_ES` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_PGM_LO_ES: Register<spi_shader_pgm_lo_es::Layout> =
            Register::defined(RegisterSpace::Shader, 0x00c8);
        /// Typed field constants and layout marker for `SPI_SHADER_PGM_LO_ES`.
        pub mod spi_shader_pgm_lo_es {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::program_lo::{Layout, MEM_BASE};
        }
        /// `SPI_SHADER_PGM_HI_ES` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_PGM_HI_ES: Register<spi_shader_pgm_hi_es::Layout> =
            Register::defined(RegisterSpace::Shader, 0x00c9);
        /// Typed field constants and layout marker for `SPI_SHADER_PGM_HI_ES`.
        pub mod spi_shader_pgm_hi_es {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::program_hi::{Layout, MEM_BASE};
        }
        /// `SPI_SHADER_PGM_RSRC1_ES` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_PGM_RSRC1_ES: Register<spi_shader_pgm_rsrc1_es::Layout> =
            Register::defined(RegisterSpace::Shader, 0x00ca);
        /// Typed field constants and layout marker for `SPI_SHADER_PGM_RSRC1_ES`.
        pub mod spi_shader_pgm_rsrc1_es {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::r1_vs_es::{
                CACHE_CTL, CDBG_USER, CU_GROUP_ENABLE, DEBUG_MODE, DX10_CLAMP, FLOAT_MODE,
                IEEE_MODE, Layout, PRIORITY, PRIV, SGPRS, VGPR_COMP_CNT, VGPRS,
            };
        }
        /// `SPI_SHADER_PGM_RSRC2_ES` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_PGM_RSRC2_ES: Register<spi_shader_pgm_rsrc2_es::Layout> =
            Register::defined(RegisterSpace::Shader, 0x00cb);
        /// Typed field constants and layout marker for `SPI_SHADER_PGM_RSRC2_ES`.
        pub mod spi_shader_pgm_rsrc2_es {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::r2_es::{
                EXCP_EN, LDS_SIZE, Layout, OC_LDS_EN, SCRATCH_EN, TRAP_PRESENT, USER_SGPR,
            };
        }
        /// `SPI_SHADER_USER_DATA_ES_0` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_ES_0: Register<spi_shader_user_data_es_0::Layout> =
            Register::defined(RegisterSpace::Shader, 0x00cc);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_ES_0`.
        pub mod spi_shader_user_data_es_0 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_ES_1` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_ES_1: Register<spi_shader_user_data_es_1::Layout> =
            Register::defined(RegisterSpace::Shader, 0x00cd);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_ES_1`.
        pub mod spi_shader_user_data_es_1 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_ES_2` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_ES_2: Register<spi_shader_user_data_es_2::Layout> =
            Register::defined(RegisterSpace::Shader, 0x00ce);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_ES_2`.
        pub mod spi_shader_user_data_es_2 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_ES_3` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_ES_3: Register<spi_shader_user_data_es_3::Layout> =
            Register::defined(RegisterSpace::Shader, 0x00cf);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_ES_3`.
        pub mod spi_shader_user_data_es_3 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_ES_4` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_ES_4: Register<spi_shader_user_data_es_4::Layout> =
            Register::defined(RegisterSpace::Shader, 0x00d0);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_ES_4`.
        pub mod spi_shader_user_data_es_4 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_ES_5` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_ES_5: Register<spi_shader_user_data_es_5::Layout> =
            Register::defined(RegisterSpace::Shader, 0x00d1);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_ES_5`.
        pub mod spi_shader_user_data_es_5 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_ES_6` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_ES_6: Register<spi_shader_user_data_es_6::Layout> =
            Register::defined(RegisterSpace::Shader, 0x00d2);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_ES_6`.
        pub mod spi_shader_user_data_es_6 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_ES_7` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_ES_7: Register<spi_shader_user_data_es_7::Layout> =
            Register::defined(RegisterSpace::Shader, 0x00d3);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_ES_7`.
        pub mod spi_shader_user_data_es_7 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_ES_8` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_ES_8: Register<spi_shader_user_data_es_8::Layout> =
            Register::defined(RegisterSpace::Shader, 0x00d4);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_ES_8`.
        pub mod spi_shader_user_data_es_8 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_ES_9` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_ES_9: Register<spi_shader_user_data_es_9::Layout> =
            Register::defined(RegisterSpace::Shader, 0x00d5);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_ES_9`.
        pub mod spi_shader_user_data_es_9 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_ES_10` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_ES_10: Register<spi_shader_user_data_es_10::Layout> =
            Register::defined(RegisterSpace::Shader, 0x00d6);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_ES_10`.
        pub mod spi_shader_user_data_es_10 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_ES_11` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_ES_11: Register<spi_shader_user_data_es_11::Layout> =
            Register::defined(RegisterSpace::Shader, 0x00d7);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_ES_11`.
        pub mod spi_shader_user_data_es_11 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_ES_12` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_ES_12: Register<spi_shader_user_data_es_12::Layout> =
            Register::defined(RegisterSpace::Shader, 0x00d8);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_ES_12`.
        pub mod spi_shader_user_data_es_12 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_ES_13` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_ES_13: Register<spi_shader_user_data_es_13::Layout> =
            Register::defined(RegisterSpace::Shader, 0x00d9);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_ES_13`.
        pub mod spi_shader_user_data_es_13 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_ES_14` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_ES_14: Register<spi_shader_user_data_es_14::Layout> =
            Register::defined(RegisterSpace::Shader, 0x00da);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_ES_14`.
        pub mod spi_shader_user_data_es_14 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_ES_15` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_ES_15: Register<spi_shader_user_data_es_15::Layout> =
            Register::defined(RegisterSpace::Shader, 0x00db);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_ES_15`.
        pub mod spi_shader_user_data_es_15 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_PGM_RSRC3_HS` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_PGM_RSRC3_HS: Register<spi_shader_pgm_rsrc3_hs::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0107);
        /// Typed field constants and layout marker for `SPI_SHADER_PGM_RSRC3_HS`.
        pub mod spi_shader_pgm_rsrc3_hs {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::r3_hs::{LOCK_LOW_THRESHOLD, Layout, WAVE_LIMIT};
        }
        /// `SPI_SHADER_PGM_LO_HS` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_PGM_LO_HS: Register<spi_shader_pgm_lo_hs::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0108);
        /// Typed field constants and layout marker for `SPI_SHADER_PGM_LO_HS`.
        pub mod spi_shader_pgm_lo_hs {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::program_lo::{Layout, MEM_BASE};
        }
        /// `SPI_SHADER_PGM_HI_HS` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_PGM_HI_HS: Register<spi_shader_pgm_hi_hs::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0109);
        /// Typed field constants and layout marker for `SPI_SHADER_PGM_HI_HS`.
        pub mod spi_shader_pgm_hi_hs {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::program_hi::{Layout, MEM_BASE};
        }
        /// `SPI_SHADER_PGM_RSRC1_HS` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_PGM_RSRC1_HS: Register<spi_shader_pgm_rsrc1_hs::Layout> =
            Register::defined(RegisterSpace::Shader, 0x010a);
        /// Typed field constants and layout marker for `SPI_SHADER_PGM_RSRC1_HS`.
        pub mod spi_shader_pgm_rsrc1_hs {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::r1_hs::{
                CACHE_CTL, CDBG_USER, DEBUG_MODE, DX10_CLAMP, FLOAT_MODE, IEEE_MODE, Layout,
                PRIORITY, PRIV, SGPRS, VGPRS,
            };
        }
        /// `SPI_SHADER_PGM_RSRC2_HS` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_PGM_RSRC2_HS: Register<spi_shader_pgm_rsrc2_hs::Layout> =
            Register::defined(RegisterSpace::Shader, 0x010b);
        /// Typed field constants and layout marker for `SPI_SHADER_PGM_RSRC2_HS`.
        pub mod spi_shader_pgm_rsrc2_hs {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::r2_hs::{
                EXCP_EN, Layout, OC_LDS_EN, SCRATCH_EN, TG_SIZE_EN, TRAP_PRESENT, USER_SGPR,
            };
        }
        /// `SPI_SHADER_USER_DATA_HS_0` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_HS_0: Register<spi_shader_user_data_hs_0::Layout> =
            Register::defined(RegisterSpace::Shader, 0x010c);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_HS_0`.
        pub mod spi_shader_user_data_hs_0 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_HS_1` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_HS_1: Register<spi_shader_user_data_hs_1::Layout> =
            Register::defined(RegisterSpace::Shader, 0x010d);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_HS_1`.
        pub mod spi_shader_user_data_hs_1 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_HS_2` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_HS_2: Register<spi_shader_user_data_hs_2::Layout> =
            Register::defined(RegisterSpace::Shader, 0x010e);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_HS_2`.
        pub mod spi_shader_user_data_hs_2 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_HS_3` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_HS_3: Register<spi_shader_user_data_hs_3::Layout> =
            Register::defined(RegisterSpace::Shader, 0x010f);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_HS_3`.
        pub mod spi_shader_user_data_hs_3 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_HS_4` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_HS_4: Register<spi_shader_user_data_hs_4::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0110);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_HS_4`.
        pub mod spi_shader_user_data_hs_4 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_HS_5` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_HS_5: Register<spi_shader_user_data_hs_5::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0111);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_HS_5`.
        pub mod spi_shader_user_data_hs_5 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_HS_6` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_HS_6: Register<spi_shader_user_data_hs_6::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0112);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_HS_6`.
        pub mod spi_shader_user_data_hs_6 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_HS_7` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_HS_7: Register<spi_shader_user_data_hs_7::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0113);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_HS_7`.
        pub mod spi_shader_user_data_hs_7 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_HS_8` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_HS_8: Register<spi_shader_user_data_hs_8::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0114);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_HS_8`.
        pub mod spi_shader_user_data_hs_8 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_HS_9` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_HS_9: Register<spi_shader_user_data_hs_9::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0115);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_HS_9`.
        pub mod spi_shader_user_data_hs_9 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_HS_10` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_HS_10: Register<spi_shader_user_data_hs_10::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0116);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_HS_10`.
        pub mod spi_shader_user_data_hs_10 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_HS_11` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_HS_11: Register<spi_shader_user_data_hs_11::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0117);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_HS_11`.
        pub mod spi_shader_user_data_hs_11 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_HS_12` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_HS_12: Register<spi_shader_user_data_hs_12::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0118);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_HS_12`.
        pub mod spi_shader_user_data_hs_12 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_HS_13` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_HS_13: Register<spi_shader_user_data_hs_13::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0119);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_HS_13`.
        pub mod spi_shader_user_data_hs_13 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_HS_14` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_HS_14: Register<spi_shader_user_data_hs_14::Layout> =
            Register::defined(RegisterSpace::Shader, 0x011a);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_HS_14`.
        pub mod spi_shader_user_data_hs_14 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_HS_15` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_HS_15: Register<spi_shader_user_data_hs_15::Layout> =
            Register::defined(RegisterSpace::Shader, 0x011b);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_HS_15`.
        pub mod spi_shader_user_data_hs_15 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_PGM_RSRC3_LS` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_PGM_RSRC3_LS: Register<spi_shader_pgm_rsrc3_ls::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0147);
        /// Typed field constants and layout marker for `SPI_SHADER_PGM_RSRC3_LS`.
        pub mod spi_shader_pgm_rsrc3_ls {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::r3::{CU_EN, LOCK_LOW_THRESHOLD, Layout, WAVE_LIMIT};
        }
        /// `SPI_SHADER_PGM_LO_LS` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_PGM_LO_LS: Register<spi_shader_pgm_lo_ls::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0148);
        /// Typed field constants and layout marker for `SPI_SHADER_PGM_LO_LS`.
        pub mod spi_shader_pgm_lo_ls {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::program_lo::{Layout, MEM_BASE};
        }
        /// `SPI_SHADER_PGM_HI_LS` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_PGM_HI_LS: Register<spi_shader_pgm_hi_ls::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0149);
        /// Typed field constants and layout marker for `SPI_SHADER_PGM_HI_LS`.
        pub mod spi_shader_pgm_hi_ls {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::program_hi::{Layout, MEM_BASE};
        }
        /// `SPI_SHADER_PGM_RSRC1_LS` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_PGM_RSRC1_LS: Register<spi_shader_pgm_rsrc1_ls::Layout> =
            Register::defined(RegisterSpace::Shader, 0x014a);
        /// Typed field constants and layout marker for `SPI_SHADER_PGM_RSRC1_LS`.
        pub mod spi_shader_pgm_rsrc1_ls {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::r1_ls::{
                CACHE_CTL, CDBG_USER, DEBUG_MODE, DX10_CLAMP, FLOAT_MODE, IEEE_MODE, Layout,
                PRIORITY, PRIV, SGPRS, VGPR_COMP_CNT, VGPRS,
            };
        }
        /// `SPI_SHADER_PGM_RSRC2_LS` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_PGM_RSRC2_LS: Register<spi_shader_pgm_rsrc2_ls::Layout> =
            Register::defined(RegisterSpace::Shader, 0x014b);
        /// Typed field constants and layout marker for `SPI_SHADER_PGM_RSRC2_LS`.
        pub mod spi_shader_pgm_rsrc2_ls {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::r2_ls::{
                EXCP_EN, LDS_SIZE, Layout, SCRATCH_EN, TRAP_PRESENT, USER_SGPR,
            };
        }
        /// `SPI_SHADER_USER_DATA_LS_0` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_LS_0: Register<spi_shader_user_data_ls_0::Layout> =
            Register::defined(RegisterSpace::Shader, 0x014c);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_LS_0`.
        pub mod spi_shader_user_data_ls_0 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_LS_1` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_LS_1: Register<spi_shader_user_data_ls_1::Layout> =
            Register::defined(RegisterSpace::Shader, 0x014d);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_LS_1`.
        pub mod spi_shader_user_data_ls_1 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_LS_2` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_LS_2: Register<spi_shader_user_data_ls_2::Layout> =
            Register::defined(RegisterSpace::Shader, 0x014e);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_LS_2`.
        pub mod spi_shader_user_data_ls_2 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_LS_3` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_LS_3: Register<spi_shader_user_data_ls_3::Layout> =
            Register::defined(RegisterSpace::Shader, 0x014f);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_LS_3`.
        pub mod spi_shader_user_data_ls_3 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_LS_4` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_LS_4: Register<spi_shader_user_data_ls_4::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0150);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_LS_4`.
        pub mod spi_shader_user_data_ls_4 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_LS_5` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_LS_5: Register<spi_shader_user_data_ls_5::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0151);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_LS_5`.
        pub mod spi_shader_user_data_ls_5 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_LS_6` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_LS_6: Register<spi_shader_user_data_ls_6::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0152);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_LS_6`.
        pub mod spi_shader_user_data_ls_6 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_LS_7` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_LS_7: Register<spi_shader_user_data_ls_7::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0153);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_LS_7`.
        pub mod spi_shader_user_data_ls_7 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_LS_8` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_LS_8: Register<spi_shader_user_data_ls_8::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0154);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_LS_8`.
        pub mod spi_shader_user_data_ls_8 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_LS_9` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_LS_9: Register<spi_shader_user_data_ls_9::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0155);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_LS_9`.
        pub mod spi_shader_user_data_ls_9 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_LS_10` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_LS_10: Register<spi_shader_user_data_ls_10::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0156);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_LS_10`.
        pub mod spi_shader_user_data_ls_10 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_LS_11` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_LS_11: Register<spi_shader_user_data_ls_11::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0157);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_LS_11`.
        pub mod spi_shader_user_data_ls_11 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_LS_12` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_LS_12: Register<spi_shader_user_data_ls_12::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0158);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_LS_12`.
        pub mod spi_shader_user_data_ls_12 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_LS_13` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_LS_13: Register<spi_shader_user_data_ls_13::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0159);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_LS_13`.
        pub mod spi_shader_user_data_ls_13 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_LS_14` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_LS_14: Register<spi_shader_user_data_ls_14::Layout> =
            Register::defined(RegisterSpace::Shader, 0x015a);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_LS_14`.
        pub mod spi_shader_user_data_ls_14 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `SPI_SHADER_USER_DATA_LS_15` descriptor; addresses and offsets are in dwords.
        pub const SPI_SHADER_USER_DATA_LS_15: Register<spi_shader_user_data_ls_15::Layout> =
            Register::defined(RegisterSpace::Shader, 0x015b);
        /// Typed field constants and layout marker for `SPI_SHADER_USER_DATA_LS_15`.
        pub mod spi_shader_user_data_ls_15 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `COMPUTE_DISPATCH_INITIATOR` descriptor; addresses and offsets are in dwords.
        pub const COMPUTE_DISPATCH_INITIATOR: Register<compute_dispatch_initiator::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0200);
        /// Typed field constants and layout marker for `COMPUTE_DISPATCH_INITIATOR`.
        pub mod compute_dispatch_initiator {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::dispatch::{
                COMPUTE_SHADER_EN, DATA_ATC, DISPATCH_CACHE_CNTL, FORCE_START_AT_000, Layout,
                ORDER_MODE, ORDERED_APPEND_ENBL, ORDERED_APPEND_MODE, PARTIAL_TG_EN, RESTORE,
                SCALAR_L1_INV_VOL, USE_THREAD_DIMENSIONS, VECTOR_L1_INV_VOL,
            };
        }
        /// `COMPUTE_DIM_X` descriptor; addresses and offsets are in dwords.
        pub const COMPUTE_DIM_X: Register<compute_dim_x::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0201);
        /// Typed field constants and layout marker for `COMPUTE_DIM_X`.
        pub mod compute_dim_x {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `COMPUTE_DIM_Y` descriptor; addresses and offsets are in dwords.
        pub const COMPUTE_DIM_Y: Register<compute_dim_y::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0202);
        /// Typed field constants and layout marker for `COMPUTE_DIM_Y`.
        pub mod compute_dim_y {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `COMPUTE_DIM_Z` descriptor; addresses and offsets are in dwords.
        pub const COMPUTE_DIM_Z: Register<compute_dim_z::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0203);
        /// Typed field constants and layout marker for `COMPUTE_DIM_Z`.
        pub mod compute_dim_z {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `COMPUTE_START_X` descriptor; addresses and offsets are in dwords.
        pub const COMPUTE_START_X: Register<compute_start_x::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0204);
        /// Typed field constants and layout marker for `COMPUTE_START_X`.
        pub mod compute_start_x {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `COMPUTE_START_Y` descriptor; addresses and offsets are in dwords.
        pub const COMPUTE_START_Y: Register<compute_start_y::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0205);
        /// Typed field constants and layout marker for `COMPUTE_START_Y`.
        pub mod compute_start_y {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `COMPUTE_START_Z` descriptor; addresses and offsets are in dwords.
        pub const COMPUTE_START_Z: Register<compute_start_z::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0206);
        /// Typed field constants and layout marker for `COMPUTE_START_Z`.
        pub mod compute_start_z {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `COMPUTE_NUM_THREAD_X` descriptor; addresses and offsets are in dwords.
        pub const COMPUTE_NUM_THREAD_X: Register<compute_num_thread_x::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0207);
        /// Typed field constants and layout marker for `COMPUTE_NUM_THREAD_X`.
        pub mod compute_num_thread_x {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::thread::{Layout, NUM_THREAD_FULL, NUM_THREAD_PARTIAL};
        }
        /// `COMPUTE_NUM_THREAD_Y` descriptor; addresses and offsets are in dwords.
        pub const COMPUTE_NUM_THREAD_Y: Register<compute_num_thread_y::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0208);
        /// Typed field constants and layout marker for `COMPUTE_NUM_THREAD_Y`.
        pub mod compute_num_thread_y {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::thread::{Layout, NUM_THREAD_FULL, NUM_THREAD_PARTIAL};
        }
        /// `COMPUTE_NUM_THREAD_Z` descriptor; addresses and offsets are in dwords.
        pub const COMPUTE_NUM_THREAD_Z: Register<compute_num_thread_z::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0209);
        /// Typed field constants and layout marker for `COMPUTE_NUM_THREAD_Z`.
        pub mod compute_num_thread_z {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::thread::{Layout, NUM_THREAD_FULL, NUM_THREAD_PARTIAL};
        }
        /// `COMPUTE_PGM_LO` descriptor; addresses and offsets are in dwords.
        pub const COMPUTE_PGM_LO: Register<compute_pgm_lo::Layout> =
            Register::defined(RegisterSpace::Shader, 0x020c);
        /// Typed field constants and layout marker for `COMPUTE_PGM_LO`.
        pub mod compute_pgm_lo {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `COMPUTE_PGM_HI` descriptor; addresses and offsets are in dwords.
        pub const COMPUTE_PGM_HI: Register<compute_pgm_hi::Layout> =
            Register::defined(RegisterSpace::Shader, 0x020d);
        /// Typed field constants and layout marker for `COMPUTE_PGM_HI`.
        pub mod compute_pgm_hi {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::compute_hi::{DATA, INST_ATC, Layout};
        }
        /// `COMPUTE_PGM_RSRC1` descriptor; addresses and offsets are in dwords.
        pub const COMPUTE_PGM_RSRC1: Register<compute_pgm_rsrc1::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0212);
        /// Typed field constants and layout marker for `COMPUTE_PGM_RSRC1`.
        pub mod compute_pgm_rsrc1 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::r1_cs::{
                BULKY, CDBG_USER, DEBUG_MODE, DX10_CLAMP, FLOAT_MODE, IEEE_MODE, Layout, PRIORITY,
                PRIV, SGPRS, VGPRS,
            };
        }
        /// `COMPUTE_PGM_RSRC2` descriptor; addresses and offsets are in dwords.
        pub const COMPUTE_PGM_RSRC2: Register<compute_pgm_rsrc2::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0213);
        /// Typed field constants and layout marker for `COMPUTE_PGM_RSRC2`.
        pub mod compute_pgm_rsrc2 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::r2_cs::{
                EXCP_EN, EXCP_EN_MSB, LDS_SIZE, Layout, SCRATCH_EN, TG_SIZE_EN, TGID_X_EN,
                TGID_Y_EN, TGID_Z_EN, TIDIG_COMP_CNT, TRAP_PRESENT, USER_SGPR,
            };
        }
        /// `COMPUTE_RESOURCE_LIMITS` descriptor; addresses and offsets are in dwords.
        pub const COMPUTE_RESOURCE_LIMITS: Register<compute_resource_limits::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0215);
        /// Typed field constants and layout marker for `COMPUTE_RESOURCE_LIMITS`.
        pub mod compute_resource_limits {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `COMPUTE_STATIC_THREAD_MGMT_SE0` descriptor; addresses and offsets are in dwords.
        pub const COMPUTE_STATIC_THREAD_MGMT_SE0: Register<compute_static_thread_mgmt_se0::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0216);
        /// Typed field constants and layout marker for `COMPUTE_STATIC_THREAD_MGMT_SE0`.
        pub mod compute_static_thread_mgmt_se0 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `COMPUTE_STATIC_THREAD_MGMT_SE1` descriptor; addresses and offsets are in dwords.
        pub const COMPUTE_STATIC_THREAD_MGMT_SE1: Register<compute_static_thread_mgmt_se1::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0217);
        /// Typed field constants and layout marker for `COMPUTE_STATIC_THREAD_MGMT_SE1`.
        pub mod compute_static_thread_mgmt_se1 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `COMPUTE_TMPRING_SIZE` descriptor; addresses and offsets are in dwords.
        pub const COMPUTE_TMPRING_SIZE: Register<compute_tmpring_size::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0218);
        /// Typed field constants and layout marker for `COMPUTE_TMPRING_SIZE`.
        pub mod compute_tmpring_size {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `COMPUTE_STATIC_THREAD_MGMT_SE2` descriptor; addresses and offsets are in dwords.
        pub const COMPUTE_STATIC_THREAD_MGMT_SE2: Register<compute_static_thread_mgmt_se2::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0219);
        /// Typed field constants and layout marker for `COMPUTE_STATIC_THREAD_MGMT_SE2`.
        pub mod compute_static_thread_mgmt_se2 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `COMPUTE_STATIC_THREAD_MGMT_SE3` descriptor; addresses and offsets are in dwords.
        pub const COMPUTE_STATIC_THREAD_MGMT_SE3: Register<compute_static_thread_mgmt_se3::Layout> =
            Register::defined(RegisterSpace::Shader, 0x021a);
        /// Typed field constants and layout marker for `COMPUTE_STATIC_THREAD_MGMT_SE3`.
        pub mod compute_static_thread_mgmt_se3 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `COMPUTE_RESTART_X` descriptor; addresses and offsets are in dwords.
        pub const COMPUTE_RESTART_X: Register<compute_restart_x::Layout> =
            Register::defined(RegisterSpace::Shader, 0x021b);
        /// Typed field constants and layout marker for `COMPUTE_RESTART_X`.
        pub mod compute_restart_x {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `COMPUTE_RESTART_Y` descriptor; addresses and offsets are in dwords.
        pub const COMPUTE_RESTART_Y: Register<compute_restart_y::Layout> =
            Register::defined(RegisterSpace::Shader, 0x021c);
        /// Typed field constants and layout marker for `COMPUTE_RESTART_Y`.
        pub mod compute_restart_y {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `COMPUTE_RESTART_Z` descriptor; addresses and offsets are in dwords.
        pub const COMPUTE_RESTART_Z: Register<compute_restart_z::Layout> =
            Register::defined(RegisterSpace::Shader, 0x021d);
        /// Typed field constants and layout marker for `COMPUTE_RESTART_Z`.
        pub mod compute_restart_z {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `COMPUTE_USER_DATA_0` descriptor; addresses and offsets are in dwords.
        pub const COMPUTE_USER_DATA_0: Register<compute_user_data_0::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0240);
        /// Typed field constants and layout marker for `COMPUTE_USER_DATA_0`.
        pub mod compute_user_data_0 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `COMPUTE_USER_DATA_1` descriptor; addresses and offsets are in dwords.
        pub const COMPUTE_USER_DATA_1: Register<compute_user_data_1::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0241);
        /// Typed field constants and layout marker for `COMPUTE_USER_DATA_1`.
        pub mod compute_user_data_1 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `COMPUTE_USER_DATA_2` descriptor; addresses and offsets are in dwords.
        pub const COMPUTE_USER_DATA_2: Register<compute_user_data_2::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0242);
        /// Typed field constants and layout marker for `COMPUTE_USER_DATA_2`.
        pub mod compute_user_data_2 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `COMPUTE_USER_DATA_3` descriptor; addresses and offsets are in dwords.
        pub const COMPUTE_USER_DATA_3: Register<compute_user_data_3::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0243);
        /// Typed field constants and layout marker for `COMPUTE_USER_DATA_3`.
        pub mod compute_user_data_3 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `COMPUTE_USER_DATA_4` descriptor; addresses and offsets are in dwords.
        pub const COMPUTE_USER_DATA_4: Register<compute_user_data_4::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0244);
        /// Typed field constants and layout marker for `COMPUTE_USER_DATA_4`.
        pub mod compute_user_data_4 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `COMPUTE_USER_DATA_5` descriptor; addresses and offsets are in dwords.
        pub const COMPUTE_USER_DATA_5: Register<compute_user_data_5::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0245);
        /// Typed field constants and layout marker for `COMPUTE_USER_DATA_5`.
        pub mod compute_user_data_5 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `COMPUTE_USER_DATA_6` descriptor; addresses and offsets are in dwords.
        pub const COMPUTE_USER_DATA_6: Register<compute_user_data_6::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0246);
        /// Typed field constants and layout marker for `COMPUTE_USER_DATA_6`.
        pub mod compute_user_data_6 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `COMPUTE_USER_DATA_7` descriptor; addresses and offsets are in dwords.
        pub const COMPUTE_USER_DATA_7: Register<compute_user_data_7::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0247);
        /// Typed field constants and layout marker for `COMPUTE_USER_DATA_7`.
        pub mod compute_user_data_7 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `COMPUTE_USER_DATA_8` descriptor; addresses and offsets are in dwords.
        pub const COMPUTE_USER_DATA_8: Register<compute_user_data_8::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0248);
        /// Typed field constants and layout marker for `COMPUTE_USER_DATA_8`.
        pub mod compute_user_data_8 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `COMPUTE_USER_DATA_9` descriptor; addresses and offsets are in dwords.
        pub const COMPUTE_USER_DATA_9: Register<compute_user_data_9::Layout> =
            Register::defined(RegisterSpace::Shader, 0x0249);
        /// Typed field constants and layout marker for `COMPUTE_USER_DATA_9`.
        pub mod compute_user_data_9 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `COMPUTE_USER_DATA_10` descriptor; addresses and offsets are in dwords.
        pub const COMPUTE_USER_DATA_10: Register<compute_user_data_10::Layout> =
            Register::defined(RegisterSpace::Shader, 0x024a);
        /// Typed field constants and layout marker for `COMPUTE_USER_DATA_10`.
        pub mod compute_user_data_10 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `COMPUTE_USER_DATA_11` descriptor; addresses and offsets are in dwords.
        pub const COMPUTE_USER_DATA_11: Register<compute_user_data_11::Layout> =
            Register::defined(RegisterSpace::Shader, 0x024b);
        /// Typed field constants and layout marker for `COMPUTE_USER_DATA_11`.
        pub mod compute_user_data_11 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `COMPUTE_USER_DATA_12` descriptor; addresses and offsets are in dwords.
        pub const COMPUTE_USER_DATA_12: Register<compute_user_data_12::Layout> =
            Register::defined(RegisterSpace::Shader, 0x024c);
        /// Typed field constants and layout marker for `COMPUTE_USER_DATA_12`.
        pub mod compute_user_data_12 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `COMPUTE_USER_DATA_13` descriptor; addresses and offsets are in dwords.
        pub const COMPUTE_USER_DATA_13: Register<compute_user_data_13::Layout> =
            Register::defined(RegisterSpace::Shader, 0x024d);
        /// Typed field constants and layout marker for `COMPUTE_USER_DATA_13`.
        pub mod compute_user_data_13 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `COMPUTE_USER_DATA_14` descriptor; addresses and offsets are in dwords.
        pub const COMPUTE_USER_DATA_14: Register<compute_user_data_14::Layout> =
            Register::defined(RegisterSpace::Shader, 0x024e);
        /// Typed field constants and layout marker for `COMPUTE_USER_DATA_14`.
        pub mod compute_user_data_14 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// `COMPUTE_USER_DATA_15` descriptor; addresses and offsets are in dwords.
        pub const COMPUTE_USER_DATA_15: Register<compute_user_data_15::Layout> =
            Register::defined(RegisterSpace::Shader, 0x024f);
        /// Typed field constants and layout marker for `COMPUTE_USER_DATA_15`.
        pub mod compute_user_data_15 {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::data::{DATA, Layout};
        }
        /// Returns the typed descriptor for slots 0 through 15; other indices return `None`.
        #[must_use]
        pub const fn spi_shader_user_data_ps(
            index: usize,
        ) -> Option<Register<spi_shader_user_data_ps_0::Layout>> {
            const MEMBERS: [Register<spi_shader_user_data_ps_0::Layout>; 16] = [
                SPI_SHADER_USER_DATA_PS_0,
                SPI_SHADER_USER_DATA_PS_1,
                SPI_SHADER_USER_DATA_PS_2,
                SPI_SHADER_USER_DATA_PS_3,
                SPI_SHADER_USER_DATA_PS_4,
                SPI_SHADER_USER_DATA_PS_5,
                SPI_SHADER_USER_DATA_PS_6,
                SPI_SHADER_USER_DATA_PS_7,
                SPI_SHADER_USER_DATA_PS_8,
                SPI_SHADER_USER_DATA_PS_9,
                SPI_SHADER_USER_DATA_PS_10,
                SPI_SHADER_USER_DATA_PS_11,
                SPI_SHADER_USER_DATA_PS_12,
                SPI_SHADER_USER_DATA_PS_13,
                SPI_SHADER_USER_DATA_PS_14,
                SPI_SHADER_USER_DATA_PS_15,
            ];
            if index < 16 {
                Some(MEMBERS[index])
            } else {
                None
            }
        }
        /// Returns the typed descriptor for slots 0 through 15; other indices return `None`.
        #[must_use]
        pub const fn spi_shader_user_data_vs(
            index: usize,
        ) -> Option<Register<spi_shader_user_data_vs_0::Layout>> {
            const MEMBERS: [Register<spi_shader_user_data_vs_0::Layout>; 16] = [
                SPI_SHADER_USER_DATA_VS_0,
                SPI_SHADER_USER_DATA_VS_1,
                SPI_SHADER_USER_DATA_VS_2,
                SPI_SHADER_USER_DATA_VS_3,
                SPI_SHADER_USER_DATA_VS_4,
                SPI_SHADER_USER_DATA_VS_5,
                SPI_SHADER_USER_DATA_VS_6,
                SPI_SHADER_USER_DATA_VS_7,
                SPI_SHADER_USER_DATA_VS_8,
                SPI_SHADER_USER_DATA_VS_9,
                SPI_SHADER_USER_DATA_VS_10,
                SPI_SHADER_USER_DATA_VS_11,
                SPI_SHADER_USER_DATA_VS_12,
                SPI_SHADER_USER_DATA_VS_13,
                SPI_SHADER_USER_DATA_VS_14,
                SPI_SHADER_USER_DATA_VS_15,
            ];
            if index < 16 {
                Some(MEMBERS[index])
            } else {
                None
            }
        }
        /// Returns the typed descriptor for slots 0 through 15; other indices return `None`.
        #[must_use]
        pub const fn spi_shader_user_data_gs(
            index: usize,
        ) -> Option<Register<spi_shader_user_data_gs_0::Layout>> {
            const MEMBERS: [Register<spi_shader_user_data_gs_0::Layout>; 16] = [
                SPI_SHADER_USER_DATA_GS_0,
                SPI_SHADER_USER_DATA_GS_1,
                SPI_SHADER_USER_DATA_GS_2,
                SPI_SHADER_USER_DATA_GS_3,
                SPI_SHADER_USER_DATA_GS_4,
                SPI_SHADER_USER_DATA_GS_5,
                SPI_SHADER_USER_DATA_GS_6,
                SPI_SHADER_USER_DATA_GS_7,
                SPI_SHADER_USER_DATA_GS_8,
                SPI_SHADER_USER_DATA_GS_9,
                SPI_SHADER_USER_DATA_GS_10,
                SPI_SHADER_USER_DATA_GS_11,
                SPI_SHADER_USER_DATA_GS_12,
                SPI_SHADER_USER_DATA_GS_13,
                SPI_SHADER_USER_DATA_GS_14,
                SPI_SHADER_USER_DATA_GS_15,
            ];
            if index < 16 {
                Some(MEMBERS[index])
            } else {
                None
            }
        }
        /// Returns the typed descriptor for slots 0 through 15; other indices return `None`.
        #[must_use]
        pub const fn spi_shader_user_data_es(
            index: usize,
        ) -> Option<Register<spi_shader_user_data_es_0::Layout>> {
            const MEMBERS: [Register<spi_shader_user_data_es_0::Layout>; 16] = [
                SPI_SHADER_USER_DATA_ES_0,
                SPI_SHADER_USER_DATA_ES_1,
                SPI_SHADER_USER_DATA_ES_2,
                SPI_SHADER_USER_DATA_ES_3,
                SPI_SHADER_USER_DATA_ES_4,
                SPI_SHADER_USER_DATA_ES_5,
                SPI_SHADER_USER_DATA_ES_6,
                SPI_SHADER_USER_DATA_ES_7,
                SPI_SHADER_USER_DATA_ES_8,
                SPI_SHADER_USER_DATA_ES_9,
                SPI_SHADER_USER_DATA_ES_10,
                SPI_SHADER_USER_DATA_ES_11,
                SPI_SHADER_USER_DATA_ES_12,
                SPI_SHADER_USER_DATA_ES_13,
                SPI_SHADER_USER_DATA_ES_14,
                SPI_SHADER_USER_DATA_ES_15,
            ];
            if index < 16 {
                Some(MEMBERS[index])
            } else {
                None
            }
        }
        /// Returns the typed descriptor for slots 0 through 15; other indices return `None`.
        #[must_use]
        pub const fn spi_shader_user_data_hs(
            index: usize,
        ) -> Option<Register<spi_shader_user_data_hs_0::Layout>> {
            const MEMBERS: [Register<spi_shader_user_data_hs_0::Layout>; 16] = [
                SPI_SHADER_USER_DATA_HS_0,
                SPI_SHADER_USER_DATA_HS_1,
                SPI_SHADER_USER_DATA_HS_2,
                SPI_SHADER_USER_DATA_HS_3,
                SPI_SHADER_USER_DATA_HS_4,
                SPI_SHADER_USER_DATA_HS_5,
                SPI_SHADER_USER_DATA_HS_6,
                SPI_SHADER_USER_DATA_HS_7,
                SPI_SHADER_USER_DATA_HS_8,
                SPI_SHADER_USER_DATA_HS_9,
                SPI_SHADER_USER_DATA_HS_10,
                SPI_SHADER_USER_DATA_HS_11,
                SPI_SHADER_USER_DATA_HS_12,
                SPI_SHADER_USER_DATA_HS_13,
                SPI_SHADER_USER_DATA_HS_14,
                SPI_SHADER_USER_DATA_HS_15,
            ];
            if index < 16 {
                Some(MEMBERS[index])
            } else {
                None
            }
        }
        /// Returns the typed descriptor for slots 0 through 15; other indices return `None`.
        #[must_use]
        pub const fn spi_shader_user_data_ls(
            index: usize,
        ) -> Option<Register<spi_shader_user_data_ls_0::Layout>> {
            const MEMBERS: [Register<spi_shader_user_data_ls_0::Layout>; 16] = [
                SPI_SHADER_USER_DATA_LS_0,
                SPI_SHADER_USER_DATA_LS_1,
                SPI_SHADER_USER_DATA_LS_2,
                SPI_SHADER_USER_DATA_LS_3,
                SPI_SHADER_USER_DATA_LS_4,
                SPI_SHADER_USER_DATA_LS_5,
                SPI_SHADER_USER_DATA_LS_6,
                SPI_SHADER_USER_DATA_LS_7,
                SPI_SHADER_USER_DATA_LS_8,
                SPI_SHADER_USER_DATA_LS_9,
                SPI_SHADER_USER_DATA_LS_10,
                SPI_SHADER_USER_DATA_LS_11,
                SPI_SHADER_USER_DATA_LS_12,
                SPI_SHADER_USER_DATA_LS_13,
                SPI_SHADER_USER_DATA_LS_14,
                SPI_SHADER_USER_DATA_LS_15,
            ];
            if index < 16 {
                Some(MEMBERS[index])
            } else {
                None
            }
        }
        /// Returns the typed descriptor for slots 0 through 15; other indices return `None`.
        #[must_use]
        pub const fn compute_user_data(
            index: usize,
        ) -> Option<Register<compute_user_data_0::Layout>> {
            const MEMBERS: [Register<compute_user_data_0::Layout>; 16] = [
                COMPUTE_USER_DATA_0,
                COMPUTE_USER_DATA_1,
                COMPUTE_USER_DATA_2,
                COMPUTE_USER_DATA_3,
                COMPUTE_USER_DATA_4,
                COMPUTE_USER_DATA_5,
                COMPUTE_USER_DATA_6,
                COMPUTE_USER_DATA_7,
                COMPUTE_USER_DATA_8,
                COMPUTE_USER_DATA_9,
                COMPUTE_USER_DATA_10,
                COMPUTE_USER_DATA_11,
                COMPUTE_USER_DATA_12,
                COMPUTE_USER_DATA_13,
                COMPUTE_USER_DATA_14,
                COMPUTE_USER_DATA_15,
            ];
            if index < 16 {
                Some(MEMBERS[index])
            } else {
                None
            }
        }
    }
    /// Typed descriptors in the `Uconfig` register space.
    pub mod uconfig {
        use super::{Register, RegisterSpace, field_layouts};
        /// `VGT_PRIMITIVE_TYPE` descriptor; addresses and offsets are in dwords.
        pub const VGT_PRIMITIVE_TYPE: Register<vgt_primitive_type::Layout> =
            Register::defined(RegisterSpace::Uconfig, 0x0242);
        /// Typed field constants and layout marker for `VGT_PRIMITIVE_TYPE`.
        pub mod vgt_primitive_type {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::primitive::{Layout, PRIM_TYPE};
        }
        /// `VGT_INDEX_TYPE` descriptor; addresses and offsets are in dwords.
        pub const VGT_INDEX_TYPE: Register<vgt_index_type::Layout> =
            Register::defined(RegisterSpace::Uconfig, 0x0243);
        /// Typed field constants and layout marker for `VGT_INDEX_TYPE`.
        pub mod vgt_index_type {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::index::{INDEX_TYPE, Layout};
        }
        /// `VGT_NUM_INDICES` descriptor; addresses and offsets are in dwords.
        pub const VGT_NUM_INDICES: Register<vgt_num_indices::Layout> =
            Register::defined(RegisterSpace::Uconfig, 0x024c);
        /// Typed field constants and layout marker for `VGT_NUM_INDICES`.
        pub mod vgt_num_indices {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `VGT_NUM_INSTANCES` descriptor; addresses and offsets are in dwords.
        pub const VGT_NUM_INSTANCES: Register<vgt_num_instances::Layout> =
            Register::defined(RegisterSpace::Uconfig, 0x024d);
        /// Typed field constants and layout marker for `VGT_NUM_INSTANCES`.
        pub mod vgt_num_instances {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `VGT_HS_OFFCHIP_PARAM` descriptor; addresses and offsets are in dwords.
        pub const VGT_HS_OFFCHIP_PARAM: Register<vgt_hs_offchip_param::Layout> =
            Register::defined(RegisterSpace::Uconfig, 0x024f);
        /// Typed field constants and layout marker for `VGT_HS_OFFCHIP_PARAM`.
        pub mod vgt_hs_offchip_param {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
        /// `VGT_TF_MEMORY_BASE` descriptor; addresses and offsets are in dwords.
        pub const VGT_TF_MEMORY_BASE: Register<vgt_tf_memory_base::Layout> =
            Register::defined(RegisterSpace::Uconfig, 0x0250);
        /// Typed field constants and layout marker for `VGT_TF_MEMORY_BASE`.
        pub mod vgt_tf_memory_base {
            /// Re-exported checked fields; each accepts only a matching layout.
            pub use super::field_layouts::opaque::Layout;
        }
    }
}
#[cfg(test)]
const TYPED_REGISTERS: &[RegisterInfo] = &[
    RegisterInfo {
        address: regs::config::VGT_CACHE_INVALIDATION.address(),
        name: "VGT_CACHE_INVALIDATION",
        space: regs::config::VGT_CACHE_INVALIDATION.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::config::VGT_GS_VERTEX_REUSE.address(),
        name: "VGT_GS_VERTEX_REUSE",
        space: regs::config::VGT_GS_VERTEX_REUSE.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_PGM_RSRC3_PS.address(),
        name: "SPI_SHADER_PGM_RSRC3_PS",
        space: regs::shader::SPI_SHADER_PGM_RSRC3_PS.space(),
        fields: &[
            FieldInfo {
                name: "CU_EN",
                field: regs::shader::spi_shader_pgm_rsrc3_ps::CU_EN.bits(),
            },
            FieldInfo {
                name: "WAVE_LIMIT",
                field: regs::shader::spi_shader_pgm_rsrc3_ps::WAVE_LIMIT.bits(),
            },
            FieldInfo {
                name: "LOCK_LOW_THRESHOLD",
                field: regs::shader::spi_shader_pgm_rsrc3_ps::LOCK_LOW_THRESHOLD.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_PGM_LO_PS.address(),
        name: "SPI_SHADER_PGM_LO_PS",
        space: regs::shader::SPI_SHADER_PGM_LO_PS.space(),
        fields: &[FieldInfo {
            name: "MEM_BASE",
            field: regs::shader::spi_shader_pgm_lo_ps::MEM_BASE.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_PGM_HI_PS.address(),
        name: "SPI_SHADER_PGM_HI_PS",
        space: regs::shader::SPI_SHADER_PGM_HI_PS.space(),
        fields: &[FieldInfo {
            name: "MEM_BASE",
            field: regs::shader::spi_shader_pgm_hi_ps::MEM_BASE.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_PGM_RSRC1_PS.address(),
        name: "SPI_SHADER_PGM_RSRC1_PS",
        space: regs::shader::SPI_SHADER_PGM_RSRC1_PS.space(),
        fields: &[
            FieldInfo {
                name: "VGPRS",
                field: regs::shader::spi_shader_pgm_rsrc1_ps::VGPRS.bits(),
            },
            FieldInfo {
                name: "SGPRS",
                field: regs::shader::spi_shader_pgm_rsrc1_ps::SGPRS.bits(),
            },
            FieldInfo {
                name: "PRIORITY",
                field: regs::shader::spi_shader_pgm_rsrc1_ps::PRIORITY.bits(),
            },
            FieldInfo {
                name: "FLOAT_MODE",
                field: regs::shader::spi_shader_pgm_rsrc1_ps::FLOAT_MODE.bits(),
            },
            FieldInfo {
                name: "PRIV",
                field: regs::shader::spi_shader_pgm_rsrc1_ps::PRIV.bits(),
            },
            FieldInfo {
                name: "DX10_CLAMP",
                field: regs::shader::spi_shader_pgm_rsrc1_ps::DX10_CLAMP.bits(),
            },
            FieldInfo {
                name: "DEBUG_MODE",
                field: regs::shader::spi_shader_pgm_rsrc1_ps::DEBUG_MODE.bits(),
            },
            FieldInfo {
                name: "IEEE_MODE",
                field: regs::shader::spi_shader_pgm_rsrc1_ps::IEEE_MODE.bits(),
            },
            FieldInfo {
                name: "CU_GROUP_DISABLE",
                field: regs::shader::spi_shader_pgm_rsrc1_ps::CU_GROUP_DISABLE.bits(),
            },
            FieldInfo {
                name: "CACHE_CTL",
                field: regs::shader::spi_shader_pgm_rsrc1_ps::CACHE_CTL.bits(),
            },
            FieldInfo {
                name: "CDBG_USER",
                field: regs::shader::spi_shader_pgm_rsrc1_ps::CDBG_USER.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_PGM_RSRC2_PS.address(),
        name: "SPI_SHADER_PGM_RSRC2_PS",
        space: regs::shader::SPI_SHADER_PGM_RSRC2_PS.space(),
        fields: &[
            FieldInfo {
                name: "SCRATCH_EN",
                field: regs::shader::spi_shader_pgm_rsrc2_ps::SCRATCH_EN.bits(),
            },
            FieldInfo {
                name: "USER_SGPR",
                field: regs::shader::spi_shader_pgm_rsrc2_ps::USER_SGPR.bits(),
            },
            FieldInfo {
                name: "TRAP_PRESENT",
                field: regs::shader::spi_shader_pgm_rsrc2_ps::TRAP_PRESENT.bits(),
            },
            FieldInfo {
                name: "WAVE_CNT_EN",
                field: regs::shader::spi_shader_pgm_rsrc2_ps::WAVE_CNT_EN.bits(),
            },
            FieldInfo {
                name: "EXTRA_LDS_SIZE",
                field: regs::shader::spi_shader_pgm_rsrc2_ps::EXTRA_LDS_SIZE.bits(),
            },
            FieldInfo {
                name: "EXCP_EN",
                field: regs::shader::spi_shader_pgm_rsrc2_ps::EXCP_EN.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_PS_0.address(),
        name: "SPI_SHADER_USER_DATA_PS_0",
        space: regs::shader::SPI_SHADER_USER_DATA_PS_0.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_ps_0::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_PS_1.address(),
        name: "SPI_SHADER_USER_DATA_PS_1",
        space: regs::shader::SPI_SHADER_USER_DATA_PS_1.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_ps_1::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_PS_2.address(),
        name: "SPI_SHADER_USER_DATA_PS_2",
        space: regs::shader::SPI_SHADER_USER_DATA_PS_2.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_ps_2::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_PS_3.address(),
        name: "SPI_SHADER_USER_DATA_PS_3",
        space: regs::shader::SPI_SHADER_USER_DATA_PS_3.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_ps_3::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_PS_4.address(),
        name: "SPI_SHADER_USER_DATA_PS_4",
        space: regs::shader::SPI_SHADER_USER_DATA_PS_4.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_ps_4::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_PS_5.address(),
        name: "SPI_SHADER_USER_DATA_PS_5",
        space: regs::shader::SPI_SHADER_USER_DATA_PS_5.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_ps_5::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_PS_6.address(),
        name: "SPI_SHADER_USER_DATA_PS_6",
        space: regs::shader::SPI_SHADER_USER_DATA_PS_6.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_ps_6::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_PS_7.address(),
        name: "SPI_SHADER_USER_DATA_PS_7",
        space: regs::shader::SPI_SHADER_USER_DATA_PS_7.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_ps_7::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_PS_8.address(),
        name: "SPI_SHADER_USER_DATA_PS_8",
        space: regs::shader::SPI_SHADER_USER_DATA_PS_8.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_ps_8::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_PS_9.address(),
        name: "SPI_SHADER_USER_DATA_PS_9",
        space: regs::shader::SPI_SHADER_USER_DATA_PS_9.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_ps_9::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_PS_10.address(),
        name: "SPI_SHADER_USER_DATA_PS_10",
        space: regs::shader::SPI_SHADER_USER_DATA_PS_10.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_ps_10::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_PS_11.address(),
        name: "SPI_SHADER_USER_DATA_PS_11",
        space: regs::shader::SPI_SHADER_USER_DATA_PS_11.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_ps_11::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_PS_12.address(),
        name: "SPI_SHADER_USER_DATA_PS_12",
        space: regs::shader::SPI_SHADER_USER_DATA_PS_12.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_ps_12::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_PS_13.address(),
        name: "SPI_SHADER_USER_DATA_PS_13",
        space: regs::shader::SPI_SHADER_USER_DATA_PS_13.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_ps_13::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_PS_14.address(),
        name: "SPI_SHADER_USER_DATA_PS_14",
        space: regs::shader::SPI_SHADER_USER_DATA_PS_14.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_ps_14::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_PS_15.address(),
        name: "SPI_SHADER_USER_DATA_PS_15",
        space: regs::shader::SPI_SHADER_USER_DATA_PS_15.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_ps_15::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_PGM_RSRC3_VS.address(),
        name: "SPI_SHADER_PGM_RSRC3_VS",
        space: regs::shader::SPI_SHADER_PGM_RSRC3_VS.space(),
        fields: &[
            FieldInfo {
                name: "CU_EN",
                field: regs::shader::spi_shader_pgm_rsrc3_vs::CU_EN.bits(),
            },
            FieldInfo {
                name: "WAVE_LIMIT",
                field: regs::shader::spi_shader_pgm_rsrc3_vs::WAVE_LIMIT.bits(),
            },
            FieldInfo {
                name: "LOCK_LOW_THRESHOLD",
                field: regs::shader::spi_shader_pgm_rsrc3_vs::LOCK_LOW_THRESHOLD.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_LATE_ALLOC_VS.address(),
        name: "SPI_SHADER_LATE_ALLOC_VS",
        space: regs::shader::SPI_SHADER_LATE_ALLOC_VS.space(),
        fields: &[FieldInfo {
            name: "LIMIT",
            field: regs::shader::spi_shader_late_alloc_vs::LIMIT.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_PGM_LO_VS.address(),
        name: "SPI_SHADER_PGM_LO_VS",
        space: regs::shader::SPI_SHADER_PGM_LO_VS.space(),
        fields: &[FieldInfo {
            name: "MEM_BASE",
            field: regs::shader::spi_shader_pgm_lo_vs::MEM_BASE.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_PGM_HI_VS.address(),
        name: "SPI_SHADER_PGM_HI_VS",
        space: regs::shader::SPI_SHADER_PGM_HI_VS.space(),
        fields: &[FieldInfo {
            name: "MEM_BASE",
            field: regs::shader::spi_shader_pgm_hi_vs::MEM_BASE.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_PGM_RSRC1_VS.address(),
        name: "SPI_SHADER_PGM_RSRC1_VS",
        space: regs::shader::SPI_SHADER_PGM_RSRC1_VS.space(),
        fields: &[
            FieldInfo {
                name: "VGPRS",
                field: regs::shader::spi_shader_pgm_rsrc1_vs::VGPRS.bits(),
            },
            FieldInfo {
                name: "SGPRS",
                field: regs::shader::spi_shader_pgm_rsrc1_vs::SGPRS.bits(),
            },
            FieldInfo {
                name: "PRIORITY",
                field: regs::shader::spi_shader_pgm_rsrc1_vs::PRIORITY.bits(),
            },
            FieldInfo {
                name: "FLOAT_MODE",
                field: regs::shader::spi_shader_pgm_rsrc1_vs::FLOAT_MODE.bits(),
            },
            FieldInfo {
                name: "PRIV",
                field: regs::shader::spi_shader_pgm_rsrc1_vs::PRIV.bits(),
            },
            FieldInfo {
                name: "DX10_CLAMP",
                field: regs::shader::spi_shader_pgm_rsrc1_vs::DX10_CLAMP.bits(),
            },
            FieldInfo {
                name: "DEBUG_MODE",
                field: regs::shader::spi_shader_pgm_rsrc1_vs::DEBUG_MODE.bits(),
            },
            FieldInfo {
                name: "IEEE_MODE",
                field: regs::shader::spi_shader_pgm_rsrc1_vs::IEEE_MODE.bits(),
            },
            FieldInfo {
                name: "VGPR_COMP_CNT",
                field: regs::shader::spi_shader_pgm_rsrc1_vs::VGPR_COMP_CNT.bits(),
            },
            FieldInfo {
                name: "CU_GROUP_ENABLE",
                field: regs::shader::spi_shader_pgm_rsrc1_vs::CU_GROUP_ENABLE.bits(),
            },
            FieldInfo {
                name: "CACHE_CTL",
                field: regs::shader::spi_shader_pgm_rsrc1_vs::CACHE_CTL.bits(),
            },
            FieldInfo {
                name: "CDBG_USER",
                field: regs::shader::spi_shader_pgm_rsrc1_vs::CDBG_USER.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_PGM_RSRC2_VS.address(),
        name: "SPI_SHADER_PGM_RSRC2_VS",
        space: regs::shader::SPI_SHADER_PGM_RSRC2_VS.space(),
        fields: &[
            FieldInfo {
                name: "SCRATCH_EN",
                field: regs::shader::spi_shader_pgm_rsrc2_vs::SCRATCH_EN.bits(),
            },
            FieldInfo {
                name: "USER_SGPR",
                field: regs::shader::spi_shader_pgm_rsrc2_vs::USER_SGPR.bits(),
            },
            FieldInfo {
                name: "TRAP_PRESENT",
                field: regs::shader::spi_shader_pgm_rsrc2_vs::TRAP_PRESENT.bits(),
            },
            FieldInfo {
                name: "OC_LDS_EN",
                field: regs::shader::spi_shader_pgm_rsrc2_vs::OC_LDS_EN.bits(),
            },
            FieldInfo {
                name: "SO_BASE0_EN",
                field: regs::shader::spi_shader_pgm_rsrc2_vs::SO_BASE0_EN.bits(),
            },
            FieldInfo {
                name: "SO_BASE1_EN",
                field: regs::shader::spi_shader_pgm_rsrc2_vs::SO_BASE1_EN.bits(),
            },
            FieldInfo {
                name: "SO_BASE2_EN",
                field: regs::shader::spi_shader_pgm_rsrc2_vs::SO_BASE2_EN.bits(),
            },
            FieldInfo {
                name: "SO_BASE3_EN",
                field: regs::shader::spi_shader_pgm_rsrc2_vs::SO_BASE3_EN.bits(),
            },
            FieldInfo {
                name: "SO_EN",
                field: regs::shader::spi_shader_pgm_rsrc2_vs::SO_EN.bits(),
            },
            FieldInfo {
                name: "EXCP_EN",
                field: regs::shader::spi_shader_pgm_rsrc2_vs::EXCP_EN.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_VS_0.address(),
        name: "SPI_SHADER_USER_DATA_VS_0",
        space: regs::shader::SPI_SHADER_USER_DATA_VS_0.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_vs_0::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_VS_1.address(),
        name: "SPI_SHADER_USER_DATA_VS_1",
        space: regs::shader::SPI_SHADER_USER_DATA_VS_1.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_vs_1::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_VS_2.address(),
        name: "SPI_SHADER_USER_DATA_VS_2",
        space: regs::shader::SPI_SHADER_USER_DATA_VS_2.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_vs_2::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_VS_3.address(),
        name: "SPI_SHADER_USER_DATA_VS_3",
        space: regs::shader::SPI_SHADER_USER_DATA_VS_3.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_vs_3::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_VS_4.address(),
        name: "SPI_SHADER_USER_DATA_VS_4",
        space: regs::shader::SPI_SHADER_USER_DATA_VS_4.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_vs_4::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_VS_5.address(),
        name: "SPI_SHADER_USER_DATA_VS_5",
        space: regs::shader::SPI_SHADER_USER_DATA_VS_5.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_vs_5::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_VS_6.address(),
        name: "SPI_SHADER_USER_DATA_VS_6",
        space: regs::shader::SPI_SHADER_USER_DATA_VS_6.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_vs_6::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_VS_7.address(),
        name: "SPI_SHADER_USER_DATA_VS_7",
        space: regs::shader::SPI_SHADER_USER_DATA_VS_7.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_vs_7::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_VS_8.address(),
        name: "SPI_SHADER_USER_DATA_VS_8",
        space: regs::shader::SPI_SHADER_USER_DATA_VS_8.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_vs_8::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_VS_9.address(),
        name: "SPI_SHADER_USER_DATA_VS_9",
        space: regs::shader::SPI_SHADER_USER_DATA_VS_9.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_vs_9::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_VS_10.address(),
        name: "SPI_SHADER_USER_DATA_VS_10",
        space: regs::shader::SPI_SHADER_USER_DATA_VS_10.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_vs_10::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_VS_11.address(),
        name: "SPI_SHADER_USER_DATA_VS_11",
        space: regs::shader::SPI_SHADER_USER_DATA_VS_11.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_vs_11::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_VS_12.address(),
        name: "SPI_SHADER_USER_DATA_VS_12",
        space: regs::shader::SPI_SHADER_USER_DATA_VS_12.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_vs_12::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_VS_13.address(),
        name: "SPI_SHADER_USER_DATA_VS_13",
        space: regs::shader::SPI_SHADER_USER_DATA_VS_13.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_vs_13::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_VS_14.address(),
        name: "SPI_SHADER_USER_DATA_VS_14",
        space: regs::shader::SPI_SHADER_USER_DATA_VS_14.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_vs_14::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_VS_15.address(),
        name: "SPI_SHADER_USER_DATA_VS_15",
        space: regs::shader::SPI_SHADER_USER_DATA_VS_15.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_vs_15::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_PGM_RSRC3_GS.address(),
        name: "SPI_SHADER_PGM_RSRC3_GS",
        space: regs::shader::SPI_SHADER_PGM_RSRC3_GS.space(),
        fields: &[
            FieldInfo {
                name: "CU_EN",
                field: regs::shader::spi_shader_pgm_rsrc3_gs::CU_EN.bits(),
            },
            FieldInfo {
                name: "WAVE_LIMIT",
                field: regs::shader::spi_shader_pgm_rsrc3_gs::WAVE_LIMIT.bits(),
            },
            FieldInfo {
                name: "LOCK_LOW_THRESHOLD",
                field: regs::shader::spi_shader_pgm_rsrc3_gs::LOCK_LOW_THRESHOLD.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_PGM_LO_GS.address(),
        name: "SPI_SHADER_PGM_LO_GS",
        space: regs::shader::SPI_SHADER_PGM_LO_GS.space(),
        fields: &[FieldInfo {
            name: "MEM_BASE",
            field: regs::shader::spi_shader_pgm_lo_gs::MEM_BASE.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_PGM_HI_GS.address(),
        name: "SPI_SHADER_PGM_HI_GS",
        space: regs::shader::SPI_SHADER_PGM_HI_GS.space(),
        fields: &[FieldInfo {
            name: "MEM_BASE",
            field: regs::shader::spi_shader_pgm_hi_gs::MEM_BASE.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_PGM_RSRC1_GS.address(),
        name: "SPI_SHADER_PGM_RSRC1_GS",
        space: regs::shader::SPI_SHADER_PGM_RSRC1_GS.space(),
        fields: &[
            FieldInfo {
                name: "VGPRS",
                field: regs::shader::spi_shader_pgm_rsrc1_gs::VGPRS.bits(),
            },
            FieldInfo {
                name: "SGPRS",
                field: regs::shader::spi_shader_pgm_rsrc1_gs::SGPRS.bits(),
            },
            FieldInfo {
                name: "PRIORITY",
                field: regs::shader::spi_shader_pgm_rsrc1_gs::PRIORITY.bits(),
            },
            FieldInfo {
                name: "FLOAT_MODE",
                field: regs::shader::spi_shader_pgm_rsrc1_gs::FLOAT_MODE.bits(),
            },
            FieldInfo {
                name: "PRIV",
                field: regs::shader::spi_shader_pgm_rsrc1_gs::PRIV.bits(),
            },
            FieldInfo {
                name: "DX10_CLAMP",
                field: regs::shader::spi_shader_pgm_rsrc1_gs::DX10_CLAMP.bits(),
            },
            FieldInfo {
                name: "DEBUG_MODE",
                field: regs::shader::spi_shader_pgm_rsrc1_gs::DEBUG_MODE.bits(),
            },
            FieldInfo {
                name: "IEEE_MODE",
                field: regs::shader::spi_shader_pgm_rsrc1_gs::IEEE_MODE.bits(),
            },
            FieldInfo {
                name: "CU_GROUP_ENABLE",
                field: regs::shader::spi_shader_pgm_rsrc1_gs::CU_GROUP_ENABLE.bits(),
            },
            FieldInfo {
                name: "CACHE_CTL",
                field: regs::shader::spi_shader_pgm_rsrc1_gs::CACHE_CTL.bits(),
            },
            FieldInfo {
                name: "CDBG_USER",
                field: regs::shader::spi_shader_pgm_rsrc1_gs::CDBG_USER.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_PGM_RSRC2_GS.address(),
        name: "SPI_SHADER_PGM_RSRC2_GS",
        space: regs::shader::SPI_SHADER_PGM_RSRC2_GS.space(),
        fields: &[
            FieldInfo {
                name: "SCRATCH_EN",
                field: regs::shader::spi_shader_pgm_rsrc2_gs::SCRATCH_EN.bits(),
            },
            FieldInfo {
                name: "USER_SGPR",
                field: regs::shader::spi_shader_pgm_rsrc2_gs::USER_SGPR.bits(),
            },
            FieldInfo {
                name: "TRAP_PRESENT",
                field: regs::shader::spi_shader_pgm_rsrc2_gs::TRAP_PRESENT.bits(),
            },
            FieldInfo {
                name: "EXCP_EN",
                field: regs::shader::spi_shader_pgm_rsrc2_gs::EXCP_EN.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_GS_0.address(),
        name: "SPI_SHADER_USER_DATA_GS_0",
        space: regs::shader::SPI_SHADER_USER_DATA_GS_0.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_gs_0::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_GS_1.address(),
        name: "SPI_SHADER_USER_DATA_GS_1",
        space: regs::shader::SPI_SHADER_USER_DATA_GS_1.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_gs_1::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_GS_2.address(),
        name: "SPI_SHADER_USER_DATA_GS_2",
        space: regs::shader::SPI_SHADER_USER_DATA_GS_2.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_gs_2::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_GS_3.address(),
        name: "SPI_SHADER_USER_DATA_GS_3",
        space: regs::shader::SPI_SHADER_USER_DATA_GS_3.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_gs_3::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_GS_4.address(),
        name: "SPI_SHADER_USER_DATA_GS_4",
        space: regs::shader::SPI_SHADER_USER_DATA_GS_4.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_gs_4::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_GS_5.address(),
        name: "SPI_SHADER_USER_DATA_GS_5",
        space: regs::shader::SPI_SHADER_USER_DATA_GS_5.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_gs_5::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_GS_6.address(),
        name: "SPI_SHADER_USER_DATA_GS_6",
        space: regs::shader::SPI_SHADER_USER_DATA_GS_6.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_gs_6::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_GS_7.address(),
        name: "SPI_SHADER_USER_DATA_GS_7",
        space: regs::shader::SPI_SHADER_USER_DATA_GS_7.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_gs_7::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_GS_8.address(),
        name: "SPI_SHADER_USER_DATA_GS_8",
        space: regs::shader::SPI_SHADER_USER_DATA_GS_8.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_gs_8::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_GS_9.address(),
        name: "SPI_SHADER_USER_DATA_GS_9",
        space: regs::shader::SPI_SHADER_USER_DATA_GS_9.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_gs_9::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_GS_10.address(),
        name: "SPI_SHADER_USER_DATA_GS_10",
        space: regs::shader::SPI_SHADER_USER_DATA_GS_10.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_gs_10::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_GS_11.address(),
        name: "SPI_SHADER_USER_DATA_GS_11",
        space: regs::shader::SPI_SHADER_USER_DATA_GS_11.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_gs_11::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_GS_12.address(),
        name: "SPI_SHADER_USER_DATA_GS_12",
        space: regs::shader::SPI_SHADER_USER_DATA_GS_12.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_gs_12::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_GS_13.address(),
        name: "SPI_SHADER_USER_DATA_GS_13",
        space: regs::shader::SPI_SHADER_USER_DATA_GS_13.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_gs_13::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_GS_14.address(),
        name: "SPI_SHADER_USER_DATA_GS_14",
        space: regs::shader::SPI_SHADER_USER_DATA_GS_14.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_gs_14::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_GS_15.address(),
        name: "SPI_SHADER_USER_DATA_GS_15",
        space: regs::shader::SPI_SHADER_USER_DATA_GS_15.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_gs_15::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_PGM_RSRC3_ES.address(),
        name: "SPI_SHADER_PGM_RSRC3_ES",
        space: regs::shader::SPI_SHADER_PGM_RSRC3_ES.space(),
        fields: &[
            FieldInfo {
                name: "CU_EN",
                field: regs::shader::spi_shader_pgm_rsrc3_es::CU_EN.bits(),
            },
            FieldInfo {
                name: "WAVE_LIMIT",
                field: regs::shader::spi_shader_pgm_rsrc3_es::WAVE_LIMIT.bits(),
            },
            FieldInfo {
                name: "LOCK_LOW_THRESHOLD",
                field: regs::shader::spi_shader_pgm_rsrc3_es::LOCK_LOW_THRESHOLD.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_PGM_LO_ES.address(),
        name: "SPI_SHADER_PGM_LO_ES",
        space: regs::shader::SPI_SHADER_PGM_LO_ES.space(),
        fields: &[FieldInfo {
            name: "MEM_BASE",
            field: regs::shader::spi_shader_pgm_lo_es::MEM_BASE.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_PGM_HI_ES.address(),
        name: "SPI_SHADER_PGM_HI_ES",
        space: regs::shader::SPI_SHADER_PGM_HI_ES.space(),
        fields: &[FieldInfo {
            name: "MEM_BASE",
            field: regs::shader::spi_shader_pgm_hi_es::MEM_BASE.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_PGM_RSRC1_ES.address(),
        name: "SPI_SHADER_PGM_RSRC1_ES",
        space: regs::shader::SPI_SHADER_PGM_RSRC1_ES.space(),
        fields: &[
            FieldInfo {
                name: "VGPRS",
                field: regs::shader::spi_shader_pgm_rsrc1_es::VGPRS.bits(),
            },
            FieldInfo {
                name: "SGPRS",
                field: regs::shader::spi_shader_pgm_rsrc1_es::SGPRS.bits(),
            },
            FieldInfo {
                name: "PRIORITY",
                field: regs::shader::spi_shader_pgm_rsrc1_es::PRIORITY.bits(),
            },
            FieldInfo {
                name: "FLOAT_MODE",
                field: regs::shader::spi_shader_pgm_rsrc1_es::FLOAT_MODE.bits(),
            },
            FieldInfo {
                name: "PRIV",
                field: regs::shader::spi_shader_pgm_rsrc1_es::PRIV.bits(),
            },
            FieldInfo {
                name: "DX10_CLAMP",
                field: regs::shader::spi_shader_pgm_rsrc1_es::DX10_CLAMP.bits(),
            },
            FieldInfo {
                name: "DEBUG_MODE",
                field: regs::shader::spi_shader_pgm_rsrc1_es::DEBUG_MODE.bits(),
            },
            FieldInfo {
                name: "IEEE_MODE",
                field: regs::shader::spi_shader_pgm_rsrc1_es::IEEE_MODE.bits(),
            },
            FieldInfo {
                name: "VGPR_COMP_CNT",
                field: regs::shader::spi_shader_pgm_rsrc1_es::VGPR_COMP_CNT.bits(),
            },
            FieldInfo {
                name: "CU_GROUP_ENABLE",
                field: regs::shader::spi_shader_pgm_rsrc1_es::CU_GROUP_ENABLE.bits(),
            },
            FieldInfo {
                name: "CACHE_CTL",
                field: regs::shader::spi_shader_pgm_rsrc1_es::CACHE_CTL.bits(),
            },
            FieldInfo {
                name: "CDBG_USER",
                field: regs::shader::spi_shader_pgm_rsrc1_es::CDBG_USER.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_PGM_RSRC2_ES.address(),
        name: "SPI_SHADER_PGM_RSRC2_ES",
        space: regs::shader::SPI_SHADER_PGM_RSRC2_ES.space(),
        fields: &[
            FieldInfo {
                name: "SCRATCH_EN",
                field: regs::shader::spi_shader_pgm_rsrc2_es::SCRATCH_EN.bits(),
            },
            FieldInfo {
                name: "USER_SGPR",
                field: regs::shader::spi_shader_pgm_rsrc2_es::USER_SGPR.bits(),
            },
            FieldInfo {
                name: "TRAP_PRESENT",
                field: regs::shader::spi_shader_pgm_rsrc2_es::TRAP_PRESENT.bits(),
            },
            FieldInfo {
                name: "OC_LDS_EN",
                field: regs::shader::spi_shader_pgm_rsrc2_es::OC_LDS_EN.bits(),
            },
            FieldInfo {
                name: "EXCP_EN",
                field: regs::shader::spi_shader_pgm_rsrc2_es::EXCP_EN.bits(),
            },
            FieldInfo {
                name: "LDS_SIZE",
                field: regs::shader::spi_shader_pgm_rsrc2_es::LDS_SIZE.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_ES_0.address(),
        name: "SPI_SHADER_USER_DATA_ES_0",
        space: regs::shader::SPI_SHADER_USER_DATA_ES_0.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_es_0::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_ES_1.address(),
        name: "SPI_SHADER_USER_DATA_ES_1",
        space: regs::shader::SPI_SHADER_USER_DATA_ES_1.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_es_1::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_ES_2.address(),
        name: "SPI_SHADER_USER_DATA_ES_2",
        space: regs::shader::SPI_SHADER_USER_DATA_ES_2.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_es_2::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_ES_3.address(),
        name: "SPI_SHADER_USER_DATA_ES_3",
        space: regs::shader::SPI_SHADER_USER_DATA_ES_3.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_es_3::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_ES_4.address(),
        name: "SPI_SHADER_USER_DATA_ES_4",
        space: regs::shader::SPI_SHADER_USER_DATA_ES_4.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_es_4::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_ES_5.address(),
        name: "SPI_SHADER_USER_DATA_ES_5",
        space: regs::shader::SPI_SHADER_USER_DATA_ES_5.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_es_5::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_ES_6.address(),
        name: "SPI_SHADER_USER_DATA_ES_6",
        space: regs::shader::SPI_SHADER_USER_DATA_ES_6.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_es_6::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_ES_7.address(),
        name: "SPI_SHADER_USER_DATA_ES_7",
        space: regs::shader::SPI_SHADER_USER_DATA_ES_7.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_es_7::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_ES_8.address(),
        name: "SPI_SHADER_USER_DATA_ES_8",
        space: regs::shader::SPI_SHADER_USER_DATA_ES_8.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_es_8::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_ES_9.address(),
        name: "SPI_SHADER_USER_DATA_ES_9",
        space: regs::shader::SPI_SHADER_USER_DATA_ES_9.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_es_9::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_ES_10.address(),
        name: "SPI_SHADER_USER_DATA_ES_10",
        space: regs::shader::SPI_SHADER_USER_DATA_ES_10.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_es_10::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_ES_11.address(),
        name: "SPI_SHADER_USER_DATA_ES_11",
        space: regs::shader::SPI_SHADER_USER_DATA_ES_11.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_es_11::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_ES_12.address(),
        name: "SPI_SHADER_USER_DATA_ES_12",
        space: regs::shader::SPI_SHADER_USER_DATA_ES_12.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_es_12::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_ES_13.address(),
        name: "SPI_SHADER_USER_DATA_ES_13",
        space: regs::shader::SPI_SHADER_USER_DATA_ES_13.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_es_13::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_ES_14.address(),
        name: "SPI_SHADER_USER_DATA_ES_14",
        space: regs::shader::SPI_SHADER_USER_DATA_ES_14.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_es_14::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_ES_15.address(),
        name: "SPI_SHADER_USER_DATA_ES_15",
        space: regs::shader::SPI_SHADER_USER_DATA_ES_15.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_es_15::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_PGM_RSRC3_HS.address(),
        name: "SPI_SHADER_PGM_RSRC3_HS",
        space: regs::shader::SPI_SHADER_PGM_RSRC3_HS.space(),
        fields: &[
            FieldInfo {
                name: "WAVE_LIMIT",
                field: regs::shader::spi_shader_pgm_rsrc3_hs::WAVE_LIMIT.bits(),
            },
            FieldInfo {
                name: "LOCK_LOW_THRESHOLD",
                field: regs::shader::spi_shader_pgm_rsrc3_hs::LOCK_LOW_THRESHOLD.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_PGM_LO_HS.address(),
        name: "SPI_SHADER_PGM_LO_HS",
        space: regs::shader::SPI_SHADER_PGM_LO_HS.space(),
        fields: &[FieldInfo {
            name: "MEM_BASE",
            field: regs::shader::spi_shader_pgm_lo_hs::MEM_BASE.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_PGM_HI_HS.address(),
        name: "SPI_SHADER_PGM_HI_HS",
        space: regs::shader::SPI_SHADER_PGM_HI_HS.space(),
        fields: &[FieldInfo {
            name: "MEM_BASE",
            field: regs::shader::spi_shader_pgm_hi_hs::MEM_BASE.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_PGM_RSRC1_HS.address(),
        name: "SPI_SHADER_PGM_RSRC1_HS",
        space: regs::shader::SPI_SHADER_PGM_RSRC1_HS.space(),
        fields: &[
            FieldInfo {
                name: "VGPRS",
                field: regs::shader::spi_shader_pgm_rsrc1_hs::VGPRS.bits(),
            },
            FieldInfo {
                name: "SGPRS",
                field: regs::shader::spi_shader_pgm_rsrc1_hs::SGPRS.bits(),
            },
            FieldInfo {
                name: "PRIORITY",
                field: regs::shader::spi_shader_pgm_rsrc1_hs::PRIORITY.bits(),
            },
            FieldInfo {
                name: "FLOAT_MODE",
                field: regs::shader::spi_shader_pgm_rsrc1_hs::FLOAT_MODE.bits(),
            },
            FieldInfo {
                name: "PRIV",
                field: regs::shader::spi_shader_pgm_rsrc1_hs::PRIV.bits(),
            },
            FieldInfo {
                name: "DX10_CLAMP",
                field: regs::shader::spi_shader_pgm_rsrc1_hs::DX10_CLAMP.bits(),
            },
            FieldInfo {
                name: "DEBUG_MODE",
                field: regs::shader::spi_shader_pgm_rsrc1_hs::DEBUG_MODE.bits(),
            },
            FieldInfo {
                name: "IEEE_MODE",
                field: regs::shader::spi_shader_pgm_rsrc1_hs::IEEE_MODE.bits(),
            },
            FieldInfo {
                name: "CACHE_CTL",
                field: regs::shader::spi_shader_pgm_rsrc1_hs::CACHE_CTL.bits(),
            },
            FieldInfo {
                name: "CDBG_USER",
                field: regs::shader::spi_shader_pgm_rsrc1_hs::CDBG_USER.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_PGM_RSRC2_HS.address(),
        name: "SPI_SHADER_PGM_RSRC2_HS",
        space: regs::shader::SPI_SHADER_PGM_RSRC2_HS.space(),
        fields: &[
            FieldInfo {
                name: "SCRATCH_EN",
                field: regs::shader::spi_shader_pgm_rsrc2_hs::SCRATCH_EN.bits(),
            },
            FieldInfo {
                name: "USER_SGPR",
                field: regs::shader::spi_shader_pgm_rsrc2_hs::USER_SGPR.bits(),
            },
            FieldInfo {
                name: "TRAP_PRESENT",
                field: regs::shader::spi_shader_pgm_rsrc2_hs::TRAP_PRESENT.bits(),
            },
            FieldInfo {
                name: "OC_LDS_EN",
                field: regs::shader::spi_shader_pgm_rsrc2_hs::OC_LDS_EN.bits(),
            },
            FieldInfo {
                name: "TG_SIZE_EN",
                field: regs::shader::spi_shader_pgm_rsrc2_hs::TG_SIZE_EN.bits(),
            },
            FieldInfo {
                name: "EXCP_EN",
                field: regs::shader::spi_shader_pgm_rsrc2_hs::EXCP_EN.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_HS_0.address(),
        name: "SPI_SHADER_USER_DATA_HS_0",
        space: regs::shader::SPI_SHADER_USER_DATA_HS_0.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_hs_0::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_HS_1.address(),
        name: "SPI_SHADER_USER_DATA_HS_1",
        space: regs::shader::SPI_SHADER_USER_DATA_HS_1.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_hs_1::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_HS_2.address(),
        name: "SPI_SHADER_USER_DATA_HS_2",
        space: regs::shader::SPI_SHADER_USER_DATA_HS_2.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_hs_2::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_HS_3.address(),
        name: "SPI_SHADER_USER_DATA_HS_3",
        space: regs::shader::SPI_SHADER_USER_DATA_HS_3.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_hs_3::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_HS_4.address(),
        name: "SPI_SHADER_USER_DATA_HS_4",
        space: regs::shader::SPI_SHADER_USER_DATA_HS_4.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_hs_4::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_HS_5.address(),
        name: "SPI_SHADER_USER_DATA_HS_5",
        space: regs::shader::SPI_SHADER_USER_DATA_HS_5.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_hs_5::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_HS_6.address(),
        name: "SPI_SHADER_USER_DATA_HS_6",
        space: regs::shader::SPI_SHADER_USER_DATA_HS_6.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_hs_6::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_HS_7.address(),
        name: "SPI_SHADER_USER_DATA_HS_7",
        space: regs::shader::SPI_SHADER_USER_DATA_HS_7.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_hs_7::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_HS_8.address(),
        name: "SPI_SHADER_USER_DATA_HS_8",
        space: regs::shader::SPI_SHADER_USER_DATA_HS_8.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_hs_8::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_HS_9.address(),
        name: "SPI_SHADER_USER_DATA_HS_9",
        space: regs::shader::SPI_SHADER_USER_DATA_HS_9.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_hs_9::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_HS_10.address(),
        name: "SPI_SHADER_USER_DATA_HS_10",
        space: regs::shader::SPI_SHADER_USER_DATA_HS_10.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_hs_10::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_HS_11.address(),
        name: "SPI_SHADER_USER_DATA_HS_11",
        space: regs::shader::SPI_SHADER_USER_DATA_HS_11.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_hs_11::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_HS_12.address(),
        name: "SPI_SHADER_USER_DATA_HS_12",
        space: regs::shader::SPI_SHADER_USER_DATA_HS_12.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_hs_12::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_HS_13.address(),
        name: "SPI_SHADER_USER_DATA_HS_13",
        space: regs::shader::SPI_SHADER_USER_DATA_HS_13.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_hs_13::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_HS_14.address(),
        name: "SPI_SHADER_USER_DATA_HS_14",
        space: regs::shader::SPI_SHADER_USER_DATA_HS_14.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_hs_14::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_HS_15.address(),
        name: "SPI_SHADER_USER_DATA_HS_15",
        space: regs::shader::SPI_SHADER_USER_DATA_HS_15.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_hs_15::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_PGM_RSRC3_LS.address(),
        name: "SPI_SHADER_PGM_RSRC3_LS",
        space: regs::shader::SPI_SHADER_PGM_RSRC3_LS.space(),
        fields: &[
            FieldInfo {
                name: "CU_EN",
                field: regs::shader::spi_shader_pgm_rsrc3_ls::CU_EN.bits(),
            },
            FieldInfo {
                name: "WAVE_LIMIT",
                field: regs::shader::spi_shader_pgm_rsrc3_ls::WAVE_LIMIT.bits(),
            },
            FieldInfo {
                name: "LOCK_LOW_THRESHOLD",
                field: regs::shader::spi_shader_pgm_rsrc3_ls::LOCK_LOW_THRESHOLD.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_PGM_LO_LS.address(),
        name: "SPI_SHADER_PGM_LO_LS",
        space: regs::shader::SPI_SHADER_PGM_LO_LS.space(),
        fields: &[FieldInfo {
            name: "MEM_BASE",
            field: regs::shader::spi_shader_pgm_lo_ls::MEM_BASE.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_PGM_HI_LS.address(),
        name: "SPI_SHADER_PGM_HI_LS",
        space: regs::shader::SPI_SHADER_PGM_HI_LS.space(),
        fields: &[FieldInfo {
            name: "MEM_BASE",
            field: regs::shader::spi_shader_pgm_hi_ls::MEM_BASE.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_PGM_RSRC1_LS.address(),
        name: "SPI_SHADER_PGM_RSRC1_LS",
        space: regs::shader::SPI_SHADER_PGM_RSRC1_LS.space(),
        fields: &[
            FieldInfo {
                name: "VGPRS",
                field: regs::shader::spi_shader_pgm_rsrc1_ls::VGPRS.bits(),
            },
            FieldInfo {
                name: "SGPRS",
                field: regs::shader::spi_shader_pgm_rsrc1_ls::SGPRS.bits(),
            },
            FieldInfo {
                name: "PRIORITY",
                field: regs::shader::spi_shader_pgm_rsrc1_ls::PRIORITY.bits(),
            },
            FieldInfo {
                name: "FLOAT_MODE",
                field: regs::shader::spi_shader_pgm_rsrc1_ls::FLOAT_MODE.bits(),
            },
            FieldInfo {
                name: "PRIV",
                field: regs::shader::spi_shader_pgm_rsrc1_ls::PRIV.bits(),
            },
            FieldInfo {
                name: "DX10_CLAMP",
                field: regs::shader::spi_shader_pgm_rsrc1_ls::DX10_CLAMP.bits(),
            },
            FieldInfo {
                name: "DEBUG_MODE",
                field: regs::shader::spi_shader_pgm_rsrc1_ls::DEBUG_MODE.bits(),
            },
            FieldInfo {
                name: "IEEE_MODE",
                field: regs::shader::spi_shader_pgm_rsrc1_ls::IEEE_MODE.bits(),
            },
            FieldInfo {
                name: "VGPR_COMP_CNT",
                field: regs::shader::spi_shader_pgm_rsrc1_ls::VGPR_COMP_CNT.bits(),
            },
            FieldInfo {
                name: "CACHE_CTL",
                field: regs::shader::spi_shader_pgm_rsrc1_ls::CACHE_CTL.bits(),
            },
            FieldInfo {
                name: "CDBG_USER",
                field: regs::shader::spi_shader_pgm_rsrc1_ls::CDBG_USER.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_PGM_RSRC2_LS.address(),
        name: "SPI_SHADER_PGM_RSRC2_LS",
        space: regs::shader::SPI_SHADER_PGM_RSRC2_LS.space(),
        fields: &[
            FieldInfo {
                name: "SCRATCH_EN",
                field: regs::shader::spi_shader_pgm_rsrc2_ls::SCRATCH_EN.bits(),
            },
            FieldInfo {
                name: "USER_SGPR",
                field: regs::shader::spi_shader_pgm_rsrc2_ls::USER_SGPR.bits(),
            },
            FieldInfo {
                name: "TRAP_PRESENT",
                field: regs::shader::spi_shader_pgm_rsrc2_ls::TRAP_PRESENT.bits(),
            },
            FieldInfo {
                name: "LDS_SIZE",
                field: regs::shader::spi_shader_pgm_rsrc2_ls::LDS_SIZE.bits(),
            },
            FieldInfo {
                name: "EXCP_EN",
                field: regs::shader::spi_shader_pgm_rsrc2_ls::EXCP_EN.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_LS_0.address(),
        name: "SPI_SHADER_USER_DATA_LS_0",
        space: regs::shader::SPI_SHADER_USER_DATA_LS_0.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_ls_0::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_LS_1.address(),
        name: "SPI_SHADER_USER_DATA_LS_1",
        space: regs::shader::SPI_SHADER_USER_DATA_LS_1.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_ls_1::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_LS_2.address(),
        name: "SPI_SHADER_USER_DATA_LS_2",
        space: regs::shader::SPI_SHADER_USER_DATA_LS_2.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_ls_2::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_LS_3.address(),
        name: "SPI_SHADER_USER_DATA_LS_3",
        space: regs::shader::SPI_SHADER_USER_DATA_LS_3.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_ls_3::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_LS_4.address(),
        name: "SPI_SHADER_USER_DATA_LS_4",
        space: regs::shader::SPI_SHADER_USER_DATA_LS_4.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_ls_4::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_LS_5.address(),
        name: "SPI_SHADER_USER_DATA_LS_5",
        space: regs::shader::SPI_SHADER_USER_DATA_LS_5.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_ls_5::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_LS_6.address(),
        name: "SPI_SHADER_USER_DATA_LS_6",
        space: regs::shader::SPI_SHADER_USER_DATA_LS_6.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_ls_6::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_LS_7.address(),
        name: "SPI_SHADER_USER_DATA_LS_7",
        space: regs::shader::SPI_SHADER_USER_DATA_LS_7.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_ls_7::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_LS_8.address(),
        name: "SPI_SHADER_USER_DATA_LS_8",
        space: regs::shader::SPI_SHADER_USER_DATA_LS_8.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_ls_8::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_LS_9.address(),
        name: "SPI_SHADER_USER_DATA_LS_9",
        space: regs::shader::SPI_SHADER_USER_DATA_LS_9.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_ls_9::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_LS_10.address(),
        name: "SPI_SHADER_USER_DATA_LS_10",
        space: regs::shader::SPI_SHADER_USER_DATA_LS_10.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_ls_10::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_LS_11.address(),
        name: "SPI_SHADER_USER_DATA_LS_11",
        space: regs::shader::SPI_SHADER_USER_DATA_LS_11.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_ls_11::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_LS_12.address(),
        name: "SPI_SHADER_USER_DATA_LS_12",
        space: regs::shader::SPI_SHADER_USER_DATA_LS_12.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_ls_12::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_LS_13.address(),
        name: "SPI_SHADER_USER_DATA_LS_13",
        space: regs::shader::SPI_SHADER_USER_DATA_LS_13.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_ls_13::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_LS_14.address(),
        name: "SPI_SHADER_USER_DATA_LS_14",
        space: regs::shader::SPI_SHADER_USER_DATA_LS_14.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_ls_14::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::SPI_SHADER_USER_DATA_LS_15.address(),
        name: "SPI_SHADER_USER_DATA_LS_15",
        space: regs::shader::SPI_SHADER_USER_DATA_LS_15.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::spi_shader_user_data_ls_15::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::COMPUTE_DISPATCH_INITIATOR.address(),
        name: "COMPUTE_DISPATCH_INITIATOR",
        space: regs::shader::COMPUTE_DISPATCH_INITIATOR.space(),
        fields: &[
            FieldInfo {
                name: "COMPUTE_SHADER_EN",
                field: regs::shader::compute_dispatch_initiator::COMPUTE_SHADER_EN.bits(),
            },
            FieldInfo {
                name: "PARTIAL_TG_EN",
                field: regs::shader::compute_dispatch_initiator::PARTIAL_TG_EN.bits(),
            },
            FieldInfo {
                name: "FORCE_START_AT_000",
                field: regs::shader::compute_dispatch_initiator::FORCE_START_AT_000.bits(),
            },
            FieldInfo {
                name: "ORDERED_APPEND_ENBL",
                field: regs::shader::compute_dispatch_initiator::ORDERED_APPEND_ENBL.bits(),
            },
            FieldInfo {
                name: "ORDERED_APPEND_MODE",
                field: regs::shader::compute_dispatch_initiator::ORDERED_APPEND_MODE.bits(),
            },
            FieldInfo {
                name: "USE_THREAD_DIMENSIONS",
                field: regs::shader::compute_dispatch_initiator::USE_THREAD_DIMENSIONS.bits(),
            },
            FieldInfo {
                name: "ORDER_MODE",
                field: regs::shader::compute_dispatch_initiator::ORDER_MODE.bits(),
            },
            FieldInfo {
                name: "DISPATCH_CACHE_CNTL",
                field: regs::shader::compute_dispatch_initiator::DISPATCH_CACHE_CNTL.bits(),
            },
            FieldInfo {
                name: "SCALAR_L1_INV_VOL",
                field: regs::shader::compute_dispatch_initiator::SCALAR_L1_INV_VOL.bits(),
            },
            FieldInfo {
                name: "VECTOR_L1_INV_VOL",
                field: regs::shader::compute_dispatch_initiator::VECTOR_L1_INV_VOL.bits(),
            },
            FieldInfo {
                name: "DATA_ATC",
                field: regs::shader::compute_dispatch_initiator::DATA_ATC.bits(),
            },
            FieldInfo {
                name: "RESTORE",
                field: regs::shader::compute_dispatch_initiator::RESTORE.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::shader::COMPUTE_DIM_X.address(),
        name: "COMPUTE_DIM_X",
        space: regs::shader::COMPUTE_DIM_X.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::shader::COMPUTE_DIM_Y.address(),
        name: "COMPUTE_DIM_Y",
        space: regs::shader::COMPUTE_DIM_Y.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::shader::COMPUTE_DIM_Z.address(),
        name: "COMPUTE_DIM_Z",
        space: regs::shader::COMPUTE_DIM_Z.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::shader::COMPUTE_START_X.address(),
        name: "COMPUTE_START_X",
        space: regs::shader::COMPUTE_START_X.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::shader::COMPUTE_START_Y.address(),
        name: "COMPUTE_START_Y",
        space: regs::shader::COMPUTE_START_Y.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::shader::COMPUTE_START_Z.address(),
        name: "COMPUTE_START_Z",
        space: regs::shader::COMPUTE_START_Z.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::shader::COMPUTE_NUM_THREAD_X.address(),
        name: "COMPUTE_NUM_THREAD_X",
        space: regs::shader::COMPUTE_NUM_THREAD_X.space(),
        fields: &[
            FieldInfo {
                name: "NUM_THREAD_FULL",
                field: regs::shader::compute_num_thread_x::NUM_THREAD_FULL.bits(),
            },
            FieldInfo {
                name: "NUM_THREAD_PARTIAL",
                field: regs::shader::compute_num_thread_x::NUM_THREAD_PARTIAL.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::shader::COMPUTE_NUM_THREAD_Y.address(),
        name: "COMPUTE_NUM_THREAD_Y",
        space: regs::shader::COMPUTE_NUM_THREAD_Y.space(),
        fields: &[
            FieldInfo {
                name: "NUM_THREAD_FULL",
                field: regs::shader::compute_num_thread_y::NUM_THREAD_FULL.bits(),
            },
            FieldInfo {
                name: "NUM_THREAD_PARTIAL",
                field: regs::shader::compute_num_thread_y::NUM_THREAD_PARTIAL.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::shader::COMPUTE_NUM_THREAD_Z.address(),
        name: "COMPUTE_NUM_THREAD_Z",
        space: regs::shader::COMPUTE_NUM_THREAD_Z.space(),
        fields: &[
            FieldInfo {
                name: "NUM_THREAD_FULL",
                field: regs::shader::compute_num_thread_z::NUM_THREAD_FULL.bits(),
            },
            FieldInfo {
                name: "NUM_THREAD_PARTIAL",
                field: regs::shader::compute_num_thread_z::NUM_THREAD_PARTIAL.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::shader::COMPUTE_PGM_LO.address(),
        name: "COMPUTE_PGM_LO",
        space: regs::shader::COMPUTE_PGM_LO.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::compute_pgm_lo::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::COMPUTE_PGM_HI.address(),
        name: "COMPUTE_PGM_HI",
        space: regs::shader::COMPUTE_PGM_HI.space(),
        fields: &[
            FieldInfo {
                name: "DATA",
                field: regs::shader::compute_pgm_hi::DATA.bits(),
            },
            FieldInfo {
                name: "INST_ATC",
                field: regs::shader::compute_pgm_hi::INST_ATC.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::shader::COMPUTE_PGM_RSRC1.address(),
        name: "COMPUTE_PGM_RSRC1",
        space: regs::shader::COMPUTE_PGM_RSRC1.space(),
        fields: &[
            FieldInfo {
                name: "VGPRS",
                field: regs::shader::compute_pgm_rsrc1::VGPRS.bits(),
            },
            FieldInfo {
                name: "SGPRS",
                field: regs::shader::compute_pgm_rsrc1::SGPRS.bits(),
            },
            FieldInfo {
                name: "PRIORITY",
                field: regs::shader::compute_pgm_rsrc1::PRIORITY.bits(),
            },
            FieldInfo {
                name: "FLOAT_MODE",
                field: regs::shader::compute_pgm_rsrc1::FLOAT_MODE.bits(),
            },
            FieldInfo {
                name: "PRIV",
                field: regs::shader::compute_pgm_rsrc1::PRIV.bits(),
            },
            FieldInfo {
                name: "DX10_CLAMP",
                field: regs::shader::compute_pgm_rsrc1::DX10_CLAMP.bits(),
            },
            FieldInfo {
                name: "DEBUG_MODE",
                field: regs::shader::compute_pgm_rsrc1::DEBUG_MODE.bits(),
            },
            FieldInfo {
                name: "IEEE_MODE",
                field: regs::shader::compute_pgm_rsrc1::IEEE_MODE.bits(),
            },
            FieldInfo {
                name: "BULKY",
                field: regs::shader::compute_pgm_rsrc1::BULKY.bits(),
            },
            FieldInfo {
                name: "CDBG_USER",
                field: regs::shader::compute_pgm_rsrc1::CDBG_USER.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::shader::COMPUTE_PGM_RSRC2.address(),
        name: "COMPUTE_PGM_RSRC2",
        space: regs::shader::COMPUTE_PGM_RSRC2.space(),
        fields: &[
            FieldInfo {
                name: "SCRATCH_EN",
                field: regs::shader::compute_pgm_rsrc2::SCRATCH_EN.bits(),
            },
            FieldInfo {
                name: "USER_SGPR",
                field: regs::shader::compute_pgm_rsrc2::USER_SGPR.bits(),
            },
            FieldInfo {
                name: "TRAP_PRESENT",
                field: regs::shader::compute_pgm_rsrc2::TRAP_PRESENT.bits(),
            },
            FieldInfo {
                name: "TGID_X_EN",
                field: regs::shader::compute_pgm_rsrc2::TGID_X_EN.bits(),
            },
            FieldInfo {
                name: "TGID_Y_EN",
                field: regs::shader::compute_pgm_rsrc2::TGID_Y_EN.bits(),
            },
            FieldInfo {
                name: "TGID_Z_EN",
                field: regs::shader::compute_pgm_rsrc2::TGID_Z_EN.bits(),
            },
            FieldInfo {
                name: "TG_SIZE_EN",
                field: regs::shader::compute_pgm_rsrc2::TG_SIZE_EN.bits(),
            },
            FieldInfo {
                name: "TIDIG_COMP_CNT",
                field: regs::shader::compute_pgm_rsrc2::TIDIG_COMP_CNT.bits(),
            },
            FieldInfo {
                name: "EXCP_EN_MSB",
                field: regs::shader::compute_pgm_rsrc2::EXCP_EN_MSB.bits(),
            },
            FieldInfo {
                name: "LDS_SIZE",
                field: regs::shader::compute_pgm_rsrc2::LDS_SIZE.bits(),
            },
            FieldInfo {
                name: "EXCP_EN",
                field: regs::shader::compute_pgm_rsrc2::EXCP_EN.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::shader::COMPUTE_RESOURCE_LIMITS.address(),
        name: "COMPUTE_RESOURCE_LIMITS",
        space: regs::shader::COMPUTE_RESOURCE_LIMITS.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::shader::COMPUTE_STATIC_THREAD_MGMT_SE0.address(),
        name: "COMPUTE_STATIC_THREAD_MGMT_SE0",
        space: regs::shader::COMPUTE_STATIC_THREAD_MGMT_SE0.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::shader::COMPUTE_STATIC_THREAD_MGMT_SE1.address(),
        name: "COMPUTE_STATIC_THREAD_MGMT_SE1",
        space: regs::shader::COMPUTE_STATIC_THREAD_MGMT_SE1.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::shader::COMPUTE_TMPRING_SIZE.address(),
        name: "COMPUTE_TMPRING_SIZE",
        space: regs::shader::COMPUTE_TMPRING_SIZE.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::shader::COMPUTE_STATIC_THREAD_MGMT_SE2.address(),
        name: "COMPUTE_STATIC_THREAD_MGMT_SE2",
        space: regs::shader::COMPUTE_STATIC_THREAD_MGMT_SE2.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::shader::COMPUTE_STATIC_THREAD_MGMT_SE3.address(),
        name: "COMPUTE_STATIC_THREAD_MGMT_SE3",
        space: regs::shader::COMPUTE_STATIC_THREAD_MGMT_SE3.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::shader::COMPUTE_RESTART_X.address(),
        name: "COMPUTE_RESTART_X",
        space: regs::shader::COMPUTE_RESTART_X.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::shader::COMPUTE_RESTART_Y.address(),
        name: "COMPUTE_RESTART_Y",
        space: regs::shader::COMPUTE_RESTART_Y.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::shader::COMPUTE_RESTART_Z.address(),
        name: "COMPUTE_RESTART_Z",
        space: regs::shader::COMPUTE_RESTART_Z.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::shader::COMPUTE_USER_DATA_0.address(),
        name: "COMPUTE_USER_DATA_0",
        space: regs::shader::COMPUTE_USER_DATA_0.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::compute_user_data_0::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::COMPUTE_USER_DATA_1.address(),
        name: "COMPUTE_USER_DATA_1",
        space: regs::shader::COMPUTE_USER_DATA_1.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::compute_user_data_1::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::COMPUTE_USER_DATA_2.address(),
        name: "COMPUTE_USER_DATA_2",
        space: regs::shader::COMPUTE_USER_DATA_2.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::compute_user_data_2::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::COMPUTE_USER_DATA_3.address(),
        name: "COMPUTE_USER_DATA_3",
        space: regs::shader::COMPUTE_USER_DATA_3.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::compute_user_data_3::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::COMPUTE_USER_DATA_4.address(),
        name: "COMPUTE_USER_DATA_4",
        space: regs::shader::COMPUTE_USER_DATA_4.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::compute_user_data_4::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::COMPUTE_USER_DATA_5.address(),
        name: "COMPUTE_USER_DATA_5",
        space: regs::shader::COMPUTE_USER_DATA_5.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::compute_user_data_5::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::COMPUTE_USER_DATA_6.address(),
        name: "COMPUTE_USER_DATA_6",
        space: regs::shader::COMPUTE_USER_DATA_6.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::compute_user_data_6::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::COMPUTE_USER_DATA_7.address(),
        name: "COMPUTE_USER_DATA_7",
        space: regs::shader::COMPUTE_USER_DATA_7.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::compute_user_data_7::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::COMPUTE_USER_DATA_8.address(),
        name: "COMPUTE_USER_DATA_8",
        space: regs::shader::COMPUTE_USER_DATA_8.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::compute_user_data_8::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::COMPUTE_USER_DATA_9.address(),
        name: "COMPUTE_USER_DATA_9",
        space: regs::shader::COMPUTE_USER_DATA_9.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::compute_user_data_9::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::COMPUTE_USER_DATA_10.address(),
        name: "COMPUTE_USER_DATA_10",
        space: regs::shader::COMPUTE_USER_DATA_10.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::compute_user_data_10::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::COMPUTE_USER_DATA_11.address(),
        name: "COMPUTE_USER_DATA_11",
        space: regs::shader::COMPUTE_USER_DATA_11.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::compute_user_data_11::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::COMPUTE_USER_DATA_12.address(),
        name: "COMPUTE_USER_DATA_12",
        space: regs::shader::COMPUTE_USER_DATA_12.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::compute_user_data_12::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::COMPUTE_USER_DATA_13.address(),
        name: "COMPUTE_USER_DATA_13",
        space: regs::shader::COMPUTE_USER_DATA_13.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::compute_user_data_13::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::COMPUTE_USER_DATA_14.address(),
        name: "COMPUTE_USER_DATA_14",
        space: regs::shader::COMPUTE_USER_DATA_14.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::compute_user_data_14::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::shader::COMPUTE_USER_DATA_15.address(),
        name: "COMPUTE_USER_DATA_15",
        space: regs::shader::COMPUTE_USER_DATA_15.space(),
        fields: &[FieldInfo {
            name: "DATA",
            field: regs::shader::compute_user_data_15::DATA.bits(),
        }],
    },
    RegisterInfo {
        address: regs::context::DB_RENDER_CONTROL.address(),
        name: "DB_RENDER_CONTROL",
        space: regs::context::DB_RENDER_CONTROL.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::DB_COUNT_CONTROL.address(),
        name: "DB_COUNT_CONTROL",
        space: regs::context::DB_COUNT_CONTROL.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::DB_DEPTH_VIEW.address(),
        name: "DB_DEPTH_VIEW",
        space: regs::context::DB_DEPTH_VIEW.space(),
        fields: &[
            FieldInfo {
                name: "SLICE_START",
                field: regs::context::db_depth_view::SLICE_START.bits(),
            },
            FieldInfo {
                name: "SLICE_MAX",
                field: regs::context::db_depth_view::SLICE_MAX.bits(),
            },
            FieldInfo {
                name: "Z_READ_ONLY",
                field: regs::context::db_depth_view::Z_READ_ONLY.bits(),
            },
            FieldInfo {
                name: "STENCIL_READ_ONLY",
                field: regs::context::db_depth_view::STENCIL_READ_ONLY.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::DB_RENDER_OVERRIDE.address(),
        name: "DB_RENDER_OVERRIDE",
        space: regs::context::DB_RENDER_OVERRIDE.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::DB_RENDER_OVERRIDE2.address(),
        name: "DB_RENDER_OVERRIDE2",
        space: regs::context::DB_RENDER_OVERRIDE2.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::DB_HTILE_DATA_BASE.address(),
        name: "DB_HTILE_DATA_BASE",
        space: regs::context::DB_HTILE_DATA_BASE.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::DB_DEPTH_BOUNDS_MIN.address(),
        name: "DB_DEPTH_BOUNDS_MIN",
        space: regs::context::DB_DEPTH_BOUNDS_MIN.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::DB_DEPTH_BOUNDS_MAX.address(),
        name: "DB_DEPTH_BOUNDS_MAX",
        space: regs::context::DB_DEPTH_BOUNDS_MAX.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::DB_STENCIL_CLEAR.address(),
        name: "DB_STENCIL_CLEAR",
        space: regs::context::DB_STENCIL_CLEAR.space(),
        fields: &[FieldInfo {
            name: "CLEAR",
            field: regs::context::db_stencil_clear::CLEAR.bits(),
        }],
    },
    RegisterInfo {
        address: regs::context::DB_DEPTH_CLEAR.address(),
        name: "DB_DEPTH_CLEAR",
        space: regs::context::DB_DEPTH_CLEAR.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_SC_SCREEN_SCISSOR_TL.address(),
        name: "PA_SC_SCREEN_SCISSOR_TL",
        space: regs::context::PA_SC_SCREEN_SCISSOR_TL.space(),
        fields: &[
            FieldInfo {
                name: "TL_X",
                field: regs::context::pa_sc_screen_scissor_tl::TL_X.bits(),
            },
            FieldInfo {
                name: "TL_Y",
                field: regs::context::pa_sc_screen_scissor_tl::TL_Y.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::PA_SC_SCREEN_SCISSOR_BR.address(),
        name: "PA_SC_SCREEN_SCISSOR_BR",
        space: regs::context::PA_SC_SCREEN_SCISSOR_BR.space(),
        fields: &[
            FieldInfo {
                name: "BR_X",
                field: regs::context::pa_sc_screen_scissor_br::BR_X.bits(),
            },
            FieldInfo {
                name: "BR_Y",
                field: regs::context::pa_sc_screen_scissor_br::BR_Y.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::DB_DEPTH_INFO.address(),
        name: "DB_DEPTH_INFO",
        space: regs::context::DB_DEPTH_INFO.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::DB_Z_INFO.address(),
        name: "DB_Z_INFO",
        space: regs::context::DB_Z_INFO.space(),
        fields: &[
            FieldInfo {
                name: "FORMAT",
                field: regs::context::db_z_info::FORMAT.bits(),
            },
            FieldInfo {
                name: "NUM_SAMPLES",
                field: regs::context::db_z_info::NUM_SAMPLES.bits(),
            },
            FieldInfo {
                name: "TILE_SPLIT",
                field: regs::context::db_z_info::TILE_SPLIT.bits(),
            },
            FieldInfo {
                name: "TILE_MODE_INDEX",
                field: regs::context::db_z_info::TILE_MODE_INDEX.bits(),
            },
            FieldInfo {
                name: "ALLOW_EXPCLEAR",
                field: regs::context::db_z_info::ALLOW_EXPCLEAR.bits(),
            },
            FieldInfo {
                name: "READ_SIZE",
                field: regs::context::db_z_info::READ_SIZE.bits(),
            },
            FieldInfo {
                name: "TILE_SURFACE_ENABLE",
                field: regs::context::db_z_info::TILE_SURFACE_ENABLE.bits(),
            },
            FieldInfo {
                name: "ZRANGE_PRECISION",
                field: regs::context::db_z_info::ZRANGE_PRECISION.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::DB_STENCIL_INFO.address(),
        name: "DB_STENCIL_INFO",
        space: regs::context::DB_STENCIL_INFO.space(),
        fields: &[
            FieldInfo {
                name: "FORMAT",
                field: regs::context::db_stencil_info::FORMAT.bits(),
            },
            FieldInfo {
                name: "TILE_SPLIT",
                field: regs::context::db_stencil_info::TILE_SPLIT.bits(),
            },
            FieldInfo {
                name: "TILE_MODE_INDEX",
                field: regs::context::db_stencil_info::TILE_MODE_INDEX.bits(),
            },
            FieldInfo {
                name: "ALLOW_EXPCLEAR",
                field: regs::context::db_stencil_info::ALLOW_EXPCLEAR.bits(),
            },
            FieldInfo {
                name: "TILE_STENCIL_DISABLE",
                field: regs::context::db_stencil_info::TILE_STENCIL_DISABLE.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::DB_Z_READ_BASE.address(),
        name: "DB_Z_READ_BASE",
        space: regs::context::DB_Z_READ_BASE.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::DB_STENCIL_READ_BASE.address(),
        name: "DB_STENCIL_READ_BASE",
        space: regs::context::DB_STENCIL_READ_BASE.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::DB_Z_WRITE_BASE.address(),
        name: "DB_Z_WRITE_BASE",
        space: regs::context::DB_Z_WRITE_BASE.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::DB_STENCIL_WRITE_BASE.address(),
        name: "DB_STENCIL_WRITE_BASE",
        space: regs::context::DB_STENCIL_WRITE_BASE.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::DB_DEPTH_SIZE.address(),
        name: "DB_DEPTH_SIZE",
        space: regs::context::DB_DEPTH_SIZE.space(),
        fields: &[
            FieldInfo {
                name: "PITCH_TILE_MAX",
                field: regs::context::db_depth_size::PITCH_TILE_MAX.bits(),
            },
            FieldInfo {
                name: "HEIGHT_TILE_MAX",
                field: regs::context::db_depth_size::HEIGHT_TILE_MAX.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::DB_DEPTH_SLICE.address(),
        name: "DB_DEPTH_SLICE",
        space: regs::context::DB_DEPTH_SLICE.space(),
        fields: &[FieldInfo {
            name: "SLICE_TILE_MAX",
            field: regs::context::db_depth_slice::SLICE_TILE_MAX.bits(),
        }],
    },
    RegisterInfo {
        address: regs::context::CB_TARGET_MASK.address(),
        name: "CB_TARGET_MASK",
        space: regs::context::CB_TARGET_MASK.space(),
        fields: &[
            FieldInfo {
                name: "TARGET0_ENABLE",
                field: regs::context::cb_target_mask::TARGET0_ENABLE.bits(),
            },
            FieldInfo {
                name: "TARGET1_ENABLE",
                field: regs::context::cb_target_mask::TARGET1_ENABLE.bits(),
            },
            FieldInfo {
                name: "TARGET2_ENABLE",
                field: regs::context::cb_target_mask::TARGET2_ENABLE.bits(),
            },
            FieldInfo {
                name: "TARGET3_ENABLE",
                field: regs::context::cb_target_mask::TARGET3_ENABLE.bits(),
            },
            FieldInfo {
                name: "TARGET4_ENABLE",
                field: regs::context::cb_target_mask::TARGET4_ENABLE.bits(),
            },
            FieldInfo {
                name: "TARGET5_ENABLE",
                field: regs::context::cb_target_mask::TARGET5_ENABLE.bits(),
            },
            FieldInfo {
                name: "TARGET6_ENABLE",
                field: regs::context::cb_target_mask::TARGET6_ENABLE.bits(),
            },
            FieldInfo {
                name: "TARGET7_ENABLE",
                field: regs::context::cb_target_mask::TARGET7_ENABLE.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::CB_SHADER_MASK.address(),
        name: "CB_SHADER_MASK",
        space: regs::context::CB_SHADER_MASK.space(),
        fields: &[
            FieldInfo {
                name: "OUTPUT0_ENABLE",
                field: regs::context::cb_shader_mask::OUTPUT0_ENABLE.bits(),
            },
            FieldInfo {
                name: "OUTPUT1_ENABLE",
                field: regs::context::cb_shader_mask::OUTPUT1_ENABLE.bits(),
            },
            FieldInfo {
                name: "OUTPUT2_ENABLE",
                field: regs::context::cb_shader_mask::OUTPUT2_ENABLE.bits(),
            },
            FieldInfo {
                name: "OUTPUT3_ENABLE",
                field: regs::context::cb_shader_mask::OUTPUT3_ENABLE.bits(),
            },
            FieldInfo {
                name: "OUTPUT4_ENABLE",
                field: regs::context::cb_shader_mask::OUTPUT4_ENABLE.bits(),
            },
            FieldInfo {
                name: "OUTPUT5_ENABLE",
                field: regs::context::cb_shader_mask::OUTPUT5_ENABLE.bits(),
            },
            FieldInfo {
                name: "OUTPUT6_ENABLE",
                field: regs::context::cb_shader_mask::OUTPUT6_ENABLE.bits(),
            },
            FieldInfo {
                name: "OUTPUT7_ENABLE",
                field: regs::context::cb_shader_mask::OUTPUT7_ENABLE.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::PA_SC_GENERIC_SCISSOR_TL.address(),
        name: "PA_SC_GENERIC_SCISSOR_TL",
        space: regs::context::PA_SC_GENERIC_SCISSOR_TL.space(),
        fields: &[
            FieldInfo {
                name: "TL_X",
                field: regs::context::pa_sc_generic_scissor_tl::TL_X.bits(),
            },
            FieldInfo {
                name: "TL_Y",
                field: regs::context::pa_sc_generic_scissor_tl::TL_Y.bits(),
            },
            FieldInfo {
                name: "WINDOW_OFFSET_DISABLE",
                field: regs::context::pa_sc_generic_scissor_tl::WINDOW_OFFSET_DISABLE.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::PA_SC_GENERIC_SCISSOR_BR.address(),
        name: "PA_SC_GENERIC_SCISSOR_BR",
        space: regs::context::PA_SC_GENERIC_SCISSOR_BR.space(),
        fields: &[
            FieldInfo {
                name: "BR_X",
                field: regs::context::pa_sc_generic_scissor_br::BR_X.bits(),
            },
            FieldInfo {
                name: "BR_Y",
                field: regs::context::pa_sc_generic_scissor_br::BR_Y.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_SCISSOR_0_TL.address(),
        name: "PA_SC_VPORT_SCISSOR_0_TL",
        space: regs::context::PA_SC_VPORT_SCISSOR_0_TL.space(),
        fields: &[
            FieldInfo {
                name: "TL_X",
                field: regs::context::pa_sc_vport_scissor_0_tl::TL_X.bits(),
            },
            FieldInfo {
                name: "TL_Y",
                field: regs::context::pa_sc_vport_scissor_0_tl::TL_Y.bits(),
            },
            FieldInfo {
                name: "WINDOW_OFFSET_DISABLE",
                field: regs::context::pa_sc_vport_scissor_0_tl::WINDOW_OFFSET_DISABLE.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_SCISSOR_0_BR.address(),
        name: "PA_SC_VPORT_SCISSOR_0_BR",
        space: regs::context::PA_SC_VPORT_SCISSOR_0_BR.space(),
        fields: &[
            FieldInfo {
                name: "BR_X",
                field: regs::context::pa_sc_vport_scissor_0_br::BR_X.bits(),
            },
            FieldInfo {
                name: "BR_Y",
                field: regs::context::pa_sc_vport_scissor_0_br::BR_Y.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_SCISSOR_1_TL.address(),
        name: "PA_SC_VPORT_SCISSOR_1_TL",
        space: regs::context::PA_SC_VPORT_SCISSOR_1_TL.space(),
        fields: &[
            FieldInfo {
                name: "TL_X",
                field: regs::context::pa_sc_vport_scissor_1_tl::TL_X.bits(),
            },
            FieldInfo {
                name: "TL_Y",
                field: regs::context::pa_sc_vport_scissor_1_tl::TL_Y.bits(),
            },
            FieldInfo {
                name: "WINDOW_OFFSET_DISABLE",
                field: regs::context::pa_sc_vport_scissor_1_tl::WINDOW_OFFSET_DISABLE.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_SCISSOR_1_BR.address(),
        name: "PA_SC_VPORT_SCISSOR_1_BR",
        space: regs::context::PA_SC_VPORT_SCISSOR_1_BR.space(),
        fields: &[
            FieldInfo {
                name: "BR_X",
                field: regs::context::pa_sc_vport_scissor_1_br::BR_X.bits(),
            },
            FieldInfo {
                name: "BR_Y",
                field: regs::context::pa_sc_vport_scissor_1_br::BR_Y.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_SCISSOR_2_TL.address(),
        name: "PA_SC_VPORT_SCISSOR_2_TL",
        space: regs::context::PA_SC_VPORT_SCISSOR_2_TL.space(),
        fields: &[
            FieldInfo {
                name: "TL_X",
                field: regs::context::pa_sc_vport_scissor_2_tl::TL_X.bits(),
            },
            FieldInfo {
                name: "TL_Y",
                field: regs::context::pa_sc_vport_scissor_2_tl::TL_Y.bits(),
            },
            FieldInfo {
                name: "WINDOW_OFFSET_DISABLE",
                field: regs::context::pa_sc_vport_scissor_2_tl::WINDOW_OFFSET_DISABLE.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_SCISSOR_2_BR.address(),
        name: "PA_SC_VPORT_SCISSOR_2_BR",
        space: regs::context::PA_SC_VPORT_SCISSOR_2_BR.space(),
        fields: &[
            FieldInfo {
                name: "BR_X",
                field: regs::context::pa_sc_vport_scissor_2_br::BR_X.bits(),
            },
            FieldInfo {
                name: "BR_Y",
                field: regs::context::pa_sc_vport_scissor_2_br::BR_Y.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_SCISSOR_3_TL.address(),
        name: "PA_SC_VPORT_SCISSOR_3_TL",
        space: regs::context::PA_SC_VPORT_SCISSOR_3_TL.space(),
        fields: &[
            FieldInfo {
                name: "TL_X",
                field: regs::context::pa_sc_vport_scissor_3_tl::TL_X.bits(),
            },
            FieldInfo {
                name: "TL_Y",
                field: regs::context::pa_sc_vport_scissor_3_tl::TL_Y.bits(),
            },
            FieldInfo {
                name: "WINDOW_OFFSET_DISABLE",
                field: regs::context::pa_sc_vport_scissor_3_tl::WINDOW_OFFSET_DISABLE.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_SCISSOR_3_BR.address(),
        name: "PA_SC_VPORT_SCISSOR_3_BR",
        space: regs::context::PA_SC_VPORT_SCISSOR_3_BR.space(),
        fields: &[
            FieldInfo {
                name: "BR_X",
                field: regs::context::pa_sc_vport_scissor_3_br::BR_X.bits(),
            },
            FieldInfo {
                name: "BR_Y",
                field: regs::context::pa_sc_vport_scissor_3_br::BR_Y.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_SCISSOR_4_TL.address(),
        name: "PA_SC_VPORT_SCISSOR_4_TL",
        space: regs::context::PA_SC_VPORT_SCISSOR_4_TL.space(),
        fields: &[
            FieldInfo {
                name: "TL_X",
                field: regs::context::pa_sc_vport_scissor_4_tl::TL_X.bits(),
            },
            FieldInfo {
                name: "TL_Y",
                field: regs::context::pa_sc_vport_scissor_4_tl::TL_Y.bits(),
            },
            FieldInfo {
                name: "WINDOW_OFFSET_DISABLE",
                field: regs::context::pa_sc_vport_scissor_4_tl::WINDOW_OFFSET_DISABLE.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_SCISSOR_4_BR.address(),
        name: "PA_SC_VPORT_SCISSOR_4_BR",
        space: regs::context::PA_SC_VPORT_SCISSOR_4_BR.space(),
        fields: &[
            FieldInfo {
                name: "BR_X",
                field: regs::context::pa_sc_vport_scissor_4_br::BR_X.bits(),
            },
            FieldInfo {
                name: "BR_Y",
                field: regs::context::pa_sc_vport_scissor_4_br::BR_Y.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_SCISSOR_5_TL.address(),
        name: "PA_SC_VPORT_SCISSOR_5_TL",
        space: regs::context::PA_SC_VPORT_SCISSOR_5_TL.space(),
        fields: &[
            FieldInfo {
                name: "TL_X",
                field: regs::context::pa_sc_vport_scissor_5_tl::TL_X.bits(),
            },
            FieldInfo {
                name: "TL_Y",
                field: regs::context::pa_sc_vport_scissor_5_tl::TL_Y.bits(),
            },
            FieldInfo {
                name: "WINDOW_OFFSET_DISABLE",
                field: regs::context::pa_sc_vport_scissor_5_tl::WINDOW_OFFSET_DISABLE.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_SCISSOR_5_BR.address(),
        name: "PA_SC_VPORT_SCISSOR_5_BR",
        space: regs::context::PA_SC_VPORT_SCISSOR_5_BR.space(),
        fields: &[
            FieldInfo {
                name: "BR_X",
                field: regs::context::pa_sc_vport_scissor_5_br::BR_X.bits(),
            },
            FieldInfo {
                name: "BR_Y",
                field: regs::context::pa_sc_vport_scissor_5_br::BR_Y.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_SCISSOR_6_TL.address(),
        name: "PA_SC_VPORT_SCISSOR_6_TL",
        space: regs::context::PA_SC_VPORT_SCISSOR_6_TL.space(),
        fields: &[
            FieldInfo {
                name: "TL_X",
                field: regs::context::pa_sc_vport_scissor_6_tl::TL_X.bits(),
            },
            FieldInfo {
                name: "TL_Y",
                field: regs::context::pa_sc_vport_scissor_6_tl::TL_Y.bits(),
            },
            FieldInfo {
                name: "WINDOW_OFFSET_DISABLE",
                field: regs::context::pa_sc_vport_scissor_6_tl::WINDOW_OFFSET_DISABLE.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_SCISSOR_6_BR.address(),
        name: "PA_SC_VPORT_SCISSOR_6_BR",
        space: regs::context::PA_SC_VPORT_SCISSOR_6_BR.space(),
        fields: &[
            FieldInfo {
                name: "BR_X",
                field: regs::context::pa_sc_vport_scissor_6_br::BR_X.bits(),
            },
            FieldInfo {
                name: "BR_Y",
                field: regs::context::pa_sc_vport_scissor_6_br::BR_Y.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_SCISSOR_7_TL.address(),
        name: "PA_SC_VPORT_SCISSOR_7_TL",
        space: regs::context::PA_SC_VPORT_SCISSOR_7_TL.space(),
        fields: &[
            FieldInfo {
                name: "TL_X",
                field: regs::context::pa_sc_vport_scissor_7_tl::TL_X.bits(),
            },
            FieldInfo {
                name: "TL_Y",
                field: regs::context::pa_sc_vport_scissor_7_tl::TL_Y.bits(),
            },
            FieldInfo {
                name: "WINDOW_OFFSET_DISABLE",
                field: regs::context::pa_sc_vport_scissor_7_tl::WINDOW_OFFSET_DISABLE.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_SCISSOR_7_BR.address(),
        name: "PA_SC_VPORT_SCISSOR_7_BR",
        space: regs::context::PA_SC_VPORT_SCISSOR_7_BR.space(),
        fields: &[
            FieldInfo {
                name: "BR_X",
                field: regs::context::pa_sc_vport_scissor_7_br::BR_X.bits(),
            },
            FieldInfo {
                name: "BR_Y",
                field: regs::context::pa_sc_vport_scissor_7_br::BR_Y.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_SCISSOR_8_TL.address(),
        name: "PA_SC_VPORT_SCISSOR_8_TL",
        space: regs::context::PA_SC_VPORT_SCISSOR_8_TL.space(),
        fields: &[
            FieldInfo {
                name: "TL_X",
                field: regs::context::pa_sc_vport_scissor_8_tl::TL_X.bits(),
            },
            FieldInfo {
                name: "TL_Y",
                field: regs::context::pa_sc_vport_scissor_8_tl::TL_Y.bits(),
            },
            FieldInfo {
                name: "WINDOW_OFFSET_DISABLE",
                field: regs::context::pa_sc_vport_scissor_8_tl::WINDOW_OFFSET_DISABLE.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_SCISSOR_8_BR.address(),
        name: "PA_SC_VPORT_SCISSOR_8_BR",
        space: regs::context::PA_SC_VPORT_SCISSOR_8_BR.space(),
        fields: &[
            FieldInfo {
                name: "BR_X",
                field: regs::context::pa_sc_vport_scissor_8_br::BR_X.bits(),
            },
            FieldInfo {
                name: "BR_Y",
                field: regs::context::pa_sc_vport_scissor_8_br::BR_Y.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_SCISSOR_9_TL.address(),
        name: "PA_SC_VPORT_SCISSOR_9_TL",
        space: regs::context::PA_SC_VPORT_SCISSOR_9_TL.space(),
        fields: &[
            FieldInfo {
                name: "TL_X",
                field: regs::context::pa_sc_vport_scissor_9_tl::TL_X.bits(),
            },
            FieldInfo {
                name: "TL_Y",
                field: regs::context::pa_sc_vport_scissor_9_tl::TL_Y.bits(),
            },
            FieldInfo {
                name: "WINDOW_OFFSET_DISABLE",
                field: regs::context::pa_sc_vport_scissor_9_tl::WINDOW_OFFSET_DISABLE.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_SCISSOR_9_BR.address(),
        name: "PA_SC_VPORT_SCISSOR_9_BR",
        space: regs::context::PA_SC_VPORT_SCISSOR_9_BR.space(),
        fields: &[
            FieldInfo {
                name: "BR_X",
                field: regs::context::pa_sc_vport_scissor_9_br::BR_X.bits(),
            },
            FieldInfo {
                name: "BR_Y",
                field: regs::context::pa_sc_vport_scissor_9_br::BR_Y.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_SCISSOR_10_TL.address(),
        name: "PA_SC_VPORT_SCISSOR_10_TL",
        space: regs::context::PA_SC_VPORT_SCISSOR_10_TL.space(),
        fields: &[
            FieldInfo {
                name: "TL_X",
                field: regs::context::pa_sc_vport_scissor_10_tl::TL_X.bits(),
            },
            FieldInfo {
                name: "TL_Y",
                field: regs::context::pa_sc_vport_scissor_10_tl::TL_Y.bits(),
            },
            FieldInfo {
                name: "WINDOW_OFFSET_DISABLE",
                field: regs::context::pa_sc_vport_scissor_10_tl::WINDOW_OFFSET_DISABLE.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_SCISSOR_10_BR.address(),
        name: "PA_SC_VPORT_SCISSOR_10_BR",
        space: regs::context::PA_SC_VPORT_SCISSOR_10_BR.space(),
        fields: &[
            FieldInfo {
                name: "BR_X",
                field: regs::context::pa_sc_vport_scissor_10_br::BR_X.bits(),
            },
            FieldInfo {
                name: "BR_Y",
                field: regs::context::pa_sc_vport_scissor_10_br::BR_Y.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_SCISSOR_11_TL.address(),
        name: "PA_SC_VPORT_SCISSOR_11_TL",
        space: regs::context::PA_SC_VPORT_SCISSOR_11_TL.space(),
        fields: &[
            FieldInfo {
                name: "TL_X",
                field: regs::context::pa_sc_vport_scissor_11_tl::TL_X.bits(),
            },
            FieldInfo {
                name: "TL_Y",
                field: regs::context::pa_sc_vport_scissor_11_tl::TL_Y.bits(),
            },
            FieldInfo {
                name: "WINDOW_OFFSET_DISABLE",
                field: regs::context::pa_sc_vport_scissor_11_tl::WINDOW_OFFSET_DISABLE.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_SCISSOR_11_BR.address(),
        name: "PA_SC_VPORT_SCISSOR_11_BR",
        space: regs::context::PA_SC_VPORT_SCISSOR_11_BR.space(),
        fields: &[
            FieldInfo {
                name: "BR_X",
                field: regs::context::pa_sc_vport_scissor_11_br::BR_X.bits(),
            },
            FieldInfo {
                name: "BR_Y",
                field: regs::context::pa_sc_vport_scissor_11_br::BR_Y.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_SCISSOR_12_TL.address(),
        name: "PA_SC_VPORT_SCISSOR_12_TL",
        space: regs::context::PA_SC_VPORT_SCISSOR_12_TL.space(),
        fields: &[
            FieldInfo {
                name: "TL_X",
                field: regs::context::pa_sc_vport_scissor_12_tl::TL_X.bits(),
            },
            FieldInfo {
                name: "TL_Y",
                field: regs::context::pa_sc_vport_scissor_12_tl::TL_Y.bits(),
            },
            FieldInfo {
                name: "WINDOW_OFFSET_DISABLE",
                field: regs::context::pa_sc_vport_scissor_12_tl::WINDOW_OFFSET_DISABLE.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_SCISSOR_12_BR.address(),
        name: "PA_SC_VPORT_SCISSOR_12_BR",
        space: regs::context::PA_SC_VPORT_SCISSOR_12_BR.space(),
        fields: &[
            FieldInfo {
                name: "BR_X",
                field: regs::context::pa_sc_vport_scissor_12_br::BR_X.bits(),
            },
            FieldInfo {
                name: "BR_Y",
                field: regs::context::pa_sc_vport_scissor_12_br::BR_Y.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_SCISSOR_13_TL.address(),
        name: "PA_SC_VPORT_SCISSOR_13_TL",
        space: regs::context::PA_SC_VPORT_SCISSOR_13_TL.space(),
        fields: &[
            FieldInfo {
                name: "TL_X",
                field: regs::context::pa_sc_vport_scissor_13_tl::TL_X.bits(),
            },
            FieldInfo {
                name: "TL_Y",
                field: regs::context::pa_sc_vport_scissor_13_tl::TL_Y.bits(),
            },
            FieldInfo {
                name: "WINDOW_OFFSET_DISABLE",
                field: regs::context::pa_sc_vport_scissor_13_tl::WINDOW_OFFSET_DISABLE.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_SCISSOR_13_BR.address(),
        name: "PA_SC_VPORT_SCISSOR_13_BR",
        space: regs::context::PA_SC_VPORT_SCISSOR_13_BR.space(),
        fields: &[
            FieldInfo {
                name: "BR_X",
                field: regs::context::pa_sc_vport_scissor_13_br::BR_X.bits(),
            },
            FieldInfo {
                name: "BR_Y",
                field: regs::context::pa_sc_vport_scissor_13_br::BR_Y.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_SCISSOR_14_TL.address(),
        name: "PA_SC_VPORT_SCISSOR_14_TL",
        space: regs::context::PA_SC_VPORT_SCISSOR_14_TL.space(),
        fields: &[
            FieldInfo {
                name: "TL_X",
                field: regs::context::pa_sc_vport_scissor_14_tl::TL_X.bits(),
            },
            FieldInfo {
                name: "TL_Y",
                field: regs::context::pa_sc_vport_scissor_14_tl::TL_Y.bits(),
            },
            FieldInfo {
                name: "WINDOW_OFFSET_DISABLE",
                field: regs::context::pa_sc_vport_scissor_14_tl::WINDOW_OFFSET_DISABLE.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_SCISSOR_14_BR.address(),
        name: "PA_SC_VPORT_SCISSOR_14_BR",
        space: regs::context::PA_SC_VPORT_SCISSOR_14_BR.space(),
        fields: &[
            FieldInfo {
                name: "BR_X",
                field: regs::context::pa_sc_vport_scissor_14_br::BR_X.bits(),
            },
            FieldInfo {
                name: "BR_Y",
                field: regs::context::pa_sc_vport_scissor_14_br::BR_Y.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_SCISSOR_15_TL.address(),
        name: "PA_SC_VPORT_SCISSOR_15_TL",
        space: regs::context::PA_SC_VPORT_SCISSOR_15_TL.space(),
        fields: &[
            FieldInfo {
                name: "TL_X",
                field: regs::context::pa_sc_vport_scissor_15_tl::TL_X.bits(),
            },
            FieldInfo {
                name: "TL_Y",
                field: regs::context::pa_sc_vport_scissor_15_tl::TL_Y.bits(),
            },
            FieldInfo {
                name: "WINDOW_OFFSET_DISABLE",
                field: regs::context::pa_sc_vport_scissor_15_tl::WINDOW_OFFSET_DISABLE.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_SCISSOR_15_BR.address(),
        name: "PA_SC_VPORT_SCISSOR_15_BR",
        space: regs::context::PA_SC_VPORT_SCISSOR_15_BR.space(),
        fields: &[
            FieldInfo {
                name: "BR_X",
                field: regs::context::pa_sc_vport_scissor_15_br::BR_X.bits(),
            },
            FieldInfo {
                name: "BR_Y",
                field: regs::context::pa_sc_vport_scissor_15_br::BR_Y.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_ZMIN_0.address(),
        name: "PA_SC_VPORT_ZMIN_0",
        space: regs::context::PA_SC_VPORT_ZMIN_0.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_ZMAX_0.address(),
        name: "PA_SC_VPORT_ZMAX_0",
        space: regs::context::PA_SC_VPORT_ZMAX_0.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_ZMIN_1.address(),
        name: "PA_SC_VPORT_ZMIN_1",
        space: regs::context::PA_SC_VPORT_ZMIN_1.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_ZMAX_1.address(),
        name: "PA_SC_VPORT_ZMAX_1",
        space: regs::context::PA_SC_VPORT_ZMAX_1.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_ZMIN_2.address(),
        name: "PA_SC_VPORT_ZMIN_2",
        space: regs::context::PA_SC_VPORT_ZMIN_2.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_ZMAX_2.address(),
        name: "PA_SC_VPORT_ZMAX_2",
        space: regs::context::PA_SC_VPORT_ZMAX_2.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_ZMIN_3.address(),
        name: "PA_SC_VPORT_ZMIN_3",
        space: regs::context::PA_SC_VPORT_ZMIN_3.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_ZMAX_3.address(),
        name: "PA_SC_VPORT_ZMAX_3",
        space: regs::context::PA_SC_VPORT_ZMAX_3.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_ZMIN_4.address(),
        name: "PA_SC_VPORT_ZMIN_4",
        space: regs::context::PA_SC_VPORT_ZMIN_4.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_ZMAX_4.address(),
        name: "PA_SC_VPORT_ZMAX_4",
        space: regs::context::PA_SC_VPORT_ZMAX_4.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_ZMIN_5.address(),
        name: "PA_SC_VPORT_ZMIN_5",
        space: regs::context::PA_SC_VPORT_ZMIN_5.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_ZMAX_5.address(),
        name: "PA_SC_VPORT_ZMAX_5",
        space: regs::context::PA_SC_VPORT_ZMAX_5.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_ZMIN_6.address(),
        name: "PA_SC_VPORT_ZMIN_6",
        space: regs::context::PA_SC_VPORT_ZMIN_6.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_ZMAX_6.address(),
        name: "PA_SC_VPORT_ZMAX_6",
        space: regs::context::PA_SC_VPORT_ZMAX_6.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_ZMIN_7.address(),
        name: "PA_SC_VPORT_ZMIN_7",
        space: regs::context::PA_SC_VPORT_ZMIN_7.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_ZMAX_7.address(),
        name: "PA_SC_VPORT_ZMAX_7",
        space: regs::context::PA_SC_VPORT_ZMAX_7.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_ZMIN_8.address(),
        name: "PA_SC_VPORT_ZMIN_8",
        space: regs::context::PA_SC_VPORT_ZMIN_8.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_ZMAX_8.address(),
        name: "PA_SC_VPORT_ZMAX_8",
        space: regs::context::PA_SC_VPORT_ZMAX_8.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_ZMIN_9.address(),
        name: "PA_SC_VPORT_ZMIN_9",
        space: regs::context::PA_SC_VPORT_ZMIN_9.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_ZMAX_9.address(),
        name: "PA_SC_VPORT_ZMAX_9",
        space: regs::context::PA_SC_VPORT_ZMAX_9.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_ZMIN_10.address(),
        name: "PA_SC_VPORT_ZMIN_10",
        space: regs::context::PA_SC_VPORT_ZMIN_10.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_ZMAX_10.address(),
        name: "PA_SC_VPORT_ZMAX_10",
        space: regs::context::PA_SC_VPORT_ZMAX_10.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_ZMIN_11.address(),
        name: "PA_SC_VPORT_ZMIN_11",
        space: regs::context::PA_SC_VPORT_ZMIN_11.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_ZMAX_11.address(),
        name: "PA_SC_VPORT_ZMAX_11",
        space: regs::context::PA_SC_VPORT_ZMAX_11.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_ZMIN_12.address(),
        name: "PA_SC_VPORT_ZMIN_12",
        space: regs::context::PA_SC_VPORT_ZMIN_12.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_ZMAX_12.address(),
        name: "PA_SC_VPORT_ZMAX_12",
        space: regs::context::PA_SC_VPORT_ZMAX_12.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_ZMIN_13.address(),
        name: "PA_SC_VPORT_ZMIN_13",
        space: regs::context::PA_SC_VPORT_ZMIN_13.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_ZMAX_13.address(),
        name: "PA_SC_VPORT_ZMAX_13",
        space: regs::context::PA_SC_VPORT_ZMAX_13.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_ZMIN_14.address(),
        name: "PA_SC_VPORT_ZMIN_14",
        space: regs::context::PA_SC_VPORT_ZMIN_14.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_ZMAX_14.address(),
        name: "PA_SC_VPORT_ZMAX_14",
        space: regs::context::PA_SC_VPORT_ZMAX_14.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_ZMIN_15.address(),
        name: "PA_SC_VPORT_ZMIN_15",
        space: regs::context::PA_SC_VPORT_ZMIN_15.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_SC_VPORT_ZMAX_15.address(),
        name: "PA_SC_VPORT_ZMAX_15",
        space: regs::context::PA_SC_VPORT_ZMAX_15.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::VGT_MAX_VTX_INDX.address(),
        name: "VGT_MAX_VTX_INDX",
        space: regs::context::VGT_MAX_VTX_INDX.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::VGT_MIN_VTX_INDX.address(),
        name: "VGT_MIN_VTX_INDX",
        space: regs::context::VGT_MIN_VTX_INDX.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::VGT_INDX_OFFSET.address(),
        name: "VGT_INDX_OFFSET",
        space: regs::context::VGT_INDX_OFFSET.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::VGT_MULTI_PRIM_IB_RESET_INDX.address(),
        name: "VGT_MULTI_PRIM_IB_RESET_INDX",
        space: regs::context::VGT_MULTI_PRIM_IB_RESET_INDX.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::CB_BLEND_RED.address(),
        name: "CB_BLEND_RED",
        space: regs::context::CB_BLEND_RED.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::CB_BLEND_GREEN.address(),
        name: "CB_BLEND_GREEN",
        space: regs::context::CB_BLEND_GREEN.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::CB_BLEND_BLUE.address(),
        name: "CB_BLEND_BLUE",
        space: regs::context::CB_BLEND_BLUE.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::CB_BLEND_ALPHA.address(),
        name: "CB_BLEND_ALPHA",
        space: regs::context::CB_BLEND_ALPHA.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::DB_STENCIL_CONTROL.address(),
        name: "DB_STENCIL_CONTROL",
        space: regs::context::DB_STENCIL_CONTROL.space(),
        fields: &[
            FieldInfo {
                name: "STENCILFAIL",
                field: regs::context::db_stencil_control::STENCILFAIL.bits(),
            },
            FieldInfo {
                name: "STENCILZPASS",
                field: regs::context::db_stencil_control::STENCILZPASS.bits(),
            },
            FieldInfo {
                name: "STENCILZFAIL",
                field: regs::context::db_stencil_control::STENCILZFAIL.bits(),
            },
            FieldInfo {
                name: "STENCILFAIL_BF",
                field: regs::context::db_stencil_control::STENCILFAIL_BF.bits(),
            },
            FieldInfo {
                name: "STENCILZPASS_BF",
                field: regs::context::db_stencil_control::STENCILZPASS_BF.bits(),
            },
            FieldInfo {
                name: "STENCILZFAIL_BF",
                field: regs::context::db_stencil_control::STENCILZFAIL_BF.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::DB_STENCILREFMASK.address(),
        name: "DB_STENCILREFMASK",
        space: regs::context::DB_STENCILREFMASK.space(),
        fields: &[
            FieldInfo {
                name: "STENCILTESTVAL",
                field: regs::context::db_stencilrefmask::STENCILTESTVAL.bits(),
            },
            FieldInfo {
                name: "STENCILMASK",
                field: regs::context::db_stencilrefmask::STENCILMASK.bits(),
            },
            FieldInfo {
                name: "STENCILWRITEMASK",
                field: regs::context::db_stencilrefmask::STENCILWRITEMASK.bits(),
            },
            FieldInfo {
                name: "STENCILOPVAL",
                field: regs::context::db_stencilrefmask::STENCILOPVAL.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::DB_STENCILREFMASK_BF.address(),
        name: "DB_STENCILREFMASK_BF",
        space: regs::context::DB_STENCILREFMASK_BF.space(),
        fields: &[
            FieldInfo {
                name: "STENCILTESTVAL_BF",
                field: regs::context::db_stencilrefmask_bf::STENCILTESTVAL_BF.bits(),
            },
            FieldInfo {
                name: "STENCILMASK_BF",
                field: regs::context::db_stencilrefmask_bf::STENCILMASK_BF.bits(),
            },
            FieldInfo {
                name: "STENCILWRITEMASK_BF",
                field: regs::context::db_stencilrefmask_bf::STENCILWRITEMASK_BF.bits(),
            },
            FieldInfo {
                name: "STENCILOPVAL_BF",
                field: regs::context::db_stencilrefmask_bf::STENCILOPVAL_BF.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_XSCALE.address(),
        name: "PA_CL_VPORT_XSCALE",
        space: regs::context::PA_CL_VPORT_XSCALE.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_XOFFSET.address(),
        name: "PA_CL_VPORT_XOFFSET",
        space: regs::context::PA_CL_VPORT_XOFFSET.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_YSCALE.address(),
        name: "PA_CL_VPORT_YSCALE",
        space: regs::context::PA_CL_VPORT_YSCALE.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_YOFFSET.address(),
        name: "PA_CL_VPORT_YOFFSET",
        space: regs::context::PA_CL_VPORT_YOFFSET.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_ZSCALE.address(),
        name: "PA_CL_VPORT_ZSCALE",
        space: regs::context::PA_CL_VPORT_ZSCALE.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_ZOFFSET.address(),
        name: "PA_CL_VPORT_ZOFFSET",
        space: regs::context::PA_CL_VPORT_ZOFFSET.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_XSCALE_1.address(),
        name: "PA_CL_VPORT_XSCALE_1",
        space: regs::context::PA_CL_VPORT_XSCALE_1.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_XOFFSET_1.address(),
        name: "PA_CL_VPORT_XOFFSET_1",
        space: regs::context::PA_CL_VPORT_XOFFSET_1.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_YSCALE_1.address(),
        name: "PA_CL_VPORT_YSCALE_1",
        space: regs::context::PA_CL_VPORT_YSCALE_1.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_YOFFSET_1.address(),
        name: "PA_CL_VPORT_YOFFSET_1",
        space: regs::context::PA_CL_VPORT_YOFFSET_1.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_ZSCALE_1.address(),
        name: "PA_CL_VPORT_ZSCALE_1",
        space: regs::context::PA_CL_VPORT_ZSCALE_1.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_ZOFFSET_1.address(),
        name: "PA_CL_VPORT_ZOFFSET_1",
        space: regs::context::PA_CL_VPORT_ZOFFSET_1.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_XSCALE_2.address(),
        name: "PA_CL_VPORT_XSCALE_2",
        space: regs::context::PA_CL_VPORT_XSCALE_2.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_XOFFSET_2.address(),
        name: "PA_CL_VPORT_XOFFSET_2",
        space: regs::context::PA_CL_VPORT_XOFFSET_2.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_YSCALE_2.address(),
        name: "PA_CL_VPORT_YSCALE_2",
        space: regs::context::PA_CL_VPORT_YSCALE_2.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_YOFFSET_2.address(),
        name: "PA_CL_VPORT_YOFFSET_2",
        space: regs::context::PA_CL_VPORT_YOFFSET_2.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_ZSCALE_2.address(),
        name: "PA_CL_VPORT_ZSCALE_2",
        space: regs::context::PA_CL_VPORT_ZSCALE_2.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_ZOFFSET_2.address(),
        name: "PA_CL_VPORT_ZOFFSET_2",
        space: regs::context::PA_CL_VPORT_ZOFFSET_2.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_XSCALE_3.address(),
        name: "PA_CL_VPORT_XSCALE_3",
        space: regs::context::PA_CL_VPORT_XSCALE_3.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_XOFFSET_3.address(),
        name: "PA_CL_VPORT_XOFFSET_3",
        space: regs::context::PA_CL_VPORT_XOFFSET_3.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_YSCALE_3.address(),
        name: "PA_CL_VPORT_YSCALE_3",
        space: regs::context::PA_CL_VPORT_YSCALE_3.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_YOFFSET_3.address(),
        name: "PA_CL_VPORT_YOFFSET_3",
        space: regs::context::PA_CL_VPORT_YOFFSET_3.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_ZSCALE_3.address(),
        name: "PA_CL_VPORT_ZSCALE_3",
        space: regs::context::PA_CL_VPORT_ZSCALE_3.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_ZOFFSET_3.address(),
        name: "PA_CL_VPORT_ZOFFSET_3",
        space: regs::context::PA_CL_VPORT_ZOFFSET_3.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_XSCALE_4.address(),
        name: "PA_CL_VPORT_XSCALE_4",
        space: regs::context::PA_CL_VPORT_XSCALE_4.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_XOFFSET_4.address(),
        name: "PA_CL_VPORT_XOFFSET_4",
        space: regs::context::PA_CL_VPORT_XOFFSET_4.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_YSCALE_4.address(),
        name: "PA_CL_VPORT_YSCALE_4",
        space: regs::context::PA_CL_VPORT_YSCALE_4.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_YOFFSET_4.address(),
        name: "PA_CL_VPORT_YOFFSET_4",
        space: regs::context::PA_CL_VPORT_YOFFSET_4.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_ZSCALE_4.address(),
        name: "PA_CL_VPORT_ZSCALE_4",
        space: regs::context::PA_CL_VPORT_ZSCALE_4.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_ZOFFSET_4.address(),
        name: "PA_CL_VPORT_ZOFFSET_4",
        space: regs::context::PA_CL_VPORT_ZOFFSET_4.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_XSCALE_5.address(),
        name: "PA_CL_VPORT_XSCALE_5",
        space: regs::context::PA_CL_VPORT_XSCALE_5.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_XOFFSET_5.address(),
        name: "PA_CL_VPORT_XOFFSET_5",
        space: regs::context::PA_CL_VPORT_XOFFSET_5.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_YSCALE_5.address(),
        name: "PA_CL_VPORT_YSCALE_5",
        space: regs::context::PA_CL_VPORT_YSCALE_5.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_YOFFSET_5.address(),
        name: "PA_CL_VPORT_YOFFSET_5",
        space: regs::context::PA_CL_VPORT_YOFFSET_5.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_ZSCALE_5.address(),
        name: "PA_CL_VPORT_ZSCALE_5",
        space: regs::context::PA_CL_VPORT_ZSCALE_5.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_ZOFFSET_5.address(),
        name: "PA_CL_VPORT_ZOFFSET_5",
        space: regs::context::PA_CL_VPORT_ZOFFSET_5.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_XSCALE_6.address(),
        name: "PA_CL_VPORT_XSCALE_6",
        space: regs::context::PA_CL_VPORT_XSCALE_6.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_XOFFSET_6.address(),
        name: "PA_CL_VPORT_XOFFSET_6",
        space: regs::context::PA_CL_VPORT_XOFFSET_6.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_YSCALE_6.address(),
        name: "PA_CL_VPORT_YSCALE_6",
        space: regs::context::PA_CL_VPORT_YSCALE_6.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_YOFFSET_6.address(),
        name: "PA_CL_VPORT_YOFFSET_6",
        space: regs::context::PA_CL_VPORT_YOFFSET_6.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_ZSCALE_6.address(),
        name: "PA_CL_VPORT_ZSCALE_6",
        space: regs::context::PA_CL_VPORT_ZSCALE_6.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_ZOFFSET_6.address(),
        name: "PA_CL_VPORT_ZOFFSET_6",
        space: regs::context::PA_CL_VPORT_ZOFFSET_6.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_XSCALE_7.address(),
        name: "PA_CL_VPORT_XSCALE_7",
        space: regs::context::PA_CL_VPORT_XSCALE_7.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_XOFFSET_7.address(),
        name: "PA_CL_VPORT_XOFFSET_7",
        space: regs::context::PA_CL_VPORT_XOFFSET_7.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_YSCALE_7.address(),
        name: "PA_CL_VPORT_YSCALE_7",
        space: regs::context::PA_CL_VPORT_YSCALE_7.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_YOFFSET_7.address(),
        name: "PA_CL_VPORT_YOFFSET_7",
        space: regs::context::PA_CL_VPORT_YOFFSET_7.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_ZSCALE_7.address(),
        name: "PA_CL_VPORT_ZSCALE_7",
        space: regs::context::PA_CL_VPORT_ZSCALE_7.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_ZOFFSET_7.address(),
        name: "PA_CL_VPORT_ZOFFSET_7",
        space: regs::context::PA_CL_VPORT_ZOFFSET_7.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_XSCALE_8.address(),
        name: "PA_CL_VPORT_XSCALE_8",
        space: regs::context::PA_CL_VPORT_XSCALE_8.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_XOFFSET_8.address(),
        name: "PA_CL_VPORT_XOFFSET_8",
        space: regs::context::PA_CL_VPORT_XOFFSET_8.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_YSCALE_8.address(),
        name: "PA_CL_VPORT_YSCALE_8",
        space: regs::context::PA_CL_VPORT_YSCALE_8.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_YOFFSET_8.address(),
        name: "PA_CL_VPORT_YOFFSET_8",
        space: regs::context::PA_CL_VPORT_YOFFSET_8.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_ZSCALE_8.address(),
        name: "PA_CL_VPORT_ZSCALE_8",
        space: regs::context::PA_CL_VPORT_ZSCALE_8.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_ZOFFSET_8.address(),
        name: "PA_CL_VPORT_ZOFFSET_8",
        space: regs::context::PA_CL_VPORT_ZOFFSET_8.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_XSCALE_9.address(),
        name: "PA_CL_VPORT_XSCALE_9",
        space: regs::context::PA_CL_VPORT_XSCALE_9.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_XOFFSET_9.address(),
        name: "PA_CL_VPORT_XOFFSET_9",
        space: regs::context::PA_CL_VPORT_XOFFSET_9.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_YSCALE_9.address(),
        name: "PA_CL_VPORT_YSCALE_9",
        space: regs::context::PA_CL_VPORT_YSCALE_9.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_YOFFSET_9.address(),
        name: "PA_CL_VPORT_YOFFSET_9",
        space: regs::context::PA_CL_VPORT_YOFFSET_9.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_ZSCALE_9.address(),
        name: "PA_CL_VPORT_ZSCALE_9",
        space: regs::context::PA_CL_VPORT_ZSCALE_9.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_ZOFFSET_9.address(),
        name: "PA_CL_VPORT_ZOFFSET_9",
        space: regs::context::PA_CL_VPORT_ZOFFSET_9.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_XSCALE_10.address(),
        name: "PA_CL_VPORT_XSCALE_10",
        space: regs::context::PA_CL_VPORT_XSCALE_10.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_XOFFSET_10.address(),
        name: "PA_CL_VPORT_XOFFSET_10",
        space: regs::context::PA_CL_VPORT_XOFFSET_10.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_YSCALE_10.address(),
        name: "PA_CL_VPORT_YSCALE_10",
        space: regs::context::PA_CL_VPORT_YSCALE_10.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_YOFFSET_10.address(),
        name: "PA_CL_VPORT_YOFFSET_10",
        space: regs::context::PA_CL_VPORT_YOFFSET_10.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_ZSCALE_10.address(),
        name: "PA_CL_VPORT_ZSCALE_10",
        space: regs::context::PA_CL_VPORT_ZSCALE_10.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_ZOFFSET_10.address(),
        name: "PA_CL_VPORT_ZOFFSET_10",
        space: regs::context::PA_CL_VPORT_ZOFFSET_10.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_XSCALE_11.address(),
        name: "PA_CL_VPORT_XSCALE_11",
        space: regs::context::PA_CL_VPORT_XSCALE_11.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_XOFFSET_11.address(),
        name: "PA_CL_VPORT_XOFFSET_11",
        space: regs::context::PA_CL_VPORT_XOFFSET_11.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_YSCALE_11.address(),
        name: "PA_CL_VPORT_YSCALE_11",
        space: regs::context::PA_CL_VPORT_YSCALE_11.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_YOFFSET_11.address(),
        name: "PA_CL_VPORT_YOFFSET_11",
        space: regs::context::PA_CL_VPORT_YOFFSET_11.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_ZSCALE_11.address(),
        name: "PA_CL_VPORT_ZSCALE_11",
        space: regs::context::PA_CL_VPORT_ZSCALE_11.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_ZOFFSET_11.address(),
        name: "PA_CL_VPORT_ZOFFSET_11",
        space: regs::context::PA_CL_VPORT_ZOFFSET_11.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_XSCALE_12.address(),
        name: "PA_CL_VPORT_XSCALE_12",
        space: regs::context::PA_CL_VPORT_XSCALE_12.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_XOFFSET_12.address(),
        name: "PA_CL_VPORT_XOFFSET_12",
        space: regs::context::PA_CL_VPORT_XOFFSET_12.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_YSCALE_12.address(),
        name: "PA_CL_VPORT_YSCALE_12",
        space: regs::context::PA_CL_VPORT_YSCALE_12.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_YOFFSET_12.address(),
        name: "PA_CL_VPORT_YOFFSET_12",
        space: regs::context::PA_CL_VPORT_YOFFSET_12.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_ZSCALE_12.address(),
        name: "PA_CL_VPORT_ZSCALE_12",
        space: regs::context::PA_CL_VPORT_ZSCALE_12.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_ZOFFSET_12.address(),
        name: "PA_CL_VPORT_ZOFFSET_12",
        space: regs::context::PA_CL_VPORT_ZOFFSET_12.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_XSCALE_13.address(),
        name: "PA_CL_VPORT_XSCALE_13",
        space: regs::context::PA_CL_VPORT_XSCALE_13.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_XOFFSET_13.address(),
        name: "PA_CL_VPORT_XOFFSET_13",
        space: regs::context::PA_CL_VPORT_XOFFSET_13.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_YSCALE_13.address(),
        name: "PA_CL_VPORT_YSCALE_13",
        space: regs::context::PA_CL_VPORT_YSCALE_13.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_YOFFSET_13.address(),
        name: "PA_CL_VPORT_YOFFSET_13",
        space: regs::context::PA_CL_VPORT_YOFFSET_13.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_ZSCALE_13.address(),
        name: "PA_CL_VPORT_ZSCALE_13",
        space: regs::context::PA_CL_VPORT_ZSCALE_13.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_ZOFFSET_13.address(),
        name: "PA_CL_VPORT_ZOFFSET_13",
        space: regs::context::PA_CL_VPORT_ZOFFSET_13.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_XSCALE_14.address(),
        name: "PA_CL_VPORT_XSCALE_14",
        space: regs::context::PA_CL_VPORT_XSCALE_14.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_XOFFSET_14.address(),
        name: "PA_CL_VPORT_XOFFSET_14",
        space: regs::context::PA_CL_VPORT_XOFFSET_14.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_YSCALE_14.address(),
        name: "PA_CL_VPORT_YSCALE_14",
        space: regs::context::PA_CL_VPORT_YSCALE_14.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_YOFFSET_14.address(),
        name: "PA_CL_VPORT_YOFFSET_14",
        space: regs::context::PA_CL_VPORT_YOFFSET_14.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_ZSCALE_14.address(),
        name: "PA_CL_VPORT_ZSCALE_14",
        space: regs::context::PA_CL_VPORT_ZSCALE_14.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_ZOFFSET_14.address(),
        name: "PA_CL_VPORT_ZOFFSET_14",
        space: regs::context::PA_CL_VPORT_ZOFFSET_14.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_XSCALE_15.address(),
        name: "PA_CL_VPORT_XSCALE_15",
        space: regs::context::PA_CL_VPORT_XSCALE_15.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_XOFFSET_15.address(),
        name: "PA_CL_VPORT_XOFFSET_15",
        space: regs::context::PA_CL_VPORT_XOFFSET_15.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_YSCALE_15.address(),
        name: "PA_CL_VPORT_YSCALE_15",
        space: regs::context::PA_CL_VPORT_YSCALE_15.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_YOFFSET_15.address(),
        name: "PA_CL_VPORT_YOFFSET_15",
        space: regs::context::PA_CL_VPORT_YOFFSET_15.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_ZSCALE_15.address(),
        name: "PA_CL_VPORT_ZSCALE_15",
        space: regs::context::PA_CL_VPORT_ZSCALE_15.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VPORT_ZOFFSET_15.address(),
        name: "PA_CL_VPORT_ZOFFSET_15",
        space: regs::context::PA_CL_VPORT_ZOFFSET_15.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::SPI_PS_INPUT_CNTL_0.address(),
        name: "SPI_PS_INPUT_CNTL_0",
        space: regs::context::SPI_PS_INPUT_CNTL_0.space(),
        fields: &[
            FieldInfo {
                name: "OFFSET",
                field: regs::context::spi_ps_input_cntl_0::OFFSET.bits(),
            },
            FieldInfo {
                name: "DEFAULT_VAL",
                field: regs::context::spi_ps_input_cntl_0::DEFAULT_VAL.bits(),
            },
            FieldInfo {
                name: "FLAT_SHADE",
                field: regs::context::spi_ps_input_cntl_0::FLAT_SHADE.bits(),
            },
            FieldInfo {
                name: "CYL_WRAP",
                field: regs::context::spi_ps_input_cntl_0::CYL_WRAP.bits(),
            },
            FieldInfo {
                name: "PT_SPRITE_TEX",
                field: regs::context::spi_ps_input_cntl_0::PT_SPRITE_TEX.bits(),
            },
            FieldInfo {
                name: "DUP",
                field: regs::context::spi_ps_input_cntl_0::DUP.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::SPI_PS_INPUT_CNTL_1.address(),
        name: "SPI_PS_INPUT_CNTL_1",
        space: regs::context::SPI_PS_INPUT_CNTL_1.space(),
        fields: &[
            FieldInfo {
                name: "OFFSET",
                field: regs::context::spi_ps_input_cntl_1::OFFSET.bits(),
            },
            FieldInfo {
                name: "DEFAULT_VAL",
                field: regs::context::spi_ps_input_cntl_1::DEFAULT_VAL.bits(),
            },
            FieldInfo {
                name: "FLAT_SHADE",
                field: regs::context::spi_ps_input_cntl_1::FLAT_SHADE.bits(),
            },
            FieldInfo {
                name: "CYL_WRAP",
                field: regs::context::spi_ps_input_cntl_1::CYL_WRAP.bits(),
            },
            FieldInfo {
                name: "PT_SPRITE_TEX",
                field: regs::context::spi_ps_input_cntl_1::PT_SPRITE_TEX.bits(),
            },
            FieldInfo {
                name: "DUP",
                field: regs::context::spi_ps_input_cntl_1::DUP.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::SPI_PS_INPUT_CNTL_2.address(),
        name: "SPI_PS_INPUT_CNTL_2",
        space: regs::context::SPI_PS_INPUT_CNTL_2.space(),
        fields: &[
            FieldInfo {
                name: "OFFSET",
                field: regs::context::spi_ps_input_cntl_2::OFFSET.bits(),
            },
            FieldInfo {
                name: "DEFAULT_VAL",
                field: regs::context::spi_ps_input_cntl_2::DEFAULT_VAL.bits(),
            },
            FieldInfo {
                name: "FLAT_SHADE",
                field: regs::context::spi_ps_input_cntl_2::FLAT_SHADE.bits(),
            },
            FieldInfo {
                name: "CYL_WRAP",
                field: regs::context::spi_ps_input_cntl_2::CYL_WRAP.bits(),
            },
            FieldInfo {
                name: "PT_SPRITE_TEX",
                field: regs::context::spi_ps_input_cntl_2::PT_SPRITE_TEX.bits(),
            },
            FieldInfo {
                name: "DUP",
                field: regs::context::spi_ps_input_cntl_2::DUP.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::SPI_PS_INPUT_CNTL_3.address(),
        name: "SPI_PS_INPUT_CNTL_3",
        space: regs::context::SPI_PS_INPUT_CNTL_3.space(),
        fields: &[
            FieldInfo {
                name: "OFFSET",
                field: regs::context::spi_ps_input_cntl_3::OFFSET.bits(),
            },
            FieldInfo {
                name: "DEFAULT_VAL",
                field: regs::context::spi_ps_input_cntl_3::DEFAULT_VAL.bits(),
            },
            FieldInfo {
                name: "FLAT_SHADE",
                field: regs::context::spi_ps_input_cntl_3::FLAT_SHADE.bits(),
            },
            FieldInfo {
                name: "CYL_WRAP",
                field: regs::context::spi_ps_input_cntl_3::CYL_WRAP.bits(),
            },
            FieldInfo {
                name: "PT_SPRITE_TEX",
                field: regs::context::spi_ps_input_cntl_3::PT_SPRITE_TEX.bits(),
            },
            FieldInfo {
                name: "DUP",
                field: regs::context::spi_ps_input_cntl_3::DUP.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::SPI_PS_INPUT_CNTL_4.address(),
        name: "SPI_PS_INPUT_CNTL_4",
        space: regs::context::SPI_PS_INPUT_CNTL_4.space(),
        fields: &[
            FieldInfo {
                name: "OFFSET",
                field: regs::context::spi_ps_input_cntl_4::OFFSET.bits(),
            },
            FieldInfo {
                name: "DEFAULT_VAL",
                field: regs::context::spi_ps_input_cntl_4::DEFAULT_VAL.bits(),
            },
            FieldInfo {
                name: "FLAT_SHADE",
                field: regs::context::spi_ps_input_cntl_4::FLAT_SHADE.bits(),
            },
            FieldInfo {
                name: "CYL_WRAP",
                field: regs::context::spi_ps_input_cntl_4::CYL_WRAP.bits(),
            },
            FieldInfo {
                name: "PT_SPRITE_TEX",
                field: regs::context::spi_ps_input_cntl_4::PT_SPRITE_TEX.bits(),
            },
            FieldInfo {
                name: "DUP",
                field: regs::context::spi_ps_input_cntl_4::DUP.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::SPI_PS_INPUT_CNTL_5.address(),
        name: "SPI_PS_INPUT_CNTL_5",
        space: regs::context::SPI_PS_INPUT_CNTL_5.space(),
        fields: &[
            FieldInfo {
                name: "OFFSET",
                field: regs::context::spi_ps_input_cntl_5::OFFSET.bits(),
            },
            FieldInfo {
                name: "DEFAULT_VAL",
                field: regs::context::spi_ps_input_cntl_5::DEFAULT_VAL.bits(),
            },
            FieldInfo {
                name: "FLAT_SHADE",
                field: regs::context::spi_ps_input_cntl_5::FLAT_SHADE.bits(),
            },
            FieldInfo {
                name: "CYL_WRAP",
                field: regs::context::spi_ps_input_cntl_5::CYL_WRAP.bits(),
            },
            FieldInfo {
                name: "PT_SPRITE_TEX",
                field: regs::context::spi_ps_input_cntl_5::PT_SPRITE_TEX.bits(),
            },
            FieldInfo {
                name: "DUP",
                field: regs::context::spi_ps_input_cntl_5::DUP.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::SPI_PS_INPUT_CNTL_6.address(),
        name: "SPI_PS_INPUT_CNTL_6",
        space: regs::context::SPI_PS_INPUT_CNTL_6.space(),
        fields: &[
            FieldInfo {
                name: "OFFSET",
                field: regs::context::spi_ps_input_cntl_6::OFFSET.bits(),
            },
            FieldInfo {
                name: "DEFAULT_VAL",
                field: regs::context::spi_ps_input_cntl_6::DEFAULT_VAL.bits(),
            },
            FieldInfo {
                name: "FLAT_SHADE",
                field: regs::context::spi_ps_input_cntl_6::FLAT_SHADE.bits(),
            },
            FieldInfo {
                name: "CYL_WRAP",
                field: regs::context::spi_ps_input_cntl_6::CYL_WRAP.bits(),
            },
            FieldInfo {
                name: "PT_SPRITE_TEX",
                field: regs::context::spi_ps_input_cntl_6::PT_SPRITE_TEX.bits(),
            },
            FieldInfo {
                name: "DUP",
                field: regs::context::spi_ps_input_cntl_6::DUP.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::SPI_PS_INPUT_CNTL_7.address(),
        name: "SPI_PS_INPUT_CNTL_7",
        space: regs::context::SPI_PS_INPUT_CNTL_7.space(),
        fields: &[
            FieldInfo {
                name: "OFFSET",
                field: regs::context::spi_ps_input_cntl_7::OFFSET.bits(),
            },
            FieldInfo {
                name: "DEFAULT_VAL",
                field: regs::context::spi_ps_input_cntl_7::DEFAULT_VAL.bits(),
            },
            FieldInfo {
                name: "FLAT_SHADE",
                field: regs::context::spi_ps_input_cntl_7::FLAT_SHADE.bits(),
            },
            FieldInfo {
                name: "CYL_WRAP",
                field: regs::context::spi_ps_input_cntl_7::CYL_WRAP.bits(),
            },
            FieldInfo {
                name: "PT_SPRITE_TEX",
                field: regs::context::spi_ps_input_cntl_7::PT_SPRITE_TEX.bits(),
            },
            FieldInfo {
                name: "DUP",
                field: regs::context::spi_ps_input_cntl_7::DUP.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::SPI_PS_INPUT_CNTL_8.address(),
        name: "SPI_PS_INPUT_CNTL_8",
        space: regs::context::SPI_PS_INPUT_CNTL_8.space(),
        fields: &[
            FieldInfo {
                name: "OFFSET",
                field: regs::context::spi_ps_input_cntl_8::OFFSET.bits(),
            },
            FieldInfo {
                name: "DEFAULT_VAL",
                field: regs::context::spi_ps_input_cntl_8::DEFAULT_VAL.bits(),
            },
            FieldInfo {
                name: "FLAT_SHADE",
                field: regs::context::spi_ps_input_cntl_8::FLAT_SHADE.bits(),
            },
            FieldInfo {
                name: "CYL_WRAP",
                field: regs::context::spi_ps_input_cntl_8::CYL_WRAP.bits(),
            },
            FieldInfo {
                name: "PT_SPRITE_TEX",
                field: regs::context::spi_ps_input_cntl_8::PT_SPRITE_TEX.bits(),
            },
            FieldInfo {
                name: "DUP",
                field: regs::context::spi_ps_input_cntl_8::DUP.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::SPI_PS_INPUT_CNTL_9.address(),
        name: "SPI_PS_INPUT_CNTL_9",
        space: regs::context::SPI_PS_INPUT_CNTL_9.space(),
        fields: &[
            FieldInfo {
                name: "OFFSET",
                field: regs::context::spi_ps_input_cntl_9::OFFSET.bits(),
            },
            FieldInfo {
                name: "DEFAULT_VAL",
                field: regs::context::spi_ps_input_cntl_9::DEFAULT_VAL.bits(),
            },
            FieldInfo {
                name: "FLAT_SHADE",
                field: regs::context::spi_ps_input_cntl_9::FLAT_SHADE.bits(),
            },
            FieldInfo {
                name: "CYL_WRAP",
                field: regs::context::spi_ps_input_cntl_9::CYL_WRAP.bits(),
            },
            FieldInfo {
                name: "PT_SPRITE_TEX",
                field: regs::context::spi_ps_input_cntl_9::PT_SPRITE_TEX.bits(),
            },
            FieldInfo {
                name: "DUP",
                field: regs::context::spi_ps_input_cntl_9::DUP.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::SPI_PS_INPUT_CNTL_10.address(),
        name: "SPI_PS_INPUT_CNTL_10",
        space: regs::context::SPI_PS_INPUT_CNTL_10.space(),
        fields: &[
            FieldInfo {
                name: "OFFSET",
                field: regs::context::spi_ps_input_cntl_10::OFFSET.bits(),
            },
            FieldInfo {
                name: "DEFAULT_VAL",
                field: regs::context::spi_ps_input_cntl_10::DEFAULT_VAL.bits(),
            },
            FieldInfo {
                name: "FLAT_SHADE",
                field: regs::context::spi_ps_input_cntl_10::FLAT_SHADE.bits(),
            },
            FieldInfo {
                name: "CYL_WRAP",
                field: regs::context::spi_ps_input_cntl_10::CYL_WRAP.bits(),
            },
            FieldInfo {
                name: "PT_SPRITE_TEX",
                field: regs::context::spi_ps_input_cntl_10::PT_SPRITE_TEX.bits(),
            },
            FieldInfo {
                name: "DUP",
                field: regs::context::spi_ps_input_cntl_10::DUP.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::SPI_PS_INPUT_CNTL_11.address(),
        name: "SPI_PS_INPUT_CNTL_11",
        space: regs::context::SPI_PS_INPUT_CNTL_11.space(),
        fields: &[
            FieldInfo {
                name: "OFFSET",
                field: regs::context::spi_ps_input_cntl_11::OFFSET.bits(),
            },
            FieldInfo {
                name: "DEFAULT_VAL",
                field: regs::context::spi_ps_input_cntl_11::DEFAULT_VAL.bits(),
            },
            FieldInfo {
                name: "FLAT_SHADE",
                field: regs::context::spi_ps_input_cntl_11::FLAT_SHADE.bits(),
            },
            FieldInfo {
                name: "CYL_WRAP",
                field: regs::context::spi_ps_input_cntl_11::CYL_WRAP.bits(),
            },
            FieldInfo {
                name: "PT_SPRITE_TEX",
                field: regs::context::spi_ps_input_cntl_11::PT_SPRITE_TEX.bits(),
            },
            FieldInfo {
                name: "DUP",
                field: regs::context::spi_ps_input_cntl_11::DUP.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::SPI_PS_INPUT_CNTL_12.address(),
        name: "SPI_PS_INPUT_CNTL_12",
        space: regs::context::SPI_PS_INPUT_CNTL_12.space(),
        fields: &[
            FieldInfo {
                name: "OFFSET",
                field: regs::context::spi_ps_input_cntl_12::OFFSET.bits(),
            },
            FieldInfo {
                name: "DEFAULT_VAL",
                field: regs::context::spi_ps_input_cntl_12::DEFAULT_VAL.bits(),
            },
            FieldInfo {
                name: "FLAT_SHADE",
                field: regs::context::spi_ps_input_cntl_12::FLAT_SHADE.bits(),
            },
            FieldInfo {
                name: "CYL_WRAP",
                field: regs::context::spi_ps_input_cntl_12::CYL_WRAP.bits(),
            },
            FieldInfo {
                name: "PT_SPRITE_TEX",
                field: regs::context::spi_ps_input_cntl_12::PT_SPRITE_TEX.bits(),
            },
            FieldInfo {
                name: "DUP",
                field: regs::context::spi_ps_input_cntl_12::DUP.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::SPI_PS_INPUT_CNTL_13.address(),
        name: "SPI_PS_INPUT_CNTL_13",
        space: regs::context::SPI_PS_INPUT_CNTL_13.space(),
        fields: &[
            FieldInfo {
                name: "OFFSET",
                field: regs::context::spi_ps_input_cntl_13::OFFSET.bits(),
            },
            FieldInfo {
                name: "DEFAULT_VAL",
                field: regs::context::spi_ps_input_cntl_13::DEFAULT_VAL.bits(),
            },
            FieldInfo {
                name: "FLAT_SHADE",
                field: regs::context::spi_ps_input_cntl_13::FLAT_SHADE.bits(),
            },
            FieldInfo {
                name: "CYL_WRAP",
                field: regs::context::spi_ps_input_cntl_13::CYL_WRAP.bits(),
            },
            FieldInfo {
                name: "PT_SPRITE_TEX",
                field: regs::context::spi_ps_input_cntl_13::PT_SPRITE_TEX.bits(),
            },
            FieldInfo {
                name: "DUP",
                field: regs::context::spi_ps_input_cntl_13::DUP.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::SPI_PS_INPUT_CNTL_14.address(),
        name: "SPI_PS_INPUT_CNTL_14",
        space: regs::context::SPI_PS_INPUT_CNTL_14.space(),
        fields: &[
            FieldInfo {
                name: "OFFSET",
                field: regs::context::spi_ps_input_cntl_14::OFFSET.bits(),
            },
            FieldInfo {
                name: "DEFAULT_VAL",
                field: regs::context::spi_ps_input_cntl_14::DEFAULT_VAL.bits(),
            },
            FieldInfo {
                name: "FLAT_SHADE",
                field: regs::context::spi_ps_input_cntl_14::FLAT_SHADE.bits(),
            },
            FieldInfo {
                name: "CYL_WRAP",
                field: regs::context::spi_ps_input_cntl_14::CYL_WRAP.bits(),
            },
            FieldInfo {
                name: "PT_SPRITE_TEX",
                field: regs::context::spi_ps_input_cntl_14::PT_SPRITE_TEX.bits(),
            },
            FieldInfo {
                name: "DUP",
                field: regs::context::spi_ps_input_cntl_14::DUP.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::SPI_PS_INPUT_CNTL_15.address(),
        name: "SPI_PS_INPUT_CNTL_15",
        space: regs::context::SPI_PS_INPUT_CNTL_15.space(),
        fields: &[
            FieldInfo {
                name: "OFFSET",
                field: regs::context::spi_ps_input_cntl_15::OFFSET.bits(),
            },
            FieldInfo {
                name: "DEFAULT_VAL",
                field: regs::context::spi_ps_input_cntl_15::DEFAULT_VAL.bits(),
            },
            FieldInfo {
                name: "FLAT_SHADE",
                field: regs::context::spi_ps_input_cntl_15::FLAT_SHADE.bits(),
            },
            FieldInfo {
                name: "CYL_WRAP",
                field: regs::context::spi_ps_input_cntl_15::CYL_WRAP.bits(),
            },
            FieldInfo {
                name: "PT_SPRITE_TEX",
                field: regs::context::spi_ps_input_cntl_15::PT_SPRITE_TEX.bits(),
            },
            FieldInfo {
                name: "DUP",
                field: regs::context::spi_ps_input_cntl_15::DUP.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::SPI_PS_INPUT_CNTL_16.address(),
        name: "SPI_PS_INPUT_CNTL_16",
        space: regs::context::SPI_PS_INPUT_CNTL_16.space(),
        fields: &[
            FieldInfo {
                name: "OFFSET",
                field: regs::context::spi_ps_input_cntl_16::OFFSET.bits(),
            },
            FieldInfo {
                name: "DEFAULT_VAL",
                field: regs::context::spi_ps_input_cntl_16::DEFAULT_VAL.bits(),
            },
            FieldInfo {
                name: "FLAT_SHADE",
                field: regs::context::spi_ps_input_cntl_16::FLAT_SHADE.bits(),
            },
            FieldInfo {
                name: "CYL_WRAP",
                field: regs::context::spi_ps_input_cntl_16::CYL_WRAP.bits(),
            },
            FieldInfo {
                name: "PT_SPRITE_TEX",
                field: regs::context::spi_ps_input_cntl_16::PT_SPRITE_TEX.bits(),
            },
            FieldInfo {
                name: "DUP",
                field: regs::context::spi_ps_input_cntl_16::DUP.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::SPI_PS_INPUT_CNTL_17.address(),
        name: "SPI_PS_INPUT_CNTL_17",
        space: regs::context::SPI_PS_INPUT_CNTL_17.space(),
        fields: &[
            FieldInfo {
                name: "OFFSET",
                field: regs::context::spi_ps_input_cntl_17::OFFSET.bits(),
            },
            FieldInfo {
                name: "DEFAULT_VAL",
                field: regs::context::spi_ps_input_cntl_17::DEFAULT_VAL.bits(),
            },
            FieldInfo {
                name: "FLAT_SHADE",
                field: regs::context::spi_ps_input_cntl_17::FLAT_SHADE.bits(),
            },
            FieldInfo {
                name: "CYL_WRAP",
                field: regs::context::spi_ps_input_cntl_17::CYL_WRAP.bits(),
            },
            FieldInfo {
                name: "PT_SPRITE_TEX",
                field: regs::context::spi_ps_input_cntl_17::PT_SPRITE_TEX.bits(),
            },
            FieldInfo {
                name: "DUP",
                field: regs::context::spi_ps_input_cntl_17::DUP.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::SPI_PS_INPUT_CNTL_18.address(),
        name: "SPI_PS_INPUT_CNTL_18",
        space: regs::context::SPI_PS_INPUT_CNTL_18.space(),
        fields: &[
            FieldInfo {
                name: "OFFSET",
                field: regs::context::spi_ps_input_cntl_18::OFFSET.bits(),
            },
            FieldInfo {
                name: "DEFAULT_VAL",
                field: regs::context::spi_ps_input_cntl_18::DEFAULT_VAL.bits(),
            },
            FieldInfo {
                name: "FLAT_SHADE",
                field: regs::context::spi_ps_input_cntl_18::FLAT_SHADE.bits(),
            },
            FieldInfo {
                name: "CYL_WRAP",
                field: regs::context::spi_ps_input_cntl_18::CYL_WRAP.bits(),
            },
            FieldInfo {
                name: "PT_SPRITE_TEX",
                field: regs::context::spi_ps_input_cntl_18::PT_SPRITE_TEX.bits(),
            },
            FieldInfo {
                name: "DUP",
                field: regs::context::spi_ps_input_cntl_18::DUP.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::SPI_PS_INPUT_CNTL_19.address(),
        name: "SPI_PS_INPUT_CNTL_19",
        space: regs::context::SPI_PS_INPUT_CNTL_19.space(),
        fields: &[
            FieldInfo {
                name: "OFFSET",
                field: regs::context::spi_ps_input_cntl_19::OFFSET.bits(),
            },
            FieldInfo {
                name: "DEFAULT_VAL",
                field: regs::context::spi_ps_input_cntl_19::DEFAULT_VAL.bits(),
            },
            FieldInfo {
                name: "FLAT_SHADE",
                field: regs::context::spi_ps_input_cntl_19::FLAT_SHADE.bits(),
            },
            FieldInfo {
                name: "CYL_WRAP",
                field: regs::context::spi_ps_input_cntl_19::CYL_WRAP.bits(),
            },
            FieldInfo {
                name: "PT_SPRITE_TEX",
                field: regs::context::spi_ps_input_cntl_19::PT_SPRITE_TEX.bits(),
            },
            FieldInfo {
                name: "DUP",
                field: regs::context::spi_ps_input_cntl_19::DUP.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::SPI_PS_INPUT_CNTL_20.address(),
        name: "SPI_PS_INPUT_CNTL_20",
        space: regs::context::SPI_PS_INPUT_CNTL_20.space(),
        fields: &[
            FieldInfo {
                name: "OFFSET",
                field: regs::context::spi_ps_input_cntl_20::OFFSET.bits(),
            },
            FieldInfo {
                name: "DEFAULT_VAL",
                field: regs::context::spi_ps_input_cntl_20::DEFAULT_VAL.bits(),
            },
            FieldInfo {
                name: "FLAT_SHADE",
                field: regs::context::spi_ps_input_cntl_20::FLAT_SHADE.bits(),
            },
            FieldInfo {
                name: "DUP",
                field: regs::context::spi_ps_input_cntl_20::DUP.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::SPI_PS_INPUT_CNTL_21.address(),
        name: "SPI_PS_INPUT_CNTL_21",
        space: regs::context::SPI_PS_INPUT_CNTL_21.space(),
        fields: &[
            FieldInfo {
                name: "OFFSET",
                field: regs::context::spi_ps_input_cntl_21::OFFSET.bits(),
            },
            FieldInfo {
                name: "DEFAULT_VAL",
                field: regs::context::spi_ps_input_cntl_21::DEFAULT_VAL.bits(),
            },
            FieldInfo {
                name: "FLAT_SHADE",
                field: regs::context::spi_ps_input_cntl_21::FLAT_SHADE.bits(),
            },
            FieldInfo {
                name: "DUP",
                field: regs::context::spi_ps_input_cntl_21::DUP.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::SPI_PS_INPUT_CNTL_22.address(),
        name: "SPI_PS_INPUT_CNTL_22",
        space: regs::context::SPI_PS_INPUT_CNTL_22.space(),
        fields: &[
            FieldInfo {
                name: "OFFSET",
                field: regs::context::spi_ps_input_cntl_22::OFFSET.bits(),
            },
            FieldInfo {
                name: "DEFAULT_VAL",
                field: regs::context::spi_ps_input_cntl_22::DEFAULT_VAL.bits(),
            },
            FieldInfo {
                name: "FLAT_SHADE",
                field: regs::context::spi_ps_input_cntl_22::FLAT_SHADE.bits(),
            },
            FieldInfo {
                name: "DUP",
                field: regs::context::spi_ps_input_cntl_22::DUP.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::SPI_PS_INPUT_CNTL_23.address(),
        name: "SPI_PS_INPUT_CNTL_23",
        space: regs::context::SPI_PS_INPUT_CNTL_23.space(),
        fields: &[
            FieldInfo {
                name: "OFFSET",
                field: regs::context::spi_ps_input_cntl_23::OFFSET.bits(),
            },
            FieldInfo {
                name: "DEFAULT_VAL",
                field: regs::context::spi_ps_input_cntl_23::DEFAULT_VAL.bits(),
            },
            FieldInfo {
                name: "FLAT_SHADE",
                field: regs::context::spi_ps_input_cntl_23::FLAT_SHADE.bits(),
            },
            FieldInfo {
                name: "DUP",
                field: regs::context::spi_ps_input_cntl_23::DUP.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::SPI_PS_INPUT_CNTL_24.address(),
        name: "SPI_PS_INPUT_CNTL_24",
        space: regs::context::SPI_PS_INPUT_CNTL_24.space(),
        fields: &[
            FieldInfo {
                name: "OFFSET",
                field: regs::context::spi_ps_input_cntl_24::OFFSET.bits(),
            },
            FieldInfo {
                name: "DEFAULT_VAL",
                field: regs::context::spi_ps_input_cntl_24::DEFAULT_VAL.bits(),
            },
            FieldInfo {
                name: "FLAT_SHADE",
                field: regs::context::spi_ps_input_cntl_24::FLAT_SHADE.bits(),
            },
            FieldInfo {
                name: "DUP",
                field: regs::context::spi_ps_input_cntl_24::DUP.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::SPI_PS_INPUT_CNTL_25.address(),
        name: "SPI_PS_INPUT_CNTL_25",
        space: regs::context::SPI_PS_INPUT_CNTL_25.space(),
        fields: &[
            FieldInfo {
                name: "OFFSET",
                field: regs::context::spi_ps_input_cntl_25::OFFSET.bits(),
            },
            FieldInfo {
                name: "DEFAULT_VAL",
                field: regs::context::spi_ps_input_cntl_25::DEFAULT_VAL.bits(),
            },
            FieldInfo {
                name: "FLAT_SHADE",
                field: regs::context::spi_ps_input_cntl_25::FLAT_SHADE.bits(),
            },
            FieldInfo {
                name: "DUP",
                field: regs::context::spi_ps_input_cntl_25::DUP.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::SPI_PS_INPUT_CNTL_26.address(),
        name: "SPI_PS_INPUT_CNTL_26",
        space: regs::context::SPI_PS_INPUT_CNTL_26.space(),
        fields: &[
            FieldInfo {
                name: "OFFSET",
                field: regs::context::spi_ps_input_cntl_26::OFFSET.bits(),
            },
            FieldInfo {
                name: "DEFAULT_VAL",
                field: regs::context::spi_ps_input_cntl_26::DEFAULT_VAL.bits(),
            },
            FieldInfo {
                name: "FLAT_SHADE",
                field: regs::context::spi_ps_input_cntl_26::FLAT_SHADE.bits(),
            },
            FieldInfo {
                name: "DUP",
                field: regs::context::spi_ps_input_cntl_26::DUP.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::SPI_PS_INPUT_CNTL_27.address(),
        name: "SPI_PS_INPUT_CNTL_27",
        space: regs::context::SPI_PS_INPUT_CNTL_27.space(),
        fields: &[
            FieldInfo {
                name: "OFFSET",
                field: regs::context::spi_ps_input_cntl_27::OFFSET.bits(),
            },
            FieldInfo {
                name: "DEFAULT_VAL",
                field: regs::context::spi_ps_input_cntl_27::DEFAULT_VAL.bits(),
            },
            FieldInfo {
                name: "FLAT_SHADE",
                field: regs::context::spi_ps_input_cntl_27::FLAT_SHADE.bits(),
            },
            FieldInfo {
                name: "DUP",
                field: regs::context::spi_ps_input_cntl_27::DUP.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::SPI_PS_INPUT_CNTL_28.address(),
        name: "SPI_PS_INPUT_CNTL_28",
        space: regs::context::SPI_PS_INPUT_CNTL_28.space(),
        fields: &[
            FieldInfo {
                name: "OFFSET",
                field: regs::context::spi_ps_input_cntl_28::OFFSET.bits(),
            },
            FieldInfo {
                name: "DEFAULT_VAL",
                field: regs::context::spi_ps_input_cntl_28::DEFAULT_VAL.bits(),
            },
            FieldInfo {
                name: "FLAT_SHADE",
                field: regs::context::spi_ps_input_cntl_28::FLAT_SHADE.bits(),
            },
            FieldInfo {
                name: "DUP",
                field: regs::context::spi_ps_input_cntl_28::DUP.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::SPI_PS_INPUT_CNTL_29.address(),
        name: "SPI_PS_INPUT_CNTL_29",
        space: regs::context::SPI_PS_INPUT_CNTL_29.space(),
        fields: &[
            FieldInfo {
                name: "OFFSET",
                field: regs::context::spi_ps_input_cntl_29::OFFSET.bits(),
            },
            FieldInfo {
                name: "DEFAULT_VAL",
                field: regs::context::spi_ps_input_cntl_29::DEFAULT_VAL.bits(),
            },
            FieldInfo {
                name: "FLAT_SHADE",
                field: regs::context::spi_ps_input_cntl_29::FLAT_SHADE.bits(),
            },
            FieldInfo {
                name: "DUP",
                field: regs::context::spi_ps_input_cntl_29::DUP.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::SPI_PS_INPUT_CNTL_30.address(),
        name: "SPI_PS_INPUT_CNTL_30",
        space: regs::context::SPI_PS_INPUT_CNTL_30.space(),
        fields: &[
            FieldInfo {
                name: "OFFSET",
                field: regs::context::spi_ps_input_cntl_30::OFFSET.bits(),
            },
            FieldInfo {
                name: "DEFAULT_VAL",
                field: regs::context::spi_ps_input_cntl_30::DEFAULT_VAL.bits(),
            },
            FieldInfo {
                name: "FLAT_SHADE",
                field: regs::context::spi_ps_input_cntl_30::FLAT_SHADE.bits(),
            },
            FieldInfo {
                name: "DUP",
                field: regs::context::spi_ps_input_cntl_30::DUP.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::SPI_PS_INPUT_CNTL_31.address(),
        name: "SPI_PS_INPUT_CNTL_31",
        space: regs::context::SPI_PS_INPUT_CNTL_31.space(),
        fields: &[
            FieldInfo {
                name: "OFFSET",
                field: regs::context::spi_ps_input_cntl_31::OFFSET.bits(),
            },
            FieldInfo {
                name: "DEFAULT_VAL",
                field: regs::context::spi_ps_input_cntl_31::DEFAULT_VAL.bits(),
            },
            FieldInfo {
                name: "FLAT_SHADE",
                field: regs::context::spi_ps_input_cntl_31::FLAT_SHADE.bits(),
            },
            FieldInfo {
                name: "DUP",
                field: regs::context::spi_ps_input_cntl_31::DUP.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::SPI_VS_OUT_CONFIG.address(),
        name: "SPI_VS_OUT_CONFIG",
        space: regs::context::SPI_VS_OUT_CONFIG.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::SPI_PS_INPUT_ENA.address(),
        name: "SPI_PS_INPUT_ENA",
        space: regs::context::SPI_PS_INPUT_ENA.space(),
        fields: &[
            FieldInfo {
                name: "PERSP_SAMPLE_ENA",
                field: regs::context::spi_ps_input_ena::PERSP_SAMPLE_ENA.bits(),
            },
            FieldInfo {
                name: "PERSP_CENTER_ENA",
                field: regs::context::spi_ps_input_ena::PERSP_CENTER_ENA.bits(),
            },
            FieldInfo {
                name: "PERSP_CENTROID_ENA",
                field: regs::context::spi_ps_input_ena::PERSP_CENTROID_ENA.bits(),
            },
            FieldInfo {
                name: "PERSP_PULL_MODEL_ENA",
                field: regs::context::spi_ps_input_ena::PERSP_PULL_MODEL_ENA.bits(),
            },
            FieldInfo {
                name: "LINEAR_SAMPLE_ENA",
                field: regs::context::spi_ps_input_ena::LINEAR_SAMPLE_ENA.bits(),
            },
            FieldInfo {
                name: "LINEAR_CENTER_ENA",
                field: regs::context::spi_ps_input_ena::LINEAR_CENTER_ENA.bits(),
            },
            FieldInfo {
                name: "LINEAR_CENTROID_ENA",
                field: regs::context::spi_ps_input_ena::LINEAR_CENTROID_ENA.bits(),
            },
            FieldInfo {
                name: "LINE_STIPPLE_TEX_ENA",
                field: regs::context::spi_ps_input_ena::LINE_STIPPLE_TEX_ENA.bits(),
            },
            FieldInfo {
                name: "POS_X_FLOAT_ENA",
                field: regs::context::spi_ps_input_ena::POS_X_FLOAT_ENA.bits(),
            },
            FieldInfo {
                name: "POS_Y_FLOAT_ENA",
                field: regs::context::spi_ps_input_ena::POS_Y_FLOAT_ENA.bits(),
            },
            FieldInfo {
                name: "POS_Z_FLOAT_ENA",
                field: regs::context::spi_ps_input_ena::POS_Z_FLOAT_ENA.bits(),
            },
            FieldInfo {
                name: "POS_W_FLOAT_ENA",
                field: regs::context::spi_ps_input_ena::POS_W_FLOAT_ENA.bits(),
            },
            FieldInfo {
                name: "FRONT_FACE_ENA",
                field: regs::context::spi_ps_input_ena::FRONT_FACE_ENA.bits(),
            },
            FieldInfo {
                name: "ANCILLARY_ENA",
                field: regs::context::spi_ps_input_ena::ANCILLARY_ENA.bits(),
            },
            FieldInfo {
                name: "SAMPLE_COVERAGE_ENA",
                field: regs::context::spi_ps_input_ena::SAMPLE_COVERAGE_ENA.bits(),
            },
            FieldInfo {
                name: "POS_FIXED_PT_ENA",
                field: regs::context::spi_ps_input_ena::POS_FIXED_PT_ENA.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::SPI_PS_INPUT_ADDR.address(),
        name: "SPI_PS_INPUT_ADDR",
        space: regs::context::SPI_PS_INPUT_ADDR.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::SPI_INTERP_CONTROL_0.address(),
        name: "SPI_INTERP_CONTROL_0",
        space: regs::context::SPI_INTERP_CONTROL_0.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::SPI_PS_IN_CONTROL.address(),
        name: "SPI_PS_IN_CONTROL",
        space: regs::context::SPI_PS_IN_CONTROL.space(),
        fields: &[
            FieldInfo {
                name: "NUM_INTERP",
                field: regs::context::spi_ps_in_control::NUM_INTERP.bits(),
            },
            FieldInfo {
                name: "PARAM_GEN",
                field: regs::context::spi_ps_in_control::PARAM_GEN.bits(),
            },
            FieldInfo {
                name: "BC_OPTIMIZE_DISABLE",
                field: regs::context::spi_ps_in_control::BC_OPTIMIZE_DISABLE.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::SPI_BARYC_CNTL.address(),
        name: "SPI_BARYC_CNTL",
        space: regs::context::SPI_BARYC_CNTL.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::SPI_TMPRING_SIZE.address(),
        name: "SPI_TMPRING_SIZE",
        space: regs::context::SPI_TMPRING_SIZE.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::SPI_SHADER_POS_FORMAT.address(),
        name: "SPI_SHADER_POS_FORMAT",
        space: regs::context::SPI_SHADER_POS_FORMAT.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::SPI_SHADER_Z_FORMAT.address(),
        name: "SPI_SHADER_Z_FORMAT",
        space: regs::context::SPI_SHADER_Z_FORMAT.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::SPI_SHADER_COL_FORMAT.address(),
        name: "SPI_SHADER_COL_FORMAT",
        space: regs::context::SPI_SHADER_COL_FORMAT.space(),
        fields: &[
            FieldInfo {
                name: "COL0_EXPORT_FORMAT",
                field: regs::context::spi_shader_col_format::COL0_EXPORT_FORMAT.bits(),
            },
            FieldInfo {
                name: "COL1_EXPORT_FORMAT",
                field: regs::context::spi_shader_col_format::COL1_EXPORT_FORMAT.bits(),
            },
            FieldInfo {
                name: "COL2_EXPORT_FORMAT",
                field: regs::context::spi_shader_col_format::COL2_EXPORT_FORMAT.bits(),
            },
            FieldInfo {
                name: "COL3_EXPORT_FORMAT",
                field: regs::context::spi_shader_col_format::COL3_EXPORT_FORMAT.bits(),
            },
            FieldInfo {
                name: "COL4_EXPORT_FORMAT",
                field: regs::context::spi_shader_col_format::COL4_EXPORT_FORMAT.bits(),
            },
            FieldInfo {
                name: "COL5_EXPORT_FORMAT",
                field: regs::context::spi_shader_col_format::COL5_EXPORT_FORMAT.bits(),
            },
            FieldInfo {
                name: "COL6_EXPORT_FORMAT",
                field: regs::context::spi_shader_col_format::COL6_EXPORT_FORMAT.bits(),
            },
            FieldInfo {
                name: "COL7_EXPORT_FORMAT",
                field: regs::context::spi_shader_col_format::COL7_EXPORT_FORMAT.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::CB_BLEND0_CONTROL.address(),
        name: "CB_BLEND0_CONTROL",
        space: regs::context::CB_BLEND0_CONTROL.space(),
        fields: &[
            FieldInfo {
                name: "COLOR_SRCBLEND",
                field: regs::context::cb_blend0_control::COLOR_SRCBLEND.bits(),
            },
            FieldInfo {
                name: "COLOR_COMB_FCN",
                field: regs::context::cb_blend0_control::COLOR_COMB_FCN.bits(),
            },
            FieldInfo {
                name: "COLOR_DESTBLEND",
                field: regs::context::cb_blend0_control::COLOR_DESTBLEND.bits(),
            },
            FieldInfo {
                name: "ALPHA_SRCBLEND",
                field: regs::context::cb_blend0_control::ALPHA_SRCBLEND.bits(),
            },
            FieldInfo {
                name: "ALPHA_COMB_FCN",
                field: regs::context::cb_blend0_control::ALPHA_COMB_FCN.bits(),
            },
            FieldInfo {
                name: "ALPHA_DESTBLEND",
                field: regs::context::cb_blend0_control::ALPHA_DESTBLEND.bits(),
            },
            FieldInfo {
                name: "SEPARATE_ALPHA_BLEND",
                field: regs::context::cb_blend0_control::SEPARATE_ALPHA_BLEND.bits(),
            },
            FieldInfo {
                name: "ENABLE",
                field: regs::context::cb_blend0_control::ENABLE.bits(),
            },
            FieldInfo {
                name: "DISABLE_ROP3",
                field: regs::context::cb_blend0_control::DISABLE_ROP3.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::CB_BLEND1_CONTROL.address(),
        name: "CB_BLEND1_CONTROL",
        space: regs::context::CB_BLEND1_CONTROL.space(),
        fields: &[
            FieldInfo {
                name: "COLOR_SRCBLEND",
                field: regs::context::cb_blend1_control::COLOR_SRCBLEND.bits(),
            },
            FieldInfo {
                name: "COLOR_COMB_FCN",
                field: regs::context::cb_blend1_control::COLOR_COMB_FCN.bits(),
            },
            FieldInfo {
                name: "COLOR_DESTBLEND",
                field: regs::context::cb_blend1_control::COLOR_DESTBLEND.bits(),
            },
            FieldInfo {
                name: "ALPHA_SRCBLEND",
                field: regs::context::cb_blend1_control::ALPHA_SRCBLEND.bits(),
            },
            FieldInfo {
                name: "ALPHA_COMB_FCN",
                field: regs::context::cb_blend1_control::ALPHA_COMB_FCN.bits(),
            },
            FieldInfo {
                name: "ALPHA_DESTBLEND",
                field: regs::context::cb_blend1_control::ALPHA_DESTBLEND.bits(),
            },
            FieldInfo {
                name: "SEPARATE_ALPHA_BLEND",
                field: regs::context::cb_blend1_control::SEPARATE_ALPHA_BLEND.bits(),
            },
            FieldInfo {
                name: "ENABLE",
                field: regs::context::cb_blend1_control::ENABLE.bits(),
            },
            FieldInfo {
                name: "DISABLE_ROP3",
                field: regs::context::cb_blend1_control::DISABLE_ROP3.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::CB_BLEND2_CONTROL.address(),
        name: "CB_BLEND2_CONTROL",
        space: regs::context::CB_BLEND2_CONTROL.space(),
        fields: &[
            FieldInfo {
                name: "COLOR_SRCBLEND",
                field: regs::context::cb_blend2_control::COLOR_SRCBLEND.bits(),
            },
            FieldInfo {
                name: "COLOR_COMB_FCN",
                field: regs::context::cb_blend2_control::COLOR_COMB_FCN.bits(),
            },
            FieldInfo {
                name: "COLOR_DESTBLEND",
                field: regs::context::cb_blend2_control::COLOR_DESTBLEND.bits(),
            },
            FieldInfo {
                name: "ALPHA_SRCBLEND",
                field: regs::context::cb_blend2_control::ALPHA_SRCBLEND.bits(),
            },
            FieldInfo {
                name: "ALPHA_COMB_FCN",
                field: regs::context::cb_blend2_control::ALPHA_COMB_FCN.bits(),
            },
            FieldInfo {
                name: "ALPHA_DESTBLEND",
                field: regs::context::cb_blend2_control::ALPHA_DESTBLEND.bits(),
            },
            FieldInfo {
                name: "SEPARATE_ALPHA_BLEND",
                field: regs::context::cb_blend2_control::SEPARATE_ALPHA_BLEND.bits(),
            },
            FieldInfo {
                name: "ENABLE",
                field: regs::context::cb_blend2_control::ENABLE.bits(),
            },
            FieldInfo {
                name: "DISABLE_ROP3",
                field: regs::context::cb_blend2_control::DISABLE_ROP3.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::CB_BLEND3_CONTROL.address(),
        name: "CB_BLEND3_CONTROL",
        space: regs::context::CB_BLEND3_CONTROL.space(),
        fields: &[
            FieldInfo {
                name: "COLOR_SRCBLEND",
                field: regs::context::cb_blend3_control::COLOR_SRCBLEND.bits(),
            },
            FieldInfo {
                name: "COLOR_COMB_FCN",
                field: regs::context::cb_blend3_control::COLOR_COMB_FCN.bits(),
            },
            FieldInfo {
                name: "COLOR_DESTBLEND",
                field: regs::context::cb_blend3_control::COLOR_DESTBLEND.bits(),
            },
            FieldInfo {
                name: "ALPHA_SRCBLEND",
                field: regs::context::cb_blend3_control::ALPHA_SRCBLEND.bits(),
            },
            FieldInfo {
                name: "ALPHA_COMB_FCN",
                field: regs::context::cb_blend3_control::ALPHA_COMB_FCN.bits(),
            },
            FieldInfo {
                name: "ALPHA_DESTBLEND",
                field: regs::context::cb_blend3_control::ALPHA_DESTBLEND.bits(),
            },
            FieldInfo {
                name: "SEPARATE_ALPHA_BLEND",
                field: regs::context::cb_blend3_control::SEPARATE_ALPHA_BLEND.bits(),
            },
            FieldInfo {
                name: "ENABLE",
                field: regs::context::cb_blend3_control::ENABLE.bits(),
            },
            FieldInfo {
                name: "DISABLE_ROP3",
                field: regs::context::cb_blend3_control::DISABLE_ROP3.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::CB_BLEND4_CONTROL.address(),
        name: "CB_BLEND4_CONTROL",
        space: regs::context::CB_BLEND4_CONTROL.space(),
        fields: &[
            FieldInfo {
                name: "COLOR_SRCBLEND",
                field: regs::context::cb_blend4_control::COLOR_SRCBLEND.bits(),
            },
            FieldInfo {
                name: "COLOR_COMB_FCN",
                field: regs::context::cb_blend4_control::COLOR_COMB_FCN.bits(),
            },
            FieldInfo {
                name: "COLOR_DESTBLEND",
                field: regs::context::cb_blend4_control::COLOR_DESTBLEND.bits(),
            },
            FieldInfo {
                name: "ALPHA_SRCBLEND",
                field: regs::context::cb_blend4_control::ALPHA_SRCBLEND.bits(),
            },
            FieldInfo {
                name: "ALPHA_COMB_FCN",
                field: regs::context::cb_blend4_control::ALPHA_COMB_FCN.bits(),
            },
            FieldInfo {
                name: "ALPHA_DESTBLEND",
                field: regs::context::cb_blend4_control::ALPHA_DESTBLEND.bits(),
            },
            FieldInfo {
                name: "SEPARATE_ALPHA_BLEND",
                field: regs::context::cb_blend4_control::SEPARATE_ALPHA_BLEND.bits(),
            },
            FieldInfo {
                name: "ENABLE",
                field: regs::context::cb_blend4_control::ENABLE.bits(),
            },
            FieldInfo {
                name: "DISABLE_ROP3",
                field: regs::context::cb_blend4_control::DISABLE_ROP3.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::CB_BLEND5_CONTROL.address(),
        name: "CB_BLEND5_CONTROL",
        space: regs::context::CB_BLEND5_CONTROL.space(),
        fields: &[
            FieldInfo {
                name: "COLOR_SRCBLEND",
                field: regs::context::cb_blend5_control::COLOR_SRCBLEND.bits(),
            },
            FieldInfo {
                name: "COLOR_COMB_FCN",
                field: regs::context::cb_blend5_control::COLOR_COMB_FCN.bits(),
            },
            FieldInfo {
                name: "COLOR_DESTBLEND",
                field: regs::context::cb_blend5_control::COLOR_DESTBLEND.bits(),
            },
            FieldInfo {
                name: "ALPHA_SRCBLEND",
                field: regs::context::cb_blend5_control::ALPHA_SRCBLEND.bits(),
            },
            FieldInfo {
                name: "ALPHA_COMB_FCN",
                field: regs::context::cb_blend5_control::ALPHA_COMB_FCN.bits(),
            },
            FieldInfo {
                name: "ALPHA_DESTBLEND",
                field: regs::context::cb_blend5_control::ALPHA_DESTBLEND.bits(),
            },
            FieldInfo {
                name: "SEPARATE_ALPHA_BLEND",
                field: regs::context::cb_blend5_control::SEPARATE_ALPHA_BLEND.bits(),
            },
            FieldInfo {
                name: "ENABLE",
                field: regs::context::cb_blend5_control::ENABLE.bits(),
            },
            FieldInfo {
                name: "DISABLE_ROP3",
                field: regs::context::cb_blend5_control::DISABLE_ROP3.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::CB_BLEND6_CONTROL.address(),
        name: "CB_BLEND6_CONTROL",
        space: regs::context::CB_BLEND6_CONTROL.space(),
        fields: &[
            FieldInfo {
                name: "COLOR_SRCBLEND",
                field: regs::context::cb_blend6_control::COLOR_SRCBLEND.bits(),
            },
            FieldInfo {
                name: "COLOR_COMB_FCN",
                field: regs::context::cb_blend6_control::COLOR_COMB_FCN.bits(),
            },
            FieldInfo {
                name: "COLOR_DESTBLEND",
                field: regs::context::cb_blend6_control::COLOR_DESTBLEND.bits(),
            },
            FieldInfo {
                name: "ALPHA_SRCBLEND",
                field: regs::context::cb_blend6_control::ALPHA_SRCBLEND.bits(),
            },
            FieldInfo {
                name: "ALPHA_COMB_FCN",
                field: regs::context::cb_blend6_control::ALPHA_COMB_FCN.bits(),
            },
            FieldInfo {
                name: "ALPHA_DESTBLEND",
                field: regs::context::cb_blend6_control::ALPHA_DESTBLEND.bits(),
            },
            FieldInfo {
                name: "SEPARATE_ALPHA_BLEND",
                field: regs::context::cb_blend6_control::SEPARATE_ALPHA_BLEND.bits(),
            },
            FieldInfo {
                name: "ENABLE",
                field: regs::context::cb_blend6_control::ENABLE.bits(),
            },
            FieldInfo {
                name: "DISABLE_ROP3",
                field: regs::context::cb_blend6_control::DISABLE_ROP3.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::CB_BLEND7_CONTROL.address(),
        name: "CB_BLEND7_CONTROL",
        space: regs::context::CB_BLEND7_CONTROL.space(),
        fields: &[
            FieldInfo {
                name: "COLOR_SRCBLEND",
                field: regs::context::cb_blend7_control::COLOR_SRCBLEND.bits(),
            },
            FieldInfo {
                name: "COLOR_COMB_FCN",
                field: regs::context::cb_blend7_control::COLOR_COMB_FCN.bits(),
            },
            FieldInfo {
                name: "COLOR_DESTBLEND",
                field: regs::context::cb_blend7_control::COLOR_DESTBLEND.bits(),
            },
            FieldInfo {
                name: "ALPHA_SRCBLEND",
                field: regs::context::cb_blend7_control::ALPHA_SRCBLEND.bits(),
            },
            FieldInfo {
                name: "ALPHA_COMB_FCN",
                field: regs::context::cb_blend7_control::ALPHA_COMB_FCN.bits(),
            },
            FieldInfo {
                name: "ALPHA_DESTBLEND",
                field: regs::context::cb_blend7_control::ALPHA_DESTBLEND.bits(),
            },
            FieldInfo {
                name: "SEPARATE_ALPHA_BLEND",
                field: regs::context::cb_blend7_control::SEPARATE_ALPHA_BLEND.bits(),
            },
            FieldInfo {
                name: "ENABLE",
                field: regs::context::cb_blend7_control::ENABLE.bits(),
            },
            FieldInfo {
                name: "DISABLE_ROP3",
                field: regs::context::cb_blend7_control::DISABLE_ROP3.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::VGT_DMA_BASE_HI.address(),
        name: "VGT_DMA_BASE_HI",
        space: regs::context::VGT_DMA_BASE_HI.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::VGT_DMA_BASE.address(),
        name: "VGT_DMA_BASE",
        space: regs::context::VGT_DMA_BASE.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::DB_DEPTH_CONTROL.address(),
        name: "DB_DEPTH_CONTROL",
        space: regs::context::DB_DEPTH_CONTROL.space(),
        fields: &[
            FieldInfo {
                name: "STENCIL_ENABLE",
                field: regs::context::db_depth_control::STENCIL_ENABLE.bits(),
            },
            FieldInfo {
                name: "Z_ENABLE",
                field: regs::context::db_depth_control::Z_ENABLE.bits(),
            },
            FieldInfo {
                name: "Z_WRITE_ENABLE",
                field: regs::context::db_depth_control::Z_WRITE_ENABLE.bits(),
            },
            FieldInfo {
                name: "DEPTH_BOUNDS_ENABLE",
                field: regs::context::db_depth_control::DEPTH_BOUNDS_ENABLE.bits(),
            },
            FieldInfo {
                name: "ZFUNC",
                field: regs::context::db_depth_control::ZFUNC.bits(),
            },
            FieldInfo {
                name: "BACKFACE_ENABLE",
                field: regs::context::db_depth_control::BACKFACE_ENABLE.bits(),
            },
            FieldInfo {
                name: "STENCILFUNC",
                field: regs::context::db_depth_control::STENCILFUNC.bits(),
            },
            FieldInfo {
                name: "STENCILFUNC_BF",
                field: regs::context::db_depth_control::STENCILFUNC_BF.bits(),
            },
            FieldInfo {
                name: "ENABLE_COLOR_WRITES_ON_DEPTH_FAIL",
                field: regs::context::db_depth_control::ENABLE_COLOR_WRITES_ON_DEPTH_FAIL.bits(),
            },
            FieldInfo {
                name: "DISABLE_COLOR_WRITES_ON_DEPTH_PASS",
                field: regs::context::db_depth_control::DISABLE_COLOR_WRITES_ON_DEPTH_PASS.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::DB_EQAA.address(),
        name: "DB_EQAA",
        space: regs::context::DB_EQAA.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR_CONTROL.address(),
        name: "CB_COLOR_CONTROL",
        space: regs::context::CB_COLOR_CONTROL.space(),
        fields: &[
            FieldInfo {
                name: "DEGAMMA_ENABLE",
                field: regs::context::cb_color_control::DEGAMMA_ENABLE.bits(),
            },
            FieldInfo {
                name: "MODE",
                field: regs::context::cb_color_control::MODE.bits(),
            },
            FieldInfo {
                name: "ROP3",
                field: regs::context::cb_color_control::ROP3.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::DB_SHADER_CONTROL.address(),
        name: "DB_SHADER_CONTROL",
        space: regs::context::DB_SHADER_CONTROL.space(),
        fields: &[
            FieldInfo {
                name: "Z_EXPORT_ENABLE",
                field: regs::context::db_shader_control::Z_EXPORT_ENABLE.bits(),
            },
            FieldInfo {
                name: "STENCIL_TEST_VAL_EXPORT_ENABLE",
                field: regs::context::db_shader_control::STENCIL_TEST_VAL_EXPORT_ENABLE.bits(),
            },
            FieldInfo {
                name: "STENCIL_OP_VAL_EXPORT_ENABLE",
                field: regs::context::db_shader_control::STENCIL_OP_VAL_EXPORT_ENABLE.bits(),
            },
            FieldInfo {
                name: "Z_ORDER",
                field: regs::context::db_shader_control::Z_ORDER.bits(),
            },
            FieldInfo {
                name: "KILL_ENABLE",
                field: regs::context::db_shader_control::KILL_ENABLE.bits(),
            },
            FieldInfo {
                name: "COVERAGE_TO_MASK_ENABLE",
                field: regs::context::db_shader_control::COVERAGE_TO_MASK_ENABLE.bits(),
            },
            FieldInfo {
                name: "MASK_EXPORT_ENABLE",
                field: regs::context::db_shader_control::MASK_EXPORT_ENABLE.bits(),
            },
            FieldInfo {
                name: "EXEC_ON_HIER_FAIL",
                field: regs::context::db_shader_control::EXEC_ON_HIER_FAIL.bits(),
            },
            FieldInfo {
                name: "EXEC_ON_NOOP",
                field: regs::context::db_shader_control::EXEC_ON_NOOP.bits(),
            },
            FieldInfo {
                name: "ALPHA_TO_MASK_DISABLE",
                field: regs::context::db_shader_control::ALPHA_TO_MASK_DISABLE.bits(),
            },
            FieldInfo {
                name: "DEPTH_BEFORE_SHADER",
                field: regs::context::db_shader_control::DEPTH_BEFORE_SHADER.bits(),
            },
            FieldInfo {
                name: "CONSERVATIVE_Z_EXPORT",
                field: regs::context::db_shader_control::CONSERVATIVE_Z_EXPORT.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::PA_CL_CLIP_CNTL.address(),
        name: "PA_CL_CLIP_CNTL",
        space: regs::context::PA_CL_CLIP_CNTL.space(),
        fields: &[
            FieldInfo {
                name: "UCP_ENA_0",
                field: regs::context::pa_cl_clip_cntl::UCP_ENA_0.bits(),
            },
            FieldInfo {
                name: "UCP_ENA_1",
                field: regs::context::pa_cl_clip_cntl::UCP_ENA_1.bits(),
            },
            FieldInfo {
                name: "UCP_ENA_2",
                field: regs::context::pa_cl_clip_cntl::UCP_ENA_2.bits(),
            },
            FieldInfo {
                name: "UCP_ENA_3",
                field: regs::context::pa_cl_clip_cntl::UCP_ENA_3.bits(),
            },
            FieldInfo {
                name: "UCP_ENA_4",
                field: regs::context::pa_cl_clip_cntl::UCP_ENA_4.bits(),
            },
            FieldInfo {
                name: "UCP_ENA_5",
                field: regs::context::pa_cl_clip_cntl::UCP_ENA_5.bits(),
            },
            FieldInfo {
                name: "PS_UCP_Y_SCALE_NEG",
                field: regs::context::pa_cl_clip_cntl::PS_UCP_Y_SCALE_NEG.bits(),
            },
            FieldInfo {
                name: "PS_UCP_MODE",
                field: regs::context::pa_cl_clip_cntl::PS_UCP_MODE.bits(),
            },
            FieldInfo {
                name: "CLIP_DISABLE",
                field: regs::context::pa_cl_clip_cntl::CLIP_DISABLE.bits(),
            },
            FieldInfo {
                name: "UCP_CULL_ONLY_ENA",
                field: regs::context::pa_cl_clip_cntl::UCP_CULL_ONLY_ENA.bits(),
            },
            FieldInfo {
                name: "BOUNDARY_EDGE_FLAG_ENA",
                field: regs::context::pa_cl_clip_cntl::BOUNDARY_EDGE_FLAG_ENA.bits(),
            },
            FieldInfo {
                name: "DX_CLIP_SPACE_DEF",
                field: regs::context::pa_cl_clip_cntl::DX_CLIP_SPACE_DEF.bits(),
            },
            FieldInfo {
                name: "DIS_CLIP_ERR_DETECT",
                field: regs::context::pa_cl_clip_cntl::DIS_CLIP_ERR_DETECT.bits(),
            },
            FieldInfo {
                name: "VTX_KILL_OR",
                field: regs::context::pa_cl_clip_cntl::VTX_KILL_OR.bits(),
            },
            FieldInfo {
                name: "DX_RASTERIZATION_KILL",
                field: regs::context::pa_cl_clip_cntl::DX_RASTERIZATION_KILL.bits(),
            },
            FieldInfo {
                name: "DX_LINEAR_ATTR_CLIP_ENA",
                field: regs::context::pa_cl_clip_cntl::DX_LINEAR_ATTR_CLIP_ENA.bits(),
            },
            FieldInfo {
                name: "VTE_VPORT_PROVOKE_DISABLE",
                field: regs::context::pa_cl_clip_cntl::VTE_VPORT_PROVOKE_DISABLE.bits(),
            },
            FieldInfo {
                name: "ZCLIP_NEAR_DISABLE",
                field: regs::context::pa_cl_clip_cntl::ZCLIP_NEAR_DISABLE.bits(),
            },
            FieldInfo {
                name: "ZCLIP_FAR_DISABLE",
                field: regs::context::pa_cl_clip_cntl::ZCLIP_FAR_DISABLE.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::PA_SU_SC_MODE_CNTL.address(),
        name: "PA_SU_SC_MODE_CNTL",
        space: regs::context::PA_SU_SC_MODE_CNTL.space(),
        fields: &[
            FieldInfo {
                name: "CULL_FRONT",
                field: regs::context::pa_su_sc_mode_cntl::CULL_FRONT.bits(),
            },
            FieldInfo {
                name: "CULL_BACK",
                field: regs::context::pa_su_sc_mode_cntl::CULL_BACK.bits(),
            },
            FieldInfo {
                name: "FACE",
                field: regs::context::pa_su_sc_mode_cntl::FACE.bits(),
            },
            FieldInfo {
                name: "POLY_MODE",
                field: regs::context::pa_su_sc_mode_cntl::POLY_MODE.bits(),
            },
            FieldInfo {
                name: "POLYMODE_FRONT_PTYPE",
                field: regs::context::pa_su_sc_mode_cntl::POLYMODE_FRONT_PTYPE.bits(),
            },
            FieldInfo {
                name: "POLYMODE_BACK_PTYPE",
                field: regs::context::pa_su_sc_mode_cntl::POLYMODE_BACK_PTYPE.bits(),
            },
            FieldInfo {
                name: "POLY_OFFSET_FRONT_ENABLE",
                field: regs::context::pa_su_sc_mode_cntl::POLY_OFFSET_FRONT_ENABLE.bits(),
            },
            FieldInfo {
                name: "POLY_OFFSET_BACK_ENABLE",
                field: regs::context::pa_su_sc_mode_cntl::POLY_OFFSET_BACK_ENABLE.bits(),
            },
            FieldInfo {
                name: "POLY_OFFSET_PARA_ENABLE",
                field: regs::context::pa_su_sc_mode_cntl::POLY_OFFSET_PARA_ENABLE.bits(),
            },
            FieldInfo {
                name: "VTX_WINDOW_OFFSET_ENABLE",
                field: regs::context::pa_su_sc_mode_cntl::VTX_WINDOW_OFFSET_ENABLE.bits(),
            },
            FieldInfo {
                name: "PROVOKING_VTX_LAST",
                field: regs::context::pa_su_sc_mode_cntl::PROVOKING_VTX_LAST.bits(),
            },
            FieldInfo {
                name: "PERSP_CORR_DIS",
                field: regs::context::pa_su_sc_mode_cntl::PERSP_CORR_DIS.bits(),
            },
            FieldInfo {
                name: "MULTI_PRIM_IB_ENA",
                field: regs::context::pa_su_sc_mode_cntl::MULTI_PRIM_IB_ENA.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VTE_CNTL.address(),
        name: "PA_CL_VTE_CNTL",
        space: regs::context::PA_CL_VTE_CNTL.space(),
        fields: &[
            FieldInfo {
                name: "VPORT_X_SCALE_ENA",
                field: regs::context::pa_cl_vte_cntl::VPORT_X_SCALE_ENA.bits(),
            },
            FieldInfo {
                name: "VPORT_X_OFFSET_ENA",
                field: regs::context::pa_cl_vte_cntl::VPORT_X_OFFSET_ENA.bits(),
            },
            FieldInfo {
                name: "VPORT_Y_SCALE_ENA",
                field: regs::context::pa_cl_vte_cntl::VPORT_Y_SCALE_ENA.bits(),
            },
            FieldInfo {
                name: "VPORT_Y_OFFSET_ENA",
                field: regs::context::pa_cl_vte_cntl::VPORT_Y_OFFSET_ENA.bits(),
            },
            FieldInfo {
                name: "VPORT_Z_SCALE_ENA",
                field: regs::context::pa_cl_vte_cntl::VPORT_Z_SCALE_ENA.bits(),
            },
            FieldInfo {
                name: "VPORT_Z_OFFSET_ENA",
                field: regs::context::pa_cl_vte_cntl::VPORT_Z_OFFSET_ENA.bits(),
            },
            FieldInfo {
                name: "VTX_XY_FMT",
                field: regs::context::pa_cl_vte_cntl::VTX_XY_FMT.bits(),
            },
            FieldInfo {
                name: "VTX_Z_FMT",
                field: regs::context::pa_cl_vte_cntl::VTX_Z_FMT.bits(),
            },
            FieldInfo {
                name: "VTX_W0_FMT",
                field: regs::context::pa_cl_vte_cntl::VTX_W0_FMT.bits(),
            },
            FieldInfo {
                name: "PERFCOUNTER_REF",
                field: regs::context::pa_cl_vte_cntl::PERFCOUNTER_REF.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::PA_CL_VS_OUT_CNTL.address(),
        name: "PA_CL_VS_OUT_CNTL",
        space: regs::context::PA_CL_VS_OUT_CNTL.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::PA_CL_NANINF_CNTL.address(),
        name: "PA_CL_NANINF_CNTL",
        space: regs::context::PA_CL_NANINF_CNTL.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::VGT_OUTPUT_PATH_CNTL.address(),
        name: "VGT_OUTPUT_PATH_CNTL",
        space: regs::context::VGT_OUTPUT_PATH_CNTL.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::VGT_HOS_MAX_TESS_LEVEL.address(),
        name: "VGT_HOS_MAX_TESS_LEVEL",
        space: regs::context::VGT_HOS_MAX_TESS_LEVEL.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::VGT_HOS_MIN_TESS_LEVEL.address(),
        name: "VGT_HOS_MIN_TESS_LEVEL",
        space: regs::context::VGT_HOS_MIN_TESS_LEVEL.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::VGT_GS_MODE.address(),
        name: "VGT_GS_MODE",
        space: regs::context::VGT_GS_MODE.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::VGT_GS_ONCHIP_CNTL.address(),
        name: "VGT_GS_ONCHIP_CNTL",
        space: regs::context::VGT_GS_ONCHIP_CNTL.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::VGT_GS_PER_ES.address(),
        name: "VGT_GS_PER_ES",
        space: regs::context::VGT_GS_PER_ES.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::VGT_GS_PER_VS.address(),
        name: "VGT_GS_PER_VS",
        space: regs::context::VGT_GS_PER_VS.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::VGT_GS_OUT_PRIM_TYPE.address(),
        name: "VGT_GS_OUT_PRIM_TYPE",
        space: regs::context::VGT_GS_OUT_PRIM_TYPE.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::VGT_DMA_INDEX_TYPE.address(),
        name: "VGT_DMA_INDEX_TYPE",
        space: regs::context::VGT_DMA_INDEX_TYPE.space(),
        fields: &[
            FieldInfo {
                name: "INDEX_TYPE",
                field: regs::context::vgt_dma_index_type::INDEX_TYPE.bits(),
            },
            FieldInfo {
                name: "SWAP_MODE",
                field: regs::context::vgt_dma_index_type::SWAP_MODE.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::VGT_PRIMITIVEID_EN.address(),
        name: "VGT_PRIMITIVEID_EN",
        space: regs::context::VGT_PRIMITIVEID_EN.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::VGT_MULTI_PRIM_IB_RESET_EN.address(),
        name: "VGT_MULTI_PRIM_IB_RESET_EN",
        space: regs::context::VGT_MULTI_PRIM_IB_RESET_EN.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::VGT_INSTANCE_STEP_RATE_0.address(),
        name: "VGT_INSTANCE_STEP_RATE_0",
        space: regs::context::VGT_INSTANCE_STEP_RATE_0.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::VGT_INSTANCE_STEP_RATE_1.address(),
        name: "VGT_INSTANCE_STEP_RATE_1",
        space: regs::context::VGT_INSTANCE_STEP_RATE_1.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::IA_MULTI_VGT_PARAM.address(),
        name: "IA_MULTI_VGT_PARAM",
        space: regs::context::IA_MULTI_VGT_PARAM.space(),
        fields: &[
            FieldInfo {
                name: "PRIMGROUP_SIZE",
                field: regs::context::ia_multi_vgt_param::PRIMGROUP_SIZE.bits(),
            },
            FieldInfo {
                name: "PARTIAL_VS_WAVE_ON",
                field: regs::context::ia_multi_vgt_param::PARTIAL_VS_WAVE_ON.bits(),
            },
            FieldInfo {
                name: "SWITCH_ON_EOP",
                field: regs::context::ia_multi_vgt_param::SWITCH_ON_EOP.bits(),
            },
            FieldInfo {
                name: "PARTIAL_ES_WAVE_ON",
                field: regs::context::ia_multi_vgt_param::PARTIAL_ES_WAVE_ON.bits(),
            },
            FieldInfo {
                name: "SWITCH_ON_EOI",
                field: regs::context::ia_multi_vgt_param::SWITCH_ON_EOI.bits(),
            },
            FieldInfo {
                name: "WD_SWITCH_ON_EOP",
                field: regs::context::ia_multi_vgt_param::WD_SWITCH_ON_EOP.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::VGT_REUSE_OFF.address(),
        name: "VGT_REUSE_OFF",
        space: regs::context::VGT_REUSE_OFF.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::VGT_GS_MAX_VERT_OUT.address(),
        name: "VGT_GS_MAX_VERT_OUT",
        space: regs::context::VGT_GS_MAX_VERT_OUT.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::VGT_SHADER_STAGES_EN.address(),
        name: "VGT_SHADER_STAGES_EN",
        space: regs::context::VGT_SHADER_STAGES_EN.space(),
        fields: &[
            FieldInfo {
                name: "LS_EN",
                field: regs::context::vgt_shader_stages_en::LS_EN.bits(),
            },
            FieldInfo {
                name: "HS_EN",
                field: regs::context::vgt_shader_stages_en::HS_EN.bits(),
            },
            FieldInfo {
                name: "ES_EN",
                field: regs::context::vgt_shader_stages_en::ES_EN.bits(),
            },
            FieldInfo {
                name: "GS_EN",
                field: regs::context::vgt_shader_stages_en::GS_EN.bits(),
            },
            FieldInfo {
                name: "VS_EN",
                field: regs::context::vgt_shader_stages_en::VS_EN.bits(),
            },
            FieldInfo {
                name: "DYNAMIC_HS",
                field: regs::context::vgt_shader_stages_en::DYNAMIC_HS.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::VGT_LS_HS_CONFIG.address(),
        name: "VGT_LS_HS_CONFIG",
        space: regs::context::VGT_LS_HS_CONFIG.space(),
        fields: &[
            FieldInfo {
                name: "NUM_PATCHES",
                field: regs::context::vgt_ls_hs_config::NUM_PATCHES.bits(),
            },
            FieldInfo {
                name: "HS_NUM_INPUT_CP",
                field: regs::context::vgt_ls_hs_config::HS_NUM_INPUT_CP.bits(),
            },
            FieldInfo {
                name: "HS_NUM_OUTPUT_CP",
                field: regs::context::vgt_ls_hs_config::HS_NUM_OUTPUT_CP.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::VGT_GS_VERT_ITEMSIZE.address(),
        name: "VGT_GS_VERT_ITEMSIZE",
        space: regs::context::VGT_GS_VERT_ITEMSIZE.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::VGT_TF_PARAM.address(),
        name: "VGT_TF_PARAM",
        space: regs::context::VGT_TF_PARAM.space(),
        fields: &[
            FieldInfo {
                name: "TYPE",
                field: regs::context::vgt_tf_param::TYPE.bits(),
            },
            FieldInfo {
                name: "PARTITIONING",
                field: regs::context::vgt_tf_param::PARTITIONING.bits(),
            },
            FieldInfo {
                name: "TOPOLOGY",
                field: regs::context::vgt_tf_param::TOPOLOGY.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR0_BASE.address(),
        name: "CB_COLOR0_BASE",
        space: regs::context::CB_COLOR0_BASE.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR0_PITCH.address(),
        name: "CB_COLOR0_PITCH",
        space: regs::context::CB_COLOR0_PITCH.space(),
        fields: &[
            FieldInfo {
                name: "TILE_MAX",
                field: regs::context::cb_color0_pitch::TILE_MAX.bits(),
            },
            FieldInfo {
                name: "FMASK_TILE_MAX",
                field: regs::context::cb_color0_pitch::FMASK_TILE_MAX.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR0_SLICE.address(),
        name: "CB_COLOR0_SLICE",
        space: regs::context::CB_COLOR0_SLICE.space(),
        fields: &[FieldInfo {
            name: "TILE_MAX",
            field: regs::context::cb_color0_slice::TILE_MAX.bits(),
        }],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR0_VIEW.address(),
        name: "CB_COLOR0_VIEW",
        space: regs::context::CB_COLOR0_VIEW.space(),
        fields: &[
            FieldInfo {
                name: "SLICE_START",
                field: regs::context::cb_color0_view::SLICE_START.bits(),
            },
            FieldInfo {
                name: "SLICE_MAX",
                field: regs::context::cb_color0_view::SLICE_MAX.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR0_INFO.address(),
        name: "CB_COLOR0_INFO",
        space: regs::context::CB_COLOR0_INFO.space(),
        fields: &[
            FieldInfo {
                name: "ENDIAN",
                field: regs::context::cb_color0_info::ENDIAN.bits(),
            },
            FieldInfo {
                name: "FORMAT",
                field: regs::context::cb_color0_info::FORMAT.bits(),
            },
            FieldInfo {
                name: "LINEAR_GENERAL",
                field: regs::context::cb_color0_info::LINEAR_GENERAL.bits(),
            },
            FieldInfo {
                name: "NUMBER_TYPE",
                field: regs::context::cb_color0_info::NUMBER_TYPE.bits(),
            },
            FieldInfo {
                name: "COMP_SWAP",
                field: regs::context::cb_color0_info::COMP_SWAP.bits(),
            },
            FieldInfo {
                name: "FAST_CLEAR",
                field: regs::context::cb_color0_info::FAST_CLEAR.bits(),
            },
            FieldInfo {
                name: "COMPRESSION",
                field: regs::context::cb_color0_info::COMPRESSION.bits(),
            },
            FieldInfo {
                name: "BLEND_CLAMP",
                field: regs::context::cb_color0_info::BLEND_CLAMP.bits(),
            },
            FieldInfo {
                name: "BLEND_BYPASS",
                field: regs::context::cb_color0_info::BLEND_BYPASS.bits(),
            },
            FieldInfo {
                name: "SIMPLE_FLOAT",
                field: regs::context::cb_color0_info::SIMPLE_FLOAT.bits(),
            },
            FieldInfo {
                name: "ROUND_MODE",
                field: regs::context::cb_color0_info::ROUND_MODE.bits(),
            },
            FieldInfo {
                name: "CMASK_IS_LINEAR",
                field: regs::context::cb_color0_info::CMASK_IS_LINEAR.bits(),
            },
            FieldInfo {
                name: "BLEND_OPT_DONT_RD_DST",
                field: regs::context::cb_color0_info::BLEND_OPT_DONT_RD_DST.bits(),
            },
            FieldInfo {
                name: "BLEND_OPT_DISCARD_PIXEL",
                field: regs::context::cb_color0_info::BLEND_OPT_DISCARD_PIXEL.bits(),
            },
            FieldInfo {
                name: "FMASK_COMPRESSION_DISABLE",
                field: regs::context::cb_color0_info::FMASK_COMPRESSION_DISABLE.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR0_ATTRIB.address(),
        name: "CB_COLOR0_ATTRIB",
        space: regs::context::CB_COLOR0_ATTRIB.space(),
        fields: &[
            FieldInfo {
                name: "TILE_MODE_INDEX",
                field: regs::context::cb_color0_attrib::TILE_MODE_INDEX.bits(),
            },
            FieldInfo {
                name: "FMASK_TILE_MODE_INDEX",
                field: regs::context::cb_color0_attrib::FMASK_TILE_MODE_INDEX.bits(),
            },
            FieldInfo {
                name: "FMASK_BANK_HEIGHT",
                field: regs::context::cb_color0_attrib::FMASK_BANK_HEIGHT.bits(),
            },
            FieldInfo {
                name: "NUM_SAMPLES",
                field: regs::context::cb_color0_attrib::NUM_SAMPLES.bits(),
            },
            FieldInfo {
                name: "NUM_FRAGMENTS",
                field: regs::context::cb_color0_attrib::NUM_FRAGMENTS.bits(),
            },
            FieldInfo {
                name: "FORCE_DST_ALPHA_1",
                field: regs::context::cb_color0_attrib::FORCE_DST_ALPHA_1.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR0_CMASK.address(),
        name: "CB_COLOR0_CMASK",
        space: regs::context::CB_COLOR0_CMASK.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR0_CMASK_SLICE.address(),
        name: "CB_COLOR0_CMASK_SLICE",
        space: regs::context::CB_COLOR0_CMASK_SLICE.space(),
        fields: &[FieldInfo {
            name: "TILE_MAX",
            field: regs::context::cb_color0_cmask_slice::TILE_MAX.bits(),
        }],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR0_FMASK.address(),
        name: "CB_COLOR0_FMASK",
        space: regs::context::CB_COLOR0_FMASK.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR0_FMASK_SLICE.address(),
        name: "CB_COLOR0_FMASK_SLICE",
        space: regs::context::CB_COLOR0_FMASK_SLICE.space(),
        fields: &[FieldInfo {
            name: "TILE_MAX",
            field: regs::context::cb_color0_fmask_slice::TILE_MAX.bits(),
        }],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR0_CLEAR_WORD0.address(),
        name: "CB_COLOR0_CLEAR_WORD0",
        space: regs::context::CB_COLOR0_CLEAR_WORD0.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR0_CLEAR_WORD1.address(),
        name: "CB_COLOR0_CLEAR_WORD1",
        space: regs::context::CB_COLOR0_CLEAR_WORD1.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR1_BASE.address(),
        name: "CB_COLOR1_BASE",
        space: regs::context::CB_COLOR1_BASE.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR1_PITCH.address(),
        name: "CB_COLOR1_PITCH",
        space: regs::context::CB_COLOR1_PITCH.space(),
        fields: &[
            FieldInfo {
                name: "TILE_MAX",
                field: regs::context::cb_color1_pitch::TILE_MAX.bits(),
            },
            FieldInfo {
                name: "FMASK_TILE_MAX",
                field: regs::context::cb_color1_pitch::FMASK_TILE_MAX.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR1_SLICE.address(),
        name: "CB_COLOR1_SLICE",
        space: regs::context::CB_COLOR1_SLICE.space(),
        fields: &[FieldInfo {
            name: "TILE_MAX",
            field: regs::context::cb_color1_slice::TILE_MAX.bits(),
        }],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR1_VIEW.address(),
        name: "CB_COLOR1_VIEW",
        space: regs::context::CB_COLOR1_VIEW.space(),
        fields: &[
            FieldInfo {
                name: "SLICE_START",
                field: regs::context::cb_color1_view::SLICE_START.bits(),
            },
            FieldInfo {
                name: "SLICE_MAX",
                field: regs::context::cb_color1_view::SLICE_MAX.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR1_INFO.address(),
        name: "CB_COLOR1_INFO",
        space: regs::context::CB_COLOR1_INFO.space(),
        fields: &[
            FieldInfo {
                name: "ENDIAN",
                field: regs::context::cb_color1_info::ENDIAN.bits(),
            },
            FieldInfo {
                name: "FORMAT",
                field: regs::context::cb_color1_info::FORMAT.bits(),
            },
            FieldInfo {
                name: "LINEAR_GENERAL",
                field: regs::context::cb_color1_info::LINEAR_GENERAL.bits(),
            },
            FieldInfo {
                name: "NUMBER_TYPE",
                field: regs::context::cb_color1_info::NUMBER_TYPE.bits(),
            },
            FieldInfo {
                name: "COMP_SWAP",
                field: regs::context::cb_color1_info::COMP_SWAP.bits(),
            },
            FieldInfo {
                name: "FAST_CLEAR",
                field: regs::context::cb_color1_info::FAST_CLEAR.bits(),
            },
            FieldInfo {
                name: "COMPRESSION",
                field: regs::context::cb_color1_info::COMPRESSION.bits(),
            },
            FieldInfo {
                name: "BLEND_CLAMP",
                field: regs::context::cb_color1_info::BLEND_CLAMP.bits(),
            },
            FieldInfo {
                name: "BLEND_BYPASS",
                field: regs::context::cb_color1_info::BLEND_BYPASS.bits(),
            },
            FieldInfo {
                name: "SIMPLE_FLOAT",
                field: regs::context::cb_color1_info::SIMPLE_FLOAT.bits(),
            },
            FieldInfo {
                name: "ROUND_MODE",
                field: regs::context::cb_color1_info::ROUND_MODE.bits(),
            },
            FieldInfo {
                name: "CMASK_IS_LINEAR",
                field: regs::context::cb_color1_info::CMASK_IS_LINEAR.bits(),
            },
            FieldInfo {
                name: "BLEND_OPT_DONT_RD_DST",
                field: regs::context::cb_color1_info::BLEND_OPT_DONT_RD_DST.bits(),
            },
            FieldInfo {
                name: "BLEND_OPT_DISCARD_PIXEL",
                field: regs::context::cb_color1_info::BLEND_OPT_DISCARD_PIXEL.bits(),
            },
            FieldInfo {
                name: "FMASK_COMPRESSION_DISABLE",
                field: regs::context::cb_color1_info::FMASK_COMPRESSION_DISABLE.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR1_ATTRIB.address(),
        name: "CB_COLOR1_ATTRIB",
        space: regs::context::CB_COLOR1_ATTRIB.space(),
        fields: &[
            FieldInfo {
                name: "TILE_MODE_INDEX",
                field: regs::context::cb_color1_attrib::TILE_MODE_INDEX.bits(),
            },
            FieldInfo {
                name: "FMASK_TILE_MODE_INDEX",
                field: regs::context::cb_color1_attrib::FMASK_TILE_MODE_INDEX.bits(),
            },
            FieldInfo {
                name: "FMASK_BANK_HEIGHT",
                field: regs::context::cb_color1_attrib::FMASK_BANK_HEIGHT.bits(),
            },
            FieldInfo {
                name: "NUM_SAMPLES",
                field: regs::context::cb_color1_attrib::NUM_SAMPLES.bits(),
            },
            FieldInfo {
                name: "NUM_FRAGMENTS",
                field: regs::context::cb_color1_attrib::NUM_FRAGMENTS.bits(),
            },
            FieldInfo {
                name: "FORCE_DST_ALPHA_1",
                field: regs::context::cb_color1_attrib::FORCE_DST_ALPHA_1.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR1_CMASK.address(),
        name: "CB_COLOR1_CMASK",
        space: regs::context::CB_COLOR1_CMASK.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR1_CMASK_SLICE.address(),
        name: "CB_COLOR1_CMASK_SLICE",
        space: regs::context::CB_COLOR1_CMASK_SLICE.space(),
        fields: &[FieldInfo {
            name: "TILE_MAX",
            field: regs::context::cb_color1_cmask_slice::TILE_MAX.bits(),
        }],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR1_FMASK.address(),
        name: "CB_COLOR1_FMASK",
        space: regs::context::CB_COLOR1_FMASK.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR1_FMASK_SLICE.address(),
        name: "CB_COLOR1_FMASK_SLICE",
        space: regs::context::CB_COLOR1_FMASK_SLICE.space(),
        fields: &[FieldInfo {
            name: "TILE_MAX",
            field: regs::context::cb_color1_fmask_slice::TILE_MAX.bits(),
        }],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR1_CLEAR_WORD0.address(),
        name: "CB_COLOR1_CLEAR_WORD0",
        space: regs::context::CB_COLOR1_CLEAR_WORD0.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR1_CLEAR_WORD1.address(),
        name: "CB_COLOR1_CLEAR_WORD1",
        space: regs::context::CB_COLOR1_CLEAR_WORD1.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR2_BASE.address(),
        name: "CB_COLOR2_BASE",
        space: regs::context::CB_COLOR2_BASE.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR2_PITCH.address(),
        name: "CB_COLOR2_PITCH",
        space: regs::context::CB_COLOR2_PITCH.space(),
        fields: &[
            FieldInfo {
                name: "TILE_MAX",
                field: regs::context::cb_color2_pitch::TILE_MAX.bits(),
            },
            FieldInfo {
                name: "FMASK_TILE_MAX",
                field: regs::context::cb_color2_pitch::FMASK_TILE_MAX.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR2_SLICE.address(),
        name: "CB_COLOR2_SLICE",
        space: regs::context::CB_COLOR2_SLICE.space(),
        fields: &[FieldInfo {
            name: "TILE_MAX",
            field: regs::context::cb_color2_slice::TILE_MAX.bits(),
        }],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR2_VIEW.address(),
        name: "CB_COLOR2_VIEW",
        space: regs::context::CB_COLOR2_VIEW.space(),
        fields: &[
            FieldInfo {
                name: "SLICE_START",
                field: regs::context::cb_color2_view::SLICE_START.bits(),
            },
            FieldInfo {
                name: "SLICE_MAX",
                field: regs::context::cb_color2_view::SLICE_MAX.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR2_INFO.address(),
        name: "CB_COLOR2_INFO",
        space: regs::context::CB_COLOR2_INFO.space(),
        fields: &[
            FieldInfo {
                name: "ENDIAN",
                field: regs::context::cb_color2_info::ENDIAN.bits(),
            },
            FieldInfo {
                name: "FORMAT",
                field: regs::context::cb_color2_info::FORMAT.bits(),
            },
            FieldInfo {
                name: "LINEAR_GENERAL",
                field: regs::context::cb_color2_info::LINEAR_GENERAL.bits(),
            },
            FieldInfo {
                name: "NUMBER_TYPE",
                field: regs::context::cb_color2_info::NUMBER_TYPE.bits(),
            },
            FieldInfo {
                name: "COMP_SWAP",
                field: regs::context::cb_color2_info::COMP_SWAP.bits(),
            },
            FieldInfo {
                name: "FAST_CLEAR",
                field: regs::context::cb_color2_info::FAST_CLEAR.bits(),
            },
            FieldInfo {
                name: "COMPRESSION",
                field: regs::context::cb_color2_info::COMPRESSION.bits(),
            },
            FieldInfo {
                name: "BLEND_CLAMP",
                field: regs::context::cb_color2_info::BLEND_CLAMP.bits(),
            },
            FieldInfo {
                name: "BLEND_BYPASS",
                field: regs::context::cb_color2_info::BLEND_BYPASS.bits(),
            },
            FieldInfo {
                name: "SIMPLE_FLOAT",
                field: regs::context::cb_color2_info::SIMPLE_FLOAT.bits(),
            },
            FieldInfo {
                name: "ROUND_MODE",
                field: regs::context::cb_color2_info::ROUND_MODE.bits(),
            },
            FieldInfo {
                name: "CMASK_IS_LINEAR",
                field: regs::context::cb_color2_info::CMASK_IS_LINEAR.bits(),
            },
            FieldInfo {
                name: "BLEND_OPT_DONT_RD_DST",
                field: regs::context::cb_color2_info::BLEND_OPT_DONT_RD_DST.bits(),
            },
            FieldInfo {
                name: "BLEND_OPT_DISCARD_PIXEL",
                field: regs::context::cb_color2_info::BLEND_OPT_DISCARD_PIXEL.bits(),
            },
            FieldInfo {
                name: "FMASK_COMPRESSION_DISABLE",
                field: regs::context::cb_color2_info::FMASK_COMPRESSION_DISABLE.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR2_ATTRIB.address(),
        name: "CB_COLOR2_ATTRIB",
        space: regs::context::CB_COLOR2_ATTRIB.space(),
        fields: &[
            FieldInfo {
                name: "TILE_MODE_INDEX",
                field: regs::context::cb_color2_attrib::TILE_MODE_INDEX.bits(),
            },
            FieldInfo {
                name: "FMASK_TILE_MODE_INDEX",
                field: regs::context::cb_color2_attrib::FMASK_TILE_MODE_INDEX.bits(),
            },
            FieldInfo {
                name: "FMASK_BANK_HEIGHT",
                field: regs::context::cb_color2_attrib::FMASK_BANK_HEIGHT.bits(),
            },
            FieldInfo {
                name: "NUM_SAMPLES",
                field: regs::context::cb_color2_attrib::NUM_SAMPLES.bits(),
            },
            FieldInfo {
                name: "NUM_FRAGMENTS",
                field: regs::context::cb_color2_attrib::NUM_FRAGMENTS.bits(),
            },
            FieldInfo {
                name: "FORCE_DST_ALPHA_1",
                field: regs::context::cb_color2_attrib::FORCE_DST_ALPHA_1.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR2_CMASK.address(),
        name: "CB_COLOR2_CMASK",
        space: regs::context::CB_COLOR2_CMASK.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR2_CMASK_SLICE.address(),
        name: "CB_COLOR2_CMASK_SLICE",
        space: regs::context::CB_COLOR2_CMASK_SLICE.space(),
        fields: &[FieldInfo {
            name: "TILE_MAX",
            field: regs::context::cb_color2_cmask_slice::TILE_MAX.bits(),
        }],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR2_FMASK.address(),
        name: "CB_COLOR2_FMASK",
        space: regs::context::CB_COLOR2_FMASK.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR2_FMASK_SLICE.address(),
        name: "CB_COLOR2_FMASK_SLICE",
        space: regs::context::CB_COLOR2_FMASK_SLICE.space(),
        fields: &[FieldInfo {
            name: "TILE_MAX",
            field: regs::context::cb_color2_fmask_slice::TILE_MAX.bits(),
        }],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR2_CLEAR_WORD0.address(),
        name: "CB_COLOR2_CLEAR_WORD0",
        space: regs::context::CB_COLOR2_CLEAR_WORD0.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR2_CLEAR_WORD1.address(),
        name: "CB_COLOR2_CLEAR_WORD1",
        space: regs::context::CB_COLOR2_CLEAR_WORD1.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR3_BASE.address(),
        name: "CB_COLOR3_BASE",
        space: regs::context::CB_COLOR3_BASE.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR3_PITCH.address(),
        name: "CB_COLOR3_PITCH",
        space: regs::context::CB_COLOR3_PITCH.space(),
        fields: &[
            FieldInfo {
                name: "TILE_MAX",
                field: regs::context::cb_color3_pitch::TILE_MAX.bits(),
            },
            FieldInfo {
                name: "FMASK_TILE_MAX",
                field: regs::context::cb_color3_pitch::FMASK_TILE_MAX.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR3_SLICE.address(),
        name: "CB_COLOR3_SLICE",
        space: regs::context::CB_COLOR3_SLICE.space(),
        fields: &[FieldInfo {
            name: "TILE_MAX",
            field: regs::context::cb_color3_slice::TILE_MAX.bits(),
        }],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR3_VIEW.address(),
        name: "CB_COLOR3_VIEW",
        space: regs::context::CB_COLOR3_VIEW.space(),
        fields: &[
            FieldInfo {
                name: "SLICE_START",
                field: regs::context::cb_color3_view::SLICE_START.bits(),
            },
            FieldInfo {
                name: "SLICE_MAX",
                field: regs::context::cb_color3_view::SLICE_MAX.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR3_INFO.address(),
        name: "CB_COLOR3_INFO",
        space: regs::context::CB_COLOR3_INFO.space(),
        fields: &[
            FieldInfo {
                name: "ENDIAN",
                field: regs::context::cb_color3_info::ENDIAN.bits(),
            },
            FieldInfo {
                name: "FORMAT",
                field: regs::context::cb_color3_info::FORMAT.bits(),
            },
            FieldInfo {
                name: "LINEAR_GENERAL",
                field: regs::context::cb_color3_info::LINEAR_GENERAL.bits(),
            },
            FieldInfo {
                name: "NUMBER_TYPE",
                field: regs::context::cb_color3_info::NUMBER_TYPE.bits(),
            },
            FieldInfo {
                name: "COMP_SWAP",
                field: regs::context::cb_color3_info::COMP_SWAP.bits(),
            },
            FieldInfo {
                name: "FAST_CLEAR",
                field: regs::context::cb_color3_info::FAST_CLEAR.bits(),
            },
            FieldInfo {
                name: "COMPRESSION",
                field: regs::context::cb_color3_info::COMPRESSION.bits(),
            },
            FieldInfo {
                name: "BLEND_CLAMP",
                field: regs::context::cb_color3_info::BLEND_CLAMP.bits(),
            },
            FieldInfo {
                name: "BLEND_BYPASS",
                field: regs::context::cb_color3_info::BLEND_BYPASS.bits(),
            },
            FieldInfo {
                name: "SIMPLE_FLOAT",
                field: regs::context::cb_color3_info::SIMPLE_FLOAT.bits(),
            },
            FieldInfo {
                name: "ROUND_MODE",
                field: regs::context::cb_color3_info::ROUND_MODE.bits(),
            },
            FieldInfo {
                name: "CMASK_IS_LINEAR",
                field: regs::context::cb_color3_info::CMASK_IS_LINEAR.bits(),
            },
            FieldInfo {
                name: "BLEND_OPT_DONT_RD_DST",
                field: regs::context::cb_color3_info::BLEND_OPT_DONT_RD_DST.bits(),
            },
            FieldInfo {
                name: "BLEND_OPT_DISCARD_PIXEL",
                field: regs::context::cb_color3_info::BLEND_OPT_DISCARD_PIXEL.bits(),
            },
            FieldInfo {
                name: "FMASK_COMPRESSION_DISABLE",
                field: regs::context::cb_color3_info::FMASK_COMPRESSION_DISABLE.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR3_ATTRIB.address(),
        name: "CB_COLOR3_ATTRIB",
        space: regs::context::CB_COLOR3_ATTRIB.space(),
        fields: &[
            FieldInfo {
                name: "TILE_MODE_INDEX",
                field: regs::context::cb_color3_attrib::TILE_MODE_INDEX.bits(),
            },
            FieldInfo {
                name: "FMASK_TILE_MODE_INDEX",
                field: regs::context::cb_color3_attrib::FMASK_TILE_MODE_INDEX.bits(),
            },
            FieldInfo {
                name: "FMASK_BANK_HEIGHT",
                field: regs::context::cb_color3_attrib::FMASK_BANK_HEIGHT.bits(),
            },
            FieldInfo {
                name: "NUM_SAMPLES",
                field: regs::context::cb_color3_attrib::NUM_SAMPLES.bits(),
            },
            FieldInfo {
                name: "NUM_FRAGMENTS",
                field: regs::context::cb_color3_attrib::NUM_FRAGMENTS.bits(),
            },
            FieldInfo {
                name: "FORCE_DST_ALPHA_1",
                field: regs::context::cb_color3_attrib::FORCE_DST_ALPHA_1.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR3_CMASK.address(),
        name: "CB_COLOR3_CMASK",
        space: regs::context::CB_COLOR3_CMASK.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR3_CMASK_SLICE.address(),
        name: "CB_COLOR3_CMASK_SLICE",
        space: regs::context::CB_COLOR3_CMASK_SLICE.space(),
        fields: &[FieldInfo {
            name: "TILE_MAX",
            field: regs::context::cb_color3_cmask_slice::TILE_MAX.bits(),
        }],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR3_FMASK.address(),
        name: "CB_COLOR3_FMASK",
        space: regs::context::CB_COLOR3_FMASK.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR3_FMASK_SLICE.address(),
        name: "CB_COLOR3_FMASK_SLICE",
        space: regs::context::CB_COLOR3_FMASK_SLICE.space(),
        fields: &[FieldInfo {
            name: "TILE_MAX",
            field: regs::context::cb_color3_fmask_slice::TILE_MAX.bits(),
        }],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR3_CLEAR_WORD0.address(),
        name: "CB_COLOR3_CLEAR_WORD0",
        space: regs::context::CB_COLOR3_CLEAR_WORD0.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR3_CLEAR_WORD1.address(),
        name: "CB_COLOR3_CLEAR_WORD1",
        space: regs::context::CB_COLOR3_CLEAR_WORD1.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR4_BASE.address(),
        name: "CB_COLOR4_BASE",
        space: regs::context::CB_COLOR4_BASE.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR4_PITCH.address(),
        name: "CB_COLOR4_PITCH",
        space: regs::context::CB_COLOR4_PITCH.space(),
        fields: &[
            FieldInfo {
                name: "TILE_MAX",
                field: regs::context::cb_color4_pitch::TILE_MAX.bits(),
            },
            FieldInfo {
                name: "FMASK_TILE_MAX",
                field: regs::context::cb_color4_pitch::FMASK_TILE_MAX.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR4_SLICE.address(),
        name: "CB_COLOR4_SLICE",
        space: regs::context::CB_COLOR4_SLICE.space(),
        fields: &[FieldInfo {
            name: "TILE_MAX",
            field: regs::context::cb_color4_slice::TILE_MAX.bits(),
        }],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR4_VIEW.address(),
        name: "CB_COLOR4_VIEW",
        space: regs::context::CB_COLOR4_VIEW.space(),
        fields: &[
            FieldInfo {
                name: "SLICE_START",
                field: regs::context::cb_color4_view::SLICE_START.bits(),
            },
            FieldInfo {
                name: "SLICE_MAX",
                field: regs::context::cb_color4_view::SLICE_MAX.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR4_INFO.address(),
        name: "CB_COLOR4_INFO",
        space: regs::context::CB_COLOR4_INFO.space(),
        fields: &[
            FieldInfo {
                name: "ENDIAN",
                field: regs::context::cb_color4_info::ENDIAN.bits(),
            },
            FieldInfo {
                name: "FORMAT",
                field: regs::context::cb_color4_info::FORMAT.bits(),
            },
            FieldInfo {
                name: "LINEAR_GENERAL",
                field: regs::context::cb_color4_info::LINEAR_GENERAL.bits(),
            },
            FieldInfo {
                name: "NUMBER_TYPE",
                field: regs::context::cb_color4_info::NUMBER_TYPE.bits(),
            },
            FieldInfo {
                name: "COMP_SWAP",
                field: regs::context::cb_color4_info::COMP_SWAP.bits(),
            },
            FieldInfo {
                name: "FAST_CLEAR",
                field: regs::context::cb_color4_info::FAST_CLEAR.bits(),
            },
            FieldInfo {
                name: "COMPRESSION",
                field: regs::context::cb_color4_info::COMPRESSION.bits(),
            },
            FieldInfo {
                name: "BLEND_CLAMP",
                field: regs::context::cb_color4_info::BLEND_CLAMP.bits(),
            },
            FieldInfo {
                name: "BLEND_BYPASS",
                field: regs::context::cb_color4_info::BLEND_BYPASS.bits(),
            },
            FieldInfo {
                name: "SIMPLE_FLOAT",
                field: regs::context::cb_color4_info::SIMPLE_FLOAT.bits(),
            },
            FieldInfo {
                name: "ROUND_MODE",
                field: regs::context::cb_color4_info::ROUND_MODE.bits(),
            },
            FieldInfo {
                name: "CMASK_IS_LINEAR",
                field: regs::context::cb_color4_info::CMASK_IS_LINEAR.bits(),
            },
            FieldInfo {
                name: "BLEND_OPT_DONT_RD_DST",
                field: regs::context::cb_color4_info::BLEND_OPT_DONT_RD_DST.bits(),
            },
            FieldInfo {
                name: "BLEND_OPT_DISCARD_PIXEL",
                field: regs::context::cb_color4_info::BLEND_OPT_DISCARD_PIXEL.bits(),
            },
            FieldInfo {
                name: "FMASK_COMPRESSION_DISABLE",
                field: regs::context::cb_color4_info::FMASK_COMPRESSION_DISABLE.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR4_ATTRIB.address(),
        name: "CB_COLOR4_ATTRIB",
        space: regs::context::CB_COLOR4_ATTRIB.space(),
        fields: &[
            FieldInfo {
                name: "TILE_MODE_INDEX",
                field: regs::context::cb_color4_attrib::TILE_MODE_INDEX.bits(),
            },
            FieldInfo {
                name: "FMASK_TILE_MODE_INDEX",
                field: regs::context::cb_color4_attrib::FMASK_TILE_MODE_INDEX.bits(),
            },
            FieldInfo {
                name: "FMASK_BANK_HEIGHT",
                field: regs::context::cb_color4_attrib::FMASK_BANK_HEIGHT.bits(),
            },
            FieldInfo {
                name: "NUM_SAMPLES",
                field: regs::context::cb_color4_attrib::NUM_SAMPLES.bits(),
            },
            FieldInfo {
                name: "NUM_FRAGMENTS",
                field: regs::context::cb_color4_attrib::NUM_FRAGMENTS.bits(),
            },
            FieldInfo {
                name: "FORCE_DST_ALPHA_1",
                field: regs::context::cb_color4_attrib::FORCE_DST_ALPHA_1.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR4_CMASK.address(),
        name: "CB_COLOR4_CMASK",
        space: regs::context::CB_COLOR4_CMASK.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR4_CMASK_SLICE.address(),
        name: "CB_COLOR4_CMASK_SLICE",
        space: regs::context::CB_COLOR4_CMASK_SLICE.space(),
        fields: &[FieldInfo {
            name: "TILE_MAX",
            field: regs::context::cb_color4_cmask_slice::TILE_MAX.bits(),
        }],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR4_FMASK.address(),
        name: "CB_COLOR4_FMASK",
        space: regs::context::CB_COLOR4_FMASK.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR4_FMASK_SLICE.address(),
        name: "CB_COLOR4_FMASK_SLICE",
        space: regs::context::CB_COLOR4_FMASK_SLICE.space(),
        fields: &[FieldInfo {
            name: "TILE_MAX",
            field: regs::context::cb_color4_fmask_slice::TILE_MAX.bits(),
        }],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR4_CLEAR_WORD0.address(),
        name: "CB_COLOR4_CLEAR_WORD0",
        space: regs::context::CB_COLOR4_CLEAR_WORD0.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR4_CLEAR_WORD1.address(),
        name: "CB_COLOR4_CLEAR_WORD1",
        space: regs::context::CB_COLOR4_CLEAR_WORD1.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR5_BASE.address(),
        name: "CB_COLOR5_BASE",
        space: regs::context::CB_COLOR5_BASE.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR5_PITCH.address(),
        name: "CB_COLOR5_PITCH",
        space: regs::context::CB_COLOR5_PITCH.space(),
        fields: &[
            FieldInfo {
                name: "TILE_MAX",
                field: regs::context::cb_color5_pitch::TILE_MAX.bits(),
            },
            FieldInfo {
                name: "FMASK_TILE_MAX",
                field: regs::context::cb_color5_pitch::FMASK_TILE_MAX.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR5_SLICE.address(),
        name: "CB_COLOR5_SLICE",
        space: regs::context::CB_COLOR5_SLICE.space(),
        fields: &[FieldInfo {
            name: "TILE_MAX",
            field: regs::context::cb_color5_slice::TILE_MAX.bits(),
        }],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR5_VIEW.address(),
        name: "CB_COLOR5_VIEW",
        space: regs::context::CB_COLOR5_VIEW.space(),
        fields: &[
            FieldInfo {
                name: "SLICE_START",
                field: regs::context::cb_color5_view::SLICE_START.bits(),
            },
            FieldInfo {
                name: "SLICE_MAX",
                field: regs::context::cb_color5_view::SLICE_MAX.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR5_INFO.address(),
        name: "CB_COLOR5_INFO",
        space: regs::context::CB_COLOR5_INFO.space(),
        fields: &[
            FieldInfo {
                name: "ENDIAN",
                field: regs::context::cb_color5_info::ENDIAN.bits(),
            },
            FieldInfo {
                name: "FORMAT",
                field: regs::context::cb_color5_info::FORMAT.bits(),
            },
            FieldInfo {
                name: "LINEAR_GENERAL",
                field: regs::context::cb_color5_info::LINEAR_GENERAL.bits(),
            },
            FieldInfo {
                name: "NUMBER_TYPE",
                field: regs::context::cb_color5_info::NUMBER_TYPE.bits(),
            },
            FieldInfo {
                name: "COMP_SWAP",
                field: regs::context::cb_color5_info::COMP_SWAP.bits(),
            },
            FieldInfo {
                name: "FAST_CLEAR",
                field: regs::context::cb_color5_info::FAST_CLEAR.bits(),
            },
            FieldInfo {
                name: "COMPRESSION",
                field: regs::context::cb_color5_info::COMPRESSION.bits(),
            },
            FieldInfo {
                name: "BLEND_CLAMP",
                field: regs::context::cb_color5_info::BLEND_CLAMP.bits(),
            },
            FieldInfo {
                name: "BLEND_BYPASS",
                field: regs::context::cb_color5_info::BLEND_BYPASS.bits(),
            },
            FieldInfo {
                name: "SIMPLE_FLOAT",
                field: regs::context::cb_color5_info::SIMPLE_FLOAT.bits(),
            },
            FieldInfo {
                name: "ROUND_MODE",
                field: regs::context::cb_color5_info::ROUND_MODE.bits(),
            },
            FieldInfo {
                name: "CMASK_IS_LINEAR",
                field: regs::context::cb_color5_info::CMASK_IS_LINEAR.bits(),
            },
            FieldInfo {
                name: "BLEND_OPT_DONT_RD_DST",
                field: regs::context::cb_color5_info::BLEND_OPT_DONT_RD_DST.bits(),
            },
            FieldInfo {
                name: "BLEND_OPT_DISCARD_PIXEL",
                field: regs::context::cb_color5_info::BLEND_OPT_DISCARD_PIXEL.bits(),
            },
            FieldInfo {
                name: "FMASK_COMPRESSION_DISABLE",
                field: regs::context::cb_color5_info::FMASK_COMPRESSION_DISABLE.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR5_ATTRIB.address(),
        name: "CB_COLOR5_ATTRIB",
        space: regs::context::CB_COLOR5_ATTRIB.space(),
        fields: &[
            FieldInfo {
                name: "TILE_MODE_INDEX",
                field: regs::context::cb_color5_attrib::TILE_MODE_INDEX.bits(),
            },
            FieldInfo {
                name: "FMASK_TILE_MODE_INDEX",
                field: regs::context::cb_color5_attrib::FMASK_TILE_MODE_INDEX.bits(),
            },
            FieldInfo {
                name: "FMASK_BANK_HEIGHT",
                field: regs::context::cb_color5_attrib::FMASK_BANK_HEIGHT.bits(),
            },
            FieldInfo {
                name: "NUM_SAMPLES",
                field: regs::context::cb_color5_attrib::NUM_SAMPLES.bits(),
            },
            FieldInfo {
                name: "NUM_FRAGMENTS",
                field: regs::context::cb_color5_attrib::NUM_FRAGMENTS.bits(),
            },
            FieldInfo {
                name: "FORCE_DST_ALPHA_1",
                field: regs::context::cb_color5_attrib::FORCE_DST_ALPHA_1.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR5_CMASK.address(),
        name: "CB_COLOR5_CMASK",
        space: regs::context::CB_COLOR5_CMASK.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR5_CMASK_SLICE.address(),
        name: "CB_COLOR5_CMASK_SLICE",
        space: regs::context::CB_COLOR5_CMASK_SLICE.space(),
        fields: &[FieldInfo {
            name: "TILE_MAX",
            field: regs::context::cb_color5_cmask_slice::TILE_MAX.bits(),
        }],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR5_FMASK.address(),
        name: "CB_COLOR5_FMASK",
        space: regs::context::CB_COLOR5_FMASK.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR5_FMASK_SLICE.address(),
        name: "CB_COLOR5_FMASK_SLICE",
        space: regs::context::CB_COLOR5_FMASK_SLICE.space(),
        fields: &[FieldInfo {
            name: "TILE_MAX",
            field: regs::context::cb_color5_fmask_slice::TILE_MAX.bits(),
        }],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR5_CLEAR_WORD0.address(),
        name: "CB_COLOR5_CLEAR_WORD0",
        space: regs::context::CB_COLOR5_CLEAR_WORD0.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR5_CLEAR_WORD1.address(),
        name: "CB_COLOR5_CLEAR_WORD1",
        space: regs::context::CB_COLOR5_CLEAR_WORD1.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR6_BASE.address(),
        name: "CB_COLOR6_BASE",
        space: regs::context::CB_COLOR6_BASE.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR6_PITCH.address(),
        name: "CB_COLOR6_PITCH",
        space: regs::context::CB_COLOR6_PITCH.space(),
        fields: &[
            FieldInfo {
                name: "TILE_MAX",
                field: regs::context::cb_color6_pitch::TILE_MAX.bits(),
            },
            FieldInfo {
                name: "FMASK_TILE_MAX",
                field: regs::context::cb_color6_pitch::FMASK_TILE_MAX.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR6_SLICE.address(),
        name: "CB_COLOR6_SLICE",
        space: regs::context::CB_COLOR6_SLICE.space(),
        fields: &[FieldInfo {
            name: "TILE_MAX",
            field: regs::context::cb_color6_slice::TILE_MAX.bits(),
        }],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR6_VIEW.address(),
        name: "CB_COLOR6_VIEW",
        space: regs::context::CB_COLOR6_VIEW.space(),
        fields: &[
            FieldInfo {
                name: "SLICE_START",
                field: regs::context::cb_color6_view::SLICE_START.bits(),
            },
            FieldInfo {
                name: "SLICE_MAX",
                field: regs::context::cb_color6_view::SLICE_MAX.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR6_INFO.address(),
        name: "CB_COLOR6_INFO",
        space: regs::context::CB_COLOR6_INFO.space(),
        fields: &[
            FieldInfo {
                name: "ENDIAN",
                field: regs::context::cb_color6_info::ENDIAN.bits(),
            },
            FieldInfo {
                name: "FORMAT",
                field: regs::context::cb_color6_info::FORMAT.bits(),
            },
            FieldInfo {
                name: "LINEAR_GENERAL",
                field: regs::context::cb_color6_info::LINEAR_GENERAL.bits(),
            },
            FieldInfo {
                name: "NUMBER_TYPE",
                field: regs::context::cb_color6_info::NUMBER_TYPE.bits(),
            },
            FieldInfo {
                name: "COMP_SWAP",
                field: regs::context::cb_color6_info::COMP_SWAP.bits(),
            },
            FieldInfo {
                name: "FAST_CLEAR",
                field: regs::context::cb_color6_info::FAST_CLEAR.bits(),
            },
            FieldInfo {
                name: "COMPRESSION",
                field: regs::context::cb_color6_info::COMPRESSION.bits(),
            },
            FieldInfo {
                name: "BLEND_CLAMP",
                field: regs::context::cb_color6_info::BLEND_CLAMP.bits(),
            },
            FieldInfo {
                name: "BLEND_BYPASS",
                field: regs::context::cb_color6_info::BLEND_BYPASS.bits(),
            },
            FieldInfo {
                name: "SIMPLE_FLOAT",
                field: regs::context::cb_color6_info::SIMPLE_FLOAT.bits(),
            },
            FieldInfo {
                name: "ROUND_MODE",
                field: regs::context::cb_color6_info::ROUND_MODE.bits(),
            },
            FieldInfo {
                name: "CMASK_IS_LINEAR",
                field: regs::context::cb_color6_info::CMASK_IS_LINEAR.bits(),
            },
            FieldInfo {
                name: "BLEND_OPT_DONT_RD_DST",
                field: regs::context::cb_color6_info::BLEND_OPT_DONT_RD_DST.bits(),
            },
            FieldInfo {
                name: "BLEND_OPT_DISCARD_PIXEL",
                field: regs::context::cb_color6_info::BLEND_OPT_DISCARD_PIXEL.bits(),
            },
            FieldInfo {
                name: "FMASK_COMPRESSION_DISABLE",
                field: regs::context::cb_color6_info::FMASK_COMPRESSION_DISABLE.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR6_ATTRIB.address(),
        name: "CB_COLOR6_ATTRIB",
        space: regs::context::CB_COLOR6_ATTRIB.space(),
        fields: &[
            FieldInfo {
                name: "TILE_MODE_INDEX",
                field: regs::context::cb_color6_attrib::TILE_MODE_INDEX.bits(),
            },
            FieldInfo {
                name: "FMASK_TILE_MODE_INDEX",
                field: regs::context::cb_color6_attrib::FMASK_TILE_MODE_INDEX.bits(),
            },
            FieldInfo {
                name: "FMASK_BANK_HEIGHT",
                field: regs::context::cb_color6_attrib::FMASK_BANK_HEIGHT.bits(),
            },
            FieldInfo {
                name: "NUM_SAMPLES",
                field: regs::context::cb_color6_attrib::NUM_SAMPLES.bits(),
            },
            FieldInfo {
                name: "NUM_FRAGMENTS",
                field: regs::context::cb_color6_attrib::NUM_FRAGMENTS.bits(),
            },
            FieldInfo {
                name: "FORCE_DST_ALPHA_1",
                field: regs::context::cb_color6_attrib::FORCE_DST_ALPHA_1.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR6_CMASK.address(),
        name: "CB_COLOR6_CMASK",
        space: regs::context::CB_COLOR6_CMASK.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR6_CMASK_SLICE.address(),
        name: "CB_COLOR6_CMASK_SLICE",
        space: regs::context::CB_COLOR6_CMASK_SLICE.space(),
        fields: &[FieldInfo {
            name: "TILE_MAX",
            field: regs::context::cb_color6_cmask_slice::TILE_MAX.bits(),
        }],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR6_FMASK.address(),
        name: "CB_COLOR6_FMASK",
        space: regs::context::CB_COLOR6_FMASK.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR6_FMASK_SLICE.address(),
        name: "CB_COLOR6_FMASK_SLICE",
        space: regs::context::CB_COLOR6_FMASK_SLICE.space(),
        fields: &[FieldInfo {
            name: "TILE_MAX",
            field: regs::context::cb_color6_fmask_slice::TILE_MAX.bits(),
        }],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR6_CLEAR_WORD0.address(),
        name: "CB_COLOR6_CLEAR_WORD0",
        space: regs::context::CB_COLOR6_CLEAR_WORD0.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR6_CLEAR_WORD1.address(),
        name: "CB_COLOR6_CLEAR_WORD1",
        space: regs::context::CB_COLOR6_CLEAR_WORD1.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR7_BASE.address(),
        name: "CB_COLOR7_BASE",
        space: regs::context::CB_COLOR7_BASE.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR7_PITCH.address(),
        name: "CB_COLOR7_PITCH",
        space: regs::context::CB_COLOR7_PITCH.space(),
        fields: &[
            FieldInfo {
                name: "TILE_MAX",
                field: regs::context::cb_color7_pitch::TILE_MAX.bits(),
            },
            FieldInfo {
                name: "FMASK_TILE_MAX",
                field: regs::context::cb_color7_pitch::FMASK_TILE_MAX.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR7_SLICE.address(),
        name: "CB_COLOR7_SLICE",
        space: regs::context::CB_COLOR7_SLICE.space(),
        fields: &[FieldInfo {
            name: "TILE_MAX",
            field: regs::context::cb_color7_slice::TILE_MAX.bits(),
        }],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR7_VIEW.address(),
        name: "CB_COLOR7_VIEW",
        space: regs::context::CB_COLOR7_VIEW.space(),
        fields: &[
            FieldInfo {
                name: "SLICE_START",
                field: regs::context::cb_color7_view::SLICE_START.bits(),
            },
            FieldInfo {
                name: "SLICE_MAX",
                field: regs::context::cb_color7_view::SLICE_MAX.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR7_INFO.address(),
        name: "CB_COLOR7_INFO",
        space: regs::context::CB_COLOR7_INFO.space(),
        fields: &[
            FieldInfo {
                name: "ENDIAN",
                field: regs::context::cb_color7_info::ENDIAN.bits(),
            },
            FieldInfo {
                name: "FORMAT",
                field: regs::context::cb_color7_info::FORMAT.bits(),
            },
            FieldInfo {
                name: "LINEAR_GENERAL",
                field: regs::context::cb_color7_info::LINEAR_GENERAL.bits(),
            },
            FieldInfo {
                name: "NUMBER_TYPE",
                field: regs::context::cb_color7_info::NUMBER_TYPE.bits(),
            },
            FieldInfo {
                name: "COMP_SWAP",
                field: regs::context::cb_color7_info::COMP_SWAP.bits(),
            },
            FieldInfo {
                name: "FAST_CLEAR",
                field: regs::context::cb_color7_info::FAST_CLEAR.bits(),
            },
            FieldInfo {
                name: "COMPRESSION",
                field: regs::context::cb_color7_info::COMPRESSION.bits(),
            },
            FieldInfo {
                name: "BLEND_CLAMP",
                field: regs::context::cb_color7_info::BLEND_CLAMP.bits(),
            },
            FieldInfo {
                name: "BLEND_BYPASS",
                field: regs::context::cb_color7_info::BLEND_BYPASS.bits(),
            },
            FieldInfo {
                name: "SIMPLE_FLOAT",
                field: regs::context::cb_color7_info::SIMPLE_FLOAT.bits(),
            },
            FieldInfo {
                name: "ROUND_MODE",
                field: regs::context::cb_color7_info::ROUND_MODE.bits(),
            },
            FieldInfo {
                name: "CMASK_IS_LINEAR",
                field: regs::context::cb_color7_info::CMASK_IS_LINEAR.bits(),
            },
            FieldInfo {
                name: "BLEND_OPT_DONT_RD_DST",
                field: regs::context::cb_color7_info::BLEND_OPT_DONT_RD_DST.bits(),
            },
            FieldInfo {
                name: "BLEND_OPT_DISCARD_PIXEL",
                field: regs::context::cb_color7_info::BLEND_OPT_DISCARD_PIXEL.bits(),
            },
            FieldInfo {
                name: "FMASK_COMPRESSION_DISABLE",
                field: regs::context::cb_color7_info::FMASK_COMPRESSION_DISABLE.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR7_ATTRIB.address(),
        name: "CB_COLOR7_ATTRIB",
        space: regs::context::CB_COLOR7_ATTRIB.space(),
        fields: &[
            FieldInfo {
                name: "TILE_MODE_INDEX",
                field: regs::context::cb_color7_attrib::TILE_MODE_INDEX.bits(),
            },
            FieldInfo {
                name: "FMASK_TILE_MODE_INDEX",
                field: regs::context::cb_color7_attrib::FMASK_TILE_MODE_INDEX.bits(),
            },
            FieldInfo {
                name: "FMASK_BANK_HEIGHT",
                field: regs::context::cb_color7_attrib::FMASK_BANK_HEIGHT.bits(),
            },
            FieldInfo {
                name: "NUM_SAMPLES",
                field: regs::context::cb_color7_attrib::NUM_SAMPLES.bits(),
            },
            FieldInfo {
                name: "NUM_FRAGMENTS",
                field: regs::context::cb_color7_attrib::NUM_FRAGMENTS.bits(),
            },
            FieldInfo {
                name: "FORCE_DST_ALPHA_1",
                field: regs::context::cb_color7_attrib::FORCE_DST_ALPHA_1.bits(),
            },
        ],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR7_CMASK.address(),
        name: "CB_COLOR7_CMASK",
        space: regs::context::CB_COLOR7_CMASK.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR7_CMASK_SLICE.address(),
        name: "CB_COLOR7_CMASK_SLICE",
        space: regs::context::CB_COLOR7_CMASK_SLICE.space(),
        fields: &[FieldInfo {
            name: "TILE_MAX",
            field: regs::context::cb_color7_cmask_slice::TILE_MAX.bits(),
        }],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR7_FMASK.address(),
        name: "CB_COLOR7_FMASK",
        space: regs::context::CB_COLOR7_FMASK.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR7_FMASK_SLICE.address(),
        name: "CB_COLOR7_FMASK_SLICE",
        space: regs::context::CB_COLOR7_FMASK_SLICE.space(),
        fields: &[FieldInfo {
            name: "TILE_MAX",
            field: regs::context::cb_color7_fmask_slice::TILE_MAX.bits(),
        }],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR7_CLEAR_WORD0.address(),
        name: "CB_COLOR7_CLEAR_WORD0",
        space: regs::context::CB_COLOR7_CLEAR_WORD0.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::context::CB_COLOR7_CLEAR_WORD1.address(),
        name: "CB_COLOR7_CLEAR_WORD1",
        space: regs::context::CB_COLOR7_CLEAR_WORD1.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::uconfig::VGT_PRIMITIVE_TYPE.address(),
        name: "VGT_PRIMITIVE_TYPE",
        space: regs::uconfig::VGT_PRIMITIVE_TYPE.space(),
        fields: &[FieldInfo {
            name: "PRIM_TYPE",
            field: regs::uconfig::vgt_primitive_type::PRIM_TYPE.bits(),
        }],
    },
    RegisterInfo {
        address: regs::uconfig::VGT_INDEX_TYPE.address(),
        name: "VGT_INDEX_TYPE",
        space: regs::uconfig::VGT_INDEX_TYPE.space(),
        fields: &[FieldInfo {
            name: "INDEX_TYPE",
            field: regs::uconfig::vgt_index_type::INDEX_TYPE.bits(),
        }],
    },
    RegisterInfo {
        address: regs::uconfig::VGT_NUM_INDICES.address(),
        name: "VGT_NUM_INDICES",
        space: regs::uconfig::VGT_NUM_INDICES.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::uconfig::VGT_NUM_INSTANCES.address(),
        name: "VGT_NUM_INSTANCES",
        space: regs::uconfig::VGT_NUM_INSTANCES.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::uconfig::VGT_HS_OFFCHIP_PARAM.address(),
        name: "VGT_HS_OFFCHIP_PARAM",
        space: regs::uconfig::VGT_HS_OFFCHIP_PARAM.space(),
        fields: &[],
    },
    RegisterInfo {
        address: regs::uconfig::VGT_TF_MEMORY_BASE.address(),
        name: "VGT_TF_MEMORY_BASE",
        space: regs::uconfig::VGT_TF_MEMORY_BASE.space(),
        fields: &[],
    },
];
#[cfg(test)]
const GENERATED_FAMILIES: &[GeneratedFamily] = &[
    GeneratedFamily {
        first: 0,
        addresses: &[
            regs::shader::SPI_SHADER_USER_DATA_PS_0.address(),
            regs::shader::SPI_SHADER_USER_DATA_PS_1.address(),
            regs::shader::SPI_SHADER_USER_DATA_PS_2.address(),
            regs::shader::SPI_SHADER_USER_DATA_PS_3.address(),
            regs::shader::SPI_SHADER_USER_DATA_PS_4.address(),
            regs::shader::SPI_SHADER_USER_DATA_PS_5.address(),
            regs::shader::SPI_SHADER_USER_DATA_PS_6.address(),
            regs::shader::SPI_SHADER_USER_DATA_PS_7.address(),
            regs::shader::SPI_SHADER_USER_DATA_PS_8.address(),
            regs::shader::SPI_SHADER_USER_DATA_PS_9.address(),
            regs::shader::SPI_SHADER_USER_DATA_PS_10.address(),
            regs::shader::SPI_SHADER_USER_DATA_PS_11.address(),
            regs::shader::SPI_SHADER_USER_DATA_PS_12.address(),
            regs::shader::SPI_SHADER_USER_DATA_PS_13.address(),
            regs::shader::SPI_SHADER_USER_DATA_PS_14.address(),
            regs::shader::SPI_SHADER_USER_DATA_PS_15.address(),
        ],
        at: |index| regs::shader::spi_shader_user_data_ps(index).map(Register::address),
    },
    GeneratedFamily {
        first: 0,
        addresses: &[
            regs::shader::SPI_SHADER_USER_DATA_VS_0.address(),
            regs::shader::SPI_SHADER_USER_DATA_VS_1.address(),
            regs::shader::SPI_SHADER_USER_DATA_VS_2.address(),
            regs::shader::SPI_SHADER_USER_DATA_VS_3.address(),
            regs::shader::SPI_SHADER_USER_DATA_VS_4.address(),
            regs::shader::SPI_SHADER_USER_DATA_VS_5.address(),
            regs::shader::SPI_SHADER_USER_DATA_VS_6.address(),
            regs::shader::SPI_SHADER_USER_DATA_VS_7.address(),
            regs::shader::SPI_SHADER_USER_DATA_VS_8.address(),
            regs::shader::SPI_SHADER_USER_DATA_VS_9.address(),
            regs::shader::SPI_SHADER_USER_DATA_VS_10.address(),
            regs::shader::SPI_SHADER_USER_DATA_VS_11.address(),
            regs::shader::SPI_SHADER_USER_DATA_VS_12.address(),
            regs::shader::SPI_SHADER_USER_DATA_VS_13.address(),
            regs::shader::SPI_SHADER_USER_DATA_VS_14.address(),
            regs::shader::SPI_SHADER_USER_DATA_VS_15.address(),
        ],
        at: |index| regs::shader::spi_shader_user_data_vs(index).map(Register::address),
    },
    GeneratedFamily {
        first: 0,
        addresses: &[
            regs::shader::SPI_SHADER_USER_DATA_GS_0.address(),
            regs::shader::SPI_SHADER_USER_DATA_GS_1.address(),
            regs::shader::SPI_SHADER_USER_DATA_GS_2.address(),
            regs::shader::SPI_SHADER_USER_DATA_GS_3.address(),
            regs::shader::SPI_SHADER_USER_DATA_GS_4.address(),
            regs::shader::SPI_SHADER_USER_DATA_GS_5.address(),
            regs::shader::SPI_SHADER_USER_DATA_GS_6.address(),
            regs::shader::SPI_SHADER_USER_DATA_GS_7.address(),
            regs::shader::SPI_SHADER_USER_DATA_GS_8.address(),
            regs::shader::SPI_SHADER_USER_DATA_GS_9.address(),
            regs::shader::SPI_SHADER_USER_DATA_GS_10.address(),
            regs::shader::SPI_SHADER_USER_DATA_GS_11.address(),
            regs::shader::SPI_SHADER_USER_DATA_GS_12.address(),
            regs::shader::SPI_SHADER_USER_DATA_GS_13.address(),
            regs::shader::SPI_SHADER_USER_DATA_GS_14.address(),
            regs::shader::SPI_SHADER_USER_DATA_GS_15.address(),
        ],
        at: |index| regs::shader::spi_shader_user_data_gs(index).map(Register::address),
    },
    GeneratedFamily {
        first: 0,
        addresses: &[
            regs::shader::SPI_SHADER_USER_DATA_ES_0.address(),
            regs::shader::SPI_SHADER_USER_DATA_ES_1.address(),
            regs::shader::SPI_SHADER_USER_DATA_ES_2.address(),
            regs::shader::SPI_SHADER_USER_DATA_ES_3.address(),
            regs::shader::SPI_SHADER_USER_DATA_ES_4.address(),
            regs::shader::SPI_SHADER_USER_DATA_ES_5.address(),
            regs::shader::SPI_SHADER_USER_DATA_ES_6.address(),
            regs::shader::SPI_SHADER_USER_DATA_ES_7.address(),
            regs::shader::SPI_SHADER_USER_DATA_ES_8.address(),
            regs::shader::SPI_SHADER_USER_DATA_ES_9.address(),
            regs::shader::SPI_SHADER_USER_DATA_ES_10.address(),
            regs::shader::SPI_SHADER_USER_DATA_ES_11.address(),
            regs::shader::SPI_SHADER_USER_DATA_ES_12.address(),
            regs::shader::SPI_SHADER_USER_DATA_ES_13.address(),
            regs::shader::SPI_SHADER_USER_DATA_ES_14.address(),
            regs::shader::SPI_SHADER_USER_DATA_ES_15.address(),
        ],
        at: |index| regs::shader::spi_shader_user_data_es(index).map(Register::address),
    },
    GeneratedFamily {
        first: 0,
        addresses: &[
            regs::shader::SPI_SHADER_USER_DATA_HS_0.address(),
            regs::shader::SPI_SHADER_USER_DATA_HS_1.address(),
            regs::shader::SPI_SHADER_USER_DATA_HS_2.address(),
            regs::shader::SPI_SHADER_USER_DATA_HS_3.address(),
            regs::shader::SPI_SHADER_USER_DATA_HS_4.address(),
            regs::shader::SPI_SHADER_USER_DATA_HS_5.address(),
            regs::shader::SPI_SHADER_USER_DATA_HS_6.address(),
            regs::shader::SPI_SHADER_USER_DATA_HS_7.address(),
            regs::shader::SPI_SHADER_USER_DATA_HS_8.address(),
            regs::shader::SPI_SHADER_USER_DATA_HS_9.address(),
            regs::shader::SPI_SHADER_USER_DATA_HS_10.address(),
            regs::shader::SPI_SHADER_USER_DATA_HS_11.address(),
            regs::shader::SPI_SHADER_USER_DATA_HS_12.address(),
            regs::shader::SPI_SHADER_USER_DATA_HS_13.address(),
            regs::shader::SPI_SHADER_USER_DATA_HS_14.address(),
            regs::shader::SPI_SHADER_USER_DATA_HS_15.address(),
        ],
        at: |index| regs::shader::spi_shader_user_data_hs(index).map(Register::address),
    },
    GeneratedFamily {
        first: 0,
        addresses: &[
            regs::shader::SPI_SHADER_USER_DATA_LS_0.address(),
            regs::shader::SPI_SHADER_USER_DATA_LS_1.address(),
            regs::shader::SPI_SHADER_USER_DATA_LS_2.address(),
            regs::shader::SPI_SHADER_USER_DATA_LS_3.address(),
            regs::shader::SPI_SHADER_USER_DATA_LS_4.address(),
            regs::shader::SPI_SHADER_USER_DATA_LS_5.address(),
            regs::shader::SPI_SHADER_USER_DATA_LS_6.address(),
            regs::shader::SPI_SHADER_USER_DATA_LS_7.address(),
            regs::shader::SPI_SHADER_USER_DATA_LS_8.address(),
            regs::shader::SPI_SHADER_USER_DATA_LS_9.address(),
            regs::shader::SPI_SHADER_USER_DATA_LS_10.address(),
            regs::shader::SPI_SHADER_USER_DATA_LS_11.address(),
            regs::shader::SPI_SHADER_USER_DATA_LS_12.address(),
            regs::shader::SPI_SHADER_USER_DATA_LS_13.address(),
            regs::shader::SPI_SHADER_USER_DATA_LS_14.address(),
            regs::shader::SPI_SHADER_USER_DATA_LS_15.address(),
        ],
        at: |index| regs::shader::spi_shader_user_data_ls(index).map(Register::address),
    },
    GeneratedFamily {
        first: 0,
        addresses: &[
            regs::shader::COMPUTE_USER_DATA_0.address(),
            regs::shader::COMPUTE_USER_DATA_1.address(),
            regs::shader::COMPUTE_USER_DATA_2.address(),
            regs::shader::COMPUTE_USER_DATA_3.address(),
            regs::shader::COMPUTE_USER_DATA_4.address(),
            regs::shader::COMPUTE_USER_DATA_5.address(),
            regs::shader::COMPUTE_USER_DATA_6.address(),
            regs::shader::COMPUTE_USER_DATA_7.address(),
            regs::shader::COMPUTE_USER_DATA_8.address(),
            regs::shader::COMPUTE_USER_DATA_9.address(),
            regs::shader::COMPUTE_USER_DATA_10.address(),
            regs::shader::COMPUTE_USER_DATA_11.address(),
            regs::shader::COMPUTE_USER_DATA_12.address(),
            regs::shader::COMPUTE_USER_DATA_13.address(),
            regs::shader::COMPUTE_USER_DATA_14.address(),
            regs::shader::COMPUTE_USER_DATA_15.address(),
        ],
        at: |index| regs::shader::compute_user_data(index).map(Register::address),
    },
    GeneratedFamily {
        first: 0,
        addresses: &[
            regs::context::PA_SC_VPORT_SCISSOR_0_TL.address(),
            regs::context::PA_SC_VPORT_SCISSOR_1_TL.address(),
            regs::context::PA_SC_VPORT_SCISSOR_2_TL.address(),
            regs::context::PA_SC_VPORT_SCISSOR_3_TL.address(),
            regs::context::PA_SC_VPORT_SCISSOR_4_TL.address(),
            regs::context::PA_SC_VPORT_SCISSOR_5_TL.address(),
            regs::context::PA_SC_VPORT_SCISSOR_6_TL.address(),
            regs::context::PA_SC_VPORT_SCISSOR_7_TL.address(),
            regs::context::PA_SC_VPORT_SCISSOR_8_TL.address(),
            regs::context::PA_SC_VPORT_SCISSOR_9_TL.address(),
            regs::context::PA_SC_VPORT_SCISSOR_10_TL.address(),
            regs::context::PA_SC_VPORT_SCISSOR_11_TL.address(),
            regs::context::PA_SC_VPORT_SCISSOR_12_TL.address(),
            regs::context::PA_SC_VPORT_SCISSOR_13_TL.address(),
            regs::context::PA_SC_VPORT_SCISSOR_14_TL.address(),
            regs::context::PA_SC_VPORT_SCISSOR_15_TL.address(),
        ],
        at: |index| regs::context::pa_sc_vport_scissor_tl(index).map(Register::address),
    },
    GeneratedFamily {
        first: 0,
        addresses: &[
            regs::context::PA_SC_VPORT_SCISSOR_0_BR.address(),
            regs::context::PA_SC_VPORT_SCISSOR_1_BR.address(),
            regs::context::PA_SC_VPORT_SCISSOR_2_BR.address(),
            regs::context::PA_SC_VPORT_SCISSOR_3_BR.address(),
            regs::context::PA_SC_VPORT_SCISSOR_4_BR.address(),
            regs::context::PA_SC_VPORT_SCISSOR_5_BR.address(),
            regs::context::PA_SC_VPORT_SCISSOR_6_BR.address(),
            regs::context::PA_SC_VPORT_SCISSOR_7_BR.address(),
            regs::context::PA_SC_VPORT_SCISSOR_8_BR.address(),
            regs::context::PA_SC_VPORT_SCISSOR_9_BR.address(),
            regs::context::PA_SC_VPORT_SCISSOR_10_BR.address(),
            regs::context::PA_SC_VPORT_SCISSOR_11_BR.address(),
            regs::context::PA_SC_VPORT_SCISSOR_12_BR.address(),
            regs::context::PA_SC_VPORT_SCISSOR_13_BR.address(),
            regs::context::PA_SC_VPORT_SCISSOR_14_BR.address(),
            regs::context::PA_SC_VPORT_SCISSOR_15_BR.address(),
        ],
        at: |index| regs::context::pa_sc_vport_scissor_br(index).map(Register::address),
    },
    GeneratedFamily {
        first: 0,
        addresses: &[
            regs::context::PA_SC_VPORT_ZMIN_0.address(),
            regs::context::PA_SC_VPORT_ZMIN_1.address(),
            regs::context::PA_SC_VPORT_ZMIN_2.address(),
            regs::context::PA_SC_VPORT_ZMIN_3.address(),
            regs::context::PA_SC_VPORT_ZMIN_4.address(),
            regs::context::PA_SC_VPORT_ZMIN_5.address(),
            regs::context::PA_SC_VPORT_ZMIN_6.address(),
            regs::context::PA_SC_VPORT_ZMIN_7.address(),
            regs::context::PA_SC_VPORT_ZMIN_8.address(),
            regs::context::PA_SC_VPORT_ZMIN_9.address(),
            regs::context::PA_SC_VPORT_ZMIN_10.address(),
            regs::context::PA_SC_VPORT_ZMIN_11.address(),
            regs::context::PA_SC_VPORT_ZMIN_12.address(),
            regs::context::PA_SC_VPORT_ZMIN_13.address(),
            regs::context::PA_SC_VPORT_ZMIN_14.address(),
            regs::context::PA_SC_VPORT_ZMIN_15.address(),
        ],
        at: |index| regs::context::pa_sc_vport_zmin(index).map(Register::address),
    },
    GeneratedFamily {
        first: 0,
        addresses: &[
            regs::context::PA_SC_VPORT_ZMAX_0.address(),
            regs::context::PA_SC_VPORT_ZMAX_1.address(),
            regs::context::PA_SC_VPORT_ZMAX_2.address(),
            regs::context::PA_SC_VPORT_ZMAX_3.address(),
            regs::context::PA_SC_VPORT_ZMAX_4.address(),
            regs::context::PA_SC_VPORT_ZMAX_5.address(),
            regs::context::PA_SC_VPORT_ZMAX_6.address(),
            regs::context::PA_SC_VPORT_ZMAX_7.address(),
            regs::context::PA_SC_VPORT_ZMAX_8.address(),
            regs::context::PA_SC_VPORT_ZMAX_9.address(),
            regs::context::PA_SC_VPORT_ZMAX_10.address(),
            regs::context::PA_SC_VPORT_ZMAX_11.address(),
            regs::context::PA_SC_VPORT_ZMAX_12.address(),
            regs::context::PA_SC_VPORT_ZMAX_13.address(),
            regs::context::PA_SC_VPORT_ZMAX_14.address(),
            regs::context::PA_SC_VPORT_ZMAX_15.address(),
        ],
        at: |index| regs::context::pa_sc_vport_zmax(index).map(Register::address),
    },
    GeneratedFamily {
        first: 0,
        addresses: &[
            regs::context::PA_CL_VPORT_XSCALE.address(),
            regs::context::PA_CL_VPORT_XSCALE_1.address(),
            regs::context::PA_CL_VPORT_XSCALE_2.address(),
            regs::context::PA_CL_VPORT_XSCALE_3.address(),
            regs::context::PA_CL_VPORT_XSCALE_4.address(),
            regs::context::PA_CL_VPORT_XSCALE_5.address(),
            regs::context::PA_CL_VPORT_XSCALE_6.address(),
            regs::context::PA_CL_VPORT_XSCALE_7.address(),
            regs::context::PA_CL_VPORT_XSCALE_8.address(),
            regs::context::PA_CL_VPORT_XSCALE_9.address(),
            regs::context::PA_CL_VPORT_XSCALE_10.address(),
            regs::context::PA_CL_VPORT_XSCALE_11.address(),
            regs::context::PA_CL_VPORT_XSCALE_12.address(),
            regs::context::PA_CL_VPORT_XSCALE_13.address(),
            regs::context::PA_CL_VPORT_XSCALE_14.address(),
            regs::context::PA_CL_VPORT_XSCALE_15.address(),
        ],
        at: |index| regs::context::pa_cl_vport_xscale(index).map(Register::address),
    },
    GeneratedFamily {
        first: 0,
        addresses: &[
            regs::context::PA_CL_VPORT_XOFFSET.address(),
            regs::context::PA_CL_VPORT_XOFFSET_1.address(),
            regs::context::PA_CL_VPORT_XOFFSET_2.address(),
            regs::context::PA_CL_VPORT_XOFFSET_3.address(),
            regs::context::PA_CL_VPORT_XOFFSET_4.address(),
            regs::context::PA_CL_VPORT_XOFFSET_5.address(),
            regs::context::PA_CL_VPORT_XOFFSET_6.address(),
            regs::context::PA_CL_VPORT_XOFFSET_7.address(),
            regs::context::PA_CL_VPORT_XOFFSET_8.address(),
            regs::context::PA_CL_VPORT_XOFFSET_9.address(),
            regs::context::PA_CL_VPORT_XOFFSET_10.address(),
            regs::context::PA_CL_VPORT_XOFFSET_11.address(),
            regs::context::PA_CL_VPORT_XOFFSET_12.address(),
            regs::context::PA_CL_VPORT_XOFFSET_13.address(),
            regs::context::PA_CL_VPORT_XOFFSET_14.address(),
            regs::context::PA_CL_VPORT_XOFFSET_15.address(),
        ],
        at: |index| regs::context::pa_cl_vport_xoffset(index).map(Register::address),
    },
    GeneratedFamily {
        first: 0,
        addresses: &[
            regs::context::PA_CL_VPORT_YSCALE.address(),
            regs::context::PA_CL_VPORT_YSCALE_1.address(),
            regs::context::PA_CL_VPORT_YSCALE_2.address(),
            regs::context::PA_CL_VPORT_YSCALE_3.address(),
            regs::context::PA_CL_VPORT_YSCALE_4.address(),
            regs::context::PA_CL_VPORT_YSCALE_5.address(),
            regs::context::PA_CL_VPORT_YSCALE_6.address(),
            regs::context::PA_CL_VPORT_YSCALE_7.address(),
            regs::context::PA_CL_VPORT_YSCALE_8.address(),
            regs::context::PA_CL_VPORT_YSCALE_9.address(),
            regs::context::PA_CL_VPORT_YSCALE_10.address(),
            regs::context::PA_CL_VPORT_YSCALE_11.address(),
            regs::context::PA_CL_VPORT_YSCALE_12.address(),
            regs::context::PA_CL_VPORT_YSCALE_13.address(),
            regs::context::PA_CL_VPORT_YSCALE_14.address(),
            regs::context::PA_CL_VPORT_YSCALE_15.address(),
        ],
        at: |index| regs::context::pa_cl_vport_yscale(index).map(Register::address),
    },
    GeneratedFamily {
        first: 0,
        addresses: &[
            regs::context::PA_CL_VPORT_YOFFSET.address(),
            regs::context::PA_CL_VPORT_YOFFSET_1.address(),
            regs::context::PA_CL_VPORT_YOFFSET_2.address(),
            regs::context::PA_CL_VPORT_YOFFSET_3.address(),
            regs::context::PA_CL_VPORT_YOFFSET_4.address(),
            regs::context::PA_CL_VPORT_YOFFSET_5.address(),
            regs::context::PA_CL_VPORT_YOFFSET_6.address(),
            regs::context::PA_CL_VPORT_YOFFSET_7.address(),
            regs::context::PA_CL_VPORT_YOFFSET_8.address(),
            regs::context::PA_CL_VPORT_YOFFSET_9.address(),
            regs::context::PA_CL_VPORT_YOFFSET_10.address(),
            regs::context::PA_CL_VPORT_YOFFSET_11.address(),
            regs::context::PA_CL_VPORT_YOFFSET_12.address(),
            regs::context::PA_CL_VPORT_YOFFSET_13.address(),
            regs::context::PA_CL_VPORT_YOFFSET_14.address(),
            regs::context::PA_CL_VPORT_YOFFSET_15.address(),
        ],
        at: |index| regs::context::pa_cl_vport_yoffset(index).map(Register::address),
    },
    GeneratedFamily {
        first: 0,
        addresses: &[
            regs::context::PA_CL_VPORT_ZSCALE.address(),
            regs::context::PA_CL_VPORT_ZSCALE_1.address(),
            regs::context::PA_CL_VPORT_ZSCALE_2.address(),
            regs::context::PA_CL_VPORT_ZSCALE_3.address(),
            regs::context::PA_CL_VPORT_ZSCALE_4.address(),
            regs::context::PA_CL_VPORT_ZSCALE_5.address(),
            regs::context::PA_CL_VPORT_ZSCALE_6.address(),
            regs::context::PA_CL_VPORT_ZSCALE_7.address(),
            regs::context::PA_CL_VPORT_ZSCALE_8.address(),
            regs::context::PA_CL_VPORT_ZSCALE_9.address(),
            regs::context::PA_CL_VPORT_ZSCALE_10.address(),
            regs::context::PA_CL_VPORT_ZSCALE_11.address(),
            regs::context::PA_CL_VPORT_ZSCALE_12.address(),
            regs::context::PA_CL_VPORT_ZSCALE_13.address(),
            regs::context::PA_CL_VPORT_ZSCALE_14.address(),
            regs::context::PA_CL_VPORT_ZSCALE_15.address(),
        ],
        at: |index| regs::context::pa_cl_vport_zscale(index).map(Register::address),
    },
    GeneratedFamily {
        first: 0,
        addresses: &[
            regs::context::PA_CL_VPORT_ZOFFSET.address(),
            regs::context::PA_CL_VPORT_ZOFFSET_1.address(),
            regs::context::PA_CL_VPORT_ZOFFSET_2.address(),
            regs::context::PA_CL_VPORT_ZOFFSET_3.address(),
            regs::context::PA_CL_VPORT_ZOFFSET_4.address(),
            regs::context::PA_CL_VPORT_ZOFFSET_5.address(),
            regs::context::PA_CL_VPORT_ZOFFSET_6.address(),
            regs::context::PA_CL_VPORT_ZOFFSET_7.address(),
            regs::context::PA_CL_VPORT_ZOFFSET_8.address(),
            regs::context::PA_CL_VPORT_ZOFFSET_9.address(),
            regs::context::PA_CL_VPORT_ZOFFSET_10.address(),
            regs::context::PA_CL_VPORT_ZOFFSET_11.address(),
            regs::context::PA_CL_VPORT_ZOFFSET_12.address(),
            regs::context::PA_CL_VPORT_ZOFFSET_13.address(),
            regs::context::PA_CL_VPORT_ZOFFSET_14.address(),
            regs::context::PA_CL_VPORT_ZOFFSET_15.address(),
        ],
        at: |index| regs::context::pa_cl_vport_zoffset(index).map(Register::address),
    },
    GeneratedFamily {
        first: 0,
        addresses: &[
            regs::context::SPI_PS_INPUT_CNTL_0.address(),
            regs::context::SPI_PS_INPUT_CNTL_1.address(),
            regs::context::SPI_PS_INPUT_CNTL_2.address(),
            regs::context::SPI_PS_INPUT_CNTL_3.address(),
            regs::context::SPI_PS_INPUT_CNTL_4.address(),
            regs::context::SPI_PS_INPUT_CNTL_5.address(),
            regs::context::SPI_PS_INPUT_CNTL_6.address(),
            regs::context::SPI_PS_INPUT_CNTL_7.address(),
            regs::context::SPI_PS_INPUT_CNTL_8.address(),
            regs::context::SPI_PS_INPUT_CNTL_9.address(),
            regs::context::SPI_PS_INPUT_CNTL_10.address(),
            regs::context::SPI_PS_INPUT_CNTL_11.address(),
            regs::context::SPI_PS_INPUT_CNTL_12.address(),
            regs::context::SPI_PS_INPUT_CNTL_13.address(),
            regs::context::SPI_PS_INPUT_CNTL_14.address(),
            regs::context::SPI_PS_INPUT_CNTL_15.address(),
            regs::context::SPI_PS_INPUT_CNTL_16.address(),
            regs::context::SPI_PS_INPUT_CNTL_17.address(),
            regs::context::SPI_PS_INPUT_CNTL_18.address(),
            regs::context::SPI_PS_INPUT_CNTL_19.address(),
        ],
        at: |index| regs::context::spi_ps_input_cntl_0_19(index).map(Register::address),
    },
    GeneratedFamily {
        first: 20,
        addresses: &[
            regs::context::SPI_PS_INPUT_CNTL_20.address(),
            regs::context::SPI_PS_INPUT_CNTL_21.address(),
            regs::context::SPI_PS_INPUT_CNTL_22.address(),
            regs::context::SPI_PS_INPUT_CNTL_23.address(),
            regs::context::SPI_PS_INPUT_CNTL_24.address(),
            regs::context::SPI_PS_INPUT_CNTL_25.address(),
            regs::context::SPI_PS_INPUT_CNTL_26.address(),
            regs::context::SPI_PS_INPUT_CNTL_27.address(),
            regs::context::SPI_PS_INPUT_CNTL_28.address(),
            regs::context::SPI_PS_INPUT_CNTL_29.address(),
            regs::context::SPI_PS_INPUT_CNTL_30.address(),
            regs::context::SPI_PS_INPUT_CNTL_31.address(),
        ],
        at: |index| regs::context::spi_ps_input_cntl_20_31(index).map(Register::address),
    },
    GeneratedFamily {
        first: 0,
        addresses: &[
            regs::context::CB_BLEND0_CONTROL.address(),
            regs::context::CB_BLEND1_CONTROL.address(),
            regs::context::CB_BLEND2_CONTROL.address(),
            regs::context::CB_BLEND3_CONTROL.address(),
            regs::context::CB_BLEND4_CONTROL.address(),
            regs::context::CB_BLEND5_CONTROL.address(),
            regs::context::CB_BLEND6_CONTROL.address(),
            regs::context::CB_BLEND7_CONTROL.address(),
        ],
        at: |index| regs::context::cb_blend_control(index).map(Register::address),
    },
    GeneratedFamily {
        first: 0,
        addresses: &[
            regs::context::CB_COLOR0_BASE.address(),
            regs::context::CB_COLOR1_BASE.address(),
            regs::context::CB_COLOR2_BASE.address(),
            regs::context::CB_COLOR3_BASE.address(),
            regs::context::CB_COLOR4_BASE.address(),
            regs::context::CB_COLOR5_BASE.address(),
            regs::context::CB_COLOR6_BASE.address(),
            regs::context::CB_COLOR7_BASE.address(),
        ],
        at: |index| regs::context::cb_color_base(index).map(Register::address),
    },
    GeneratedFamily {
        first: 0,
        addresses: &[
            regs::context::CB_COLOR0_PITCH.address(),
            regs::context::CB_COLOR1_PITCH.address(),
            regs::context::CB_COLOR2_PITCH.address(),
            regs::context::CB_COLOR3_PITCH.address(),
            regs::context::CB_COLOR4_PITCH.address(),
            regs::context::CB_COLOR5_PITCH.address(),
            regs::context::CB_COLOR6_PITCH.address(),
            regs::context::CB_COLOR7_PITCH.address(),
        ],
        at: |index| regs::context::cb_color_pitch(index).map(Register::address),
    },
    GeneratedFamily {
        first: 0,
        addresses: &[
            regs::context::CB_COLOR0_SLICE.address(),
            regs::context::CB_COLOR1_SLICE.address(),
            regs::context::CB_COLOR2_SLICE.address(),
            regs::context::CB_COLOR3_SLICE.address(),
            regs::context::CB_COLOR4_SLICE.address(),
            regs::context::CB_COLOR5_SLICE.address(),
            regs::context::CB_COLOR6_SLICE.address(),
            regs::context::CB_COLOR7_SLICE.address(),
        ],
        at: |index| regs::context::cb_color_slice(index).map(Register::address),
    },
    GeneratedFamily {
        first: 0,
        addresses: &[
            regs::context::CB_COLOR0_VIEW.address(),
            regs::context::CB_COLOR1_VIEW.address(),
            regs::context::CB_COLOR2_VIEW.address(),
            regs::context::CB_COLOR3_VIEW.address(),
            regs::context::CB_COLOR4_VIEW.address(),
            regs::context::CB_COLOR5_VIEW.address(),
            regs::context::CB_COLOR6_VIEW.address(),
            regs::context::CB_COLOR7_VIEW.address(),
        ],
        at: |index| regs::context::cb_color_view(index).map(Register::address),
    },
    GeneratedFamily {
        first: 0,
        addresses: &[
            regs::context::CB_COLOR0_INFO.address(),
            regs::context::CB_COLOR1_INFO.address(),
            regs::context::CB_COLOR2_INFO.address(),
            regs::context::CB_COLOR3_INFO.address(),
            regs::context::CB_COLOR4_INFO.address(),
            regs::context::CB_COLOR5_INFO.address(),
            regs::context::CB_COLOR6_INFO.address(),
            regs::context::CB_COLOR7_INFO.address(),
        ],
        at: |index| regs::context::cb_color_info(index).map(Register::address),
    },
    GeneratedFamily {
        first: 0,
        addresses: &[
            regs::context::CB_COLOR0_ATTRIB.address(),
            regs::context::CB_COLOR1_ATTRIB.address(),
            regs::context::CB_COLOR2_ATTRIB.address(),
            regs::context::CB_COLOR3_ATTRIB.address(),
            regs::context::CB_COLOR4_ATTRIB.address(),
            regs::context::CB_COLOR5_ATTRIB.address(),
            regs::context::CB_COLOR6_ATTRIB.address(),
            regs::context::CB_COLOR7_ATTRIB.address(),
        ],
        at: |index| regs::context::cb_color_attrib(index).map(Register::address),
    },
    GeneratedFamily {
        first: 0,
        addresses: &[
            regs::context::CB_COLOR0_CMASK.address(),
            regs::context::CB_COLOR1_CMASK.address(),
            regs::context::CB_COLOR2_CMASK.address(),
            regs::context::CB_COLOR3_CMASK.address(),
            regs::context::CB_COLOR4_CMASK.address(),
            regs::context::CB_COLOR5_CMASK.address(),
            regs::context::CB_COLOR6_CMASK.address(),
            regs::context::CB_COLOR7_CMASK.address(),
        ],
        at: |index| regs::context::cb_color_cmask(index).map(Register::address),
    },
    GeneratedFamily {
        first: 0,
        addresses: &[
            regs::context::CB_COLOR0_CMASK_SLICE.address(),
            regs::context::CB_COLOR1_CMASK_SLICE.address(),
            regs::context::CB_COLOR2_CMASK_SLICE.address(),
            regs::context::CB_COLOR3_CMASK_SLICE.address(),
            regs::context::CB_COLOR4_CMASK_SLICE.address(),
            regs::context::CB_COLOR5_CMASK_SLICE.address(),
            regs::context::CB_COLOR6_CMASK_SLICE.address(),
            regs::context::CB_COLOR7_CMASK_SLICE.address(),
        ],
        at: |index| regs::context::cb_color_cmask_slice(index).map(Register::address),
    },
    GeneratedFamily {
        first: 0,
        addresses: &[
            regs::context::CB_COLOR0_FMASK.address(),
            regs::context::CB_COLOR1_FMASK.address(),
            regs::context::CB_COLOR2_FMASK.address(),
            regs::context::CB_COLOR3_FMASK.address(),
            regs::context::CB_COLOR4_FMASK.address(),
            regs::context::CB_COLOR5_FMASK.address(),
            regs::context::CB_COLOR6_FMASK.address(),
            regs::context::CB_COLOR7_FMASK.address(),
        ],
        at: |index| regs::context::cb_color_fmask(index).map(Register::address),
    },
    GeneratedFamily {
        first: 0,
        addresses: &[
            regs::context::CB_COLOR0_FMASK_SLICE.address(),
            regs::context::CB_COLOR1_FMASK_SLICE.address(),
            regs::context::CB_COLOR2_FMASK_SLICE.address(),
            regs::context::CB_COLOR3_FMASK_SLICE.address(),
            regs::context::CB_COLOR4_FMASK_SLICE.address(),
            regs::context::CB_COLOR5_FMASK_SLICE.address(),
            regs::context::CB_COLOR6_FMASK_SLICE.address(),
            regs::context::CB_COLOR7_FMASK_SLICE.address(),
        ],
        at: |index| regs::context::cb_color_fmask_slice(index).map(Register::address),
    },
    GeneratedFamily {
        first: 0,
        addresses: &[
            regs::context::CB_COLOR0_CLEAR_WORD0.address(),
            regs::context::CB_COLOR1_CLEAR_WORD0.address(),
            regs::context::CB_COLOR2_CLEAR_WORD0.address(),
            regs::context::CB_COLOR3_CLEAR_WORD0.address(),
            regs::context::CB_COLOR4_CLEAR_WORD0.address(),
            regs::context::CB_COLOR5_CLEAR_WORD0.address(),
            regs::context::CB_COLOR6_CLEAR_WORD0.address(),
            regs::context::CB_COLOR7_CLEAR_WORD0.address(),
        ],
        at: |index| regs::context::cb_color_clear_word0(index).map(Register::address),
    },
    GeneratedFamily {
        first: 0,
        addresses: &[
            regs::context::CB_COLOR0_CLEAR_WORD1.address(),
            regs::context::CB_COLOR1_CLEAR_WORD1.address(),
            regs::context::CB_COLOR2_CLEAR_WORD1.address(),
            regs::context::CB_COLOR3_CLEAR_WORD1.address(),
            regs::context::CB_COLOR4_CLEAR_WORD1.address(),
            regs::context::CB_COLOR5_CLEAR_WORD1.address(),
            regs::context::CB_COLOR6_CLEAR_WORD1.address(),
            regs::context::CB_COLOR7_CLEAR_WORD1.address(),
        ],
        at: |index| regs::context::cb_color_clear_word1(index).map(Register::address),
    },
];
