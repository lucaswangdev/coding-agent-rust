use crate::llm::LLMInterface;
use crate::tools::ToolRegistry;

const SYSTEM_PROMPT: &str = "You are a Coding Agent. You help users accomplish programming tasks.

When given a task, you must output EXACTLY ONE command to execute. Use this format:
[COMMAND]write:/path/to/file:content here[/COMMAND]
[COMMAND]bash:ls -la[/COMMAND]
[COMMAND]read_file:/path/to/file[/COMMAND]

Available commands:
- write:/path/to/file:content  - Write content to a file
- bash:command                 - Execute a bash command
- read_file:/path/to/file      - Read a file

When the task is COMPLETE, output:
[DONE]Your summary message here[/DONE]

Example:
User: Create a hello.py that prints Hello
You: [COMMAND]write:hello.py:print(\"Hello\")[/COMMAND]";

#[derive(Debug)]
struct Command {
    tool_name: String,
    args: Vec<(String, String)>,
}

pub struct CodingAgent {
    llm: LLMInterface,
    max_iterations: usize,
    history: Vec<String>,
}

impl CodingAgent {
    pub fn new(llm: LLMInterface) -> Self {
        Self {
            llm,
            max_iterations: 10,
            history: Vec::new(),
        }
    }

    pub fn run(&mut self, task: &str) -> String {
        self.history.clear();
        self.history.push(format!("user: {}", task));

        for _iteration in 1..=self.max_iterations {
            let input = self.history.join("\n");

            let response = match self.llm.chat(&[("user", &format!("{}\n\n{}", SYSTEM_PROMPT, input))]) {
                Ok(resp) => resp,
                Err(e) => return format!("LLM Error: {}", e),
            };

            let content = response.content.unwrap_or_default();

            if let Some(done_msg) = self.extract_done(&content) {
                return done_msg;
            }

            if let Some(cmd) = self.extract_command(&content) {
                let result = ToolRegistry::execute(&cmd.tool_name, &cmd.args.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect::<Vec<_>>());
                self.history.push(format!("assistant: {}", content));
                self.history.push(format!("user: Result: {}", result.content));
            } else {
                return content;
            }
        }

        format!("Max iterations ({}) reached.", self.max_iterations)
    }

    fn extract_done(&self, content: &str) -> Option<String> {
        let start = content.find("[DONE]")?;
        let end = content.find("[/DONE]")?;
        if start < end {
            Some(content[start + 6..end].trim().to_string())
        } else {
            None
        }
    }

    fn extract_command(&self, content: &str) -> Option<Command> {
        let start = content.find("[COMMAND]")?;
        let end = content.find("[/COMMAND]")?;
        if start >= end {
            return None;
        }

        let cmd_str = &content[start + 9..end].trim();
        
        if cmd_str.starts_with("write:") {
            let after_write = &cmd_str[6..];
            if let Some(colon_pos) = after_write.find(':') {
                let path = after_write[..colon_pos].to_string();
                let content_arg = after_write[colon_pos + 1..].to_string();
                return Some(Command {
                    tool_name: "write_file".to_string(),
                    args: vec![("path".to_string(), path), ("content".to_string(), content_arg)],
                });
            }
        } else if cmd_str.starts_with("bash:") {
            let command = cmd_str[5..].to_string();
            return Some(Command {
                tool_name: "bash".to_string(),
                args: vec![("command".to_string(), command)],
            });
        } else if cmd_str.starts_with("read_file:") {
            let path = cmd_str[10..].to_string();
            return Some(Command {
                tool_name: "read_file".to_string(),
                args: vec![("path".to_string(), path)],
            });
        }

        None
    }
}
