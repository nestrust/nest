use sha2::Sha256;

pub struct PasswordHasher;

impl PasswordHasher {
    const ITERATIONS: u32 = 10_000;
    const KEY_LENGTH: usize = 64;

    pub fn hash(password: &str, salt: &str) -> String {
        let mut derived = [0_u8; Self::KEY_LENGTH];
        pbkdf2::pbkdf2_hmac::<Sha256>(
            password.as_bytes(),
            salt.as_bytes(),
            Self::ITERATIONS,
            &mut derived,
        );
        derived.iter().map(|byte| format!("{byte:02x}")).collect()
    }

    pub fn verify(password: &str, salt: &str, expected: &str) -> bool {
        Self::hash(password, salt) == expected
    }
}
