#[derive(Debug)]
pub struct Question {
    domains: Vec<Domain>,
    qclass: u16,
    qtype: u16,
}

#[derive(Debug)]
pub struct Domain {
    labels: Vec<String>,
}

impl Question {
    pub fn deserialize(qdcount: u16, slice: &[u8]) -> Self {
        parse_question(qdcount, slice)
    }
    pub fn serialize(&self) -> Vec<u8> {
        let (labels, len) = self.domains.iter().fold((0, 0), |(labels, len), domain| {
            let dlen: usize = domain.labels.iter().map(|l| l.len()).sum();
            (labels + domain.labels.len(), len + dlen)
        });

        let mut result = Vec::with_capacity(len + labels + 1 + 4);
        for domain in &self.domains {
            for label in &domain.labels {
                result.push(label.len() as u8);
                result.extend(label.as_bytes());
            }
        }
        result.push(0);
        result.extend_from_slice(&self.qtype.to_be_bytes());
        result.extend_from_slice(&self.qclass.to_be_bytes());
        result
    }
}

fn parse_question(qdcount: u16, question: &[u8]) -> Question {
    let mut iter = question.iter();
    let mut domains = Vec::with_capacity(2);

    for _ in 0..qdcount {
        if let Some(domain) = parse_domain(&mut iter) {
            domains.push(domain);
        }
    }

    let qtype = read_u16_from_iter(&mut iter).unwrap_or(1); // "A" host address
    let qclass = read_u16_from_iter(&mut iter).unwrap_or(1); // "IN" internet

    Question {
        domains,
        qtype,
        qclass,
    }
}

fn parse_domain<'a, I: Iterator<Item = &'a u8>>(iter: &mut I) -> Option<Domain> {
    let mut labels = Vec::with_capacity(3);
    while let Some(label) = parse_label(iter) {
        labels.push(label)
    }
    if labels.is_empty() {
        None
    } else {
        Some(Domain { labels })
    }
}

fn parse_label<'a, I: Iterator<Item = &'a u8>>(iter: &mut I) -> Option<String> {
    if let Some(&len) = iter.next() {
        if len > 0 {
            let mut label = String::with_capacity(len as usize);
            for _ in 0..len {
                if let Some(&ch) = iter.next() {
                    label.push(ch as char);
                }
            }
            return Some(label);
        }
    }
    None
}

fn read_u16_from_iter<'a, I: Iterator<Item = &'a u8>>(iter: &mut I) -> Option<u16> {
    let byte1 = iter.next()?;
    let byte2 = iter.next()?;
    Some(u16::from_be_bytes([*byte1, *byte2]))
}
