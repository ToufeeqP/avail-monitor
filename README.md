# Avail Monitor

A command-line utility for monitoring Avail, a Substrate-based blockchain, offering functionalities to monitor blocks produced in an epoch and era, traverse chain blocks, fetch epoch block data, and determine secondary slot authors.

## Table of Contents
- [Features](#features)
- [Installation](#installation)
- [Usage](#usage)
- [Commands](#commands)
- [Examples](#examples)
- [Health Check](#health-check)

### Features
- Traverse the blockchain in reverse order and record storage values.
- Fetch the number of blocks produced in each epoch for the last `n` epochs.
- Determine secondary slot authors for specified epochs.
- Monitors chain to determine number of blocks produced in an epoch/era when it ends

### Installation
To use this tool, you'll need to have Rust installed on your machine. You can install Rust using [rustup](https://rustup.rs/).

1. Clone this repository:
   ```bash
   git clone https://github.com/ToufeeqP/avail-monitor.git
   cd avail-monitor
   ```

2. Build the project:

    ```bash
    cargo build --release
    ```

### Usage

You can invoke the tool by running the following command:

```bash
./target/release/avail-monitor --ws <WebSocket URL> <COMMAND> [options]
```

### Commands

The tool supports the following commands:
- `traverse`: Traverse the chain in reverse order from a start block to its parent until the end block is reached.
- `epoch-blocks`: Fetch the number of blocks produced in each epoch for the last n epochs.
- `secondary-authors`: Determine secondary slot authors for an epoch based on the block number at which the epoch started.
- `chain-monitor`: Monitors chain to determine number of blocks produced in an epoch/era when it ends.

### Examples

1. Traverse the chain

```bash
./target/release/avail-monitor --ws ws://127.0.0.1:9944 traverse 1000 500
```

2. Fetch epoch blocks

```bash
./target/release/avail-monitor --ws ws://127.0.0.1:9944 epoch-blocks 50
```

3. Find secondary authors

```bash
./target/release/avail-monitor --ws ws://127.0.0.1:9944 secondary-authors 100
```

4. Monitor chain

```bash
./target/release/avail-monitor --ws ws://127.0.0.1:9944 chain-monitor
```

Set `SLACK_WEBHOOK_URL` to enable Slack alerts.

### Health Check

For `chain-monitor`, check finalized block progress with
`curl -i http://localhost:3030/health`. Use `--health-port` before the
subcommand to change the port. The monitor exits if that port is unavailable.

| HTTP | JSON status | Meaning |
| --- | --- | --- |
| 503 | `starting` | No finalized block has finished processing since startup. |
| 200 | `healthy` | A newer finalized block finished processing within the last 120 seconds. |
| 503 | `stale` | No advance for at least 120 seconds. |

The JSON field `last_tracked_block` starts as `null`, then reports `number`,
`hash`, `tracked_at_unix_seconds` and `seconds_since_last_block`. Progress
updates after event handling and any Slack calls finish. A finality pause
or RPC outage can also cause a stale response. One-shot commands keep their
existing HTTP 200 response with the JSON string `"OK"`.

Example Kubernetes container probes (adjust the startup budget for your RPC):

```yaml
startupProbe:
  httpGet:
    path: /health
    port: 3030
  periodSeconds: 10
  failureThreshold: 18
livenessProbe:
  httpGet:
    path: /health
    port: 3030
  periodSeconds: 10
  failureThreshold: 3
```

Check the rendered deployment for these HTTP probes. A TCP port check
can succeed while block processing is stalled. Repeated liveness failures
trigger a container restart. Keep this endpoint internal.
