use inquire::{
    CustomType, formatter::DEFAULT_STRING_FORMATTER, parser::DEFAULT_BOOL_PARSER,
    validator::CustomTypeValidator,
};
use std::fmt::Display;
use std::str::FromStr;

fn main() {
    // let premise = CustomType::<Premise>::new("Please supply a statement").prompt();
    let premise = Premise::from_str("All beasts are mine");
    println!("you typed {}", premise.unwrap())
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Premise {
    subject: String,
    predicate: String,
    form: Form,
}

// TODO - show intended usage message on error
impl FromStr for Premise {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let input = s.trim().to_lowercase();
        let words: Vec<&str> = input.split_whitespace().collect();

        if words.is_empty() {
            return Err("You didn't type anything!".to_owned());
        }

        let quantity = match words[0] {
            q @ "some" | q @ "all" | q @ "no" => q,
            _ => return Err("You didn't use a valid quantifier!".to_owned()),
        };

        // TODO - add support for contractions
        let copula_idx: usize = words
            .iter()
            .position(|&w| w == "are")
            .ok_or("You need to supply a copula")?;

        let negated: bool = words[copula_idx + 1] == "not";

        let form: Form = match (quantity, negated) {
            ("all", false) | ("no", true) => Form::A,
            ("no", false) | ("all", true) => Form::E,
            ("some", false) => Form::I,
            ("some", true) => Form::O,
            _ => return Err("Sorry, couldn't parse your premise".to_owned()),
        };

        let subject = words[1..copula_idx].join(" ");

        let predicate_start = if negated {
            copula_idx + 2
        } else {
            copula_idx + 1
        };

        let predicate = words[predicate_start..].join(" ");

        println!("{subject} {predicate}");

        Ok(Premise {
            subject,
            predicate,
            form,
        })
    }
}

impl Display for Premise {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let (quantifier, negation) = match self.form {
            Form::A => ("All", ""),
            Form::O => ("Some", "not "),
            Form::I => ("Some", ""),
            Form::E => ("No", ""),
        };

        write!(
            f,
            "{} {} are {}{}",
            quantifier, self.subject, negation, self.predicate
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Form {
    A,
    O,
    E,
    I,
}
