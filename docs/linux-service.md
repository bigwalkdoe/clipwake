# Linux Service (systemd --user)

ClipWake can run as a systemd user service.

## Install

1. Build or install `cw`:
   ```bash
   cargo install --path .
   ```
2. Copy the user unit:
   ```bash
   mkdir -p ~/.config/systemd/user
   cp contrib/systemd/user/clipwake.service ~/.config/systemd/user/
   ```
3. If `cw` is not at `~/.cargo/bin/cw`, edit `ExecStart=` in the copied unit.
4. Enable and start:
   ```bash
   systemctl --user daemon-reload
   systemctl --user enable --now clipwake.service
   ```

## Verify

```bash
systemctl --user status clipwake.service
cw status
```

## Logs

```bash
journalctl --user -u clipwake.service -f
```

## Security notes

- ClipWake is local-only and uses a user-owned Unix domain socket under `$XDG_RUNTIME_DIR`.
- The service runs as your user; do not install it as a system-wide root service.
- The template includes basic hardening (`NoNewPrivileges=yes`, `PrivateTmp=yes`). Review and adjust directives if your environment uses non-standard XDG paths.
