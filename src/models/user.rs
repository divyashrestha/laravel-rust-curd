use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Post, Role};

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    pub role_id: Option<u64>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub role: BelongsTo<Option<Role>>,
    #[has_many]
    pub posts: HasMany<Post>,
}

impl User {
    pub fn is_admin(&self) -> bool {
        self.role_name() == Some("admin")
    }

    pub fn is_editor(&self) -> bool {
        self.role_name() == Some("editor")
    }

    pub fn is_author(&self) -> bool {
        self.role_name() == Some("author")
    }

    pub fn is_reader(&self) -> bool {
        self.role_name() == Some("reader")
    }

    fn role_name(&self) -> Option<&str> {
        // Role is eager-loaded when needed; for now check role_id against known IDs.
        // This will be replaced with a proper eager-loaded check.
        match self.role_id {
            Some(1) => Some("admin"),
            Some(2) => Some("editor"),
            Some(3) => Some("author"),
            Some(4) => Some("reader"),
            _ => None,
        }
    }
}

#[factory(User)]
pub struct UserFactory;

pub struct AdminPolicy;

#[laravel::auth::policy]
impl AdminPolicy {
    pub fn manage_users(user: &User) -> bool {
        user.is_admin()
    }

    pub fn assign_roles(user: &User) -> bool {
        user.is_admin()
    }
}

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
            role_id: Some(4), // reader by default
        })
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }

    pub fn admin(self) -> Self {
        self.state(|user, _| user.role_id(Some(1)))
    }

    pub fn editor(self) -> Self {
        self.state(|user, _| user.role_id(Some(2)))
    }

    pub fn author(self) -> Self {
        self.state(|user, _| user.role_id(Some(3)))
    }

    pub fn reader(self) -> Self {
        self.state(|user, _| user.role_id(Some(4)))
    }
}
