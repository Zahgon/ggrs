use std::{
    io::ErrorKind,
    net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket},
};

use tracing::warn;

use crate::{network::messages::Message, NonBlockingSocket};

const RECV_BUFFER_SIZE: usize = 4096;

const IDEAL_MAX_UDP_PACKET_SIZE: usize = 508;

#[derive(Debug)]
pub struct UdpNonBlockingSocket {
    socket: UdpSocket,
    buffer: [u8; RECV_BUFFER_SIZE],
}

impl UdpNonBlockingSocket {
    
    pub fn bind_to_port(port: u16) -> Result<Self, std::io::Error> { panic!("STUB: not implemented") }
}

impl NonBlockingSocket<SocketAddr> for UdpNonBlockingSocket {
    fn send_to(&mut self, msg: &Message, addr: &SocketAddr) { panic!("STUB: not implemented") }

    fn receive_all_messages(&mut self) -> Vec<(SocketAddr, Message)> { panic!("STUB: not implemented") }
}
