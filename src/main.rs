use inquire::{CustomType, formatter::DEFAULT_STRING_FORMATTER, parser::DEFAULT_BOOL_PARSER};

fn main() {}

fn parse_premise(input: &str) -> Result<Premise, &str> {
    let input = input.trim().to_lowercase();
    let words: Vec<&str> = input.split_whitespace().collect();

    if words.is_empty() {
        return Err("You didn't type anything!");
    }

    let quantity = match words[0] {
        q @ "some" | q @ "all" | q @ "no" => q,
        _ => return Err("You didn't use a valid quantifier!"),
    };

    // TODO - add support for contractions
    let copula_idx: usize = words
        .iter()
        .skip(1)
        .position(|&w| w == "are")
        .ok_or("You need to supply a copula")?;

    let negated: bool = words[copula_idx + 1] == "not";

    let form: Form = match (quantity, negated) {
        ("all", false) | ("no", true) => Form::A,
        ("no", false) | ("all", true) => Form::E,
        ("some", false) => Form::I,
        ("some", true) => Form::O,
        _ => return Err("Sorry, couldn't parse your premise"),
    };

    let subject = words[1..copula_idx].join(" ");

    let predicate_start = if negated {
        copula_idx + 2
    } else {
        copula_idx + 1
    };

    let predicate = words[predicate_start..].join(" ");

    Ok(Premise {
        subject,
        predicate,
        form,
    })
}

struct Premise {
    subject: String,
    predicate: String,
    form: Form,
}

enum Form {
    A,
    O,
    E,
    I,
}
