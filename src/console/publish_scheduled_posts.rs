use laravel::model::update;

use crate::models::Post;

/// Publishes posts whose `scheduled_at` time has arrived.
pub async fn publish_scheduled_posts() -> laravel::Result<()> {
    let now = laravel::now();

    let due: Vec<Post> = Post::query()
        .filter(Post::status.eq("scheduled") & Post::scheduled_at.le(now.clone()))
        .get()
        .await?;

    for mut post in due {
        update!(post {
            status: "published",
            published_at: Some(now.clone()),
            scheduled_at: None,
        })
        .await?;
    }

    Ok(())
}
