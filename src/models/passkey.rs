use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::User;
use crate::support::webauthn::ES256;

/// A WebAuthn credential (Touch ID, Face ID, Windows Hello, a security key) that can sign the owner in.
#[model]
pub struct Passkey {
    pub id: i64,
    pub user_id: i64,
    pub name: String,
    pub credential_id: String,
    #[serde(skip)]
    pub public_key: String,
    #[serde(skip)]
    pub algorithm: i64,
    #[serde(skip)]
    #[default]
    pub sign_count: i64,
    pub last_used_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

pub struct PasskeyPolicy;

#[policy]
impl PasskeyPolicy {
    pub fn delete(user: &User, passkey: &Passkey) -> Access {
        if user.id == passkey.user_id {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}

#[factory(Passkey)]
pub struct PasskeyFactory;

impl PasskeyFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Passkey> {
        create!(Passkey {
            user: User::factory(),
            name: "Passkey",
            credential_id: fake.unique().alphanumeric(32),
            public_key: fake.alphanumeric(64),
            algorithm: ES256,
        })
    }
}
