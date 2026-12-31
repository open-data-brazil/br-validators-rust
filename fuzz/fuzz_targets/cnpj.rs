#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(s) = std::str::from_utf8(data) {
        let _ = br_validators::validate_cnpj(s);
        let _ = br_validators::is_valid_cnpj_alphanumeric(s);
        let _ = br_validators::format_cnpj(s);
        let _ = br_validators::strip_cnpj(s);
    }
});
