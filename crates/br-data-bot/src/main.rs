#![forbid(unsafe_code)]

mod import_seed;
mod measure_features;

use std::path::{Path, PathBuf};

use anyhow::{ensure, Result};
use br_data_bot::{
    framework::{
        drift,
        http::ReqwestHttp,
        runner::{refresh, RefreshOptions},
    },
    registry::fetchers,
};
use br_validators::schema::Agendamento;
use chrono::NaiveDate;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Lista os fetchers registrados.
    List,
    /// Conta os datasets com alterações de registros e arquivos modificados.
    Drift,
    /// Gera relatórios de frescor, alertas e histórico diário.
    Report {
        /// Relatório alternativo, como a saída de refresh --dry-run.
        #[arg(long)]
        from: Option<PathBuf>,
    },
    /// Empacota os dados e o catálogo com checksums reproduzíveis.
    Bundle {
        #[arg(long, default_value = "dist")]
        out: PathBuf,
    },
    /// Gera as notas da versão registrada no changelog.
    ReleaseNotes {
        #[arg(long)]
        tag: String,
    },
    /// Incrementa a versão compartilhada e registra as alterações de dados.
    Bump {
        #[arg(long, value_enum, default_value = "patch")]
        level: br_data_bot::publication::version::Level,
        #[arg(long)]
        write_changelog: bool,
    },
    /// Atualiza os dados a partir das fontes registradas.
    Refresh {
        /// Seleciona todos os datasets da execução periódica.
        #[arg(long, conflicts_with = "ids")]
        all: bool,
        /// IDs dos datasets a atualizar.
        ids: Vec<String>,
        /// Inclui fontes de atualização manual.
        #[arg(long)]
        include_manual: bool,
        /// Calcula as alterações sem gravar arquivos.
        #[arg(long)]
        dry_run: bool,
        /// Data de referência (AAAA-MM-DD).
        #[arg(long)]
        today: Option<NaiveDate>,
    },
    /// Importa os dados do checkout de referência.
    ImportSeed {
        /// Diretório que contém o checkout TypeScript.
        #[arg(long)]
        from: PathBuf,
    },
    /// Mede o tamanho de binário gerado por feature e gera data/bundle-sizes/feature-sizes.md.
    MeasureFeatures {
        /// Diretório de saída para a tabela de tamanhos.
        #[arg(long, default_value = "data/bundle-sizes")]
        out: PathBuf,
    },
    /// Reescreve os JSONs de dados em formato compacto e atualiza os metadados.
    Compact,
}

fn minify_json_bytes(raw: &[u8]) -> Result<Vec<u8>> {
    let mut out = Vec::with_capacity(raw.len());
    let mut in_string = false;
    let mut escaped = false;
    for &byte in raw {
        if in_string {
            out.push(byte);
            if escaped {
                escaped = false;
            } else if byte == b'\\' {
                escaped = true;
            } else if byte == b'"' {
                in_string = false;
            }
        } else {
            match byte {
                b'"' => {
                    in_string = true;
                    out.push(byte);
                }
                b' ' | b'\n' | b'\r' | b'\t' => {}
                _ => out.push(byte),
            }
        }
    }
    while out.last() == Some(&b'\n') {
        out.pop();
    }
    out.push(b'\n');
    let _: serde_json::Value = serde_json::from_slice(&out)?;
    Ok(out)
}

fn compact_data(repo: &Path) -> Result<()> {
    use br_data_bot::framework::json_writer::sha256;

    let data_root = repo.join("crates/br-validators/data");
    for entry in std::fs::read_dir(&data_root)? {
        let dir = entry?.path();
        let meta_path = dir.join("metadata.json");
        if !dir.is_dir() || !meta_path.exists() {
            continue;
        }
        let meta_raw = std::fs::read(&meta_path)?;
        let meta_value: serde_json::Value = serde_json::from_slice(&meta_raw)?;
        let mut meta_text = String::from_utf8(minify_json_bytes(&meta_raw)?)?;
        if let Some(arquivos) = meta_value
            .get("arquivos")
            .and_then(serde_json::Value::as_array)
        {
            for arquivo in arquivos {
                let Some(name) = arquivo
                    .get("path")
                    .and_then(serde_json::Value::as_str)
                    .map(str::to_owned)
                else {
                    continue;
                };
                let path = dir.join(&name);
                let raw = std::fs::read(&path)?;
                let minified = minify_json_bytes(&raw)?;
                let new_bytes = minified.len();
                let new_sha = sha256(&minified);
                let old_sha = arquivo
                    .get("sha256")
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or_default();
                let old_bytes = arquivo
                    .get("bytes")
                    .and_then(serde_json::Value::as_u64)
                    .unwrap_or_default();
                let pattern = format!("\"sha256\":\"{old_sha}\",\"bytes\":{old_bytes}");
                let replacement = format!("\"sha256\":\"{new_sha}\",\"bytes\":{new_bytes}");
                ensure!(
                    meta_text.contains(&pattern),
                    "{}: padrão de metadados não encontrado para {name}",
                    dir.display()
                );
                meta_text = meta_text.replacen(&pattern, &replacement, 1);
                if raw != minified {
                    std::fs::write(&path, &minified)?;
                }
            }
        }
        let meta_minified = minify_json_bytes(meta_text.as_bytes())?;
        if meta_raw != meta_minified {
            std::fs::write(&meta_path, &meta_minified)?;
        }
    }
    Ok(())
}

fn main() -> Result<()> {
    match Cli::parse().command {
        Command::List => {
            let mut fetchers = fetchers();
            fetchers.sort_by_key(|fetcher| fetcher.id());
            println!("id\tagendamento\tdependências\tnome");
            for fetcher in fetchers {
                let agendamento = match fetcher.agendamento() {
                    Agendamento::Diario => "diario",
                    Agendamento::Semanal => "semanal",
                    Agendamento::Derivado => "derivado",
                    Agendamento::Estatico => "estatico",
                    Agendamento::Manual => "manual",
                };
                let dependencias = if fetcher.depends_on().is_empty() {
                    "-".into()
                } else {
                    fetcher.depends_on().join(",")
                };
                println!(
                    "{}\t{agendamento}\t{dependencias}\t{}",
                    fetcher.id(),
                    fetcher.nome()
                );
            }
        }
        Command::Bump {
            level,
            write_changelog,
        } => {
            let version = br_data_bot::publication::version::bump(
                &std::env::current_dir()?,
                level,
                write_changelog,
            )?;
            br_data_bot::publication::version::emit_outputs(&version)?;
        }
        Command::ReleaseNotes { tag } => print!(
            "{}",
            br_data_bot::publication::release_notes::render(&std::env::current_dir()?, &tag)?
        ),
        Command::Bundle { out } => {
            br_data_bot::publication::bundle::run(&std::env::current_dir()?, &out)?
        }
        Command::Report { from } => {
            br_data_bot::publication::report::run_from(&std::env::current_dir()?, from.as_deref())?
        }
        Command::Drift => println!("changed={}", drift::changed(&std::env::current_dir()?)?),
        Command::ImportSeed { from } => import_seed::run(&from)?,
        Command::MeasureFeatures { out } => measure_features::run(&std::env::current_dir()?, &out)?,
        Command::Compact => compact_data(&std::env::current_dir()?)?,
        Command::Refresh {
            all: _,
            ids,
            include_manual,
            dry_run,
            today,
        } => {
            let repo = std::env::current_dir()?;
            let client = ReqwestHttp::new()?;
            let options = RefreshOptions {
                ids,
                include_manual,
                dry_run,
                today,
            };
            let report = refresh(
                &repo,
                &fetchers(),
                &client,
                &|key| std::env::var(key).ok(),
                &options,
            )?;
            println!("{}", serde_json::to_string_pretty(&report)?);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::minify_json_bytes;

    #[test]
    fn minifica_json_preservando_ordem_e_espacos_em_strings() {
        let raw = b"{\n  \"b\": \"x y\",\n  \"a\": [1, 2]\n}\n";
        assert_eq!(
            minify_json_bytes(raw).expect("json válido"),
            b"{\"b\":\"x y\",\"a\":[1,2]}\n"
        );
        let escaped = b"{\"texto\": \"a \\\" b \\\\ c\"}";
        assert_eq!(
            minify_json_bytes(escaped).expect("json válido"),
            b"{\"texto\":\"a \\\" b \\\\ c\"}\n"
        );
        assert!(minify_json_bytes(b"{invalid}").is_err());
    }
}
