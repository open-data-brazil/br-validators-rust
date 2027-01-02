#![cfg(feature = "cep-online")]

use std::{
    io::{Read, Write},
    net::TcpListener,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    thread,
    time::Duration,
};

use br_validators::cep_online::{
    CepOnlineClient, CepOnlineErrorCode, CEP_ONLINE_DEFAULT_CACHE_TTL, CEP_ONLINE_DEFAULT_ENDPOINT,
    CEP_ONLINE_DEFAULT_RETRIES, CEP_ONLINE_DEFAULT_RETRY_DELAY, CEP_ONLINE_DEFAULT_TIMEOUT,
};

#[derive(Clone)]
struct Reply {
    status: u16,
    body: String,
    delay_ms: u64,
}

struct TestServer {
    port: u16,
    paths: Arc<Mutex<Vec<String>>>,
    running: Arc<AtomicBool>,
    handle: Option<thread::JoinHandle<()>>,
}

impl TestServer {
    fn start(replies: Vec<Reply>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        listener.set_nonblocking(true).expect("nonblocking");
        let port = listener.local_addr().expect("addr").port();
        let paths = Arc::new(Mutex::new(Vec::new()));
        let running = Arc::new(AtomicBool::new(true));
        let paths_clone = Arc::clone(&paths);
        let running_clone = Arc::clone(&running);
        let handle = thread::spawn(move || {
            while running_clone.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((mut stream, _)) => {
                        let _ = stream.set_nonblocking(false);
                        let mut buf = Vec::new();
                        let mut chunk = [0_u8; 1024];
                        while !buf.windows(4).any(|window| window == b"\r\n\r\n") {
                            match stream.read(&mut chunk) {
                                Ok(0) | Err(_) => break,
                                Ok(n) => buf.extend_from_slice(&chunk[..n]),
                            }
                        }
                        let request = String::from_utf8_lossy(&buf);
                        let path = request.split_whitespace().nth(1).unwrap_or("").to_owned();
                        let index = {
                            let mut guard = paths_clone.lock().expect("paths");
                            guard.push(path);
                            guard.len() - 1
                        };
                        let reply = replies
                            .get(index)
                            .or_else(|| replies.last())
                            .cloned()
                            .unwrap_or(Reply {
                                status: 200,
                                body: String::new(),
                                delay_ms: 0,
                            });
                        if reply.delay_ms > 0 {
                            thread::sleep(Duration::from_millis(reply.delay_ms));
                        }
                        let reason = match reply.status {
                            200 => "OK",
                            404 => "Not Found",
                            429 => "Too Many Requests",
                            500 => "Internal Server Error",
                            503 => "Service Unavailable",
                            _ => "Bad Request",
                        };
                        let response = format!(
                            "HTTP/1.1 {} {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                            reply.status,
                            reason,
                            reply.body.len()
                        );
                        let _ = stream.write_all(response.as_bytes());
                        let _ = stream.write_all(reply.body.as_bytes());
                        let _ = stream.flush();
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(2));
                    }
                    Err(_) => break,
                }
            }
        });
        Self {
            port,
            paths,
            running,
            handle: Some(handle),
        }
    }

    fn endpoint(&self) -> String {
        format!("http://127.0.0.1:{}/ws/{{cep}}/json/", self.port)
    }

    fn paths(&self) -> Vec<String> {
        self.paths.lock().expect("paths").clone()
    }
}

impl Drop for TestServer {
    fn drop(&mut self) {
        self.running.store(false, Ordering::Relaxed);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

fn success_body() -> String {
    r#"{"cep":"01001-000","logradouro":"Praça da Sé","complemento":"lado ímpar","bairro":"Sé","localidade":"São Paulo","uf":"sp","ibge":"3550308","ddd":"11"}"#.to_owned()
}

fn reply(status: u16, body: String) -> Reply {
    Reply {
        status,
        body,
        delay_ms: 0,
    }
}

#[test]
fn constantes_e_endpoint_padrao_seguem_contrato() {
    let client = CepOnlineClient::new();
    assert_eq!(
        client.endpoint_for("01001000"),
        "https://viacep.com.br/ws/01001000/json/"
    );
    assert_eq!(
        CEP_ONLINE_DEFAULT_ENDPOINT,
        "https://viacep.com.br/ws/{cep}/json/"
    );
    assert_eq!(CEP_ONLINE_DEFAULT_TIMEOUT, Duration::from_secs(5));
    assert_eq!(CEP_ONLINE_DEFAULT_RETRIES, 2);
    assert_eq!(CEP_ONLINE_DEFAULT_RETRY_DELAY, Duration::from_millis(200));
    assert_eq!(CEP_ONLINE_DEFAULT_CACHE_TTL, Duration::from_secs(86_400));
}

#[test]
fn cep_invalido_falha_sem_rede() {
    let client = CepOnlineClient::with_endpoint("http://127.0.0.1:1/{cep}");
    let error = client.lookup("123").unwrap_err();
    assert_eq!(error.code, CepOnlineErrorCode::InvalidCep);
    assert_eq!(error.code.as_str(), "INVALID_CEP");
}

#[test]
fn consulta_normaliza_payload_e_usa_cache_ate_limpar() {
    let server = TestServer::start(vec![reply(200, success_body())]);
    let client = CepOnlineClient::with_endpoint(server.endpoint());
    let record = client.lookup("01001-000").expect("lookup");
    assert_eq!(record.cep, "01001000");
    assert_eq!(record.street, "Praça da Sé");
    assert_eq!(record.complement, "lado ímpar");
    assert_eq!(record.district, "Sé");
    assert_eq!(record.city, "São Paulo");
    assert_eq!(record.state, "SP");
    assert_eq!(record.ibge, "3550308");
    assert_eq!(record.ddd, "11");
    assert_eq!(record.source, "custom");
    assert!(!record.cached);
    assert_eq!(server.paths(), vec!["/ws/01001000/json/"]);

    let cached = client.lookup("01001000").expect("cached");
    assert!(cached.cached);
    assert_eq!(server.paths().len(), 1);

    client.clear_cache();
    let fresh = client.lookup("01001000").expect("fresh");
    assert!(!fresh.cached);
    assert_eq!(server.paths().len(), 2);
}

#[test]
fn payload_minimo_preenche_campos_opcionais_vazios() {
    let server = TestServer::start(vec![reply(
        200,
        r#"{"cep":"01001000","localidade":"São Paulo","uf":"SP"}"#.to_owned(),
    )]);
    let client = CepOnlineClient::with_endpoint(server.endpoint()).with_cache_ttl(Duration::ZERO);
    let record = client.lookup("01001000").expect("lookup");
    assert_eq!(record.street, "");
    assert_eq!(record.complement, "");
    assert_eq!(record.district, "");
    assert_eq!(record.ibge, "");
    assert_eq!(record.ddd, "");
}

#[test]
fn cache_expira_e_ttl_zero_desativa_armazenamento() {
    let server = TestServer::start(vec![reply(200, success_body())]);
    let client =
        CepOnlineClient::with_endpoint(server.endpoint()).with_cache_ttl(Duration::from_millis(10));
    client.lookup("01001000").expect("primeiro");
    thread::sleep(Duration::from_millis(25));
    let second = client.lookup("01001000").expect("segundo");
    assert!(!second.cached);
    assert_eq!(server.paths().len(), 2);

    let no_cache = CepOnlineClient::with_endpoint(server.endpoint()).with_cache_ttl(Duration::ZERO);
    no_cache.lookup("01001000").expect("terceiro");
    no_cache.lookup("01001000").expect("quarto");
    assert_eq!(server.paths().len(), 4);
}

#[test]
fn mapeia_404_400_e_payloads_invalidos() {
    for (status, body, expected) in [
        (404, String::new(), CepOnlineErrorCode::NotFound),
        (400, String::new(), CepOnlineErrorCode::HttpError),
        (
            200,
            r#"{"erro":true}"#.to_owned(),
            CepOnlineErrorCode::NotFound,
        ),
        (
            200,
            r#"{"erro":"true"}"#.to_owned(),
            CepOnlineErrorCode::NotFound,
        ),
        (
            200,
            "not json".to_owned(),
            CepOnlineErrorCode::InvalidResponse,
        ),
        (
            200,
            r#"{"cep":"123","localidade":"X","uf":"SP"}"#.to_owned(),
            CepOnlineErrorCode::InvalidResponse,
        ),
        (
            200,
            r#"{"cep":"01001000","localidade":"X","uf":"S"}"#.to_owned(),
            CepOnlineErrorCode::InvalidResponse,
        ),
        (
            200,
            r#"{"cep":"01001000","localidade":"X"}"#.to_owned(),
            CepOnlineErrorCode::InvalidResponse,
        ),
    ] {
        let server = TestServer::start(vec![reply(status, body)]);
        let client = CepOnlineClient::with_endpoint(server.endpoint())
            .with_retries(2, Duration::ZERO)
            .with_cache_ttl(Duration::ZERO);
        let error = client.lookup("01001000").unwrap_err();
        assert_eq!(error.code, expected, "status {status}");
        assert_eq!(server.paths().len(), 1, "status {status} não deve retentar");
    }
}

#[test]
fn retenta_429_e_5xx_com_backoff_e_devolve_erro_final() {
    let server = TestServer::start(vec![reply(429, String::new()), reply(200, success_body())]);
    let client = CepOnlineClient::with_endpoint(server.endpoint())
        .with_retries(1, Duration::ZERO)
        .with_cache_ttl(Duration::ZERO);
    assert!(client.lookup("01001000").is_ok());
    assert_eq!(server.paths().len(), 2);

    let failing = TestServer::start(vec![reply(500, String::new()), reply(503, String::new())]);
    let client = CepOnlineClient::with_endpoint(failing.endpoint())
        .with_retries(1, Duration::ZERO)
        .with_cache_ttl(Duration::ZERO);
    let error = client.lookup("01001000").unwrap_err();
    assert_eq!(error.code, CepOnlineErrorCode::HttpError);
    assert_eq!(failing.paths().len(), 2);
}

#[test]
fn falha_de_rede_e_timeout_sao_retentaveis_e_mapeados() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().expect("addr").port();
    drop(listener);
    let client =
        CepOnlineClient::with_endpoint(format!("http://127.0.0.1:{port}/ws/{{cep}}/json/"))
            .with_retries(0, Duration::ZERO)
            .with_timeout(Duration::from_millis(500));
    let error = client.lookup("01001000").unwrap_err();
    // Windows may report a refused loopback connection as a timeout.
    assert!(
        matches!(
            error.code,
            CepOnlineErrorCode::NetworkError | CepOnlineErrorCode::Timeout
        ),
        "código inesperado: {:?}",
        error.code
    );

    let slow = TestServer::start(vec![Reply {
        status: 200,
        body: success_body(),
        delay_ms: 200,
    }]);
    let client = CepOnlineClient::with_endpoint(slow.endpoint())
        .with_retries(0, Duration::ZERO)
        .with_timeout(Duration::from_millis(30));
    let error = client.lookup("01001000").unwrap_err();
    assert_eq!(error.code, CepOnlineErrorCode::Timeout);
}

#[test]
fn cache_respeita_capacidade_maxima() {
    let server = TestServer::start(vec![reply(200, success_body())]);
    let client = CepOnlineClient::with_endpoint(server.endpoint()).with_cache_capacity(1);
    client.lookup("01001000").expect("primeiro");
    client.lookup("20040020").expect("segundo");
    assert_eq!(server.paths().len(), 2);
    client.lookup("20040020").expect("segundo em cache");
    assert_eq!(server.paths().len(), 2);
    client.lookup("01001000").expect("primeiro expulso");
    assert_eq!(server.paths().len(), 3);
}
