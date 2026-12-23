//! Focused checks for the ring-LWE CKKS engine.

#[path = "../src/enc_ckks.rs"]
mod enc_ckks;

use enc_ckks::*;

#[test]
fn capabilities_are_truthful_and_self_test_passes() {
    let caps = self_test(0x51ee).unwrap();
    assert_eq!(caps["scheme"], "ring-lwe-ckks/leveled");
    assert_eq!(caps["bootstrapping"], false);
    assert_eq!(caps["n"], CKKS_N);
    assert_eq!(caps["slots"], CKKS_SLOTS);
    assert_eq!(caps["q_bits"], CKKS_Q_BITS);
}

#[test]
fn slots_encrypt_decrypt_roundtrip() {
    let key = CkksKey::new(101);
    let mut rng = 0x12345678u64;
    let vals = [0.25, -1.5, 2.0, 4.0, -8.0, 16.0];
    let ct = encrypt_slots(&key, &vals, &mut rng);
    let got = decrypt_slots(&key, &ct).unwrap();
    for (i, v) in vals.iter().enumerate() {
        assert!((got[i] - v).abs() < 5e-3, "slot {i}: {v} vs {}", got[i]);
    }
}

#[test]
fn ct_ct_mul_uses_relinearization_and_rescales() {
    let key = CkksKey::new(102);
    let mut rng = 0xabcdefu64;
    let a = encrypt_slots(&key, &[2.0, -3.0, 0.5, 4.0], &mut rng);
    let b = encrypt_slots(&key, &[5.0, 2.0, -4.0, 0.25], &mut rng);
    let c = ct_mul(&a, &b, &key.eval).unwrap();
    assert_eq!(c.level, 1);
    assert!((c.scale - CKKS_SCALE).abs() < 1e-6);
    let got = decrypt_slots(&key, &c).unwrap();
    let want = [10.0, -6.0, -2.0, 1.0];
    for (i, v) in want.iter().enumerate() {
        assert!((got[i] - v).abs() < 2e-2, "slot {i}: want {v}, got {}", got[i]);
    }
}

#[test]
fn slot_rotation_and_conjugation_work() {
    let key = CkksKey::new(103);
    let mut rng = 0x5555u64;
    let vals = [1.0, 2.0, 3.0, 4.0, 5.0];
    let ct = encrypt_slots(&key, &vals, &mut rng);
    let rot = rotate_slots(&ct, &key.eval, 2).unwrap();
    let got = decrypt_slots(&key, &rot).unwrap();
    for i in 0..vals.len() {
        let want = if i + 2 < vals.len() { vals[i + 2] } else { 0.0 };
        assert!((got[i] - want).abs() < 2.5e-1, "rot slot {i}: want {want}, got {}", got[i]);
    }
    let cvals = [(1.5, -2.0), (0.25, 4.0)];
    let cct = encrypt_complex_slots(&key, &cvals, &mut rng);
    let conj = conjugate_slots(&cct, &key.eval).unwrap();
    let gotc = decrypt_complex_slots(&key, &conj).unwrap();
    for (i, (re, im)) in cvals.iter().enumerate() {
        assert!((gotc[i].0 - re).abs() < 3.5e-1);
        assert!((gotc[i].1 + im).abs() < 3.5e-1);
    }
}

#[test]
fn scalar_multiply_and_level_accounting() {
    let key = CkksKey::new(104);
    let mut rng = 0x7777u64;
    let c = encrypt_scalar(&key, 3.0, &mut rng);
    let scaled = ct_scale(&c, 2.5).unwrap();
    assert_eq!(scaled.level, 1);
    assert!((decrypt_scalar(&key, &scaled).unwrap() - 7.5).abs() < 2e-2);
}

#[test]
fn ciphertext_and_eval_key_serialization_roundtrip() {
    let key = CkksKey::new(105);
    let mut rng = 0x9999u64;
    let c = encrypt_scalar(&key, 1.25, &mut rng);
    let bytes = serialize_ct(&c);
    let mut pos = 0usize;
    let c2 = deserialize_ct(&bytes, &mut pos).unwrap();
    assert_eq!(pos, bytes.len());
    assert!((decrypt_scalar(&key, &c2).unwrap() - 1.25).abs() < 5e-3);

    let kb = serialize_eval_key(&key.eval);
    let mut kpos = 0usize;
    let eval2 = deserialize_eval_key(&kb, &mut kpos).unwrap();
    assert_eq!(kpos, kb.len());
    let a = encrypt_scalar(&key, 7.0, &mut rng);
    let b = encrypt_scalar(&key, 6.0, &mut rng);
    let p = ct_mul(&a, &b, &eval2).unwrap();
    assert!((decrypt_scalar(&key, &p).unwrap() - 42.0).abs() < 1e-1);
}
