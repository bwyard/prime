# Security

## Reporting a problem

Please do not open a public issue. Use **Security → Report a vulnerability** on this repository.

## Supported versions

Only the latest version.

## What to know

- The crates only calculate. They read no files, open no connections and contain no unsafe code of their own.
- **The random numbers are for simulations, never for secrets.** Anyone who knows a seed knows every number after it.
- `cargo xtask deny` checks every dependency for known problems, licences and origin.
