# PQC vs. Classical Cryptography Benchmark

A Rust microbenchmark comparing X25519 key exchange with ML-KEM-768, and Ed25519 signatures with ML-DSA-65. It measures operation latency and records key and message artifact sizes.

## Methodology

Each operation is measured in release mode using `std::time::Instant`. The benchmark performs 500 warm-up iterations followed by 10,000 timed iterations per operation. Setup performed before each timed operation is excluded. Five recorded runs (`results/run1.csv` through `results/run5.csv`) are summarized below: each reported statistic is the median of that statistic across the five runs. Times are in microseconds (`µs`).

The recorded CSVs do not include host hardware, operating system, kernel, or Rust toolchain details, so results should be treated as measurements from the original run environment and not directly generalized to other systems.

## Results

### Artifact sizes

| Algorithm | Public key (bytes) | Ciphertext / signature (bytes) | Shared secret (bytes) |
| :--- | ---: | ---: | ---: |
| X25519 | 32 | — | 32 |
| ML-KEM-768 | 1,184 | 1,088 | 32 |
| Ed25519 | 32 | 64 | — |
| ML-DSA-65 | 1,952 | 3,309 | — |

The X25519 shared secret is computed locally and is not transmitted. The ML-KEM ciphertext and signature sizes are transmitted artifacts; the ML-KEM shared secret is 32 bytes.

### Latency

| Operation | Median (µs) | p95 (µs) | p99 (µs) | Mean (µs) |
| :--- | ---: | ---: | ---: | ---: |
| X25519 key generation | 16.58 | 23.24 | 30.93 | 17.31 |
| X25519 Diffie–Hellman | 49.62 | 54.28 | 67.39 | 50.29 |
| ML-KEM-768 key generation | 13.05 | 17.53 | 23.66 | 13.53 |
| ML-KEM-768 encapsulation-key parsing | 8.54 | 14.04 | 16.77 | 9.21 |
| ML-KEM-768 encapsulation | 6.09 | 7.87 | 11.45 | 6.31 |
| ML-KEM-768 decapsulation | 9.83 | 12.57 | 18.30 | 10.17 |
| Ed25519 key generation | 16.68 | 21.57 | 32.13 | 17.29 |
| Ed25519 signing | 17.92 | 29.15 | 35.11 | 19.34 |
| Ed25519 verification | 33.56 | 49.34 | 60.29 | 36.53 |
| ML-DSA-65 key generation | 153.39 | 254.44 | 307.35 | 167.98 |
| ML-DSA-65 signing | 480.23 | 1,717.90 | 2,619.75 | 641.14 |
| ML-DSA-65 verification | 52.10 | 83.65 | 106.62 | 55.87 |

These measurements compare the operations implemented by the benchmark; they do not include network latency, protocol framing, or end-to-end handshake costs. In particular, X25519 Diffie–Hellman and ML-KEM encapsulation/decapsulation are different interfaces to key establishment, not identical operations.

## Reproduce

```bash
git clone https://github.com/EliasTria/pqc-vs-classical-bench.git
cd pqc-vs-classical-bench
cargo run --release > results/benchmark.csv
```

The command writes one run to `results/benchmark.csv`. The checked-in `run1.csv`–`run5.csv` files are the five runs used for the aggregate table; `summary.csv` contains their median latencies.
