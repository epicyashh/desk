use tokio::net::{UdpSocket, TcpStream};
use std::net::SocketAddr;
use std::io;

pub struct Transport {
    udp_socket: Option<UdpSocket>,
    tcp_stream: Option<TcpStream>,
    peer_addr: Option<SocketAddr>,
}

impl Transport {
    pub async fn bind_udp(addr: &str) -> io::Result<Self> {
        let socket = UdpSocket::bind(addr).await?;
        Ok(Self {
            udp_socket: Some(socket),
            tcp_stream: None,
            peer_addr: None,
        })
    }
    
    pub fn connect_to(&mut self, addr: SocketAddr) {
        self.peer_addr = Some(addr);
    }
    
    pub async fn send(&self, data: &[u8]) -> io::Result<usize> {
        if let Some(socket) = &self.udp_socket {
            if let Some(addr) = self.peer_addr {
                return socket.send_to(data, addr).await;
            }
        }
        // Fallback or error
        Err(io::Error::new(io::ErrorKind::NotConnected, "No transport available"))
    }
}
