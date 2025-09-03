use std::net::UdpSocket;

use anyhow::bail;

use crate::{
    answer::DnsAnswer,
    header::{DnsHeader, HEADER_SIZE},
    message::DnsMessage,
};

pub fn forward_question(
    resolver: &String,
    packet: &DnsMessage,
) -> anyhow::Result<Option<DnsAnswer>> {
    println!("Forwarding to {}", resolver);

    // forward a single query only
    let mut header: DnsHeader<[u8; 12]> = DnsHeader::from(packet.header.0);
    header.set_qdcount(1);

    let question = packet
        .questions
        .first()
        .expect("At leat one question expected");

    let mut payload = Vec::with_capacity(HEADER_SIZE + question.sizeof());
    payload.extend(header.0);
    payload.extend(Vec::<u8>::from(question.clone()));

    // Create a new socket for outbound connections to avoid binding conflicts
    let outbound_socket = UdpSocket::bind("0.0.0.0:0")?;
    outbound_socket.send_to(&payload, resolver)?;

    let mut buf = [0; 512];
    match outbound_socket.recv_from(&mut buf) {
        Ok(_) => {
            let mut packet = DnsMessage::build(&buf)?;

            if !packet.answers.is_empty() {
                return Ok(Some(packet.answers.remove(0)));
            }
            return Ok(None);
        }
        Err(e) => println!("No response received: {}", e),
    }
    bail!("Forwarder returned malformed response");
}
