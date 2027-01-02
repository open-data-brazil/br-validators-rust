# Histórico de mudanças

Este arquivo registra as mudanças relevantes do projeto. O formato segue
[Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/) e o projeto usa
[Versionamento Semântico](https://semver.org/lang/pt-BR/).

## [Unreleased]

### Adicionado

- CLI `cep online` com `--timeout-ms` e `--retries`, documentação em `docs/CLI.md` e testes de timeout local.
- Cache do cliente online de CEP com capacidade máxima configurável (`with_cache_capacity`, padrão 1024, expulsão por expiração) e teste dedicado.
- Alvos de fuzz `mask` e `sanitize` (12 no total) e testes de help para todos os comandos documentados.
- `docs/schema/README.md`, hash combinado dos JSON Schemas bloqueado em testes e teste Python de sintaxe do hook `pre-push`.
- `compact_data` movido para `framework::compact` com teste de integração/idempotência (JSON compacto, hashes e bytes dos metadados atualizados sem reescrita desnecessária).
- `measure_features` inclui a feature `cep-online`; testes de help cobrem aliases (`cartao-credito`, `titulo`, `nfe`) e a opção `--endpoint`; testes de contrato JSON validam `$schema`/enums e superfícies CLI/playground do contrato online.
- CLI: comando `cep online <cep>` com `--endpoint` customizável e saída JSON de contrato, além de `help <comando>` com ações por tipo (`cpf`, `cep`, `ibge`, `compare`, etc.).
- Artefatos JSON Schema (`docs/schema/*.schema.json`), campos opcionais de erro documentados em `docs/ERROR-CODES.md`, teste de hash do catálogo compartilhado da bateria e teste de compactação de todos os JSONs embutidos.
- Teste Python de deriva do contrato de CI (`scripts/tests/test_ci_contract.py`) cobrindo `docs/CI-CONTRACT.md`, hook e workflows.
- Cliente online de CEP (`cep_online`, feature `cep-online`) com timeout, retentativas, cache TTL e contrato compartilhado (`docs/ONLINE-LOOKUP-CONTRACT.md`, `docs/JSON-CONTRACT.md`).
- Comando `help` na CLI e testes de round-trip `serde` (`tests/serde_contract.rs`).
- Documentação de lacunas (`docs/COVERAGE-GAPS.md`) e relatório de cobertura ISS pela cascata completa (5.571/5.571 municípios; teste dedicado).

### Mudado

- Dados JSON embutidos compactados pelo `br-data-bot compact` preservando ordem das chaves: 8,73 MB → 6,54 MB (−25%) com metadados/hashes atualizados.
- Alvos de fuzz ampliados para CPF, CNPJ, NF-e, PIX e telefone (10 alvos).

## [0.1.53] - 2026-12-31

### Dados

| Dataset | + | − | ~ | Capturado em |
|---------|---|---|---|--------------|
| Bacen STR Participants | 0 | 0 | 1 | 2026-12-31 |
| Bacen PTAX Fechamento | 10 | 10 | 0 | 2026-12-31 |
| Bacen SGS — Meta Selic (série 432) | 1 | 1 | 0 | 2026-12-31 |


## [0.1.52] - 2026-12-30

### Dados

| Dataset | + | − | ~ | Capturado em |
|---------|---|---|---|--------------|
| ANP — Levantamento de Preços de Combustíveis (LPC) | 2293 | 2339 | 0 | 2026-12-30 |
| Bacen PTAX Fechamento | 10 | 10 | 0 | 2026-12-30 |
| Bacen SGS — Meta Selic (série 432) | 1 | 1 | 0 | 2026-12-30 |


## [0.1.51] - 2026-12-29

### Dados

| Dataset | + | − | ~ | Capturado em |
|---------|---|---|---|--------------|
| Bacen PTAX Fechamento | 10 | 10 | 0 | 2026-12-29 |
| Bacen SGS — Meta Selic (série 432) | 1 | 1 | 0 | 2026-12-29 |


## [0.1.50] - 2026-12-28

### Dados

| Dataset | + | − | ~ | Capturado em |
|---------|---|---|---|--------------|
| Bacen PTAX Fechamento | 0 | 10 | 0 | 2026-12-28 |
| Bacen SGS — Meta Selic (série 432) | 1 | 1 | 0 | 2026-12-28 |


## [0.1.49] - 2026-12-27

### Dados

| Dataset | + | − | ~ | Capturado em |
|---------|---|---|---|--------------|
| Bacen SGS — Meta Selic (série 432) | 1 | 1 | 0 | 2026-12-27 |


## [0.1.48] - 2026-12-26

### Dados

| Dataset | + | − | ~ | Capturado em |
|---------|---|---|---|--------------|
| Bacen SGS — Meta Selic (série 432) | 1 | 1 | 0 | 2026-12-26 |


## [0.1.47] - 2026-12-25

### Dados

| Dataset | + | − | ~ | Capturado em |
|---------|---|---|---|--------------|
| Bacen PTAX Fechamento | 10 | 10 | 0 | 2026-12-25 |
| Bacen SGS — Meta Selic (série 432) | 1 | 1 | 0 | 2026-12-25 |


## [0.1.46] - 2026-12-24

### Dados

| Dataset | + | − | ~ | Capturado em |
|---------|---|---|---|--------------|
| Bacen STR Participants | 0 | 1 | 1 | 2026-12-24 |
| Bacen PTAX Fechamento | 10 | 10 | 0 | 2026-12-24 |
| Bacen SGS — Meta Selic (série 432) | 1 | 1 | 0 | 2026-12-24 |


## [0.1.45] - 2026-12-23

### Dados

| Dataset | + | − | ~ | Capturado em |
|---------|---|---|---|--------------|
| Bacen PTAX Fechamento | 10 | 10 | 0 | 2026-12-23 |
| Bacen SGS — Meta Selic (série 432) | 1 | 1 | 0 | 2026-12-23 |


## [0.1.44] - 2026-12-22

### Dados

| Dataset | + | − | ~ | Capturado em |
|---------|---|---|---|--------------|
| Bacen PTAX Fechamento | 10 | 10 | 0 | 2026-12-22 |
| Bacen SGS — Meta Selic (série 432) | 1 | 1 | 0 | 2026-12-22 |


## [0.1.43] - 2026-12-21

### Dados

| Dataset | + | − | ~ | Capturado em |
|---------|---|---|---|--------------|
| Bacen PTAX Fechamento | 0 | 10 | 0 | 2026-12-21 |
| Bacen SGS — Meta Selic (série 432) | 2 | 2 | 0 | 2026-12-21 |


## [0.1.42] - 2026-12-19

### Dados

| Dataset | + | − | ~ | Capturado em |
|---------|---|---|---|--------------|
| ANP — Levantamento de Preços de Combustíveis (LPC) | 2339 | 2394 | 0 | 2026-12-19 |
| Bacen PTAX Fechamento | 10 | 0 | 0 | 2026-12-19 |
| Bacen SGS — Meta Selic (série 432) | 1 | 1 | 0 | 2026-12-19 |


## [0.1.41] - 2026-12-18

### Dados

| Dataset | + | − | ~ | Capturado em |
|---------|---|---|---|--------------|
| Bacen STR Participants | 0 | 0 | 2 | 2026-12-18 |
| Bacen PTAX Fechamento | 10 | 10 | 0 | 2026-12-18 |
| Bacen SGS — Meta Selic (série 432) | 1 | 1 | 0 | 2026-12-18 |


## [0.1.40] - 2026-12-17

### Dados

| Dataset | + | − | ~ | Capturado em |
|---------|---|---|---|--------------|
| Bacen STR Participants | 0 | 0 | 1 | 2026-12-17 |
| Bacen PTAX Fechamento | 10 | 20 | 0 | 2026-12-17 |
| Bacen SGS — Meta Selic (série 432) | 2 | 2 | 0 | 2026-12-17 |


## [0.1.39] - 2026-12-15

### Dados

| Dataset | + | − | ~ | Capturado em |
|---------|---|---|---|--------------|
| Bacen PTAX Fechamento | 10 | 10 | 0 | 2026-12-15 |
| Bacen SGS — Meta Selic (série 432) | 1 | 1 | 0 | 2026-12-15 |


## [0.1.38] - 2026-12-14

### Dados

| Dataset | + | − | ~ | Capturado em |
|---------|---|---|---|--------------|
| Bacen PTAX Fechamento | 10 | 10 | 0 | 2026-12-14 |
| Bacen SGS — Meta Selic (série 432) | 1 | 1 | 0 | 2026-12-14 |


## [0.1.37] - 2026-12-13

### Dados

| Dataset | + | − | ~ | Capturado em |
|---------|---|---|---|--------------|
| Bacen SGS — Meta Selic (série 432) | 1 | 1 | 0 | 2026-12-13 |


## [0.1.36] - 2026-12-12

### Dados

| Dataset | + | − | ~ | Capturado em |
|---------|---|---|---|--------------|
| Bacen SGS — Meta Selic (série 432) | 1 | 1 | 0 | 2026-12-12 |


## [0.1.35] - 2026-12-11

### Dados

| Dataset | + | − | ~ | Capturado em |
|---------|---|---|---|--------------|
| ANP — Levantamento de Preços de Combustíveis (LPC) | 2394 | 2427 | 0 | 2026-12-11 |
| Bacen STR Participants | 0 | 0 | 1 | 2026-12-11 |
| Bacen PTAX Fechamento | 10 | 10 | 0 | 2026-12-11 |
| Bacen SGS — Meta Selic (série 432) | 1 | 1 | 0 | 2026-12-11 |


## [0.1.34] - 2026-12-10

### Dados

| Dataset | + | − | ~ | Capturado em |
|---------|---|---|---|--------------|
| Bacen STR Participants | 0 | 0 | 1 | 2026-12-10 |
| Bacen PTAX Fechamento | 10 | 10 | 0 | 2026-12-10 |
| Bacen SGS — Meta Selic (série 432) | 1 | 1 | 0 | 2026-12-10 |


## [0.1.33] - 2026-12-09

### Dados

| Dataset | + | − | ~ | Capturado em |
|---------|---|---|---|--------------|
| Bacen PTAX Fechamento | 20 | 10 | 0 | 2026-12-09 |
| Bacen SGS — Meta Selic (série 432) | 1 | 1 | 0 | 2026-12-09 |


## [0.1.32] - 2026-12-08

### Dados

| Dataset | + | − | ~ | Capturado em |
|---------|---|---|---|--------------|
| Bacen STR Participants | 1 | 0 | 0 | 2026-12-08 |
| Bacen PTAX Fechamento | 10 | 10 | 0 | 2026-12-08 |
| Bacen SGS — Meta Selic (série 432) | 1 | 1 | 0 | 2026-12-08 |


## [0.1.31] - 2026-12-07

### Dados

| Dataset | + | − | ~ | Capturado em |
|---------|---|---|---|--------------|
| Bacen STR Participants | 0 | 0 | 3 | 2026-12-07 |
| Bacen PTAX Fechamento | 0 | 10 | 0 | 2026-12-07 |
| Bacen SGS — Meta Selic (série 432) | 1 | 1 | 0 | 2026-12-07 |


## [0.1.30] - 2026-12-06

### Dados

| Dataset | + | − | ~ | Capturado em |
|---------|---|---|---|--------------|
| Bacen SGS — Meta Selic (série 432) | 1 | 1 | 0 | 2026-12-06 |


## [0.1.29] - 2026-12-05

### Dados

| Dataset | + | − | ~ | Capturado em |
|---------|---|---|---|--------------|
| Bacen PTAX Fechamento | 10 | 0 | 0 | 2026-12-05 |
| Bacen SGS — Meta Selic (série 432) | 1 | 1 | 0 | 2026-12-05 |


## [0.1.28] - 2026-12-04

### Dados

| Dataset | + | − | ~ | Capturado em |
|---------|---|---|---|--------------|
| Bacen STR Participants | 0 | 0 | 1 | 2026-12-04 |
| Bacen PTAX Fechamento | 20 | 30 | 0 | 2026-12-04 |
| Bacen SGS — Meta Selic (série 432) | 3 | 3 | 0 | 2026-12-04 |


## [0.1.27] - 2026-12-01

### Dados

| Dataset | + | − | ~ | Capturado em |
|---------|---|---|---|--------------|
| ISS municipal alíquotas — partial embed (capitals + top PIB) | 0 | 0 | 1 | 2026-12-01 |


## [0.1.26] - 2026-12-01

### Dados

| Dataset | + | − | ~ | Capturado em |
|---------|---|---|---|--------------|
| Bacen PTAX Fechamento | 20 | 10 | 0 | 2026-12-01 |
| Bacen SGS — Meta Selic (série 432) | 1 | 1 | 0 | 2026-12-01 |


## [0.1.25] - 2026-11-30

### Dados

| Dataset | + | − | ~ | Capturado em |
|---------|---|---|---|--------------|
| Bacen PTAX Fechamento | 0 | 10 | 0 | 2026-11-30 |
| Bacen SGS — Meta Selic (série 432) | 1 | 1 | 0 | 2026-11-30 |


## [0.1.24] - 2026-11-29

### Dados

| Dataset | + | − | ~ | Capturado em |
|---------|---|---|---|--------------|
| Bacen SGS — Meta Selic (série 432) | 1 | 1 | 0 | 2026-11-29 |


## [0.1.23] - 2026-11-28

### Dados

| Dataset | + | − | ~ | Capturado em |
|---------|---|---|---|--------------|
| Bacen PTAX Fechamento | 10 | 0 | 0 | 2026-11-28 |
| Bacen SGS — Meta Selic (série 432) | 1 | 1 | 0 | 2026-11-28 |


## [0.1.22] - 2026-11-27

### Dados

| Dataset | + | − | ~ | Capturado em |
|---------|---|---|---|--------------|
| Bacen PTAX Fechamento | 10 | 10 | 0 | 2026-11-27 |
| Bacen SGS — Meta Selic (série 432) | 1 | 1 | 0 | 2026-11-27 |


## [0.1.21] - 2026-11-26

### Dados

| Dataset | + | − | ~ | Capturado em |
|---------|---|---|---|--------------|
| Bacen PTAX Fechamento | 10 | 10 | 0 | 2026-11-26 |
| Bacen SGS — Meta Selic (série 432) | 1 | 1 | 0 | 2026-11-26 |


## [0.1.20] - 2026-11-25

### Dados

| Dataset | + | − | ~ | Capturado em |
|---------|---|---|---|--------------|
| Bacen PTAX Fechamento | 10 | 10 | 0 | 2026-11-25 |
| Bacen SGS — Meta Selic (série 432) | 2 | 2 | 0 | 2026-11-25 |


## [0.1.19] - 2026-11-24

### Dados

| Dataset | + | − | ~ | Capturado em |
|---------|---|---|---|--------------|
| Bacen STR Participants | 1 | 0 | 0 | 2026-11-24 |
| Bacen PTAX Fechamento | 10 | 10 | 0 | 2026-11-24 |


## [0.1.18] - 2026-11-23

### Dados

| Dataset | + | − | ~ | Capturado em |
|---------|---|---|---|--------------|
| Bacen STR Participants | 1 | 0 | 0 | 2026-11-23 |
| IBGE Localidades | 0 | 0 | 1 | 2026-11-23 |
| Bacen PTAX Fechamento | 0 | 10 | 0 | 2026-11-23 |
| Bacen SGS — Meta Selic (série 432) | 1 | 1 | 0 | 2026-11-23 |
| Anatel DDD Geographic Lookup | 0 | 0 | 2 | 2026-11-23 |


## [0.1.17] - 2026-11-22

### Dados

| Dataset | + | − | ~ | Capturado em |
|---------|---|---|---|--------------|
| Bacen SGS — Meta Selic (série 432) | 1 | 1 | 0 | 2026-11-22 |


## [0.1.16] - 2026-11-21

### Dados

| Dataset | + | − | ~ | Capturado em |
|---------|---|---|---|--------------|
| Bacen SGS — Meta Selic (série 432) | 1 | 1 | 0 | 2026-11-21 |


## [0.1.15] - 2026-11-20

### Dados

| Dataset | + | − | ~ | Capturado em |
|---------|---|---|---|--------------|
| Bacen PTAX Fechamento | 10 | 10 | 0 | 2026-11-20 |
| Bacen SGS — Meta Selic (série 432) | 1 | 1 | 0 | 2026-11-20 |


## [0.1.14] - 2026-11-19

### Dados

| Dataset | + | − | ~ | Capturado em |
|---------|---|---|---|--------------|
| Bacen PTAX Fechamento | 10 | 10 | 0 | 2026-11-19 |
| Bacen SGS — Meta Selic (série 432) | 1 | 1 | 0 | 2026-11-19 |


## [0.1.13] - 2026-11-18

### Dados

| Dataset | + | − | ~ | Capturado em |
|---------|---|---|---|--------------|
| Bacen STR Participants | 1 | 0 | 0 | 2026-11-18 |
| NCM — Nomenclatura Comum do Mercosul | 0 | 0 | 1 | 2026-11-18 |
| Bacen PTAX Fechamento | 10 | 10 | 0 | 2026-11-18 |
| Bacen SGS — Meta Selic (série 432) | 1 | 1 | 0 | 2026-11-18 |


## [0.1.12] - 2026-11-17

### Dados

| Dataset | + | − | ~ | Capturado em |
|---------|---|---|---|--------------|
| PNCP domain reference tables | 2 | 0 | 0 | 2026-11-17 |
| Bacen PTAX Fechamento | 10 | 10 | 0 | 2026-11-17 |
| Bacen SGS — Meta Selic (série 432) | 1 | 1 | 0 | 2026-11-17 |


## [0.1.11] - 2026-11-16

### Manutenção

- MSRV elevado para Rust 1.88.
- Dependências atualizadas: `ureq` 3.5, `reqwest` 0.13 e `zip` 9.6, além das transitivas.
- Release de macOS arm64 passa a ser compilada em runner Intel, evitando bloqueio por capacidade.

## [0.1.10] - 2026-11-16

### Dados

| Dataset | + | − | ~ | Capturado em |
|---------|---|---|---|--------------|
| Bacen STR Participants | 1 | 1 | 0 | 2026-11-16 |
| Bacen PTAX Fechamento | 0 | 10 | 0 | 2026-11-16 |
| Bacen SGS — Meta Selic (série 432) | 1 | 1 | 0 | 2026-11-16 |


## [0.1.9] - 2026-11-15

### Dados

| Dataset | + | − | ~ | Capturado em |
|---------|---|---|---|--------------|
| Bacen SGS — Meta Selic (série 432) | 1 | 1 | 0 | 2026-11-15 |


## [0.1.8] - 2026-11-14

### Dados

| Dataset | + | − | ~ | Capturado em |
|---------|---|---|---|--------------|
| Bacen PTAX Fechamento | 10 | 0 | 0 | 2026-11-14 |
| Bacen SGS — Meta Selic (série 432) | 1 | 1 | 0 | 2026-11-14 |


## [0.1.7] - 2026-11-13

### Dados

| Dataset | + | − | ~ | Capturado em |
|---------|---|---|---|--------------|
| Bacen STR Participants | 0 | 1 | 1 | 2026-11-13 |
| Bacen PTAX Fechamento | 10 | 10 | 0 | 2026-11-13 |
| Bacen SGS — Meta Selic (série 432) | 1 | 1 | 0 | 2026-11-13 |


## [0.1.6] - 2026-11-12

### Dados

| Dataset | + | − | ~ | Capturado em |
|---------|---|---|---|--------------|
| Bacen STR Participants | 1 | 0 | 0 | 2026-11-12 |
| Bacen PTAX Fechamento | 10 | 10 | 0 | 2026-11-12 |
| Bacen SGS — Meta Selic (série 432) | 1 | 1 | 0 | 2026-11-12 |


## [0.1.5] - 2026-11-11

### Dados

| Dataset | + | − | ~ | Capturado em |
|---------|---|---|---|--------------|
| Bacen STR Participants | 1 | 1 | 0 | 2026-11-11 |
| Bacen PTAX Fechamento | 10 | 10 | 0 | 2026-11-11 |
| Bacen SGS — Meta Selic (série 432) | 1 | 1 | 0 | 2026-11-11 |


## [0.1.4] - 2026-11-10

### Dados

| Dataset | + | − | ~ | Capturado em |
|---------|---|---|---|--------------|
| Bacen PTAX Fechamento | 0 | 10 | 0 | 2026-11-10 |
| Bacen SGS — Meta Selic (série 432) | 1 | 1 | 0 | 2026-11-10 |


## [0.1.3] - 2026-11-09

### Dados

| Dataset | + | − | ~ | Capturado em |
|---------|---|---|---|--------------|
| Bacen PTAX Fechamento | 20 | 10 | 0 | 2026-11-09 |
| Bacen SGS — Meta Selic (série 432) | 3 | 3 | 0 | 2026-11-09 |


## [0.1.2] - 2026-11-06

### Dados

| Dataset | + | − | ~ | Capturado em |
|---------|---|---|---|--------------|
| Bacen STR Participants | 1 | 0 | 0 | 2026-11-06 |
| Bacen PTAX Fechamento | 10 | 10 | 0 | 2026-11-06 |
| Bacen SGS — Meta Selic (série 432) | 1 | 1 | 0 | 2026-11-06 |


## [0.1.1] - 2026-11-05

### Dados

| Dataset | + | − | ~ | Capturado em |
|---------|---|---|---|--------------|
| CONFAZ CEST | 0 | 3 | 2 | 2026-11-05 |
| Bacen PTAX Fechamento | 10 | 10 | 0 | 2026-11-05 |
| Bacen SGS — Meta Selic (série 432) | 1 | 1 | 0 | 2026-11-05 |

