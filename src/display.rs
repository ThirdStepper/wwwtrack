use colored::*;
use netstat2::TcpState;
use crate::cli::Args;
use crate::connection::ConnectionInfo;

/// Print a single connection with color-coded information
pub fn print_connection(conn: &ConnectionInfo, args: &Args, addr_width: usize) {
    // Color-coded state
    let state_colored = match conn.state {
        Some(TcpState::Listen)      => "LISTEN".bright_blue(),
        Some(TcpState::SynSent)     => "SYN-SENT".yellow(),
        Some(TcpState::SynReceived) => "SYN-RECV".yellow(),
        Some(TcpState::Established) => "ESTABLISHED".bright_green(),
        Some(TcpState::FinWait1)    => "FIN-WAIT1".magenta(),
        Some(TcpState::FinWait2)    => "FIN-WAIT2".magenta(),
        Some(TcpState::TimeWait)    => "TIME-WAIT".cyan(),
        Some(TcpState::CloseWait)   => "CLOSE-WAIT".magenta(),
        Some(TcpState::LastAck)     => "LAST-ACK".magenta(),
        Some(TcpState::DeleteTcb)   => "DELETE-TCB".red(),
        Some(TcpState::Closing)     => "CLOSING".magenta(),
        Some(TcpState::Closed)      => "CLOSED".bright_black(),
        Some(TcpState::Unknown)     => "UNKNOWN".red(),
        None => "".normal(),
    };

    // Color-coded protocol
    let proto_colored = match conn.proto_str {
        "TCP" => conn.proto_str.bright_cyan(),
        "UDP" => conn.proto_str.bright_magenta(),
        _ => conn.proto_str.normal(),
    };

    // Format addresses
    let local_addr_str = format!("{}:{}", conn.laddr, conn.lport);
    let remote_addr_str = format!("{}:{}", conn.raddr_str, conn.rport);

    // PID display
    let pid_str = conn.pid_opt.map(|p| p.to_string()).unwrap_or_else(|| "-".into());

    // Main connection line with dynamic width
    println!("{:<6} {:<width$} {:<width$} {:<13} {:<8} {}",
        proto_colored,
        local_addr_str.white(),
        remote_addr_str.bright_white(),
        state_colored,
        pid_str.yellow(),
        conn.proc_name.bright_green(),
        width = addr_width
    );

    // DNS info on separate indented lines
    if let Some(ref host) = conn.dns_host {
        println!("  {} {}", "└─ DNS:".bright_black(), host.cyan());
    }

    // Add verbose info if requested
    if args.verbose {
        if let Some(pid) = conn.pid_opt {
            println!("  {} {}", "└─ Details:".bright_black(),
                format!("PID={} State={}", pid, conn.state_s).bright_black());
        }
    }
}

/// Print section header with title and column names
pub fn print_section_header(title: &str, count: usize, addr_width: usize) {
    // Calculate total separator width based on columns
    // 6 (proto) + addr_width + addr_width + 13 (state) + 8 (pid) + spacing + process name space
    let separator_width = 6 + addr_width + addr_width + 13 + 8 + 20;

    println!("\n{} {} {} {}",
        "▼".bright_cyan(),
        title.bright_white().bold(),
        "--".bright_black(),
        format!("({} sockets)", count).bright_white()
    );

    println!("{:<6} {:<width$} {:<width$} {:<13} {:<8} {}",
        "PROTO".bright_white().bold(),
        "LOCAL ADDRESS".bright_white().bold(),
        "REMOTE ADDRESS".bright_white().bold(),
        "STATE".bright_white().bold(),
        "PID".bright_white().bold(),
        "PROCESS".bright_white().bold(),
        width = addr_width
    );

    println!("{}", "─".repeat(separator_width).bright_black());
}

/// Print an entire section of connections
pub fn print_connection_section(
    title: &str,
    connections: &[ConnectionInfo],
    args: &Args,
    addr_width: usize,
    show_empty: bool,
) {
    if connections.is_empty() && !show_empty {
        return;
    }

    print_section_header(title, connections.len(), addr_width);

    for conn in connections {
        print_connection(conn, args, addr_width);
    }
}
