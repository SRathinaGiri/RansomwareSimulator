use crate::virtual_fs::Sample;

pub struct Backup(Vec<Vec<u8>>);

impl Backup {
    pub fn new(samples: &[Sample]) -> Self {
        Self(
            samples
                .iter()
                .map(|sample| sample.bytes().to_vec())
                .collect(),
        )
    }

    pub fn restore(&self, index: usize) -> Vec<u8> {
        self.0[index].clone()
    }
}
