use app::models::{JobApplication, Passkey, User};
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use p256::ecdsa::signature::Signer;
use p256::ecdsa::{DerSignature, SigningKey};
use p256::pkcs8::EncodePublicKey;
use sha2::{Digest, Sha256};

const ORIGIN: &str = "http://localhost:8000";

async fn owner() -> laravel::Result<User> {
    create!(User::factory() {
        username: "owner",
        password: "correct horse battery"
    })
    .await
}

#[laravel::test]
async fn once_a_user_exists_every_page_needs_a_sign_in(app: Application) -> laravel::Result<()> {
    owner().await?;
    JobApplication::factory().create().await?;

    for page in ["/", "/board", "/insights", "/import", "/settings", "/export"] {
        app.get(page).await.assert_redirect_to("/login");
    }

    app.get("/login")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Login")
        .equals("sidebar", json!(null))
        .equals("has_passkeys", false);

    Ok(())
}

#[laravel::test]
async fn the_sign_in_page_is_skipped_while_the_tracker_is_open(app: Application) {
    app.get("/login").await.assert_redirect_to("/");
}

#[laravel::test]
async fn the_owner_signs_in_with_a_password(app: Application) -> laravel::Result<()> {
    let owner = owner().await?;

    app.post("/login")
        .from("/login")
        .form([("username", "owner"), ("password", "not the password")])
        .await
        .assert_redirect_back_with_errors(&["username"])
        .assert_guest();

    let response = app
        .post("/login")
        .form([("username", "Owner"), ("password", "correct horse battery")])
        .await;

    response.assert_redirect_to("/").assert_authenticated_as(&owner);

    app.get("/")
        .with_cookies_from(&response)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("auth.username", "owner");

    app.post("/logout")
        .with_cookies_from(&response)
        .await
        .assert_redirect_to("/login")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn sign_in_is_turned_on_by_choosing_a_password(app: Application) -> laravel::Result<()> {
    app.post("/account")
        .from("/settings")
        .form([
            ("username", "owner"),
            ("password", "short"),
            ("password_confirmation", "short"),
        ])
        .await
        .assert_redirect_back_with_errors(&["password"]);

    assert!(!User::is_registered().await?);

    let response = app
        .post("/account")
        .form([
            ("username", "Owner"),
            ("password", "correct horse battery"),
            ("password_confirmation", "correct horse battery"),
        ])
        .await;

    response.assert_redirect().assert_authenticated();

    assert_eq!(User::query().pluck(User::username).await?, ["owner"]);

    app.get("/").await.assert_redirect_to("/login");

    app.post("/account")
        .with_cookies_from(&response)
        .form([
            ("username", "second"),
            ("password", "another long password"),
            ("password_confirmation", "another long password"),
        ])
        .await
        .assert_status(409);

    Ok(())
}

#[laravel::test]
async fn sign_in_can_be_turned_off_again(app: Application) -> laravel::Result<()> {
    let owner = owner().await?;

    app.delete("/account")
        .acting_as(&owner)
        .from("/settings")
        .form([("current_password", "wrong")])
        .await
        .assert_redirect_back_with_errors(&["current_password"]);

    app.delete("/account")
        .acting_as(&owner)
        .form([("current_password", "correct horse battery")])
        .await
        .assert_redirect_to("/settings");

    assert!(!User::is_registered().await?);

    app.get("/").await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn the_owner_can_change_the_username_and_password(app: Application) -> laravel::Result<()> {
    let owner = owner().await?;

    app.put("/account")
        .acting_as(&owner)
        .from("/settings")
        .form([("username", "someone-else"), ("current_password", "wrong")])
        .await
        .assert_redirect_back_with_errors(&["current_password"]);

    app.put("/account")
        .acting_as(&owner)
        .form([
            ("username", "Renamed"),
            ("current_password", "correct horse battery"),
            ("password", "a brand new password"),
            ("password_confirmation", "a brand new password"),
        ])
        .await
        .assert_redirect();

    assert_eq!(User::find_or_fail(owner.id).await?.username, "renamed");

    app.post("/login")
        .form([("username", "renamed"), ("password", "a brand new password")])
        .await
        .assert_redirect_to("/")
        .assert_authenticated_as(&owner);

    Ok(())
}

/// A software authenticator standing in for Touch ID: it holds a P-256 key and signs WebAuthn responses.
struct Authenticator {
    key: SigningKey,
    credential_id: Vec<u8>,
}

impl Authenticator {
    fn new() -> Self {
        Self {
            key: SigningKey::from_slice(&[42; 32]).expect("key"),
            credential_id: b"software-authenticator".to_vec(),
        }
    }

    fn client_data(kind: &str, challenge: &str, origin: &str) -> Vec<u8> {
        json!({ "type": kind, "challenge": challenge, "origin": origin, "crossOrigin": false })
            .to_string()
            .into_bytes()
    }

    fn authenticator_data(&self, attested: bool, sign_count: u32) -> Vec<u8> {
        let mut data = Sha256::digest(b"localhost").to_vec();
        data.push(if attested { 0x45 } else { 0x05 });
        data.extend_from_slice(&sign_count.to_be_bytes());

        if attested {
            data.extend_from_slice(&[0; 16]);
            data.extend_from_slice(&u16::try_from(self.credential_id.len()).expect("length").to_be_bytes());
            data.extend_from_slice(&self.credential_id);
        }

        data
    }

    fn registration(&self, challenge: &str) -> serde_json::Value {
        json!({
            "name": "Touch ID",
            "client_data": encode(Self::client_data("webauthn.create", challenge, ORIGIN)),
            "authenticator_data": encode(self.authenticator_data(true, 0)),
            "public_key": encode(self.key.verifying_key().to_public_key_der().expect("public key").as_bytes()),
            "algorithm": -7,
        })
    }

    fn assertion(&self, challenge: &str, origin: &str, sign_count: u32) -> serde_json::Value {
        let client_data = Self::client_data("webauthn.get", challenge, origin);
        let authenticator_data = self.authenticator_data(false, sign_count);

        let mut signed = authenticator_data.clone();
        signed.extend_from_slice(&Sha256::digest(&client_data));

        let signature: DerSignature = self.key.sign(&signed);

        json!({
            "credential_id": encode(&self.credential_id),
            "client_data": encode(client_data),
            "authenticator_data": encode(authenticator_data),
            "signature": encode(signature.as_bytes()),
        })
    }
}

fn encode(bytes: impl AsRef<[u8]>) -> String {
    URL_SAFE_NO_PAD.encode(bytes)
}

fn challenge(response: &TestResponse) -> String {
    response.json()["challenge"].as_str().expect("challenge").to_owned()
}

#[laravel::test]
async fn a_passkey_can_be_added_and_then_signs_the_owner_in(app: Application) -> laravel::Result<()> {
    let owner = owner().await?;
    let authenticator = Authenticator::new();

    let signed_in = app
        .post("/login")
        .form([("username", "owner"), ("password", "correct horse battery")])
        .await;

    let options = app
        .post("/passkeys/challenge")
        .with_cookies_from(&signed_in)
        .json(json!({}))
        .await;

    options
        .assert_ok()
        .assert_json(json!({ "purpose": "registration", "rp": { "id": "localhost" }, "user": { "name": "owner" } }));

    app.post("/passkeys")
        .with_cookies_from(&options)
        .json(authenticator.registration(&challenge(&options)))
        .await
        .assert_ok();

    let passkey = Passkey::first_where(Passkey::user_id.eq(owner.id))
        .await?
        .expect("passkey");

    assert_eq!(passkey.name, "Touch ID");
    assert_eq!(passkey.credential_id, encode(&authenticator.credential_id));

    let options = app.post("/passkeys/challenge").json(json!({})).await;

    options
        .assert_ok()
        .assert_json(json!({ "purpose": "login", "rp_id": "localhost", "credentials": [passkey.credential_id] }));

    let response = app
        .post("/login/passkey")
        .with_cookies_from(&options)
        .json(authenticator.assertion(&challenge(&options), ORIGIN, 1))
        .await;

    response
        .assert_ok()
        .assert_json(json!({ "redirect": "/" }))
        .assert_authenticated_as(&owner);

    app.get("/").with_cookies_from(&response).await.assert_ok();

    let used = Passkey::find_or_fail(passkey.id).await?;

    assert_eq!(used.sign_count, 1);
    assert!(used.last_used_at.is_some());

    Ok(())
}

#[laravel::test]
async fn a_passkey_response_for_another_site_or_challenge_is_refused(app: Application) -> laravel::Result<()> {
    let owner = owner().await?;
    let authenticator = Authenticator::new();

    create!(Passkey {
        user_id: owner.id,
        name: "Touch ID",
        credential_id: encode(&authenticator.credential_id),
        public_key: encode(
            authenticator
                .key
                .verifying_key()
                .to_public_key_der()
                .expect("public key")
                .as_bytes()
        ),
        algorithm: -7,
    })
    .await?;

    let options = app.post("/passkeys/challenge").json(json!({})).await;

    app.post("/login/passkey")
        .with_cookies_from(&options)
        .json(authenticator.assertion(&challenge(&options), "https://evil.example", 1))
        .await
        .assert_unprocessable()
        .assert_guest();

    let options = app.post("/passkeys/challenge").json(json!({})).await;

    app.post("/login/passkey")
        .with_cookies_from(&options)
        .json(authenticator.assertion("a-challenge-we-never-issued", ORIGIN, 1))
        .await
        .assert_unprocessable()
        .assert_guest();

    app.post("/login/passkey")
        .json(authenticator.assertion("no-session", ORIGIN, 1))
        .await
        .assert_unprocessable()
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn the_owner_can_remove_a_passkey(app: Application) -> laravel::Result<()> {
    let owner = owner().await?;
    let passkey = Passkey::factory().for_(Passkey::user, &owner).create().await?;

    app.get("/settings")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("Settings")
        .has_count("passkeys", 1)
        .equals("passkeys.0.id", passkey.id)
        .missing("passkeys.0.public_key");

    app.delete(format!("/passkeys/{}", passkey.id))
        .await
        .assert_redirect_to("/login");

    app.assert_model_exists(&passkey).await;

    app.delete(format!("/passkeys/{}", passkey.id))
        .acting_as(&owner)
        .await
        .assert_redirect();

    app.assert_model_missing(&passkey).await;

    Ok(())
}

#[laravel::test]
async fn a_passkey_of_another_account_cannot_be_removed(app: Application) -> laravel::Result<()> {
    let owner = owner().await?;
    let passkey = Passkey::factory().create().await?;

    app.delete(format!("/passkeys/{}", passkey.id))
        .acting_as(&owner)
        .await
        .assert_not_found();

    app.assert_model_exists(&passkey).await;

    Ok(())
}

#[laravel::test]
async fn guests_cannot_add_passkeys(app: Application) -> laravel::Result<()> {
    owner().await?;

    app.post("/passkeys")
        .json(Authenticator::new().registration("anything"))
        .await
        .assert_unauthorized();

    assert_eq!(Passkey::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn a_locked_out_owner_can_turn_sign_in_off_from_the_command_line(app: Application) -> laravel::Result<()> {
    let owner = owner().await?;

    Passkey::factory().for_(Passkey::user, &owner).create().await?;

    app.command("sign-in:disable --force").await.assert_successful();

    assert!(!User::is_registered().await?);
    assert_eq!(Passkey::query().count().await?, 0);

    app.get("/").await.assert_ok();

    Ok(())
}
