#![no_main]

use br_validators::{mask, DocumentType};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(s) = std::str::from_utf8(data) {
        for ty in DocumentType::ALL {
            let _ = mask(s, ty, &Default::default());
        }
    }
});
