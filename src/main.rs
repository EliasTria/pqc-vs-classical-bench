use std::hint::black_box;
use std::time::Instant;

use ed25519_dalek::{Signer as _, Verifier as _};
use ml_dsa::signature::{Keypair, Signer, Verifier};
use ml_dsa::MlDsa65;
use ml_kem::{
    kem::{Decapsulate, Encapsulate, Kem, KeyExport},
    EncapsulationKey768,
    MlKem768,
};
use rand_core::{OsRng, RngCore};
use x25519_dalek::{EphemeralSecret, PublicKey};

const WARMUP: usize = 500;
const ITERATIONS: usize = 10_000;

/// Times `op` only; `setup` and drop of the output are excluded.
fn bench<I, O>(
    name: &str,
    pk: usize,
    out: usize,
    mut setup: impl FnMut(usize) -> I,
    mut op: impl FnMut(I) -> O,
) {
    let mut t = Vec::with_capacity(ITERATIONS);
    for i in 0..WARMUP + ITERATIONS {
        let input = black_box(setup(i));
        let start = Instant::now();
        let output = black_box(op(input));
        let us = start.elapsed().as_nanos() as f64 / 1000.0;
        drop(output);
        if i >= WARMUP {
            t.push(us);
        }
    }
    t.sort_by(f64::total_cmp);
    let pct = |p: usize| t[(t.len() * p).div_ceil(100) - 1];
    let mean = t.iter().sum::<f64>() / t.len() as f64;
    println!(
        "{name},{pk},{out},{:.2},{:.2},{:.2},{mean:.2}",
        pct(50),
        pct(95),
        pct(99)
    );
}

fn seed() -> [u8; 32] {
    let mut s = [0u8; 32];
    OsRng.fill_bytes(&mut s);
    s
}

fn main() {
    println!("operation,public_key_bytes,output_bytes,median_us,p95_us,p99_us,mean_us");

    // X25519
    let peer = PublicKey::from(&EphemeralSecret::random_from_rng(OsRng));
    let keygen = || {
        let s = EphemeralSecret::random_from_rng(OsRng);
        let p = PublicKey::from(&s);
        (s, p)
    };
    bench("X25519_keygen", 32, 0, |_| (), |_| keygen());
    bench("X25519_dh", 32, 32, |_| keygen().0, |s| s.diffie_hellman(&peer));

    // ML-KEM-768
    let (dk, ek) = MlKem768::generate_keypair();
    let pk = ek.to_bytes().len();
    let (ct, ss) = ek.encapsulate();
    assert_eq!(dk.decapsulate(&ct), ss);
    let n = ct.len();
    bench("ML-KEM-768_keygen", pk, 0, |_| (), |_| MlKem768::generate_keypair());
    // Responder must parse the received key before encapsulating
    let ek_bytes = ek.to_bytes();
    bench("ML-KEM-768_ek_parse", pk, 0, |_| (), |_| {
        EncapsulationKey768::new(&ek_bytes).unwrap()
    });
    bench("ML-KEM-768_encaps", pk, n, |_| (), |_| ek.encapsulate());
    bench("ML-KEM-768_decaps", pk, n, |_| (), |_| dk.decapsulate(&ct));

    // Signatures: a new message each iteration
    let msg = |i: usize| {
        let mut m = [0u8; 64];
        m[..8].copy_from_slice(&(i as u64).to_le_bytes());
        m
    };

    let ed = ed25519_dalek::SigningKey::from_bytes(&seed());
    let ed_pk = ed.verifying_key();
    bench("Ed25519_keygen", 32, 0, |_| seed(), |s| {
        ed25519_dalek::SigningKey::from_bytes(&s)
    });
    bench("Ed25519_sign", 32, 64, msg, |m| ed.sign(&m));
    bench(
        "Ed25519_verify",
        32,
        64,
        |i| (msg(i), ed.sign(&msg(i))),
        |(m, s)| ed_pk.verify(&m, &s).unwrap(),
    );

    let ml = ml_dsa::SigningKey::<MlDsa65>::from_seed(&seed().into());
    let ml_pk = ml.verifying_key();
    let pk = ml_pk.encode().len();
    let n = ml.sign(&msg(0)).encode().len();
    bench("ML-DSA-65_keygen", pk, 0, |_| seed(), |s| {
        ml_dsa::SigningKey::<MlDsa65>::from_seed(&s.into())
    });
    bench("ML-DSA-65_sign", pk, n, msg, |m| ml.sign(&m));
    bench(
        "ML-DSA-65_verify",
        pk,
        n,
        |i| (msg(i), ml.sign(&msg(i))),
        |(m, s)| ml_pk.verify(&m, &s).unwrap(),
    );
}