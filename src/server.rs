use std::collections::HashMap;
use std::io::{Write, BufRead, BufReader};
use std::net::{TcpListener, TcpStream, SocketAddr};
use std::sync::{Arc, Mutex};
use std::thread;

type ClientRegistry = Arc<Mutex<HashMap<String, SocketAddr>>>;

fn handle_client(mut stream: TcpStream, registry: ClientRegistry) {
    let peer_addr = match stream.peer_addr() {
        Ok(addr) => addr,
        Err(e) => {
            eprintln!("Failed to get peer address: {}", e);
            return;
        }
    };

    println!("New connection from: {}", peer_addr);

    // Send welcome message
    if let Err(e) = stream.write_all(b"Enter your ID:\n") {
        eprintln!("Failed to send welcome: {}", e);
        return;
    }

    let mut reader = BufReader::new(stream.try_clone().unwrap());
    let mut line = String::new();

    // Read client ID
    if reader.read_line(&mut line).is_err() {
        eprintln!("Failed to read client ID");
        return;
    }

    let client_id = line.trim().to_string();
    if client_id.is_empty() {
        eprintln!("Empty client ID");
        return;
    }

    // Register client with their external IP and port
    {
        let mut reg = registry.lock().unwrap();
        reg.insert(client_id.clone(), peer_addr);
        println!("Registered client '{}' at {}", client_id, peer_addr);
    }

    // Handle GET requests
    loop {
        line.clear();
        match reader.read_line(&mut line) {
            Ok(0) => {
                println!("Client '{}' disconnected", client_id);
                break;
            }
            Ok(_) => {
                let cmd = line.trim();
                if cmd.starts_with("GET ") {
                    let target_id = cmd.strip_prefix("GET ").unwrap().trim();
                    
                    let reg = registry.lock().unwrap();
                    if let Some(target_addr) = reg.get(target_id) {
                        let response = format!("{}:{}\n", target_addr.ip(), target_addr.port());
                        println!("Client '{}' requested '{}' -> {}", client_id, target_id, response.trim());
                        
                        if let Err(e) = stream.write_all(response.as_bytes()) {
                            eprintln!("Failed to send response: {}", e);
                            break;
                        }
                    } else {
                        println!("Client '{}' requested unknown target '{}'", client_id, target_id);
                        if let Err(e) = stream.write_all(b"ERROR: Target not found\n") {
                            eprintln!("Failed to send error: {}", e);
                            break;
                        }
                    }
                } else if !cmd.is_empty() {
                    println!("Unknown command from '{}': {}", client_id, cmd);
                }
            }
            Err(e) => {
                eprintln!("Error reading from client '{}': {}", client_id, e);
                break;
            }
        }
    }

    // Unregister client on disconnect
    {
        let mut reg = registry.lock().unwrap();
        reg.remove(&client_id);
        println!("Unregistered client '{}'", client_id);
    }
}

fn main() -> std::io::Result<()> {
    let bind_addr = "0.0.0.0:5000";
    let listener = TcpListener::bind(bind_addr)?;
    
    println!("UDP Hole Punching Coordination Server");
    println!("Listening on {}", bind_addr);
    println!("Waiting for clients...\n");

    let registry: ClientRegistry = Arc::new(Mutex::new(HashMap::new()));

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let registry_clone = Arc::clone(&registry);
                thread::spawn(move || {
                    handle_client(stream, registry_clone);
                });
            }
            Err(e) => {
                eprintln!("Connection failed: {}", e);
            }
        }
    }

    Ok(())
}
