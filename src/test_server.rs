use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;

fn main() {
    let addr = "127.0.0.1:3000";
    let listener = TcpListener::bind(addr).expect("Failed to bind");
    println!("Test server listening on http://{addr}");
    println!("Waiting for POST requests...\n");

    for stream in listener.incoming() {
        let mut stream = stream.expect("Failed to accept connection");
        let mut reader = BufReader::new(stream.try_clone().unwrap());

        // Read request line
        let mut request_line = String::new();
        reader.read_line(&mut request_line).unwrap();
        println!("--- Incoming Request ---");
        print!("{request_line}");

        // Read headers
        let mut content_length: usize = 0;
        loop {
            let mut line = String::new();
            reader.read_line(&mut line).unwrap();
            if line == "\r\n" {
                break;
            }
            if line.to_lowercase().starts_with("content-length:") {
                content_length = line
                    .split(':')
                    .nth(1)
                    .unwrap()
                    .trim()
                    .parse()
                    .unwrap_or(0);
            }
            print!("{line}");
        }
        println!();

        // Read body
        if content_length > 0 {
            let mut body = vec![0u8; content_length];
            reader.read_exact(&mut body).unwrap();
            let body_str = String::from_utf8_lossy(&body);

            // Pretty-print if it's JSON
            if let Ok(json) = serde_json::from_str::<serde_json::Value>(&body_str) {
                println!("Body (JSON):");
                println!("{}", serde_json::to_string_pretty(&json).unwrap());
            } else {
                println!("Body (raw):\n{body_str}");
            }
        } else {
            println!("(no body)");
        }
        println!("------------------------\n");

        // Send back a JSON response
        let response_body = r#"{"message":"Application received","status":"ok"}"#;
        let response = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
            response_body.len(),
            response_body
        );
        stream.write_all(response.as_bytes()).unwrap();
    }
}
