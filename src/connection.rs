use netstat2::{ProtocolSocketInfo, TcpState};
use std::net::IpAddr;

use crate::cli::SortKey;

// Column width constants for address formatting
pub const IPV4_ADDR_WIDTH: usize = 28;
pub const IPV6_ADDR_WIDTH: usize = 50;

#[derive(Debug)]
pub struct ConnectionInfo {
    pub proto_str: &'static str,
    pub laddr: IpAddr,
    pub lport: u16,
    pub raddr_str: String,
    pub rport: String,
    pub remote_ip: Option<IpAddr>,
    pub state: Option<TcpState>,
    pub state_s: &'static str,
    pub pid_opt: Option<u32>,
    pub proc_name: String,
    pub dns_host: Option<String>,
}

impl ConnectionInfo {
    pub fn has_remote_address(&self) -> bool {
        self.remote_ip.is_some() && self.remote_ip.map_or(false, |ip| !ip.is_unspecified())
    }

    pub fn is_ipv4(&self) -> bool {
        self.laddr.is_ipv4()
    }
}

pub fn sort_connections(connections: &mut Vec<ConnectionInfo>, sort_key: SortKey, descending: bool) {
    connections.sort_by(|a, b| {
        let order = match sort_key {
            SortKey::LocalPort => a.lport.cmp(&b.lport),
            SortKey::RemotePort => {
                // Parse remote ports, treating "-" as max value
                let a_rport = a.rport.parse::<u16>().unwrap_or(u16::MAX);
                let b_rport = b.rport.parse::<u16>().unwrap_or(u16::MAX);
                a_rport.cmp(&b_rport).then_with(|| a.lport.cmp(&b.lport))
            }
            SortKey::Pid => {
                let a_pid = a.pid_opt.unwrap_or(u32::MAX);
                let b_pid = b.pid_opt.unwrap_or(u32::MAX);
                a_pid.cmp(&b_pid)
            }
            SortKey::Process => a.proc_name.cmp(&b.proc_name),
            SortKey::Protocol => a.proto_str.cmp(&b.proto_str),
            SortKey::State => {
                // Define state priority
                let state_priority = |state: Option<TcpState>| -> u8 {
                    match state {
                        Some(TcpState::Established) => 1,
                        Some(TcpState::Listen) => 2,
                        Some(TcpState::SynSent) => 3,
                        Some(TcpState::SynReceived) => 4,
                        Some(TcpState::CloseWait) => 5,
                        Some(TcpState::FinWait1) => 6,
                        Some(TcpState::FinWait2) => 7,
                        Some(TcpState::Closing) => 8,
                        Some(TcpState::TimeWait) => 9,
                        Some(TcpState::LastAck) => 10,
                        Some(TcpState::Closed) => 11,
                        _ => 99,
                    }
                };
                state_priority(a.state).cmp(&state_priority(b.state))
            }
        };

        if descending {
            order.reverse()
        } else {
            order
        }
    });
}

pub fn fmt_remote(info: &ProtocolSocketInfo) -> (String, String) {
    match info {
        ProtocolSocketInfo::Tcp(t) => (t.remote_addr.to_string(), t.remote_port.to_string()),
        ProtocolSocketInfo::Udp(_) => ("-".into(), "-".into()) // UDP has no remote peer here
    }
}
