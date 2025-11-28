use std::net::{UdpSocket, TcpStream};
use std::io::{self, Read, Write};
use std::thread;
use std::time::Duration;
use std::sync::{Arc, atomic::{AtomicBool, Ordering}};
use std::str;

const SERVER_IP: &str = "158.178.203.109"; // IP of coordination server
const SERVER_PORT: u16 = 5000;

const MY_ID: &str = "A";
const TARGET_ID: &str = "B";

fn main() -> std::io::Result<()> {
    // Create UDP socket and bind to any available port
    let udp = UdpSocket::bind("0.0.0.0:0")?;
    let local_port = udp.local_addr()?.port();
    
    println!("My UDP port: {}", local_port);

    // Register with coordination server
    let mut tcp = TcpStream::connect(format!("{}:{}", SERVER_IP, SERVER_PORT))?;
    let mut buf = [0u8; 1024];
    tcp.read(&mut buf)?;
    
    tcp.write_all(format!("{}\n", MY_ID).as_bytes())?;

    thread::sleep(Duration::from_secs(10));
    tcp.write_all(format!("GET {}\n", TARGET_ID).as_bytes())?;
    
    let bytes_read = tcp.read(&mut buf)?;
    let response = str::from_utf8(&buf[..bytes_read])
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?
        .trim();

    let parts: Vec<&str> = response.split(':').collect();
    let target_ip = parts[0];
    let target_port: u16 = parts[1].parse()
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;

    println!("Target: {} {}", target_ip, target_port);

    // Shared flag to indicate when to stop the chat
    let is_running = Arc::new(AtomicBool::new(true));

    // Clone UDP socket and running flag for listener thread
    let udp_clone = udp.try_clone()?;
    let is_running_clone = Arc::clone(&is_running);
    thread::spawn(move || {
        let mut buf = [0u8; 2048];
        while is_running_clone.load(Ordering::SeqCst) {
            match udp_clone.recv_from(&mut buf) {
                Ok((amt, addr)) => {
                    let data = str::from_utf8(&buf[..amt]).unwrap_or("<invalid utf8>");
                    println!("\n[Received from {}]: {}", addr, data);
                    if data.trim() == "end" {
                        println!("Chat ended by the other user.");
                        is_running_clone.store(false, Ordering::SeqCst);
                        break;
                    }
                }
                Err(e) => eprintln!("Error receiving: {}", e),
            }
        }
    });

    println!("You can now send messages. Type your message and press Enter:");
    println!("Type 'end' to terminate the chat.");

    // Main thread handles sending messages
    let target_addr = format!("{}:{}", target_ip, target_port);
    let stdin = io::stdin();
    while is_running.load(Ordering::SeqCst) {
        let mut input = String::new();
        stdin.read_line(&mut input)?;
        let message = input.trim();
        if message.is_empty() {
            continue;
        }
        udp.send_to(message.as_bytes(), &target_addr)?;
        println!("[Sent]: {}", message);
        if message == "end" {
            println!("You ended the chat.");
            is_running.store(false, Ordering::SeqCst);
            break;
        }
    }

    Ok(())
}
