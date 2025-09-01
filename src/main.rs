use answer::AnswerData;
use header::{DnsHeader, HEADER_SIZE};

#[allow(unused_imports)]
use std::net::UdpSocket;

mod answer;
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

                let header = DnsHeader(&buf[..HEADER_SIZE]);
                let qdcount = header.question_count();

                let questions = question::parse_questions_from_slice(qdcount, &buf[HEADER_SIZE..]);
                let answers = questions
                    .iter()
                    .map(|q| answer::DnsAnswer {
                        atype: q.qtype,
                        aclass: q.qclass,
                        name: (&q.domain).into(),
                        ttl: 10,
                        rdlength: 4,
                        rdata: AnswerData::ARecord(vec![8, 8, 8, 8]),
                    })
                    .collect::<Vec<_>>();

                // Create response header by copying and modifying
                let mut response_header_buf = [0u8; HEADER_SIZE];
                response_header_buf.copy_from_slice(&buf[..HEADER_SIZE]);

                let mut response_header = DnsHeader(&mut response_header_buf);
                response_header.set_qr(true);
                response_header.set_ancount(qdcount);
                response_header.set_aa(false);
                response_header.set_tc(false);
                response_header.set_ra(false);
                response_header.set_z(0);
                response_header.set_rcode(if header.operation_code() == 0 { 0 } else { 4 });

                let questions_payload: Vec<u8> = questions
                    .into_iter()
                    .flat_map(Vec::<u8>::from)
                    .collect::<Vec<_>>();
                let answers_payload = answers
                    .into_iter()
                    .flat_map(Vec::<u8>::from)
                    .collect::<Vec<_>>();

                // compose final response with header and all required sections
                let mut response = Vec::with_capacity(
                    HEADER_SIZE + questions_payload.len() + answers_payload.len(),
                );

                response.extend(&response_header_buf);
                response.extend(&questions_payload);
                response.extend(&answers_payload);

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
