use inquire::formatter::StringFormatter;
use inquire::{
    CustomType, formatter::DEFAULT_STRING_FORMATTER, parser::DEFAULT_BOOL_PARSER,
    validator::CustomTypeValidator,
};
use std::fmt::Display;
use std::str::FromStr;

fn main() {
    // let premise = CustomType::<Statement>::new("Please supply a statement").prompt();
    let premise = Statement::from_str("All beasts are mine");
    println!("you typed {}", premise.unwrap())
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Statement {
    subject: String,
    predicate: String,
    form: Form,
}

// TODO - show intended usage message on error
impl FromStr for Statement {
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

        Ok(Statement {
            subject,
            predicate,
            form,
        })
    }
}

impl Display for Statement {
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

#[derive(Debug, Clone, PartialEq, Eq)]
struct Syllogism {
    major_premise: Statement,
    minor_premise: Statement,
    conclusion: Statement,
}

impl Syllogism {
    fn from_standard_form_premises(
        major_premise: Statement,
        minor_premise: Statement,
    ) -> Result<Syllogism, String> {
        let figure = if major_premise.subject == minor_premise.subject {
            2
        } else if major_premise.subject == minor_premise.predicate {
            1
        } else if major_premise.predicate == minor_premise.subject {
            4
        } else if major_premise.predicate == minor_premise.predicate {
            3
        } else {
            return Err("Your premises are not connected!".to_owned());
        };

        // TODO - add the conditinally valid patterns, this program is named Aristotle, after all
        let conclusion = match (figure, &major_premise.form, &minor_premise.form) {
            (1, Form::A, Form::A) => Statement {
                subject: minor_premise.subject.clone(),
                predicate: major_premise.predicate.clone(),
                form: Form::A,
            },
            (1, Form::E, Form::A) => Statement {
                subject: minor_premise.subject.clone(),
                predicate: major_premise.predicate.clone(),
                form: Form::E,
            },
            (1, Form::A, Form::I) => Statement {
                subject: minor_premise.subject.clone(),
                predicate: major_premise.predicate.clone(),
                form: Form::I,
            },
            (1, Form::E, Form::I) => Statement {
                subject: minor_premise.subject.clone(),
                predicate: major_premise.predicate.clone(),
                form: Form::O,
            },
            (2, Form::E, Form::A) => Statement {
                subject: minor_premise.subject.clone(),
                predicate: major_premise.subject.clone(),
                form: Form::E,
            },
            (2, Form::A, Form::E) => Statement {
                subject: minor_premise.subject.clone(),
                predicate: major_premise.subject.clone(),
                form: Form::E,
            },
            (2, Form::E, Form::I) => Statement {
                subject: minor_premise.subject.clone(),
                predicate: major_premise.subject.clone(),
                form: Form::O,
            },
            (2, Form::A, Form::O) => Statement {
                subject: minor_premise.subject.clone(),
                predicate: major_premise.subject.clone(),
                form: Form::O,
            },
            (3, Form::I, Form::A) => Statement {
                subject: minor_premise.predicate.clone(),
                predicate: major_premise.predicate.clone(),
                form: Form::I,
            },
            (3, Form::A, Form::I) => Statement {
                subject: minor_premise.predicate.clone(),
                predicate: major_premise.predicate.clone(),
                form: Form::I,
            },
            (3, Form::O, Form::A) => Statement {
                subject: minor_premise.predicate.clone(),
                predicate: major_premise.predicate.clone(),
                form: Form::O,
            },
            (3, Form::E, Form::I) => Statement {
                subject: minor_premise.predicate.clone(),
                predicate: major_premise.predicate.clone(),
                form: Form::O,
            },
            (4, Form::A, Form::E) => Statement {
                subject: minor_premise.predicate.clone(),
                predicate: major_premise.subject.clone(),
                form: Form::E,
            },
            (4, Form::I, Form::A) => Statement {
                subject: minor_premise.predicate.clone(),
                predicate: major_premise.subject.clone(),
                form: Form::I,
            },
            (4, Form::E, Form::I) => Statement {
                subject: minor_premise.predicate.clone(),
                predicate: major_premise.subject.clone(),
                form: Form::O,
            },
            _ => return Err("Your premises dont.clone() allow for a valid conclusion".to_owned()),
        };

        Ok(Syllogism {
            major_premise,
            minor_premise,
            conclusion,
        })
    }
}
