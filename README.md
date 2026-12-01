![trout](trout.gif)

# trout

Version: 0.1.7

trout (Turn Router On/Off Using Tapo) power-cycles a Tapo smart plug attached to a router, written in Rust. It can read the plug's information and switch its power.

## Contents

- [Quick start](#quick-start)
- [Usage](#usage)
- [Output](#output)
- [Credentials](#credentials)
- [Running hourly with cron](#running-hourly-with-cron)
- [Development](#development)

## Quick start

Query a plug on your network. The `trout` script in the project root builds the program when needed and then runs it:

```sh
export TAPO_USERNAME='you@example.com'
export TAPO_PASSWORD='your-tapo-password'
./trout --ip 192.168.11.172 --get status
```

The script needs `cargo` on the `PATH`. It rebuilds the release binary (`target/release/trout`) only when it is missing or the sources have changed, and then passes every argument through unchanged.

## Usage

```text
./trout --ip <IP> --get <WHAT> [--username <EMAIL>] [--password <PASSWORD>]
./trout --ip <IP> --power <STATE> [--username <EMAIL>] [--password <PASSWORD>]
```

Give exactly one of `--get` or `--power`.

### Dry run

`--dryrun` runs the whole process and prints each step, but changes nothing. trout still logs in to the plug, because it needs the current state to describe a change. For example:

```text
$ ./trout --ip 192.168.11.172 --power cycle --dryrun
dry run: no changes will be made
dry run: logging in to 192.168.11.172
dry run: plug is currently on
dry run: would turn the plug off, wait 30 seconds, then turn it on
```

With a shorter off time, the planned wait changes to match:

```text
$ ./trout --ip 192.168.11.172 --power cycle --offtime 10 --dryrun
dry run: no changes will be made
dry run: logging in to 192.168.11.172
dry run: plug is currently on
dry run: would turn the plug off, wait 10 seconds, then turn it on
```

- With `--power`, the plug is not switched.
- With `--username` and `--password` on a first run, the config file is not created. The output says it would be.
- With `--get`, the read is harmless, so the output is the same as without `--dryrun`.
- Through the `trout` script, `--testip` still pings the address. If the ping fails, the cycle is only described.

### Running hourly with cron

To check the router every hour and power cycle the plug if the router does not answer, add this line with `crontab -e`:

```cron
# m h dom mon dow  command
0 * * * *  PATH=/usr/local/bin:/usr/bin:/bin /home/spindler/code/trout/trout --testip 192.168.11.1 --ip 192.168.11.172 >> "$HOME/.trout/trout.log" 2>&1
```

- Cron runs with a minimal `PATH`, so the line sets one that includes `cargo` and `ping`. Check the paths with `which cargo ping`.
- Use the absolute path to the `trout` script. The credentials come from `~/.trout/192.168.11.172/config`, which cron finds through `HOME`.
- The log goes to `~/.trout/trout.log`. Create the `~/.trout` folder first if it does not exist.
- A cycle happens only when all five pings fail, which takes about two minutes with the defaults. Check that the router address is right before you install the line, because a wrong address will power cycle the plug every hour.

### Connectivity check

The `trout` script also takes `--testip <IP or hostname>`. It pings that address, and if every ping fails, it power cycles the plug given by `--ip` (or `--plug`), using the same credentials options. If any ping gets a reply, the plug is left alone.

```sh
./trout --testip 192.168.11.1 --ip 192.168.11.172                    # 5 pings, 30s apart
./trout --testip 192.168.11.1 --ip 192.168.11.172 --count 5 --interval 30s
```

- `--count <N>` is the number of pings before the address is considered down. The default is `5`. It must be a whole number of at least 1.
- `--interval <SECONDS>` is the wait between pings, with an optional `s` suffix. The default is `30` (`30s`). There is no wait after the last ping.
- Pinging stops at the first reply. The plug is not touched if any ping succeeds.
- `--interval` and `--count` are for the ping test only, so they are rejected without `--testip`. They are not passed to the program. The `--interval` on the program (`--offtime` for the cycle length) is separate.
- `--testip` cannot be combined with `--get`, `--power` or `--set`, because it always power cycles the plug when the test fails.
- Without `--testip`, the script passes its arguments straight through, as before.
- The ping uses the system `ping` command and an IPv4 or IPv6 address or a hostname.

The compiled program accepts the same flags if it is run directly as `target/release/trout`.

| Flag | Value | Description |
| ---- | ----- | ----------- |
| `--ip <IP>` | IPv4 or IPv6 address, or hostname | Address of the Tapo plug. Required. `--plug` is an alias. It also names the config folder, see [Credentials](#credentials). |
| `--get <WHAT>` | `info` or `status` | What to read. Exactly one of `--get` and `--power` is required. |
| `--power <STATE>` | `on`, `off` or `cycle` (`reset` is the same as `cycle`) | Switch the plug. `cycle` turns it off, waits the `--offtime` seconds, then turns it on. `--set` is an alias for `--power`. |
| `--offtime <SECONDS>` | whole number of seconds, default `30` | How long `--power cycle` keeps the plug off. Ignored by `on` and `off`. |
| `--dryrun` | flag | Show what would happen without changing anything. See [Dry run](#dry-run). |
| `--username <EMAIL>` | email address | Tapo account email. Overrides `TAPO_USERNAME` and the config file. |
| `--password <PASSWORD>` | text | Tapo account password. Overrides `TAPO_PASSWORD` and the config file. |
| `-h`, `--help` | | Print help. |
| `-V`, `--version` | | Print the version. |

- `--get info` prints the full plug information.
- `--get status` prints the power state only.

## Output

`--get status` prints one word followed by a newline:

```text
on
```

or

```text
off
```

`--get info` prints one `label: value` line per field:

```text
nickname: <name>
model: <model>
type: <type>
device_id: <id>
ip: <ip>
mac: <mac>
fw_ver: <version>
hw_ver: <version>
ssid: <wifi network>
rssi: <signal strength in dBm>
status: on|off
on_time: <seconds since the last power change>s
```

`--power` prints the state it left the plug in, using the same words:

```text
on
```

For `--power cycle` (or `reset`) that is always `on`, the state after the power-up.

Errors are printed to standard error as `trout: <message>` and the exit code is 1. A successful run exits with 0.

There is no JSON output yet.

## Credentials

trout logs in to the plug with the TP-Link/Tapo account it was set up with. Each credential (username and password) is taken from the first of these that is set and non-empty:

1. The `--username` or `--password` flag.
2. The `TAPO_USERNAME` or `TAPO_PASSWORD` environment variable.
3. The config file for the plug, `~/.trout/<IP or hostname>/config`.

If none of them has a value, trout exits with an error that names all three places.

### Config file

The config file holds one `key=value` pair per line:

```text
username=you@example.com
password=your-tapo-password
```

Blank lines and lines starting with `#` are ignored. Values are trimmed of surrounding spaces.

- trout creates the file the first time a login succeeds with both `--username` and `--password` given, and only if the file does not exist yet. It never overwrites an existing file. Edit the file by hand to change saved credentials.
- The folder `~/.trout/<IP or hostname>/` is created with mode 0700 and the file with mode 0600, so only your user can read them.
- Example: `./trout --ip 192.168.11.172 --get status --username you@example.com --password secret` creates `~/.trout/192.168.11.172/config`. Later runs for that plug need no credentials.

### Security of credentials

A password passed as `--password` is visible in shell history and in the process list while trout runs. The environment variables and the config file avoid that exposure. The config file stores the password in plain text, protected only by its file permissions.

## Development

Run the tests:

```sh
cargo test
```

### Committing

The `commit` script in the project root stages everything with `git add -A` and commits it. The commit message comes from the `CHANGELOG.md` entry for the version in `Cargo.toml`:

- The subject is `<version>: <synopsis>`. The synopsis is the first sentence of the entry's first bullet, so open each entry's first bullet with a short summary ending in a full stop.
- The body is the entry's groups and bullets.

```sh
./commit          # stage and commit
./commit --push   # stage, commit, then push (sets the upstream if the branch has none)
```

Before committing, it prints the files being committed, one per line, with the git status letter: `A` for added, `M` for modified, `D` for deleted, `R` for renamed.

It stops without committing if the changelog has no entry for the current version, or if there is nothing to commit.

The version in `Cargo.toml`, the `Version:` line above and the newest `CHANGELOG.md` heading must agree. The test suite checks this.
