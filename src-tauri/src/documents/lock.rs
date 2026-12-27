//! The lock of Documents: AES-256-GCM from Windows itself (bcrypt.dll). A sealed piece is `12 random bytes | text | 16 bytes of
//! proof`. The proof also covers what the piece is, so the name of one paper cannot stand in the place of another.

use super::R;
use windows_sys::Win32::Security::Cryptography::*;

pub type Key = [u8; 32];
const NONCE: usize = 12;
const PROOF: usize = 16;
/// So many bytes a sealed piece has more than its text.
pub const MORE: u64 = (NONCE + PROOF) as u64;

/// `N` bytes that nobody can guess.
pub fn random<const N: usize>() -> R<[u8; N]> {
    let mut b = [0u8; N];
    getrandom::fill(&mut b).map_err(|e| e.to_string())?;
    Ok(b)
}

pub fn seal(key: &Key, what: &str, plain: &[u8]) -> R<Vec<u8>> {
    let nonce = random::<NONCE>()?;
    let mut proof = [0u8; PROOF];
    let text = run(key, what, nonce, &mut proof, plain, true)?;
    Ok([&nonce[..], &text, &proof].concat())
}

/// An error for another key, another piece or a changed byte: never half a text.
pub fn open(key: &Key, what: &str, sealed: &[u8]) -> R<Vec<u8>> {
    if sealed.len() < NONCE + PROOF { return Err(SHUT.into()); }
    let (nonce, rest) = sealed.split_at(NONCE);
    let (text, proof) = rest.split_at(rest.len() - PROOF);
    let mut proof: [u8; PROOF] = proof.try_into().unwrap_or_default();
    run(key, what, nonce.try_into().unwrap_or_default(), &mut proof, text, false)
}
const SHUT: &str = "This does not open with that key";

fn run(key: &Key, what: &str, mut nonce: [u8; NONCE], proof: &mut [u8; PROOF], input: &[u8], seal: bool) -> R<Vec<u8>> {
    use std::ptr::{null, null_mut};
    let size = u32::try_from(input.len()).map_err(|_| "That is too big")?;
    let mut about = what.as_bytes().to_vec();
    let info = BCRYPT_AUTHENTICATED_CIPHER_MODE_INFO {
        cbSize: size_of::<BCRYPT_AUTHENTICATED_CIPHER_MODE_INFO>() as u32, dwInfoVersion: 1, // BCRYPT_AUTHENTICATED_CIPHER_MODE_INFO_VERSION
        pbNonce: nonce.as_mut_ptr(), cbNonce: NONCE as u32,
        pbAuthData: about.as_mut_ptr(), cbAuthData: about.len() as u32,
        pbTag: proof.as_mut_ptr(), cbTag: PROOF as u32,
        ..Default::default()
    };
    let (mut out, mut wrote) = (vec![0u8; input.len()], 0u32);
    let (mut alg, mut k): (BCRYPT_ALG_HANDLE, BCRYPT_KEY_HANDLE) = (null_mut(), null_mut());
    // SAFETY: every pointer is to something that lives until the end of this function, with its own length beside it.
    let ok = unsafe {
        let mode = BCRYPT_CHAIN_MODE_GCM;
        let ok = BCryptOpenAlgorithmProvider(&mut alg, BCRYPT_AES_ALGORITHM, null(), 0) == 0
            && BCryptSetProperty(alg, BCRYPT_CHAINING_MODE, mode as *const u8, ("ChainingModeGCM".len() as u32 + 1) * 2, 0) == 0
            && BCryptGenerateSymmetricKey(alg, &mut k, null_mut(), 0, key.as_ptr(), key.len() as u32, 0) == 0
            && {
                let f = if seal { BCryptEncrypt } else { BCryptDecrypt };
                f(k, input.as_ptr(), size, &info as *const _ as *const _, null_mut(), 0, out.as_mut_ptr(), size, &mut wrote, 0) == 0
            };
        if !k.is_null() { BCryptDestroyKey(k); }
        if !alg.is_null() { BCryptCloseAlgorithmProvider(alg, 0); }
        ok
    };
    if !ok || wrote != size { return Err(if seal { "Windows could not lock this".into() } else { SHUT.into() }); }
    Ok(out)
}

/// A code to write down: 20 letters and digits, 100 bits. Without I, L, O and U, which look like others.
const LETTERS: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
pub fn new_code() -> R<String> {
    let c: String = random::<20>()?.iter().map(|b| LETTERS[(b & 31) as usize] as char).collect();
    Ok(spaced(&c))
}
fn spaced(c: &str) -> String { c.as_bytes().chunks(4).map(|x| String::from_utf8_lossy(x).into_owned()).collect::<Vec<_>>().join("-") }

/// Signs as they were typed: small letters, blanks and lines do not count, and an O is a zero.
pub fn clean(code: &str) -> String {
    code.chars().filter(|c| c.is_ascii_alphanumeric()).map(|c| match c.to_ascii_uppercase() { 'O' => '0', 'I' | 'L' => '1', c => c }).collect()
}
/// A whole code, None when it cannot be one.
pub fn typed(code: &str) -> Option<String> {
    let c = clean(code);
    (c.len() == 20 && c.bytes().all(|b| LETTERS.contains(&b))).then(|| spaced(&c))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sealed_piece_opens_only_as_itself() {
        let (key, other) = (random::<32>().unwrap(), random::<32>().unwrap());
        for text in [&b""[..], b"Passport", &vec![7u8; 100_000]] {
            let s = seal(&key, "card a", text).unwrap();
            assert_eq!(open(&key, "card a", &s).unwrap(), text);
            assert!(text.is_empty() || !s.windows(text.len()).any(|w| w == text));
            assert!(open(&other, "card a", &s).is_err() && open(&key, "card b", &s).is_err() && open(&key, "file a", &s).is_err());
            for at in [0, 12, s.len() - 1] { if at < s.len() { let mut bad = s.clone(); bad[at] ^= 1; assert!(open(&key, "card a", &bad).is_err(), "byte {at}"); } }
            assert_ne!(seal(&key, "card a", text).unwrap(), s, "the same text never looks the same");
        }
        assert!(open(&key, "card a", b"short").is_err());
    }

    /// The numbers of the standard, so another program could open it as well: AES-256-GCM, test case 16 of McGrew and Viega.
    #[test]
    fn it_is_the_standard_one() {
        let hex = |s: &str| (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect::<Vec<u8>>();
        let key: Key = hex("feffe9928665731c6d6a8f9467308308feffe9928665731c6d6a8f9467308308").try_into().unwrap();
        let plain = hex("d9313225f88406e5a55909c5aff5269a86a7a9531534f7da2e4c303d8a318a721c3c0c95956809532fcf0e2449a6b525b16aedf5aa0de657ba637b39");
        let mut proof = [0u8; 16];
        // The extra text of the standard is not UTF-8, so this compares the text alone: the proof does not change it.
        let got = run(&key, "", hex("cafebabefacedbaddecaf888").try_into().unwrap(), &mut proof, &plain, true).unwrap();
        assert_eq!(got, hex("522dc1f099567d07f47f37a32a84427d643a8cdcbfe5c0c97598a2bd2555d1aa8cb08e48590dbb3da7b08b1056828838c5f61e6393ba7a0abcc9f662"));
    }

    #[test]
    fn a_code_is_read_as_it_was_written_down() {
        let c = new_code().unwrap();
        assert_eq!((c.len(), c.matches('-').count()), (24, 4));
        assert_eq!(typed(&c), Some(c.clone()));
        assert_eq!(typed(&format!(" {} ", c.to_lowercase().replace('-', " "))), Some(c));
        assert_eq!(typed("oooo-iiii-llll-0000-1111"), Some("0000-1111-1111-0000-1111".into()));
        for bad in ["", "0000-1111", "UUUU-1111-1111-0000-1111", "0000-1111-1111-0000-1111-2"] { assert_eq!(typed(bad), None, "{bad}"); }
    }
}
