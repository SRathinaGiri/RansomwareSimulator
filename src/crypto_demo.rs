use crate::virtual_fs::Sample;
use aes_gcm::{aead::Aead, Aes256Gcm, KeyInit};
use rand::{rngs::OsRng, RngCore};
use std::time::{Duration, Instant};

pub struct Sealed {
    pub nonce: [u8; 12],
    pub bytes: Vec<u8>,
    pub elapsed: Duration,
}

pub fn key() -> [u8; 32] {
    let mut key = [0; 32];
    OsRng.fill_bytes(&mut key);
    key
}

pub fn seal(key: &[u8; 32], sample: &Sample, index: usize) -> Result<Sealed, aes_gcm::Error> {
    let mut nonce = [0; 12];
    nonce[4..].copy_from_slice(&(index as u64).to_be_bytes());
    let start = Instant::now();
    let bytes = Aes256Gcm::new(key.into()).encrypt((&nonce).into(), sample.bytes())?;
    Ok(Sealed {
        nonce,
        bytes,
        elapsed: start.elapsed(),
    })
}

pub fn open(key: &[u8; 32], sealed: &Sealed) -> Result<Vec<u8>, aes_gcm::Error> {
    Aes256Gcm::new(key.into()).decrypt((&sealed.nonce).into(), sealed.bytes.as_slice())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn authenticates_sample() {
        let sample = crate::virtual_fs::samples().remove(0);
        let sealed = seal(&[1; 32], &sample, 0).unwrap();
        assert_eq!(open(&[1; 32], &sealed).unwrap(), sample.bytes());
        assert!(open(&[2; 32], &sealed).is_err());
    }
}
