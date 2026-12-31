#![cfg(feature = "full")]

use br_validators::{
    build_static_pix_brcode, compare, format_cnpj, mask, parse_brcode, validate_brcode,
    validate_cnpj, validate_cpf, BuildStaticPix, DocumentType, PlatformOptions,
};

#[test]
fn exemplos_de_validacao_e_formatacao_compilam_e_funcionam() {
    match validate_cnpj("12ABC34501DE35") {
        Ok(cnpj) => assert_eq!(cnpj.value, "12ABC34501DE35"),
        Err(error) => panic!("CNPJ inválido: {} {}", error.code, error.message),
    }

    assert_eq!(format_cnpj("12ABC34501DE35").unwrap(), "12.ABC.345/01DE-35");
    assert!(validate_cpf("12345678909").is_ok());
}

#[test]
fn exemplo_de_handler_web_compila_e_funciona() {
    fn parse_cpf_field(raw: &str) -> Result<String, String> {
        validate_cpf(raw)
            .map(|cpf| cpf.value.as_ref().to_owned())
            .map_err(|error| error.message.to_string())
    }

    assert_eq!(parse_cpf_field("123.456.789-09").unwrap(), "12345678909");
    assert!(parse_cpf_field("123.456.789-00").is_err());
}

#[test]
fn exemplo_de_plataforma_compila_e_funciona() {
    let eq = compare("123.456.789-09", "12345678909", DocumentType::Cpf);
    assert!(eq.equal);

    let m = mask(
        "12345678909",
        DocumentType::Cpf,
        &PlatformOptions::default(),
    );
    assert_eq!(m.unwrap(), "123.456.789-09");
}

#[test]
fn exemplo_de_brcode_compila_e_funciona() {
    let payload = build_static_pix_brcode(BuildStaticPix {
        chave: "pix@bcb.gov.br",
        nome: "Empresa Exemplo",
        cidade: "Brasilia",
        valor: Some("150.50"),
        txid: Some("FATURA123"),
    });

    let valid = validate_brcode(&payload).expect("BR Code estático válido");
    assert_eq!(valid.merchant_city, "BRASILIA");

    let parsed = parse_brcode(&payload).expect("Parse EMV TLV");
    assert_eq!(parsed.merchant_name, "Empresa Exemplo");
    assert_eq!(parsed.amount.as_deref(), Some("150.50"));
}

#[test]
fn exemplo_de_datasets_compila_e_funciona() {
    use br_validators::data::bancos::get_banco_por_codigo;
    use br_validators::data::ncm::get_ncm_por_codigo;
    use br_validators::data::ptax::get_ptax_ultimo_dia_util;

    let ncm = get_ncm_por_codigo("01012100");
    assert!(ncm.map(|row| &row.descricao).is_some());

    let banco = get_banco_por_codigo("001");
    assert_eq!(
        banco.map(|row| row.nome.as_str()),
        Some("Banco do Brasil S.A.")
    );

    if let Some(cotacao) = get_ptax_ultimo_dia_util("USD") {
        assert!(cotacao.cotacao_compra > 0.0);
        assert!(cotacao.cotacao_venda > 0.0);
    }
}

#[test]
fn exemplo_remote_compila() {
    #[allow(dead_code)]
    fn fetch_bancos() -> Result<(), Box<dyn std::error::Error>> {
        let client = br_validators::remote::RemoteClient::latest();
        let bancos: Vec<br_validators::schema::Banco> = client.fetch("bancos", "bancos.json")?;
        println!("Total de bancos baixados: {}", bancos.len());
        Ok(())
    }
}

#[test]
fn readme_nao_contem_identificadores_obsoletos() {
    let readme = include_str!("../../../README.md");
    for obsolete in [
        "validate_br_code",
        "parse_br_code",
        "BuildStaticPixOptions",
        "validate_ie_sp_produtor_rural",
        "formatado.formatted",
        "cpf.error",
    ] {
        assert!(
            !readme.contains(obsolete),
            "README contém API obsoleta: {obsolete}"
        );
    }
}
