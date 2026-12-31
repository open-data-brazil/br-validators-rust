# Lacunas de cobertura dos dados

Os datasets embutidos são compartilhados com o projeto original
[open-data-brazil/br-validators](https://github.com/open-data-brazil/br-validators).
Lacunas só podem ser fechadas com fonte oficial verificável — nunca com valores
estimados ou inventados. Detalhes por município/UF ficam no índice do projeto
TypeScript (`docs/COVERAGE-GAPS.md`).

| Dataset | Escopo | Situação | Lacuna |
|---------|--------|----------|--------|
| **ISS municipal** | Por município (5.571 do IBGE) | 500 embutidos; 450 com alíquota oficial | **5.071** municípios sem linha; **50** linhas só com estimativa pela faixa da LC 116 |
| **RG (Registro Geral)** | Por UF (27 UFs) | 27 UFs validadas estruturalmente | **24 UFs** só validam formato — sem dígito verificador oficial publicado |
| **CPF alfanumérico** | Nacional | Bloqueado | Especificação da RFB ainda não publicada |
| **Consulta online de CEP** | Nacional | Fora do escopo offline | Planejada como adapter HTTP com cache (não embutida) |

## Regras para contribuir

1. Cite a fonte oficial (legislação municipal, manual ou portal do órgão) no PR.
2. Adicione vetores dourados e rode `cargo test --workspace --all-features`.
3. Não altere `crates/br-validators/data/**` manualmente: use o `br-data-bot`
   ou o fluxo de seed documentado em `docs/DATA-SOURCE-MAINTENANCE.md`.
4. Linhas de ISS sem lei municipal verificada devem manter `fonte: "estimativa"`
   e o aviso correspondente.
