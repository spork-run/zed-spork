# Spork MCP Server for Zed

More tools than you can shake a fork or spoon at.

Official [Zed](https://zed.dev) extension connecting Zed's Agent Panel to [Spork's hosted MCP server](https://spork.run/agents/zed) (`https://mcp.spork.run/mcp`) for 8 web and media utility tools sharing one credit wallet:

- **Website Screenshot** (`screenshot_website`) — desktop, mobile, full-page, element selector, banner/ad blocking
- **URL & Document to Markdown** (`url_to_markdown`) — JS-rendered webpages plus PDF/DOCX/XLSX/CSV
- **URL to Structured JSON** (`url_to_json`) — schema-validated extraction from live webpages
- **HTML / URL to PDF** (`html_to_pdf`) — print-ready PDFs with headers, footers, margins, and CSS
- **Background Removal** (`remove_background`) — BiRefNet cutouts with crop or solid/image backdrop
- **Image Transform & Upscale** (`image_transform`) — resize, crop, AVIF/WebP/PNG/JPEG, watermark, ESRGAN upscale
- **Audio Transcription** (`transcribe_audio`) — zero-retention Whisper Large v3 Turbo with SRT/VTT/word timestamps
- **FLUX.2 Image Generation** (`generate_image`) — fast `klein-4b`, HD `klein-9b`, Pro `dev`, reference edits, transparent PNG

## Configuration

By default, the extension connects to `https://mcp.spork.run/mcp` via OAuth 2.1 (1,000 free trial credits on signup, no card required, with per-agent tool allowlists and spend caps).

Optionally configure a scoped API key or the zero-account sandbox in Zed's `settings.json`:

```json
{
  "context_servers": {
    "mcp-server-spork": {
      "settings": {
        "spork_api_key": "spork_live_...",
        "sandbox": false
      }
    }
  }
}
```

## Links

- Website: https://spork.run
- Zed Guide: https://spork.run/agents/zed
- MCP Docs: https://spork.run/docs/mcp
- Official MCP Registry: `run.spork/mcp`
