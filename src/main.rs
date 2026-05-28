use dialoguer::{theme::ColorfulTheme};

fn main() {
    println!("Use the Right arrow or Tab to complete your command");

    let completion = MyCompletion::default();

    Input::<String>::with_theme(&ColorfulTheme::default())
        .with_prompt("dialoguer")
        .completion_with(&completion)
        .interact_text()
        .unwrap();
}