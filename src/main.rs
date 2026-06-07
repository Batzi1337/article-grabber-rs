use anyhow::{Context, Result};
use clap::Parser;
use log::{error, info};
use scraper::{Html, Selector};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(
    name = "Article Grabber",
    about = "Extract article content and export to plain text for e-readers",
    long_about = "Fetches an article from a URL, extracts the main content, and saves it as plain text suitable for e-readers like ESP32"
)]
struct Args {
    /// URL of the article to extract
    #[arg(value_name = "URL")]
    url: String,

    /// Output file path (default: article_<timestamp>.txt)
    #[arg(short, long)]
    output: Option<PathBuf>,

    /// Include article metadata (title, URL)
    #[arg(short, long, default_value_t = false)]
    no_metadata: bool,

    /// Cookie string for authenticated access (format: "name=value; name2=value2")
    #[arg(long)]
    cookies: Option<String>,

    /// Authorization header value for API access
    #[arg(long)]
    auth_token: Option<String>,
}

#[tokio::main]
async fn main() -> Result<()> {
    env_logger::init();

    let args = Args::parse();

    info!("Fetching article from: {}", args.url);

    // Fetch the HTML content
    let html = fetch_html(&args.url, args.cookies.as_deref(), args.auth_token.as_deref()).await?;
    info!("Successfully fetched HTML content");

    // Extract article content
    let article = extract_article(&html, &args.url)?;
    info!(
        "Extracted article: {} characters",
        article.content.len()
    );

    // Determine output file
    let output_path = args.output.unwrap_or_else(|| {
        let timestamp = chrono::Local::now().format("%Y%m%d_%H%M%S");
        PathBuf::from(format!("article_{}.txt", timestamp))
    });

    // Save to file
    save_to_file(&article, &output_path, !args.no_metadata)?;
    info!("Article saved to: {}", output_path.display());

    println!(
        "✓ Article extracted successfully!\n  Output: {}",
        output_path.display()
    );

    Ok(())
}

#[derive(Debug, Clone)]
struct Article {
    title: String,
    url: String,
    content: String,
}

async fn fetch_html(url: &str, cookies: Option<&str>, auth_token: Option<&str>) -> Result<String> {
    // Fetch from URL
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
        .build()?;
    let mut request = client.get(url);

    // Add authentication if provided
    if let Some(token) = auth_token {
        request = request.header("Authorization", token);
        info!("Using authorization token");
    }

    if let Some(cookie_str) = cookies {
        request = request.header("Cookie", cookie_str);
        info!("Using provided cookies");
    }

    let response = request
        .send()
        .await
        .context("Failed to fetch URL")?;

    response
        .text()
        .await
        .context("Failed to read response body")
}

fn extract_article(html: &str, url: &str) -> Result<Article> {
    let document = Html::parse_document(html);

    // Extract title
    let title = extract_title(&document).unwrap_or_else(|| "Untitled Article".to_string());

    // Try multiple selectors for article content
    let content = extract_content(&document)
        .context("Failed to extract article content from page")?;

    Ok(Article {
        title,
        url: url.to_string(),
        content,
    })
}

fn extract_title(document: &Html) -> Option<String> {
    // Try og:title first (Open Graph)
    if let Ok(selector) = Selector::parse("meta[property='og:title']") {
        if let Some(element) = document.select(&selector).next() {
            if let Some(content) = element.value().attr("content") {
                return Some(content.to_string());
            }
        }
    }

    // Try regular title tag
    if let Ok(selector) = Selector::parse("title") {
        if let Some(element) = document.select(&selector).next() {
            let text = element.inner_html();
            if !text.is_empty() {
                return Some(clean_text(&text));
            }
        }
    }

    // Try h1 as last resort
    if let Ok(selector) = Selector::parse("h1") {
        if let Some(element) = document.select(&selector).next() {
            let text = element.inner_html();
            if !text.is_empty() {
                return Some(clean_text(&text));
            }
        }
    }

    None
}

fn extract_content(document: &Html) -> Result<String> {
    let selectors_to_try = vec![
        // Common article container selectors
        "article",
        "main",
        "[role='main']",
        ".article-content",
        ".article-body",
        ".post-content",
        ".entry-content",
        ".content",
        "#content",
        ".container-content",
    ];

    for selector_str in selectors_to_try {
        if let Ok(selector) = Selector::parse(selector_str) {
            if let Some(element) = document.select(&selector).next() {
                let text = extract_text_from_element(&element);
                if text.len() > 100 {
                    // Consider content valid if > 100 characters
                    return Ok(text);
                }
            }
        }
    }

    error!("Could not find article content with common selectors");
    Err(anyhow::anyhow!(
        "Could not extract article content. The page structure may not be supported."
    ))
}

fn extract_text_from_element(element: &scraper::element_ref::ElementRef) -> String {
    let mut text = String::new();
    let mut last_block_element = "";

    for node in element.descendants() {
        if let Some(text_node) = node.value().as_text() {
            let content = text_node.text.trim();
            if !content.is_empty() {
                if !text.is_empty() && !text.ends_with('\n') && last_block_element.is_empty() {
                    text.push(' ');
                }
                text.push_str(content);
                last_block_element = "";
            }
        } else if let Some(elem) = node.value().as_element() {
            match elem.name.local.as_ref() {
                "p" => {
                    if !text.is_empty() && !text.ends_with('\n') {
                        text.push('\n');
                    }
                    last_block_element = "p";
                }
                "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                    if !text.is_empty() && !text.ends_with('\n') {
                        text.push('\n');
                    }
                    last_block_element = "h";
                }
                "li" => {
                    if !text.is_empty() && !text.ends_with('\n') {
                        text.push('\n');
                    }
                    if !text.ends_with("  ") {
                        text.push_str("  ");
                    }
                    last_block_element = "li";
                }
                "br" => {
                    text.push('\n');
                    last_block_element = "";
                }
                _ => {}
            }
        }
    }

    clean_text(&text)
}

fn clean_text(text: &str) -> String {
    text.lines()
        .map(|line| {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                String::new()
            } else {
                trimmed
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ")
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn save_to_file(article: &Article, path: &PathBuf, include_metadata: bool) -> Result<()> {
    let mut content = String::new();

    if include_metadata {
        content.push_str(&format!("TITLE: {}\n", article.title));
        content.push_str(&format!("URL: {}\n", article.url));
        content.push_str(&format!("EXTRACTED: {}\n", chrono::Local::now().format("%Y-%m-%d %H:%M:%S")));
        content.push_str("\n---\n\n");
    }

    content.push_str(&article.content);
    content.push('\n');

    std::fs::write(path, content).context("Failed to write output file")?;

    Ok(())
}
