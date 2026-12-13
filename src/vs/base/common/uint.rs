// Copyright (c) Microsoft Corporation. All rights reserved.
// Licensed under the MIT License. See License.txt in the project root for license information.
//
// Ported from src/vs/base/common/uint.ts (VS Code 1.150).

pub mod constants {
    /// MAX SMI as defined in v8 (one bit lost for boxing, one for sign).
    pub const MAX_SAFE_SMALL_INTEGER: i32 = 1 << 30;
    pub const MIN_SAFE_SMALL_INTEGER: i32 = -(1 << 30);
    pub const MAX_UINT_8: u32 = 255;
    pub const MAX_UINT_16: u32 = 65535;
    pub const MAX_UINT_32: u32 = 4_294_967_295;
    pub const UNICODE_SUPPLEMENTARY_PLANE_BEGIN: u32 = 0x010000;
}

pub use constants::*;

pub fn to_uint8(value: f64) -> u32 {
    if value <= 0.0 {
        return 0;
    }
    if value > MAX_UINT_8 as f64 {
        return MAX_UINT_8;
    }
    value as i64 as u8 as u32
}

/// Ported from `toUint32(v)` in uint.ts. JS `number` can hold both `-1`
/// (from `v | 0` when v is 4294967295) and `4294967295` (the out-of-range
/// clamp), which no single Rust integer type can represent. The return type
/// is `f64` to faithfully model the JS `number` semantics.
pub fn to_uint32(value: f64) -> f64 {
    if value <= 0.0 {
        return 0.0;
    }
    if value > MAX_UINT_32 as f64 {
        // TS returns MAX_UINT_32 unchanged for out-of-range values.
        return MAX_UINT_32 as f64;
    }
    // `v | 0` in JS coerces to signed 32-bit: 4294967295 | 0 === -1.
    ((value as u32) as i32) as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamps() {
        assert_eq!(to_uint8(-1.0), 0);
        assert_eq!(to_uint8(256.0), 255);
        assert_eq!(to_uint8(7.9), 7);
        assert_eq!(to_uint32(-1.0), 0.0);
        assert_eq!(to_uint32(7.9), 7.0);
        // TS `v | 0` is signed: 4294967295 | 0 === -1.
        assert_eq!(to_uint32(4_294_967_295.0), -1.0);
        assert_eq!(to_uint32(4_294_967_296.0), MAX_UINT_32 as f64);
    }
}
