# wwwtrack

A Network Connection Analyzer for Terminal Environments

## Overview

`wwwtrack` is a command-line tool for monitoring and analyzing network connections with process identification and reverse DNS resolution. The application provides color-coded output with flexible sorting and filtering options, designed for system administrators and developers who need detailed network connection visibility.

## Key Features

- Color-coded terminal output for connection states and protocols
- Automatic reverse DNS (PTR) resolution for remote addresses
- Multiple sorting options: local port, remote port, PID, process name, protocol, connection state
- Separate display sections for IPv4 and IPv6 with optimized column widths
- Real-time monitoring with configurable refresh intervals
- Protocol filtering (TCP, UDP, or both)
- Verbose mode for extended connection details
- Process identification with PID and process name mapping

## Example Output

![alt text](image.png)

```
═══════════════════════════════════════════════════════════
Snapshot @ 2025-11-01T12:34:56Z (48 total)
═══════════════════════════════════════════════════════════

▼ IPv4 -- Active Connections -- (25 sockets)
PROTO  LOCAL ADDRESS              REMOTE ADDRESS             STATE         PID      PROCESS
──────────────────────────────────────────────────────────────────────────────────────────
TCP    192.168.1.100:443          93.184.216.34:80          ESTABLISHED   1234     chrome
TCP    10.0.0.5:8080              1.2.3.4:55123             ESTABLISHED   5678     node
  └─ DNS: example.com

▼ IPv4 -- Listening / Local Sockets -- (18 sockets)
PROTO  LOCAL ADDRESS              REMOTE ADDRESS             STATE         PID      PROCESS
──────────────────────────────────────────────────────────────────────────────────────────
TCP    0.0.0.0:80                 -:-                       LISTEN        890      nginx
TCP    127.0.0.1:3000             -:-                       LISTEN        1234     node

▼ IPv6 -- Active Connections -- (3 sockets)
PROTO  LOCAL ADDRESS                                        REMOTE ADDRESS                                       STATE         PID      PROCESS
───────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────
TCP    fe80::1234:5678:90ab:cdef:8080                      2001:db8::8a2e:370:7334:443                         ESTABLISHED   5678     firefox

▼ IPv6 -- Listening / Local Sockets -- (2 sockets)
PROTO  LOCAL ADDRESS                                        REMOTE ADDRESS                                       STATE         PID      PROCESS
───────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────
TCP    :::80                                                -:-                                                 LISTEN        890      nginx

═══════════════════════════════════════════════════════════
```

### Color Coding

- **ESTABLISHED**: Green
- **LISTEN**: Blue
- **TCP Protocol**: Cyan
- **UDP Protocol**: Magenta
- **TIME-WAIT, transitional states**: Cyan/Magenta
- **PID values**: Yellow
- **Process names**: Green
- **Error states**: Red

## Requirements

### System Requirements

- Rust 1.70 or later (edition 2021)
- Cargo build system

### Platform Support

- Windows
- Linux
- macOS

**Note:** Some functionality may require elevated privileges depending on the operating system.

## Installation

### Build from Source

```bash
git clone https://github.com/USERNAME/wwwtrack.git
cd wwwtrack
cargo build --release
```

The compiled binary will be available at `target/release/wwwtrack`.

## Usage

### Basic Usage

```bash
# Display current network connections (single snapshot)
wwwtrack

# Monitor connections with 5-second refresh interval
wwwtrack --interval 5
```

### Common Usage Patterns

```bash
# Sort connections by local port
wwwtrack --sort

# Sort by process name
wwwtrack --sort=process

# Enable reverse DNS resolution with sorting
wwwtrack --resolve --sort

# Filter TCP connections only with verbose output
wwwtrack --tcp-only --verbose --sort=state

# Sort by connection state in descending order
wwwtrack --sort=state --sort-desc
```

## Command-Line Options

| Option | Description |
|--------|-------------|
| `--interval <SECONDS>` | Refresh interval in seconds (0 = single snapshot, default: 0) |
| `--tcp-only` | Display only TCP connections |
| `--udp-only` | Display only UDP connections |
| `--resolve` | Enable reverse DNS (PTR) lookups for remote addresses |
| `-v, --verbose` | Enable verbose output with additional connection details |
| `--sort[=<KEY>]` | Sort connections by specified key (default: local-port) |
| `--sort-desc` | Reverse the sort order (descending) |
| `-h, --help` | Display help information |
| `-V, --version` | Display version information |

### Sort Keys

- `local-port` - Local port number (default)
- `remote-port` - Remote port number
- `pid` - Process ID
- `process` - Process name (alphabetical)
- `protocol` - Protocol type (TCP/UDP)
- `state` - Connection state

**Note:** When specifying a sort key, use the equals sign syntax: `--sort=pid`

## Build Configuration

The default build includes all features:
- Reverse DNS (PTR) lookups via `trust-dns-resolver` (baseline)
- Process identification via `sysinfo` (baseline)
- Network socket information via `netstat2` (baseline)

No optional features are currently available.

## Output Format

### Display Structure

The output is organized into four sections based on IP version and connection type:

1. **IPv4 -- Active Connections** - TCP connections with remote addresses
2. **IPv4 -- Listening / Local Sockets** - Listening sockets and local-only connections
3. **IPv6 -- Active Connections** - IPv6 TCP connections with remote addresses
4. **IPv6 -- Listening / Local Sockets** - IPv6 listening sockets and local-only connections

### Section Visibility

- Empty sections are hidden by default
- Use `--verbose` to display all sections including empty ones

### Column Layout

- **IPv4 sections**: 28-character address columns (optimized for standard IPv4:port format)
- **IPv6 sections**: 50-character address columns (accommodates longer IPv6 addresses)

### Additional Information

When enabled, supplementary data appears as indented sub-lines beneath connection entries:

- DNS hostnames (with `--resolve`)
- Verbose connection details (with `--verbose`)

## Technical Architecture

### Core Dependencies

- **netstat2** - Network statistics and socket information
- **sysinfo** - Process information and system data
- **trust-dns-resolver** - Asynchronous DNS resolution (baseline)
- **colored** - ANSI terminal color output
- **clap** - Command-line argument parsing with derive macros
- **tokio** - Asynchronous runtime for async operations
- **chrono** - Timestamp formatting
- **anyhow** - Error handling utilities
- **once_cell** - Lazy static initialization for DNS cache

### Design Decisions

- DNS resolution is included in the baseline build (not optional)
- Separate column widths for IPv4 (28 chars) and IPv6 (50 chars) prevent alignment issues
- Connections are split by IP version first, then by connection type
- Sorting is applied uniformly across all sections
- DNS lookup caching with 10-minute TTL to reduce redundant queries

## Roadmap

### Planned Features

- Web based interface
- Connection filtering by process name or PID
- Export functionality (JSON, CSV formats)
- Connection history tracking
- Bandwidth usage statistics
- GeoIP location data integration

## Development

### Building from Source

```bash
# Clone repository
git clone https://github.com/USERNAME/wwwtrack.git
cd wwwtrack

# Run tests
cargo test

# Run in development mode
cargo run -- --help

# Build optimized release binary
cargo build --release
```

### Code Structure

- **Single-file application**: `src/main.rs`
- **Connection data structure**: `ConnectionInfo`
- **Sorting implementation**: `sort_connections()`
- **Display functions**: `print_connection()`, `print_section_header()`, `print_connection_section()`

## Contributing

Contributions are welcome. Please follow these guidelines:

1. Fork the repository
2. Create a feature branch from `main`
3. Implement changes with appropriate tests
4. Ensure code compiles without warnings
5. Submit a pull request with clear description

## License

This software is licensed under BSD-3

## Acknowledgments

This project utilizes the following open-source libraries:

- netstat2
- sysinfo
- trust-dns-resolver
- colored
- clap
- tokio
- once_cell
- chrono
- anyhow
- Other dependencies listed in Cargo.toml
