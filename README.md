# Article Grabber

A Rust application that extracts article content from web pages and exports it as plain text suitable for e-readers like the ESP32.

## Features

- **HTML Scraping**: Fetches and parses web articles
- **Smart Content Detection**: Automatically identifies article content using common HTML patterns
- **Text Extraction**: Converts HTML to clean, readable plain text
- **Metadata**: Includes article title, URL, and extraction timestamp
- **ESP32 Compatible**: Generates lightweight text files optimized for e-reader displays
- **Error Handling**: Graceful error messages for unsupported page structures

## Requirements

- Rust 1.70+ (with Cargo)
- Internet connection to fetch articles

## Installation

Clone the repository and build:

```bash
cd article-grabber-rs
cargo build --release
```

The executable will be at `target/release/article-grabber`.

## Usage

### Basic usage - extract article and save with auto-generated filename

```bash
./article-grabber "https://example.com/article"
```

This creates a file like `article_20240607_112611.txt` in the current directory.

### Specify custom output file

```bash
./article-grabber "https://example.com/article" -o my-article.txt
```

### Extract from local saved HTML file

If you've already downloaded an article to an HTML file:

```bash
./article-grabber saved-article.html -o article.txt
```

### Handling Authenticated/Paywall-Protected Content

**Option 1: Use saved HTML from authenticated session** (Recommended for paywalled content)

If you can access the article through your browser while logged in:

1. Save the entire webpage (File → Save Page As) 
2. Extract content from the saved file:

```bash
./article-grabber saved-article.html -o article.txt
```

This works because the saved HTML file contains the full article content from when you were authenticated.

**Option 2: Pass authentication cookies**

If you need to fetch from a URL that requires authentication:

```bash
./article-grabber "https://example.com/article" --cookies "session_id=abc123; auth_token=xyz789"
```

**Option 3: Use Authorization token**

For API-based authentication:

```bash
./article-grabber "https://example.com/article" --auth-token "Bearer your_token_here"
```

### Exclude metadata (title, URL, timestamp)

```bash
./article-grabber "https://example.com/article" --no-metadata
```

### Enable logging for debugging

```bash
RUST_LOG=info ./article-grabber "https://example.com/article"
```

For more verbose output:

```bash
RUST_LOG=debug ./article-grabber "https://example.com/article"
```

## How It Works

1. **Fetch**: Downloads the HTML from the provided URL
2. **Parse**: Uses CSS selectors to identify article containers
3. **Extract**: Pulls text from the identified content area
4. **Clean**: Normalizes whitespace and formatting
5. **Save**: Writes plain text to file with optional metadata header

### Content Detection

The application tries multiple common selectors to locate article content:

- `<article>` tag
- `<main>` tag
- Elements with `role="main"`
- Classes: `.article-content`, `.article-body`, `.post-content`, `.entry-content`, `.content`
- IDs: `#content`

### Text Format

The output file format:

```
TITLE: Article Title Here
URL: https://example.com/article
EXTRACTED: 2024-06-07 11:26:11

---

Main article content starts here...
Paragraphs are separated by blank lines.
The text is optimized for readability on small screens.
```

If using `--metadata 0`, the file contains only the article text.

## Typical Workflow for ESP32 E-Reader

1. Extract article to text file:

```bash
./article-grabber "https://example.com/article" -o article.txt
```

2. Transfer the text file to your ESP32 device (via USB, SPIFFS, or network)
3. Display on your e-reader application

The plain text format ensures compatibility with any e-reader application and minimal memory usage on embedded devices.

## Supported Websites

The tool works best with standard HTML articles that use semantic markup:

- News websites
- Blog posts
- Medium-style platforms
- Most content management systems

If a website uses JavaScript to load content or has non-standard HTML structure, the extraction may fail. In such cases, you may need to copy the article content manually or use the `--output` option to specify a custom parser.

## Troubleshooting

### "Could not extract article content"

The page structure isn't recognized. Try:

1. Ensuring the URL points directly to an article page
2. Checking if the site requires authentication
3. Verifying the page has semantic HTML markup

### Network errors

Ensure:

- You have internet connectivity
- The URL is correct and accessible
- The website isn't blocking the request (some sites block non-browser user agents)

## Development

Run tests:

```bash
cargo test
```

Build in release mode (optimized):

```bash
cargo build --release
```

## Dependencies

- **reqwest**: HTTP client for fetching web pages
- **scraper**: HTML parsing with CSS selectors
- **tokio**: Async runtime
- **clap**: Command-line argument parsing
- **chrono**: Timestamp handling
- **anyhow**: Error handling
- **log/env_logger**: Logging

## License

MIT

## Contributing

Contributions welcome! Areas for improvement:

- Support for more complex page layouts
- JavaScript-rendered content support
- Article metadata extraction (author, date)
- Output format options (markdown, EPUB)
