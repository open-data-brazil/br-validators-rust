#![no_main]

use br_validators::{sanitize, DocumentType};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(s) = std::str::from_utf8(data) {
        for ty in DocumentType::ALL {
            let _ = sanitize(s, ty, &Default::default());
        }
    }
});
