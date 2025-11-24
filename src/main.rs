fn main() {
    //create random number variable
    let random_number = rand::random::<u8>();
    //ask user for input
    loop {
        println!("Guess the number between 0 and 255:");
        //read user input
        let mut guess = String::new();
        std::io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");
        //convert input to number
        let guess: u8 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Please enter a valid number!");
                continue;
            }
        };
        //looping until correct guess
        //compare input to random number
        match guess.cmp(&random_number) {
            std::cmp::Ordering::Less => println!("Too small!"),
            std::cmp::Ordering::Greater => println!("Too big!"),
            std::cmp::Ordering::Equal => {
                println!("You win! The number was {}.", random_number);
                break;
            }
        }
    }
}
