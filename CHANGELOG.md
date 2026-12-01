# Changelog

All notable changes to this project are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions are MAJOR.MINOR.PATCH with no component above 9.

## [Unreleased]

## [0.1.7] - 2026-12-01

### Added

- The `commit` script prints the files it is about to commit, one per line with a status letter (`A`, `M`, `D` or `R`), before it commits.

## [0.1.6] - 2026-12-01

### Added

- `--count <N>` on the `trout` wrapper script sets how many times `--testip` pings the address before it is considered down. The default is 5.
- `--interval <SECONDS>` on the `trout` wrapper script sets the wait between `--testip` pings, in seconds, with an optional `s` suffix such as `30s`. The default is 30 seconds.
- `--testip` now stops at the first reply and leaves the plug alone. It power cycles the plug only after every ping in the count has failed.

## [0.1.5] - 2026-12-01

### Changed

- The `--interval <SECONDS>` flag is now `--offtime <SECONDS>`. `--interval` is removed, not kept as an alias. The default is still 30 seconds.

## [0.1.4] - 2026-12-01

### Fixed

- The `trout` wrapper script dropped all arguments when `--testip` was not given, so `./trout --ip <IP> --get status` failed with a missing-argument error. The arguments are now passed through unchanged.

## [0.1.3] - 2026-12-01

### Added

- `--dryrun` shows what would be done without changing anything. It logs in to read the plug's state, then prints the planned `--power` action or the config file it would create, and performs neither.

## [0.1.2] - 2026-12-01

### Added

- `--interval <SECONDS>` sets how long `--power cycle` keeps the plug off before turning it on. The default is 30 seconds. It also applies to `--testip` cycles, because the wrapper passes it through.

### Changed

- `--power cycle` waits 30 seconds by default instead of 5.

## [0.1.1] - 2026-12-01

### Added

- `--testip <IP or hostname>` on the `trout` wrapper script pings that address. If it does not reply, the plug given by `--ip` is power cycled. If it replies, the plug is left alone. Without `--testip` the script behaves as before.

## [0.1.0] - 2026-12-01

### Added

- Adds one-step staging, commit and optional push of all changes. The message is the `CHANGELOG.md` entry for the version in `Cargo.toml`. Run `./commit` to commit, or `./commit --push` to also push to the upstream branch.

## [0.0.9] - 2026-12-01

### Added

- `--plug` is accepted as another name for `--ip`, so `--plug 192.168.11.86` works.

## [0.0.8] - 2026-12-01

### Added

- `--set` is accepted as another name for `--power`, so `--set on`, `--set off` and `--set cycle` work.

## [0.0.7] - 2026-12-01

### Added

- `--power <on|off|cycle>` switches the plug on or off. `cycle` turns it off, waits 5 seconds, then turns it on. `reset` is accepted as another name for `cycle`.
- `--get` and `--power` are now mutually exclusive, and one of them is required.

## [0.0.6] - 2026-12-01

### Added

- Per-plug config file at `~/.trout/<IP or hostname>/config`, holding `username=` and `password=` lines. It is created with mode 0600 inside a 0700 directory.
- The config file is created the first time a login succeeds with both `--username` and `--password`. An existing file is never overwritten.
- When no flag is given, trout reads the credential from the environment, then from the config file.

### Changed

- Credential precedence is now: `--username`/`--password`, then `TAPO_USERNAME`/`TAPO_PASSWORD`, then the config file. Before, the environment variable won over the flag.
- `--ip` accepts a hostname as well as an IP address. It is rejected if it contains a path separator or is `.` or `..`, because it names a directory.

## [0.0.5] - 2026-12-01

### Added

- `--username <EMAIL>` and `--password <PASSWORD>` supply the Tapo account when `TAPO_USERNAME` or `TAPO_PASSWORD` is not set. The environment variables take precedence when both are given.

## [0.0.4] - 2026-12-01

### Added

- `trout` wrapper script in the project root. It builds the release binary when it is missing or out of date, then passes all its arguments to the program.

## [0.0.3] - 2026-12-01

### Added

- `--get status` prints `on` or `off` for the plug.

## [0.0.2] - 2026-12-01

### Added

- Basic program that logs in to a Tapo plug and reads its information.
- `--ip <IP>` sets the address of the plug.
- `--get info` prints the plug's nickname, model, firmware, network details and power state.
- The Tapo account is read from the `TAPO_USERNAME` and `TAPO_PASSWORD` environment variables.

## [0.0.1] - 2026-12-01

### Added

- Project scaffold: `README.md` describing trout, `Cargo.toml` for the Rust package, and this changelog.
