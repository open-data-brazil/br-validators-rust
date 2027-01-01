//! Compactação dos JSONs embutidos preservando ordem das chaves e strings.

use std::path::Path;

use anyhow::{ensure, Result};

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

pub fn compact_data(repo: &Path) -> Result<()> {
    use crate::framework::json_writer::sha256;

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

#[cfg(test)]
mod tests {
    use super::{compact_data, minify_json_bytes};
    use anyhow::Result;
    use std::fs;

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

    #[test]
    fn compacta_dados_e_metadados_de_forma_idempotente() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let data_dir = dir.path().join("crates/br-validators/data/demo");
        fs::create_dir_all(&data_dir)?;
        let data_path = data_dir.join("dados.json");
        fs::write(&data_path, "{\n  \"b\": [1, 2],\n  \"a\": \"x\"\n}\n")?;
        let meta_path = data_dir.join("metadata.json");
        fs::write(
            &meta_path,
            r#"{
  "id": "demo",
  "arquivos": [
    {"path": "dados.json", "sha256": "dead", "bytes": 999}
  ],
  "capturadoEm": "2027-01-01"
}
"#,
        )?;

        compact_data(dir.path())?;
        let compacted = fs::read(&data_path)?;
        assert_eq!(compacted, b"{\"b\":[1,2],\"a\":\"x\"}\n");
        let meta_after: serde_json::Value = serde_json::from_slice(&fs::read(&meta_path)?)?;
        assert_eq!(meta_after["arquivos"][0]["bytes"], compacted.len() as u64);
        let expected_sha = crate::framework::json_writer::sha256(&compacted);
        assert_eq!(meta_after["arquivos"][0]["sha256"], expected_sha.as_str());

        let meta_before_second = fs::read(&meta_path)?;
        compact_data(dir.path())?;
        assert_eq!(fs::read(&data_path)?, compacted);
        assert_eq!(fs::read(&meta_path)?, meta_before_second);
        Ok(())
    }
}
