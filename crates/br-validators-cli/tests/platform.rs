use br_validators_cli::{args::Args, run};
use clap::Parser;
use serde_json::Value;

fn execute(args: &[&str]) -> br_validators_cli::output::Output {
    run(
        &Args::try_parse_from(std::iter::once("br-validators").chain(args.iter().copied()))
            .unwrap(),
    )
}
#[test]
fn plataforma_preserva_contratos_e_codigos() {
    for args in [
        vec!["detect", "12345678909"],
        vec!["sanitize", "cpf", " 123.456.789-09 "],
        vec!["mask", "cpf", "12345678909"],
        vec!["compare", "cpf", "123.456.789-09", "12345678909"],
        vec!["diff", "cpf", "123.456.789-09", "12345678909"],
        vec!["generate", "cpf", "--seed", "42"],
    ] {
        let mut json = args.clone();
        json.push("--json");
        let output = execute(&json);
        assert_eq!(output.exit_code, 0, "{json:?}: {output:?}");
        let value: Value = serde_json::from_str(&output.stdout.join("\n")).unwrap();
        assert!(value.is_object());
        let mut quiet = args;
        quiet.push("--quiet");
        assert!(execute(&quiet).stdout.is_empty());
    }
    for args in [
        vec!["detect", "!"],
        vec!["sanitize", "cpf", "!"],
        vec!["mask", "cpf", "!"],
        vec!["compare", "cpf", "1", "2"],
        vec!["diff", "cpf", "1", "2"],
    ] {
        assert_eq!(execute(&args).exit_code, 1, "{args:?}");
    }
    for command in ["sanitize", "mask", "compare", "diff", "generate", "batch"] {
        assert_eq!(execute(&[command, "unknown"]).exit_code, 2);
    }
    assert_eq!(execute(&["list"]).stdout.len(), 17);
    assert_eq!(
        execute(&["generate", "cpf", "--count", "2", "--seed", "42"])
            .stdout
            .len(),
        2
    );
}

#[test]
fn ajuda_e_versao_sao_comandos_validos() {
    for args in [vec![], vec!["help"], vec!["help", "cpf"]] {
        let output = execute(&args);
        assert_eq!(output.exit_code, 0, "{args:?}");
        assert!(output.stdout.join("\n").contains("Usage: br-validators"));
    }
    let version = execute(&["version"]);
    assert_eq!(version.exit_code, 0);
    assert_eq!(version.stdout.join(""), br_validators::VERSION);
}

#[test]
fn ajuda_por_comando_lista_acoes() {
    for (command, expected) in [
        ("cpf", "validate | format | strip"),
        ("cep", "faixa | online"),
        ("ibge", "lookup | list"),
        ("compare", "compare <type>"),
        ("generate", "generate <type>"),
    ] {
        let output = execute(&["help", command]);
        assert_eq!(output.exit_code, 0, "{command}: {output:?}");
        let text = output.stdout.join("\n");
        assert!(text.contains(command), "{command}: {text}");
        assert!(text.contains(expected), "{command}: {text}");
    }
    let unknown = execute(&["help", "does-not-exist"]);
    assert_eq!(unknown.exit_code, 2);
}

#[test]
fn ajuda_cobre_aliases_e_endpoint_online() {
    for (command, expected) in [
        ("cartao-credito", "detect | validate | format | strip"),
        ("titulo", "validate | format | strip"),
        ("nfe", "validate | parse | format | strip"),
        ("cep", "--endpoint"),
    ] {
        let output = execute(&["help", command]);
        assert_eq!(output.exit_code, 0, "{command}: {output:?}");
        assert!(output.stdout.join("\n").contains(expected), "{command}");
    }
}

#[test]
fn ajuda_cobre_todos_os_comandos_da_cli() {
    for command in [
        "cpf",
        "cnpj",
        "cep",
        "telefone",
        "cnh",
        "renavam",
        "titulo-eleitor",
        "processo-judicial",
        "rg",
        "nfe-chave",
        "brcode",
        "placa",
        "pis-pasep",
        "pix",
        "boleto",
        "cartao",
        "ean",
        "ie",
        "ibge",
        "bancos",
        "feriados",
        "inss",
        "irpf",
        "tse-municipios",
        "ddd",
        "nfe-cuf",
        "selic",
        "iss-municipal",
        "ptax",
        "cst",
        "csosn",
        "natureza-juridica",
        "nbs",
        "cest",
        "cnae",
        "cfop",
        "ncm",
        "cbo",
        "moedas",
        "paises-bacen",
        "incoterms",
        "portos",
        "aeroportos",
        "detect",
        "sanitize",
        "mask",
        "compare",
        "batch",
        "diff",
        "generate",
        "list",
        "version",
    ] {
        let output = execute(&["help", command]);
        assert_eq!(output.exit_code, 0, "{command}: {output:?}");
        assert!(output.stdout.join("\n").contains("Usage: br-validators"));
    }
}
