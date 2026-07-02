use bls12_381::Scalar;

pub trait BlsStringConversion {
    fn to_string(&self) -> String;
    fn from_string(object: &str) -> Self;
}

impl BlsStringConversion for Scalar {
    fn to_string(&self) -> String {
        let mut bytes = self.to_bytes();
        bytes.reverse();
        hex::encode(bytes)
    }

    fn from_string(object: &str) -> Self {
        let raw = hex::decode(object).unwrap();
        assert!(raw.len() >= 32, "scalar hex string must be at least 32 bytes");
        let mut bytes = [0u8; 32];
        bytes.copy_from_slice(&raw[..32]);
        bytes.reverse();
        Scalar::from_bytes(&bytes).unwrap()
    }
}
