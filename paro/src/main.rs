use opensearch_client::Document;
use opensearch_dsl::*;
use opensearch_macro::OpenSearch;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::sync::OnceLock;

static OPENSEARCH: OnceLock<opensearch_client::OsClient> = OnceLock::new();

pub fn get_opensearch() -> &'static opensearch_client::OsClient {
    OPENSEARCH.get_or_init(|| {
        opensearch_client::OsClient::from_environment()
            .expect("Failed to load OPENSEARCH configuration")
    })
}

#[derive(Debug, Clone, Serialize, Deserialize, OpenSearch)]
#[os(index = "paro_movies")]
pub struct Movie {
    #[os(id)]
    pub id: String,
    pub title: String,
    pub director: String,
    pub year: u32,
    pub tags: Vec<String>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Create client configuration

    let _client = get_opensearch();

    let movie = Movie {
        id: "movie123".to_string(),
        title: "Inception".to_string(),
        director: "Christopher Nolan".to_string(),
        year: 2010,
        tags: vec!["sci-fi".to_string(), "thriller".to_string()],
    };

    // Save to OpenSearch
    let response = movie.save().await?;
    println!("Saved movie with ID: {}", response.id);

    // Retrieve by ID
    let retrieved_movie = Movie::get("movie123").await?;
    println!("Retrieved: {}", retrieved_movie.title);

    // Update the movie
    Movie::update(
        "movie123",
        &json!({
            "tags": ["sci-fi", "thriller", "mind-bending"]
        }),
    )
    .await?;

    // Search for movies
    let search_results =
        Movie::find(Search::new().query(Query::term("tags", "sci-fi")).size(10)).await?;

    for hit in search_results.hits.hits {
        if let Some(movie) = hit.source {
            println!("Found movie: {}", movie.title);
        }
    }

    Ok(())
}
