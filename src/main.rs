use clap::Parser;
use std::env;

mod agent;
mod llm;
mod tools;

use agent::CodingAgent;
use llm::LLMInterface;

#[derive(Parser, Debug)]
#[command(name = "coding-agent")]
#[command(about = "A coding agent using MiniMax LLM")]
struct Args {
    #[arg(long)]
    api_key: Option<String>,
    
    #[arg(short, long)]
    interactive: bool,
    
    #[arg(trailing_var_arg = true)]
    task: Option<Vec<String>>,
}

fn main() {
    let args = Args::parse();
    
    let api_key = args.api_key
        .or_else(|| env::var("MINIMAX_API_KEY").ok())
        .expect("MINIMAX_API_KEY not set. Set --api-key or MINIMAX_API_KEY env var");
    
    let llm = LLMInterface::new(api_key);
    let mut agent = CodingAgent::new(llm);
    
    println!("============================================================");
    println!("  MiniMax Coding Agent (Rust)");
    println!("============================================================");
    println!();
    
    if args.interactive {
        println!("Entering interactive mode. Type 'exit' or 'quit' to stop.\n");
        interactive_loop(&mut agent);
    } else if let Some(task_parts) = args.task {
        let task = task_parts.join(" ");
        println!("Executing task: {}\n", task);
        let result = agent.run(&task);
        println!("============================================================");
        println!("  RESULT");
        println!("============================================================");
        println!("{}", result);
    } else {
        eprintln!("No task provided. Use --help for usage information.");
        std::process::exit(1);
    }
}

fn interactive_loop(agent: &mut CodingAgent) {
    use std::io::{self, Write};
    
    loop {
        print!(">>> ");
        io::stdout().flush().unwrap();
        
        let mut input = String::new();
        if io::stdin().read_line(&mut input).is_err() {
            break;
        }
        
        let input = input.trim();
        if input.is_empty() {
            continue;
        }
        
        if input == "exit" || input == "quit" || input == "q" {
            println!("Goodbye!");
            break;
        }
        
        println!("\nExecuting: {}\n", input);
        let result = agent.run(input);
        println!("============================================================");
        println!("  RESULT");
        println!("============================================================");
        println!("{}", result);
        println!();
    }
}
