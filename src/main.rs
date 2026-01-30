use dialoguer::{Input, InputValidator, Result};

fn main() {
    let test: String = Input::new()
        .with_prompt("this is just a test")
        .validate_with(validator)
        .interact_text()
        .unwrap();
    println!("this is what you wrote: {test}");
}

fn validator(input: String) -> Result<(), &str> {
    Ok(())
}
