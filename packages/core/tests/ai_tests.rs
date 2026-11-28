use exameow_core::ai::AIClient;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::time::Duration;

#[test]
fn accepts_only_loopback_endpoints() {
    for endpoint in [
        "http://localhost:11434/v1/",
        "http://127.0.0.1:8080/v1/chat/completions",
        "http://[::1]:8080/v1",
    ] {
        assert!(AIClient::new(endpoint, "").is_local(), "{endpoint}");
    }
    for endpoint in [
        "https://example.com/v1",
        "http://192.168.1.10:8080/v1",
        "http://0.0.0.0:8080/v1",
        "http://localhost.example.com/v1",
        "http://localhost@example.com/v1",
        "http://user@127.0.0.1/v1",
        "http://127.0.0.1/v1?destination=example.com",
        "file:///tmp/model",
    ] {
        assert!(!AIClient::new(endpoint, "").is_local(), "{endpoint}");
    }
}

#[tokio::test]
async fn rejects_redirects_from_local_model() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let redirected = TcpListener::bind("127.0.0.1:0").unwrap();
    redirected.set_nonblocking(true).unwrap();
    let destination = redirected.local_addr().unwrap();
    let server = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        stream.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
        let mut request = [0; 1024];
        let size = stream.read(&mut request).unwrap();
        assert!(String::from_utf8_lossy(&request[..size]).starts_with("GET /v1/models "));
        write!(
            stream,
            "HTTP/1.1 302 Found\r\nLocation: http://{destination}/models\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
        )
        .unwrap();
    });
    let result = AIClient::new(&format!("http://localhost:{port}/v1"), "").fetch_models().await;
    server.join().unwrap();
    assert!(result.unwrap_err().to_string().contains("302"));
    assert_eq!(redirected.accept().unwrap_err().kind(), std::io::ErrorKind::WouldBlock);
}
