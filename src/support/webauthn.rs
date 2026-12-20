//! A small WebAuthn (passkey) verifier for platform authenticators such as Touch ID, Face ID and Windows Hello.
//!
//! Registration trusts the public key the browser reports through `getPublicKey()`: passkeys are only registered
//! by an already signed-in owner and no attestation is requested, so there is no attestation statement to verify.
//! Sign-in assertions are verified in full: challenge, origin, relying party, user verification and signature.

use base64::Engine;
use base64::engine::general_purpose::{URL_SAFE_NO_PAD, URL_SAFE_NO_PAD_INDIFFERENT};
use p256::ecdsa::signature::Verifier;
use p256::pkcs8::DecodePublicKey;
use serde::Deserialize;
use sha2::{Digest, Sha256};

pub const ES256: i64 = -7;
pub const RS256: i64 = -257;

const FLAG_USER_PRESENT: u8 = 0x01;
const FLAG_USER_VERIFIED: u8 = 0x04;
const FLAG_ATTESTED_CREDENTIAL: u8 = 0x40;

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum Error {
    #[error("the passkey response is malformed")]
    Malformed,
    #[error("the passkey response was created for a different request")]
    ChallengeMismatch,
    #[error("the passkey response came from {0}, but this application runs at {1}")]
    OriginMismatch(String, String),
    #[error("the passkey belongs to a different site")]
    RelyingPartyMismatch,
    #[error("the authenticator did not verify the user")]
    UserNotVerified,
    #[error("this passkey uses an unsupported signature algorithm")]
    UnsupportedAlgorithm,
    #[error("the passkey signature is not valid")]
    InvalidSignature,
    #[error("the passkey may have been cloned")]
    ReplayedCounter,
}

/// The site a passkey is bound to, derived from the application's public URL.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RelyingParty {
    pub id: String,
    pub origin: String,
}

impl RelyingParty {
    pub fn from_url(url: &str) -> Option<Self> {
        let (scheme, rest) = url.trim().split_once("://")?;
        let authority = rest.split(['/', '?', '#']).next()?.to_ascii_lowercase();
        let host = authority.rsplit_once('@').map_or(authority.as_str(), |(_, host)| host);
        let id = match host.strip_prefix('[') {
            Some(ipv6) => ipv6.split(']').next()?,
            None => host.split(':').next()?,
        };

        if id.is_empty() {
            return None;
        }

        Some(Self {
            id: id.to_owned(),
            origin: format!("{}://{host}", scheme.to_ascii_lowercase()),
        })
    }
}

pub fn challenge() -> String {
    URL_SAFE_NO_PAD.encode(rand::random::<[u8; 32]>())
}

#[derive(Debug, PartialEq, Eq)]
pub struct Registered {
    pub credential_id: String,
    pub public_key: String,
    pub algorithm: i64,
    pub sign_count: u32,
}

pub struct Registration<'a> {
    pub client_data: &'a str,
    pub authenticator_data: &'a str,
    pub public_key: &'a str,
    pub algorithm: i64,
}

pub fn verify_registration(
    party: &RelyingParty,
    challenge: &str,
    registration: &Registration<'_>,
) -> Result<Registered, Error> {
    verify_client_data(party, "webauthn.create", challenge, &decode(registration.client_data)?)?;

    let authenticator_data = decode(registration.authenticator_data)?;
    let data = AuthenticatorData::parse(party, &authenticator_data)?;
    let credential_id = data.credential_id.ok_or(Error::Malformed)?;
    let public_key = decode(registration.public_key)?;

    VerifyingKey::parse(registration.algorithm, &public_key)?;

    Ok(Registered {
        credential_id: URL_SAFE_NO_PAD.encode(credential_id),
        public_key: URL_SAFE_NO_PAD.encode(public_key),
        algorithm: registration.algorithm,
        sign_count: data.sign_count,
    })
}

pub struct Assertion<'a> {
    pub client_data: &'a str,
    pub authenticator_data: &'a str,
    pub signature: &'a str,
}

pub struct StoredKey<'a> {
    pub public_key: &'a str,
    pub algorithm: i64,
    pub sign_count: u32,
}

/// Verify a sign-in assertion and return the authenticator's new signature counter.
pub fn verify_assertion(
    party: &RelyingParty,
    challenge: &str,
    assertion: &Assertion<'_>,
    stored: &StoredKey<'_>,
) -> Result<u32, Error> {
    let client_data = decode(assertion.client_data)?;
    let authenticator_data = decode(assertion.authenticator_data)?;

    verify_client_data(party, "webauthn.get", challenge, &client_data)?;

    let sign_count = AuthenticatorData::parse(party, &authenticator_data)?.sign_count;

    let mut signed = authenticator_data;
    signed.extend_from_slice(&Sha256::digest(&client_data));

    VerifyingKey::parse(stored.algorithm, &decode(stored.public_key)?)?
        .verify(&signed, &decode(assertion.signature)?)?;

    // Authenticators that do not keep a counter always report zero...
    if (sign_count != 0 || stored.sign_count != 0) && sign_count <= stored.sign_count {
        return Err(Error::ReplayedCounter);
    }

    Ok(sign_count)
}

#[derive(Deserialize)]
struct ClientData {
    #[serde(rename = "type")]
    kind: String,
    challenge: String,
    origin: String,
}

fn verify_client_data(party: &RelyingParty, kind: &str, challenge: &str, json: &[u8]) -> Result<(), Error> {
    let data: ClientData = serde_json::from_slice(json).map_err(|_| Error::Malformed)?;

    if data.kind != kind {
        return Err(Error::Malformed);
    }

    if data.challenge.trim_end_matches('=') != challenge {
        return Err(Error::ChallengeMismatch);
    }

    if data.origin.trim_end_matches('/') != party.origin {
        return Err(Error::OriginMismatch(data.origin, party.origin.clone()));
    }

    Ok(())
}

struct AuthenticatorData<'a> {
    sign_count: u32,
    credential_id: Option<&'a [u8]>,
}

impl<'a> AuthenticatorData<'a> {
    fn parse(party: &RelyingParty, bytes: &'a [u8]) -> Result<Self, Error> {
        if bytes.len() < 37 {
            return Err(Error::Malformed);
        }

        if bytes[..32] != Sha256::digest(party.id.as_bytes())[..] {
            return Err(Error::RelyingPartyMismatch);
        }

        let flags = bytes[32];

        if flags & FLAG_USER_PRESENT == 0 || flags & FLAG_USER_VERIFIED == 0 {
            return Err(Error::UserNotVerified);
        }

        let sign_count = u32::from_be_bytes([bytes[33], bytes[34], bytes[35], bytes[36]]);

        let credential_id = if flags & FLAG_ATTESTED_CREDENTIAL != 0 {
            let length = bytes.get(53..55).ok_or(Error::Malformed)?;
            let length = usize::from(u16::from_be_bytes([length[0], length[1]]));

            Some(bytes.get(55..55 + length).ok_or(Error::Malformed)?)
        } else {
            None
        };

        Ok(Self {
            sign_count,
            credential_id,
        })
    }
}

enum VerifyingKey {
    Es256(p256::ecdsa::VerifyingKey),
    Rs256(rsa::pkcs1v15::VerifyingKey<Sha256>),
}

impl VerifyingKey {
    fn parse(algorithm: i64, der: &[u8]) -> Result<Self, Error> {
        match algorithm {
            ES256 => p256::ecdsa::VerifyingKey::from_public_key_der(der)
                .map(Self::Es256)
                .map_err(|_| Error::Malformed),
            RS256 => rsa::PublicKey::from_public_key_der(der)
                .map(|key| Self::Rs256(rsa::pkcs1v15::VerifyingKey::new(key)))
                .map_err(|_| Error::Malformed),
            _ => Err(Error::UnsupportedAlgorithm),
        }
    }

    fn verify(&self, message: &[u8], signature: &[u8]) -> Result<(), Error> {
        let verified = match self {
            Self::Es256(key) => p256::ecdsa::DerSignature::from_bytes(signature)
                .is_ok_and(|signature| key.verify(message, &signature).is_ok()),
            Self::Rs256(key) => rsa::pkcs1v15::Signature::try_from(signature)
                .is_ok_and(|signature| key.verify(message, &signature).is_ok()),
        };

        if verified { Ok(()) } else { Err(Error::InvalidSignature) }
    }
}

fn decode(value: &str) -> Result<Vec<u8>, Error> {
    URL_SAFE_NO_PAD_INDIFFERENT.decode(value).map_err(|_| Error::Malformed)
}

#[cfg(test)]
mod tests {
    use p256::ecdsa::signature::Signer;
    use p256::ecdsa::{DerSignature, SigningKey};
    use p256::pkcs8::EncodePublicKey;

    use super::*;

    fn party() -> RelyingParty {
        RelyingParty::from_url("http://localhost:8000").unwrap()
    }

    fn encode(bytes: impl AsRef<[u8]>) -> String {
        URL_SAFE_NO_PAD.encode(bytes)
    }

    fn authenticator_data(party_id: &str, flags: u8, sign_count: u32, credential_id: Option<&[u8]>) -> Vec<u8> {
        let mut data = Sha256::digest(party_id.as_bytes()).to_vec();
        data.push(flags);
        data.extend_from_slice(&sign_count.to_be_bytes());

        if let Some(id) = credential_id {
            data.extend_from_slice(&[0; 16]);
            data.extend_from_slice(&u16::try_from(id.len()).unwrap().to_be_bytes());
            data.extend_from_slice(id);
        }

        data
    }

    fn client_data(kind: &str, challenge: &str, origin: &str) -> String {
        encode(format!(
            r#"{{"type":"{kind}","challenge":"{challenge}","origin":"{origin}","crossOrigin":false}}"#
        ))
    }

    struct Passkey {
        signing_key: SigningKey,
        public_key: String,
    }

    impl Passkey {
        fn generate() -> Self {
            let signing_key = SigningKey::from_slice(&[7; 32]).unwrap();
            let public_key = encode(signing_key.verifying_key().to_public_key_der().unwrap().as_bytes());

            Self {
                signing_key,
                public_key,
            }
        }

        fn sign(&self, client_data: &str, authenticator_data: &[u8]) -> String {
            let mut signed = authenticator_data.to_vec();
            signed.extend_from_slice(&Sha256::digest(decode(client_data).unwrap()));

            let signature: DerSignature = self.signing_key.sign(&signed);

            encode(signature.as_bytes())
        }

        fn stored(&self, sign_count: u32) -> StoredKey<'_> {
            StoredKey {
                public_key: &self.public_key,
                algorithm: ES256,
                sign_count,
            }
        }
    }

    #[test]
    fn relying_party_is_derived_from_the_application_url() {
        assert_eq!(
            RelyingParty::from_url("http://localhost:8000/path"),
            Some(RelyingParty {
                id: "localhost".into(),
                origin: "http://localhost:8000".into()
            })
        );
        assert_eq!(
            RelyingParty::from_url("https://Jobs.Example.com"),
            Some(RelyingParty {
                id: "jobs.example.com".into(),
                origin: "https://jobs.example.com".into()
            })
        );
        assert_eq!(RelyingParty::from_url("not a url"), None);
    }

    #[test]
    fn registration_extracts_the_credential() {
        let passkey = Passkey::generate();
        let data = authenticator_data("localhost", 0x45, 0, Some(b"credential-1"));

        let registered = verify_registration(
            &party(),
            "challenge-1",
            &Registration {
                client_data: &client_data("webauthn.create", "challenge-1", "http://localhost:8000"),
                authenticator_data: &encode(data),
                public_key: &passkey.public_key,
                algorithm: ES256,
            },
        )
        .unwrap();

        assert_eq!(registered.credential_id, encode(b"credential-1"));
        assert_eq!(registered.public_key, passkey.public_key);
    }

    #[test]
    fn a_valid_assertion_is_accepted() {
        let passkey = Passkey::generate();
        let data = authenticator_data("localhost", 0x05, 3, None);
        let client_data = client_data("webauthn.get", "challenge-2", "http://localhost:8000");
        let signature = passkey.sign(&client_data, &data);

        let assertion = Assertion {
            client_data: &client_data,
            authenticator_data: &encode(&data),
            signature: &signature,
        };

        assert_eq!(
            verify_assertion(&party(), "challenge-2", &assertion, &passkey.stored(2)),
            Ok(3)
        );
        assert_eq!(
            verify_assertion(&party(), "challenge-2", &assertion, &passkey.stored(3)),
            Err(Error::ReplayedCounter)
        );
    }

    #[test]
    fn assertions_for_another_challenge_origin_or_key_are_rejected() {
        let passkey = Passkey::generate();
        let data = authenticator_data("localhost", 0x05, 0, None);
        let encoded_data = encode(&data);

        let good = client_data("webauthn.get", "challenge-3", "http://localhost:8000");
        let signature = passkey.sign(&good, &data);
        let assertion = Assertion {
            client_data: &good,
            authenticator_data: &encoded_data,
            signature: &signature,
        };

        assert_eq!(
            verify_assertion(&party(), "another-challenge", &assertion, &passkey.stored(0)),
            Err(Error::ChallengeMismatch)
        );

        let foreign = client_data("webauthn.get", "challenge-3", "https://evil.example");
        let foreign_signature = passkey.sign(&foreign, &data);
        let foreign_assertion = Assertion {
            client_data: &foreign,
            authenticator_data: &encoded_data,
            signature: &foreign_signature,
        };

        assert!(matches!(
            verify_assertion(&party(), "challenge-3", &foreign_assertion, &passkey.stored(0)),
            Err(Error::OriginMismatch(..))
        ));

        let tampered = authenticator_data("localhost", 0x05, 9, None);
        let tampered_assertion = Assertion {
            client_data: &good,
            authenticator_data: &encode(tampered),
            signature: &signature,
        };

        assert_eq!(
            verify_assertion(&party(), "challenge-3", &tampered_assertion, &passkey.stored(0)),
            Err(Error::InvalidSignature)
        );
    }

    #[test]
    fn user_verification_is_required() {
        let passkey = Passkey::generate();
        let data = authenticator_data("localhost", 0x01, 0, None);
        let client_data = client_data("webauthn.get", "challenge-4", "http://localhost:8000");
        let signature = passkey.sign(&client_data, &data);

        let assertion = Assertion {
            client_data: &client_data,
            authenticator_data: &encode(&data),
            signature: &signature,
        };

        assert_eq!(
            verify_assertion(&party(), "challenge-4", &assertion, &passkey.stored(0)),
            Err(Error::UserNotVerified)
        );
    }
}
