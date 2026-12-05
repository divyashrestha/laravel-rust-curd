use laravel::db::seeder;
use laravel::model::row;

use crate::models::Role;

#[seeder]
pub async fn roles() -> laravel::Result<()> {
    let roles = ["admin", "editor", "author", "reader"].map(|name| row!(Role { name }));

    Role::upsert(roles, [Role::name], [Role::name]).await?;

    Ok(())
}
