#![cfg(feature = "full")]

use std::collections::{BTreeMap, BTreeSet};

use br_validators::{
    anp_combustiveis::{get_anp_precos_medios, AnpPrecosMediosQuery},
    boleto::validate_arrecadacao,
    build_static_pix_brcode, compute_crc16_ccitt, detect,
    generate::{
        generate, GeneratableCardBrand, GeneratableDocumentType, GenerateFormat, GenerateOptions,
    },
    ibpt::get_ibpt_carga_por_ncm_uf,
    inss::calcular_inss_mensal,
    irpf::calcular_irpf_mensal,
    mask, sanitize,
    simples_nacional::compute_simples_aliquota_efetiva,
    validate_boleto, validate_brcode, validate_cartao_credito, validate_cep, validate_cnh,
    validate_cnpj, validate_cpf, validate_ean, validate_ie_sp_rural, validate_inscricao_estadual,
    validate_nfe_chave, validate_nit, validate_pis_pasep, validate_pix_key, validate_placa,
    validate_processo_judicial, validate_renavam, validate_rg, validate_telefone,
    validate_titulo_eleitor, BuildStaticPix, DocumentType, PlatformOptions, Uf, Valid,
};
use serde_json::Value;

fn ok_with<T, E>(result: Result<T, E>, value: impl FnOnce(&T) -> &str) -> (bool, Option<String>) {
    match result {
        Ok(valid) => (true, Some(value(&valid).to_owned())),
        Err(_) => (false, None),
    }
}

fn ok_valid<T: AsRef<str>, E>(result: Result<Valid<T>, E>) -> (bool, Option<String>) {
    ok_with(result, |valid| valid.value.as_ref())
}

fn validate_subject(subject: &str, input: &str, uf: Option<Uf>) -> (bool, Option<String>) {
    let uf = || uf.expect("caso exige UF");
    match subject {
        "cpf" => ok_valid(validate_cpf(input)),
        "cnpj" => ok_valid(validate_cnpj(input)),
        "cep" => ok_valid(validate_cep(input)),
        "cnh" => ok_valid(validate_cnh(input)),
        "rg" => ok_with(validate_rg(input, uf()), |valid| valid.value.as_str()),
        "pis-pasep" => ok_valid(validate_pis_pasep(input)),
        "cnis" => ok_with(validate_nit(input), |valid| valid.value.as_str()),
        "titulo-eleitor" => ok_with(validate_titulo_eleitor(input), |valid| valid.value.as_str()),
        "processo-judicial" => ok_with(validate_processo_judicial(input), |valid| {
            valid.value.as_str()
        }),
        "renavam" => ok_valid(validate_renavam(input)),
        "placa" => ok_valid(validate_placa(input)),
        "telefone" => ok_with(validate_telefone(input), |valid| valid.value.as_str()),
        "nfe-chave" => ok_with(validate_nfe_chave(input), |valid| valid.value.as_str()),
        "inscricao-estadual" => ok_with(validate_inscricao_estadual(input, uf()), |valid| {
            valid.value.as_str()
        }),
        "inscricao-estadual-produtor-rural" => {
            ok_with(validate_ie_sp_rural(input), |valid| valid.value.as_str())
        }
        "pix" => ok_with(validate_pix_key(input), |valid| valid.value.as_str()),
        "brcode" => ok_with(validate_brcode(input), |valid| valid.value.as_str()),
        "boleto" => ok_with(validate_boleto(input), |valid| valid.as_str()),
        "boleto-arrecadacao" => ok_with(validate_arrecadacao(input), |valid| valid.value.as_str()),
        "cartao-credito" => ok_with(validate_cartao_credito(input), |valid| valid.value.as_str()),
        "ean" => ok_valid(validate_ean(input)),
        other => panic!("validador desconhecido: {other}"),
    }
}

fn opt_str<'a>(opts: &'a Value, key: &str) -> Option<&'a str> {
    opts.get(key).and_then(Value::as_str)
}

fn parse_uf(opts: &Value) -> Option<Uf> {
    opt_str(opts, "uf").map(|uf| uf.parse().expect("UF válida"))
}

fn lookup(subject: &str, input: &str, opts: &Value) -> bool {
    match subject {
        "ibge-municipio" => {
            br_validators::ibge::get_municipio_por_codigo(input.parse::<i64>().unwrap()).is_some()
        }
        "banco-codigo" => br_validators::bancos::get_banco_por_codigo(input).is_some(),
        "banco-ispb" => br_validators::bancos::get_banco_por_ispb(input).is_some(),
        "aeroporto-iata" => br_validators::aeroportos::get_aeroporto_por_iata(input).is_some(),
        "porto-codigo" => br_validators::portos::get_porto_por_codigo(input).is_some(),
        "tse-codigo" => {
            br_validators::tse_municipios::get_municipio_ibge_por_codigo_tse(input).is_some()
        }
        "ddd" => br_validators::telefone::get_ddd_info(input).is_some(),
        "cnae" => br_validators::cnaes::get_cnae_por_codigo(input).is_some(),
        "cfop" => br_validators::cfop::get_cfop_por_codigo(input).is_some(),
        "cst-icms" => br_validators::cst::get_cst_icms_por_codigo(input).is_some(),
        "csosn" => br_validators::csosn::get_csosn_por_codigo(input).is_some(),
        "lc116" => br_validators::lc116::get_lc116_por_codigo(input).is_some(),
        "esocial-categoria" => {
            br_validators::esocial::get_esocial_categoria_por_codigo(input).is_some()
        }
        "esocial-rubrica" => {
            br_validators::esocial::get_esocial_rubrica_por_codigo(input).is_some()
        }
        "ncm" => br_validators::ncm::get_ncm_por_codigo(input).is_some(),
        "natureza-juridica" => {
            br_validators::natureza_juridica::get_natureza_juridica_por_codigo(input).is_some()
        }
        "nbs" => br_validators::nbs::get_nbs_por_codigo(input).is_some(),
        "cest" => br_validators::cest::get_cest_por_codigo(input).is_some(),
        "moeda" => br_validators::moedas::get_moeda_por_codigo(input).is_some(),
        "pais-bacen" => br_validators::paises_bacen::get_pais_por_codigo_bacen(input).is_some(),
        "nfe-cuf" => br_validators::nfe_cuf::get_cuf_por_codigo(input).is_some(),
        "incoterm" => br_validators::incoterms::get_incoterm_por_codigo(input).is_some(),
        "cbo" => br_validators::cbo::get_cbo_por_codigo(input).is_some(),
        "cnpj-motivo" => {
            br_validators::cnpj_motivos::get_motivo_situacao_cadastral_por_codigo(input).is_some()
        }
        "cep-faixa" => br_validators::cep::get_cep_faixa_info(input).is_some(),
        "iss-municipal" => {
            br_validators::iss_municipal::get_iss_municipal_por_ibge(input.parse::<i64>().unwrap())
                .is_some()
        }
        "selic-data" => br_validators::selic::get_selic_meta_por_data(input).is_some(),
        "selic-latest" => br_validators::selic::get_selic_meta().is_some(),
        "ptax-cotacao" => {
            br_validators::ptax::get_ptax_cotacao(input, opt_str(opts, "data")).is_some()
        }
        "ptax-ultimo" => br_validators::ptax::get_ptax_ultimo_dia_util(input).is_some(),
        "anp" => get_anp_precos_medios(AnpPrecosMediosQuery {
            uf: opt_str(opts, "uf").unwrap(),
            municipio: opt_str(opts, "municipio").unwrap(),
            produto: opt_str(opts, "produto").unwrap(),
            semana_inicio: None,
        })
        .is_some(),
        "simples-anexo" => br_validators::simples_nacional::get_simples_anexo(input).is_some(),
        "pncp-modalidade" => {
            br_validators::pncp_reference::get_pncp_modalidade_por_id(input).is_some()
        }
        "transparencia-endpoint" => {
            br_validators::transparencia_snapshots::get_transparencia_endpoint_por_id(input)
                .is_some()
        }
        "feriado" => br_validators::feriados::is_feriado_nacional(input),
        "ibpt" => get_ibpt_carga_por_ncm_uf(input, opt_str(opts, "uf").unwrap(), None).is_some(),
        other => panic!("lookup desconhecido: {other}"),
    }
}

enum CalcValue {
    Number(f64),
    Text(String),
}

fn calc(subject: &str, input: &str, opts: &Value) -> (bool, Option<CalcValue>) {
    match subject {
        "irpf" => {
            let base = opts["base"].as_f64().unwrap();
            let ano = opts["ano"].as_u64().map(|ano| ano as u32);
            match calcular_irpf_mensal((base * 100.0).round() as i64, ano) {
                Some(result) => (true, Some(CalcValue::Number(result.imposto as f64 / 100.0))),
                None => (false, None),
            }
        }
        "inss" => {
            let salario = opts["salario"].as_f64().unwrap();
            let ano = opts["ano"].as_u64().map(|ano| ano as u32);
            match calcular_inss_mensal((salario * 100.0).round() as i64, ano) {
                Some(result) => (
                    true,
                    Some(CalcValue::Number(result.contribuicao as f64 / 100.0)),
                ),
                None => (false, None),
            }
        }
        "simples-aliquota" => {
            let anexo = opt_str(opts, "anexo").unwrap();
            let receita = opts["receita"].as_f64().unwrap();
            match compute_simples_aliquota_efetiva(anexo, (receita * 100.0).round() as i64) {
                Some(value) => (true, Some(CalcValue::Number(value))),
                None => (false, None),
            }
        }
        "proximo-dia-util" => (
            true,
            Some(CalcValue::Text(
                br_validators::feriados::get_proximo_dia_util(input),
            )),
        ),
        other => panic!("calc desconhecido: {other}"),
    }
}

fn actual_for(case: &Value) -> Value {
    use serde_json::json;

    let kind = case["kind"].as_str().unwrap();
    let subject = case["subject"].as_str().unwrap_or("");
    let input = case["input"].as_str().unwrap_or("");
    let opts = &case["opts"];
    match kind {
        "validate" => {
            let (ok, value) = validate_subject(subject, input, parse_uf(opts));
            json!({ "ok": ok, "value": value })
        }
        "mask" => {
            let ty: DocumentType = subject.parse().unwrap();
            let result = mask(input, ty, &PlatformOptions { uf: parse_uf(opts) });
            match result {
                Ok(formatted) => json!({ "ok": true, "formatted": formatted }),
                Err(_) => json!({ "ok": false }),
            }
        }
        "sanitize" => {
            let ty: DocumentType = subject.parse().unwrap();
            match sanitize(input, ty, &PlatformOptions { uf: parse_uf(opts) }) {
                Ok(fix) => json!({ "ok": true, "value": fix.value }),
                Err(_) => json!({ "ok": false }),
            }
        }
        "detect" => {
            let result = detect(input, &PlatformOptions { uf: parse_uf(opts) });
            match result {
                Ok(valid) => json!({ "ok": true, "type": valid.ty.as_str() }),
                Err(error) => json!({
                    "ok": false,
                    "type": error.ty.map_or("unknown", |ty| ty.as_str())
                }),
            }
        }
        "compare" => {
            let ty: DocumentType = subject.parse().unwrap();
            let other = case["other"].as_str().unwrap();
            json!({ "equal": br_validators::compare(input, other, ty).equal })
        }
        "batch" => {
            let ty: DocumentType = subject.parse().unwrap();
            let inputs: Vec<&str> = case["inputs"]
                .as_array()
                .unwrap()
                .iter()
                .map(|value| value.as_str().unwrap())
                .collect();
            let result = br_validators::batch(inputs, ty, &PlatformOptions { uf: parse_uf(opts) });
            json!({
                "total": result.summary.total,
                "valid": result.summary.valid,
                "invalid": result.summary.invalid
            })
        }
        "diff" => {
            let ty: DocumentType = subject.parse().unwrap();
            let other = case["other"].as_str().unwrap();
            let result = br_validators::diff::diff_with_options(
                input,
                other,
                ty,
                &PlatformOptions { uf: parse_uf(opts) },
            );
            let fields: Vec<&str> = result.fields.iter().map(|field| field.field).collect();
            json!({ "changed": result.changed, "fields": fields })
        }
        "generate" => {
            let ty: GeneratableDocumentType = subject.parse().unwrap();
            let mut options = GenerateOptions {
                seed: opts["seed"].as_u64(),
                ..GenerateOptions::default()
            };
            if let Some(format) = opt_str(opts, "format") {
                options.format = Some(format.parse::<GenerateFormat>().unwrap());
            }
            options.uf = parse_uf(opts);
            if let Some(brand) = opt_str(opts, "brand") {
                options.brand = Some(brand.parse::<GeneratableCardBrand>().unwrap());
            }
            let generated = generate(ty, &options).unwrap();
            let (ok, _) = validate_subject(subject, &generated, options.uf);
            json!({ "ok": ok })
        }
        "crc16" => json!({ "value": compute_crc16_ccitt(input) }),
        "brcode-build" => {
            let payload = build_static_pix_brcode(BuildStaticPix {
                chave: opt_str(opts, "pixKey").unwrap(),
                nome: opt_str(opts, "merchantName").unwrap(),
                cidade: opt_str(opts, "merchantCity").unwrap(),
                valor: opt_str(opts, "amount"),
                txid: opt_str(opts, "txid"),
            });
            match validate_brcode(&payload) {
                Ok(valid) => json!({ "ok": true, "value": valid.value.as_str() }),
                Err(_) => json!({ "ok": false }),
            }
        }
        "lookup" => json!({ "found": lookup(subject, input, opts) }),
        "calc" => {
            let (found, value) = calc(subject, input, opts);
            match value {
                Some(CalcValue::Number(number)) => json!({ "found": found, "value": number }),
                Some(CalcValue::Text(text)) => json!({ "found": found, "value": text }),
                None => json!({ "found": found }),
            }
        }
        other => panic!("kind desconhecido: {other}"),
    }
}

fn verify(case: &Value, actual: &Value) -> Vec<String> {
    let expect = &case["expect"];
    let mut problems = Vec::new();
    let mut eq = |field: &str, expected: &Value, got: &Value| {
        if expected != got {
            problems.push(format!("{field}: esperado {expected}, obtido {got}"));
        }
    };
    match case["kind"].as_str().unwrap() {
        "validate" | "sanitize" => {
            eq("ok", &expect["ok"], &actual["ok"]);
            if !expect["value"].is_null() {
                eq("value", &expect["value"], &actual["value"]);
            }
        }
        "mask" => {
            eq("ok", &expect["ok"], &actual["ok"]);
            if !expect["formatted"].is_null() {
                eq("formatted", &expect["formatted"], &actual["formatted"]);
            }
        }
        "detect" => {
            eq("ok", &expect["ok"], &actual["ok"]);
            eq("type", &expect["type"], &actual["type"]);
        }
        "compare" => eq("equal", &expect["equal"], &actual["equal"]),
        "batch" => {
            eq("total", &expect["total"], &actual["total"]);
            eq("valid", &expect["valid"], &actual["valid"]);
            eq("invalid", &expect["invalid"], &actual["invalid"]);
        }
        "diff" => {
            eq("changed", &expect["changed"], &actual["changed"]);
            eq("fields", &expect["fields"], &actual["fields"]);
        }
        "generate" => eq("ok", &expect["ok"], &actual["ok"]),
        "crc16" => eq("value", &expect["value"], &actual["value"]),
        "brcode-build" => {
            eq("ok", &expect["ok"], &actual["ok"]);
            if !expect["value"].is_null() {
                eq("value", &expect["value"], &actual["value"]);
            }
        }
        "lookup" => eq("found", &expect["found"], &actual["found"]),
        "calc" => {
            eq("found", &expect["found"], &actual["found"]);
            if let Some(expected) = expect["value"].as_f64() {
                let ok = actual["value"]
                    .as_f64()
                    .is_some_and(|got| (got - expected).abs() <= 0.005);
                if !ok {
                    problems.push(format!(
                        "value: esperado {expected}, obtido {}",
                        actual["value"]
                    ));
                }
            } else if !expect["value"].is_null() {
                eq("value", &expect["value"], &actual["value"]);
            }
        }
        other => panic!("kind desconhecido: {other}"),
    }
    problems
}

#[test]
fn bateria_cobre_todas_as_categorias_com_paridade() {
    let catalog: Value =
        serde_json::from_str(include_str!("../../../tools/battery/cases.json")).unwrap();
    let cases = catalog["cases"].as_array().unwrap();
    let mut ids = BTreeSet::new();
    let mut categories: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    let mut failures = Vec::new();

    for case in cases {
        let id = case["id"].as_str().expect("id");
        assert!(ids.insert(id.to_owned()), "id duplicado: {id}");
        let category = case["category"].as_str().expect("category");
        let count = categories.entry(category.to_owned()).or_default();
        count.0 += 1;
        let actual = actual_for(case);
        let problems = verify(case, &actual);
        if !problems.is_empty() {
            count.1 += 1;
            failures.push(format!("{id}: {}", problems.join("; ")));
        }
    }

    for (category, (total, failed)) in &categories {
        println!("{category}: {}/{} ok", total - failed, total);
    }
    println!(
        "bateria Rust: {} casos, {} categorias, {} falhas",
        cases.len(),
        categories.len(),
        failures.len()
    );
    assert!(failures.is_empty(), "falhas:\n{}", failures.join("\n"));
    let expected_categories: BTreeSet<&str> = [
        "documents",
        "contact",
        "fiscal-financial",
        "platform",
        "datasets",
    ]
    .into_iter()
    .collect();
    assert_eq!(
        categories
            .keys()
            .map(String::as_str)
            .collect::<BTreeSet<_>>(),
        expected_categories
    );
    assert!(cases.len() >= 200);
}

#[test]
fn catalogo_compartilhado_tem_hash_esperado() {
    use sha2::{Digest, Sha256};
    let raw = include_bytes!("../../../tools/battery/cases.json");
    let normalized = String::from_utf8_lossy(raw).replace("\r\n", "\n");
    let digest = format!("{:x}", Sha256::digest(normalized.as_bytes()));
    assert_eq!(
        digest,
        "038f3e8f91a0474ff144cc399c0389dbb72084cbd16acd6775ca9ad8054bfbf6"
    );
}
