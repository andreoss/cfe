use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

const READ_LIMIT: usize = 1 << 20;

type Decider = dyn Fn(&str) -> Reply + Send + Sync;
type MethodDecider = dyn Fn(&str, &str) -> Reply + Send + Sync;

#[derive(Clone)]
pub enum Answer {
    Fixed {
        status: &'static str,
        content_type: &'static str,
        body: &'static str,
    },
    Routed(Arc<Decider>),
    MethodRouted(Arc<MethodDecider>),
    Raw(&'static str),
}

impl Answer {
    pub fn fixed(status: &'static str, content_type: &'static str, body: &'static str) -> Self {
        Answer::Fixed {
            status,
            content_type,
            body,
        }
    }

    pub fn routed<F>(decide: F) -> Self
    where
        F: Fn(&str) -> Reply + Send + Sync + 'static,
    {
        Answer::Routed(Arc::new(decide))
    }

    pub fn method_routed<F>(decide: F) -> Self
    where
        F: Fn(&str, &str) -> Reply + Send + Sync + 'static,
    {
        Answer::MethodRouted(Arc::new(decide))
    }

    pub fn raw(response: &'static str) -> Self {
        Answer::Raw(response)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reply {
    pub status: &'static str,
    pub content_type: &'static str,
    pub body: String,
    pub extra: Vec<&'static str>,
}

impl Reply {
    pub fn json(body: impl Into<String>) -> Self {
        Self {
            status: "200 OK",
            content_type: "application/json",
            body: body.into(),
            extra: Vec::new(),
        }
    }

    pub fn missing() -> Self {
        Self {
            status: "404 Not Found",
            content_type: "application/json",
            body: "{\"error\":\"not found\"}".to_owned(),
            extra: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Seen {
    pub method: String,
    pub target: String,
    pub body: String,
    pub raw: String,
}

impl Seen {
    pub fn raw(&self) -> &str {
        &self.raw
    }

    pub fn path(&self) -> &str {
        self.target.split('?').next().unwrap_or("/")
    }

    pub fn call(&self) -> String {
        format!("{} {}", self.method, self.target)
    }
}

pub struct Stub {
    address: SocketAddr,
    seen: Arc<Mutex<Vec<Seen>>>,
}

impl Stub {
    pub async fn serve(answer: Answer) -> Stub {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let seen: Arc<Mutex<Vec<Seen>>> = Arc::new(Mutex::new(Vec::new()));
        let sink = seen.clone();
        tokio::spawn(async move {
            loop {
                let Ok((socket, _)) = listener.accept().await else {
                    return;
                };
                let answer = answer.clone();
                let sink = sink.clone();
                tokio::spawn(async move {
                    serve_one(socket, answer, sink).await;
                });
            }
        });
        Self { address, seen }
    }

    pub fn base(&self) -> String {
        format!("http://{}", self.address)
    }

    pub fn address(&self) -> SocketAddr {
        self.address
    }
}

async fn serve_one(mut socket: TcpStream, answer: Answer, sink: Arc<Mutex<Vec<Seen>>>) {
    let Some(request) = read_request(&mut socket).await else {
        return;
    };
    let head = request.split("\r\n\r\n").next().unwrap_or_default();
    let first = head.split_whitespace().next().unwrap_or("GET");
    let target = head.split_whitespace().nth(1).unwrap_or("/");
    let body = request.split_once("\r\n\r\n").map(|(_, b)| b).unwrap_or("");
    sink.lock().unwrap().push(Seen {
        method: first.to_owned(),
        target: target.to_owned(),
        body: body.to_owned(),
        raw: request.clone(),
    });
    if let Answer::Raw(response) = &answer {
        let _ = socket.write_all(response.as_bytes()).await;
        let _ = socket.flush().await;
        let _ = socket.shutdown().await;
        return;
    }
    let path = target.split('?').next().unwrap_or("/");
    let reply = match &answer {
        Answer::Raw(_) => unreachable!(),
        Answer::Fixed {
            status,
            content_type,
            body,
        } => Reply {
            status,
            content_type,
            body: (*body).to_owned(),
            extra: Vec::new(),
        },
        Answer::Routed(decide) => decide(path),
        Answer::MethodRouted(decide) => decide(first, path),
    };
    let extra: String = reply
        .extra
        .iter()
        .map(|line| format!("{line}\r\n"))
        .collect();
    let _ = socket
        .write_all(
            format!(
                "HTTP/1.1 {}\r\ncontent-type: {}\r\n{}content-length: {}\r\nconnection: close\r\n\r\n{}",
                reply.status,
                reply.content_type,
                extra,
                reply.body.len(),
                reply.body,
            )
            .as_bytes(),
        )
        .await;
    let _ = socket.flush().await;
    let _ = socket.shutdown().await;
}

async fn read_request(socket: &mut TcpStream) -> Option<String> {
    let mut read = Vec::new();
    let mut buffer = [0u8; 4096];
    let head_end = loop {
        if let Some(at) = find(&read, b"\r\n\r\n") {
            break at + 4;
        }
        if read.len() > READ_LIMIT {
            return None;
        }
        let count = socket.read(&mut buffer).await.ok()?;
        if count == 0 {
            return None;
        }
        read.extend_from_slice(&buffer[..count]);
    };
    let declared = declared_length(&String::from_utf8_lossy(&read[..head_end]));
    while read.len() < head_end + declared {
        let count = socket.read(&mut buffer).await.ok()?;
        if count == 0 {
            break;
        }
        read.extend_from_slice(&buffer[..count]);
    }
    Some(String::from_utf8_lossy(&read).into_owned())
}

fn declared_length(head: &str) -> usize {
    head.lines()
        .find_map(|line| {
            let (name, value) = line.split_once(':')?;
            name.trim()
                .eq_ignore_ascii_case("content-length")
                .then(|| value.trim().parse().ok())?
        })
        .unwrap_or(0)
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

pub async fn closed_port() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    drop(listener);
    format!("http://{address}")
}

pub struct SeenLog(Arc<Mutex<Vec<Seen>>>);

impl SeenLog {
    pub fn last(&self) -> String {
        self.requests()
            .last()
            .map(|s| s.raw.clone())
            .unwrap_or_default()
    }

    pub fn bodies(&self) -> Vec<String> {
        self.requests().into_iter().map(|s| s.body).collect()
    }

    pub fn raws(&self) -> Vec<String> {
        self.requests().into_iter().map(|s| s.raw).collect()
    }

    pub fn calls(&self) -> Vec<String> {
        self.requests().iter().map(Seen::call).collect()
    }

    pub fn targets(&self) -> Vec<String> {
        self.requests().into_iter().map(|s| s.target).collect()
    }

    pub fn requests(&self) -> Vec<Seen> {
        self.0.lock().unwrap().clone()
    }
}

impl From<Arc<Mutex<Vec<Seen>>>> for SeenLog {
    fn from(inner: Arc<Mutex<Vec<Seen>>>) -> Self {
        SeenLog(inner)
    }
}

impl Stub {
    pub fn log(&self) -> SeenLog {
        SeenLog(Arc::clone(&self.seen))
    }
}

impl std::fmt::Debug for Stub {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Stub")
            .field("address", &self.address)
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn it_answers_a_fixed_body_and_closes() {
        let stub = Stub::serve(Answer::fixed(
            "200 OK",
            "application/json",
            "{\"slug\":\"general\"}",
        ))
        .await;
        let mut socket = TcpStream::connect(stub.address()).await.unwrap();
        socket
            .write_all(b"GET /api/sections HTTP/1.1\r\nhost: x\r\n\r\n")
            .await
            .unwrap();
        let mut answer = String::new();
        socket.read_to_string(&mut answer).await.unwrap();
        assert!(answer.starts_with("HTTP/1.1 200 OK"));
        assert!(answer.contains("connection: close"));
        assert!(answer.ends_with("{\"slug\":\"general\"}"));
        assert_eq!(stub.log().targets(), vec!["/api/sections".to_owned()]);
    }

    #[tokio::test]
    async fn it_binds_port_zero_and_announces_the_address() {
        let stub = Stub::serve(Answer::fixed("200 OK", "text/plain", "ok")).await;
        assert_ne!(stub.address().port(), 0);
        assert!(stub.base().starts_with("http://127.0.0.1:"));
        assert!(TcpStream::connect(stub.address()).await.is_ok());
    }

    #[tokio::test]
    async fn it_reads_a_body_to_its_declared_length() {
        let stub = Stub::serve(Answer::routed(|path| {
            assert_eq!(path, "/api/write");
            Reply::json("ok")
        }))
        .await;
        let mut socket = TcpStream::connect(stub.address()).await.unwrap();
        socket
            .write_all(b"POST /api/write HTTP/1.1\r\ncontent-length: 11\r\n\r\nhello world")
            .await
            .unwrap();
        let mut answer = String::new();
        socket.read_to_string(&mut answer).await.unwrap();
        assert!(answer.starts_with("HTTP/1.1 200 OK"));
        let seen = stub.log().requests();
        assert_eq!(seen.len(), 1);
        assert_eq!(seen[0].method, "POST");
        assert_eq!(seen[0].body, "hello world");
    }

    #[tokio::test]
    async fn it_routes_on_the_path_without_the_query() {
        let stub = Stub::serve(Answer::routed(|path| match path {
            "/api/me" => Reply::json("{\"id\":\"9\"}"),
            _ => Reply::missing(),
        }))
        .await;
        let mut socket = TcpStream::connect(stub.address()).await.unwrap();
        socket
            .write_all(b"GET /api/me?page=2 HTTP/1.1\r\n\r\n")
            .await
            .unwrap();
        let mut answer = String::new();
        socket.read_to_string(&mut answer).await.unwrap();
        assert!(answer.contains("{\"id\":\"9\"}"));
        let mut other = TcpStream::connect(stub.address()).await.unwrap();
        other
            .write_all(b"GET /api/nothing HTTP/1.1\r\n\r\n")
            .await
            .unwrap();
        let mut miss = String::new();
        other.read_to_string(&mut miss).await.unwrap();
        assert!(miss.starts_with("HTTP/1.1 404 Not Found"));
        assert_eq!(stub.log().calls().len(), 2);
    }

    #[tokio::test]
    async fn a_closed_port_answers_nothing() {
        let address = closed_port().await;
        let port: u16 = address.rsplit(':').next().unwrap().parse().unwrap();
        assert!(TcpStream::connect(("127.0.0.1", port)).await.is_err());
    }
}
