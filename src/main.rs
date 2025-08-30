use bitfield::bitfield;
use question::Question;

#[allow(unused_imports)]
use std::net::UdpSocket;

mod question;

bitfield! {
    struct DnsHeader(MSB0 [u8]);
    impl Debug;
    u16;
    packet_identitier,       set_id: 15, 0;         // 16 bits (0-15)
    query_response_id,       set_qr: 16;            // 1 bit (bit 16)
    operation_code,          set_opcode: 20, 17;    // 4 bits (17-20)
    authorative_answer,      set_aa: 21;            // 1 bit (bit 21)
    truncation,              set_tc: 22;            // 1 bit (bit 22)
    recursion_desired,       set_rd: 23;            // 1 bit (bit 23)
    recursion_available,     set_ra: 24;            // 1 bit (bit 24)
    reserved,                set_z: 27, 25;         // 3 bits (bit 25-27)
    response_code,           set_rcode: 31, 28;     // 4 bits (bit 31-28)
    question_count,          set_qdcount: 47, 32;   // 16 bits (bit 47-32)
    answer_record_count,     set_ancount: 63, 48;   // 16 bits (bit 63-48)
    authority_record_count,  set_nscount: 79, 64;   // 16 bits (bit 79-64)
    additional_record_count, set_arcount: 95, 80;   // 16 bits (bit 95-80)
}

impl Default for DnsHeader<[u8; 12]> {
    fn default() -> Self {
        let mut h = DnsHeader([0u8; 12]);
        h.set_id(1234);
        h.set_qr(true);
        h.set_opcode(0);
        h.set_aa(false);
        h.set_tc(false);
        h.set_rd(false);
        h.set_ra(false);
        h.set_z(0);
        h.set_rcode(0);
        h.set_qdcount(0);
        h.set_ancount(0);
        h.set_nscount(0);
        h.set_arcount(0);
        h
    }
}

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
                let question = Question::deserialize(qdcount, &buf[12..]);

                // Create response header by copying and modifying
                let mut response_header_buf = [0u8; 12];
                response_header_buf.copy_from_slice(&buf[..12]);

                let mut response_header = DnsHeader(&mut response_header_buf);
                response_header.set_qr(true);

                let payload = question.serialize();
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
