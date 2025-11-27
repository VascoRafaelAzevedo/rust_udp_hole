use std::net::{UdpSocket, TcpStream};
use std::io::{Read, Write};
use std::thread;
use std::time::Duration;
use std::str;

const SERVER_IP: &str = "YOUR_PUBLIC_IP_HERE"; // IP of coordination server
const SERVER_PORT: u16 = 5000;

const MY_ID: &str = "A";
const TARGET_ID: &str = "B";

fn listen_udp(udp_sock: UdpSocket) {
    let mut buf = [0u8; 2048];
    loop {
        match udp_sock.recv_from(&mut buf) {
            Ok((amt, addr)) => {
                let data = str::from_utf8(&buf[..amt]).unwrap_or("<invalid utf8>");
                println!("Received from {}: {}", addr, data);
            }
            Err(e) => eprintln!("Error receiving: {}", e),
        }
    }
}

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

    thread::sleep(Duration::from_secs(5));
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

    // Clone UDP socket for listener thread
    let udp_clone = udp.try_clone()?;
    thread::spawn(move || {
        listen_udp(udp_clone);
    });

    // Send punch packets
    for _ in 0..20 {
        println!("Sending punch...");
        udp.send_to(b"punch", format!("{}:{}", target_ip, target_port))?;
        thread::sleep(Duration::from_millis(500));
    }

    println!("Now sending message...");
    udp.send_to(b"Hello from A!", format!("{}:{}", target_ip, target_port))?;

    // Keep main thread alive to receive messages
    thread::sleep(Duration::from_secs(5));

    Ok(())
}
