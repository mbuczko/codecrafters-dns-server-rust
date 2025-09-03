use std::mem;

use bitfield::bitfield;

pub const HEADER_SIZE: usize = mem::size_of::<DnsHeader<[u8; 12]>>();

bitfield! {
    pub struct DnsHeader(MSB0 [u8]);
    impl Debug;
    u16;
    pub packet_identitier,       set_id: 15, 0;         // 16 bits (0-15)
    pub query_response_id,       set_qr: 16;            // 1 bit (bit 16)
    pub operation_code,          set_opcode: 20, 17;    // 4 bits (17-20)
    pub authorative_answer,      set_aa: 21;            // 1 bit (bit 21)
    pub truncation,              set_tc: 22;            // 1 bit (bit 22)
    pub recursion_desired,       set_rd: 23;            // 1 bit (bit 23)
    pub recursion_available,     set_ra: 24;            // 1 bit (bit 24)
    pub reserved,                set_z: 27, 25;         // 3 bits (bit 25-27)
    pub response_code,           set_rcode: 31, 28;     // 4 bits (bit 31-28)
    pub question_count,          set_qdcount: 47, 32;   // 16 bits (bit 47-32)
    pub answer_record_count,     set_ancount: 63, 48;   // 16 bits (bit 63-48)
    pub authority_record_count,  set_nscount: 79, 64;   // 16 bits (bit 79-64)
    pub additional_record_count, set_arcount: 95, 80;   // 16 bits (bit 95-80)
}

impl From<&[u8]> for DnsHeader<[u8; HEADER_SIZE]> {
    fn from(buf: &[u8]) -> Self {
        let mut response_header_buf = [0u8; HEADER_SIZE];
        response_header_buf.copy_from_slice(&buf[..HEADER_SIZE]);

        DnsHeader(response_header_buf)
    }
}
