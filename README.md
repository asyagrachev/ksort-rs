# ksort-rs

Sort key-value lines by key without pulling in a parser crate. The CLI is meant for small config snapshots, fixture files, and quick data triage.

## What it does

- Reads one file, one record per line.
- Splits each record at the first `=`.
- Trims keys and values before comparing.
- Skips blank lines and lines starting with `#`.
- Sorts lexicographically by default.
- Adds `--numeric` to compare integer keys as numbers when both sides parse.
- Adds `--reverse` to flip the final order.
- Writes sorted records to stdout.

## Usage

```
cargo run -- data.txt --numeric
```

Input:

```
10=ten
2=two
1=one
```

Output:

```
1=one
2=two
10=ten
```

Non-numeric keys fall back to plain string order, so mixed files do not fail the whole run.

## Caveats

- One `=` per record; the first one is the split point.
- Empty keys are errors, not skipped.
- Comments and blank lines are dropped from output.
- Numeric mode uses signed 128-bit integers.
- There is no in-place rewrite mode.

## Exit codes

- `0`: sorted output written.
- `1`: file read or record parse failed.
- `2`: command line usage error.

## Tests

```
cargo test
```

The suite covers argument parsing, delimiter errors, numeric ordering, reverse ordering, and mixed key fallback.
