use std::{fs, path::Path};

fn visit(dir: &Path, files: &mut Vec<std::path::PathBuf>) {
    for entry in fs::read_dir(dir).expect("diretório de dados") {
        let path = entry.expect("entrada").path();
        if path.is_dir() {
            visit(&path, files);
        } else if path.extension().and_then(|ext| ext.to_str()) == Some("json") {
            files.push(path);
        }
    }
}

#[test]
fn dados_embutidos_estao_compactos_em_uma_linha() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
    let mut files = Vec::new();
    visit(&root, &mut files);
    assert!(
        files.len() > 70,
        "esperados datasets embutidos: {}",
        files.len()
    );
    for file in files {
        let bytes = fs::read(&file).expect("ler JSON");
        let text = std::str::from_utf8(&bytes).expect("UTF-8");
        assert!(
            text.ends_with('\n') && !text[..text.len() - 1].contains('\n'),
            "{} não está compacto (uma linha)",
            file.display()
        );
        assert!(
            !text.starts_with(' ') && !text.starts_with('\t'),
            "{} tem indentação inicial",
            file.display()
        );
        let _: serde_json::Value = serde_json::from_slice(&bytes).expect("JSON válido");
    }
}
