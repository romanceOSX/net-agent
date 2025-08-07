use std::net::{SocketAddrV4, Ipv4Addr, UdpSocket};

struct Tla {
    name: String,
    address: u8,
}

struct NetAgent {
    socket: UdpSocket,
    tlas: Vec<Tla>,
}

trait AcfParser {
    fn parse(packet: &[u8]) -> Option<(u8, Vec<u16>)>;
}

impl NetAgent {
    fn send_address_claim(&self) {
    }
}

/*
 * Example
 */
#[derive(Debug)]
struct Header {
    version: u8,
    msg_type: u8,
    length: u16,
}

#[derive(Debug)]
enum Payload {
    Number(Vec<u16>),
    Text(String),
    DataRecord(DataRecord),
    Unknown(Vec<u8>),
}

#[derive(Debug)]
struct DataRecord {
    flag: u8,
    id: u32,
}

struct Message {
    header: Header,
    payload: Payload,
}

impl Header {
    fn parse(input: &[u8]) -> Option<(Self, &[u8])> {
        if input.len() < 4 {
            return None;
        }

        let version = input[0];
        let msg_type = input[1];
        let length = u16::from_be_bytes(input[2..4].try_into().ok()?); /* ... what? */
        Some((
            Header {
                version,
                msg_type,
                length,
            },
            &input[4..],
        ))
    }
}

impl Payload {
    fn parse(msg_type: u8, bytes: &[u8]) -> Option<Self> {
        match msg_type {
            1 => {
                //if 
            }
        }
    }
}

impl Message {
    fn parse(input: &[u8]) -> Option<Self> {
        let (header, rest) = Header::parse(input)?;
        let payload = Payload::parse(header.msg_type, &rest[..header.length as usize])?
        Some(Self {header, payload})
    }
}

fn main() {
    let s = UdpSocket::bind("0.0.0.0:17221").unwrap();
    s.set_broadcast(true).unwrap();

    let msg = "Some payload";

    println!("Sending \"{msg}\" through socket");

    s.send_to(msg.as_bytes(), SocketAddrV4::new(Ipv4Addr::new(255, 255, 255, 255), 17221)).unwrap();

    println!("Hello, world!");
}
