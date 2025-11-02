mod cli;
mod connection;
mod display;
mod dns;

use anyhow::{Ok, Result};
use chrono::Utc;
use clap::Parser;
use colored::*;
use netstat2::{
    get_sockets_info, AddressFamilyFlags, ProtocolFlags, ProtocolSocketInfo, TcpState,
};
use sysinfo::{Pid, System};

use cli::Args;
use connection::{ConnectionInfo, IPV4_ADDR_WIDTH, IPV6_ADDR_WIDTH, fmt_remote, sort_connections};
use display::print_connection_section;

fn main() -> Result<()> {
    let args = Args::parse();

    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?
        .block_on(run(args))
}

async fn run(args: Args) -> Result<()> {
    let af = AddressFamilyFlags::IPV4 | AddressFamilyFlags::IPV6;
    let proto = match(args.tcp_only, args.udp_only) {
        (true, false) => ProtocolFlags::TCP,
        (false, true) => ProtocolFlags::UDP,
        _ => ProtocolFlags::TCP | ProtocolFlags::UDP,
    };

    let mut sys = System::new_all();
    loop {
        sys.refresh_processes();

        let now = Utc::now();
        let socks = get_sockets_info(af, proto)?;

        // Collect all connection info
        let mut connections: Vec<ConnectionInfo> = Vec::new();

        for si in socks {
            let pid_opt = si.associated_pids.first().copied();

            let (proto_str, laddr, lport, state) = match si.protocol_socket_info {
                ProtocolSocketInfo::Tcp(ref t) => (
                    "TCP",
                    t.local_addr,
                    t.local_port,
                    Some(t.state),
                ),
                ProtocolSocketInfo::Udp(ref u) => (
                    "UDP",
                    u.local_addr,
                    u.local_port,
                    None,
                ),
            };

            let (raddr_str, rport) = fmt_remote(&si.protocol_socket_info);

            // Extract the remote IP address for DNS lookups
            let remote_ip = match &si.protocol_socket_info {
                ProtocolSocketInfo::Tcp(t) => Some(t.remote_addr),
                ProtocolSocketInfo::Udp(_) => None,
            };

            let proc_name = pid_opt
                .and_then(|p| sys.process(Pid::from_u32(p)))
                .map(|p| p.name().to_string())
                .unwrap_or_else(|| "-".into());

            // State string for ConnectionInfo
            let state_s = match state {
                Some(TcpState::Listen)      => "LISTEN",
                Some(TcpState::SynSent)     => "SYN-SENT",
                Some(TcpState::SynReceived) => "SYN-RECV",
                Some(TcpState::Established) => "ESTABLISHED",
                Some(TcpState::FinWait1)    => "FIN-WAIT1",
                Some(TcpState::FinWait2)    => "FIN-WAIT2",
                Some(TcpState::TimeWait)    => "TIME-WAIT",
                Some(TcpState::CloseWait)   => "CLOSE-WAIT",
                Some(TcpState::LastAck)     => "LAST-ACK",
                Some(TcpState::DeleteTcb)   => "DELETE-TCB",
                Some(TcpState::Closing)     => "CLOSING",
                Some(TcpState::Closed)      => "CLOSED",
                Some(TcpState::Unknown)     => "UNKNOWN",
                None => "",
            };

            // Collect DNS info separately for multi-line display
            let mut dns_host: Option<String> = None;

            if let Some(raddr) = remote_ip {
                if args.resolve && !raddr.is_unspecified() {
                    if let Some(host) = dns::reverse(raddr).await {
                        dns_host = Some(host);
                    }
                }
            }

            // Add to connections vector
            connections.push(ConnectionInfo {
                proto_str,
                laddr,
                lport,
                raddr_str,
                rport,
                remote_ip,
                state,
                state_s,
                pid_opt,
                proc_name,
                dns_host,
            });
        }

        // Split by IP version first
        let (mut ipv4_connections, mut ipv6_connections): (Vec<_>, Vec<_>) =
            connections.into_iter().partition(|c| c.is_ipv4());

        // Sort both IP version groups
        if let Some(sort_key) = args.sort {
            sort_connections(&mut ipv4_connections, sort_key, args.sort_desc);
            sort_connections(&mut ipv6_connections, sort_key, args.sort_desc);
        } else {
            // Default: sort by process name when no sort flag provided
            ipv4_connections.sort_by(|a, b| a.proc_name.cmp(&b.proc_name));
            ipv6_connections.sort_by(|a, b| a.proc_name.cmp(&b.proc_name));
        }

        // Split IPv4 into active vs listening
        let (ipv4_active, ipv4_listening): (Vec<_>, Vec<_>) =
            ipv4_connections.into_iter().partition(|c| c.has_remote_address());

        // Split IPv6 into active vs listening
        let (ipv6_active, ipv6_listening): (Vec<_>, Vec<_>) =
            ipv6_connections.into_iter().partition(|c| c.has_remote_address());

        let total_count = ipv4_active.len() + ipv4_listening.len() + ipv6_active.len() + ipv6_listening.len();

        // Print header
        println!("\n{}", "═".repeat(110).bright_cyan());
        println!("{} {} {} {}",
            "Snapshot @".bright_white().bold(),
            now.to_rfc3339().bright_yellow(),
            format!("({} total)", total_count).bright_white(),
            "".normal()
        );
        println!("{}", "═".repeat(110).bright_cyan());

        // Print IPv4 sections
        print_connection_section(
            "IPv4 -- Active Connections",
            &ipv4_active,
            &args,
            IPV4_ADDR_WIDTH,
            args.verbose,
        );

        print_connection_section(
            "IPv4 -- Listening / Local Sockets",
            &ipv4_listening,
            &args,
            IPV4_ADDR_WIDTH,
            args.verbose,
        );

        // Print IPv6 sections
        print_connection_section(
            "IPv6 -- Active Connections",
            &ipv6_active,
            &args,
            IPV6_ADDR_WIDTH,
            args.verbose,
        );

        print_connection_section(
            "IPv6 -- Listening / Local Sockets",
            &ipv6_listening,
            &args,
            IPV6_ADDR_WIDTH,
            args.verbose,
        );

        // Bottom separator
        println!("\n{}", "═".repeat(110).bright_cyan());

        if args.interval == 0 {
            break;
        } else {
            tokio::time::sleep(std::time::Duration::from_secs(args.interval)).await;
        }
    }
    Ok(())
}