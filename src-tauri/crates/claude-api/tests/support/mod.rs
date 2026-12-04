//! A local server that plays the API: it reads one request and answers it with a status and a
//! body, and keeps the request for the test to read.

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::oneshot;

pub struct Played {
    port: u16,
    request: oneshot::Receiver<String>,
}

impl Played {
    pub async fn answering(status: u16, body: impl Into<String>) -> Self {
        let body = body.into();
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("a port");
        let port = listener.local_addr().expect("its address").port();
        let (sent, request) = oneshot::channel();
        tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.expect("a connection");
            let read = read_request(&mut socket).await;
            let answer = format!(
                "HTTP/1.1 {status} Played\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            );
            socket
                .write_all(answer.as_bytes())
                .await
                .expect("an answer");
            let _ = sent.send(read);
        });
        Self { port, request }
    }

    pub fn base(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }

    /// The request as it was read, its header names in lower case as reqwest writes them.
    pub async fn request(self) -> String {
        self.request.await.expect("the request")
    }
}

/// Reads the head and the body its `content-length` says.
async fn read_request(socket: &mut tokio::net::TcpStream) -> String {
    let mut read = Vec::new();
    let mut buffer = [0u8; 65536];
    loop {
        let count = socket.read(&mut buffer).await.expect("a read");
        if count == 0 {
            break;
        }
        read.extend_from_slice(&buffer[..count]);
        let text = String::from_utf8_lossy(&read).to_string();
        if let Some(end) = text.find("\r\n\r\n") {
            let length = text[..end]
                .lines()
                .find_map(|line| line.strip_prefix("content-length: "))
                .and_then(|value| value.trim().parse::<usize>().ok())
                .unwrap_or(0);
            if read.len() >= end + 4 + length {
                break;
            }
        }
    }
    String::from_utf8_lossy(&read).to_string()
}

/// An address where nothing listens.
pub async fn a_closed_address() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("a port");
    let port = listener.local_addr().expect("its address").port();
    drop(listener);
    format!("http://127.0.0.1:{port}")
}
