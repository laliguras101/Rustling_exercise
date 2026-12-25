enum Command {
    Uppercase,
    Trim,
    Append(usize),
}

mod my_module {
    use super::Command;

    pub fn transformer(input: Vec<(String, Command)>) -> Vec<String> {
        let mut output = Vec::new();

        for (mut text, command) in input {
            match command {
                Command::Uppercase => {
                    text = text.to_uppercase();
                }
                Command::Trim => {
                    text = text.trim().to_string();
                }
                Command::Append(n) => {
                    for _ in 0..n {
                        text.push_str("bar");
                    }
                }
            }

            output.push(text);
        }

        output
    }
}

fn main() {}

#[cfg(test)]
mod tests {
    use super::Command;
    use crate::my_module::transformer;

    #[test]
    fn it_works() {
        let input = vec![
            ("hello".to_string(), Command::Uppercase),
            (" all roads lead to rome! ".to_string(), Command::Trim),
            ("foo".to_string(), Command::Append(1)),
            ("bar".to_string(), Command::Append(5)),
        ];

        let output = transformer(input);

        assert_eq!(
            output,
            [
                "HELLO",
                "all roads lead to rome!",
                "foobar",
                "barbarbarbarbarbar",
            ]
        );
    }
}
