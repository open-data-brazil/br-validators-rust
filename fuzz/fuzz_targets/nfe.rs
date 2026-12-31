#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(s) = std::str::from_utf8(data) {
        let _ = br_validators::validate_nfe_chave(s);
        let _ = br_validators::parse_nfe_chave(s);
        let _ = br_validators::format_nfe_chave(s);
    }
});
