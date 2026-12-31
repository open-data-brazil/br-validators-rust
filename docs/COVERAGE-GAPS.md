# Lacunas de cobertura dos dados

Os datasets embutidos são compartilhados com o projeto original
[open-data-brazil/br-validators](https://github.com/open-data-brazil/br-validators).
Lacunas de regra só podem ser fechadas com fonte oficial verificável — nunca com
valores estimados ou inventados. A lista detalhada por município/UF fica no índice
do projeto TypeScript (`docs/COVERAGE-GAPS.md`).

| Dataset | Escopo | Situação | Lacuna |
|---------|--------|----------|--------|
| **ISS municipal** | Por município (5.571 do IBGE) | **5.571/5.571** cobertos pela cascata (`get_iss_municipal_por_ibge` → `munic-ibge` → faixa LC 116); 500 no recorte principal (450 com alíquota oficial, 50 estimativa) e 5.071 no fallback MUNIC/IBGE | **5.121** municípios sem alíquota oficial verificada (5.071 MUNIC/IBGE + 50 estimativa) — falta citar legislação municipal |
| **RG (Registro Geral)** | Por UF (27 UFs) | 27 UFs validadas; 3 com dígito verificador oficial (SP, RJ, MG) | **24 UFs** só validam formato — nenhum algoritmo oficial de DV publicado |
| **CPF alfanumérico** | Nacional | Bloqueado | Especificação da RFB ainda não publicada |
| **Consulta online de CEP** | Nacional | Adapter online ViaCEP com contrato compartilhado (`docs/ONLINE-LOOKUP-CONTRACT.md`) | Fora do pacote offline; requer rede e opt-in explícito |

## Regras para contribuir

1. Cite a fonte oficial (legislação municipal, manual ou portal do órgão) no PR.
2. Adicione vetores dourados e rode `cargo test --workspace --all-features`.
3. Não altere `crates/br-validators/data/**` manualmente: use o `br-data-bot`
   ou o fluxo de seed documentado em `docs/DATA-SOURCE-MAINTENANCE.md`.
Decisões explícitas para manter linhas como `estimativa: true` (Olímpia/SP, Quissamã/RJ, Jundiaí/SP, Guarulhos/SP) estão em `docs/ISS-MUNICIPAL-DECISIONS.md`.

4. Use `get_iss_municipal_por_ibge` para o recorte oficial/estimativa e
   `lookup_iss_municipal_por_ibge` para a cascata completa; linhas sem lei
   municipal verificada mantêm `fonte: municip-ibge`/`estimativa` e o aviso.
