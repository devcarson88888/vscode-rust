// Copyright (c) Microsoft Corporation. All rights reserved.
// Licensed under the MIT License. See License.txt in the project root for license information.
//
// Ported from src/vs/base/common/uuid.ts (VS Code 1.150).
// `generateUuid` in TS draws from WebCrypto; the core crate takes the 16 random
// bytes from its caller so the host owns the random source.

const HEX: &[u8; 16] = b"0123456789abcdef";

/// Equivalent to `/^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i`.
pub fn is_uuid(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() != 36 {
        return false;
    }
    let hyphens = [8, 13, 18, 23];
    for (index, byte) in bytes.iter().enumerate() {
        if hyphens.contains(&index) {
            if *byte != b'-' {
                return false;
            }
        } else if !byte.is_ascii_hexdigit() {
            return false;
        }
    }
    true
}

/// Applies the UUID v4 version/variant bits from `uuid.ts`.
pub fn uuid_v4_bytes(mut bytes: [u8; 16]) -> [u8; 16] {
    bytes[6] = (bytes[6] & 0x0f) | 0x40;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    bytes
}

/// Prints 16 bytes in the canonical 8-4-4-4-12 layout using lowercase hex.
pub fn format_uuid(bytes: &[u8; 16]) -> String {
    let mut result = String::with_capacity(36);
    for (index, byte) in bytes.iter().enumerate() {
        if [4, 6, 8, 10].contains(&index) {
            result.push('-');
        }
        result.push(HEX[(byte >> 4) as usize] as char);
        result.push(HEX[(byte & 0x0f) as usize] as char);
    }
    result
}

/// Counterpart of `generateUuid` with the randomness supplied by the caller.
pub fn generate_uuid(bytes: [u8; 16]) -> String {
    format_uuid(&uuid_v4_bytes(bytes))
}

/// Namespace should be 3 letters, e.g. `abc-<uuid>`.
pub fn prefixed_uuid(namespace: &str, uuid: &str) -> String {
    format!("{}-{}", namespace, uuid)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_shape() {
        assert!(is_uuid("123e4567-e89b-12d3-a456-426614174000"));
        assert!(is_uuid("123E4567-E89B-12D3-A456-426614174000"));
        assert!(!is_uuid("123e4567e89b12d3a456426614174000"));
        assert!(!is_uuid("123e4567-e89b-12d3-a456-42661417400g"));
    }

    #[test]
    fn formats_v4() {
        let uuid = generate_uuid([0u8; 16]);
        assert_eq!(uuid, "00000000-0000-4000-8000-000000000000");
        assert!(is_uuid(&uuid));
    }
}
