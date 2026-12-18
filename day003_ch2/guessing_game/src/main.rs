//Ordering is an enum with three variants: Less, Greater, Equal. used to compare two values
use std::cmp::Ordering;
//io library lets us read user input from the console
use std::io;
//default rust library called prelude has most what i need

use rand::prelude::*;

//key entry point
fn main() {
    //println! prints a string to the console
    println!("Guess the number!");

    // creates a variable called secret_number that generates a random number in the range from 1-100
    let secret_number = rand::rng().random_range(1..=100);

    // basic string then calls the variable secret_number to display the random number
    println!("The secret number: {secret_number}");

    //loop keeps running forever until we tell it to stop with break
    loop {
        println!("Please input your guess.");

        //creates a variable to store the user input
        //in rust variables are immutable by default, so we need to use the mut keyword to make it mutable.
        //immutable means that the value of the variable cannot be changed after it is initialized.
        let mut guess = String::new();
        //mut means can change, no mut means cannot change

        //allows us to handle user input from the console
        io::stdin()
            //reads what the user typed and adds it to guess. &mut means we borrow guess and are allowed to change it
            .read_line(&mut guess)
            //if reading the input fails, crash the program and show this message
            .expect("Failed to read line");

        //shadowing: reuses the name guess but turns it from a String into a number (u32 = unsigned 32 bit, no negatives)
        //trim() removes whitespace and the newline from pressing enter, parse() converts the string to a number
        let guess: u32 = match guess.trim().parse() {
            //if parse worked, Ok gives us the number and we store it in guess
            Ok(num) => num,
            //if parse failed (user typed letters etc), ignore it and go back to the start of the loop
            //_ is a catchall, means we dont care what the error is
            Err(_) => continue,
        };

        //prints the number the user guessed
        println!("you guessed: {guess}");

        //cmp compares guess to secret_number and returns an Ordering
        //match checks which Ordering we got and runs the code for that arm
        match guess.cmp(&secret_number) {
            //guess is lower than the secret number
            Ordering::Less => println!("Too small!"),
            //guess is higher than the secret number
            Ordering::Greater => println!("Too big!"),
            //guess matches the secret number
            Ordering::Equal => {
                println!("you win!");
                //break exits the loop, which ends the program
                break;
            }
        }
    }
}
