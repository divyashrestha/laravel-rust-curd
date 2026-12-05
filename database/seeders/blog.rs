use laravel::db::seeder;
use laravel::model::create;
use laravel::str::Str;
use laravel::time::ToSpan;

use crate::models::{Category, Post, Tag, User};

/// Seed one admin, two authors, five categories, ten tags, and twenty sample posts.
#[seeder]
pub async fn blog() -> laravel::Result<()> {
    // Users: 1 admin, 2 authors, 1 reader.
    create!(User {
        name: "Admin User",
        email: "admin@example.com",
        email_verified_at: Some(laravel::now()),
        password: "password",
        role_id: Some(1), // admin
    })
    .await?;

    for i in 1..=2 {
        create!(User {
            name: format!("Author {i}"),
            email: format!("author{i}@example.com"),
            email_verified_at: Some(laravel::now()),
            password: "password",
            role_id: Some(3), // author
        })
        .await?;
    }

    create!(User {
        name: "Reader User",
        email: "reader@example.com",
        email_verified_at: Some(laravel::now()),
        password: "password",
        role_id: Some(4), // reader
    })
    .await?;

    // Five categories.
    let category_names = ["Technology", "Design", "Business", "Travel", "Food"];
    let mut category_ids = Vec::new();
    for name in category_names {
        let category = create!(Category {
            uuid: laravel::str::uuid7(),
            name,
            slug: name.slug(),
        })
        .await?;
        category_ids.push(category.id);
    }

    // Ten tags.
    let tag_names = [
        "rust",
        "laravel",
        "web-dev",
        "react",
        "typescript",
        "ux",
        "startups",
        "productivity",
        "photography",
        "recipes",
    ];
    let mut tag_ids = Vec::new();
    for name in tag_names {
        let tag = create!(Tag {
            uuid: laravel::str::uuid7(),
            name,
            slug: name.slug(),
        })
        .await?;
        tag_ids.push(tag.id);
    }

    // Twenty posts: 12 published, 4 drafts, 2 scheduled, 2 archived.
    let authors: Vec<User> = User::query().filter(User::role_id.eq(3)).get().await?;

    for i in 0..20 {
        let title = format!("Sample Post {}: Getting Started with Rust", i + 1);
        let status = match i {
            0..=11 => "published",
            12..=15 => "draft",
            16..=17 => "scheduled",
            _ => "archived",
        };
        let markdown = format!(
            "# {title}\n\nThis is the body of {title}. It covers the basics of building web software with Rust, including routing, models, and templates.\n\n## Highlights\n\n- Fast and reliable\n- Memory safe\n- Great tooling",
        );

        let published_at = match status {
            "published" => Some(laravel::now() - (i as i64).days()),
            "scheduled" => Some(laravel::now() + 1.week()),
            _ => None,
        };

        let post = create!(Post {
            uuid: laravel::str::uuid7(),
            user_id: authors[i % authors.len()].id,
            category_id: Some(category_ids[i % category_ids.len()]),
            title: title.clone(),
            slug: format!("sample-post-{}-getting-started-with-rust", i + 1),
            excerpt: Some(format!("An introduction to sample post {i}.")),
            markdown_body: markdown.clone(),
            html_body: markdown, // proper Markdown rendering lands in M2
            status,
            published_at,
            scheduled_at: (status == "scheduled").then_some(laravel::now() + 1.week()),
            reading_time_minutes: 3,
            view_count: (i as u64) * 7,
        })
        .await?;

        // Attach two tags to each post.
        let tag_ids_to_attach = [tag_ids[i % tag_ids.len()], tag_ids[(i + 3) % tag_ids.len()]];
        post.tags().attach(&tag_ids_to_attach).await?;
    }

    Ok(())
}
