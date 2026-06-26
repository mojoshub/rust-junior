use rand;
use std::fs;
use std::io;

pub fn guess() {
    let path = "/home/mojos/RustroverProjects/100 Exercises to Learn Rust/score.txt";

    // let _ = fs::write(path, "AI Score: 0");

    let user_prefix = "Player Score: ";
    let ai_prefix = "AI Score: ";

    // this code read a txt file in string format and return the actual value in the file
    //read the value from the txt file
    // read file contents (fallback to default scores if file missing)
    let contents: String = fs::read_to_string(path)
        .unwrap_or_else(|_| String::from("Player Score: 0\nAI Score: 0"));
    println!("{:?}", contents);

    let mut updated_lines = Vec::new();

    for line in contents.lines() {
        if let Some(num) = line.strip_prefix(user_prefix) {
            let value: u32 = num.parse().unwrap();
            updated_lines.push(format!("User number: {}", value + 1));
        } else {
            updated_lines.push(line.to_string());
        }
    }

    fs::write("user.txt", updated_lines.join("\n")).expect("Failed to write file");

    for _n in 1..=3 {
        let ai_guess = rand::random_range(1..=10);
        println!("{}", ai_guess);

        let mut user_guess = String::new();
        println!("Enter a guess[number]: ");
        io::stdin()
            .read_line(&mut user_guess)
            .expect("failed to read line");
        let num: i32 = user_guess
            .trim()
            .parse()
            .expect("not a number pls provide a number");

        if num == ai_guess {
            println!(
                "Your guess is correct: {}, AI guessed: {}",
                user_guess, ai_guess
            );
            if let Some(value) = contents.strip_prefix(user_prefix)
            // .strip_suffix("\nAI Score: 0\n")
            {
                let mut _digit: u32 = value.trim().parse().unwrap();
                println!("{}", _digit);
                let new_digit = format!("{}{}", user_prefix, _digit + 5);

                let _new = fs::write(path, new_digit);
            }
            break;
        } else if _n == 3 {
            if let Some(number_str) = contents.strip_prefix("Player Score: 0\nAI Score: ")
            {
                // parse the contents to a number
                let num_value: u32 = number_str.trim().parse().unwrap();

                let updated = format!("Player Score: 0\n{}{}", ai_prefix, num_value + 7);

                let _new = fs::write(path, updated);
            };
            println!("Try again you lose");
        }
    }

    let newdata = fs::read_to_string(path).unwrap();
    println!("{:?}", newdata);
}
