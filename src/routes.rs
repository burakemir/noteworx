use axum::{
    extract::{Path, Query, State},
    response::{Html, IntoResponse, Redirect},
    Form,
};
use askama::Template;
use pulldown_cmark::{html, Options, Parser};
use regex::Regex;
use serde::Deserialize;
use crate::{
    db::{self, NoteFormData},
    models::{Note, Backlink},
    AppState,
};

#[derive(Template)]
#[template(path = "index.html")]
struct HomeTemplate {
    notes: Vec<Note>,
}

pub async fn home(State(state): State<AppState>) -> impl IntoResponse {
    match db::get_all_notes(&state.db_pool).await {
        Ok(notes) => Html(HomeTemplate { notes }.render().unwrap()),
        Err(_) => Html("<h1>Error</h1><p>Could not load notes.</p>".to_string()),
    }
}

#[derive(Template)]
#[template(path = "note.html")]
struct NoteTemplate {
    note: Note,
    content: String,
    backlinks: Vec<Backlink>,
}

fn render_markdown(content: &str) -> String {
    // Enable tables, footnotes, strikethrough, etc.
    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_FOOTNOTES);
    options.insert(Options::ENABLE_STRIKETHROUGH);
    options.insert(Options::ENABLE_TASKLISTS);

    // First, process wiki links: [[Page Title]] -> <a href="/note/page-title">Page Title</a>
    let wiki_link_re = Regex::new(r"\[\[(.*?)\]\]").unwrap();
    let processed_content = wiki_link_re.replace_all(content, |caps: &regex::Captures| {
        let link_text = &caps[1];
        let slug = slug::slugify(link_text);
        format!("<a href=\"/note/{}\">{}</a>", slug, link_text)
    });

    // Then, parse the processed markdown
    let parser = Parser::new_ext(&processed_content, options);
    let mut html_output = String::new();
    html::push_html(&mut html_output, parser);
    html_output
}


pub async fn view_note(
    State(state): State<AppState>,
    Path(slug): Path<String>,
) -> impl IntoResponse {
    match db::get_note_by_slug(&state.db_pool, &slug).await {
        Ok(Some(note)) => {
            let backlinks = db::get_backlinks_for_note(&state.db_pool, note.id)
                .await
                .unwrap_or_else(|_| Vec::new());

            let rendered_html = render_markdown(&note.content);
            let template = NoteTemplate {
                note,
                content: rendered_html,
                backlinks,
            };
            Html(template.render().unwrap())
        }
        Ok(None) => Html("<h1>Not Found</h1><p>Sorry, that note does not exist.</p>".to_string()),
        Err(_) => Html("<h1>Error</h1><p>Something went wrong.</p>".to_string()),
    }
}

#[derive(Template)]
#[template(path = "new_note.html")]
struct NewNoteTemplate;

pub async fn new_note_form() -> impl IntoResponse {
    Html(NewNoteTemplate.render().unwrap())
}

pub async fn create_note(
    State(state): State<AppState>,
    Form(form_data): Form<NoteFormData>,
) -> impl IntoResponse {
    match db::create_note(&state.db_pool, form_data).await {
        Ok(new_note) => Redirect::to(&format!("/note/{}", new_note.slug)),
        Err(_) => Redirect::to("/new"), // Show form again on error
    }
}

#[derive(Template)]
#[template(path = "edit_note.html")]
struct EditNoteTemplate {
    note: Note,
}

pub async fn edit_note_form(
    State(state): State<AppState>,
    Path(slug): Path<String>,
) -> impl IntoResponse {
    match db::get_note_by_slug(&state.db_pool, &slug).await {
        Ok(Some(note)) => Html(EditNoteTemplate { note }.render().unwrap()),
        Ok(None) => Html("<h1>Not Found</h1>".to_string()),
        Err(_) => Html("<h1>Error</h1>".to_string()),
    }
}

pub async fn update_note(
    State(state): State<AppState>,
    Path(slug): Path<String>,
    Form(form_data): Form<NoteFormData>,
) -> impl IntoResponse {
    match db::update_note(&state.db_pool, &slug, form_data).await {
        Ok(updated_note) => Redirect::to(&format!("/note/{}", updated_note.slug)),
        Err(_) => Redirect::to(&format!("/note/{}/edit", slug)), // Show form again on error
    }
}

pub async fn delete_note(
    State(state): State<AppState>,
    Path(slug): Path<String>,
) -> impl IntoResponse {
    match db::delete_note(&state.db_pool, &slug).await {
        Ok(_) => Redirect::to("/"),
        Err(_) => Redirect::to(&format!("/note/{}/edit", slug)), // Go back to edit page on error
    }
}

#[derive(Deserialize)]
pub struct SearchQuery {
    query: String,
}

#[derive(Template)]
#[template(path = "search_results.html")]
struct SearchResultsTemplate {
    query: String,
    notes: Vec<Note>,
}

pub async fn search_notes(
    State(state): State<AppState>,
    Query(query): Query<SearchQuery>,
) -> impl IntoResponse {
    match db::search_notes_by_title(&state.db_pool, &query.query).await {
        Ok(notes) => {
            let template = SearchResultsTemplate {
                query: query.query,
                notes,
            };
            Html(template.render().unwrap())
        }
        Err(_) => Html("<h1>Error</h1><p>Could not perform search.</p>".to_string()),
    }
}

