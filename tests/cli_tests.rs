//! Testes de integração da CLI — via subprocesso do binário.
//!
//! Usa `env!("CARGO_BIN_EXE_ara321")`, o binário compilado pelo cargo.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_ara321"))
}

fn run(args: &[&str]) -> (i32, String, String) {
    let out = bin()
        .args(args)
        .output()
        .expect("falha ao executar o binário");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

#[test]
fn version_contains_1_0_0() {
    let (code, stdout, _) = run(&["--version"]);
    assert_eq!(code, 0);
    assert!(stdout.contains("1.0.0"), "stdout: {}", stdout);
    assert!(stdout.contains("ARA 321"), "stdout: {}", stdout);
}

#[test]
fn demo_contains_distance_14_and_path() {
    let (code, stdout, _) = run(&["demo"]);
    assert_eq!(code, 0);
    assert!(stdout.contains("14"), "demo:\n{}", stdout);
    assert!(
        stdout.contains("A -> C -> B -> D -> E -> F -> G"),
        "demo:\n{}",
        stdout
    );
    assert!(stdout.contains("BFS"), "demo:\n{}", stdout);
    assert!(stdout.contains("MST"), "demo:\n{}", stdout);
}

#[test]
fn no_args_runs_demo() {
    let (code, stdout, _) = run(&[]);
    assert_eq!(code, 0);
    assert!(stdout.contains("A -> C -> B -> D -> E -> F -> G"));
}

#[test]
fn shortest_a_to_g() {
    let (code, stdout, _) = run(&["shortest", "A", "G"]);
    assert_eq!(code, 0);
    assert!(stdout.contains("14"), "stdout: {}", stdout);
    assert!(
        stdout.contains("A -> C -> B -> D -> E -> F -> G"),
        "stdout: {}",
        stdout
    );
}

#[test]
fn shortest_unknown_node_fails() {
    let (code, _, stderr) = run(&["shortest", "A", "Z"]);
    assert_ne!(code, 0);
    assert!(stderr.contains("inexistente"), "stderr: {}", stderr);
}

#[test]
fn shortest_missing_args_fails() {
    let (code, _, stderr) = run(&["shortest", "A"]);
    assert_ne!(code, 0);
    assert!(stderr.contains("uso"), "stderr: {}", stderr);
}

#[test]
fn mst_prints_14() {
    let (code, stdout, _) = run(&["mst"]);
    assert_eq!(code, 0);
    assert!(stdout.contains("14"), "stdout: {}", stdout);
    assert!(stdout.contains("B - C (1)"), "stdout: {}", stdout);
}

#[test]
fn unknown_command_fails() {
    let (code, _, stderr) = run(&["nada"]);
    assert_ne!(code, 0);
    assert!(stderr.contains("desconhecido"), "stderr: {}", stderr);
}

fn http_get(port: u16, path: &str) -> (u16, String) {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("conectar ao serve");
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    let req = format!(
        "GET {} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n",
        path
    );
    stream.write_all(req.as_bytes()).unwrap();
    let mut body = String::new();
    stream.read_to_string(&mut body).unwrap();
    let status: u16 = body
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    let content = body.split("\r\n\r\n").nth(1).unwrap_or("").to_string();
    (status, content)
}

fn spawn_serve(port: u16) -> Child {
    bin()
        .args(["serve", "--port", &port.to_string()])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("iniciar o serve")
}

fn wait_ready(port: u16) {
    let start = Instant::now();
    loop {
        if TcpStream::connect(("127.0.0.1", port)).is_ok() {
            return;
        }
        if start.elapsed() > Duration::from_secs(10) {
            panic!("serve não subiu na porta {}", port);
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

#[test]
fn serve_answers_http() {
    let port = 32321;
    let mut child = spawn_serve(port);
    wait_ready(port);
    let (status, index) = http_get(port, "/");
    assert_eq!(status, 200);
    assert!(index.contains("ARA 321"), "index: {}", index);
    let (status, graph) = http_get(port, "/api/graph");
    assert_eq!(status, 200);
    assert!(graph.contains("\"nodes\""), "graph: {}", graph);
    let (status, shortest) = http_get(port, "/api/shortest?from=A&to=G");
    assert_eq!(status, 200);
    assert!(shortest.contains("\"distance\":14"), "shortest: {}", shortest);
    let (status, svg) = http_get(port, "/api/graph.svg");
    assert_eq!(status, 200);
    assert!(svg.contains("<svg"), "svg: {}", svg);
    let (status, _) = http_get(port, "/api/nada");
    assert_eq!(status, 404);
    let _ = child.kill();
    let _ = child.wait();
}
