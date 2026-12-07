# mikrotik-mcp

> ⚠️ **Experimental.** APIs, tool surface, and config may change without
> notice. The project is **in active use and active development**. Issues and
> PRs are welcome, and breakage will be fixed quickly.

MCP (Model Context Protocol) server for MikroTik RouterOS. Exposes RouterOS
operations as MCP tools so AI agents can query and manage MikroTik devices.

## Status

Initial implementation: stdio MCP transport (`rmcp`), RouterOS REST client
(`reqwest`), tool surface in `src/server.rs`.

## Install

### From source

Requires Rust (stable). Install via [rustup](https://rustup.rs/).

```sh
git clone https://github.com/eljefedelrodeodeljefe/mikrotik-mcp.git
cd mikrotik-mcp
cargo build --release
```

The binary lands at `target/release/mikrotik-mcp`.

### With cargo install

<!-- x-release-please-start-version -->
```sh
cargo install --git https://github.com/eljefedelrodeodeljefe/mikrotik-mcp.git \
  --tag v0.10.0
```
<!-- x-release-please-end -->

This places `mikrotik-mcp` in `~/.cargo/bin/`.

## Configuration

The server authenticates to the RouterOS REST API with a username and
password (HTTP Basic auth). Provide them through environment variables and never
commit them.

### Required

| Variable | Description |
|----------|-------------|
| `MIKROTIK_HOST` | RouterOS host, no port: `192.168.88.1`, `router.lan`, `fd00::1`, or IPv6 link-local with a zone such as `fe80::1%eth0` ([link-local](#ipv6-link-local)) |
| `MIKROTIK_PASSWORD` | RouterOS password |

### Optional

| Variable | Default | Description |
|----------|---------|-------------|
| `MIKROTIK_USER` | `admin` | RouterOS username |
| `MIKROTIK_SCHEME` | `https` | `https`, or `http` (cleartext, see [TLS](#tls)) |
| `MIKROTIK_PORT` | `443` (`80` with `http`) | RouterOS REST API port |
| `MIKROTIK_CA_FILE` | — | PEM CA to verify the router against ([TLS](#tls)) |
| `MIKROTIK_TLS_INSECURE` | `false` | Accept any certificate (warns) |
| `MIKROTIK_TLS_VERIFY` | — | **Deprecated** inverse of `…_TLS_INSECURE` |
| `MIKROTIK_BACKUP_ENCRYPT` | `true` | Encrypt backups with `MIKROTIK_PASSWORD` |
| `MIKROTIK_ALLOW_WRITES` | `false` | Enable mutating tools |
| `MIKROTIK_BACKUP_SFTP_HOST` | — | Push backups here via SFTP (see [Backups](#backups)); enables SFTP export when set |
| `MIKROTIK_BACKUP_SFTP_PORT` | `22` | SFTP destination port |
| `MIKROTIK_BACKUP_SFTP_USER` | — | SFTP user (required with `…_HOST`) |
| `MIKROTIK_BACKUP_SFTP_PASSWORD` | — | SFTP password (required with `…_HOST`) |
| `MIKROTIK_BACKUP_SFTP_PATH` | — | Remote directory (default: login home dir) |

Boolean variables take `true`/`false`, `1`/`0` or `yes`/`no`, in any case.
Any other value, or a port that is not a number, stops the server at startup
with an error naming the variable.

### IPv6 link-local

A factory-default RouterOS device boots with `192.168.88.1`, which clashes with
the router already on the LAN; until it is configured it is reachable on its IPv6
link-local address. Find it with `ping -6 ff02::1%<nic>` and set
`MIKROTIK_HOST=fe80::…%<nic>` (brackets optional; the zone is an interface name or
its index).

Request URLs cannot hold a zone, so they name `routeros-link-local.invalid` and
the server resolves that name to the zoned address itself. No certificate names
that, so a zoned host needs `MIKROTIK_SCHEME=http` on a direct link or
`MIKROTIK_TLS_INSECURE=true`; with verification on, the server refuses to start.

## TLS

Every request carries the RouterOS user and password (HTTP Basic auth), so
the server verifies the router's certificate by default. A RouterOS device
usually serves a certificate no public CA signed, so point
`MIKROTIK_CA_FILE` at a PEM file holding the CA that signed the router's
`www-ssl` certificate. Only the certificates in that file are trusted then,
which pins the router. The certificate must name the address in
`MIKROTIK_HOST` (for an IP, an `IP:` subject-alt-name).

One way to set this up on the router:

```routeros
/certificate add name=local-ca common-name=local-ca \
  key-usage=key-cert-sign,crl-sign
/certificate sign local-ca
/certificate add name=www common-name=192.168.88.1 \
  subject-alt-name=IP:192.168.88.1 key-usage=tls-server
/certificate sign www ca=local-ca
/ip service set www-ssl certificate=www
/certificate export-certificate local-ca
```

Then download `cert_export_local-ca.crt` from **Files** and set
`MIKROTIK_CA_FILE` to it. A self-signed certificate can go in the file
directly as long as it is not marked as a CA: rustls refuses a CA
certificate presented as the server's own (`CaUsedAsEndEntity`).

`MIKROTIK_TLS_INSECURE=true` turns verification off. Anyone on the path can
then impersonate the router and collect its password, so the server logs a
warning on every start. `MIKROTIK_TLS_VERIFY` is the old name for the inverse
setting; it still works and logs a deprecation warning.

`MIKROTIK_SCHEME=http` talks to the plain `www` service and sends the password
in cleartext. It must be set explicitly: `MIKROTIK_PORT=80` on its own is
refused rather than quietly downgraded to http.

### Upgrading from 0.x

- Verification used to be off by default. A config that set neither variable
  now fails the TLS handshake against a router with a self-signed
  certificate. Set `MIKROTIK_CA_FILE` (preferred), or
  `MIKROTIK_TLS_INSECURE=true` to keep the old behaviour.
- A config with `MIKROTIK_PORT=80` needs `MIKROTIK_SCHEME=http` added.
- Boolean and port variables are parsed strictly: an unrecognised value stops
  the server at startup, and `TRUE`/`False` now mean what they say.
- `restore_backup` needs `confirm: true` in the call.

## Backups

`save_backup` writes an encrypted `.backup` on the device and then exports it
one of two ways:

- **SFTP push (recommended).** When `MIKROTIK_BACKUP_SFTP_HOST` is set, the
  router pushes the file to that host via `/tool fetch upload=yes mode=sftp`.
  The router only makes an **outbound** connection, so this works on a hardened
  device with inbound FTP disabled, and it is the right fit for a scheduled,
  no-operator backup. The file lands on the SFTP host; the `output_path`
  parameter is ignored.
- **FTP download (legacy).** With no SFTP host configured, the tool pulls the
  file to the local machine over FTP (port 21) and writes it to `output_path`.
  This requires the FTP service to be **enabled** on the device and sends the
  credentials in cleartext. Avoid it on hardened or management-locked routers.

`restore_backup` still uploads over FTP; SFTP-based restore is not
implemented yet. It reboots the device, so it refuses to run unless the call
carries `confirm: true`.

**FTP is insecure.** It sends `MIKROTIK_USER` and `MIKROTIK_PASSWORD`, and the
backup file, unencrypted over the network, so anyone on the path can read the
router's admin password. Locally, the server hands the credentials to `curl`
on its stdin (`curl --config -`), never on the command line, so other users on
the machine can't read them through `ps`.

## Disruptive tools

`reboot`, `install_package_update` and `upgrade_routerboard` take the device
down or rewrite its boot loader, so, like `restore_backup`, each refuses to
run unless the call carries `confirm: true` (and `MIKROTIK_ALLOW_WRITES=true`):

- `reboot` restarts the device. A router that closes the connection without
  answering counts as rebooting.
- `install_package_update` downloads the latest version on the update channel
  and reboots into it. Check with `get_package_update` and
  `check_for_updates: true` first. A router without internet access can take
  `.npk` files uploaded to **Files** instead, installed by `reboot`.
- `upgrade_routerboard` writes the RouterBOOT firmware shipped with the
  installed RouterOS. It takes effect at the next reboot, which it does not
  start.

`get_device_mode` is read-only. `/system device-mode update` waits until the
change is confirmed with the mode button or a cold reboot, and the change is
cancelled when its session ends. The REST API closes the session before that,
so change the device mode from a console session (SSH or the WinBox terminal)
kept open until it is confirmed.

## The write gate is a convenience guard

`MIKROTIK_ALLOW_WRITES=true` enables the mutating tools. Anyone who can set
the server's environment can set it. To enforce read-only access, use a
RouterOS user with `policy=read,api,rest-api` and no write policy.

## Injecting the secret

### Inline env

```sh
MIKROTIK_HOST=192.168.88.1 \
MIKROTIK_USER=admin \
MIKROTIK_PASSWORD='changeme' \
mikrotik-mcp
```

### `.env` file (local dev)

```sh
cp .env.example .env
$EDITOR .env
set -a; source .env; set +a
mikrotik-mcp
```

`.env` is `.gitignore`d.

### Claude Code / Claude Desktop MCP config

Register the server and pass secrets via the `env` field:

```json
{
  "mcpServers": {
    "mikrotik": {
      "command": "mikrotik-mcp",
      "env": {
        "MIKROTIK_HOST": "192.168.88.1",
        "MIKROTIK_USER": "mcp",
        "MIKROTIK_PASSWORD": "...",
        "MIKROTIK_CA_FILE": "/abs/path/to/router-ca.pem"
      }
    }
  }
}
```

Or via the Claude Code CLI:

```sh
claude mcp add mikrotik mikrotik-mcp \
  -e MIKROTIK_HOST=192.168.88.1 \
  -e MIKROTIK_USER=mcp \
  -e MIKROTIK_PASSWORD=... \
  -e MIKROTIK_CA_FILE=/abs/path/to/router-ca.pem
```

#### Running from a cargo checkout

If you haven't installed the binary, point the config at `cargo` and run from
the source tree:

```json
{
  "mcpServers": {
    "mikrotik": {
      "command": "cargo",
      "args": [
        "run",
        "--quiet",
        "--release",
        "--manifest-path",
        "/abs/path/to/mikrotik-mcp/Cargo.toml"
      ],
      "env": {
        "MIKROTIK_HOST": "192.168.88.1",
        "MIKROTIK_USER": "mcp",
        "MIKROTIK_PASSWORD": "...",
        "MIKROTIK_CA_FILE": "/abs/path/to/router-ca.pem"
      }
    }
  }
}
```

`--quiet` keeps cargo's build chatter off stdout (MCP uses stdout for the
protocol). The CLI equivalent:

```sh
claude mcp add mikrotik cargo \
  -e MIKROTIK_HOST=192.168.88.1 \
  -e MIKROTIK_USER=mcp \
  -e MIKROTIK_PASSWORD=... \
  -e MIKROTIK_CA_FILE=/abs/path/to/router-ca.pem \
  -- run --quiet --release --manifest-path /abs/path/to/mikrotik-mcp/Cargo.toml
```

#### Hot reload with bacon

A `bacon.toml` is included. With Claude Code wired to `cargo run` (above),
keep a `bacon` instance running in the repo for hot reload:

```sh
cargo install bacon   # one-time
bacon                  # default job: cargo build
```

Workflow:

1. Claude Code launches the MCP server via `cargo run`.
2. `bacon` watches `src/` and rebuilds on save.
3. The rebuild swaps the binary → the running server exits → Claude Code
   auto-restarts it with the new build. No Claude restart needed.

Other jobs: `bacon check`, `bacon clippy`.

## Development

Pre-commit hooks (rustfmt, clippy, editorconfig, markdownlint, basic
hygiene) live in `.pre-commit-config.yaml`. Run them with [prek][prek],
the Rust reimplementation of pre-commit:

```sh
prek install            # one-time: install git hook
prek run --all-files    # run all hooks against the whole tree
```

[prek]: https://github.com/j178/prek

## Releases

Releases are cut by [release-please][rp] using conventional-commit messages.
It watches **`main`**: as commits land, it maintains a release PR, and merging
that PR tags the version, creates a GitHub release, and uploads prebuilt
binaries (Linux/macOS, x86_64 + arm64).

Pre-releases (`v0.2.0-rc.1`, …) used to be cut from a `develop` branch. That
branch is gone, so no pre-releases are produced today. The release workflow
still skips pre-release tags if any are ever created again, and no binaries
are uploaded for them.

Trigger manually with **Actions → Release → Run workflow** (workflow_dispatch).

Commit prefixes that affect the version:

- `feat: …` → minor bump
- `fix: …`, `perf: …` → patch bump
- `feat!: …` or `BREAKING CHANGE:` footer → major bump

[rp]: https://github.com/googleapis/release-please

## SBOM & vulnerability scanning

Every release ships a Software Bill of Materials, generated with [Syft][syft] and
attached to the GitHub release as two assets:

- `mikrotik-mcp-<tag>-sbom.cdx.json`: CycloneDX
- `mikrotik-mcp-<tag>-sbom.spdx.json`: SPDX

Both formats are published so you can feed the SBOM to whichever tooling you already
run. Release assets don't expire, so a given
version's SBOM stays retrievable for as long as the release does.

The same SBOM is scanned for known vulnerabilities with [Grype][grype], weekly
and on every release. The weekly run fails on Critical/High findings that have a
fix available; the release-time run reports only, so a finding can't leave a
release half-published.

The SBOM describes the resolved `Cargo.lock`, which is a **superset** of what
gets compiled: Cargo records optional dependencies of dependencies even when the
feature that would enable them is off. If you are assessing a finding against this
crate, check `cargo tree -i <crate>` first. A crate absent from the build graph
never reaches the binary.

[syft]: https://github.com/anchore/syft
[grype]: https://github.com/anchore/grype

## License

MIT
