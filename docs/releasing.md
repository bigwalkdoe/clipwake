# Releasing ClipWake

## Checklist

1. Verify tests pass:
   ```bash
   cargo test -q
   ```
2. Build release binary:
   ```bash
   cargo build --release
   ```
3. Smoke-check CLI:
   ```bash
   ./target/release/cw --help
   ./target/release/cw status
   ```
4. Update version/changelog/docs as needed.
5. Tag and push:
   ```bash
   git tag vX.Y.Z
   git push origin vX.Y.Z
   ```

## Install from source

```bash
cargo install --path .
```

This installs `cw` and `clipwake` into `~/.cargo/bin/` by default.
