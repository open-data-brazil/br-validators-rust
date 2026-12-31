# Bateria de validação compartilhada

`cases.json` reúne casos executáveis que cobrem os mesmos pontos no port Rust e no
`@br-validators/core` (TypeScript): documentos, contato, fiscal/financeiro, APIs de
plataforma e datasets de referência. Cada caso declara a entrada, as opções e o
resultado esperado; os dois runners falham em caso de divergência e também em caso de
`kind` ou `subject` desconhecido.

## Executar no Rust

```bash
cargo test -p br-validators --all-features --test battery -- --nocapture
```

O teste `crates/br-validators/tests/battery.rs` lê `tools/battery/cases.json` e precisa da
feature `full` (datasets e `generate`).

## Executar no TypeScript

O clone em `reference/br-validators/` é somente leitura; construa o core em uma cópia
temporária, como em `tools/parity/README.md`:

```bash
work="$(mktemp -d)"
git -C reference/br-validators archive HEAD | tar -x -C "$work"
(
  cd "$work"
  pnpm --filter @br-validators/core install --frozen-lockfile
  pnpm --filter @br-validators/core build
)
node tools/battery/run.mjs "$work/packages/br-validators/dist/index.js"
```

## Tipos de caso

| `kind` | Campos usados | Verificação |
|--------|---------------|-------------|
| `validate` | `subject`, `input`, `opts` (`uf`) | `ok` e `value` canônico quando presente |
| `mask` | `subject`, `input`, `opts` (`uf`) | `ok` e `formatted` |
| `sanitize` | `subject`, `input`, `opts` (`uf`) | `ok` e `value` |
| `detect` | `input`, `opts` (`uf`) | `ok` e `type` |
| `compare` | `subject`, `input`, `other` | `equal` |
| `batch` | `subject`, `inputs`, `opts` | `total`, `valid`, `invalid` |
| `diff` | `subject`, `input`, `other`, `opts` | `changed` e nomes em `fields` |
| `generate` | `subject`, `opts` (`seed`, `format`, `uf`, `brand`) | documento gerado valida |
| `crc16` | `input` | `value` |
| `brcode-build` | `opts` (`pixKey`, `merchantName`, `merchantCity`, `amount`, `txid`) | `ok` e payload em `value` |
| `lookup` | `subject`, `input`, `opts` | `found` |
| `calc` | `subject`, `input`, `opts` | `found` e `value` (números com tolerância de 0,005) |

Datasets com janela móvel (SELIC e PTAX) usam consultas ao registro mais recente
(`selic-latest`, `ptax-ultimo`) e datas antigas nas negativas, para não quebrar a cada
atualização diária dos dados.
