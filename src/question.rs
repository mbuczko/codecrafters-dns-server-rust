#[derive(Clone, Debug)]
pub struct DnsQuestion {
    pub name: Vec<String>,
    pub qtype: u16,
    pub qclass: u16,
}

impl DnsQuestion {
    pub fn sizeof(&self) -> usize {
        // u16 + u16 + size of labels (includes u8 length of each label and terminating null-byte)
        self.name.iter().map(|l| l.len()).sum::<usize>() + self.name.len() + 1 + 4
    }
}

impl From<DnsQuestion> for Vec<u8> {
    fn from(question: DnsQuestion) -> Vec<u8> {
        let mut result = Vec::<u8>::with_capacity(question.sizeof());

        for label in &question.name {
            result.push(label.len() as u8);
            result.extend(label.as_bytes());
        }
        result.push(0);

        result.extend_from_slice(&question.qtype.to_be_bytes());
        result.extend_from_slice(&question.qclass.to_be_bytes());
        result
    }
}
