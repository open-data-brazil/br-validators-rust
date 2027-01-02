use std::{fs, path::Path};

use serde_json::Value;

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("raiz do workspace")
}

fn read(relative: &str) -> String {
    fs::read_to_string(root().join(relative)).unwrap_or_else(|e| panic!("{relative}: {e}"))
}

#[test]
fn schemas_json_descrevem_os_envelopes_do_contrato() {
    let validation: Value =
        serde_json::from_str(&read("docs/schema/validation-result.schema.json"))
            .expect("schema de validação");
    let lookup: Value = serde_json::from_str(&read("docs/schema/lookup-result.schema.json"))
        .expect("schema lookup");
    let cep: Value = serde_json::from_str(&read("docs/schema/cep-online-record.schema.json"))
        .expect("schema cep online");

    let validation_codes = validation["oneOf"][1]["properties"]["code"]["enum"]
        .as_array()
        .expect("enum validation");
    assert_eq!(validation_codes.len(), 7);
    let lookup_codes = lookup["oneOf"][1]["properties"]["code"]["enum"]
        .as_array()
        .expect("enum lookup");
    assert_eq!(lookup_codes.len(), 3);

    assert_eq!(
        validation["$schema"],
        "https://json-schema.org/draft/2020-12/schema"
    );
    assert_eq!(validation_codes[0], "INVALID_LENGTH");
    assert_eq!(validation_codes[6], "UF_NOT_IMPLEMENTED");
    assert_eq!(lookup_codes[0], "NOT_FOUND");
    assert_eq!(lookup_codes[2], "INVALID_INPUT");
    assert!(cep["properties"]["cep"]["pattern"].is_string());
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    for schema in [
        "docs/schema/validation-result.schema.json",
        "docs/schema/lookup-result.schema.json",
        "docs/schema/cep-online-record.schema.json",
    ] {
        hasher.update(read(schema).as_bytes());
    }
    assert_eq!(
        format!("{:x}", hasher.finalize()),
        "cd632ff2a09c0e74e0a767718c270235ca44c72cf1c96f3f89180169178fd75c"
    );
    let required: Vec<&str> = cep["required"]
        .as_array()
        .expect("required")
        .iter()
        .map(|value| value.as_str().expect("string"))
        .collect();
    assert_eq!(
        required,
        [
            "cep",
            "street",
            "complement",
            "district",
            "city",
            "state",
            "ibge",
            "ddd",
            "source",
            "cached"
        ]
    );
}

#[test]
fn documentacao_de_contratos_e_codigos_esta_completa() {
    let json_contract = read("docs/JSON-CONTRACT.md");
    for item in [
        "docs/schema/validation-result.schema.json",
        "docs/schema/lookup-result.schema.json",
        "docs/schema/cep-online-record.schema.json",
        "038f3e8f91a0474ff144cc399c0389dbb72084cbd16acd6775ca9ad8054bfbf6",
    ] {
        assert!(json_contract.contains(item), "JSON-CONTRACT sem {item}");
    }
    let errors = read("docs/ERROR-CODES.md");
    for field in ["uf", "issuer", "tipo", "keyType", "inputKind", "brand"] {
        assert!(
            errors.contains(&format!("`{field}`")),
            "ERROR-CODES sem {field}"
        );
    }
    let online = read("docs/ONLINE-LOOKUP-CONTRACT.md");
    assert!(online.contains("br-validators cep online"));
    assert!(online.to_lowercase().contains("playground"));
    for doc in [
        "docs/CI-CONTRACT.md",
        "docs/JSON-CONTRACT.md",
        "docs/ONLINE-LOOKUP-CONTRACT.md",
        "docs/ERROR-CODES.md",
        "docs/COVERAGE-GAPS.md",
        "docs/ISS-MUNICIPAL-DECISIONS.md",
        "docs/schema/validation-result.schema.json",
        "docs/schema/lookup-result.schema.json",
        "docs/schema/cep-online-record.schema.json",
        "docs/schema/README.md",
        "tools/battery/cases.json",
    ] {
        assert!(root().join(doc).is_file(), "documento ausente: {doc}");
    }
}
