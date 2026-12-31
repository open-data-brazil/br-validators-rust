#![cfg(all(feature = "serde", feature = "all-data"))]

use br_validators::{
    schema::{Banco, Municipio, Ncm},
    types::{DocumentFormat, LookupErrorCode, Valid, ValidationError, ValidationErrorCode},
};
use serde::{de::DeserializeOwned, Serialize};

fn roundtrip<T>(value: &T) -> T
where
    T: Serialize + DeserializeOwned + PartialEq + std::fmt::Debug,
{
    let json = serde_json::to_string(value).expect("serialize");
    let decoded: T = serde_json::from_str(&json).expect("deserialize");
    assert_eq!(&decoded, value);
    decoded
}

#[test]
fn codigos_e_formatos_serializam_no_contrato_json() {
    let codes = [
        (ValidationErrorCode::InvalidLength, "INVALID_LENGTH"),
        (ValidationErrorCode::InvalidCharacter, "INVALID_CHARACTER"),
        (
            ValidationErrorCode::InvalidCheckDigit,
            "INVALID_CHECK_DIGIT",
        ),
        (
            ValidationErrorCode::KnownInvalidPattern,
            "KNOWN_INVALID_PATTERN",
        ),
        (ValidationErrorCode::UnsupportedFormat, "UNSUPPORTED_FORMAT"),
        (ValidationErrorCode::EmptyInput, "EMPTY_INPUT"),
        (ValidationErrorCode::UfNotImplemented, "UF_NOT_IMPLEMENTED"),
    ];
    for (code, expected) in codes {
        assert_eq!(
            serde_json::to_string(&code).unwrap(),
            format!("\"{expected}\"")
        );
        assert_eq!(roundtrip(&code), code);
    }
    for (code, expected) in [
        (LookupErrorCode::NotFound, "NOT_FOUND"),
        (LookupErrorCode::InvalidFormat, "INVALID_FORMAT"),
        (LookupErrorCode::InvalidInput, "INVALID_INPUT"),
    ] {
        assert_eq!(
            serde_json::to_string(&code).unwrap(),
            format!("\"{expected}\"")
        );
        assert_eq!(roundtrip(&code), code);
    }
    for (format, expected) in [
        (DocumentFormat::Numeric, "numeric"),
        (DocumentFormat::Alphanumeric, "alphanumeric"),
        (DocumentFormat::Ean8, "ean-8"),
        (DocumentFormat::Ean13, "ean-13"),
        (DocumentFormat::LinhaDigitavel, "linha-digitavel"),
        (DocumentFormat::CartaoCredito, "cartao-credito"),
    ] {
        assert_eq!(
            serde_json::to_string(&format).unwrap(),
            format!("\"{expected}\"")
        );
        assert_eq!(roundtrip(&format), format);
    }
}

#[test]
fn erro_e_resultado_valido_fazem_roundtrip_serde() {
    let error = ValidationError {
        code: ValidationErrorCode::InvalidCheckDigit,
        message: "CPF check digits are invalid".into(),
    };
    let json = serde_json::to_value(&error).unwrap();
    assert_eq!(
        json,
        serde_json::json!({
            "code": "INVALID_CHECK_DIGIT",
            "message": "CPF check digits are invalid"
        })
    );
    assert_eq!(roundtrip(&error), error);

    let valid = Valid {
        value: "12345678909".to_owned(),
        format: DocumentFormat::Numeric,
    };
    let json = serde_json::to_value(&valid).unwrap();
    assert_eq!(
        json,
        serde_json::json!({"value": "12345678909", "format": "numeric"})
    );
    assert_eq!(roundtrip(&valid), valid);
}

#[test]
fn registros_de_dados_fazem_roundtrip_serde() {
    let banco = br_validators::bancos::get_banco_por_codigo("001")
        .expect("banco")
        .clone();
    let decoded = roundtrip(&banco);
    let json = serde_json::to_value(&decoded).unwrap();
    assert_eq!(json["codigo"], "001");
    assert_eq!(json["nome"], "Banco do Brasil S.A.");
    let _: Banco = decoded;

    let municipio = br_validators::ibge::get_municipio_por_codigo(3550308)
        .expect("municipio")
        .clone();
    let decoded = roundtrip(&municipio);
    assert_eq!(serde_json::to_value(&decoded).unwrap()["uf"], "SP");
    let _: Municipio = decoded;

    let ncm = br_validators::ncm::get_ncm_por_codigo("01012100")
        .expect("ncm")
        .clone();
    let decoded = roundtrip(&ncm);
    assert_eq!(
        serde_json::to_value(&decoded).unwrap()["codigo"],
        "01012100"
    );
    let _: Ncm = decoded;
}

#[cfg(feature = "cep-online")]
#[test]
fn registro_online_de_cep_faz_roundtrip_serde() {
    let record = br_validators::cep_online::CepOnlineRecord {
        cep: "01001000".to_owned(),
        street: "Praça da Sé".to_owned(),
        complement: "lado ímpar".to_owned(),
        district: "Sé".to_owned(),
        city: "São Paulo".to_owned(),
        state: "SP".to_owned(),
        ibge: "3550308".to_owned(),
        ddd: "11".to_owned(),
        source: "viacep".to_owned(),
        cached: false,
    };
    assert_eq!(roundtrip(&record), record);
}
