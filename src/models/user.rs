use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Passkey;

/// The owner of this tracker. Signing in is optional: while no user exists, the tracker is open.
#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: i64,
    #[auth(username)]
    pub username: String,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub passkeys: HasMany<Passkey>,
}

impl User {
    pub async fn is_registered() -> laravel::Result<bool> {
        User::query().exists().await
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            username: fake.unique().email(),
            password: "password",
        })
    }
}
