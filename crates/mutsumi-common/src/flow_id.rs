use serde::{Deserialize, Serialize};
use std::net::IpAddr;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TransportProto {
    Tcp,
    Udp,
    Other(u8),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Endpoint {
    pub ip: IpAddr,
    pub port: u16,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct FlowId {
    pub proto: TransportProto,
    pub a: Endpoint,
    pub b: Endpoint,
}

impl FlowId {
    pub fn canonical(proto: TransportProto, src: Endpoint, dst: Endpoint) -> Self {
        let src_key = (src.ip, src.port);
        let dst_key = (dst.ip, dst.port);

        if src_key <= dst_key {
            Self { proto, a: src, b: dst }
        } else {
            Self { proto, a: dst, b: src }
        }
    }
}