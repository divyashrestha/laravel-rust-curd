use laravel::http::Response;
use laravel::prelude::*;
use quick_xml::Writer;
use quick_xml::events::{BytesStart, Event, BytesText, BytesEnd};
use std::io::Cursor;
use chrono::{DateTime, Utc, TimeZone};

use crate::models::Post;

pub async fn rss() -> laravel::Result<Response> {
    let posts = Post::query()
        .filter(Post::status.eq("published"))
        .filter(Post::published_at.le(laravel::now()))
        .order_by(Post::published_at.desc())
        .limit(20)
        .with(Post::user)
        .with(Post::category)
        .with(Post::tags)
        .get()
        .await?;

    let mut writer = Writer::new_with_indent(Cursor::new(Vec::new()), b' ', 2);

    // Write XML declaration
    writer.write_event(Event::Decl(quick_xml::events::BytesDecl::new(
        "1.0",
        Some("UTF-8"),
        None,
    )))?;

    // <rss version="2.0" xmlns:atom="http://www.w3.org/2005/Atom" xmlns:content="http://purl.org/rss/1.0/modules/content/">
    let mut rss_attrs = Vec::new();
    rss_attrs.push(("version", "2.0"));
    rss_attrs.push(("xmlns:atom", "http://www.w3.org/2005/Atom"));
    rss_attrs.push(("xmlns:content", "http://purl.org/rss/1.0/modules/content/"));
    writer.write_event(Event::Start(BytesStart::new("rss").with_attributes(rss_attrs)))?;

    // <channel>
    writer.write_event(Event::Start(BytesStart::new("channel")))?;

    // Channel metadata
    write_element(&mut writer, "title", "Laravel Rust Blog");
    write_element(&mut writer, "link", "http://localhost:8000");
    write_element(&mut writer, "description", "A blog built with Laravel for Rust");
    write_element(&mut writer, "language", "en-US");
    write_element(&mut writer, "lastBuildDate", &chrono::Utc::now().to_rfc2822());

    // Atom self link
    let mut atom_attrs = Vec::new();
    atom_attrs.push(("href", "http://localhost:8000/api/feed.xml"));
    atom_attrs.push(("rel", "self"));
    atom_attrs.push(("type", "application/rss+xml"));
    writer.write_event(Event::Empty(BytesStart::new("atom:link").with_attributes(atom_attrs)))?;

    // Items
    for post in posts {
        writer.write_event(Event::Start(BytesStart::new("item")))?;

        write_element(&mut writer, "title", &post.title);
        write_element(&mut writer, "link", &format!("http://localhost:8000/blog/{}", post.slug));
        write_element(&mut writer, "guid", &format!("http://localhost:8000/blog/{}", post.slug));
        write_element(&mut writer, "description", &post.excerpt.unwrap_or_default());

        // content:encoded for full content
        writer.write_event(Event::Start(BytesStart::new("content:encoded")))?;
        writer.write_event(Event::Text(BytesText::new(&post.html_body)))?;
        writer.write_event(Event::End(BytesEnd::new("content:encoded")))?;

        if let Some(published_at) = post.published_at {
            let sys_time = std::time::SystemTime::try_from(published_at).expect("valid timestamp");
            let dt = DateTime::<Utc>::from(sys_time);
            write_element(&mut writer, "pubDate", &dt.to_rfc2822());
        }

        // Author - use user relation
        if let Some(user) = post.user.try_loaded() {
            write_element(&mut writer, "author", &user.email);
        }

        // Categories
        if let Some(category) = post.category.try_loaded().and_then(|c| c.as_ref()) {
            write_element(&mut writer, "category", &category.name);
        }
        if let Some(tags) = post.tags.try_loaded() {
            for tag in tags {
                write_element(&mut writer, "category", &tag.name);
            }
        }

        writer.write_event(Event::End(BytesEnd::new("item")))?;
    }

    writer.write_event(Event::End(BytesEnd::new("channel")))?;
    writer.write_event(Event::End(BytesEnd::new("rss")))?;

    let xml = writer.into_inner().into_inner();
    let body = String::from_utf8(xml).unwrap();

    Ok(Response::new(body)
        .with_header("Content-Type", "application/rss+xml; charset=utf-8"))
}

fn write_element(writer: &mut Writer<Cursor<Vec<u8>>>, name: &str, content: &str) {
    writer.write_event(Event::Start(BytesStart::new(name))).unwrap();
    writer.write_event(Event::Text(BytesText::new(content))).unwrap();
    writer.write_event(Event::End(BytesEnd::new(name))).unwrap();
}