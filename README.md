# pqc-vs-classical-bench
# Empirical Latency and Payload Overhead of FIPS 203 (ML-KEM-768) vs. X25519 on Constrained x86_64 Linux

## Abstract
We present a reproducible Rust micro-benchmark comparing classical Elliptic Curve Diffie-Hellman key exchange (**X25519**) against the post-quantum **ML-KEM-768** key encapsulation mechanism (**NIST FIPS 203**) on resource-constrained consumer hardware (`[X.X GB usable RAM]`, `[CPU model]`, antiX Linux). Across `[N]` measured trials following warm-up iterations in release mode, we report wire key/ciphertext sizes in bytes alongside `median`, `p95`, `p99`, and `mean` latency in microseconds. Our results quantify the concrete bandwidth-versus-compute trade-off when introducing post-quantum key establishment on lightweight systems.

## Experimental Setup & Methodology
* **Hardware:** `[CPU model]`, `[Total RAM]` total (`[Usable RAM]` available), `[Storage type/capacity]`
* **Operating System & Kernel:** antiX Linux (`[uname -r output]`)
* **Toolchain:** `rustc [version]`, `cargo [version]`, compiled with `--release`
* **Crates:** `ml-kem`, `x25519-dalek`, `rand_core` (see `Cargo.lock` for exact pinned versions)
* **Measurement Protocol:** Executed `[WARMUP]` untimed warm-up iterations followed by `[ITERATIONS]` timed iterations per operation using monotonic `std::time::Instant` measurements converted to microseconds (`µs`), with `std::hint::black_box` applied to prevent dead-code elimination.

## Results

### Wire Artifact Sizes
| Primitive / Operation | Public / Encap Key (Bytes) | Ciphertext / Secret Artifact (Bytes) |
| :--- | :---: | :---: |
| X25519 Key Exchange | 32 | 32 |
| ML-KEM-768 (FIPS 203) | 1184 | 1088 |

### Latency Distribution (`µs`)
| Operation | Median (`µs`) | p95 (`µs`) | p99 (`µs`) | Mean (`µs`) |
| :--- | :---: | :---: | :---: | :---: |
| X25519_KeyExchange | `[val]` | `[val]` | `[val]` | `[val]` |
| ML-KEM-768_Encap | `[val]` | `[val]` | `[val]` | `[val]` |
| ML-KEM-768_Decap | `[val]` | `[val]` | `[val]` | `[val]` |

## Discussion
* **Payload expansion:** Moving from 32-byte X25519 keys/shares to ML-KEM-768 increases key and ciphertext sizes by orders of magnitude, affecting packet framing, MTU fragmentation, and constrained memory/bandwidth budgets before symmetric session keys are established.
* **Tail latency (`p95` / `p99`):** Reporting percentiles alongside medians highlights OS scheduling jitter, background daemons, and thermal/power-state variance on low-RAM hardware rather than cherry-picking best-case runs.

## Threats to Validity & Limitations
* **Library & implementation scope:** Results measure specific Rust crate implementations on this host rather than formal side-channel resistance, constant-time assembly guarantees, or hardware-accelerated instructions.
* **Single-host environment:** Benchmarks run locally without network round-trip time (RTT), packet loss, TLS/protocol framing overhead, or multi-client concurrency contention.
* **Sample & OS noise:** Background processes on a constrained machine can introduce outlier spikes in `p99` latency; repeated runs under isolated conditions are needed for production capacity planning.

## Reproducibility
```bash
git clone [https://github.com/EliasTria/pqc-vs-classical-bench.git](https://github.com/EliasTria/pqc-vs-classical-bench.git)
cd pqc-vs-classical-bench
mkdir -p results
cargo run --release > results/benchmark.csv
