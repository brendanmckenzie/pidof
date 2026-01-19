# pidof

Find the process ID of a running program. A macOS-compatible replacement for the `pidof` utility.

## Installation

### From source via Cargo

```bash
cargo install --git https://github.com/brendanmckenzie/pidof
```

### From source (manual)

```bash
git clone https://github.com/brendanmckenzie/pidof
cd pidof
cargo build --release
cp ./target/release/pidof /usr/local/bin/
```

## Usage

```
pidof [OPTIONS] <PROGRAMS>...
```

### Options

| Option | Description |
|--------|-------------|
| `-s` | Single shot - only return one PID |
| `-o <PID>` | Omit processes with the given PID. Can be specified multiple times. Use `%PPID` to refer to the parent process |
| `-q` | Quiet mode - don't print PIDs, only set exit status |
| `-x` | Scripts too - also return PIDs of shells running the named scripts |
| `-h, --help` | Print help |
| `-V, --version` | Print version |

### Examples

Find the PID of a process:
```bash
pidof Finder
```

Find PIDs of multiple processes:
```bash
pidof zsh bash
```

Get only one PID:
```bash
pidof -s zsh
```

Check if a process is running (silent):
```bash
if pidof -q nginx; then
    echo "nginx is running"
fi
```

Find PIDs but exclude the calling shell:
```bash
pidof -o %PPID zsh
```

## Exit Status

- `0` - At least one matching process was found
- `1` - No matching processes found

## License

MIT
