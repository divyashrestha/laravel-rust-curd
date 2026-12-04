mod blog;
mod roles;

pub use blog::blog;
pub use roles::roles;

use laravel::db::seeder;
use laravel::model::create;

use crate::models::User;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    // Run roles first (creates the role records that users reference)
    roles().await?;

    // Then run blog seeder which creates users with those roles
    blog().await
}