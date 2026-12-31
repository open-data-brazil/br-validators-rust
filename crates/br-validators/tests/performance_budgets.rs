#![cfg(feature = "full")]

use std::time::{Duration, Instant};

#[test]
fn primeira_carga_dos_datasets_respeita_orcamento() {
    let start = Instant::now();
    let _ = br_validators::ncm::get_all_ncm();
    let ncm = start.elapsed();

    let start = Instant::now();
    let _ = br_validators::cep::get_cep_faixa_info("01310100");
    let cep = start.elapsed();

    println!("primeira carga: ncm={ncm:?} cep-faixas={cep:?}");
    assert!(ncm < Duration::from_secs(2), "primeira carga ncm: {ncm:?}");
    assert!(
        cep < Duration::from_secs(2),
        "primeira carga cep-faixas: {cep:?}"
    );
}

#[test]
fn validadores_e_detectacao_respeitam_orcamento() {
    let start = Instant::now();
    for _ in 0..1_000 {
        assert!(br_validators::validate_cpf("12345678909").is_ok());
        assert!(br_validators::validate_cnpj("12ABC34501DE35").is_ok());
    }
    let validators = start.elapsed();

    let start = Instant::now();
    for _ in 0..500 {
        let _ = br_validators::detect("123.456.789-09", &Default::default());
    }
    let detect = start.elapsed();

    println!("1000 validacoes: {validators:?}; 500 detect: {detect:?}");
    assert!(
        validators < Duration::from_secs(2),
        "validadores 1000x: {validators:?}"
    );
    assert!(detect < Duration::from_secs(2), "detect 500x: {detect:?}");
}
