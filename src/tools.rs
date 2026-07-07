use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};
use std::io::Read;

#[derive(Debug, Clone)]
pub struct ToolResult {
    pub success: bool,
    pub content: String,
    pub error: Option<String>,
}

pub struct ToolRegistry;

impl ToolRegistry {
    pub fn execute_write_file(path: &str, content: &str) -> ToolResult {
        match fs::write(path, content) {
            Ok(_) => ToolResult {
                success: true,
                content: format!("Successfully wrote to {}", path),
                error: None,
            },
            Err(e) => ToolResult {
                success: false,
                content: String::new(),
                error: Some(format!("Error writing file: {}", e)),
            },
        }
    }

    pub fn execute_read_file(path: &str) -> ToolResult {
        if !Path::new(path).exists() {
            return ToolResult {
                success: false,
                content: String::new(),
                error: Some(format!("File not found: {}", path)),
            };
        }

        let mut file = match fs::File::open(path) {
            Ok(f) => f,
            Err(e) => return ToolResult {
                success: false,
                content: String::new(),
                error: Some(format!("Error opening file: {}", e)),
            },
        };

        let mut contents = String::new();
        match file.read_to_string(&mut contents) {
            Ok(_) => {
                let truncated = if contents.len() > 10240 {
                    format!("{}... (truncated)", &contents[..10240])
                } else {
                    contents
                };
                ToolResult {
                    success: true,
                    content: truncated,
                    error: None,
                }
            }
            Err(e) => ToolResult {
                success: false,
                content: String::new(),
                error: Some(format!("Error reading file: {}", e)),
            },
        }
    }

    pub fn execute_bash(command: &str) -> ToolResult {
        let output = Command::new("sh")
            .arg("-c")
            .arg(command)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output();

        match output {
            Ok(out) => {
                let stdout = String::from_utf8_lossy(&out.stdout);
                let stderr = String::from_utf8_lossy(&out.stderr);
                let combined = if stderr.is_empty() {
                    stdout.to_string()
                } else {
                    format!("{}{}", stdout, stderr)
                };

                if out.status.success() {
                    ToolResult {
                        success: true,
                        content: if combined.is_empty() {
                            "(no output)".to_string()
                        } else {
                            combined
                        },
                        error: None,
                    }
                } else {
                    ToolResult {
                        success: false,
                        content: combined,
                        error: Some(format!("Command exited with code: {:?}", out.status.code())),
                    }
                }
            }
            Err(e) => ToolResult {
                success: false,
                content: String::new(),
                error: Some(format!("Error executing command: {}", e)),
            },
        }
    }

    pub fn execute(tool_name: &str, args: &[(&str, &str)]) -> ToolResult {
        match tool_name {
            "write_file" => {
                let path = args.iter().find(|(k, _)| *k == "path").map(|(_, v)| *v).unwrap_or("");
                let content = args.iter().find(|(k, _)| *k == "content").map(|(_, v)| *v).unwrap_or("");
                Self::execute_write_file(path, content)
            }
            "read_file" => {
                let path = args.iter().find(|(k, _)| *k == "path").map(|(_, v)| *v).unwrap_or("");
                Self::execute_read_file(path)
            }
            "bash" => {
                let command = args.iter().find(|(k, _)| *k == "command").map(|(_, v)| *v).unwrap_or("");
                Self::execute_bash(command)
            }
            _ => ToolResult {
                success: false,
                content: String::new(),
                error: Some(format!("Unknown tool: {}", tool_name)),
            },
        }
    }
}
