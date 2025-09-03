use answer::AnswerData;
use header::{DnsHeader, HEADER_SIZE};
use message::DnsMessage;

use std::env;
#[allow(unused_imports)]
use std::net::UdpSocket;

mod answer;
mod header;
mod message;
mod question;
mod resolver;

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = env::args().collect();
    let mut resolver = None;

    // look for `--resolver` command line argument. easiest way.
    for (i, arg) in args.iter().enumerate() {
        if arg == "--resolver" && i + 1 < args.len() {
            resolver = Some(args[i + 1].clone());
            break;
        }
    }

    let udp_socket = UdpSocket::bind("127.0.0.1:2053").expect("Failed to bind to address");
    let mut buf = [0; 512];

    loop {
        match udp_socket.recv_from(&mut buf) {
            Ok((size, source)) => {
                println!("Received {} bytes from {}", size, source);
                let packet = DnsMessage::build(&buf)?;
                let answers = packet
                    .questions
                    .iter()
                    .filter_map(|q| match &resolver {
                        Some(addr) => resolver::forward_question(addr, &packet).unwrap(),
                        _ => Some(answer::DnsAnswer {
                            atype: q.qtype,
                            aclass: q.qclass,
                            name: q.name.clone(),
                            ttl: 10,
                            rdlength: 4,
                            rdata: AnswerData::ARecord(vec![8, 8, 8, 8]),
                        }),
                    })
                    .collect::<Vec<_>>();

                // Create response header by copying and modifying request header
                let header = packet.header;
                let mut response_header = DnsHeader::from(header.0);

                response_header.set_qr(true);
                response_header.set_ancount(answers.len() as u16);
                response_header.set_aa(false);
                response_header.set_tc(false);
                response_header.set_ra(false);
                response_header.set_z(0);
                response_header.set_rcode(if header.operation_code() == 0 { 0 } else { 4 });

                let questions_payload: Vec<u8> = packet
                    .questions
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

                response.extend(response_header.0);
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
    Ok(())
}
