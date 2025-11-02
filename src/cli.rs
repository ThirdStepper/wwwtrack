use clap::Parser;

#[derive(Debug, Clone, Copy, clap::ValueEnum)]
pub enum SortKey {
    LocalPort,
    RemotePort,
    Pid,
    Process,
    Protocol,
    State,
}

impl Default for SortKey {
    fn default() -> Self {
        SortKey::LocalPort
    }
}

#[derive(Parser, Debug)]
#[command(version, about = "Local network analyzer (ports, PIDs, peers)")]
pub struct Args {
    // Refresh interval in seconds
    #[arg(long, default_value_t = 0)]
    pub interval: u64,

    // Show only TCP/UDP (default: both)
    #[arg(long)]
    pub tcp_only: bool,

    #[arg(long)]
    pub udp_only: bool,

    /// Do reverse DNS (PTR) lookups for remote IPs
    #[arg(long)]
    pub resolve: bool,

    /// Show verbose output with additional details
    #[arg(short, long)]
    pub verbose: bool,

    /// Sort connections by the specified key. Use --sort alone to sort by local-port, or specify: local-port, remote-port, pid, process, protocol, state
    #[arg(long, value_enum, default_missing_value = "local-port", num_args = 0..=1, require_equals = true)]
    pub sort: Option<SortKey>,

    /// Reverse sort order (descending)
    #[arg(long)]
    pub sort_desc: bool,
}
