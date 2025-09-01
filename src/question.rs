use std::collections::BTreeMap;

use crate::header::HEADER_SIZE;

#[derive(Debug)]
pub struct DnsQuestion {
    pub qtype: u16,
    pub qclass: u16,
    pub domain: DnsDomain,
}

#[derive(Debug)]
pub struct DnsDomain {
    labels: Vec<String>,
}

enum LabelType {
    Literal(usize, String),
    Pointer(u16),
}

impl From<&DnsDomain> for Vec<u8> {
    fn from(domain: &DnsDomain) -> Self {
        let labels_size: usize = domain.labels.iter().map(|l| l.len()).sum();
        let mut result = Vec::with_capacity(labels_size + domain.labels.len() + 1);

        for label in &domain.labels {
            result.push(label.len() as u8);
            result.extend(label.as_bytes());
        }
        result.push(0);
        result
    }
}

impl From<DnsQuestion> for Vec<u8> {
    fn from(question: DnsQuestion) -> Vec<u8> {
        let domain = Vec::<u8>::from(&question.domain);

        // total size of all labels + each label size (byte) + null byte + 2 bytes for qclass and qtype
        let mut result = Vec::<u8>::with_capacity(domain.len() + 4);

        result.extend(domain);
        result.extend_from_slice(&question.qtype.to_be_bytes());
        result.extend_from_slice(&question.qclass.to_be_bytes());
        result
    }
}

pub fn parse_questions_from_slice(qdcount: u16, slice: &[u8]) -> Vec<DnsQuestion> {
    let mut iter = slice.iter().enumerate();
    let mut labels_map = BTreeMap::<u16, String>::new();
    let mut results = Vec::with_capacity(qdcount as usize);

    for _ in 0..qdcount {
        let mut labels = Vec::new();
        while let Some(ltype) = parse_label(&mut iter) {
            let label = match ltype {
                LabelType::Literal(offset, l) => {
                    labels_map.insert((offset + HEADER_SIZE) as u16, l.clone());
                    l
                }
                LabelType::Pointer(ptr) => labels_map
                    .get(&ptr)
                    .expect("Malformed packet. Cannot decompress a label.")
                    .clone(),
            };
            labels.push(label);
        }

        let qtype = read_u16_from_iter(&mut iter).unwrap_or(1); // "A" host address
        let qclass = read_u16_from_iter(&mut iter).unwrap_or(1); // "IN" internet

        results.push(DnsQuestion {
            domain: DnsDomain { labels },
            qtype,
            qclass,
        });
    }
    results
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
