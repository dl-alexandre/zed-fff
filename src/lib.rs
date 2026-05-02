use std::collections::HashMap;

use zed::process;
use zed::settings::ContextServerSettings;
use zed::{serde_json::Value, ContextServerConfiguration, ContextServerId};
use zed_extension_api as zed;

const CONTEXT_SERVER_ID: &str = "fff";
const DEFAULT_BINARY: &str = "fff-mcp";

struct FffExtension;

impl zed::Extension for FffExtension {
    fn new() -> Self {
        Self
    }

    fn context_server_command(
        &mut self,
        context_server_id: &ContextServerId,
        project: &zed::Project,
    ) -> zed::Result<zed::Command> {
        if context_server_id.as_ref() != CONTEXT_SERVER_ID {
            return Err(format!("unknown context server `{context_server_id}`"));
        }

        let zed_settings = ContextServerSettings::for_project(CONTEXT_SERVER_ID, project)?;
        let fff_settings = FffSettings::from_value(zed_settings.settings.as_ref())?;

        let command_settings = zed_settings.command;
        let command = command_settings
            .as_ref()
            .and_then(|command| command.path.clone())
            .or_else(|| fff_settings.fff_binary_path.as_ref().cloned())
            .unwrap_or_else(|| DEFAULT_BINARY.to_string());

        validate_fff_binary(&command)?;

        let mut args = command_settings
            .as_ref()
            .and_then(|command| command.arguments.clone())
            .unwrap_or_default();
        args.extend(fff_settings.args());

        let mut env = command_settings
            .and_then(|command| command.env)
            .unwrap_or_default();
        fff_settings.extend_env(&mut env);
        let mut env: Vec<(String, String)> = env.into_iter().collect();
        env.sort_by(|left, right| left.0.cmp(&right.0));

        Ok(zed::Command { command, args, env })
    }

    fn context_server_configuration(
        &mut self,
        context_server_id: &ContextServerId,
        _project: &zed::Project,
    ) -> zed::Result<Option<ContextServerConfiguration>> {
        if context_server_id.as_ref() != CONTEXT_SERVER_ID {
            return Ok(None);
        }

        Ok(Some(ContextServerConfiguration {
            installation_instructions: INSTALLATION_INSTRUCTIONS.to_string(),
            settings_schema: SETTINGS_SCHEMA.to_string(),
            default_settings: DEFAULT_SETTINGS.to_string(),
        }))
    }
}

#[derive(Default)]
struct FffSettings {
    fff_binary_path: Option<String>,
    base_path: Option<String>,
    frecency_db: Option<String>,
    history_db: Option<String>,
    log_file: Option<String>,
    log_level: Option<String>,
    no_update_check: bool,
    no_warmup: bool,
    max_cached_files: Option<String>,
}

impl FffSettings {
    fn from_value(value: Option<&Value>) -> zed::Result<Self> {
        let Some(value) = value else {
            return Ok(Self::default());
        };

        let Some(settings) = value.as_object() else {
            return Err("`context_servers.fff.settings` must be an object".to_string());
        };

        Ok(Self {
            fff_binary_path: optional_string(settings.get("fff_binary_path"), "fff_binary_path")?,
            base_path: optional_string(settings.get("base_path"), "base_path")?,
            frecency_db: optional_string(settings.get("frecency_db"), "frecency_db")?,
            history_db: optional_string(settings.get("history_db"), "history_db")?,
            log_file: optional_string(settings.get("log_file"), "log_file")?,
            log_level: optional_string(settings.get("log_level"), "log_level")?,
            no_update_check: optional_bool(settings.get("no_update_check"), "no_update_check")?
                .unwrap_or(false),
            no_warmup: optional_bool(settings.get("no_warmup"), "no_warmup")?.unwrap_or(false),
            max_cached_files: optional_u64_or_string(
                settings.get("max_cached_files"),
                "max_cached_files",
            )?,
        })
    }

    fn args(&self) -> Vec<String> {
        let mut args = Vec::new();

        push_option(&mut args, "--frecency-db", self.frecency_db.as_deref());
        push_option(&mut args, "--history-db", self.history_db.as_deref());
        push_option(&mut args, "--log-file", self.log_file.as_deref());
        push_option(&mut args, "--log-level", self.log_level.as_deref());

        if self.no_update_check {
            args.push("--no-update-check".to_string());
        }

        if self.no_warmup {
            args.push("--no-warmup".to_string());
        }

        if let Some(max_cached_files) = &self.max_cached_files {
            args.push("--max-cached-files".to_string());
            args.push(max_cached_files.clone());
        }

        if let Some(base_path) = &self.base_path {
            args.push(base_path.clone());
        }

        args
    }

    fn extend_env(&self, env: &mut HashMap<String, String>) {
        if let Some(max_cached_files) = &self.max_cached_files {
            env.entry("FFF_MAX_CACHED_FILES".to_string())
                .or_insert_with(|| max_cached_files.clone());
        }
    }
}

fn optional_string(value: Option<&Value>, key: &str) -> zed::Result<Option<String>> {
    let Some(value) = value else {
        return Ok(None);
    };

    if value.is_null() {
        return Ok(None);
    }

    value
        .as_str()
        .map(|value| Some(value.to_string()))
        .ok_or_else(|| format!("`{key}` must be a string"))
}

fn optional_bool(value: Option<&Value>, key: &str) -> zed::Result<Option<bool>> {
    let Some(value) = value else {
        return Ok(None);
    };

    if value.is_null() {
        return Ok(None);
    }

    value
        .as_bool()
        .map(Some)
        .ok_or_else(|| format!("`{key}` must be a boolean"))
}

fn optional_u64_or_string(value: Option<&Value>, key: &str) -> zed::Result<Option<String>> {
    let Some(value) = value else {
        return Ok(None);
    };

    if value.is_null() {
        return Ok(None);
    }

    if let Some(value) = value.as_u64() {
        return Ok(Some(value.to_string()));
    }

    value
        .as_str()
        .map(|value| Some(value.to_string()))
        .ok_or_else(|| format!("`{key}` must be a positive integer or string"))
}

fn push_option(args: &mut Vec<String>, flag: &str, value: Option<&str>) {
    if let Some(value) = value {
        args.push(flag.to_string());
        args.push(value.to_string());
    }
}

fn validate_fff_binary(command: &str) -> zed::Result<()> {
    let mut version_command = process::Command::new(command).arg("--version");
    let output = version_command.output().map_err(|err| {
        format!(
            "Could not run `{command} --version`.\n\n\
             Install fff-mcp first, or set `context_servers.fff.settings.fff_binary_path` \
             or `context_servers.fff.command.path` to the absolute path of the binary.\n\n\
             Underlying error: {err}"
        )
    })?;

    if output.status == Some(0) {
        return Ok(());
    }

    let stderr = String::from_utf8_lossy(&output.stderr);
    let stdout = String::from_utf8_lossy(&output.stdout);

    Err(format!(
        "`{command} --version` exited with status {:?}.\n\nstdout:\n{}\n\nstderr:\n{}",
        output.status, stdout, stderr
    ))
}

const INSTALLATION_INSTRUCTIONS: &str = r#"Install `fff-mcp` and ensure it is on Zed's PATH.

Recommended upstream install:

```sh
curl -fsSL https://raw.githubusercontent.com/dmtrKovalenko/fff.nvim/main/install-mcp.sh | bash
```

Install order:

1. Install fff / fff-mcp first.
2. Install zed-fff second.
3. Configure a command override only if fff-mcp is not on PATH.

If `fff-mcp` is installed outside PATH, set `context_servers.fff.settings.fff_binary_path` to its absolute path."#;

const DEFAULT_SETTINGS: &str = r#"{
  "settings": {
    "fff_binary_path": "fff-mcp",
    "base_path": null,
    "frecency_db": null,
    "history_db": null,
    "log_file": null,
    "log_level": "info",
    "no_update_check": false,
    "no_warmup": false,
    "max_cached_files": null
  }
}"#;

const SETTINGS_SCHEMA: &str = r#"{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "type": "object",
  "properties": {
    "settings": {
      "type": "object",
      "properties": {
        "fff_binary_path": {
          "type": "string",
          "description": "Path to the fff-mcp executable. Defaults to fff-mcp on PATH."
        },
        "base_path": {
          "type": ["string", "null"],
          "description": "Base directory passed to fff-mcp. Leave null to let fff-mcp use its launch working directory."
        },
        "frecency_db": {
          "type": ["string", "null"],
          "description": "Path to the fff frecency database."
        },
        "history_db": {
          "type": ["string", "null"],
          "description": "Path to the fff query history database."
        },
        "log_file": {
          "type": ["string", "null"],
          "description": "Path to the fff log file."
        },
        "log_level": {
          "type": ["string", "null"],
          "enum": ["trace", "debug", "info", "warn", "error", null],
          "description": "Log level passed to fff-mcp."
        },
        "no_update_check": {
          "type": "boolean",
          "description": "Disable fff-mcp update checks on startup."
        },
        "no_warmup": {
          "type": "boolean",
          "description": "Disable eager mmap warmup after the initial scan."
        },
        "max_cached_files": {
          "type": ["integer", "string", "null"],
          "minimum": 0,
          "description": "Maximum number of files whose content is kept persistently in memory."
        }
      },
      "additionalProperties": false
    }
  }
}"#;

zed::register_extension!(FffExtension);
