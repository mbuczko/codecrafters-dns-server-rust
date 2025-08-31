use header::DnsHeader;
use question::Question;

#[allow(unused_imports)]
use std::net::UdpSocket;

mod header;
mod question;

fn main() {
    // You can use print statements as follows for debugging, they'll be visible when running tests.
    println!("Logs from your program will appear here!");

    // Uncomment this block to pass the first stage
    let udp_socket = UdpSocket::bind("127.0.0.1:2053").expect("Failed to bind to address");
    let mut buf = [0; 512];

    loop {
        match udp_socket.recv_from(&mut buf) {
            Ok((size, source)) => {
                println!("Received {} bytes from {}", size, source);
                let header = DnsHeader(&buf[..12]);
                let qdcount = header.question_count();
                let question = Question::from_byte_slice(qdcount, &buf[12..]);

                let payload: Vec<u8> = question.into();

                // Create response header by copying and modifying
                let mut response_header_buf = [0u8; 12];
                response_header_buf.copy_from_slice(&buf[..12]);

                let mut response_header = DnsHeader(&mut response_header_buf);
                response_header.set_qr(true);

                let mut response = Vec::with_capacity(12 + payload.len());
                response.extend(&response_header_buf);
                response.extend(&payload);

                udp_socket
                    .send_to(&response, source)
                    .expect("Failed to send response");
            }
            Err(e) => {
                eprintln!("Error receiving data: {}", e);
                break;
            }
        }
    }
}
