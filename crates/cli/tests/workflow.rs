use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::process::Command;
use std::thread;
use std::time::Duration;

use serde_json::{json, Value};

#[test]
fn workflow_run_uses_project_route_and_prints_run_id() {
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
        let response = r#"{"run_id":"run-1","pipeline":"app-build","status":"running"}"#;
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
        .args([
            "--server",
            &url,
            "workflow",
            "run",
            "--project",
            "project-1",
            "app-build",
            "--payload",
            r#"{"description":"Build a todo app"}"#,
        ])
        .output()
        .unwrap();

    let (request_line, body) = server.join().unwrap();
    assert_eq!(
        request_line.trim(),
        "POST /projects/project-1/workflows HTTP/1.1"
    );
    assert_eq!(
        body,
        json!({"pipeline":"app-build","context":{"description":"Build a todo app"}})
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        "Started workflow run: run-1"
    );
}
