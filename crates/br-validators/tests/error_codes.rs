#![cfg(feature = "full")]

use br_validators::{LookupErrorCode, ValidationErrorCode};

const DOC: &str = include_str!("../../../docs/ERROR-CODES.md");

#[test]
fn catalogo_de_codigos_cobre_todos_os_enums() {
    let validation = [
        ValidationErrorCode::InvalidLength,
        ValidationErrorCode::InvalidCharacter,
        ValidationErrorCode::InvalidCheckDigit,
        ValidationErrorCode::KnownInvalidPattern,
        ValidationErrorCode::UnsupportedFormat,
        ValidationErrorCode::EmptyInput,
        ValidationErrorCode::UfNotImplemented,
    ];
    let lookup = [
        LookupErrorCode::NotFound,
        LookupErrorCode::InvalidFormat,
        LookupErrorCode::InvalidInput,
    ];
    for code in validation.map(ValidationErrorCode::as_str) {
        assert!(
            DOC.contains(&format!("`{code}`")),
            "código ausente no catálogo: {code}"
        );
    }
    for code in lookup.map(LookupErrorCode::as_str) {
        assert!(
            DOC.contains(&format!("`{code}`")),
            "código ausente no catálogo: {code}"
        );
    }
}

#[test]
fn catalogo_nao_lista_codigos_desconhecidos() {
    let mut documented = Vec::new();
    for line in DOC.lines().filter(|line| line.starts_with("| `")) {
        let cell = line.split('|').nth(1).unwrap_or_default().trim();
        if let Some(code) = cell
            .strip_prefix('`')
            .and_then(|rest| rest.strip_suffix('`'))
        {
            documented.push(code.to_owned());
        }
    }
    let known = [
        "INVALID_LENGTH",
        "INVALID_CHARACTER",
        "INVALID_CHECK_DIGIT",
        "KNOWN_INVALID_PATTERN",
        "UNSUPPORTED_FORMAT",
        "EMPTY_INPUT",
        "UF_NOT_IMPLEMENTED",
        "NOT_FOUND",
        "INVALID_FORMAT",
        "INVALID_INPUT",
    ];
    assert_eq!(documented.len(), known.len());
    for code in documented {
        assert!(
            known.contains(&code.as_str()),
            "código desconhecido no catálogo: {code}"
        );
    }
}
