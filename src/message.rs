use std::collections::BTreeMap;

use anyhow::bail;

use crate::{
    answer::DnsAnswer,
    header::{DnsHeader, HEADER_SIZE},
    question::DnsQuestion,
};

pub struct DnsMessage<'a> {
    pub header: DnsHeader<&'a [u8]>,
    pub questions: Vec<DnsQuestion>,
    pub answers: Vec<DnsAnswer>,
}

enum LabelType {
    Literal(usize, String),
    Pointer(u16),
}

impl<'a> DnsMessage<'a> {
    pub fn build(slice: &'a [u8]) -> anyhow::Result<Self> {
        let header = DnsHeader(slice);
        let qdcount = header.question_count();
        let ancount = header.answer_record_count();

        let mut iter = slice[12..].iter().enumerate();
        let mut labels_map = BTreeMap::new();

        let mut questions = Vec::with_capacity(3);
        let mut answers = Vec::with_capacity(3);

        for _ in 0..qdcount {
            let (name, qtype, qclass) = parse_from_slice(&mut iter, &mut labels_map)?;
            questions.push(DnsQuestion {
                name,
                qtype,
                qclass,
            });
        }
        for _ in 0..ancount {
            let (name, atype, aclass) = parse_from_slice(&mut iter, &mut labels_map)?;
            let ttl = read_u32_from_iter(&mut iter).unwrap_or(10);
            let rdlength = read_u16_from_iter(&mut iter).unwrap_or_default();
            let mut rdata = Vec::with_capacity(rdlength as usize);

            for _ in 0..rdlength {
                if let Some((_, d)) = iter.next() {
                    rdata.push(*d);
                }
            }
            answers.push(DnsAnswer {
                name,
                atype,
                aclass,
                ttl,
                rdlength,
                rdata: crate::answer::AnswerData::ARecord(rdata),
            });
        }
        Ok(DnsMessage {
            header,
            questions,
            answers,
        })
    }
}

fn parse_from_slice<'a, I: Iterator<Item = (usize, &'a u8)>>(
    iter: &mut I,
    labels_map: &mut BTreeMap<u16, String>,
) -> anyhow::Result<(Vec<String>, u16, u16)> {
    let mut labels = Vec::new();
    while let Some(ltype) = parse_label(iter) {
        match ltype {
            LabelType::Literal(offset, l) => {
                labels_map.insert((offset + HEADER_SIZE) as u16, l.clone());
                labels.push(l)
            }
            LabelType::Pointer(ptr) => {
                if let Some(value) = labels_map.get(&ptr) {
                    labels.push(value.clone());
                    break;
                } else {
                    bail!("Pointer not found {ptr} -- {:?}", labels_map);
                }
            }
        };
    }

    let qtype = read_u16_from_iter(iter).unwrap_or(1); // "A" host address
    let qclass = read_u16_from_iter(iter).unwrap_or(1); // "IN" internet

    Ok((labels, qtype, qclass))
}

fn parse_label<'a, I: Iterator<Item = (usize, &'a u8)>>(iter: &mut I) -> Option<LabelType> {
    if let Some((offset, &byte_1)) = iter.next() {
        // compressed label, bytes_1 and byte_2 are the pointer
        if byte_1 & 0xC0 == 0xC0 {
            let (_, &byte_2) = iter
                .next()
                .expect("Malformed packet. Cannot decompress a label.");

            return Some(LabelType::Pointer(
                u16::from_be_bytes([byte_1, byte_2]) & 0x3FFF,
            ));
        } else
        // uncompressed label, byte_1 = length of label
        if byte_1 > 0 {
            let mut label = String::with_capacity(byte_1 as usize);
            for _ in 0..byte_1 {
                if let Some((_, &ch)) = iter.next() {
                    label.push(ch as char);
                }
            }
            return Some(LabelType::Literal(offset, label));
        }
    }
    None
}

fn read_u16_from_iter<'a, I: Iterator<Item = (usize, &'a u8)>>(iter: &mut I) -> Option<u16> {
    let (_, byte1) = iter.next()?;
    let (_, byte2) = iter.next()?;
    Some(u16::from_be_bytes([*byte1, *byte2]))
}

fn read_u32_from_iter<'a, I: Iterator<Item = (usize, &'a u8)>>(iter: &mut I) -> Option<u32> {
    let (_, byte1) = iter.next()?;
    let (_, byte2) = iter.next()?;
    let (_, byte3) = iter.next()?;
    let (_, byte4) = iter.next()?;
    Some(u32::from_be_bytes([*byte1, *byte2, *byte3, *byte4]))
}
