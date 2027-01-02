# CLI — `br-validators`

Instale com `cargo install --git https://github.com/open-data-brazil/br-validators-rust.git br-validators-cli`
ou baixe os binários dos GitHub Releases. Saída JSON com `--json`, somente exit code com `--quiet`,
metadados de dataset com `--verbose`, leitura de arquivo/stdin com `--file`.

## Comandos

| Comando | Ações |
|---------|-------|
| `list` | Lista os tipos de documento suportados |
| `help [comando]` | Ajuda geral ou ações de um comando (`cpf`, `cep`, `ibge`, etc.) |
| `version` | Versão da biblioteca |
| documentos (`cpf`, `cnpj`, `cep`, `telefone`, `cnh`, `renavam`, `titulo-eleitor`, `processo-judicial`, `rg`, `nfe-chave`, `brcode`, `placa`, `pis-pasep`, `pix`, `boleto`, `cartao`, `ean`, `ie`) | `validate`, `format`, `strip` + ações específicas (`parse`, `detect`, `convert`) |
| `cep faixa <prefixo>` | Consulta offline de faixa CNEFE |
| `cep online <cep>` | Consulta online ViaCEP/contrato (`--endpoint`, `--timeout-ms`, `--retries`, `--json`) |
| `detect`, `sanitize`, `mask`, `compare`, `batch`, `diff`, `generate` | APIs de plataforma |
| `ibge`, `bancos`, `ddd`, `tse-municipios`, `nfe-cuf`, `ptax`, `selic`, `feriados`, `inss`, `irpf`, `cst`, `iss-municipal` e referências (`ncm`, `cfop`, `cnae`, `cbo`, `moedas`, `paises-bacen`, `incoterms`, `portos`, `aeroportos`, `natureza-juridica`, `nbs`, `cest`, `csosn`) | `lookup`, `list`, `search`/`validate` quando aplicável |

## Exemplos

```bash
br-validators cnpj validate 12ABC34501DE35 --json
br-validators ie validate 110042490114 --uf SP --json
br-validators cep online 01001-000 --json
br-validators help cep
```

Contratos de erro/JSON: [ERROR-CODES.md](ERROR-CODES.md) · [JSON-CONTRACT.md](JSON-CONTRACT.md) ·
[ONLINE-LOOKUP-CONTRACT.md](ONLINE-LOOKUP-CONTRACT.md).
