# Catálogo de códigos de erro

Códigos estáveis compartilhados entre o port Rust (`br-validators`) e o
`@br-validators/core` (TypeScript). As mensagens (`message`) são em inglês e não
fazem parte do contrato; compare sempre por `code`.

## `ValidationErrorCode`

| Código | Significado |
|--------|-------------|
| `INVALID_LENGTH` | Entrada com comprimento inválido após normalização |
| `INVALID_CHARACTER` | Entrada contém caractere não permitido para o tipo |
| `INVALID_CHECK_DIGIT` | Dígito verificador não confere |
| `KNOWN_INVALID_PATTERN` | Padrão reconhecidamente inválido (ex.: todos os dígitos iguais ou DDD inexistente) |
| `UNSUPPORTED_FORMAT` | Formato ou tipo sem suporte para a operação |
| `EMPTY_INPUT` | Entrada vazia após remover espaços externos |
| `UF_NOT_IMPLEMENTED` | UF sem regra implementada para o validador |

## `LookupErrorCode`

| Código | Significado |
|--------|-------------|
| `NOT_FOUND` | Registro ausente no dataset embutido |
| `INVALID_FORMAT` | Chave de consulta com formato inválido |
| `INVALID_INPUT` | Chave de consulta vazia ou inválida |


## Campos de metadados de erro

Campos opcionais podem acompanhar `code`/`message` conforme o validador:
`uf` (validadores por UF), `issuer` e `tipo` (NIS/NIT/PIS), `keyType` (PIX),
`inputKind` (boleto), `brand` (cartão de crédito). `message` é texto em inglês para
humanos e nunca faz parte do contrato programático.

## Regras

- Novos códigos devem ser adicionados em Rust (`types/validation.rs` e
  `types/lookup.rs`) e em TypeScript (`types/validation-result.ts` e
  `types/lookup-result.ts`) na mesma alteração.
- Atualize este arquivo e os testes `error-codes`/`error_codes` dos dois repositórios.
- Não renomeie nem remova códigos sem uma mudança de versão maior.
