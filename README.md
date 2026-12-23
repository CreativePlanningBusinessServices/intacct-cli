# intacct-cli

A single-binary Rust CLI wrapping the Sage Intacct REST API for AI agents and
scripting: multi-account OAuth (client-credentials and authorization-code flows),
object CRUD, filtered queries, schema discovery, async bulk jobs, composite
requests, saved views, exports, and stored reports. stdout is always exactly one
JSON value (errors are JSON on stderr too), so every command is pipeable to `jq`
without scraping human-readable text. Modeled on
[`netsuite-cli`](https://github.com/CreativePlanningBusinessServices/netsuite-cli).

## Install

**Release zip:** download the archive for your platform from the
[latest release](../../releases/latest), unzip, and put `intacct-cli` on your
`PATH`. Prebuilt for `aarch64-apple-darwin`, `x86_64-apple-darwin`,
`x86_64-pc-windows-msvc`, `x86_64-unknown-linux-musl`, and `aarch64-unknown-linux-musl`.

**From source:**

```bash
cargo install --path .
```

### Linux, containers and cloud sessions

The Linux binaries (`x86_64-unknown-linux-musl`, `aarch64-unknown-linux-musl`) are static, so they
run on any distribution, including Alpine and minimal images.

```bash
# or, without `gh`, the zip from https://github.com/CreativePlanningBusinessServices/intacct-cli/releases
gh release download -R CreativePlanningBusinessServices/intacct-cli --pattern "*$(uname -m)-unknown-linux-musl*"
unzip -o intacct-cli-*.zip && install -m 0755 intacct-cli "$HOME/.local/bin/"

export INTACCT_CLI_SECRET_STORE=file
az keyvault secret show --vault-name <vault> --name <secret> --query value -o tsv |
  intacct-cli app add myapp --client-id <CLIENT_ID> --client-secret-stdin
intacct-cli account add prod --company-id <COMPANY_ID> --flow client-credentials --user-id <USER_ID>
```

- **Credentials:** Linux has no credential store that works without a desktop login, so commands
  that need one fail until `INTACCT_CLI_SECRET_STORE=file` is set. That keeps credentials in
  `~/.config/intacct-cli/secrets/`, one file each, readable only by you and **not encrypted**.
  Anything running as the same user can read them, so use a low-privilege credential made for
  this purpose. To keep them off the disk, mount a tmpfs at `~/.config/intacct-cli`.
- **Use `--flow client-credentials`** for unattended work. Set `INTACCT_CLI_CLIENT_SECRET` or
  pipe the secret with `--client-secret-stdin`.
- **Browser logins** (`--flow auth-code`) need a person: add `--paste` and open the printed URL
  on any machine. The refresh token can be replaced on use, so do not copy an account between
  machines.
- **Setup scripts:** some cloud environments run the setup script before environment variables
  are set, and save its files for later sessions. Install the binary there, and add accounts in a
  step that runs in each session, such as a Claude Code SessionStart hook.
- **Network:** `HTTPS_PROXY` is honored, and the system CA store is trusted as well as the
  built-in roots, so a proxy that inspects HTTPS works. Allow `api.intacct.com`.

## Bootstrap (once per machine)

Register the client application once, then add accounts with just an alias and
company id — no per-account credential entry:

```bash
intacct-cli app add myapp --client-id <clientId>   # prompts for the secret once
intacct-cli account add prod --company-id <companyId> --flow client-credentials \
  --user-id <webServicesUserId>
intacct-cli account add acme --company-id <companyId2> --flow auth-code
intacct-cli account test        # verifies credentials end-to-end
```

`app add` also accepts `--client-secret <secret>` for one-step scripted setup
(it lands in shell history — prefer `$INTACCT_CLI_CLIENT_SECRET` or the prompt
when that matters). Accounts added this way store a *reference* to the app, so
after rotating the secret in the Sage console a single `intacct-cli app update
myapp` fixes every account at once. Passing `--client-id` to `account add`
still works and stores that account its own copy of the credentials (secret
via env var or prompt).

The first account added becomes the default; select others with `--account <alias>`
or `$INTACCT_ACCOUNT`. Prerequisites (admin, once per company): the Web Services
subscription enabled (Company > Admin > Subscriptions), a Web Services user, and
the app's client ID authorized (with that user ID) under Company > Setup >
Company > Security > Authorized Client Applications. A company without the Web
Services subscription fails every token request — both flows — with
`invalid_grant: The provided credentials are invalid`.

For the auth-code flow (`--flow auth-code`), the Sage app registration must list
`https://redirect.localtest.me/callback` as a redirect URI. That exact form is
forced by Sage: their console rejects `localhost` and any host:port combination,
and their WAF blocks authorize requests whose redirect URI contains `127.0.0.1`
— so the CLI uses `redirect.localtest.me`, a public DNS name that resolves to
127.0.0.1, and listens on 443 to keep the URI portless. The redirect hits a
local listener with a self-signed certificate, so the browser shows a warning —
proceed through it. If something on your machine already occupies port 443,
pass `--paste` instead: no listener is started, and you paste the browser's
final redirect URL back into the CLI.

## Commands

| You need | Command |
| --- | --- |
| One object by key (or comma-list) | `intacct-cli object get <application/object> <key[,key...]>` |
| Filtered/field-selected reads (the workhorse) | `intacct-cli query <application/object> --fields ... [--filter ...]` |
| Cheap key/id listing | `intacct-cli object list <application/object> [--all]` |
| Create / update / delete | `intacct-cli object create|update|delete ...` |
| An object's fields, types, relationships | `intacct-cli describe <application/object>` |
| What objects/services exist | `intacct-cli describe --list [--type object|service|workflow] [--filter REGEX]` |
| >500 records in one shot | `intacct-cli job submit ...` (async bulk) |
| Several calls in one round trip | `intacct-cli composite --data '[...]'` |
| Run a saved system/user view | `intacct-cli view run ...` |
| Export filtered data | `intacct-cli export ...` |
| Anything without a dedicated command | `intacct-cli raw <METHOD> <path> ...` |

Object paths are `application/object` (`accounts-payable/vendor`,
`general-ledger/journal-entry`), document types are
`application/document::Name` (quote it), custom objects are
`platform-apps/nsp::name`.

See `intacct-cli skill install` and [`skills/intacct-cli/SKILL.md`](skills/intacct-cli/SKILL.md)
for the full agent-facing usage guide (query filters, batch writes, idempotency
keys, multi-entity requests, owned objects, and gotchas), and
[`docs/superpowers/specs/2026-07-16-intacct-cli-design.html`](docs/superpowers/specs/2026-07-16-intacct-cli-design.html)
for the design spec.

## Exit codes

| Exit | kind | Meaning |
| --- | --- | --- |
| 1 | api | Sage Intacct returned an error. Read `message` + `details[]`; quote `supportId` when contacting Sage support. 422 = business-logic validation. |
| 2 | usage | Bad flags/arguments — fix the invocation. |
| 3 | auth | Token/credential problem. Run `intacct-cli account test`; re-add the account if refresh is lost. |
| 4 | network | Transport failure after retries — check connectivity and retry. |

## Development

```bash
cargo test --locked
cargo fmt --check
cargo clippy --all-targets -- -D warnings
```

### Live smoke tests

`tests/live_smoke.rs` exercises a configured account against the real Sage
Intacct API. It's excluded from `cargo test` by default (`#[ignore]`) and from
CI; run it manually against an account already added via `account add`:

```bash
INTACCT_LIVE_ALIAS=<alias> cargo test --test live_smoke -- --ignored --nocapture
```

### Release procedure

Tag and push to trigger the release workflow, which builds, zips, and publishes
binaries for macOS (arm64/x86_64), Windows (x86_64) and Linux (arm64/x86_64):

```bash
git tag vX.Y.Z && git push --tags
```

## Task

Basecamp: [Intacct CLI](https://basecamp.com/2808802/projects/8218129/todos/518814675) (todo 518814675, ERP Internal Projects)
