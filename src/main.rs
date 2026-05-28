use dialoguer::{theme::ColorfulTheme, Input};

#[derive(Default)]
struct MyCompletion;

impl Completion for MyCompletion {
    fn get(&self, input: &str) -> Option<String> {
        let commands = vec![
            "start",
            "stop",
            "restart",
            "status"
        ];
        
        for cmd in commands {
            if cmd.starts_with(input) {
                return Some(cmd.to_string());
            }
        }

        None
    }
} // Understand this impl and function please



fn main() {
    println!("Hello, welcome to the bouncing servers program.\n");
    println!("Use the Right arrow or Tab to complete your command");

    let completion = MyCompletion::default();

    Input::<String>::with_theme(&ColorfulTheme::default())
        .with_prompt("dialoguer")
        .completion_with(&completion)
        .interact_text()
        .unwrap();
}