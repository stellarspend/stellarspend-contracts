#[cfg(test)]
mod test {
    use soroban_sdk::{testutils::Address as _, Address, Bytes, Env};

    use crate::verification::verify_spending_proof;

    const FORMER_PUBLIC_VK_COMMITMENT: [u8; 32] = [
        0x3e, 0x8a, 0x1f, 0x5e, 0x9c, 0x2b, 0x8d, 0x4a, 0x6e, 0x3f, 0x0c, 0x7b, 0x5a, 0x9d, 0x1e,
        0x4f, 0x2c, 0x8b, 0x6a, 0x0d, 0x7e, 0x3f, 0x1c, 0x5b, 0x9a, 0x4d, 0x8e, 0x2f, 0x0a, 0x6c,
        0x1b, 0x7d,
    ];

    fn forge_publicly_computable_proof(env: &Env, user: &Address) -> Bytes {
        let user_string = user.to_string();
        let user_len = user_string.len() as usize;
        let mut user_raw = [0; 56];
        user_string.copy_into_slice(&mut user_raw[..user_len]);

        let mut user_bytes = Bytes::new(env);
        for byte in user_raw.iter().take(user_len) {
            user_bytes.push_back(*byte);
        }

        let mut proof_body = Bytes::new(env);
        for i in 0..4096 {
            proof_body.push_back((i % 251) as u8);
        }

        let mut preimage = Bytes::new(env);
        preimage.append(&proof_body);
        preimage.append(&user_bytes);
        for byte in FORMER_PUBLIC_VK_COMMITMENT.iter() {
            preimage.push_back(*byte);
        }
        let commitment = env.crypto().sha256(&preimage).to_array();

        let mut proof = Bytes::new(env);
        for byte in b"UHnk" {
            proof.push_back(*byte);
        }
        proof.push_back(1);
        for byte in commitment {
            proof.push_back(byte);
        }
        proof.append(&proof_body);
        proof
    }

    #[test]
    fn publicly_computable_commitment_does_not_verify_as_a_proof() {
        let env = Env::default();
        let user = Address::generate(&env);
        let forged_proof = forge_publicly_computable_proof(&env, &user);

        assert!(!verify_spending_proof(&env, &user, &forged_proof));
    }

    #[test]
    fn empty_proof_is_rejected() {
        let env = Env::default();
        let user = Address::generate(&env);

        assert!(!verify_spending_proof(&env, &user, &Bytes::new(&env)));
    }
}
