use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::process::{Command, Output};
use std::thread;
use std::time::Duration;

use serde_json::{json, Value};

fn run_generate(summary: Value) -> (String, Value, Output) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let server = thread::spawn(move || {
        let (socket, _) = listener.accept().unwrap();
        socket
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        let mut socket = BufReader::new(socket);
        let mut request_line = String::new();
        socket.read_line(&mut request_line).unwrap();
        let mut length = 0;
        loop {
            let mut line = String::new();
            assert!(socket.read_line(&mut line).unwrap() > 0);
            if line == "\r\n" {
                break;
            }
            if let Some(value) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                length = value.trim().parse().unwrap();
            }
        }
        let mut body = vec![0; length];
        socket.read_exact(&mut body).unwrap();
        let response = json!({"summary": summary, "events": [summary]}).to_string();
        write!(
            socket.get_mut(),
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            response.len(), response
        ).unwrap();
        (
            request_line,
            serde_json::from_slice::<Value>(&body).unwrap(),
        )
    });

    let output = Command::new(env!("CARGO_BIN_EXE_nexus"))
        .args(["--server", &url, "generate", "Build a todo app"])
        .output()
        .unwrap();

    let (request_line, body) = server.join().unwrap();
    (request_line, body, output)
}

#[test]
fn generate_uses_sync_endpoint_and_prints_project() {
    let (request, body, output) = run_generate(json!({
        "type": "complete", "project_id": "project-1", "project_name": "Todo",
        "taste_score": 84, "files_count": 3, "duration_ms": 1234, "app_url": null
    }));
    assert_eq!(request.trim(), "POST /oneshot/sync HTTP/1.1");
    assert_eq!(body["description"], "Build a todo app");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("project-1"));
    assert!(stdout.contains("Todo"));
}

#[test]
fn generate_reports_failed_completion() {
    let (_, _, output) = run_generate(json!({
        "type": "error", "phase": "build", "message": "Build failed", "fatal": true
    }));
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("Build failed"));
}
