//! Cliente online de CEP (`ViaCEP`) com timeout, retentativas e cache.
//!
//! Contrato compartilhado com o projeto TypeScript em `docs/ONLINE-LOOKUP-CONTRACT.md`.
//! Requer a feature `cep-online`.

use std::{
    collections::HashMap,
    fmt,
    sync::Mutex,
    time::{Duration, Instant},
};

use serde::{Deserialize, Serialize};

use crate::validate_cep;

/// Endpoint padrão (`ViaCEP`). O marcador `{cep}` é substituído pelos 8 dígitos.
pub const CEP_ONLINE_DEFAULT_ENDPOINT: &str = "https://viacep.com.br/ws/{cep}/json/";
/// Timeout padrão por tentativa.
pub const CEP_ONLINE_DEFAULT_TIMEOUT: Duration = Duration::from_secs(5);
/// Quantidade padrão de retentativas (total de 3 tentativas).
pub const CEP_ONLINE_DEFAULT_RETRIES: u32 = 2;
/// Espera inicial padrão entre tentativas (dobra a cada falha).
pub const CEP_ONLINE_DEFAULT_RETRY_DELAY: Duration = Duration::from_millis(200);
/// TTL padrão do cache em memória.
pub const CEP_ONLINE_DEFAULT_CACHE_TTL: Duration = Duration::from_secs(24 * 60 * 60);
/// Capacidade padrão do cache em memória (entradas).
pub const CEP_ONLINE_DEFAULT_CACHE_CAPACITY: usize = 1024;

/// Códigos estáveis de falha do cliente online de CEP.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CepOnlineErrorCode {
    /// CEP rejeitado pelo validador principal.
    InvalidCep,
    /// CEP não encontrado (HTTP 404 ou `{ "erro": true }`).
    NotFound,
    /// Tempo limite excedido.
    Timeout,
    /// Resposta HTTP não-2xx após retentativas.
    HttpError,
    /// Falha de transporte ou `fetch` indisponível.
    NetworkError,
    /// JSON inválido ou payload fora do contrato.
    InvalidResponse,
}

impl CepOnlineErrorCode {
    /// Identificador usado no contrato JSON compartilhado.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::InvalidCep => "INVALID_CEP",
            Self::NotFound => "NOT_FOUND",
            Self::Timeout => "TIMEOUT",
            Self::HttpError => "HTTP_ERROR",
            Self::NetworkError => "NETWORK_ERROR",
            Self::InvalidResponse => "INVALID_RESPONSE",
        }
    }
}

impl fmt::Display for CepOnlineErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Falha normalizada da consulta online de CEP.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CepOnlineError {
    /// Código estável do contrato.
    pub code: CepOnlineErrorCode,
    /// Mensagem descritiva.
    pub message: String,
}

impl fmt::Display for CepOnlineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for CepOnlineError {}

/// Registro normalizado de CEP retornado pelo provedor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CepOnlineRecord {
    /// CEP canônico (8 dígitos).
    pub cep: String,
    /// Logradouro.
    pub street: String,
    /// Complemento.
    pub complement: String,
    /// Bairro.
    pub district: String,
    /// Cidade.
    pub city: String,
    /// UF com duas letras maiúsculas.
    pub state: String,
    /// Código IBGE do município.
    pub ibge: String,
    /// DDD do telefone.
    pub ddd: String,
    /// Origem (`viacep` ou `custom`).
    pub source: String,
    /// Indica se a resposta veio do cache em memória.
    pub cached: bool,
}

#[derive(Debug, Clone)]
struct CacheEntry {
    expires_at: Instant,
    record: CepOnlineRecord,
}

/// Cliente síncrono de consulta online de CEP com cache em memória.
#[derive(Debug)]
pub struct CepOnlineClient {
    endpoint: String,
    timeout: Duration,
    retries: u32,
    retry_delay: Duration,
    cache_ttl: Duration,
    cache_capacity: usize,
    cache: Mutex<HashMap<String, CacheEntry>>,
}

impl Default for CepOnlineClient {
    fn default() -> Self {
        Self::new()
    }
}

impl CepOnlineClient {
    /// Cria um cliente com o endpoint `ViaCEP` padrão e opções padrão.
    pub fn new() -> Self {
        Self::with_endpoint(CEP_ONLINE_DEFAULT_ENDPOINT)
    }

    /// Cria um cliente com um endpoint personalizado contendo `{cep}`.
    #[must_use]
    pub fn with_endpoint(endpoint: impl Into<String>) -> Self {
        Self {
            endpoint: endpoint.into(),
            timeout: CEP_ONLINE_DEFAULT_TIMEOUT,
            retries: CEP_ONLINE_DEFAULT_RETRIES,
            retry_delay: CEP_ONLINE_DEFAULT_RETRY_DELAY,
            cache_ttl: CEP_ONLINE_DEFAULT_CACHE_TTL,
            cache_capacity: CEP_ONLINE_DEFAULT_CACHE_CAPACITY,
            cache: Mutex::new(HashMap::new()),
        }
    }

    /// Define o timeout por tentativa.
    #[must_use]
    pub const fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// Define a quantidade de retentativas e a espera inicial (backoff exponencial).
    #[must_use]
    pub const fn with_retries(mut self, retries: u32, retry_delay: Duration) -> Self {
        self.retries = retries;
        self.retry_delay = retry_delay;
        self
    }

    /// Define o TTL do cache; zero desativa o cache.
    #[must_use]
    pub const fn with_cache_ttl(mut self, cache_ttl: Duration) -> Self {
        self.cache_ttl = cache_ttl;
        self
    }

    /// Define a capacidade máxima do cache; zero desativa o cache.
    #[must_use]
    pub const fn with_cache_capacity(mut self, cache_capacity: usize) -> Self {
        self.cache_capacity = cache_capacity;
        self
    }

    /// Limpa o cache em memória.
    pub fn clear_cache(&self) {
        let mut cache = self
            .cache
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        cache.clear();
    }

    /// Monta a URL da consulta substituindo `{cep}` pelo CEP canônico.
    pub fn endpoint_for(&self, cep: &str) -> String {
        self.endpoint.replace("{cep}", cep)
    }

    /// Consulta um CEP no provedor online.
    ///
    /// # Errors
    ///
    /// Retorna [`CepOnlineErrorCode::InvalidCep`] para entrada inválida e os demais
    /// códigos do contrato para falhas de rede, timeout, HTTP ou payload.
    pub fn lookup(&self, raw_cep: &str) -> Result<CepOnlineRecord, CepOnlineError> {
        let validated = validate_cep(raw_cep).map_err(|error| CepOnlineError {
            code: CepOnlineErrorCode::InvalidCep,
            message: error.message.into_owned(),
        })?;
        let cep = validated.value.as_ref().to_owned();

        {
            let mut cache = self
                .cache
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if let Some(entry) = cache.get(&cep) {
                if entry.expires_at > Instant::now() {
                    let mut record = entry.record.clone();
                    record.cached = true;
                    return Ok(record);
                }
                cache.remove(&cep);
            }
        }

        let source = if self.endpoint == CEP_ONLINE_DEFAULT_ENDPOINT {
            "viacep"
        } else {
            "custom"
        };
        let url = self.endpoint_for(&cep);
        let agent = ureq::Agent::new_with_config(
            ureq::Agent::config_builder()
                .timeout_global(Some(self.timeout))
                .build(),
        );
        let max_attempts = self.retries.saturating_add(1);
        let mut last_error = CepOnlineError {
            code: CepOnlineErrorCode::NetworkError,
            message: "CEP provider request failed".into(),
        };
        for attempt in 1..=max_attempts {
            match self.attempt_once(&agent, &url, source) {
                AttemptOutcome::Success(record) => {
                    if !self.cache_ttl.is_zero() && self.cache_capacity > 0 {
                        let mut cache = self
                            .cache
                            .lock()
                            .unwrap_or_else(std::sync::PoisonError::into_inner);
                        if cache.len() >= self.cache_capacity && !cache.contains_key(&cep) {
                            if let Some(oldest) = cache
                                .iter()
                                .min_by_key(|(_, entry)| entry.expires_at)
                                .map(|(key, _)| key.clone())
                            {
                                cache.remove(&oldest);
                            }
                        }
                        cache.insert(
                            cep.clone(),
                            CacheEntry {
                                expires_at: Instant::now() + self.cache_ttl,
                                record: record.clone(),
                            },
                        );
                    }
                    return Ok(record);
                }
                AttemptOutcome::Fatal(error) => return Err(error),
                AttemptOutcome::Retry(error) => {
                    last_error = error;
                    if attempt < max_attempts {
                        let factor = 1_u32.checked_shl(attempt - 1).unwrap_or(u32::MAX);
                        std::thread::sleep(self.retry_delay.saturating_mul(factor));
                    }
                }
            }
        }
        Err(last_error)
    }

    fn attempt_once(&self, agent: &ureq::Agent, url: &str, source: &str) -> AttemptOutcome {
        let mut response = match agent.get(url).header("Accept", "application/json").call() {
            Ok(response) => response,
            Err(ureq::Error::StatusCode(404)) => {
                return AttemptOutcome::Fatal(CepOnlineError {
                    code: CepOnlineErrorCode::NotFound,
                    message: "CEP not found at provider".into(),
                });
            }
            Err(ureq::Error::StatusCode(status)) => {
                let error = CepOnlineError {
                    code: CepOnlineErrorCode::HttpError,
                    message: format!("CEP provider returned HTTP {status}"),
                };
                return if status == 429 || status >= 500 {
                    AttemptOutcome::Retry(error)
                } else {
                    AttemptOutcome::Fatal(error)
                };
            }
            Err(ureq::Error::Timeout(_)) => {
                return AttemptOutcome::Retry(CepOnlineError {
                    code: CepOnlineErrorCode::Timeout,
                    message: format!("CEP provider timed out after {:?}", self.timeout),
                });
            }
            Err(other) => {
                return AttemptOutcome::Retry(CepOnlineError {
                    code: CepOnlineErrorCode::NetworkError,
                    message: other.to_string(),
                });
            }
        };
        let body = match response.body_mut().read_to_string() {
            Ok(body) => body,
            Err(ureq::Error::Timeout(_)) => {
                return AttemptOutcome::Retry(CepOnlineError {
                    code: CepOnlineErrorCode::Timeout,
                    message: format!("CEP provider timed out after {:?}", self.timeout),
                });
            }
            Err(other) => {
                return AttemptOutcome::Retry(CepOnlineError {
                    code: CepOnlineErrorCode::NetworkError,
                    message: other.to_string(),
                });
            }
        };
        let payload: ViaCepPayload = match serde_json::from_str(&body) {
            Ok(payload) => payload,
            Err(_) => {
                return AttemptOutcome::Fatal(CepOnlineError {
                    code: CepOnlineErrorCode::InvalidResponse,
                    message: "CEP provider returned invalid JSON".into(),
                });
            }
        };
        if payload.erro.as_ref().is_some_and(is_error_flag) {
            return AttemptOutcome::Fatal(CepOnlineError {
                code: CepOnlineErrorCode::NotFound,
                message: "CEP not found".into(),
            });
        }
        match build_record(&payload, source) {
            Some(record) => AttemptOutcome::Success(record),
            None => AttemptOutcome::Fatal(CepOnlineError {
                code: CepOnlineErrorCode::InvalidResponse,
                message: "CEP provider returned an unexpected payload".into(),
            }),
        }
    }
}

enum AttemptOutcome {
    Success(CepOnlineRecord),
    Retry(CepOnlineError),
    Fatal(CepOnlineError),
}

#[derive(Debug, Deserialize)]
struct ViaCepPayload {
    cep: Option<String>,
    logradouro: Option<String>,
    complemento: Option<String>,
    bairro: Option<String>,
    localidade: Option<String>,
    uf: Option<String>,
    ibge: Option<String>,
    ddd: Option<String>,
    erro: Option<serde_json::Value>,
}

fn is_error_flag(value: &serde_json::Value) -> bool {
    value.as_bool() == Some(true) || value.as_str() == Some("true")
}

fn optional_field(value: Option<String>) -> String {
    value.unwrap_or_default()
}

fn build_record(payload: &ViaCepPayload, source: &str) -> Option<CepOnlineRecord> {
    let cep_raw = payload.cep.as_deref()?;
    let city = payload.localidade.clone()?;
    let state = payload.uf.as_deref()?;
    let validated = validate_cep(cep_raw).ok()?;
    if state.len() != 2 || !state.bytes().all(|byte| byte.is_ascii_alphabetic()) {
        return None;
    }
    Some(CepOnlineRecord {
        cep: validated.value.as_ref().to_owned(),
        street: optional_field(payload.logradouro.clone()),
        complement: optional_field(payload.complemento.clone()),
        district: optional_field(payload.bairro.clone()),
        city,
        state: state.to_ascii_uppercase(),
        ibge: optional_field(payload.ibge.clone()),
        ddd: optional_field(payload.ddd.clone()),
        source: source.to_owned(),
        cached: false,
    })
}
