#[cfg(test)]
mod tests {
    use argon2::{Argon2, PasswordHasher, PasswordVerifier};
    use argon2::password_hash::{SaltString, PasswordHash};
    use rand::rngs::OsRng; 
    #[test]
    fn test_password_hash_and_verify() {
        let password = b"secret123";

        // Generate a random salt
        let salt = SaltString::generate(&mut OsRng);

        // Create Argon2 instance
        let argon2 = Argon2::default();

        // Hash the password
        let password_hash = argon2.hash_password(password, &salt).unwrap().to_string();

        // Parse the hash back
        let parsed_hash = PasswordHash::new(&password_hash).unwrap();

        // Verify the password
        assert!(argon2.verify_password(password, &parsed_hash).is_ok());
    }

    #[test]
    fn test_password_verification_fails() {
        let password = b"secret123";
        let wrong_password = b"wrongpass";

        let salt = SaltString::generate(&mut OsRng);
        let argon2 = Argon2::default();

        let password_hash = argon2.hash_password(password, &salt).unwrap().to_string();
        let parsed_hash = PasswordHash::new(&password_hash).unwrap();

        // Wrong password should fail
        assert!(argon2.verify_password(wrong_password, &parsed_hash).is_err());
    }
}
