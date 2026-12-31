#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(s) = std::str::from_utf8(data) {
        let _ = br_validators::validate_telefone(s);
        let _ = br_validators::format_telefone(s);
        let _ = br_validators::normalize_telefone_digits(s);
    }
});
