# crc-check

A small Rust command-line tool for checking files with CRC32 and Adler-32.
It streams the file in chunks, so it works on nginx access logs and other
files without loading everything into memory.

Run it from a checkout:

```sh
cargo run -- nginx-access.log --algo crc32
```

The command prints one line with the algorithm, an eight-digit hex checksum,
and the file name. Use `--algo adler32` for Adler-32 or `--algo both` for
both values.

Source: https://github.com/anadiesel/crc-check
