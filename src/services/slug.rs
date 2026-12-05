use laravel::str::Str;

use crate::models::Post;

/// Generates a unique, URL-safe slug from a title, appending `-2`, `-3`, ... when taken.
///
/// `exclude_id` allows the current post's own slug when updating.
pub async fn unique_for_post(title: &str, exclude_id: Option<u64>) -> String {
    let base = title.slug();
    let mut candidate = base.clone();
    let mut suffix = 2u32;

    loop {
        let mut query = Post::query().filter(Post::slug.eq(&candidate));
        if let Some(id) = exclude_id {
            query = query.filter(Post::id.ne(id));
        }
        let taken = query.count().await.unwrap_or(0) > 0;

        if !taken {
            return candidate;
        }
        candidate = format!("{base}-{suffix}");
        suffix += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugifies_titles() {
        assert_eq!("Hello World!".slug(), "hello-world");
        assert_eq!("My Post #1".slug(), "my-post-1");
    }
}
