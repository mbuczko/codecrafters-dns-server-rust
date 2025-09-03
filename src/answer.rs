#[derive(Debug)]
pub struct DnsAnswer {
    pub name: Vec<String>,
    pub atype: u16,
    pub aclass: u16,
    pub ttl: u32,
    pub rdlength: u16,
    pub rdata: AnswerData,
}

#[derive(Debug)]
pub enum AnswerData {
    ARecord(Vec<u8>),
}

impl From<DnsAnswer> for Vec<u8> {
    fn from(answer: DnsAnswer) -> Vec<u8> {
        let mut result = Vec::new();

        // Add name (domain)
        for label in answer.name {
            result.push(label.len() as u8);
            result.extend(label.as_bytes());
        }
        result.push(0);

        // Add type, class, ttl, rdlength
        result.extend(answer.atype.to_be_bytes());
        result.extend(answer.aclass.to_be_bytes());
        result.extend(answer.ttl.to_be_bytes());
        result.extend(answer.rdlength.to_be_bytes());

        // Add rdata
        match answer.rdata {
            AnswerData::ARecord(data) => result.extend(data),
        }

        result
    }
}
