use aes::cipher::{BlockEncrypt, KeyInit, generic_array::GenericArray};
use zeroize::{Zeroize, Zeroizing};

use crate::config::Algorithm;
use crate::keymem::{KeyMemory, SLOT};

pub fn fill_random(buf: &mut [u8]) -> Result<(), String> {
    getrandom::fill(buf).map_err(|e| format!("OS random source failed: {e}"))
}

pub fn hex_digit(nibble: u8, upper: bool) -> u8 {
    let t = if upper { b"0123456789ABCDEF" } else { b"0123456789abcdef" };
    t[(nibble & 0x0f) as usize]
}

pub fn to_hex(bytes: &[u8], upper: bool) -> Zeroizing<String> {
    let mut out = Zeroizing::new(String::with_capacity(bytes.len() * 2));
    for &b in bytes {
        out.push(hex_digit(b >> 4, upper) as char);
        out.push(hex_digit(b, upper) as char);
    }
    out
}

fn encrypt_zero(key: &[u8]) -> Option<[u8; 16]> {
    let mut block = GenericArray::from([0u8; 16]);
    match key.len() {
        16 => aes::Aes128::new_from_slice(key).ok()?.encrypt_block(&mut block),
        32 => aes::Aes256::new_from_slice(key).ok()?.encrypt_block(&mut block),
        _ => return None,
    }
    Some(block.into())
}

/// Key check value: the first three bytes of the key encrypting a zero block.
pub fn kcv(alg: Algorithm, key: &[u8]) -> Option<[u8; 3]> {
    if alg.is_legacy() {
        return None;
    }
    encrypt_zero(key).map(|b| [b[0], b[1], b[2]])
}

/// Non-reversible tag used to detect a repeated random output.
fn fingerprint(key: &[u8]) -> [u8; 16] {
    let mut k = Zeroizing::new([0u8; 32]);
    k[..key.len()].copy_from_slice(key);
    k[31] ^= key.len() as u8;
    encrypt_zero(&k[..]).unwrap_or_default()
}

pub struct Generated {
    pub slot: usize,
    pub kcv: Option<[u8; 3]>,
}

/// Fills the given slots with fresh keys straight from the OS CSPRNG. Fails
/// closed: on any error or health-test failure every slot written is wiped.
pub fn generate(mem: &KeyMemory, alg: Algorithm, slots: &[usize]) -> Result<Vec<Generated>, String> {
    let n = alg.bytes();
    let mut seen: Vec<[u8; 16]> = Vec::with_capacity(slots.len());
    let mut out = Vec::with_capacity(slots.len());
    for &slot in slots {
        let r = mem.write(slot, |buf: &mut [u8; SLOT]| -> Result<([u8; 16], Option<[u8; 3]>), String> {
            fill_random(&mut buf[..n])?;
            let key = &buf[..n];
            if key.iter().all(|&b| b == key[0]) {
                return Err("random output failed the stuck-value health test".into());
            }
            Ok((fingerprint(key), kcv(alg, key)))
        });
        match r {
            Ok((fp, kcv)) if !seen.contains(&fp) => {
                seen.push(fp);
                out.push(Generated { slot, kcv });
            }
            other => {
                for &s in slots {
                    mem.wipe(s);
                }
                seen.zeroize();
                return Err(match other {
                    Err(e) => e,
                    _ => "random output repeated: continuous health test failed".into(),
                });
            }
        }
    }
    seen.zeroize();
    Ok(out)
}

pub fn ct_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut d = 0u8;
    for (x, y) in a.iter().zip(b) {
        d |= x ^ y;
    }
    std::hint::black_box(d) == 0
}

#[derive(Clone)]
pub struct TestResult {
    pub name: &'static str,
    pub detail: String,
    pub passed: bool,
}

fn unhex(s: &str) -> Vec<u8> {
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect()
}

fn aes_kat(key: &str, pt: &str, ct: &str) -> bool {
    let key = unhex(key);
    let mut block = GenericArray::clone_from_slice(&unhex(pt));
    match key.len() {
        16 => aes::Aes128::new_from_slice(&key).unwrap().encrypt_block(&mut block),
        _ => aes::Aes256::new_from_slice(&key).unwrap().encrypt_block(&mut block),
    }
    block.as_slice() == unhex(ct).as_slice()
}

/// Power-on self tests in the spirit of FIPS 140-3: known-answer tests for
/// every algorithm used, plus RNG and secure-memory health checks.
pub fn self_tests(mem: &KeyMemory) -> Vec<TestResult> {
    let mut r = Vec::new();
    let mut add = |name, passed: bool, detail: &str| r.push(TestResult { name, passed, detail: detail.into() });

    add(
        "AES-128 known answer",
        aes_kat("000102030405060708090a0b0c0d0e0f", "00112233445566778899aabbccddeeff", "69c4e0d86a7b0430d8cdb78070b4c55a"),
        "FIPS 197 appendix C.1",
    );
    add(
        "AES-256 known answer",
        aes_kat(
            "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f",
            "00112233445566778899aabbccddeeff",
            "8ea2b7ca516745bfeafc49904b496089",
        ),
        "FIPS 197 appendix C.3",
    );
    add(
        "Key check value",
        kcv(Algorithm::Aes128, &unhex("000102030405060708090a0b0c0d0e0f")) == Some([0xc6, 0xa1, 0x3b]),
        "AES-ECB over a zero block, 24-bit",
    );
    add("Hex encoder", to_hex(&[0x00, 0x9f, 0xa5, 0xff], true).as_str() == "009FA5FF", "known answer");

    let mut a = Zeroizing::new([0u8; 32]);
    let mut b = Zeroizing::new([0u8; 32]);
    let rng = fill_random(&mut a[..]).and_then(|_| fill_random(&mut b[..]));
    let healthy = rng.is_ok() && a[..] != b[..] && a.iter().any(|&x| x != 0) && b.iter().any(|&x| x != 0);
    add(
        "Random source health",
        healthy,
        match rng {
            Err(_) => "OS random source unavailable",
            Ok(_) if healthy => "OS CSPRNG · repetition and stuck-value tests",
            Ok(_) => "repeated or stuck output",
        },
    );

    let slot = mem.capacity() - 1;
    mem.write(slot, |s| s.copy_from_slice(&[0xA5; SLOT]));
    let ok = mem.read(slot, |s| s.iter().all(|&x| x == 0xA5));
    mem.wipe(slot);
    add("Secure memory", ok, "guarded page round trip and wipe");
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn self_tests_pass() {
        let v = KeyMemory::new(8).unwrap();
        for t in self_tests(&v) {
            assert!(t.passed, "{}", t.name);
        }
    }

    #[test]
    fn generates_distinct_keys() {
        let v = KeyMemory::new(8).unwrap();
        let g = generate(&v, Algorithm::Aes256, &[0, 1, 2]).unwrap();
        assert_eq!(g.len(), 3);
        let a = v.read(0, |k| k.to_vec());
        let b = v.read(1, |k| k.to_vec());
        assert_ne!(a, b);
        assert_eq!(kcv(Algorithm::Aes256, &a), g[0].kcv);
        assert!(generate(&v, Algorithm::Arc4, &[3]).unwrap()[0].kcv.is_none());
        assert!(v.read(3, |k| k[5..].iter().all(|&x| x == 0)));
    }
}
