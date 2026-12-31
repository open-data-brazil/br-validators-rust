#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(s) = std::str::from_utf8(data) {
        let _ = br_validators::validate_pix_key(s);
        let _ = br_validators::detect_pix_key_type(s);
        let _ = br_validators::strip_pix_key(s);
    }
});
