use std::io;
//default rust library called prelude has most what i need

//key entry point
fn main() {
    //println! prints a string to the console
    println!("Guess the number!");

    println!("Please input your guess.");

    //creates a variable to store the user input
    //in rust variables are immutable by default, so we need to use the mut keyword to make it mutable.
    //immutable means that the value of the variable cannot be changed after it is initialized.
    let mut guess = String::new();
    //mut means can change, no mut means cannot change

    //allows us to handle user input from the console
    io::stdin()
        .read_line(&mut guess)
        .expect("failed to read line");
    println!("you guessed: {guess}");
}
