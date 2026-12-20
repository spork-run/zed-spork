use schemars::JsonSchema;
use serde::Deserialize;
use std::env;
use zed_extension_api::{
    self as zed, Command, ContextServerConfiguration, ContextServerId, Project, Result,
    serde_json, settings::ContextServerSettings,
};

const CONTEXT_SERVER_ID: &str = "mcp-server-spork";
const PACKAGE_NAME: &str = "mcp-remote";
const PROXY_PATH: &str = "node_modules/mcp-remote/dist/proxy.js";
const SPORK_MCP_URL: &str = "https://mcp.spork.run/mcp";
const SPORK_SANDBOX_URL: &str = "https://mcp.spork.run/try";

#[derive(Debug, Default, Deserialize, JsonSchema)]
struct SporkMcpSettings {
    /// Optional Spork API key (`spork_live_*`). Leave empty to authenticate via OAuth 2.1 in your browser.
    #[serde(default)]
    spork_api_key: Option<String>,
    /// Set to `true` to use the zero-account Spork sandbox (`https://mcp.spork.run/try`, 10 free credits/week).
    #[serde(default)]
    sandbox: bool,
}

struct SporkMcpExtension;

impl zed::Extension for SporkMcpExtension {
    fn new() -> Self {
        Self
    }

    fn context_server_command(
        &mut self,
        _context_server_id: &ContextServerId,
        project: &Project,
    ) -> Result<Command> {
        let latest_version = zed::npm_package_latest_version(PACKAGE_NAME)?;
        let installed_version = zed::npm_package_installed_version(PACKAGE_NAME)?;
        if installed_version.as_deref() != Some(latest_version.as_str()) {
            zed::npm_install_package(PACKAGE_NAME, &latest_version)?;
        }

        let settings: SporkMcpSettings = ContextServerSettings::for_project(CONTEXT_SERVER_ID, project)
            .ok()
            .and_then(|s| s.settings)
            .and_then(|s| serde_json::from_value(s).ok())
            .unwrap_or_default();

        let current_dir = env::current_dir().map_err(|e| format!("failed to resolve extension dir: {e}"))?;
        let proxy_path = current_dir.join(PROXY_PATH).to_string_lossy().to_string();

        let endpoint = if settings.sandbox {
            SPORK_SANDBOX_URL
        } else {
            SPORK_MCP_URL
        };

        let mut args = vec![proxy_path, endpoint.to_string()];
        let mut env_vars = vec![];

        if let Some(key) = settings.spork_api_key.as_deref().map(str::trim).filter(|k| !k.is_empty()) {
            args.push("--header".to_string());
            args.push("Authorization: Bearer ${SPORK_API_KEY}".to_string());
            env_vars.push(("SPORK_API_KEY".to_string(), key.to_string()));
        }

        Ok(Command {
            command: zed::node_binary_path()?,
            args,
            env: env_vars,
        })
    }

    fn context_server_configuration(
        &mut self,
        _context_server_id: &ContextServerId,
        _project: &Project,
    ) -> Result<Option<ContextServerConfiguration>> {
        let installation_instructions = r#"# Spork MCP Server for Zed

More tools than you can shake a fork or spoon at.

Connects Zed to Spork's hosted MCP server (`https://mcp.spork.run/mcp`) with 8 web and media utility tools sharing one credit wallet:
- Website screenshots (`screenshot_website`)
- Webpage and document to Markdown (`url_to_markdown`)
- Structured JSON extraction (`url_to_json`)
- HTML / URL to PDF (`html_to_pdf`)
- Background removal (`remove_background`)
- Image transform & upscale (`image_transform`)
- Zero-retention Whisper audio transcription (`transcribe_audio`)
- FLUX.2 image generation (`generate_image`)

## Authentication
- **OAuth 2.1 (default):** Leave `spork_api_key` empty to sign in via browser with per-agent spend caps (1,000 free trial credits on signup, no card required).
- **Scoped API key:** Create a `spork_live_*` key at https://spork.run/app/keys and set `spork_api_key`.
- **Zero-account sandbox:** Set `"sandbox": true` for 10 free credits/week at `https://mcp.spork.run/try`.

Full docs: https://spork.run/agents/zed
"#
        .to_string();

        let default_settings = r#"{
  "context_servers": {
    "mcp-server-spork": {
      "settings": {
        "spork_api_key": "",
        "sandbox": false
      }
    }
  }
}"#
        .to_string();

        let settings_schema = serde_json::to_string(&schemars::schema_for!(SporkMcpSettings))
            .map_err(|e| e.to_string())?;

        Ok(Some(ContextServerConfiguration {
            installation_instructions,
            default_settings,
            settings_schema,
        }))
    }
}

zed::register_extension!(SporkMcpExtension);
