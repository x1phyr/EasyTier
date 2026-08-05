# AGENTS.md

## Cursor Cloud specific instructions

EasyTier is a Rust P2P mesh VPN. The main components are the Rust **core**
(`easytier-core` + `easytier-cli`), the **web console** (`easytier-web` Rust API
server + Vue frontend in `easytier-web/frontend`), and a **Tauri desktop GUI**
(`easytier-gui`). `easytier-mac/` is a planning placeholder only (no runnable
code yet). Standard build/test commands live in `CONTRIBUTING.md` and the CI
workflows under `.github/workflows/` (`test.yml`, `core.yml`, `gui.yml`) — prefer
those as the source of truth. The notes below are the non-obvious gotchas.

### Toolchain
- The core requires **Rust 1.93** (`rust-version = "1.93.0"`); it is installed and
  set as the default toolchain. `protoc`, `clang`/`llvm`, `musl-tools`, and the
  Tauri GUI libs (`libwebkit2gtk-4.1-dev`, `libgtk-3-dev`, etc.) are preinstalled
  in the environment snapshot.

### Build / lint / test (core)
- Dev build of the core: `cargo build -p easytier --bin easytier-core --bin easytier-cli`
  (binaries land in `target/debug/`). Debug builds are large (~500 MB each).
- Lint: `cargo fmt --all -- --check` and
  `cargo clippy -p easytier --all-targets --features full -- -D warnings`.
  The full-workspace clippy in CI also lints the Tauri app and web; it expects a
  frontend dist dir, so run `mkdir -p easytier-gui/dist` first if you lint the GUI crate.
- Tests use **nextest** and require **root** (they create network namespaces / TUN
  devices). Build the archive as the normal user, then run under sudo:
  `cargo nextest archive --archive-file /tmp/tests.tar.zst -p easytier --features full`
  then `sudo -E env "PATH=$PATH" cargo nextest run --archive-file /tmp/tests.tar.zst -E '<filter>' --test-threads 1 --no-fail-fast`.
  The `tests::three_node` integration tests are the heavy end-to-end suite; use an
  `-E` filter (e.g. `'test(tunnel::) and not test(bench)'`) for quick checks.

### Running the core (two-node mesh)
- Both nodes need `sudo` (TUN device creation). Give each node a distinct rpc
  portal via `-r <port>` and put `--no-listener` on the second node.
- IMPORTANT gotcha: a second node connecting to the first over `127.0.0.1` fails
  the handshake (`conn closed during wait handshake response` / connect `Timeout`).
  Connect using the first node's **real interface IP** instead — get it from
  `easytier-cli node` (the `Interface IPv4` row, e.g. `172.30.0.2`), then
  `-p tcp://<that-ip>:11010`.
- Query a running node via its rpc portal:
  `easytier-cli -p 127.0.0.1:<rpc-port> peer|route|node`.

### Web console
- Build frontend: `pnpm -r --filter "./easytier-web/*" build`.
- Run the API/config server: `cargo run -p easytier-web -- -d et.db`
  (REST API on `:11211`, config server on udp `:22020`).
- Frontend dev server: `cd easytier-web/frontend && pnpm dev` (Vite on `:5173`,
  proxies `/api` to `http://localhost:11211`). Set the "API Host" field in the
  login page to the dev-server origin so the proxy is used.
- User **registration requires solving a visual captcha** (PNG), so it can only be
  completed interactively in a browser, not via a plain scripted POST.

### Environment quirks
- `ss` does not report listening sockets in this sandbox; verify a service is up
  via `curl`, `/dev/tcp`, or the process log instead.
- `modprobe` and `ip` are not on sudo's `secure_path`; use full paths under
  `/usr/sbin/` if you need them (most tests do not).
- `pnpm install` prints "Ignored build scripts" for esbuild/vue-demi; this is
  harmless — the frontend builds and runs fine without approving them.
