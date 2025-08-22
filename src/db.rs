use crate::models::{Note, Backlink};
use regex::Regex;
use serde::Deserialize;
use slug::slugify;
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Debug, Deserialize)]
pub struct NoteFormData {
    pub title: String,
    pub content: String,
}

/// Parses markdown content and extracts the slugs of all [[WikiLinks]].
fn parse_links_from_content(content: &str) -> Vec<String> {
    let wiki_link_re = Regex::new(r"\[\[(.*?)\]\]").unwrap();
    wiki_link_re
        .captures_iter(content)
        .map(|caps| slugify(&caps[1]))
        .collect()
}

/// Updates the note_links table for a given note.
/// Deletes all old links from the note and creates new ones based on current content.
async fn update_links_for_note(
    pool: &PgPool,
    source_note_id: Uuid,
    content: &str,
) -> Result<(), sqlx::Error> {
    // Step 1: Delete all existing links originating from this note.
    sqlx::query!("DELETE FROM note_links WHERE source_note_id = $1", source_note_id)
        .execute(pool)
        .await?;

    // Step 2: Parse new links from content.
    let target_slugs = parse_links_from_content(content);
    if target_slugs.is_empty() {
        return Ok(());
    }

    // Step 3: Find the IDs of the target notes.
    let target_notes = sqlx::query!(
        "SELECT id FROM notes WHERE slug = ANY($1)",
        &target_slugs
    )
    .fetch_all(pool)
    .await?;

    // Step 4: Insert the new links.
    for target_note in target_notes {
        sqlx::query!(
            "INSERT INTO note_links (source_note_id, target_note_id) VALUES ($1, $2) ON CONFLICT DO NOTHING",
            source_note_id,
            target_note.id
        )
        .execute(pool)
        .await?;
    }

    Ok(())
}

pub async fn create_note(pool: &PgPool, note_data: NoteFormData) -> Result<Note, sqlx::Error> {
    let slug = slugify(&note_data.title);
    let new_note = sqlx::query_as!(
        Note,
        r#"
        INSERT INTO notes (id, title, slug, content)
        VALUES ($1, $2, $3, $4)
        RETURNING id, title, slug, content, created_at, updated_at
        "#,
        Uuid::new_v4(),
        note_data.title,
        slug,
        note_data.content
    )
    .fetch_one(pool)
    .await?;

    // Update links table
    update_links_for_note(pool, new_note.id, &new_note.content).await?;

    Ok(new_note)
}

pub async fn get_note_by_slug(pool: &PgPool, slug: &str) -> Result<Option<Note>, sqlx::Error> {
    let note = sqlx::query_as!(
        Note,
        "SELECT id, title, slug, content, created_at, updated_at FROM notes WHERE slug = $1",
        slug
    )
    .fetch_optional(pool)
    .await?;

    Ok(note)
}

pub async fn get_all_notes(pool: &PgPool) -> Result<Vec<Note>, sqlx::Error> {
    let notes = sqlx::query_as!(
        Note,
        "SELECT id, title, slug, content, created_at, updated_at FROM notes ORDER BY updated_at DESC"
    )
    .fetch_all(pool)
    .await?;

    Ok(notes)
}

pub async fn update_note(
    pool: &PgPool,
    original_slug: &str,
    note_data: NoteFormData,
) -> Result<Note, sqlx::Error> {
    let new_slug = slugify(&note_data.title);
    let updated_note = sqlx::query_as!(
        Note,
        r#"
        UPDATE notes
        SET title = $1, slug = $2, content = $3, updated_at = NOW()
        WHERE slug = $4
        RETURNING id, title, slug, content, created_at, updated_at
        "#,
        note_data.title,
        new_slug,
        note_data.content,
        original_slug
    )
    .fetch_one(pool)
    .await?;

    // Update links table
    update_links_for_note(pool, updated_note.id, &updated_note.content).await?;

    Ok(updated_note)
}

pub async fn delete_note(pool: &PgPool, slug: &str) -> Result<(), sqlx::Error> {
    // We don't need to manually delete from note_links because the foreign key
    // has ON DELETE CASCADE, which handles it automatically.
    sqlx::query!("DELETE FROM notes WHERE slug = $1", slug)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn get_backlinks_for_note(pool: &PgPool, note_id: Uuid) -> Result<Vec<Backlink>, sqlx::Error> {
    let backlinks = sqlx::query_as!(
        Backlink,
        r#"
        SELECT s.title, s.slug
        FROM notes s
        JOIN note_links l ON s.id = l.source_note_id
        WHERE l.target_note_id = $1
        ORDER BY s.title
        "#,
        note_id
    )
    .fetch_all(pool)
    .await?;

    Ok(backlinks)
}

pub async fn search_notes_by_title(pool: &PgPool, query: &str) -> Result<Vec<Note>, sqlx::Error> {
    let search_query = format!("%{}%", query);
    let notes = sqlx::query_as!(
        Note,
        "SELECT id, title, slug, content, created_at, updated_at FROM notes WHERE title ILIKE $1 ORDER BY updated_at DESC",
        search_query
    )
    .fetch_all(pool)
    .await?;

    Ok(notes)
}
